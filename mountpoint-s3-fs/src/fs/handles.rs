// Copyright (c) 2026 NVIDIA CORPORATION & AFFILIATES. All rights reserved.

use std::str::FromStr as _;

use mountpoint_s3_client::ObjectClient;
use mountpoint_s3_client::types::{ChecksumAlgorithm, ETag};
use tracing::{debug, error};

use crate::fs::InodeError;
use crate::memory::WriteHandleSlot;
use crate::metablock::{Lookup, Metablock, NewHandle, PendingUploadHook, ReadWriteMode, S3Location};
use crate::object::ObjectId;
use crate::prefetch::{PrefetchGetObject, Prefetcher};
use crate::sync::{Arc, AsyncMutex, AsyncRwLock};
use crate::upload::{AppendUploadRequest, UploadError, UploadRequest};

use super::{Errno, Error, INodeNo, OpenFlags, S3Filesystem, ToErrno};

#[derive(Debug)]
pub struct FileHandle<Client>
where
    Client: ObjectClient + Clone + Send + Sync + 'static,
{
    pub ino: INodeNo,
    pub location: S3Location,
    pub state: AsyncMutex<FileHandleState<Client>>,
    /// Readers share this lock; flush and release wait for all reads to finish.
    pub lifecycle: AsyncRwLock<()>,
    /// Process that created the handle
    pub open_pid: u32,
}

impl<Client> FileHandle<Client>
where
    Client: ObjectClient + Clone + Send + Sync + 'static,
{
    /// The file handle for `new_handle`, which the metablock opened for process `pid`.
    pub async fn new(
        new_handle: NewHandle,
        flags: OpenFlags,
        pid: u32,
        fs: &S3Filesystem<Client>,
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
            lifecycle: AsyncRwLock::new(()),
        })
    }

    pub fn file_name(&self) -> &str {
        self.location.name()
    }
}

/// Independent reader streams on one open file. FUSE's pid is the caller's thread ID.
/// The object identity and size are fixed at open, including across stream eviction.
#[derive(Debug)]
pub struct ReadStreams<Client: ObjectClient + Clone + Send + Sync + 'static> {
    bucket: String,
    object_id: ObjectId,
    object_size: u64,
    capacity: usize,
    streams: Vec<(u32, Arc<AsyncMutex<PrefetchGetObject<Client>>>)>,
}

impl<Client: ObjectClient + Clone + Send + Sync + 'static> ReadStreams<Client> {
    fn new(bucket: String, object_id: ObjectId, object_size: u64, capacity: usize) -> Self {
        assert!(capacity > 0);
        Self {
            bucket,
            object_id,
            object_size,
            capacity,
            streams: Vec::new(),
        }
    }

    /// Retain at most `capacity` streams. Outstanding reads pin their streams, so eviction
    /// cannot cancel them.
    pub fn get(&mut self, pid: u32, prefetcher: &Prefetcher<Client>) -> Arc<AsyncMutex<PrefetchGetObject<Client>>> {
        let streams = &mut self.streams;
        if self.capacity == 1 && !streams.is_empty() {
            return streams[0].1.clone();
        }
        if let Some(index) = streams.iter().position(|(reader, _)| *reader == pid) {
            let stream = streams.remove(index);
            let request = stream.1.clone();
            streams.push(stream);
            return request;
        }
        if streams.len() == self.capacity {
            if let Some(index) = streams.iter().position(|(_, request)| Arc::strong_count(request) == 1) {
                streams.remove(index);
            } else {
                // All slots are in use. Share an existing stream rather than exceeding the
                // bound; its mutex serializes access and the prefetcher handles offset changes.
                return streams[0].1.clone();
            }
        }
        let request = Arc::new(AsyncMutex::new(prefetcher.prefetch(
            self.bucket.clone(),
            self.object_id.clone(),
            self.object_size,
        )));
        streams.push((pid, request.clone()));
        request
    }
}

#[derive(Debug)]
pub enum FileHandleState<Client>
where
    Client: ObjectClient + Clone + Send + Sync + 'static,
{
    /// The file handle has been assigned as a read handle
    Read {
        request: ReadStreams<Client>,
        /// Set to true when `flush` called on the handle, and unset on a `read`
        flushed: bool,
    },
    /// The file handle has been assigned as a write handle
    Write {
        state: UploadState<Client>,
        /// Set to true when `flush` called on the handle, and unset on a `write`
        flushed: bool,
        /// Slot reserved on the [`crate::memory::WriteHandleLimiter`] for this
        /// handle. Held purely for its `Drop` side effect, which releases the slot when the file
        /// handle is closed.
        _write_slot: Option<WriteHandleSlot>,
    },
}

impl<Client> FileHandleState<Client>
where
    Client: ObjectClient + Clone + Send + Sync,
{
    pub async fn new(
        mode: ReadWriteMode,
        lookup: &Lookup,
        write_slot: Option<WriteHandleSlot>,
        flags: OpenFlags,
        fs: &S3Filesystem<Client>,
    ) -> Result<FileHandleState<Client>, Error> {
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
                let request = ReadStreams::new(bucket.to_string(), object_id, object_size, fs.config.max_read_streams);
                let handle = FileHandleState::Read {
                    request,
                    flushed: false,
                };
                metrics::gauge!("fs.current_handles", "type" => "read").increment(1.0);
                Ok(handle)
            }
            ReadWriteMode::Write => {
                let is_truncate = flags.contains(OpenFlags::O_TRUNC);
                let write_mode = fs.config.write_mode();

                let upload_state = if write_mode.incremental_upload {
                    let initial_etag = if is_truncate {
                        None
                    } else {
                        stat.etag.as_ref().map(|e| e.into())
                    };
                    let current_offset = if is_truncate { 0 } else { stat.size as u64 };
                    let request = fs.uploader.start_incremental_upload(
                        bucket.to_string(),
                        full_key.into(),
                        current_offset,
                        initial_etag.clone(),
                        None,
                    );
                    UploadState::AppendInProgress {
                        request,
                        initial_etag,
                        written_bytes: 0,
                    }
                } else {
                    let request = fs
                        .uploader
                        .start_atomic_upload(bucket.to_string(), full_key.into())
                        .map_err(|e| err!(Errno::EIO, source:e, "put failed to start"))?;
                    UploadState::MPUInProgress { request }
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

#[derive(Debug)]
pub enum UploadState<Client: ObjectClient + Send + Sync> {
    AppendInProgress {
        request: AppendUploadRequest<Client>,
        initial_etag: Option<ETag>,
        written_bytes: usize,
    },
    MPUInProgress {
        request: UploadRequest<Client>,
    },
    Completed,
    // Remember the failure reason to respond to retries
    Failed(Errno),
}

impl<Client> UploadState<Client>
where
    Client: ObjectClient + Send + Sync + Clone + 'static,
{
    pub async fn write(
        &mut self,
        fs: &S3Filesystem<Client>,
        handle: &FileHandle<Client>,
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

    /// Commit data to S3 and mark the upload as completed. In case it is an append request, start
    /// a new request with the current offset and new etag.
    pub async fn commit(
        &mut self,
        fs: &S3Filesystem<Client>,
        handle: Arc<FileHandle<Client>>,
        fh: fuser::FileHandle,
    ) -> Result<(), Error> {
        match &self {
            UploadState::Completed => return Ok(()),
            UploadState::Failed(e) => {
                return Err(err!(*e, "upload already aborted for key {}", handle.location));
            }
            _ => {}
        };

        match std::mem::replace(self, UploadState::Completed) {
            UploadState::AppendInProgress {
                request,
                initial_etag,
                written_bytes,
            } => {
                let current_offset = request.current_offset();
                let (etag, checksum_algorithm) = match Self::commit_append(request, &handle.location).await {
                    Ok(result) => result,
                    Err(e) => {
                        *self = UploadState::Failed(e.to_errno());
                        Self::finish_on_error(fs.metablock.clone(), handle.ino, &handle.location, fh).await;
                        return Err(e.into());
                    }
                };

                // Restart append request. It takes the checksum algorithm of the finished request and
                // sends no HeadObject. A change to the object fails its next PutObject (`If-Match`).
                let initial_etag = etag.or(initial_etag);
                let request = fs.uploader.start_incremental_upload(
                    handle.location.bucket_name().to_owned(),
                    handle.location.full_key().to_string(),
                    current_offset,
                    initial_etag.clone(),
                    Some(checksum_algorithm),
                );
                *self = UploadState::AppendInProgress {
                    request,
                    initial_etag: initial_etag.clone(),
                    written_bytes,
                };
            }
            UploadState::MPUInProgress { request, .. } => {
                Self::complete_upload(fs.metablock.clone(), handle.ino, &handle.location, request, fh)
                    .await
                    .inspect_err(|e| *self = UploadState::Failed(e.to_errno()))?;
            }
            UploadState::Failed(_) | UploadState::Completed => unreachable!("checked above"),
        }
        Ok(())
    }

    /// Commit any buffered data (if written by the opener-process) to S3, and mark the upload as
    /// completed. In case there is no data written, or if it is written by a different process,
    /// don't complete the upload but mark the handle as flushed.
    pub async fn complete(
        &mut self,
        fs: &S3Filesystem<Client>,
        handle: Arc<FileHandle<Client>>,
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
                if request.size() == 0 {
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
            UploadState::AppendInProgress {
                request, initial_etag, ..
            } => Self::complete_append(
                fs.metablock.clone(),
                handle.ino,
                &handle.location,
                request,
                initial_etag,
                fh,
            )
            .await
            .inspect_err(|e| *self = UploadState::Failed(e.to_errno()))?,
            UploadState::MPUInProgress { request, .. } => {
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
                return Err(InodeError::upload_error(
                    UploadError::<Client::ClientError>::UploadAlreadyTerminated,
                    key.clone(),
                ));
            }
            _ => {}
        }

        let result = match std::mem::replace(self, UploadState::Completed) {
            UploadState::AppendInProgress {
                request, initial_etag, ..
            } => Self::complete_append(metablock, ino, key, request, initial_etag, fh).await,
            UploadState::MPUInProgress { request, .. } => Self::complete_upload(metablock, ino, key, request, fh).await,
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
        upload: UploadRequest<Client>,
        fh: fuser::FileHandle,
    ) -> Result<Lookup, InodeError> {
        let size = upload.size();
        match upload.complete().await {
            Ok(put_result) => {
                debug!(etag=?put_result.etag.as_str(), %key, size, "put succeeded");
                metablock.finish_writing(ino, Some(put_result.etag), fh).await
            }
            Err(e) => {
                Self::finish_on_error(metablock, ino, key, fh).await;
                Err(InodeError::upload_error(e, key.clone()))
            }
        }
    }

    async fn complete_append(
        metablock: Arc<dyn Metablock>,
        ino: INodeNo,
        key: &S3Location,
        upload: AppendUploadRequest<Client>,
        initial_etag: Option<ETag>,
        fh: fuser::FileHandle,
    ) -> Result<Lookup, InodeError> {
        match Self::commit_append(upload, key).await {
            Ok((etag, _)) => {
                let etag = etag.or(initial_etag);
                metablock.finish_writing(ino, etag, fh).await
            }
            Err(err) => {
                Self::finish_on_error(metablock, ino, key, fh).await;
                Err(err)
            }
        }
    }

    async fn commit_append(
        upload: AppendUploadRequest<Client>,
        key: &S3Location,
    ) -> Result<(Option<ETag>, Option<ChecksumAlgorithm>), InodeError> {
        match upload.complete().await {
            Ok((Some(result), checksum_algorithm)) => {
                debug!(%key, "put succeeded");
                Ok((Some(result.etag), checksum_algorithm))
            }
            Ok((None, checksum_algorithm)) => {
                debug!(%key, "no put required");
                Ok((None, checksum_algorithm))
            }
            Err(e) => Err(InodeError::upload_error(e, key.clone())),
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
        fs: &S3Filesystem<Client>,
        ino: INodeNo,
        handle: Arc<FileHandle<Client>>,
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
