//! A [DataClient] that reads through the [Prefetcher] and writes through the [Uploader].

use mountpoint_s3_client::ObjectClient;
use mountpoint_s3_client::error::{GetObjectError, ObjectClientError};
use mountpoint_s3_client::error_metadata::ProvideErrorMetadata;
use mountpoint_s3_client::types::ETag;

use crate::async_util::Runtime;
use crate::checksums::ChecksummedBytes;
use crate::fs::error_metadata::{ErrorMetadata, MOUNTPOINT_ERROR_CLIENT};
use crate::memory::{PagedPool, WriteHandleLimiter};
use crate::object::ObjectId;
use crate::prefetch::{PrefetchGetObject, PrefetchReadError, Prefetcher, PrefetcherBuilder, PrefetcherConfig};
use crate::sync::AsyncMutex;
use crate::upload::{AppendUploadRequest, UploadError, UploadRequest, Uploader, UploaderConfig};

use super::{DataClient, ObjectReader, ObjectWriter, ReadError, ReadErrorKind, WriteError, WriteErrorKind, WriteMode};

/// A [DataClient] over an [ObjectClient]. It reads objects with the [Prefetcher], including any
/// data cache the prefetcher was built with. It writes them with the [Uploader].
pub struct PrefetchUploadClient<Client>
where
    Client: ObjectClient + Clone + Send + Sync + 'static,
{
    prefetcher: Prefetcher<Client>,
    uploader: Uploader<Client>,
    write_handle_limiter: Option<WriteHandleLimiter>,
}

impl<Client> PrefetchUploadClient<Client>
where
    Client: ObjectClient + Clone + Send + Sync + 'static,
{
    /// Build the prefetcher from `prefetcher_builder` with `prefetcher_config`, and an uploader over
    /// `client` with `uploader_config`. Both spawn their tasks on `runtime` and take their buffers
    /// from `pool`.
    ///
    /// Unless `read_only`, the client limits the write handles open at once to as many write part
    /// sizes as the write buffer budget of `pool` holds.
    pub fn new(
        client: Client,
        prefetcher_builder: PrefetcherBuilder<Client>,
        runtime: Runtime,
        pool: PagedPool,
        prefetcher_config: PrefetcherConfig,
        uploader_config: UploaderConfig,
        read_only: bool,
    ) -> Self {
        let write_part_size = client.write_part_size();
        let prefetcher = prefetcher_builder.build(runtime.clone(), pool.clone(), prefetcher_config);
        let uploader = Uploader::new(client, runtime, pool.clone(), uploader_config);
        let write_handle_limiter = (!read_only)
            .then(|| WriteHandleLimiter::new(pool.mem_limit(), pool.write_buffer_budget(), write_part_size));
        Self {
            prefetcher,
            uploader,
            write_handle_limiter,
        }
    }
}

#[cfg(test)]
impl<Client> PrefetchUploadClient<Client>
where
    Client: ObjectClient + Clone + Send + Sync + 'static,
{
    pub(crate) fn uploader_mut(&mut self) -> &mut Uploader<Client> {
        &mut self.uploader
    }
}

impl<Client> DataClient for PrefetchUploadClient<Client>
where
    Client: ObjectClient + Clone + Send + Sync + 'static,
{
    type Reader = PrefetchReader<Client>;
    type Writer = UploadWriter<Client>;

    fn open_reader(&self, bucket: &str, object: ObjectId, size: u64) -> Self::Reader {
        PrefetchReader {
            request: AsyncMutex::new(self.prefetcher.prefetch(bucket.to_owned(), object, size)),
        }
    }

    fn open_writer(&self, bucket: &str, key: &str, mode: WriteMode) -> Result<Self::Writer, WriteError> {
        let writer = match mode {
            WriteMode::Atomic => {
                let request = self.uploader.start_atomic_upload(bucket.to_owned(), key.to_owned());
                UploadWriter::Atomic(request.map_err(|err| write_error(err, bucket, key))?)
            }
            WriteMode::Incremental(existing) => {
                let (offset, etag) = match existing {
                    Some((size, etag)) => (size, Some(etag)),
                    None => (0, None),
                };
                let request =
                    self.uploader
                        .start_incremental_upload(bucket.to_owned(), key.to_owned(), offset, etag.clone());
                UploadWriter::Append { request, etag }
            }
        };
        Ok(writer)
    }

    fn write_handle_limiter(&self) -> Option<&WriteHandleLimiter> {
        self.write_handle_limiter.as_ref()
    }
}

/// An [ObjectReader] over a [PrefetchGetObject]. Reads run one after the other, as the prefetcher
/// serves a single sequence of reads.
#[derive(Debug)]
pub struct PrefetchReader<Client>
where
    Client: ObjectClient + Clone + Send + Sync + 'static,
{
    request: AsyncMutex<PrefetchGetObject<Client>>,
}

impl<Client> ObjectReader for PrefetchReader<Client>
where
    Client: ObjectClient + Clone + Send + Sync + 'static,
{
    async fn read_at(&self, offset: u64, len: usize) -> Result<ChecksummedBytes, ReadError> {
        let mut request = self.request.lock().await;
        Ok(request.read(offset, len).await?)
    }
}

/// An [ObjectWriter] over an atomic or an incremental upload from the [Uploader].
#[derive(Debug)]
pub enum UploadWriter<Client>
where
    Client: ObjectClient + Clone + Send + Sync + 'static,
{
    /// A new object, uploaded with a multipart upload.
    Atomic(UploadRequest<Client>),
    /// An append, sent as PutObject requests with a write offset.
    Append {
        request: AppendUploadRequest<Client>,
        /// The ETag of the object the append continues, as its request was started with. The
        /// append completes with it when it sends no PutObject.
        etag: Option<ETag>,
    },
}

impl<Client> ObjectWriter for UploadWriter<Client>
where
    Client: ObjectClient + Clone + Send + Sync + 'static,
{
    async fn write(&mut self, offset: u64, data: &[u8]) -> Result<usize, WriteError> {
        match self {
            UploadWriter::Atomic(request) => {
                let result = request.write(offset, data).await;
                result.map_err(|err| write_error(err, request.bucket(), request.key()))
            }
            UploadWriter::Append { request, .. } => {
                let result = request.write(offset, data).await;
                result.map_err(|err| write_error(err, request.bucket(), request.key()))
            }
        }
    }

    async fn commit(&mut self) -> Result<(), WriteError> {
        match self {
            UploadWriter::Atomic(_) => {
                let source = std::io::Error::other("an atomic upload can't be committed");
                Err(WriteError::new(WriteErrorKind::Other, source, Default::default()))
            }
            UploadWriter::Append { request, .. } => {
                let result = request.commit().await;
                result.map_err(|err| write_error(err, request.bucket(), request.key()))
            }
        }
    }

    async fn complete(self) -> Result<ETag, WriteError> {
        match self {
            UploadWriter::Atomic(request) => {
                let (bucket, key) = (request.bucket().to_owned(), request.key().to_owned());
                let result = request.complete().await;
                Ok(result.map_err(|err| write_error(err, &bucket, &key))?.etag)
            }
            UploadWriter::Append { request, etag } => {
                let (bucket, key) = (request.bucket().to_owned(), request.key().to_owned());
                let result = request.complete().await;
                match result.map_err(|err| write_error(err, &bucket, &key))? {
                    Some(result) => Ok(result.etag),
                    // The append sent no PutObject, which leaves the object it continues unchanged.
                    None => etag.ok_or_else(|| {
                        let source = std::io::Error::other("an append that sent no PutObject has no ETag");
                        WriteError::new(WriteErrorKind::Other, source, Default::default())
                    }),
                }
            }
        }
    }

    fn offset(&self) -> u64 {
        match self {
            UploadWriter::Atomic(request) => request.size(),
            UploadWriter::Append { request, .. } => request.current_offset(),
        }
    }
}

impl<E> From<PrefetchReadError<E>> for ReadError
where
    E: ProvideErrorMetadata + std::error::Error + Send + Sync + 'static,
{
    fn from(err: PrefetchReadError<E>) -> Self {
        match err {
            PrefetchReadError::GetRequestFailed {
                source: source @ ObjectClientError::ServiceError(GetObjectError::PreconditionFailed(_)),
                metadata,
            } => ReadError::new(ReadErrorKind::ObjectChanged, source, *metadata),
            PrefetchReadError::GetRequestFailed { source, metadata } => {
                ReadError::new(ReadErrorKind::Other, source, *metadata)
            }
            PrefetchReadError::Integrity(e) => ReadError::new(ReadErrorKind::Integrity, e, Default::default()),
            PrefetchReadError::PartReadFailed(e) => ReadError::new(ReadErrorKind::Other, e, Default::default()),
            PrefetchReadError::GetRequestTerminatedUnexpectedly
            | PrefetchReadError::GetRequestReturnedWrongOffset { .. }
            | PrefetchReadError::BackpressurePreconditionFailed
            | PrefetchReadError::ReadWindowIncrement => ReadError::new(ReadErrorKind::Other, err, Default::default()),
        }
    }
}

/// The [WriteError] of a failed upload to `key` in `bucket`. A failed S3 request is a client error
/// of the object. Other failures have no metadata.
fn write_error<E>(err: UploadError<E>, bucket: &str, key: &str) -> WriteError
where
    E: ProvideErrorMetadata + std::error::Error + Send + Sync + 'static,
{
    let kind = match &err {
        UploadError::OutOfOrderWrite { .. } => WriteErrorKind::OutOfOrderWrite,
        UploadError::ObjectTooBig { .. } => WriteErrorKind::ObjectTooBig,
        _ => WriteErrorKind::Other,
    };
    let metadata = match &err {
        UploadError::PutRequestFailed(_) | UploadError::HeadObjectFailed(_) => ErrorMetadata {
            client_error_meta: err.meta(),
            error_code: Some(MOUNTPOINT_ERROR_CLIENT.to_string()),
            s3_bucket_name: Some(bucket.to_owned()),
            s3_object_key: Some(key.to_owned()),
        },
        _ => Default::default(),
    };
    WriteError::new(kind, err, metadata)
}

#[cfg(test)]
mod tests {
    use mountpoint_s3_client::error_metadata::ClientErrorMetadata;

    use super::*;

    #[derive(Debug, thiserror::Error)]
    #[error("access denied")]
    struct AccessDenied;

    impl ProvideErrorMetadata for AccessDenied {
        fn meta(&self) -> ClientErrorMetadata {
            ClientErrorMetadata {
                http_code: Some(403),
                error_code: Some("AccessDenied".to_string()),
                error_message: Some("Access Denied".to_string()),
            }
        }
    }

    #[test]
    fn test_write_error_metadata() {
        let err = UploadError::PutRequestFailed(ObjectClientError::ClientError(AccessDenied));
        let error = write_error(err, "bucket", "key");
        assert_eq!(error.kind(), WriteErrorKind::Other);
        let expected = ErrorMetadata {
            client_error_meta: AccessDenied.meta(),
            error_code: Some(MOUNTPOINT_ERROR_CLIENT.to_string()),
            s3_bucket_name: Some("bucket".to_string()),
            s3_object_key: Some("key".to_string()),
        };
        assert_eq!(*error.metadata(), expected);

        let err = UploadError::<AccessDenied>::OutOfOrderWrite {
            write_offset: 1,
            expected_offset: 0,
        };
        let error = write_error(err, "bucket", "key");
        assert_eq!(error.kind(), WriteErrorKind::OutOfOrderWrite);
        assert_eq!(*error.metadata(), ErrorMetadata::default());
    }
}
