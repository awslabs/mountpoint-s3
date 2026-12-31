//! The interface between the file system and the S3 data plane.
//!
//! A [DataClient] opens an [ObjectReader] for each file handle that reads an object and an
//! [ObjectWriter] for each file handle that writes one. Everything below this interface, such as
//! prefetching, caching, buffering and the S3 requests themselves, belongs to the implementation.
//! [PrefetchUploadClient] implements it with the [Prefetcher](crate::prefetch::Prefetcher) and
//! the [Uploader](crate::upload::Uploader) over an [ObjectClient](mountpoint_s3_client::ObjectClient).
//!
//! The calls a writer takes depend on its [WriteMode]:
//!
//! ```text
//!   WriteMode::Atomic:       open_writer -> write* -> complete
//!                            the object at the key changes only when the writer completes
//!
//!   WriteMode::Incremental:  open_writer -> write* -> (commit -> write*)* -> complete
//!                            a commit and the completion upload the data written before them;
//!                            later writes append after it
//! ```

use std::fmt;
use std::future::Future;

use mountpoint_s3_client::types::ETag;

use crate::checksums::ChecksummedBytes;
use crate::fs::error_metadata::ErrorMetadata;
use crate::memory::WriteHandleLimiter;
use crate::object::ObjectId;

mod prefetch_upload;
pub use prefetch_upload::{PrefetchReader, PrefetchUploadClient, UploadWriter};

#[cfg(any(test, feature = "mock"))]
mod in_memory;
#[cfg(any(test, feature = "mock"))]
pub use in_memory::{InMemoryData, InMemoryReader, InMemoryWriter};

/// Opens readers and writers over S3 objects for the file system.
pub trait DataClient: Send + Sync + 'static {
    /// Reads the data of one object.
    type Reader: ObjectReader;

    /// Writes the data of one object, either a new object or an append to an existing one.
    type Writer: ObjectWriter;

    /// Open a reader over `object` in `bucket`, which is `size` bytes long.
    ///
    /// Opening a reader sends no request: the first [ObjectReader::read_at] does.
    fn open_reader(&self, bucket: &str, object: ObjectId, size: u64) -> Self::Reader;

    /// Start writing the object at `key` in `bucket`, as `mode` says.
    fn open_writer(&self, bucket: &str, key: &str, mode: WriteMode) -> Result<Self::Writer, WriteError>;

    /// The limiter on the number of write handles open at once, if this client limits them.
    ///
    /// The file system takes a slot from it for each write handle it opens, before it changes the
    /// state of the file. It releases the slot when it drops the handle. Opening a write handle
    /// fails with `ENOMEM` when no slot is free.
    fn write_handle_limiter(&self) -> Option<&WriteHandleLimiter>;
}

/// How an [ObjectWriter] writes its object.
#[derive(Debug, Clone)]
pub enum WriteMode {
    /// Upload a new object, which replaces any existing object at the key when the writer
    /// completes.
    Atomic,
    /// Append to the object at the key. The value is the size and ETag of the object the append
    /// continues: the writer fails if the object no longer has that ETag. With `None`, the writer
    /// writes from offset 0 and creates the object, replacing any existing object at the key.
    Incremental(Option<(u64, ETag)>),
}

/// Reads the data of one object.
pub trait ObjectReader: Send + Sync {
    /// Read `len` bytes at `offset`.
    ///
    /// Returns fewer bytes only when the object ends first. Returns no bytes at or past its end. The
    /// implementation decides whether concurrent reads run in parallel or one after the other.
    fn read_at(&self, offset: u64, len: usize) -> impl Future<Output = Result<ChecksummedBytes, ReadError>> + Send;
}

/// Writes the data of one object.
///
/// Dropping a writer before it completes stops the upload. A writer opened with
/// [WriteMode::Atomic] then leaves the object at its key unchanged. An append keeps the data it has
/// already uploaded, which can be the start of the data written to it.
pub trait ObjectWriter: Send {
    /// Write `data` at `offset`, which must be the current [offset](Self::offset). Returns the
    /// number of bytes written.
    fn write(&mut self, offset: u64, data: &[u8]) -> impl Future<Output = Result<usize, WriteError>> + Send;

    /// Upload the data written so far. Later writes append after it. Uploading them fails if the
    /// object changed after the commit.
    ///
    /// Fails for a writer opened with [WriteMode::Atomic], whose object S3 only has once the writer
    /// completes.
    fn commit(&mut self) -> impl Future<Output = Result<(), WriteError>> + Send;

    /// Finish writing and return the ETag of the object.
    ///
    /// An append from an offset other than 0 that wrote no data since it was opened or committed
    /// sends no PutObject. It returns the ETag of the object it continues.
    fn complete(self) -> impl Future<Output = Result<ETag, WriteError>> + Send;

    /// The offset of the next write, which is the size of the object once the writer completes.
    fn offset(&self) -> u64;
}

/// The failures of a read that the file system reports differently.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ReadErrorKind {
    /// The object changed since the reader was opened.
    ObjectChanged,
    /// The data failed an integrity check.
    Integrity,
    /// Any other failure.
    Other,
}

/// Error from an [ObjectReader].
///
/// Its display and [source](std::error::Error::source) are those of the underlying error, which
/// the file system reports.
#[derive(Debug)]
pub struct ReadError {
    kind: ReadErrorKind,
    source: Box<dyn std::error::Error + Send + Sync + 'static>,
    metadata: Box<ErrorMetadata>,
}

impl ReadError {
    /// A new error of the given kind, caused by `source`, with the metadata to report in the event
    /// log.
    pub fn new(
        kind: ReadErrorKind,
        source: impl std::error::Error + Send + Sync + 'static,
        metadata: ErrorMetadata,
    ) -> Self {
        Self {
            kind,
            source: Box::new(source),
            metadata: Box::new(metadata),
        }
    }

    /// What kind of failure this is.
    pub fn kind(&self) -> ReadErrorKind {
        self.kind
    }

    /// The metadata to report in the event log.
    pub fn metadata(&self) -> &ErrorMetadata {
        &self.metadata
    }
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.source, f)
    }
}

impl std::error::Error for ReadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.source.source()
    }
}

/// The failures of a write that the file system reports differently.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WriteErrorKind {
    /// The write was not at the writer's current offset.
    OutOfOrderWrite,
    /// The object would exceed the largest size the writer can upload.
    ObjectTooBig,
    /// Any other failure.
    Other,
}

/// Error from opening a writer with a [DataClient] or from an [ObjectWriter].
///
/// Its display and [source](std::error::Error::source) are those of the underlying error, which
/// the file system reports.
#[derive(Debug)]
pub struct WriteError {
    kind: WriteErrorKind,
    source: Box<dyn std::error::Error + Send + Sync + 'static>,
    metadata: Box<ErrorMetadata>,
}

impl WriteError {
    /// A new error of the given kind, caused by `source`, with the metadata to report in the event
    /// log.
    pub fn new(
        kind: WriteErrorKind,
        source: impl std::error::Error + Send + Sync + 'static,
        metadata: ErrorMetadata,
    ) -> Self {
        Self {
            kind,
            source: Box::new(source),
            metadata: Box::new(metadata),
        }
    }

    /// What kind of failure this is.
    pub fn kind(&self) -> WriteErrorKind {
        self.kind
    }

    /// The metadata to report in the event log.
    pub fn metadata(&self) -> &ErrorMetadata {
        &self.metadata
    }
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.source, f)
    }
}

impl std::error::Error for WriteError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.source.source()
    }
}
