use std::fmt::Debug;

use mountpoint_s3_client::ObjectClient;
use mountpoint_s3_client::error::{HeadObjectError, ObjectClientError, PutObjectError};
use mountpoint_s3_client::error_metadata::{ClientErrorMetadata, ProvideErrorMetadata};
use mountpoint_s3_client::types::ETag;
use thiserror::Error;

use crate::async_util::Runtime;
use crate::content_type::ContentTypeDetection;
use crate::fs::{ServerSideEncryption, SseCorruptedError, UploadChecksumAlgorithm};
use crate::memory::PagedPool;

mod atomic;
pub(crate) use atomic::MAX_S3_MULTIPART_UPLOAD_PARTS;
pub use atomic::UploadRequest;
use atomic::UploadRequestParams;

mod hasher;
pub use hasher::ChecksumHasherError;

mod incremental;
use incremental::AppendUploadQueueParams;
pub use incremental::AppendUploadRequest;

/// An [Uploader] creates and manages streaming PutObject requests.
#[derive(Debug)]
pub struct Uploader<Client: ObjectClient> {
    client: Client,
    runtime: Runtime,
    /// Memory pool used by the incremental uploader.
    /// The atomic uploader does not directly reserve buffers, but relies on
    /// the client, which is configured with the same pool in Mountpoint.
    pool: PagedPool,
    storage_class: Option<String>,
    server_side_encryption: ServerSideEncryption,
    buffer_size: usize,
    /// Default checksum algorithm, if any, to be used for new S3 objects.
    ///
    /// For existing objects, Mountpoint will instead append using the existing checksum algorithm on the object.
    default_checksum_algorithm: Option<UploadChecksumAlgorithm>,
    /// Content type inference mode for uploaded objects
    content_type_detection: ContentTypeDetection,
    /// Atomic uploads have at most this number of parts.
    max_upload_parts: usize,
}

#[derive(Debug, Error)]
pub enum UploadError<E> {
    #[error(
        "out-of-order write is NOT supported by Mountpoint, aborting the upload; expected offset {expected_offset:?} but got {write_offset:?}"
    )]
    OutOfOrderWrite { write_offset: u64, expected_offset: u64 },

    #[error("put request failed")]
    PutRequestFailed(#[from] ObjectClientError<PutObjectError, E>),

    #[error("upload was already terminated because of previous failures")]
    UploadAlreadyTerminated,

    #[error("SSE settings corrupted")]
    SseCorruptedError(#[from] SseCorruptedError),

    #[error("error computing checksums")]
    ChecksumComputationFailed(#[from] ChecksumHasherError),

    #[error("head object request failed")]
    HeadObjectFailed(#[from] ObjectClientError<HeadObjectError, E>),

    #[error("object exceeded maximum upload size of {maximum_size} bytes")]
    ObjectTooBig { maximum_size: usize },
}

impl<E> ProvideErrorMetadata for UploadError<E>
where
    E: ProvideErrorMetadata,
{
    fn meta(&self) -> ClientErrorMetadata {
        match self {
            UploadError::ObjectTooBig { .. }
            | UploadError::ChecksumComputationFailed(_)
            | UploadError::SseCorruptedError(_)
            | UploadError::UploadAlreadyTerminated
            | UploadError::OutOfOrderWrite { .. } => Default::default(),
            UploadError::PutRequestFailed(object_client_error) => object_client_error.meta(),
            UploadError::HeadObjectFailed(object_client_error) => object_client_error.meta(),
        }
    }
}

/// The configuration of an [Uploader]. By default, uploads use CRC32C checksums and buffers of
/// the client's write part size.
#[derive(Debug, Clone)]
pub struct UploaderConfig {
    storage_class: Option<String>,
    server_side_encryption: ServerSideEncryption,
    buffer_size: Option<usize>,
    default_checksum_algorithm: Option<UploadChecksumAlgorithm>,
    content_type_detection: ContentTypeDetection,
    max_upload_parts: usize,
}

impl Default for UploaderConfig {
    fn default() -> Self {
        Self {
            storage_class: None,
            server_side_encryption: Default::default(),
            buffer_size: None,
            default_checksum_algorithm: Some(UploadChecksumAlgorithm::Crc32c),
            content_type_detection: ContentTypeDetection::Disabled,
            max_upload_parts: MAX_S3_MULTIPART_UPLOAD_PARTS,
        }
    }
}

impl UploaderConfig {
    /// The default configuration, with buffers of `buffer_size` bytes.
    pub fn new(buffer_size: usize) -> Self {
        Self {
            buffer_size: Some(buffer_size),
            ..Default::default()
        }
    }

    pub fn storage_class(mut self, storage_class: Option<String>) -> Self {
        self.storage_class = storage_class;
        self
    }

    pub fn server_side_encryption(mut self, server_side_encryption: ServerSideEncryption) -> Self {
        self.server_side_encryption = server_side_encryption;
        self
    }

    pub fn default_checksum_algorithm(mut self, default_checksum_algorithm: Option<UploadChecksumAlgorithm>) -> Self {
        self.default_checksum_algorithm = default_checksum_algorithm;
        self
    }

    pub fn content_type_detection(mut self, content_type_detection: ContentTypeDetection) -> Self {
        self.content_type_detection = content_type_detection;
        self
    }

    /// Set the maximum number of parts of an atomic upload, which limits the size of the objects
    /// that atomic uploads write to this number of write parts. The default is S3's limit of
    /// 10,000 parts.
    #[doc(hidden)]
    pub fn max_upload_parts(mut self, max_upload_parts: usize) -> Self {
        self.max_upload_parts = max_upload_parts;
        self
    }
}

impl<Client> Uploader<Client>
where
    Client: ObjectClient + Clone + Send + Sync + 'static,
{
    /// Create a new [Uploader] that will make requests to the given client.
    pub fn new(client: Client, runtime: Runtime, pool: PagedPool, config: UploaderConfig) -> Self {
        let buffer_size = config.buffer_size.unwrap_or_else(|| client.write_part_size());
        Self {
            client,
            runtime,
            pool,
            storage_class: config.storage_class,
            server_side_encryption: config.server_side_encryption,
            buffer_size,
            default_checksum_algorithm: config.default_checksum_algorithm,
            content_type_detection: config.content_type_detection,
            max_upload_parts: config.max_upload_parts,
        }
    }

    /// Start a new atomic upload.
    pub fn start_atomic_upload(
        &self,
        bucket: String,
        key: String,
    ) -> Result<UploadRequest<Client>, UploadError<Client::ClientError>> {
        let params = UploadRequestParams {
            bucket,
            key,
            server_side_encryption: self.server_side_encryption.clone(),
            default_checksum_algorithm: self.default_checksum_algorithm,
            storage_class: self.storage_class.clone(),
            content_type_detection: self.content_type_detection,
            max_upload_parts: self.max_upload_parts,
        };
        UploadRequest::new(&self.runtime, self.client.clone(), params)
    }

    /// Start a new incremental upload.
    pub fn start_incremental_upload(
        &self,
        bucket: String,
        key: String,
        initial_offset: u64,
        initial_etag: Option<ETag>,
    ) -> AppendUploadRequest<Client> {
        // Limit the queue capacity to hold buffers for a total of at most
        // MAX_BYTES_IN_QUEUE, but ensure it allows at least 1 buffer.
        let capacity = (MAX_BYTES_IN_QUEUE / self.buffer_size).max(1);
        let params = AppendUploadQueueParams {
            bucket,
            key,
            initial_offset,
            initial_etag,
            server_side_encryption: self.server_side_encryption.clone(),
            default_checksum_algorithm: self.default_checksum_algorithm.map(Into::into),
            capacity,
            content_type_detection: self.content_type_detection,
        };
        AppendUploadRequest::new(
            &self.runtime,
            self.client.clone(),
            self.buffer_size,
            self.pool.clone(),
            params,
        )
    }

    #[cfg(test)]
    pub fn corrupt_sse(&mut self, sse_type: Option<String>, sse_kms_key_id: Option<String>) {
        self.server_side_encryption.corrupt_data(sse_type, sse_kms_key_id)
    }
}

/// Maximum number of bytes an `AppendUploadQueue` can take.
///
/// We use this limit to prevent a single pipeline from consuming all memory.
/// The limit may slow down writes eventually, but the overall upload throughput
/// is already capped by a single PutObject request.
const MAX_BYTES_IN_QUEUE: usize = 2 * 1024 * 1024 * 1024;
