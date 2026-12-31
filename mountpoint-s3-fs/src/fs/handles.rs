use std::str::FromStr as _;

use mountpoint_s3_client::types::ETag;
use tracing::{Level, debug, error};

use crate::data_client::{DataClient, ObjectWriter as _, WriteError, WriteErrorKind, WriteMode};
use crate::fs::InodeError;
use crate::memory::WriteHandleSlot;
use crate::metablock::{Lookup, Metablock, NewHandle, PendingUploadHook, ReadWriteMode, S3Location};
use crate::object::ObjectId;
use crate::sync::{Arc, AsyncMutex};

use super::{Errno, Error, INodeNo, OpenFlags, S3Filesystem, ToErrno};

pub struct FileHandle<Data: DataClient> {
    pub ino: INodeNo,
    pub location: S3Location,
    pub state: AsyncMutex<FileHandleState<Data>>,
    /// Process that created the handle
    pub open_pid: u32,
}

impl<Data: DataClient> FileHandle<Data> {
    /// The file handle for `new_handle`, which the metablock opened for process `pid`.
    pub async fn new(
        new_handle: NewHandle,
        flags: OpenFlags,
        pid: u32,
        fs: &S3Filesystem<Data>,
    ) -> Result<Self, Error> {
        let NewHandle {
            lookup,
            mode,
            write_slot,
        } = new_handle;
        let state = FileHandleState::new(mode, &lookup, write_slot, flags, fs).await?;
        Ok(Self {
            ino: lookup.ino(),
            location: lookup.try_into_s3_location()?,
            open_pid: pid,
            state: AsyncMutex::new(state),
        })
    }

    pub fn file_name(&self) -> &str {
        self.location.name()
    }
}

pub enum FileHandleState<Data: DataClient> {
    /// The file handle has been assigned as a read handle
    Read {
        request: Data::Reader,
        /// Set to true when `flush` called on the handle, and unset on a `read`
        flushed: bool,
    },
    /// The file handle has been assigned as a write handle
    Write {
        state: UploadState<Data>,
        /// Set to true when `flush` called on the handle, and unset on a `write`
        flushed: bool,
        /// Slot reserved on the [`crate::memory::WriteHandleLimiter`] for this
        /// handle. Held purely for its `Drop` side effect, which releases the slot when the file
        /// handle is closed.
        _write_slot: Option<WriteHandleSlot>,
    },
}

impl<Data: DataClient> FileHandleState<Data> {
    pub async fn new(
        mode: ReadWriteMode,
        lookup: &Lookup,
        write_slot: Option<WriteHandleSlot>,
        flags: OpenFlags,
        fs: &S3Filesystem<Data>,
    ) -> Result<FileHandleState<Data>, Error> {
        let ino = lookup.ino();
        let stat = lookup.stat();
        let location = lookup.s3_location()?;
        let full_key = location.full_key();
        let bucket = location.bucket_name();

        match mode {
            ReadWriteMode::Read => {
                let object_size = stat.size as u64;
                let etag = match &stat.etag {
                    None => return Err(err!(Errno::EBADF, "no E-Tag for inode {}", ino)),
                    Some(etag) => ETag::from_str(etag).expect("E-Tag should be set"),
                };
                let object_id = ObjectId::new(full_key.into(), etag);
                let request = fs.data_client.open_reader(bucket, object_id, object_size);
                let handle = FileHandleState::Read {
                    request,
                    flushed: false,
                };
                metrics::gauge!("fs.current_handles", "type" => "read").increment(1.0);
                Ok(handle)
            }
            ReadWriteMode::Write => {
                let is_truncate = flags.contains(OpenFlags::O_TRUNC);
                let open_writer = |mode| {
                    fs.data_client.open_writer(bucket, &full_key, mode).map_err(|e| {
                        let metadata = Box::new(e.metadata().clone());
                        err!(Errno::EIO, source:e, Level::WARN, metadata:metadata, "put failed to start")
                    })
                };
                let upload_state = if fs.config.write_mode().incremental_upload {
                    let existing = match (&stat.etag, stat.size) {
                        _ if is_truncate => None,
                        (Some(etag), size) => Some((size as u64, etag.into())),
                        (None, 0) => None,
                        // A file with data but no ETag holds data that another handle wrote and has
                        // not uploaded yet. An append can't continue it.
                        (None, _) => return Err(err!(Errno::EIO, "no E-Tag for inode {}", ino)),
                    };
                    UploadState::AppendInProgress {
                        request: open_writer(WriteMode::Incremental(existing))?,
                        written_bytes: 0,
                    }
                } else {
                    UploadState::MPUInProgress {
                        request: open_writer(WriteMode::Atomic)?,
                    }
                };
                let handle = FileHandleState::Write {
                    state: upload_state,
                    flushed: false,
                    _write_slot: write_slot,
                };
                metrics::gauge!("fs.current_handles", "type" => "write").increment(1.0);
                Ok(handle)
            }
        }
    }
}

/// The upload of a write handle.
///
/// An incremental upload appends to the object. It can upload its data and keep writing, which
/// `fsync` and some flushes do. An atomic upload reaches S3 only when it completes. `fsync`
/// completes it. A flush from another process or with nothing written leaves it open.
///
/// ```text
///   open, incremental upload                       open, atomic upload
///             |                                              |
///             v                                              v
///   +------------------+  write; fsync; flush from  +---------------+  write; flush from another
///   | AppendInProgress |  another process or with   | MPUInProgress |  process or with nothing
///   +------------------+  nothing written: commit   +---------------+  written: nothing uploaded
///      |     ^    |       in place                     |     ^    |
///      |     +----+                                    |     +----+
///      |                                               |
///      | flush by the opener after writing;            | fsync; flush by the opener after
///      | pending upload                                | writing; pending upload
///      v                                               v
///   +-----------------------------------------------------------------------------------+
///   |                                      Completed                                    |
///   +-----------------------------------------------------------------------------------+
/// ```
///
/// The pending upload completes the upload of a flushed handle when the handle is released or another
/// handle opens, renames or deletes the file. A failure in any state moves to `Failed` with its errno,
/// which later calls on the handle return. After `Completed`, writes fail with `EIO`.
pub enum UploadState<Data: DataClient> {
    AppendInProgress {
        request: Data::Writer,
        written_bytes: usize,
    },
    MPUInProgress {
        request: Data::Writer,
    },
    Completed,
    // Remember the failure reason to respond to retries
    Failed(Errno),
}

impl<Data: DataClient> UploadState<Data> {
    pub async fn write(
        &mut self,
        fs: &S3Filesystem<Data>,
        handle: &FileHandle<Data>,
        offset: u64,
        data: &[u8],
        fh: fuser::FileHandle,
    ) -> Result<u32, Error> {
        let result: Result<_, Error> = match self {
            UploadState::AppendInProgress {
                request, written_bytes, ..
            } => match request.write(offset, data).await {
                Ok(len) => {
                    *written_bytes += len;
                    Ok(len)
                }
                Err(e) => Err(e.into()),
            },
            UploadState::MPUInProgress { request, .. } => match request.write(offset, data).await {
                Ok(len) => Ok(len),
                Err(e) => Err(e.into()),
            },
            UploadState::Completed => {
                return Err(err!(Errno::EIO, "upload already completed for key {}", handle.location));
            }
            UploadState::Failed(e) => {
                return Err(err!(*e, "upload already aborted for key {}", handle.location));
            }
        };

        match result {
            Ok(len) => {
                fs.metablock.inc_file_size(handle.ino, len).await?;
                Ok(len as u32)
            }
            Err(e) => {
                // Abort the request.
                match std::mem::replace(self, UploadState::Failed(e.to_errno())) {
                    UploadState::MPUInProgress { .. } | UploadState::AppendInProgress { .. } => {
                        Self::finish_on_error(fs.metablock.clone(), handle.ino, &handle.location, fh).await;
                    }
                    UploadState::Failed(_) | UploadState::Completed => unreachable!("checked above"),
                }
                Err(e)
            }
        }
    }

    /// Commit data to S3. An atomic upload completes. An append continues after the committed data.
    pub async fn commit(
        &mut self,
        fs: &S3Filesystem<Data>,
        handle: Arc<FileHandle<Data>>,
        fh: fuser::FileHandle,
    ) -> Result<(), Error> {
        match self {
            UploadState::Completed => return Ok(()),
            UploadState::Failed(e) => {
                return Err(err!(*e, "upload already aborted for key {}", handle.location));
            }
            UploadState::AppendInProgress { request, .. } => {
                if let Err(e) = request.commit().await {
                    let e = InodeError::from(e);
                    *self = UploadState::Failed(e.to_errno());
                    Self::finish_on_error(fs.metablock.clone(), handle.ino, &handle.location, fh).await;
                    return Err(e.into());
                }
                debug!(key=%handle.location, "append committed");
                return Ok(());
            }
            UploadState::MPUInProgress { .. } => {}
        };

        let UploadState::MPUInProgress { request } = std::mem::replace(self, UploadState::Completed) else {
            unreachable!("checked above");
        };
        Self::complete_upload(fs.metablock.clone(), handle.ino, &handle.location, request, fh)
            .await
            .inspect_err(|e| *self = UploadState::Failed(e.to_errno()))?;
        Ok(())
    }

    /// Commit any buffered data (if written by the opener-process) to S3, and mark the upload as
    /// completed. In case there is no data written, or if it is written by a different process,
    /// don't complete the upload but mark the handle as flushed.
    pub async fn complete(
        &mut self,
        fs: &S3Filesystem<Data>,
        handle: Arc<FileHandle<Data>>,
        pid: u32,
        open_pid: u32,
        fh: fuser::FileHandle,
    ) -> Result<(), Error> {
        match self {
            UploadState::AppendInProgress { written_bytes, .. } => {
                if *written_bytes == 0 || !are_from_same_process(open_pid, pid) {
                    // Commit current changes. But don't close the write handle, only mark it as flushed
                    self.commit(fs, handle.clone(), fh).await?;
                    return Self::flush_writer(fs, handle.ino, handle.clone(), fh).await;
                }
            }
            UploadState::MPUInProgress { request, .. } => {
                if request.offset() == 0 {
                    debug!(key=%handle.location, "not completing upload because nothing was written yet");
                    return Self::flush_writer(fs, handle.ino, handle.clone(), fh).await;
                }
                if !are_from_same_process(open_pid, pid) {
                    debug!(
                        key=%handle.location,
                        pid, open_pid, "not completing upload because current PID differs from PID at open",
                    );
                    return Self::flush_writer(fs, handle.ino, handle.clone(), fh).await;
                }
            }
            UploadState::Completed => return Ok(()),
            UploadState::Failed(e) => {
                return Err(err!(
                    *e,
                    "upload already aborted for key {:?}",
                    handle.location.full_key()
                ));
            }
        };

        match std::mem::replace(self, UploadState::Completed) {
            UploadState::AppendInProgress { request, .. } | UploadState::MPUInProgress { request } => {
                Self::complete_upload(fs.metablock.clone(), handle.ino, &handle.location, request, fh)
                    .await
                    .inspect_err(|e| *self = UploadState::Failed(e.to_errno()))?
            }
            UploadState::Failed(_) | UploadState::Completed => unreachable!("checked above"),
        };
        Ok(())
    }

    /// Check state of upload, and complete the upload if it's still in-progress (i.e. not completed).
    ///
    /// When successful, returns a [`Lookup`] where the upload was still in-progress and thus
    /// completed by this method call.
    ///
    /// Returns an error if the upload fails now or failed in an earlier attempt.
    ///
    /// This is only called by the PendingUploadHook
    pub async fn complete_pending_upload(
        &mut self,
        metablock: Arc<dyn Metablock>,
        ino: INodeNo,
        key: &S3Location,
        fh: fuser::FileHandle,
    ) -> Result<Option<Lookup>, InodeError> {
        // We do two rounds of `match` here because we want to retain the UploadState in case it is
        // already terminal.
        match self {
            UploadState::Completed => return Ok(None),
            // A previous upload attempt failed and returned the file to its remote state.
            UploadState::Failed(_) => {
                let source = std::io::Error::other("upload was already terminated because of previous failures");
                let error = WriteError::new(WriteErrorKind::Other, source, Default::default());
                return Err(error.into());
            }
            _ => {}
        }

        let result = match std::mem::replace(self, UploadState::Completed) {
            UploadState::AppendInProgress { request, .. } | UploadState::MPUInProgress { request } => {
                Self::complete_upload(metablock, ino, key, request, fh).await
            }
            UploadState::Failed(_) | UploadState::Completed => unreachable!("checked above"),
        };
        // Keep the failure for the opener, whose close or fsync must report it.
        result
            .map(Some)
            .inspect_err(|e| *self = UploadState::Failed(e.to_errno()))
    }

    async fn complete_upload(
        metablock: Arc<dyn Metablock>,
        ino: INodeNo,
        key: &S3Location,
        upload: Data::Writer,
        fh: fuser::FileHandle,
    ) -> Result<Lookup, InodeError> {
        let size = upload.offset();
        match upload.complete().await {
            Ok(etag) => {
                debug!(etag=?etag.as_str(), %key, size, "put succeeded");
                metablock.finish_writing(ino, Some(etag), fh).await
            }
            Err(e) => {
                Self::finish_on_error(metablock, ino, key, fh).await;
                Err(e.into())
            }
        }
    }

    async fn finish_on_error(
        metablock: Arc<dyn Metablock>,
        ino: INodeNo,
        s3location: &S3Location,
        fh: fuser::FileHandle,
    ) {
        if let Err(err) = metablock.finish_writing(ino, None, fh).await {
            // Log the issue but still return put_result.
            error!(?err, key=?s3location.full_key(), "error updating the inode status");
        }
    }

    /// Mark the write-handle as deactivated in the inode's handle_map entry, and attach a
    /// PendingUploadHook to the inode for a future release/open to complete the delayed upload
    /// and clean up the writer.
    async fn flush_writer(
        fs: &S3Filesystem<Data>,
        ino: INodeNo,
        handle: Arc<FileHandle<Data>>,
        fh: fuser::FileHandle,
    ) -> Result<(), Error> {
        let pending_upload_hook = PendingUploadHook::new(fs.metablock.clone(), handle, fh);
        fs.metablock.flush_writer(ino, fh, pending_upload_hook).await?;
        Ok(())
    }
}

/// Get the thread-group id (tgid) from a process id (pid).
/// Despite the names, the process id is actually the thread id
/// and the thread-group id is the parent process id.
/// Returns `None` if unable to find or parse the task status.
/// Not supported on macOS.
fn get_tgid(pid: u32) -> Option<u32> {
    if cfg!(not(target_os = "macos")) {
        use std::fs::File;
        use std::io::{BufRead, BufReader};

        let path = format!("/proc/{pid}/task/{pid}/status");
        let file = File::open(path).ok()?;
        for line in BufReader::new(file).lines() {
            let line = line.ok()?;
            if line.starts_with("Tgid:") {
                return line["Tgid: ".len()..].trim().parse::<u32>().ok();
            }
        }
    }

    None
}

/// Check whether two pids correspond to the same process.
fn are_from_same_process(pid1: u32, pid2: u32) -> bool {
    if pid1 == pid2 {
        return true;
    }
    let Some(tgid1) = get_tgid(pid1) else {
        return false;
    };
    let Some(tgid2) = get_tgid(pid2) else {
        return false;
    };
    tgid1 == tgid2
}
