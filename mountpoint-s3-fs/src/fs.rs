// Copyright (c) 2026 NVIDIA CORPORATION & AFFILIATES. All rights reserved.

//! FUSE file system types and operations, not tied to the _fuser_ library bindings.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::time::{Duration, UNIX_EPOCH};

use bytes::Bytes;
use fuser::{BsdFileFlags, FileAttr, FopenFlags, Generation, InitFlags, KernelConfig, LockOwner, WriteFlags};
use mountpoint_s3_client::ObjectClient;
use thiserror::Error;
use time::OffsetDateTime;
use tracing::{Level, debug, error, trace};

use crate::async_util::Runtime;
use crate::logging;
use crate::memory::PagedPool;
use crate::memory::WriteHandleLimiter;
use crate::metablock::{AddDirEntry, AddDirEntryResult, InodeInformation, Metablock, PendingUploadHook, ReadWriteMode};
pub use crate::metablock::{INodeNo, InodeError, InodeKind};
use crate::prefetch::{Prefetcher, PrefetcherBuilder};
use crate::sync::atomic::{AtomicU64, Ordering};
use crate::sync::{Arc, AsyncRwLock};
use crate::upload::{Uploader, UploaderConfig};

mod config;
pub use config::{CacheConfig, S3FilesystemConfig, UploadChecksumAlgorithm};

#[macro_use]
mod error;
pub use error::{Errno, Error, ToErrno};

pub mod error_metadata;
use error_metadata::{ErrorMetadata, MOUNTPOINT_ERROR_LOOKUP_NONEXISTENT};

mod flags;
pub use flags::{OpenFlags, RenameFlags};

mod handles;
pub use handles::{FileHandle, FileHandleState};

mod sse;
pub use sse::{ServerSideEncryption, SseCorruptedError};

mod time_to_live;
pub use time_to_live::TimeToLive;

pub struct S3Filesystem<Client>
where
    Client: ObjectClient + Clone + Send + Sync + 'static,
{
    config: S3FilesystemConfig,
    metablock: Arc<dyn Metablock>,
    prefetcher: Prefetcher<Client>,
    uploader: Uploader<Client>,
    write_handle_limiter: Option<WriteHandleLimiter>,
    next_handle: AtomicU64,
    file_handles: AsyncRwLock<HashMap<fuser::FileHandle, Arc<FileHandle<Client>>>>,
}

/// Reply to a `lookup` call
#[derive(Debug)]
pub struct Entry {
    pub ttl: Duration,
    pub attr: FileAttr,
    pub generation: Generation,
}

/// Reply to a `getattr` call
#[derive(Debug)]
pub struct Attr {
    pub ttl: Duration,
    pub attr: FileAttr,
}

/// Reply to a `open` or `opendir` call
#[derive(Debug)]
pub struct Opened {
    pub fh: fuser::FileHandle,
    pub flags: FopenFlags,
}

/// Reply to a `readdir` or `readdirplus` call
pub trait DirectoryReplier {
    /// Add a new dentry to the reply. Returns true if the buffer was full and so the entry was not
    /// added.
    fn add(&mut self, entry: DirectoryEntry) -> bool;
}

#[derive(Debug, Clone)]
pub struct DirectoryEntry {
    pub ino: INodeNo,
    pub offset: u64,
    pub name: OsString,
    pub attr: FileAttr,
    pub generation: Generation,
    pub ttl: Duration,
}

/// Reply to a 'statfs' call
#[derive(Debug)]
pub struct StatFs {
    /// Total number of blocks
    pub total_blocks: u64,
    /// Number of free blocks
    pub free_blocks: u64,
    /// Number of free blocks available to unprivileged user
    pub available_blocks: u64,
    /// Number of inodes in file system
    pub total_inodes: u64,
    /// Available inodes
    pub free_inodes: u64,
    /// Optimal transfer block size
    pub block_size: u32,
    /// Maximum name length
    pub maximum_name_length: u32,
    /// Fragment size
    pub fragment_size: u32,
}

impl Default for StatFs {
    fn default() -> Self {
        // Default values copied from Fuser (https://github.com/cberner/fuser/blob/e18bd9bf9071ecd8be62993726e06ff11d6ec709/src/lib.rs#L695-L698)
        Self {
            total_blocks: 0,
            free_blocks: 0,
            available_blocks: 0,
            total_inodes: 0,
            free_inodes: 0,
            block_size: 512,
            maximum_name_length: 255,
            fragment_size: 0,
        }
    }
}

impl<Client> S3Filesystem<Client>
where
    Client: ObjectClient + Clone + Send + Sync + 'static,
{
    pub fn new(
        client: Client,
        prefetch_builder: PrefetcherBuilder<Client>,
        pool: PagedPool,
        runtime: Runtime,
        metablock: impl Metablock + 'static,
        config: S3FilesystemConfig,
    ) -> Self {
        trace!(?config, "new filesystem");

        let pool = pool.clone();
        let write_handle_limiter = (!config.read_only)
            .then(|| WriteHandleLimiter::new(pool.mem_limit(), pool.write_buffer_budget(), client.write_part_size()));
        let prefetcher = prefetch_builder.build(runtime.clone(), pool.clone(), config.prefetcher_config);
        let uploader = Uploader::new(
            client.clone(),
            runtime,
            pool,
            UploaderConfig::new(client.write_part_size())
                .storage_class(config.storage_class.to_owned())
                .server_side_encryption(config.server_side_encryption.clone())
                .default_checksum_algorithm(config.upload_checksum_algorithm.map(Into::into))
                .content_type_detection(config.content_type_detection)
                .max_upload_parts(config.max_upload_parts),
        );

        Self {
            config,
            metablock: Arc::new(metablock),
            prefetcher,
            uploader,
            write_handle_limiter,
            next_handle: AtomicU64::new(1),
            file_handles: AsyncRwLock::new(HashMap::new()),
        }
    }

    fn next_handle(&self) -> fuser::FileHandle {
        fuser::FileHandle(self.next_handle.fetch_add(1, Ordering::SeqCst))
    }

    /// The error to fail an operation that unconditionally modifies the file system with, if this
    /// mount is read-only, or `None` if it isn't.
    ///
    /// A mount we performed ourselves is mounted with the FUSE `ro` option, so the kernel refuses
    /// these before they reach us and this never fires. It does fire when the mount point is a FUSE
    /// file descriptor.
    fn read_only_error(&self) -> Option<Error> {
        self.config.read_only.then(|| InodeError::ReadOnlyMount().into())
    }

    pub async fn init(&self, config: &mut KernelConfig) -> std::io::Result<()> {
        let _ = config.add_capabilities(InitFlags::FUSE_DO_READDIRPLUS);
        // Set max_background FUSE parameter to 64 by default, may be overridden with config setting or by an environment variable.
        if let Some(max_background) = self.config.max_background_fuse_requests() {
            let old = config
                .set_max_background(max_background)
                .unwrap_or_else(|_| panic!("Unable to set FUSE max_background configuration to {max_background}"));
            tracing::info!(
                "Successfully set FUSE max_background configuration to {} (was {}).",
                max_background,
                old
            );
        } else {
            const DEFAULT_MAX_BACKGROUND: u16 = 64;
            let max_background_result = config.set_max_background(DEFAULT_MAX_BACKGROUND);
            if max_background_result.is_err() {
                tracing::warn!(
                    "failed to set FUSE max_background to {}, using Kernel default",
                    DEFAULT_MAX_BACKGROUND
                );
            }
        }

        // Override FUSE congestion threshold if environment variable is present.
        if let Some(congestion_threshold) = self.config.fuse_congestion_threshold() {
            let old = config
                .set_congestion_threshold(congestion_threshold)
                .unwrap_or_else(|_| panic!("unable to set FUSE congestion_threshold to {congestion_threshold}"));
            tracing::info!(
                "Successfully overridden FUSE congestion_threshold configuration to {} (was {}) from unstable environment variable.",
                congestion_threshold,
                old
            );
        }

        if self.config.allow_overwrite {
            // Overwrites require FUSE_ATOMIC_O_TRUNC capability on the host, so we will panic if the
            // host doesn't support it.
            //
            // This should makes it clear to users that they cannot enable overwrite on their host
            // rather than silently disable it and let users find out later when their writes fail.
            config
                .add_capabilities(InitFlags::FUSE_ATOMIC_O_TRUNC)
                .expect("The host must support FUSE_ATOMIC_O_TRUNC capability in order to allow overwrites");
        }
        Ok(())
    }

    fn make_attr(&self, lookup: &InodeInformation) -> FileAttr {
        /// From man stat(2): `st_blocks`: "This field indicates the number of blocks allocated to
        /// the file, in 512-byte units."
        const STAT_BLOCK_SIZE: u64 = 512;
        /// From man stat(2): `st_blksize`: "This field gives the "preferred" block size for
        /// efficient filesystem I/O."
        const PREFERRED_IO_BLOCK_SIZE: u32 = 4096;

        // We don't implement hard links, and don't want to have to list a directory to count its
        // hard links, so we just assume one link for files (itself) and two links for directories
        // (itself + the "." link).
        let (perm, nlink) = match lookup.kind() {
            InodeKind::File => {
                if lookup.stat().is_readable {
                    (self.config.file_mode, 1)
                } else {
                    (0o000, 1)
                }
            }
            InodeKind::Directory => (self.config.dir_mode, 2),
        };

        FileAttr {
            ino: lookup.ino(),
            size: lookup.stat().size as u64,
            blocks: (lookup.stat().size as u64).div_ceil(STAT_BLOCK_SIZE),
            atime: lookup.stat().atime.into(),
            mtime: lookup.stat().mtime.into(),
            ctime: lookup.stat().ctime.into(),
            crtime: UNIX_EPOCH,
            kind: lookup.kind().into(),
            perm,
            nlink,
            uid: self.config.uid,
            gid: self.config.gid,
            rdev: 0,
            flags: 0,
            blksize: PREFERRED_IO_BLOCK_SIZE,
        }
    }

    pub async fn lookup(&self, parent: INodeNo, name: &OsStr) -> Result<Entry, Error> {
        trace!("fs:lookup with parent {:?} name {:?}", parent, name);

        let lookup = self
            .metablock
            .lookup(parent, name)
            .await
            .map_err(|err| match err {
                InodeError::FileDoesNotExist(_, _) => {
                    // Lookup returning ENOENT is common case, and we dont want to warn in case `FileDoesNotExist` within ENOENT
                    err!(Errno::ENOENT, source: err, Level::DEBUG, metadata: Box::new(ErrorMetadata{error_code: Some(MOUNTPOINT_ERROR_LOOKUP_NONEXISTENT.to_string()), ..Default::default()}), "file does not exist")
                }
                _ => err.into(),
            })?;
        let ttl = lookup.validity();
        let attr = self.make_attr(&lookup.into());
        Ok(Entry {
            ttl,
            attr,
            generation: Generation(0),
        })
    }

    pub async fn getattr(&self, ino: INodeNo) -> Result<Attr, Error> {
        trace!("fs:getattr with ino {:?}", ino);

        let lookup = self.metablock.getattr(ino, false).await?;
        let ttl = lookup.validity();
        let attr = self.make_attr(&lookup.into());

        Ok(Attr { ttl, attr })
    }

    pub async fn setattr(
        &self,
        ino: INodeNo,
        atime: Option<OffsetDateTime>,
        mtime: Option<OffsetDateTime>,
        size: Option<u64>,
        _flags: Option<BsdFileFlags>,
    ) -> Result<Attr, Error> {
        tracing::debug!(
            "fs:setattr with ino {:?} flags {:?} atime {:?} mtime {:?} size {:?}",
            ino,
            _flags,
            atime,
            mtime,
            size
        );
        if let Some(err) = self.read_only_error() {
            return Err(err);
        }
        let setattr_result = self.metablock.setattr(ino, atime, mtime).await;
        let lookup = match (setattr_result, size) {
            (Ok(lookup), _) => lookup,
            (Err(InodeError::SetAttrNotPermittedOnRemoteInode(_)), Some(0)) if !self.config.allow_overwrite => {
                // We want to provide better feedback to users to prompt them to opt-in to file overwrites if it looks like what the application needs.
                // Instead of complex logic to match `setattr` truncation only, we just check for the error and if the size was set in the request.
                // If so, we assume its probably a truncation.
                return Err(err!(
                    Errno::EPERM,
                    "file overwrite is disabled by default, you need to remount with --allow-overwrite flag and open the file in truncate mode (O_TRUNC) to overwrite it"
                ));
            }
            (Err(e), _) => return Err(e.into()),
        };
        let ttl = lookup.validity();
        let attr = self.make_attr(&lookup.into());

        Ok(Attr { ttl, attr })
    }

    pub async fn forget(&self, ino: INodeNo, n: u64) {
        trace!("fs:forget with ino {:?} n {:?}", ino, n);
        self.metablock.forget(ino, n).await;
    }

    pub async fn open(&self, ino: INodeNo, flags: OpenFlags, pid: u32) -> Result<Opened, Error> {
        trace!("open with ino {:?} flags {} pid {:?}", ino, flags, pid);

        // Refuse any open asking for write access on a read-only mount, which is what the kernel does
        // when it is the one enforcing read-only, so that `--read-only` means the same thing however
        // the mount was performed. Checked on the flags, before looking the inode up, so that a
        // rejected open costs nothing: whether this open would really have produced a write handle
        // makes no difference to the answer.
        if flags.intersects(OpenFlags::O_WRONLY | OpenFlags::O_RDWR)
            && let Some(err) = self.read_only_error()
        {
            return Err(err);
        }

        // We can't support O_SYNC writes because they require the data to go to stable storage
        // at `write` time, but we only commit a PUT at `close` time.
        if flags.intersects(OpenFlags::O_SYNC | OpenFlags::O_DSYNC) {
            return Err(err!(Errno::EINVAL, "O_SYNC and O_DSYNC are not supported"));
        }

        let fh = self.next_handle(); // TODO: can we delay obtaining the next handle until we know we are creating a new file handle?
        let handle = self.open_file_handle(ino, fh, flags, pid).await?;
        self.file_handles.write().await.insert(fh, Arc::new(handle));
        let reply_flags = if flags.direct_io() {
            FopenFlags::FOPEN_DIRECT_IO
        } else {
            FopenFlags::empty()
        };
        Ok(Opened { fh, flags: reply_flags })
    }

    /// Open the file handle `fh` on `ino`. If the file handle cannot be created, release the reader
    /// or writer that the metablock registered for it.
    async fn open_file_handle(
        &self,
        ino: INodeNo,
        fh: fuser::FileHandle,
        flags: OpenFlags,
        pid: u32,
    ) -> Result<FileHandle<Client>, Error> {
        let new_handle = self
            .metablock
            .open_handle(
                ino,
                fh,
                &self.config.write_mode(),
                flags,
                self.write_handle_limiter.as_ref(),
            )
            .await?;
        let mode = new_handle.mode;
        match FileHandle::new(new_handle, flags, pid, self).await {
            Ok(handle) => {
                debug!(%fh, %ino, "new {:?} file handle created", mode);
                Ok(handle)
            }
            Err(err) => {
                let release_err = match mode {
                    ReadWriteMode::Read => self.metablock.finish_reading(ino, fh).await.err(),
                    ReadWriteMode::Write => self.metablock.finish_writing(ino, None, fh).await.err(),
                };
                if let Some(release_err) = release_err {
                    error!(?release_err, %ino, "error releasing a file handle that failed to open");
                }
                Err(err)
            }
        }
    }

    #[allow(clippy::too_many_arguments)] // We don't get to choose this interface
    pub async fn read(
        &self,
        ino: INodeNo,
        fh: fuser::FileHandle,
        offset: u64,
        size: u32,
        flags: i32,
        lock: Option<LockOwner>,
    ) -> Result<Bytes, Error> {
        self.read_with_reader(ino, fh, offset, size, flags, lock, 0).await
    }

    /// Read using a caller thread ID to retain independent prefetch streams.
    /// Callers without an ID can use [`Self::read`], which shares reader zero.
    #[allow(clippy::too_many_arguments)]
    pub async fn read_with_reader(
        &self,
        ino: INodeNo,
        fh: fuser::FileHandle,
        offset: u64,
        size: u32,
        _flags: i32,
        _lock: Option<LockOwner>,
        pid: u32,
    ) -> Result<Bytes, Error> {
        trace!(
            "fs:read with ino {:?} fh {:?} offset {:?} size {:?}",
            ino, fh, offset, size
        );

        if option_env!("MOUNTPOINT_BUILD_STUB_FS_HANDLER").is_some() {
            // This compile-time configuration allows us to return simply zeroes to FUSE,
            // allowing us to remove Mountpoint's logic from the loop and compare performance
            // with and without the rest of Mountpoint's logic (such as file handle interaction, prefetcher, etc.).
            return Ok(vec![0u8; size as usize].into());
        }

        let handle = {
            let file_handles = self.file_handles.read().await;
            match file_handles.get(&fh) {
                Some(handle) => handle.clone(),
                None => return Err(err!(Errno::EBADF, "invalid file handle")),
            }
        };
        logging::record_name(handle.file_name());

        // Flush and release wait for this read, but another reader can acquire its own stream.
        let _lifecycle = handle.lifecycle.read().await;
        let mut state = handle.state.lock().await;
        let (streams, flushed) = match &mut *state {
            FileHandleState::Read { request, flushed } => (request, flushed),
            FileHandleState::Write { .. } => return Err(err!(Errno::EBADF, "file handle is not open for reads")),
        };
        // If the handle has been flushed, check if it has been overridden by a newer handle opened for the inode.
        // If still valid, mark it as not-flushed before starting to read, blocking any future opens from taking over the active reading
        if *flushed {
            if !self
                .metablock
                .try_reactivate_handle(ino, fh, ReadWriteMode::Read)
                .await?
            {
                return Err(err!(
                    Errno::EBADF,
                    "file handle has been invalidated by a newer handle opened"
                ));
            }
            *flushed = false;
        }
        let request = streams.get(pid, &self.prefetcher);
        drop(state);
        request
            .lock()
            .await
            .read(offset, size as usize)
            .await?
            .into_bytes()
            .map_err(|e| err!(Errno::EIO, source:e, "integrity error"))
    }

    pub async fn mknod(
        &self,
        parent: INodeNo,
        name: &OsStr,
        mode: libc::mode_t,
        _umask: u32,
        _rdev: u32,
    ) -> Result<Entry, Error> {
        if let Some(err) = self.read_only_error() {
            return Err(err);
        }
        if mode & libc::S_IFMT != libc::S_IFREG {
            return Err(err!(
                Errno::EINVAL,
                "invalid mknod type {}; only regular files are supported",
                mode & libc::S_IFMT
            ));
        }

        let lookup = self.metablock.create(parent, name, InodeKind::File).await?;
        debug!(ino = %lookup.ino(), "new inode created");
        let ttl = lookup.validity();
        let attr = self.make_attr(&lookup.into());
        Ok(Entry {
            ttl,
            attr,
            generation: Generation(0),
        })
    }

    pub async fn mkdir(&self, parent: INodeNo, name: &OsStr, _mode: libc::mode_t, _umask: u32) -> Result<Entry, Error> {
        if let Some(err) = self.read_only_error() {
            return Err(err);
        }
        let lookup = self.metablock.create(parent, name, InodeKind::Directory).await?;
        let ttl = lookup.validity();
        let attr = self.make_attr(&lookup.into());
        Ok(Entry {
            ttl,
            attr,
            generation: Generation(0),
        })
    }

    #[allow(clippy::too_many_arguments)] // We don't get to choose this interface
    pub async fn write(
        &self,
        ino: INodeNo,
        fh: fuser::FileHandle,
        offset: u64,
        data: &[u8],
        _write_flags: WriteFlags,
        _flags: i32,
        _lock_owner: Option<LockOwner>,
    ) -> Result<u32, Error> {
        let len = data.len();
        trace!(
            "fs:write with ino {:?} fh {:?} offset {:?} size {:?}",
            ino, fh, offset, len
        );

        let handle = {
            let file_handles = self.file_handles.read().await;
            match file_handles.get(&fh) {
                Some(handle) => handle.clone(),
                None => return Err(err!(Errno::EBADF, "invalid file handle")),
            }
        };
        logging::record_name(handle.file_name());

        let len = {
            let _lifecycle = handle.lifecycle.write().await;
            let mut state = handle.state.lock().await;
            let (request, flushed) = match &mut *state {
                FileHandleState::Read { .. } => return Err(err!(Errno::EBADF, "file handle is not open for writes")),
                FileHandleState::Write { state, flushed, .. } => (state, flushed),
            };

            // If the handle has been flushed, check if it has been overridden by a newer handle opened for the inode.
            // If not, mark it as not-flushed before starting to write, blocking any future opens from taking over the active writing
            if *flushed {
                if !self
                    .metablock
                    .try_reactivate_handle(ino, fh, ReadWriteMode::Write)
                    .await?
                {
                    return Err(err!(
                        Errno::EBADF,
                        "file handle has been invalidated by a newer handle opened"
                    ));
                }
                *flushed = false;
            }

            request.write(self, &handle, offset, data, fh).await?
        };
        Ok(len)
    }

    /// Creates a new ReaddirHandle for the provided parent and default page size
    async fn readdir_handle(&self, parent: INodeNo) -> Result<fuser::FileHandle, InodeError> {
        self.metablock.new_readdir_handle(parent).await
    }

    pub async fn opendir(&self, parent: INodeNo, _flags: OpenFlags) -> Result<Opened, Error> {
        trace!("fs:opendir with parent {:?} flags {:?}", parent, _flags);

        let readdir_handle = self.readdir_handle(parent).await?;
        trace!(fh = %readdir_handle, "Opened new directory handle");
        Ok(Opened {
            fh: readdir_handle,
            flags: FopenFlags::empty(),
        })
    }

    pub async fn readdir<R: DirectoryReplier + Send + Sync>(
        &self,
        parent: INodeNo,
        fh: fuser::FileHandle,
        offset: u64,
        reply: R,
    ) -> Result<(), Error> {
        trace!("fs:readdir with ino {:?} fh {:?} offset {:?}", parent, fh, offset);
        self.readdir_impl(parent, fh, offset, false, reply).await
    }

    pub async fn readdirplus<R: DirectoryReplier + Send + Sync>(
        &self,
        parent: INodeNo,
        fh: fuser::FileHandle,
        offset: u64,
        reply: R,
    ) -> Result<(), Error> {
        trace!("fs:readdirplus with ino {:?} fh {:?} offset {:?}", parent, fh, offset);
        self.readdir_impl(parent, fh, offset, true, reply).await
    }

    async fn readdir_impl<R: DirectoryReplier + Send + Sync>(
        &self,
        parent: INodeNo,
        fh: fuser::FileHandle,
        offset: u64,
        is_readdirplus: bool,
        mut reply: R,
    ) -> Result<(), Error> {
        let adder: AddDirEntry = Box::new(move |information, name, offset, generation| {
            if reply.add(DirectoryEntry {
                ino: information.ino(),
                offset,
                name,
                attr: self.make_attr(&information),
                generation: Generation(generation),
                ttl: information.validity(),
            }) {
                AddDirEntryResult::ReplyBufferFull
            } else {
                AddDirEntryResult::EntryAdded
            }
        });

        self.metablock
            .readdir(parent, fh, offset, is_readdirplus, adder)
            .await?;
        Ok(())
    }

    pub async fn fsync(&self, _ino: INodeNo, fh: fuser::FileHandle, _datasync: bool) -> Result<(), Error> {
        let file_handle = {
            let file_handles = self.file_handles.read().await;
            match file_handles.get(&fh) {
                Some(handle) => handle.clone(),
                None => return Err(err!(Errno::EBADF, "invalid file handle")),
            }
        };
        logging::record_name(file_handle.file_name());
        let _lifecycle = file_handle.lifecycle.write().await;
        let mut state = file_handle.state.lock().await;
        match &mut *state {
            FileHandleState::Read { .. } => {
                return Ok(());
            }
            FileHandleState::Write { state, .. } => {
                state.commit(self, file_handle.clone(), fh).await.map_err(|e|
                    // According to the `fsync` man page we should return ENOSPC instead of EFBIG if it's a
                    // space-related failure.
                    if e.to_errno().code() == Errno::EFBIG.code() { err!(Errno::ENOSPC, source:e, "object too big") } else { e }
                )?;
            }
        };
        Ok(())
    }

    pub async fn flush(
        &self,
        ino: INodeNo,
        fh: fuser::FileHandle,
        _lock_owner: LockOwner,
        pid: u32,
    ) -> Result<(), Error> {
        // For read-handles:
        // Flush simply records the handle's state as flushed, and is functionally
        // no-op if called more than once.
        //
        // For write-handles:
        // We generally want to complete the upload when users close a file
        // descriptor (and flush is invoked), so that we can notify them of the outcome. However,
        // since different file descriptors can point to the same file handle, flush can be invoked
        // multiple times on a file handle. Any future flushes will be functionally no-op once the
        // object has been uploaded to S3, however any following write requests to the handle would
        // fail.
        //
        // While we cannot avoid this issue in the general case, we want to support common usage
        // patterns, in particular:
        // * commands like `touch` and `dd` duplicate a file descriptor immediately after open,
        //   close (flush) the original one, and then start writing on the duplicate. We support
        //   these cases by only completing the upload on flush when some bytes have been written.
        // * a `fork` on a process with open file descriptors will duplicate them for the child
        //   process. In many cases, the child will then immediately close (flush) the duplicated
        //   file descriptors. We will not complete the upload if we can detect that the process
        //   invoking flush is different from the one that originally opened the file.
        // In these cases, Flush also records the handle's state as flushed, and attaches a
        // PendingUploadHook to the handle which can then be completed by a following Release or
        // (a newer) Open request to sync the state to S3.
        let file_handle = {
            let file_handles = self.file_handles.read().await;
            match file_handles.get(&fh) {
                Some(handle) => handle.clone(),
                None => return Err(err!(Errno::EBADF, "invalid file handle")),
            }
        };
        logging::record_name(file_handle.file_name());
        let _lifecycle = file_handle.lifecycle.write().await;
        let mut state = file_handle.state.lock().await;
        match &mut *state {
            FileHandleState::Read { flushed, .. } => {
                self.metablock.flush_reader(ino, fh).await?;
                *flushed = true;
            }
            FileHandleState::Write { state, flushed, .. } => {
                state
                    .complete(self, file_handle.clone(), pid, file_handle.open_pid, fh)
                    .await?;
                *flushed = true;
            }
        }
        Ok(())
    }

    /// Release a file handle.
    ///
    /// Note that errors won't actually be seen by the user because `release` is async,
    /// but will still be returned here and logged by [`S3FuseFilesystem`].
    pub async fn release(
        &self,
        ino: INodeNo,
        fh: fuser::FileHandle,
        _flags: i32,
        _lock_owner: Option<LockOwner>,
        _flush: bool,
    ) -> Result<(), Error> {
        trace!("fs:release with ino {:?} fh {:?}", ino, fh);
        let file_handle = {
            let mut file_handles = self.file_handles.write().await;
            file_handles
                .remove(&fh)
                .ok_or_else(|| err!(Errno::EBADF, "invalid file handle"))?
        };
        logging::record_name(file_handle.file_name());

        let _lifecycle = file_handle.lifecycle.write().await;
        match &*file_handle.state.lock().await {
            FileHandleState::Read { .. } => {
                metrics::gauge!("fs.current_handles", "type" => "read").decrement(1.0);
                self.metablock.finish_reading(file_handle.ino, fh).await?;
                return Ok(());
            }
            FileHandleState::Write { .. } => {}
        };

        // In most cases, this handle should have been flushed (closed) previously and hence already
        // have a PendingUploadHook attached. However, there can be edge cases where a user application
        // might terminate unexpectedly without closing the handle, where the Kernel would directly
        // send a Release on handle's reference counter dropping to 0.
        // To support this case, Release will "flush" the handle first, and create a PendingUploadHook
        // here and attach it as part of the flushing process.
        //
        // In all other cases, this hook will be discarded unused; and the original hook will be
        // completed (if it's not already) to upload data to S3, and mark the file handle closed
        // and the inode "Remote".
        let pending_upload_hook = PendingUploadHook::new(self.metablock.clone(), file_handle.clone(), fh);
        self.metablock
            .release_writer(ino, fh, pending_upload_hook, &file_handle.location)
            .await?;

        metrics::gauge!("fs.current_handles", "type" => "write").decrement(1.0);
        Ok(())
    }

    pub async fn rmdir(&self, parent_ino: INodeNo, name: &OsStr) -> Result<(), Error> {
        if let Some(err) = self.read_only_error() {
            return Err(err);
        }
        self.metablock.rmdir(parent_ino, name).await?;
        Ok(())
    }

    pub async fn releasedir(&self, _ino: INodeNo, fh: fuser::FileHandle, _flags: i32) -> Result<(), Error> {
        self.metablock.releasedir(fh).await?;
        Ok(())
    }

    pub async fn unlink(&self, parent_ino: INodeNo, name: &OsStr) -> Result<(), Error> {
        if let Some(err) = self.read_only_error() {
            return Err(err);
        }
        if !self.config.allow_delete {
            return Err(err!(
                Errno::EPERM,
                "Deletes are disabled. Use '--allow-delete' mount option to enable it."
            ));
        }
        Ok(self.metablock.unlink(parent_ino, name).await?)
    }

    pub async fn statfs(&self, _ino: INodeNo) -> Result<StatFs, Error> {
        const FREE_BLOCKS: u64 = u64::MAX / 1024;
        const FREE_INODES: u64 = u64::MAX / 1024;

        let reply = StatFs {
            free_blocks: FREE_BLOCKS,
            available_blocks: FREE_BLOCKS,
            free_inodes: FREE_INODES,
            total_blocks: FREE_BLOCKS,
            total_inodes: FREE_INODES,
            ..Default::default()
        };
        Ok(reply)
    }

    pub async fn rename(
        &self,
        old_parent_ino: INodeNo,
        old_name: &OsStr,
        new_parent_ino: INodeNo,
        new_name: &OsStr,
        flags: RenameFlags,
    ) -> Result<(), Error> {
        trace!(
            %old_parent_ino,
            ?old_name,
            %new_parent_ino,
            ?new_name,
            "fs:rename with flags {:#b}",
            flags,
        );
        if let Some(err) = self.read_only_error() {
            return Err(err);
        }

        let overwrites_allowed: bool;
        #[cfg(target_os = "linux")]
        {
            if flags.contains(RenameFlags::RENAME_EXCHANGE) {
                return Err(err!(Errno::EINVAL, "flag RENAME_EXCHANGE is not supported"));
            }
            if flags.contains(RenameFlags::RENAME_WHITEOUT) {
                return Err(err!(Errno::EINVAL, "flag RENAME_WHITEOUT is not supported"));
            }
            // Allow overwriting rename if a) allow_overwrites is set [tested before] and b) the RENAME_NOREPLACE flag is not set
            overwrites_allowed = self.config.allow_overwrite && !flags.contains(RenameFlags::RENAME_NOREPLACE);
        }
        #[cfg(not(target_os = "linux"))]
        {
            overwrites_allowed = self.config.allow_overwrite;
        }

        self.metablock
            .rename(old_parent_ino, old_name, new_parent_ino, new_name, overwrites_allowed)
            .await?;
        tracing::trace!("rename complete");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::memory::CandidateSize;
    use crate::prefetch::Prefetcher;
    use crate::s3::{Bucket, S3Path};
    use crate::{InMemoryMetadata, Superblock, SuperblockConfig};

    use fuser::FileType;
    use futures::executor::ThreadPool;
    use futures::poll;
    use mountpoint_s3_client::error::ObjectClientError;
    use mountpoint_s3_client::failure_client::{
        CountdownFailureClient, CountdownFailureConfig, countdown_failure_client,
    };
    use mountpoint_s3_client::mock_client::{MockBucket, MockClient, MockClientError, MockObject};
    use mountpoint_s3_client::types::{ETag, GetObjectParams, HeadObjectParams};
    use std::pin::pin;
    use test_case::{test_case, test_matrix};

    #[tokio::test]
    async fn independent_readers_progress_while_another_reader_waits() {
        use futures::{pin_mut, poll};
        use std::task::Poll;

        let fs = setup_mock_fs_with_config(
            "parallel",
            S3FilesystemConfig {
                max_read_streams: 2,
                ..Default::default()
            },
        );
        let dir = fs.lookup(INodeNo::ROOT, "dir1".as_ref()).await.unwrap();
        let file = fs.lookup(dir.attr.ino, "parallel1.txt".as_ref()).await.unwrap();
        let ino = file.attr.ino;
        let fh = fs.open(ino, OpenFlags::empty(), 1).await.unwrap().fh;
        let handle = fs.file_handles.read().await.get(&fh).unwrap().clone();
        let stream = {
            let mut state = handle.state.lock().await;
            let FileHandleState::Read { request, .. } = &mut *state else {
                panic!("read handle expected")
            };
            request.get(1, &fs.prefetcher)
        };
        let blocked = stream.lock().await;
        let first = fs.read_with_reader(ino, fh, 0, 15, 0, None, 1);
        pin_mut!(first);
        assert!(matches!(poll!(&mut first), Poll::Pending));
        // Reader one holds the lifecycle lock while waiting for its own stream. Reader two
        // must still complete through the real filesystem read path.
        let second = tokio::time::timeout(Duration::from_secs(5), fs.read_with_reader(ino, fh, 0, 15, 0, None, 2))
            .await
            .expect("independent reader blocked")
            .unwrap();
        assert_eq!(&second[..], &[0xa1; 15]);
        let flush = fs.flush(ino, fh, LockOwner(0), 1);
        pin_mut!(flush);
        assert!(
            matches!(poll!(&mut flush), Poll::Pending),
            "flush must wait for in-flight reads"
        );
        drop(blocked);
        assert_eq!(&first.await.unwrap()[..], &[0xa1; 15]);
        flush.await.unwrap();
        assert_eq!(
            &fs.read_with_reader(ino, fh, 0, 15, 0, None, 2).await.unwrap()[..],
            &[0xa1; 15]
        );
        fs.release(ino, fh, 0, None, true).await.unwrap();
    }

    #[tokio::test]
    async fn default_configuration_reuses_one_stream_across_reader_ids() {
        let fs = setup_mock_fs_with_config("single", Default::default());
        let dir = fs.lookup(INodeNo::ROOT, "dir1".as_ref()).await.unwrap();
        let file = fs.lookup(dir.attr.ino, "single1.txt".as_ref()).await.unwrap();
        let fh = fs.open(file.attr.ino, OpenFlags::empty(), 1).await.unwrap().fh;
        let handle = fs.file_handles.read().await.get(&fh).unwrap().clone();
        let mut state = handle.state.lock().await;
        let FileHandleState::Read { request, .. } = &mut *state else {
            panic!("read handle expected")
        };
        let first = request.get(1, &fs.prefetcher);
        assert!(Arc::ptr_eq(&first, &request.get(2, &fs.prefetcher)));
        assert!(Arc::ptr_eq(&first, &request.get(0, &fs.prefetcher)));
    }

    #[tokio::test]
    async fn reader_streams_reuse_idle_slots_without_evicting_active_reads() {
        let fs = setup_mock_fs_with_config(
            "streams",
            S3FilesystemConfig {
                max_read_streams: 2,
                ..Default::default()
            },
        );
        let dir = fs.lookup(INodeNo::ROOT, "dir1".as_ref()).await.unwrap();
        let file = fs.lookup(dir.attr.ino, "streams1.txt".as_ref()).await.unwrap();
        let fh = fs.open(file.attr.ino, OpenFlags::empty(), 1).await.unwrap().fh;
        let handle = fs.file_handles.read().await.get(&fh).unwrap().clone();
        let mut state = handle.state.lock().await;
        let FileHandleState::Read { request, .. } = &mut *state else {
            panic!("read handle expected")
        };
        let first = request.get(1, &fs.prefetcher);
        let second = request.get(2, &fs.prefetcher);
        assert!(!Arc::ptr_eq(&first, &second));
        assert!(Arc::ptr_eq(&first, &request.get(1, &fs.prefetcher)));
        let overflow = request.get(3, &fs.prefetcher);
        assert!(Arc::ptr_eq(&overflow, &first) || Arc::ptr_eq(&overflow, &second));
        drop(overflow);
        let old_second = Arc::downgrade(&second);
        drop(second);
        let third = request.get(3, &fs.prefetcher);
        assert!(
            old_second.upgrade().is_none(),
            "idle stream must be evicted before replacement"
        );
        assert!(!Arc::ptr_eq(&first, &third));
        assert!(Arc::ptr_eq(&first, &request.get(1, &fs.prefetcher)));
    }

    #[tokio::test]
    async fn test_open_with_corrupted_sse() {
        let bucket = Bucket::new("bucket").unwrap();
        let client = Arc::new(
            MockClient::config()
                .bucket(bucket.to_string())
                .enable_backpressure(true)
                .initial_read_window_size(1024 * 1024)
                .part_size(1024 * 1024)
                .build(),
        );
        // Create "dir1" in the client to avoid creating it locally
        client.add_object("dir1/file1.bin", MockObject::constant(0xa1, 15, ETag::for_tests()));

        let runtime = Runtime::new(ThreadPool::builder().pool_size(1).create().unwrap());
        let pool = PagedPool::config()
            .with_candidate_sizes([CandidateSize::new(32)])
            .with_minimum_memory_limit()
            .build();
        let prefetcher_builder = Prefetcher::default_builder(client.clone());
        let server_side_encryption =
            ServerSideEncryption::new(Some("aws:kms".to_owned()), Some("some_key_alias".to_owned()));
        let fs_config = S3FilesystemConfig {
            server_side_encryption,
            ..Default::default()
        };
        let superblock = Superblock::new(
            InMemoryMetadata::new(client.mock_bucket().clone()),
            S3Path::new(bucket, Default::default()),
            SuperblockConfig {
                cache_config: fs_config.cache_config.clone(),
                s3_personality: fs_config.s3_personality,
            },
        );
        let mut fs = S3Filesystem::new(client, prefetcher_builder, pool, runtime, superblock, fs_config);

        // Lookup inode of the dir1 directory
        let entry = fs.lookup(INodeNo::ROOT, "dir1".as_ref()).await.unwrap();
        assert_eq!(entry.attr.kind, FileType::Directory);
        let dir_ino = entry.attr.ino;

        // Open a file for write in "dir1" before corruption
        let dentry = fs
            .mknod(dir_ino, "file2.bin".as_ref(), libc::S_IFREG | libc::S_IRWXU, 0, 0)
            .await
            .unwrap();
        assert_eq!(dentry.attr.size, 0);
        fs.open(dentry.attr.ino, OpenFlags::O_WRONLY, 0)
            .await
            .expect("open before the corruption should succeed");

        // Open a file for write in "dir1" after corruption
        fs.uploader
            .corrupt_sse(Some("aws:kmr".to_owned()), Some("some_key_alias".to_owned()));
        let dentry = fs
            .mknod(dir_ino, "file3.bin".as_ref(), libc::S_IFREG | libc::S_IRWXU, 0, 0)
            .await
            .unwrap();
        assert_eq!(dentry.attr.size, 0);
        let err = fs
            .open(dentry.attr.ino, OpenFlags::O_WRONLY, 0)
            .await
            .expect_err("open after the corruption should fail");
        assert_eq!(i32::from(err.errno), libc::EIO);
        assert_eq!(
            format!("{err}"),
            "put failed to start: SSE settings corrupted: Checksum mismatch. expected: Crc32c(752912206), actual: Crc32c(1265531471)"
        );
    }

    /// Whether the file that a test writes exists in S3 before.
    #[derive(Debug, Clone, Copy)]
    enum TestFile {
        New,
        Existing,
    }

    /// The entry of the file that a test writes, which is a new file or the object of `setup_mock_client`.
    async fn test_file_entry<Client>(test_name: &str, fs: &S3Filesystem<Client>, file: TestFile) -> Entry
    where
        Client: ObjectClient + Clone + Send + Sync + 'static,
    {
        match file {
            TestFile::New => setup_file(test_name, fs).await,
            TestFile::Existing => {
                let dir_ino = fs.lookup(INodeNo::ROOT, "dir1".as_ref()).await.unwrap().attr.ino;
                fs.lookup(dir_ino, format!("{test_name}1.txt").as_ref()).await.unwrap()
            }
        }
    }

    /// A failed open for writing leaves the file as it is in S3. A new file no longer exists. An
    /// existing object can be read.
    #[test_case(TestFile::New; "new file")]
    #[test_case(TestFile::Existing; "existing object")]
    #[tokio::test]
    async fn test_failed_open_for_writing_releases_the_file(file: TestFile) {
        let test_name = "test_failed_open_for_writing_releases_the_file";
        let mut fs = setup_mock_fs(test_name, true, false);
        let ino = test_file_entry(test_name, &fs, file).await.attr.ino;

        // Make starting the upload fail.
        fs.uploader
            .corrupt_sse(Some("aws:kmr".to_owned()), Some("some_key_alias".to_owned()));
        fs.open(ino, OpenFlags::O_WRONLY | OpenFlags::O_TRUNC, 0)
            .await
            .expect_err("open should fail to start the upload");

        match file {
            TestFile::New => {
                let err = fs
                    .getattr(ino)
                    .await
                    .expect_err("a file that was never uploaded should not exist");
                assert_eq!(i32::from(err.errno), libc::ENOENT);
            }
            TestFile::Existing => {
                fs.open(ino, OpenFlags::empty(), 0)
                    .await
                    .expect("open for reading should succeed");
            }
        }
    }

    #[tokio::test]
    async fn test_open_after_close_without_release() {
        let test_name = "test_open_after_close_without_release";
        let fs = setup_mock_fs(test_name, true, false);
        let dentry = setup_file(test_name, &fs).await;

        let fd = fs
            .open(dentry.attr.ino, OpenFlags::O_WRONLY, 0)
            .await
            .expect("open a local file should succeed");

        // Using `OpenFlags::empty()` which defaults to 0 and maps to O_RDONLY
        fs.open(dentry.attr.ino, OpenFlags::empty(), 123)
            .await
            .expect_err("open for reading should fail if file is open for writing");

        fs.open(dentry.attr.ino, OpenFlags::O_WRONLY | OpenFlags::O_TRUNC, 123)
            .await
            .expect_err("open for writing again should fail if file is already open for writing");

        fs.flush(dentry.attr.ino, fd.fh, fuser::LockOwner(0), 123)
            .await
            .expect("flush should succeed");

        fs.open(dentry.attr.ino, OpenFlags::O_WRONLY | OpenFlags::O_TRUNC, 123)
            .await
            .expect("re-open for a released handle should succeed");
    }

    #[tokio::test]
    async fn test_open_after_close_without_release_append_mode() {
        let test_name = "test_open_after_close_without_release_append_mode";
        let fs = setup_mock_fs(test_name, true, true);
        let dentry = setup_file(test_name, &fs).await;

        let fd = fs
            .open(dentry.attr.ino, OpenFlags::O_WRONLY, 0)
            .await
            .expect("open a local file should succeed");

        // Using `OpenFlags::empty()` which defaults to 0 and maps to O_RDONLY
        fs.open(dentry.attr.ino, OpenFlags::empty(), 123)
            .await
            .expect_err("open for reading should fail if file is open for writing");

        fs.open(dentry.attr.ino, OpenFlags::O_WRONLY | OpenFlags::O_TRUNC, 123)
            .await
            .expect_err("open for writing again should fail if file is already open for writing");

        fs.flush(dentry.attr.ino, fd.fh, fuser::LockOwner(0), 123)
            .await
            .expect("flush should succeed");

        fs.open(dentry.attr.ino, OpenFlags::O_WRONLY | OpenFlags::O_TRUNC, 123)
            .await
            .expect("re-open for a released handle should succeed");
    }

    #[tokio::test]
    async fn test_open_after_close_with_release() {
        let test_name = "test_open_after_close_with_release";
        let fs = setup_mock_fs(test_name, true, false);
        let dentry = setup_file(test_name, &fs).await;

        let fd = fs
            .open(dentry.attr.ino, OpenFlags::O_WRONLY, 0)
            .await
            .expect("open a local file should succeed");

        fs.flush(dentry.attr.ino, fd.fh, fuser::LockOwner(0), 123)
            .await
            .expect("flush should succeed");
        fs.release(dentry.attr.ino, fd.fh, 0, Some(fuser::LockOwner(0)), false)
            .await
            .expect("release for a flushed handle should succeed");

        fs.open(dentry.attr.ino, OpenFlags::O_WRONLY | OpenFlags::O_TRUNC, 123)
            .await
            .expect("re-open for a released file should succeed");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 10)]
    async fn test_open_after_close_with_concurrent_release() {
        let test_name = "test_open_after_close_with_release";
        let fs_orig = setup_mock_fs(test_name, true, false);
        let fs = Arc::new(fs_orig);
        let dentry = setup_file(test_name, &fs).await;

        let fd = fs
            .open(dentry.attr.ino, OpenFlags::O_WRONLY, 0)
            .await
            .expect("open a local file should succeed");

        fs.flush(dentry.attr.ino, fd.fh, fuser::LockOwner(0), 123)
            .await
            .expect("flush should succeed");

        let (fs1, fs2) = (fs.clone(), fs.clone());
        let (ino1, ino2) = (dentry.attr.ino, dentry.attr.ino);
        let fh = fd.fh;

        let (fd2_result, release_result) = tokio::join!(
            tokio::spawn(async move { fs1.open(ino2, OpenFlags::O_WRONLY | OpenFlags::O_TRUNC, 123).await }),
            tokio::spawn(async move { fs2.release(ino1, fh, 0, Some(fuser::LockOwner(0)), false).await })
        );

        release_result
            .unwrap()
            .expect("release for a flushed handle should succeed");
        fd2_result.unwrap().expect("re-open for a released file should succeed");
    }

    #[tokio::test]
    async fn test_open_after_release_without_close() {
        let test_name = "test_open_after_release_without_close";
        let fs = setup_mock_fs(test_name, true, false);
        let dentry = setup_file(test_name, &fs).await;

        let fd = fs
            .open(dentry.attr.ino, OpenFlags::O_WRONLY, 0)
            .await
            .expect("open a local file should succeed");

        fs.release(dentry.attr.ino, fd.fh, 0, Some(fuser::LockOwner(0)), false)
            .await
            .expect("release for a flushed handle should succeed");

        fs.open(dentry.attr.ino, OpenFlags::O_WRONLY | OpenFlags::O_TRUNC, 123)
            .await
            .expect("re-open for a released file should succeed");
    }

    #[tokio::test]
    async fn test_open_after_close_after_write() {
        let test_name = "test_open_after_close_after_write";
        let fs = setup_mock_fs(test_name, true, false);
        let dentry = setup_file(test_name, &fs).await;

        let fd = fs
            .open(dentry.attr.ino, OpenFlags::O_WRONLY, 0)
            .await
            .expect("open for a local file should succeed");
        fs.write(
            dentry.attr.ino,
            fd.fh,
            0,
            "hello world".as_ref(),
            fuser::WriteFlags::empty(),
            0,
            Some(fuser::LockOwner(0)),
        )
        .await
        .expect("write should succeed");
        fs.flush(dentry.attr.ino, fd.fh, fuser::LockOwner(0), 123)
            .await
            .expect("flush should succeed");

        fs.open(dentry.attr.ino, OpenFlags::O_WRONLY | OpenFlags::O_TRUNC, 123)
            .await
            .expect("re-open for a released file should succeed");
    }

    #[tokio::test]
    async fn test_open_after_fsync_after_write() {
        let test_name = "test_open_after_close_after_write";
        let fs = setup_mock_fs(test_name, true, false);
        let dentry = setup_file(test_name, &fs).await;

        let fd = fs
            .open(dentry.attr.ino, OpenFlags::O_WRONLY, 0)
            .await
            .expect("open for a local file should succeed");
        fs.write(
            dentry.attr.ino,
            fd.fh,
            0,
            "hello world".as_ref(),
            fuser::WriteFlags::empty(),
            0,
            Some(fuser::LockOwner(0)),
        )
        .await
        .expect("write should succeed");
        fs.fsync(dentry.attr.ino, fd.fh, true)
            .await
            .expect("fsync should succeed");

        fs.open(dentry.attr.ino, OpenFlags::O_WRONLY | OpenFlags::O_TRUNC, 123)
            .await
            .expect("re-open for a released file should succeed");
    }

    /// Size of `key` in the mock bucket, panicking if it does not exist.
    async fn object_size(client: &MockClient, key: &str) -> u64 {
        client
            .head_object("bucket", key, &HeadObjectParams::new())
            .await
            .expect("object should exist")
            .size
    }

    /// Full contents of `key` in the mock bucket, panicking if it does not exist.
    async fn object_content(client: &MockClient, key: &str) -> Vec<u8> {
        client
            .get_object("bucket", key, &GetObjectParams::new())
            .await
            .expect("object should exist")
            .collect()
            .await
            .expect("collect should succeed")
            .to_vec()
    }

    const APPENDED_CONTENT: &[u8] = b"appended";
    const RACING_CONTENT: &[u8] = b"written by another client";

    /// Assert that closing a handle whose append was rejected keeps reporting the failure, and that
    /// the racing writer's content survives. On `close` the kernel sends `flush` and then `release`,
    /// so a real application sees this path rather than the `fsync` that first surfaced the error.
    async fn assert_close_reports_failure(
        fs: &S3Filesystem<MockClient>,
        client: &MockClient,
        ino: INodeNo,
        fh: fuser::FileHandle,
        key: &str,
    ) {
        let err = fs
            .flush(ino, fh, fuser::LockOwner(0), 0)
            .await
            .expect_err("flush should keep reporting the failed upload");
        assert_eq!(i32::from(err.to_errno()), libc::EIO);

        fs.release(ino, fh, 0, Some(fuser::LockOwner(0)), false)
            .await
            .expect("release should tear the handle down");

        assert_eq!(object_content(client, key).await, RACING_CONTENT);
    }

    #[tokio::test]
    async fn test_append_to_existing_empty_object_is_conditional() {
        let test_name = "test_append_to_existing_empty_object_is_conditional";
        let client = setup_mock_client(test_name);
        let fs = setup_fs_with_client(
            client.clone(),
            client.mock_bucket(),
            S3FilesystemConfig {
                incremental_upload: true,
                ..Default::default()
            },
        );

        // Seed an existing, empty object and look it up so the inode carries its ETag.
        let name = format!("{test_name}-empty.txt");
        let key = format!("dir1/{name}");
        client.add_object(&key, MockObject::from([]));
        let dir_ino = fs.lookup(INodeNo::ROOT, "dir1".as_ref()).await.unwrap().attr.ino;
        let file_ino = fs.lookup(dir_ino, name.as_ref()).await.unwrap().attr.ino;

        // Open for append without `O_TRUNC`, so the handle keeps the object's ETag.
        let fd = fs
            .open(file_ino, OpenFlags::O_WRONLY, 0)
            .await
            .expect("open for writing should succeed");

        // Another writer replaces the object, invalidating the ETag the handle holds.
        client.add_object(&key, MockObject::from(RACING_CONTENT));

        // The write is buffered locally, so the precondition is only evaluated on the flush.
        fs.write(
            file_ino,
            fd.fh,
            0,
            APPENDED_CONTENT,
            fuser::WriteFlags::empty(),
            0,
            None,
        )
        .await
        .expect("buffering a write should succeed");
        let err = fs
            .fsync(file_ino, fd.fh, false)
            .await
            .expect_err("appending to a replaced object should fail");
        assert_eq!(i32::from(err.to_errno()), libc::EIO);

        assert_close_reports_failure(&fs, &client, file_ino, fd.fh, &key).await;
    }

    #[tokio::test]
    async fn test_append_after_flushing_truncated_file_is_conditional() {
        let test_name = "test_append_after_flushing_truncated_file_is_conditional";
        let client = setup_mock_client(test_name);
        let fs = setup_fs_with_client(
            client.clone(),
            client.mock_bucket(),
            S3FilesystemConfig {
                allow_overwrite: true,
                incremental_upload: true,
                ..Default::default()
            },
        );
        // The pre-existing 15-byte object added by `setup_mock_client`.
        let (_dir_ino, file_ino) = lookup_dir_and_file(test_name, &fs).await;
        let key = format!("dir1/{test_name}1.txt");
        assert_eq!(object_size(&client, &key).await, 15);

        let fd = fs
            .open(file_ino, OpenFlags::O_WRONLY | OpenFlags::O_TRUNC, 0)
            .await
            .expect("open for truncating should succeed");

        // Flush without writing: replaces the object with an empty one, unconditionally, and the
        // stream restarts at offset 0 now holding the new object's ETag.
        fs.fsync(file_ino, fd.fh, false)
            .await
            .expect("first fsync should succeed");
        assert_eq!(object_size(&client, &key).await, 0);

        // Replace the object behind the file system's back, invalidating that ETag.
        client.add_object(&key, MockObject::from(RACING_CONTENT));

        fs.write(
            file_ino,
            fd.fh,
            0,
            APPENDED_CONTENT,
            fuser::WriteFlags::empty(),
            0,
            None,
        )
        .await
        .expect("buffering a write should succeed");
        let err = fs
            .fsync(file_ino, fd.fh, false)
            .await
            .expect_err("writing after the truncation was flushed should fail");
        assert_eq!(i32::from(err.to_errno()), libc::EIO);

        assert_close_reports_failure(&fs, &client, file_ino, fd.fh, &key).await;
    }

    /// A new file flushed before anything is written to it becomes an empty object, and the stream
    /// restarts at offset 0 now holding that object's ETag. A subsequent write must therefore be
    /// conditional, and must fail if a racing writer replaced the object in the meantime.
    #[test_case(true; "racing writer")]
    #[test_case(false; "no racing writer")]
    #[tokio::test]
    async fn test_append_after_flushing_empty_file(racing_writer: bool) {
        let test_name = "test_append_after_flushing_empty_file";
        let client = setup_mock_client(test_name);
        let fs = setup_fs_with_client(
            client.clone(),
            client.mock_bucket(),
            S3FilesystemConfig {
                incremental_upload: true,
                ..Default::default()
            },
        );
        let dentry = setup_file(test_name, &fs).await;
        let key = format!("dir1/{test_name}2.txt");

        let fd = fs
            .open(dentry.attr.ino, OpenFlags::O_WRONLY, 0)
            .await
            .expect("open for writing should succeed");

        // Flush without writing: uploads an empty object, and the stream restarts at offset 0
        // holding its ETag.
        fs.fsync(dentry.attr.ino, fd.fh, false)
            .await
            .expect("first fsync should succeed");
        assert_eq!(object_size(&client, &key).await, 0);

        if racing_writer {
            // Replace the object behind the file system's back, invalidating that ETag.
            client.add_object(&key, MockObject::from(RACING_CONTENT));
        }

        // The write is buffered locally, so the precondition is only evaluated on the flush.
        fs.write(
            dentry.attr.ino,
            fd.fh,
            0,
            APPENDED_CONTENT,
            fuser::WriteFlags::empty(),
            0,
            None,
        )
        .await
        .expect("buffering a write should succeed");
        let result = fs.fsync(dentry.attr.ino, fd.fh, false).await;

        if racing_writer {
            let err = result.expect_err("writing to a replaced object should fail");
            assert_eq!(i32::from(err.to_errno()), libc::EIO);

            assert_close_reports_failure(&fs, &client, dentry.attr.ino, fd.fh, &key).await;
        } else {
            result.expect("appending after a flush should succeed");

            fs.flush(dentry.attr.ino, fd.fh, fuser::LockOwner(0), 0)
                .await
                .expect("flush should succeed");
            fs.release(dentry.attr.ino, fd.fh, 0, Some(fuser::LockOwner(0)), false)
                .await
                .expect("release should succeed");

            assert_eq!(object_content(&client, &key).await, APPENDED_CONTENT);
        }
    }

    /// A failed commit of an incremental upload leaves the file as it is in S3. A new file no longer
    /// exists. An existing object keeps its size in S3.
    #[test_case(TestFile::New; "new file")]
    #[test_case(TestFile::Existing; "existing object")]
    #[tokio::test]
    async fn test_file_after_failed_commit(file: TestFile) {
        let test_name = "test_file_after_failed_commit";
        // Fail the first PutObject, which is the commit.
        let put_single_failures =
            HashMap::from([(1, ObjectClientError::ClientError(MockClientError("put failed".into())))]);
        let client = setup_mock_client(test_name);
        let failing_client = Arc::new(countdown_failure_client(
            client.clone(),
            CountdownFailureConfig {
                put_single_failures,
                ..Default::default()
            },
        ));
        let fs = setup_fs_with_client(
            failing_client,
            client.mock_bucket(),
            S3FilesystemConfig {
                incremental_upload: true,
                ..Default::default()
            },
        );
        let entry = test_file_entry(test_name, &fs, file).await;
        let ino = entry.attr.ino;

        let fd = fs
            .open(ino, OpenFlags::O_WRONLY, 0)
            .await
            .expect("open for writing should succeed");
        fs.write(
            ino,
            fd.fh,
            entry.attr.size,
            APPENDED_CONTENT,
            fuser::WriteFlags::empty(),
            0,
            None,
        )
        .await
        .expect("buffering a write should succeed");
        fs.fsync(ino, fd.fh, false)
            .await
            .expect_err("committing should fail when PutObject fails");

        let result = fs.getattr(ino).await;
        match file {
            TestFile::New => {
                let err = result.expect_err("a file that was never uploaded should not exist");
                assert_eq!(i32::from(err.to_errno()), libc::ENOENT);
            }
            TestFile::Existing => {
                let attr = result.expect("the object should still exist").attr;
                assert_eq!(attr.size, entry.attr.size);
            }
        }
    }

    /// A failed commit of a new file leaves the local directory that contains it, while another new
    /// file in it is still being written.
    #[tokio::test]
    async fn test_local_directory_after_failed_commit() {
        let test_name = "test_local_directory_after_failed_commit";
        // Fail the first PutObject, which is the commit.
        let put_single_failures =
            HashMap::from([(1, ObjectClientError::ClientError(MockClientError("put failed".into())))]);
        let client = setup_mock_client(test_name);
        let failing_client = Arc::new(countdown_failure_client(
            client.clone(),
            CountdownFailureConfig {
                put_single_failures,
                ..Default::default()
            },
        ));
        let fs = setup_fs_with_client(
            failing_client,
            client.mock_bucket(),
            S3FilesystemConfig {
                incremental_upload: true,
                ..Default::default()
            },
        );
        let dir_ino = fs
            .mkdir(INodeNo::ROOT, "dir".as_ref(), 0o755, 0)
            .await
            .expect("mkdir should succeed")
            .attr
            .ino;

        let mut fhs = Vec::new();
        for name in ["a.txt", "b.txt"] {
            let ino = fs
                .mknod(dir_ino, name.as_ref(), libc::S_IFREG | libc::S_IRWXU, 0, 0)
                .await
                .expect("mknod should succeed")
                .attr
                .ino;
            let fh = fs
                .open(ino, OpenFlags::O_WRONLY, 0)
                .await
                .expect("open for writing should succeed")
                .fh;
            fs.write(ino, fh, 0, APPENDED_CONTENT, fuser::WriteFlags::empty(), 0, None)
                .await
                .expect("buffering a write should succeed");
            fhs.push((ino, fh));
        }
        let (ino, fh) = fhs[1];
        fs.fsync(ino, fh, false)
            .await
            .expect_err("committing should fail when PutObject fails");

        fs.lookup(INodeNo::ROOT, "dir".as_ref())
            .await
            .expect("the local directory should still exist");
        fs.mknod(dir_ino, "c.txt".as_ref(), libc::S_IFREG | libc::S_IRWXU, 0, 0)
            .await
            .expect("creating a file in the local directory should succeed");
    }

    /// A `flush` from a process other than the opener commits an incremental upload and leaves it
    /// pending. An open then completes the pending upload, which has nothing left to upload. The
    /// opener's `close` succeeds, even when a HeadObject request after the commit would fail.
    #[tokio::test]
    async fn test_pending_append_after_commit() {
        let test_name = "test_pending_append_after_commit";
        // The first HeadObject is the check of the open for appending. Fail the second one, which a
        // restart of the request after the commit would send.
        let head_failures = HashMap::from([(2, ObjectClientError::ClientError(MockClientError("head failed".into())))]);
        let client = setup_mock_client(test_name);
        let failing_client = Arc::new(countdown_failure_client(
            client.clone(),
            CountdownFailureConfig {
                head_failures,
                ..Default::default()
            },
        ));
        let fs = setup_fs_with_client(
            failing_client,
            client.mock_bucket(),
            S3FilesystemConfig {
                incremental_upload: true,
                ..Default::default()
            },
        );
        let entry = test_file_entry(test_name, &fs, TestFile::Existing).await;
        let ino = entry.attr.ino;

        let fd = fs
            .open(ino, OpenFlags::O_WRONLY, 0)
            .await
            .expect("open for appending should succeed");
        fs.write(
            ino,
            fd.fh,
            entry.attr.size,
            APPENDED_CONTENT,
            fuser::WriteFlags::empty(),
            0,
            None,
        )
        .await
        .expect("buffering a write should succeed");
        fs.flush(ino, fd.fh, fuser::LockOwner(0), 123)
            .await
            .expect("a flush from another process should commit the appended data");

        fs.open(ino, OpenFlags::empty(), 456)
            .await
            .expect("open for reading should succeed");
        fs.flush(ino, fd.fh, fuser::LockOwner(0), 0)
            .await
            .expect("the opener's close should succeed");
    }

    /// A file system over a client that fails to complete the first upload if `upload_fails`. Returns
    /// it with the entry of a file before a write handle wrote it. A `flush` from a process other than
    /// the opener left the upload of the handle pending.
    async fn setup_pending_upload(
        test_name: &str,
        file: TestFile,
        upload_fails: bool,
    ) -> (
        S3Filesystem<Arc<CountdownFailureClient<MockClient>>>,
        Entry,
        fuser::FileHandle,
    ) {
        let put_failures = if upload_fails {
            // The upload writes the data once, then completes. Fail the completion.
            HashMap::from([(1, Ok((2, MockClientError("put failed".into()))))])
        } else {
            HashMap::new()
        };
        let client = setup_mock_client(test_name);
        let failing_client = Arc::new(countdown_failure_client(
            client.clone(),
            CountdownFailureConfig {
                put_failures,
                ..Default::default()
            },
        ));
        let fs = setup_fs_with_client(
            failing_client,
            client.mock_bucket(),
            S3FilesystemConfig {
                allow_delete: true,
                allow_overwrite: true,
                ..Default::default()
            },
        );
        let entry = test_file_entry(test_name, &fs, file).await;
        let ino = entry.attr.ino;

        let fd = fs
            .open(ino, OpenFlags::O_WRONLY | OpenFlags::O_TRUNC, 0)
            .await
            .expect("open for writing should succeed");
        fs.write(ino, fd.fh, 0, APPENDED_CONTENT, fuser::WriteFlags::empty(), 0, None)
            .await
            .expect("buffering a write should succeed");
        fs.flush(ino, fd.fh, fuser::LockOwner(0), 123)
            .await
            .expect("a flush from another process should leave the upload pending");
        (fs, entry, fd.fh)
    }

    fn open_flags(mode: ReadWriteMode) -> OpenFlags {
        match mode {
            ReadWriteMode::Read => OpenFlags::empty(),
            ReadWriteMode::Write => OpenFlags::O_WRONLY | OpenFlags::O_TRUNC,
        }
    }

    /// Use a handle opened on the file of `entry` after the pending upload of another handle failed.
    /// A reader sees the file as `entry` describes it.
    async fn assert_new_handle_works<Client>(
        fs: &S3Filesystem<Client>,
        entry: &Entry,
        fh: fuser::FileHandle,
        mode: ReadWriteMode,
    ) where
        Client: ObjectClient + Clone + Send + Sync + 'static,
    {
        let ino = entry.attr.ino;
        match mode {
            ReadWriteMode::Read => {
                let data = fs.read(ino, fh, 0, 4096, 0, None).await.expect("read should succeed");
                assert_eq!(data.len() as u64, entry.attr.size);
            }
            ReadWriteMode::Write => {
                fs.write(ino, fh, 0, RACING_CONTENT, fuser::WriteFlags::empty(), 0, None)
                    .await
                    .expect("write should succeed");
                fs.flush(ino, fh, fuser::LockOwner(0), 0)
                    .await
                    .expect("flush should upload the file");
            }
        }
    }

    /// An open completes the pending upload of a write handle. When the upload fails, the open
    /// proceeds with the file as it is in S3. The inode of a new file is stale. The opener of the
    /// write handle sees the failure when it closes the file.
    #[test_matrix([ReadWriteMode::Read, ReadWriteMode::Write], [TestFile::New, TestFile::Existing])]
    #[tokio::test]
    async fn test_open_after_failed_pending_upload(mode: ReadWriteMode, file: TestFile) {
        let test_name = "test_open_after_failed_pending_upload";
        let (fs, entry, fh) = setup_pending_upload(test_name, file, true).await;
        let ino = entry.attr.ino;

        let result = fs.open(ino, open_flags(mode), 0).await;
        match file {
            TestFile::New => {
                let err = result.expect_err("the inode of a file that was never uploaded should be stale");
                assert_eq!(i32::from(err.to_errno()), libc::ESTALE);
            }
            TestFile::Existing => {
                let new_fh = result.expect("open should succeed after the pending upload failed").fh;
                assert_new_handle_works(&fs, &entry, new_fh, mode).await;
            }
        }

        let err = fs
            .flush(ino, fh, fuser::LockOwner(0), 0)
            .await
            .expect_err("closing the file should report the failed upload");
        assert_eq!(i32::from(err.to_errno()), libc::EIO);
    }

    /// An open waits for the pending upload of a write handle. When an `fsync` of that handle fails
    /// to upload the file in the meantime, the open proceeds with the file as it is in S3.
    #[test_case(ReadWriteMode::Read; "read")]
    #[test_case(ReadWriteMode::Write; "write")]
    #[tokio::test]
    async fn test_open_waiting_for_failed_fsync(mode: ReadWriteMode) {
        let test_name = "test_open_waiting_for_failed_fsync";
        let (fs, entry, fh) = setup_pending_upload(test_name, TestFile::Existing, true).await;
        let ino = entry.attr.ino;

        // Hold the write handle. The open then waits for its pending upload until `fsync` has taken
        // the handle.
        let handle = fs.file_handles.read().await.get(&fh).cloned().unwrap();
        let handle_state = handle.state.lock().await;
        let mut open = pin!(fs.open(ino, open_flags(mode), 0));
        assert!(
            poll!(&mut open).is_pending(),
            "the open should wait for the pending upload"
        );
        drop(handle_state);
        fs.fsync(ino, fh, false)
            .await
            .expect_err("fsync should fail to upload the file");

        let new_fh = open
            .await
            .expect("open should succeed after the pending upload failed")
            .fh;
        assert_new_handle_works(&fs, &entry, new_fh, mode).await;
    }

    /// While an open waits for the pending upload of a write handle, another file is renamed onto the
    /// file. The rename waits for the upload too, then replaces the file. The opener of the write
    /// handle sees no failure, because the data is in S3.
    #[tokio::test]
    async fn test_rename_onto_file_with_pending_upload() {
        let test_name = "test_rename_onto_file_with_pending_upload";
        let (fs, entry, fh) = setup_pending_upload(test_name, TestFile::New, false).await;
        let ino = entry.attr.ino;
        let (dir_ino, _) = lookup_dir_and_file(test_name, &fs).await;
        let (src_name, dst_name) = (format!("{test_name}1.txt"), format!("{test_name}2.txt"));

        // Hold the write handle. The open and the rename then wait for its pending upload.
        let handle = fs.file_handles.read().await.get(&fh).cloned().unwrap();
        let handle_state = handle.state.lock().await;
        let mut open = pin!(fs.open(ino, OpenFlags::empty(), 0));
        assert!(
            poll!(&mut open).is_pending(),
            "the open should wait for the pending upload"
        );
        let mut rename = pin!(fs.rename(
            dir_ino,
            src_name.as_ref(),
            dir_ino,
            dst_name.as_ref(),
            RenameFlags::empty()
        ));
        assert!(
            poll!(&mut rename).is_pending(),
            "the rename should wait for the pending upload"
        );
        drop(handle_state);

        let (open_result, rename_result) = futures::join!(open, rename);
        open_result.expect("open should succeed after the upload");
        rename_result.expect("rename should succeed after the upload");
        fs.flush(ino, fh, fuser::LockOwner(0), 0)
            .await
            .expect("closing the file should succeed after the upload");
    }

    /// A rename that may not replace an existing file fails without completing the file's pending
    /// upload. The writer can still write.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn test_rename_noreplace_onto_file_with_pending_upload() {
        let test_name = "test_rename_noreplace_onto_file_with_pending_upload";
        let (fs, entry, fh) = setup_pending_upload(test_name, TestFile::New, false).await;
        let ino = entry.attr.ino;
        let (dir_ino, _) = lookup_dir_and_file(test_name, &fs).await;

        let err = fs
            .rename(
                dir_ino,
                format!("{test_name}1.txt").as_ref(),
                dir_ino,
                format!("{test_name}2.txt").as_ref(),
                RenameFlags::RENAME_NOREPLACE,
            )
            .await
            .expect_err("rename should fail because the destination exists");
        assert_eq!(i32::from(err.to_errno()), libc::EEXIST);
        fs.write(
            ino,
            fh,
            APPENDED_CONTENT.len() as u64,
            APPENDED_CONTENT,
            fuser::WriteFlags::empty(),
            0,
            None,
        )
        .await
        .expect("the writer should still write");
    }

    /// A rename of a file whose upload is pending completes the upload, then renames the uploaded file.
    #[tokio::test]
    async fn test_rename_file_with_pending_upload() {
        let test_name = "test_rename_file_with_pending_upload";
        let (fs, entry, fh) = setup_pending_upload(test_name, TestFile::Existing, false).await;
        let (dir_ino, _) = lookup_dir_and_file(test_name, &fs).await;
        let dst_name = format!("{test_name}3.txt");

        fs.rename(
            dir_ino,
            format!("{test_name}1.txt").as_ref(),
            dir_ino,
            dst_name.as_ref(),
            RenameFlags::empty(),
        )
        .await
        .expect("rename should succeed after the upload");
        let renamed = fs.lookup(dir_ino, dst_name.as_ref()).await.unwrap();
        assert_eq!(renamed.attr.size, APPENDED_CONTENT.len() as u64);
        let err = fs
            .write(
                entry.attr.ino,
                fh,
                APPENDED_CONTENT.len() as u64,
                APPENDED_CONTENT,
                fuser::WriteFlags::empty(),
                0,
                None,
            )
            .await
            .expect_err("the rename should invalidate the writer");
        assert_eq!(i32::from(err.to_errno()), libc::EBADF);
        fs.flush(entry.attr.ino, fh, fuser::LockOwner(0), 0)
            .await
            .expect("closing the file should succeed after the upload");
    }

    /// An unlink of a file whose upload is pending completes the upload, then deletes the file. The
    /// opener's `close` reports whether the upload failed.
    #[test_case(false; "upload succeeds")]
    #[test_case(true; "upload fails")]
    #[tokio::test]
    async fn test_unlink_file_with_pending_upload(upload_fails: bool) {
        let test_name = "test_unlink_file_with_pending_upload";
        let (fs, entry, fh) = setup_pending_upload(test_name, TestFile::Existing, upload_fails).await;
        let (dir_ino, _) = lookup_dir_and_file(test_name, &fs).await;
        let name = format!("{test_name}1.txt");

        fs.unlink(dir_ino, name.as_ref())
            .await
            .expect("unlink should succeed after the upload");
        let result = fs.flush(entry.attr.ino, fh, fuser::LockOwner(0), 0).await;
        assert_eq!(result.is_err(), upload_fails, "close should report a failed upload");
        let err = fs
            .lookup(dir_ino, name.as_ref())
            .await
            .expect_err("the file should be deleted");
        assert_eq!(i32::from(err.to_errno()), libc::ENOENT);
    }

    async fn setup_file<Client>(test_name: &str, fs: &S3Filesystem<Client>) -> Entry
    where
        Client: ObjectClient + Clone + Send + Sync + 'static,
    {
        // Lookup inode of the dir1 directory
        let entry = fs.lookup(INodeNo::ROOT, "dir1".as_ref()).await.unwrap();
        assert_eq!(entry.attr.kind, FileType::Directory);
        let dir_ino = entry.attr.ino;

        // Open a file for write in "dir1"
        let dentry = fs
            .mknod(
                dir_ino,
                format!("{}2.txt", test_name).as_ref(),
                libc::S_IFREG | libc::S_IRWXU,
                0,
                0,
            )
            .await
            .unwrap();
        assert_eq!(dentry.attr.size, 0);
        dentry
    }

    fn setup_mock_fs(test_name: &str, allow_overwrite: bool, incremental_upload: bool) -> S3Filesystem<MockClient> {
        setup_mock_fs_with_config(
            test_name,
            S3FilesystemConfig {
                allow_overwrite,
                incremental_upload,
                ..Default::default()
            },
        )
    }

    fn setup_mock_fs_with_config(test_name: &str, fs_config: S3FilesystemConfig) -> S3Filesystem<MockClient> {
        let client = setup_mock_client(test_name);
        setup_fs_with_client(client.clone(), client.mock_bucket(), fs_config)
    }

    /// A mock client for the bucket of the tests, which supports rename, with a 15-byte object at
    /// `dir1/{test_name}1.txt`.
    fn setup_mock_client(test_name: &str) -> MockClient {
        let client = MockClient::config()
            .bucket("bucket")
            .enable_backpressure(true)
            .initial_read_window_size(1024 * 1024)
            .part_size(1024 * 1024)
            .enable_rename(true)
            .build();
        // Create "dir1" in the client to avoid creating it locally
        client.add_object(
            &format!("dir1/{}1.txt", test_name),
            MockObject::constant(0xa1, 15, ETag::for_tests()),
        );
        client
    }

    /// A file system over `client` for object data and over `mock_bucket` for metadata, for the bucket
    /// of the tests.
    fn setup_fs_with_client<Client>(
        client: Client,
        mock_bucket: &Arc<MockBucket>,
        fs_config: S3FilesystemConfig,
    ) -> S3Filesystem<Client>
    where
        Client: ObjectClient + Clone + Send + Sync + 'static,
    {
        let runtime = Runtime::new(ThreadPool::builder().pool_size(10).create().unwrap());
        let pool = PagedPool::config()
            .with_candidate_sizes([CandidateSize::new(32)])
            .with_minimum_memory_limit()
            .build();
        let prefetcher_builder = Prefetcher::default_builder(client.clone());
        let superblock = Superblock::new(
            InMemoryMetadata::new(mock_bucket.clone()),
            S3Path::new(Bucket::new("bucket").unwrap(), Default::default()),
            SuperblockConfig {
                cache_config: fs_config.cache_config.clone(),
                s3_personality: fs_config.s3_personality,
            },
        );
        S3Filesystem::new(client, prefetcher_builder, pool, runtime, superblock, fs_config)
    }

    #[test_case(false, true)]
    #[test_case(true, false)]
    fn test_write_handle_limiter_follows_read_only(read_only: bool, expect_limiter: bool) {
        let fs = setup_mock_fs_with_config(
            "test_write_handle_limiter_follows_read_only",
            S3FilesystemConfig {
                read_only,
                ..Default::default()
            },
        );

        assert_eq!(fs.write_handle_limiter.is_some(), expect_limiter);
    }

    fn setup_read_only_fs(test_name: &str) -> S3Filesystem<MockClient> {
        setup_mock_fs_with_config(
            test_name,
            S3FilesystemConfig {
                read_only: true,
                allow_delete: true,
                allow_overwrite: true,
                ..Default::default()
            },
        )
    }

    /// Resolve `dir1` and the object inside it that `setup_mock_fs_with_config` creates.
    async fn lookup_dir_and_file<Client>(test_name: &str, fs: &S3Filesystem<Client>) -> (INodeNo, INodeNo)
    where
        Client: ObjectClient + Clone + Send + Sync + 'static,
    {
        let dir_ino = fs.lookup(INodeNo::ROOT, "dir1".as_ref()).await.unwrap().attr.ino;
        let file_ino = fs
            .lookup(dir_ino, format!("{test_name}1.txt").as_ref())
            .await
            .unwrap()
            .attr
            .ino;
        (dir_ino, file_ino)
    }

    #[tokio::test]
    async fn test_read_only_allows_reads() {
        let test_name = "test_read_only_allows_reads";
        let fs = setup_read_only_fs(test_name);
        let (_dir_ino, file_ino) = lookup_dir_and_file(test_name, &fs).await;

        let opened = fs
            .open(file_ino, OpenFlags::empty(), 0)
            .await
            .expect("open for read should succeed");
        let read = fs
            .read(file_ino, opened.fh, 0, 15, 0, None)
            .await
            .expect("read should succeed");
        assert_eq!(read.len(), 15);
    }

    #[test_case(OpenFlags::O_WRONLY)]
    #[test_case(OpenFlags::O_WRONLY | OpenFlags::O_TRUNC)]
    #[test_case(OpenFlags::O_RDWR)]
    #[test_case(OpenFlags::O_RDWR | OpenFlags::O_TRUNC)]
    #[tokio::test]
    async fn test_read_only_rejects_open_for_write(flags: OpenFlags) {
        let test_name = "test_read_only_rejects_open_for_write";
        let fs = setup_read_only_fs(test_name);
        let (_dir_ino, file_ino) = lookup_dir_and_file(test_name, &fs).await;

        let err = fs
            .open(file_ino, flags, 0)
            .await
            .expect_err("open for write should fail on a read-only mount");
        assert_eq!(i32::from(err.to_errno()), libc::EROFS);
    }

    #[test_case("setattr")]
    #[test_case("mknod")]
    #[test_case("mkdir")]
    #[test_case("unlink")]
    #[test_case("rmdir")]
    #[test_case("rename")]
    #[tokio::test]
    async fn test_read_only_rejects_mutations(op: &str) {
        let test_name = "test_read_only_rejects_mutations";
        let fs = setup_read_only_fs(test_name);
        let (dir_ino, file_ino) = lookup_dir_and_file(test_name, &fs).await;
        let file_name = format!("{test_name}1.txt");

        let result: Result<(), Error> = match op {
            "setattr" => fs.setattr(file_ino, None, None, Some(0), None).await.map(|_| ()),
            "mknod" => fs
                .mknod(dir_ino, "new.txt".as_ref(), libc::S_IFREG | libc::S_IRWXU, 0, 0)
                .await
                .map(|_| ()),
            "mkdir" => fs.mkdir(dir_ino, "new-dir".as_ref(), 0o755, 0).await.map(|_| ()),
            "unlink" => fs.unlink(dir_ino, file_name.as_ref()).await,
            "rmdir" => fs.rmdir(INodeNo::ROOT, "dir1".as_ref()).await,
            "rename" => {
                fs.rename(
                    dir_ino,
                    file_name.as_ref(),
                    dir_ino,
                    "renamed.txt".as_ref(),
                    RenameFlags::empty(),
                )
                .await
            }
            other => panic!("unknown operation {other}"),
        };

        let err = result.expect_err("operation should fail on a read-only mount");
        assert_eq!(i32::from(err.to_errno()), libc::EROFS);

        // Whatever was rejected must have left the tree alone.
        fs.lookup(dir_ino, file_name.as_ref())
            .await
            .expect("the original file should still be there");
        for name in ["new.txt", "new-dir", "renamed.txt"] {
            fs.lookup(dir_ino, name.as_ref())
                .await
                .expect_err("a rejected operation should not have created anything");
        }
    }

    /// Verifies that the limiter rejects opens for write past the configured cap with `ENOMEM`,
    /// and that releasing a handle re-opens a slot. Uses a deliberately tight `mem_limit` so the
    /// derived cap is small enough to exhaust quickly.
    #[tokio::test]
    async fn test_open_for_write_returns_enomem_when_cap_exhausted() {
        // Tunings chosen to derive a small, exact write-handle cap. With `mem_limit = 256 MiB`,
        // `additional_mem_reserved = max(mem_limit/8, 128 MiB) = 128 MiB`, and `part_size = 32 MiB`,
        // the formula `(mem_limit - additional_mem_reserved) / part_size` gives
        // `(256 - 128) / 32 = 4` concurrent writers.
        const MEM_LIMIT: usize = 256 * 1024 * 1024;
        const PART_SIZE: usize = 32 * 1024 * 1024;
        const EXPECTED_CAP: usize = 4;

        let test_name = "test_open_for_write_returns_enomem_when_cap_exhausted";
        let bucket = Bucket::new("bucket").unwrap();
        let client = MockClient::config()
            .bucket(bucket.to_string())
            .enable_backpressure(true)
            .initial_read_window_size(1024 * 1024)
            .part_size(PART_SIZE)
            .build();
        client.add_object(
            &format!("dir1/{}1.txt", test_name),
            MockObject::constant(0xa1, 15, ETag::for_tests()),
        );

        let runtime = Runtime::new(ThreadPool::builder().pool_size(2).create().unwrap());
        let pool = PagedPool::config()
            .with_candidate_sizes([CandidateSize::new(PART_SIZE)])
            .with_memory_limit(MEM_LIMIT)
            .build();
        let prefetcher_builder = Prefetcher::default_builder(client.clone());
        let fs_config = S3FilesystemConfig {
            allow_overwrite: true,
            ..Default::default()
        };
        let superblock = Superblock::new(
            InMemoryMetadata::new(client.mock_bucket().clone()),
            S3Path::new(bucket, Default::default()),
            SuperblockConfig {
                cache_config: fs_config.cache_config.clone(),
                s3_personality: fs_config.s3_personality,
            },
        );
        let fs = S3Filesystem::new(client, prefetcher_builder, pool, runtime, superblock, fs_config);

        // Sanity-check the derivation: tunings above must yield exactly `EXPECTED_CAP` writer slots.
        let cap = fs
            .write_handle_limiter
            .as_ref()
            .expect("limiter should exist when read_only is false")
            .max_concurrent_writes();
        assert_eq!(cap, EXPECTED_CAP);

        // Resolve the directory inode for mknod calls below.
        let dir_entry = fs.lookup(INodeNo::ROOT, "dir1".as_ref()).await.unwrap();
        let read_dir_ino = dir_entry.attr.ino;

        // Create more files than the write cap, then prove the cap holds.
        let mut files = Vec::new();
        for i in 0..(cap + 1) {
            let dentry = fs
                .mknod(
                    read_dir_ino,
                    format!("file{i}.bin").as_ref(),
                    libc::S_IFREG | libc::S_IRWXU,
                    0,
                    0,
                )
                .await
                .unwrap();
            files.push(dentry);
        }

        // Open up to the cap: all should succeed.
        let mut open_handles = Vec::new();
        for dentry in files.iter().take(cap) {
            let opened = fs
                .open(dentry.attr.ino, OpenFlags::O_WRONLY, 0)
                .await
                .expect("open within cap should succeed");
            open_handles.push(opened);
        }

        // The next open exceeds the cap → ENOMEM with the expected message.
        let err = fs
            .open(files[cap].attr.ino, OpenFlags::O_WRONLY, 0)
            .await
            .expect_err("opening past the cap should return ENOMEM");
        assert_eq!(i32::from(err.errno), libc::ENOMEM);
        let msg = format!("{err}");
        assert!(
            msg.contains("cannot open file for writing"),
            "unexpected error message: {msg}"
        );
        assert!(
            msg.contains(&cap.to_string()),
            "error message should reference cap of {cap}: {msg}"
        );

        // Re-opening the rejected file *before* freeing a slot still returns ENOMEM (no inode
        // state was mutated by the rejected open, and the cap is still full).
        let err = fs
            .open(files[cap].attr.ino, OpenFlags::O_WRONLY, 0)
            .await
            .expect_err("re-opening the rejected file while cap is full should still return ENOMEM");
        assert_eq!(i32::from(err.errno), libc::ENOMEM);

        // Locks in the fail-fast check order: when the cap is exhausted AND the target file
        // already has an active writer (open_handles[0] is still live for files[0]), the user
        // sees ENOMEM rather than EPERM. The cheap lock-free limiter check runs before the
        // inode-locked conflict check, so cap exhaustion wins. See the commit message for the
        // ordering rationale; flipping this order is a deliberate design change.
        let err = fs
            .open(files[0].attr.ino, OpenFlags::O_WRONLY, 0)
            .await
            .expect_err("opening an already-writing file at cap should return an error");
        assert_eq!(
            i32::from(err.errno),
            libc::ENOMEM,
            "limiter check should fire before inode-conflict check (got errno {})",
            i32::from(err.errno)
        );

        // Closing one of the open handles releases a slot.
        fs.flush(files[0].attr.ino, open_handles[0].fh, fuser::LockOwner(0), 0)
            .await
            .expect("flush should succeed");
        fs.release(files[0].attr.ino, open_handles[0].fh, 0, None, true)
            .await
            .expect("release should succeed");

        // The rejected file can now be opened cleanly. This validates that the ENOMEM rejection
        // didn't leave the inode in `LocalOpenForWriting` — the metablock acquires the slot
        // before mutating any state, so a rejection is fully reversible.
        let _opened_retry = fs
            .open(files[cap].attr.ino, OpenFlags::O_WRONLY, 0)
            .await
            .expect("retrying the previously-rejected file should succeed after a slot is freed");
    }
}
