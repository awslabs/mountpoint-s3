//! An in-memory [DataClient] over a [MockBucket], for tests.

use std::sync::Arc;

use bytes::Bytes;
use mountpoint_s3_client::error::{GetObjectError, ObjectClientError, PutObjectError};
use mountpoint_s3_client::error_metadata::ProvideErrorMetadata;
use mountpoint_s3_client::mock_client::{MockBucket, MockClientError};
use mountpoint_s3_client::types::{ETag, PutObjectSingleParams};
use thiserror::Error;

use crate::checksums::ChecksummedBytes;
use crate::fs::error_metadata::{ErrorMetadata, MOUNTPOINT_ERROR_CLIENT};
use crate::memory::WriteHandleLimiter;
use crate::object::ObjectId;

use super::{DataClient, ObjectReader, ObjectWriter, ReadError, ReadErrorKind, WriteError, WriteErrorKind, WriteMode};

/// A [DataClient] that reads and writes the objects of a [MockBucket] directly.
///
/// Reads and writes complete without spawning tasks or waiting on I/O. A read at or past the size
/// the reader was opened with returns no bytes, as with the prefetcher. Every other read checks that
/// the object still has the ETag the reader was opened with. A writer keeps its data in memory and
/// sends it to the bucket in a single PutObject when it commits or completes. An append to an
/// object that changed therefore fails only then. Appends send no checksum, which the bucket
/// accepts on objects with no checksum or a CRC64NVME one.
#[derive(Debug, Clone)]
pub struct InMemoryData {
    // A std `Arc` as in `InMemoryMetadata`, which lets the bucket be shared with a `MockClient`.
    bucket: Arc<MockBucket>,
}

impl InMemoryData {
    /// A client over `bucket`. It does not limit the write handles open at once.
    pub fn new(bucket: Arc<MockBucket>) -> Self {
        Self { bucket }
    }
}

impl DataClient for InMemoryData {
    type Reader = InMemoryReader;
    type Writer = InMemoryWriter;

    fn open_reader(&self, bucket: &str, object: ObjectId, size: u64) -> Self::Reader {
        InMemoryReader {
            bucket: self.bucket.clone(),
            bucket_name: bucket.to_owned(),
            object,
            size,
        }
    }

    fn open_writer(&self, bucket: &str, key: &str, mode: WriteMode) -> Result<Self::Writer, WriteError> {
        Ok(InMemoryWriter::new(self.bucket.clone(), bucket, key, mode))
    }

    fn write_handle_limiter(&self) -> Option<&WriteHandleLimiter> {
        None
    }
}

/// The [ObjectReader] of [InMemoryData].
#[derive(Debug)]
pub struct InMemoryReader {
    bucket: Arc<MockBucket>,
    bucket_name: String,
    object: ObjectId,
    size: u64,
}

impl ObjectReader for InMemoryReader {
    async fn read_at(&self, offset: u64, len: usize) -> Result<ChecksummedBytes, ReadError> {
        if offset >= self.size {
            return Ok(ChecksummedBytes::default());
        }
        let len = (len as u64).min(self.size - offset) as usize;
        let key = self.object.key();
        let error = |kind, source| {
            let source: ObjectClientError<GetObjectError, MockClientError> = ObjectClientError::ServiceError(source);
            let metadata = ErrorMetadata {
                client_error_meta: source.meta(),
                error_code: Some(MOUNTPOINT_ERROR_CLIENT.to_string()),
                s3_bucket_name: Some(self.bucket_name.clone()),
                s3_object_key: Some(key.to_owned()),
            };
            ReadError::new(kind, source, metadata)
        };
        let Some(object) = self.bucket.object(key) else {
            return Err(error(
                ReadErrorKind::Other,
                GetObjectError::NoSuchKey(Default::default()),
            ));
        };
        if object.etag() != *self.object.etag() {
            return Err(error(
                ReadErrorKind::ObjectChanged,
                GetObjectError::PreconditionFailed(Default::default()),
            ));
        }
        if offset >= object.len() as u64 {
            return Ok(ChecksummedBytes::default());
        }
        Ok(ChecksummedBytes::new(Bytes::from(object.read(offset, len))))
    }
}

/// The [ObjectWriter] of [InMemoryData].
#[derive(Debug)]
pub struct InMemoryWriter {
    bucket: Arc<MockBucket>,
    bucket_name: String,
    key: String,
    mode: WriteMode,
    data: Vec<u8>,
}

impl InMemoryWriter {
    fn new(bucket: Arc<MockBucket>, bucket_name: &str, key: &str, mode: WriteMode) -> Self {
        Self {
            bucket,
            bucket_name: bucket_name.to_owned(),
            key: key.to_owned(),
            mode,
            data: Vec::new(),
        }
    }

    /// Upload the data written since the writer was opened or committed. Returns the ETag of the
    /// object.
    fn put(&mut self) -> Result<ETag, WriteError> {
        let error = |err: ObjectClientError<PutObjectError, MockClientError>| {
            let metadata = ErrorMetadata {
                client_error_meta: err.meta(),
                error_code: Some(MOUNTPOINT_ERROR_CLIENT.to_string()),
                s3_bucket_name: Some(self.bucket_name.clone()),
                s3_object_key: Some(self.key.clone()),
            };
            WriteError::new(WriteErrorKind::Other, err, metadata)
        };
        let params = match &self.mode {
            WriteMode::Atomic | WriteMode::Incremental(None) => PutObjectSingleParams::new(),
            WriteMode::Incremental(Some((0, etag))) => PutObjectSingleParams::new().if_match(Some(etag.clone())),
            WriteMode::Incremental(Some((offset, etag))) => {
                // Like the uploader, check first that the object is still the one the append
                // continues. An append that wrote nothing then sends no request.
                match self.bucket.object(&self.key).map(|object| object.etag()) {
                    None => return Err(error(ObjectClientError::ServiceError(PutObjectError::NoSuchKey))),
                    Some(current) if current == *etag => {
                        if self.data.is_empty() {
                            return Ok(current);
                        }
                        PutObjectSingleParams::new_for_append(*offset).if_match(Some(current))
                    }
                    Some(_) => {
                        return Err(error(ObjectClientError::ServiceError(
                            PutObjectError::PreconditionFailed,
                        )));
                    }
                }
            }
        };
        self.bucket
            .put_object(&self.bucket_name, &self.key, &params, std::mem::take(&mut self.data))
            .map(|result| result.etag)
            .map_err(error)
    }

    /// The offset the writer starts at, which is the size of the object an append continues.
    fn start_offset(&self) -> u64 {
        match &self.mode {
            WriteMode::Incremental(Some((size, _))) => *size,
            WriteMode::Atomic | WriteMode::Incremental(None) => 0,
        }
    }
}

/// A write that was not at the writer's current offset.
#[derive(Debug, Error)]
#[error("out-of-order write at offset {write_offset}, expected offset {expected_offset}")]
struct OutOfOrderWrite {
    write_offset: u64,
    expected_offset: u64,
}

impl ObjectWriter for InMemoryWriter {
    async fn write(&mut self, offset: u64, data: &[u8]) -> Result<usize, WriteError> {
        let expected_offset = self.offset();
        if offset != expected_offset {
            let source = OutOfOrderWrite {
                write_offset: offset,
                expected_offset,
            };
            return Err(WriteError::new(
                WriteErrorKind::OutOfOrderWrite,
                source,
                Default::default(),
            ));
        }
        self.data.extend_from_slice(data);
        Ok(data.len())
    }

    async fn commit(&mut self) -> Result<(), WriteError> {
        if let WriteMode::Atomic = self.mode {
            let source = std::io::Error::other("an atomic upload can't be committed");
            return Err(WriteError::new(WriteErrorKind::Other, source, Default::default()));
        }
        let offset = self.offset();
        let etag = self.put()?;
        self.mode = WriteMode::Incremental(Some((offset, etag)));
        Ok(())
    }

    async fn complete(mut self) -> Result<ETag, WriteError> {
        self.put()
    }

    fn offset(&self) -> u64 {
        self.start_offset() + self.data.len() as u64
    }
}
