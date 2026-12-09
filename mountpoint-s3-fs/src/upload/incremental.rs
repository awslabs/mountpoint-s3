//! This module implements an upload pipeline that allows appending to existing objects.
//!
//! An [AppendUploadRequest] fills a buffer with the data written to it and pushes each full buffer
//! to a bounded channel. A task on the runtime uploads the buffers one after the other. It reports
//! the checksum algorithm, the result of each upload and any error on a second channel.
//!
//! ```text
//!   AppendUploadRequest                                 task on the runtime
//!   write: fills a buffer      -- buffers -->           first, the checksum algorithm: HeadObject of
//!   commit: pushes the rest,     (bounded)                the object it appends to, if any
//!     waits for the results                             then, for each buffer: PutObject at the
//!   complete: pushes the rest, <-- events --              offset, If-Match on the last ETag, if any
//!     waits for the task         (algorithm, results, error)
//! ```

use std::fmt::Debug;

use async_channel::{Receiver, Sender, bounded, unbounded};
use bytes::Bytes;
use futures::future::RemoteHandle;
use futures::task::SpawnExt as _;
use mountpoint_s3_client::ObjectClient;
use mountpoint_s3_client::error::{ObjectClientError, PutObjectError};
use mountpoint_s3_client::types::{
    ChecksumAlgorithm, ChecksumMode, ETag, HeadObjectParams, PutObjectResult, PutObjectSingleParams, UploadChecksum,
};
use tracing::{Instrument, debug_span, trace};

use crate::ServerSideEncryption;
use crate::async_util::Runtime;
use crate::content_type::{ContentTypeDetection, infer_content_type};
use crate::memory::{BufferKind, PagedPool, PoolBufferMut};

use super::hasher::ChecksumHasher;
use super::{ChecksumHasherError, UploadError};

/// Handle for appending data to an S3 object.
///
/// This request contains a buffer that can be written to,
/// before being pushed to the [AppendUploadQueue]
/// which may queue some number of buffers while appending data to the S3 object
/// over multiple subsequent S3 PutObject with offset requests.
#[derive(Debug)]
pub struct AppendUploadRequest<Client: ObjectClient> {
    bucket: String,
    key: String,
    /// The current buffer, initialized lazily on write.
    buffer: Option<UploadBuffer>,
    /// The current offset.
    offset: u64,
    buffer_size: usize,
    upload_queue: AppendUploadQueue<Client>,
}

/// Parameters to initialize an [AppendUploadQueue].
pub struct AppendUploadQueueParams {
    pub bucket: String,
    pub key: String,
    pub initial_offset: u64,
    pub initial_etag: Option<ETag>,
    pub server_side_encryption: ServerSideEncryption,
    /// Preferred checksum algorithm for new objects.
    ///
    /// If the object already exists, its current algorithm will be used instead.
    pub default_checksum_algorithm: Option<ChecksumAlgorithm>,
    pub capacity: usize,
    pub content_type_detection: ContentTypeDetection,
}

impl<Client> AppendUploadRequest<Client>
where
    Client: ObjectClient + Send + Sync + 'static,
{
    pub(super) fn new(
        runtime: &Runtime,
        client: Client,
        buffer_size: usize,
        pool: PagedPool,
        params: AppendUploadQueueParams,
    ) -> Self {
        let offset = params.initial_offset;
        let bucket = params.bucket.clone();
        let key = params.key.clone();
        let upload_queue = AppendUploadQueue::new(runtime, client, pool, params);
        Self {
            bucket,
            key,
            buffer: None,
            upload_queue,
            offset,
            buffer_size,
        }
    }

    /// Write the given slice to the pipeline. This will not trigger the upload right away,
    /// but will be queued to upload until the buffer is full and all previous buffers have
    /// been uploaded.
    /// On success, returns the number of bytes written.
    pub async fn write(&mut self, offset: u64, data: &[u8]) -> Result<usize, UploadError<Client::ClientError>> {
        // Bail out if a previous request failed
        self.upload_queue.verify().await?;

        if offset != self.offset {
            return Err(UploadError::OutOfOrderWrite {
                write_offset: offset,
                expected_offset: self.offset,
            });
        }

        let mut slice = data;
        while !slice.is_empty() {
            let buffer = match self.buffer.as_mut() {
                Some(buffer) => buffer,
                None => self
                    .buffer
                    .insert(self.upload_queue.get_buffer(self.buffer_size).await?),
            };

            let len = slice.len();
            slice = buffer.write(slice)?;
            self.offset += (len - slice.len()) as u64;

            // Flush buffer to the queue if it is full
            if buffer.is_full() {
                trace!("push full buffer to append queue");
                self.upload_queue.push(self.buffer.take().unwrap()).await?;
            }
        }
        Ok((self.offset - offset) as usize)
    }

    /// Upload the data written so far and wait for the responses to its PutObject requests. Later
    /// writes append after it.
    pub async fn commit(&mut self) -> Result<(), UploadError<Client::ClientError>> {
        self.upload_queue.verify().await?;
        self.push_remaining().await?;
        self.upload_queue.wait_for_requests().await
    }

    /// Complete the upload and return the last `PutObjectResult` if any PUT requests are submitted.
    /// The pipeline cannot be used after this.
    pub async fn complete(mut self) -> Result<Option<PutObjectResult>, UploadError<Client::ClientError>> {
        self.push_remaining().await?;
        self.upload_queue.join().await
    }

    /// Push the current buffer to the queue, if any.
    async fn push_remaining(&mut self) -> Result<(), UploadError<Client::ClientError>> {
        if let Some(buffer) = self.buffer.take() {
            trace!("push remaining buffer to append queue");
            self.upload_queue.push(buffer).await?;
        } else if self.offset == 0 {
            // If we are not appending, but uploading a new object or entirely replacing an existing one,
            // we need to push an empty buffer to ensure a PutObject request is issued.
            trace!("push empty buffer to append queue");
            let empty_buffer = self.upload_queue.get_buffer(0).await?;
            self.upload_queue.push(empty_buffer).await?;
        }
        Ok(())
    }

    pub fn bucket(&self) -> &str {
        &self.bucket
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    pub fn current_offset(&self) -> u64 {
        self.offset
    }
}

/// Events emitted by the background queue.
#[derive(Debug)]
enum AppendUploadEvent<E> {
    /// The algorithm used to compute checksums.
    /// Only emitted once, before any [AppendUploadEvent::PutResponse] event.
    ChecksumAlgorithm(Option<ChecksumAlgorithm>),
    /// Response of a successful PutObject operation.
    PutResponse(PutObjectResult),
    /// Upload error. When emitting an error, the queue shuts down, does not accept
    /// any more buffers, and does not emit further events.
    Error(UploadError<E>),
}

/// Queue for an active 'append' to an S3 object.
///
/// This struct has message channels whose queues may contain a number of buffered parts to be appended to an object.
/// The struct is responsible for taking requests from the queue and initiating the S3 PutObject with offset requests.
///
/// Requests should be sent to this struct using [AppendUploadRequest::write].
#[derive(Debug)]
struct AppendUploadQueue<Client: ObjectClient> {
    /// Channel handle for sending buffers to be appended to the object.
    buffer_sender: Sender<UploadBuffer>,
    /// Channel handle for receiving the events from the background queue.
    event_receiver: Receiver<AppendUploadEvent<Client::ClientError>>,
    pool: PagedPool,
    _task_handle: RemoteHandle<()>,
    /// Algorithm used to compute checksums. Lazily initialized.
    checksum_algorithm: Option<Option<ChecksumAlgorithm>>,
    /// Stores the last successful result to return in [join].
    last_known_result: Option<PutObjectResult>,
    /// Tracks the requests pushed to the queue but still pending a response.
    requests_in_queue: usize,
}

impl<Client> AppendUploadQueue<Client>
where
    Client: ObjectClient + Send + Sync + 'static,
{
    pub fn new(runtime: &Runtime, client: Client, pool: PagedPool, params: AppendUploadQueueParams) -> Self {
        assert!(params.capacity > 0, "append queue capacity must be greater than 0");
        let span = debug_span!("append", key = params.key, initial_offset = params.initial_offset);
        let (buffer_sender, buffer_receiver) = bounded(params.capacity);
        let (event_sender, event_receiver) = unbounded();

        // Create a task for reading data out of the upload queue and create S3 requests for them.
        let task_handle = runtime
            .spawn_with_handle(
                async move {
                    match run_append_loop(client, params, &buffer_receiver, &event_sender).await {
                        Ok(()) => {}
                        Err(error) => {
                            trace!("append upload task failed");
                            // Stop receiving new buffers
                            buffer_receiver.close();
                            _ = event_sender.send(AppendUploadEvent::Error(error)).await;
                        }
                    }
                    trace!("append upload task finished");
                }
                .instrument(span),
            )
            .unwrap();
        Self {
            buffer_sender,
            event_receiver,
            last_known_result: None,
            requests_in_queue: 0,
            checksum_algorithm: None,
            pool,
            _task_handle: task_handle,
        }
    }

    // Push given bytes with its checksum to the upload queue
    pub async fn push(&mut self, buffer: UploadBuffer) -> Result<(), UploadError<Client::ClientError>> {
        if let Err(_send_error) = self.buffer_sender.send(buffer).await {
            // The upload queue could be closed if there was a client error from previous requests
            trace!("upload queue is already closed");
            while self.consume_next_response().await? {}
            return Err(UploadError::UploadAlreadyTerminated);
        }
        self.requests_in_queue += 1;
        Ok(())
    }

    pub async fn verify(&mut self) -> Result<(), UploadError<Client::ClientError>> {
        if self.buffer_sender.is_closed() {
            // The upload queue could be closed if there was a client error from previous requests
            trace!("upload queue is already closed");
            while self.consume_next_response().await? {}
            return Err(UploadError::UploadAlreadyTerminated);
        }
        Ok(())
    }

    // Close the upload queue, wait for all uploads in the queue to complete, and get the last `PutObjectResult`
    pub async fn join(mut self) -> Result<Option<PutObjectResult>, UploadError<Client::ClientError>> {
        let terminated = !self.buffer_sender.close();
        while self.consume_next_response().await? {}
        if terminated {
            return Err(UploadError::UploadAlreadyTerminated);
        }
        Ok(self.last_known_result.take())
    }

    /// Wait for the responses to the requests in the queue, which stays open. When the queue has
    /// received no buffer, wait instead for the background task to check the object it appends to.
    pub async fn wait_for_requests(&mut self) -> Result<(), UploadError<Client::ClientError>> {
        self.checksum_algorithm().await?;
        while self.requests_in_queue > 0 {
            if !self.consume_next_response().await? {
                return Err(UploadError::UploadAlreadyTerminated);
            }
        }
        Ok(())
    }

    pub async fn get_buffer(&mut self, capacity: usize) -> Result<UploadBuffer, UploadError<Client::ClientError>> {
        let checksum_algorithm = self.checksum_algorithm().await?;
        let hasher = ChecksumHasher::new(&checksum_algorithm)?;
        // Three-way decision per iteration:
        //   1. Nothing pushed-but-not-acked → queue an urgent (high-lane) allocation. The handle
        //      holds no buffer and has nothing of its own to wait on, so it must be served — and is:
        //      `WriteHandleLimiter` admits `write_buffer_budget / write_part_size` handles exactly so
        //      one filling buffer each fits, and every other claim on that budget frees without a
        //      FUSE thread. So this waits on request completion, never on another blocked writer.
        //   2. Spare capacity → take it without queueing. `try_get_buffer_mut` succeeds only when
        //      nothing is pending, so slack can't jump parked readers or writers. Only this branch
        //      lets the queue reach a depth above one.
        //   3. Otherwise → drain one response from our own pipeline and re-evaluate. While we have
        //      recourse, this keeps append allocations out of *both* lanes, so speculative prefetch
        //      is never preempted by a writer that could recycle its own memory instead.
        loop {
            if self.requests_in_queue == 0 {
                let data = self.pool.get_buffer_mut_async(capacity, BufferKind::Append, None).await;
                return Ok(UploadBuffer { data, hasher });
            }
            if let Some(data) = self.pool.try_get_buffer_mut(capacity, BufferKind::Append, None) {
                return Ok(UploadBuffer { data, hasher });
            }
            trace!("wait for the next request to be processed");
            if !self.consume_next_response().await? {
                return Err(UploadError::UploadAlreadyTerminated);
            }
        }
    }

    /// Wait on the response channel, updating the state of the [AppendUploadQueue] when the next response arrives.
    ///
    /// Returns `true` if a response was successfully consumed, or `false` if response channel was closed.
    async fn consume_next_response(&mut self) -> Result<bool, UploadError<Client::ClientError>> {
        // Loop at most once (when first receiving a ChecksumAlgorithm event).
        loop {
            let Ok(event) = self.event_receiver.recv().await else {
                return Ok(false);
            };
            match event {
                AppendUploadEvent::ChecksumAlgorithm(checksum_algorithm) => {
                    // Set the detected algorithm, even though we don't expect to be used.
                    // This is because `consume_next_response` is invoked in two cases:
                    // * after a buffer has already been sent, which implies that we had already received the first event with the algorithm,
                    // * or on completion for empty uploads, when the algorithm will not be used anyway.
                    trace!(?checksum_algorithm, "received checksum algorithm");
                    self.checksum_algorithm = Some(checksum_algorithm);
                    continue;
                }
                AppendUploadEvent::PutResponse(result) => {
                    trace!(?result, "received result");
                    self.requests_in_queue -= 1;
                    self.last_known_result = Some(result);
                    return Ok(true);
                }
                AppendUploadEvent::Error(upload_error) => return Err(upload_error),
            }
        }
    }

    /// The checksum algorithm of the appends, which the background task sends first, once it has
    /// checked the object it appends to.
    async fn checksum_algorithm(&mut self) -> Result<Option<ChecksumAlgorithm>, UploadError<Client::ClientError>> {
        if let Some(checksum_algorithm) = &self.checksum_algorithm {
            return Ok(checksum_algorithm.clone());
        }
        match self
            .event_receiver
            .recv()
            .await
            .map_err(|_| UploadError::UploadAlreadyTerminated)?
        {
            AppendUploadEvent::ChecksumAlgorithm(checksum_algorithm) => {
                Ok(self.checksum_algorithm.insert(checksum_algorithm).clone())
            }
            AppendUploadEvent::PutResponse(_) => {
                unreachable!("cannot receive a response event before the checksum algorithm");
            }
            AppendUploadEvent::Error(upload_error) => Err(upload_error),
        }
    }
}

async fn get_checksum_algorithm<Client>(
    client: &Client,
    params: &AppendUploadQueueParams,
) -> Result<Option<ChecksumAlgorithm>, UploadError<Client::ClientError>>
where
    Client: ObjectClient + Send + Sync + 'static,
{
    if params.initial_offset == 0 {
        // If we are creating a new object or overwriting (truncate), use the default checksum algorithm.
        return Ok(params.default_checksum_algorithm.clone());
    }
    // We are appending to an existing object, find out which checksum algorithm it uses.
    let head_object = client
        .head_object(
            &params.bucket,
            &params.key,
            &HeadObjectParams::new().checksum_mode(Some(ChecksumMode::Enabled)),
        )
        .await?;

    trace!(?head_object, "received head_object response");
    if Some(&head_object.etag) != params.initial_etag.as_ref() {
        // Fail early if the etag has changed.
        trace!(?head_object, initial_etag=?params.initial_etag, "mismatching etag");
        return Err(UploadError::PutRequestFailed(ObjectClientError::ServiceError(
            PutObjectError::PreconditionFailed,
        )));
    }
    Ok(head_object.checksum.algorithms().first().cloned())
}

/// Run the main loop waiting on new buffers to append to the S3 object.
async fn run_append_loop<Client>(
    client: Client,
    params: AppendUploadQueueParams,
    buffer_receiver: &Receiver<UploadBuffer>,
    event_sender: &Sender<AppendUploadEvent<Client::ClientError>>,
) -> Result<(), UploadError<Client::ClientError>>
where
    Client: ObjectClient + Send + Sync + 'static,
{
    // Always send the checksum algorithm first.
    let checksum_algorithm = get_checksum_algorithm(&client, &params).await?;
    event_sender
        .send(AppendUploadEvent::ChecksumAlgorithm(checksum_algorithm))
        .await
        .map_err(|_| UploadError::UploadAlreadyTerminated)?;

    let bucket = params.bucket;
    let key = params.key;
    let sse = params.server_side_encryption;
    let mut etag = params.initial_etag;
    let mut offset = params.initial_offset;
    // Only meaningful for the first PutObject (offset == 0); computed once up front.
    let content_type = if offset == 0 {
        infer_content_type(&key, params.content_type_detection)
    } else {
        None
    };

    while let Ok(buffer) = buffer_receiver.recv().await {
        let buffer_len = buffer.len();
        let result = append(
            &client,
            &bucket,
            &key,
            buffer,
            offset,
            etag.take(),
            sse.clone(),
            content_type.as_deref(),
        )
        .await?;

        offset += buffer_len as u64;
        etag = Some(result.etag.clone());

        // Send response to the [AppendUploadQueue].
        event_sender
            .send(AppendUploadEvent::PutResponse(result))
            .await
            .map_err(|_| UploadError::UploadAlreadyTerminated)?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn append<Client: ObjectClient>(
    client: &Client,
    bucket: &str,
    key: &str,
    buffer: UploadBuffer,
    offset: u64,
    etag: Option<ETag>,
    server_side_encryption: ServerSideEncryption,
    content_type: Option<&str>,
) -> Result<PutObjectResult, UploadError<Client::ClientError>> {
    trace!(key, offset, len = buffer.len(), "preparing PutObject request");
    let (data, checksum) = buffer.freeze()?;
    let mut request_params = if offset == 0 {
        PutObjectSingleParams::new()
    } else {
        PutObjectSingleParams::new_for_append(offset)
    };
    // Condition the request on the ETag whenever we know it, i.e. unless this is the first request
    // for a new file or one opened with `O_TRUNC`: if someone else has replaced the object in the
    // meantime, the request fails instead of overwriting what they wrote, avoiding potential data loss.
    request_params = request_params.if_match(etag);
    let (sse_type, key_id) = server_side_encryption
        .into_inner()
        .map_err(UploadError::SseCorruptedError)?;
    request_params.checksum = checksum;
    request_params.server_side_encryption = sse_type;
    request_params.ssekms_key_id = key_id;
    if offset == 0
        && let Some(content_type) = content_type
    {
        trace!(key, content_type, "detected content type for incremental upload");
        request_params = request_params.add_custom_header("Content-Type".to_owned(), content_type.to_owned());
    }
    client
        .put_object_single(bucket, key, &request_params, data)
        .await
        .map_err(UploadError::PutRequestFailed)
}

#[derive(Debug)]
struct UploadBuffer {
    data: PoolBufferMut,
    // Running checksum for the data.
    hasher: ChecksumHasher,
}

impl UploadBuffer {
    /// Write a slice to the buffer. The slice will be trimmed to fit into the buffer,
    /// remaining slice is returned back to the caller.
    fn write<'a>(&mut self, mut slice: &'a [u8]) -> Result<&'a [u8], ChecksumHasherError> {
        let remaining = self.data.append_from_slice(&mut slice);
        self.hasher.update(slice)?;
        Ok(remaining)
    }

    fn is_full(&self) -> bool {
        self.data.is_full()
    }

    fn len(&self) -> usize {
        self.data.len()
    }

    fn freeze(self) -> Result<(Bytes, Option<UploadChecksum>), ChecksumHasherError> {
        let checksum = self.hasher.finalize()?;
        let bytes = Bytes::from_owner(self.data);
        Ok((bytes, checksum))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::time::Duration;

    use crate::fs::UploadChecksumAlgorithm;
    use crate::memory::{CandidateSize, PagedPool};
    use crate::sync::Arc;

    use super::super::{Uploader, UploaderConfig};
    use super::*;

    use futures::executor::ThreadPool;
    use mountpoint_s3_client::error::{ObjectClientError, PutObjectError};
    use mountpoint_s3_client::failure_client::{CountdownFailureConfig, countdown_failure_client};
    use mountpoint_s3_client::mock_client::{MockClient, MockObject};
    use mountpoint_s3_client::types::{ChecksumAlgorithm, ETag, GetObjectParams, GetObjectResponse};
    use test_case::{test_case, test_matrix};
    use tokio::time::sleep;

    fn new_uploader_for_test<Client>(
        client: Client,
        buffer_size: usize,
        server_side_encryption: Option<ServerSideEncryption>,
        default_checksum_algorithm: Option<UploadChecksumAlgorithm>,
    ) -> Uploader<Client>
    where
        Client: ObjectClient + Clone + Send + Sync + 'static,
    {
        let pool = PagedPool::config()
            .with_candidate_sizes([
                CandidateSize::new(client.read_part_size()),
                CandidateSize::new(client.write_part_size()),
            ])
            .with_minimum_memory_limit()
            .build();
        let runtime = Runtime::new(ThreadPool::builder().pool_size(1).create().unwrap());
        Uploader::new(
            client,
            runtime,
            pool,
            UploaderConfig::new(buffer_size)
                .server_side_encryption(server_side_encryption.unwrap_or_default())
                .default_checksum_algorithm(default_checksum_algorithm),
        )
    }

    #[test_case(None)]
    #[test_case(Some(MockObject::ramp(0xaa, 2 * 1024 * 1024, ETag::for_tests()).with_computed_checksums(&[ChecksumAlgorithm::Crc32c])))]
    #[test_case(Some(MockObject::constant(0xab, 20, ETag::for_tests()).with_computed_checksums(&[ChecksumAlgorithm::Crc32c])))]
    #[test_case(Some(MockObject::from([]).with_computed_checksums(&[ChecksumAlgorithm::Crc32c])))]
    #[test_case(Some(MockObject::from([0xbb; 128])))]
    #[test_case(Some(MockObject::from([0xbb; 128]).with_computed_checksums(&[ChecksumAlgorithm::Crc64nvme])))]
    #[test_case(Some(MockObject::from([0xbb; 128]).with_computed_checksums(&[ChecksumAlgorithm::Crc32c])))]
    #[test_case(Some(MockObject::from([0xbb; 128]).with_computed_checksums(&[ChecksumAlgorithm::Crc32])))]
    #[test_case(Some(MockObject::from([0xbb; 128]).with_computed_checksums(&[ChecksumAlgorithm::Sha1])))]
    #[test_case(Some(MockObject::from([0xbb; 128]).with_computed_checksums(&[ChecksumAlgorithm::Sha256])))]
    #[tokio::test]
    async fn test_append_align_with_buffer(existing_object: Option<MockObject>) {
        let bucket = "bucket";
        let key = "hello";
        let mut expected_content = Vec::new();

        let client = Arc::new(MockClient::config().bucket(bucket).part_size(32).build());

        // Create the "before append" object for the test
        let mut existing_object = existing_object;
        if let Some(object) = &mut existing_object {
            client.add_object(key, object.clone());
            expected_content.extend_from_slice(&object.read(0, object.len()));
        }

        let buffer_size = 256;
        let uploader = new_uploader_for_test(client.clone(), buffer_size, None, None);
        let mut offset = existing_object.as_ref().map_or(0, |object| object.len() as u64);
        let initial_etag = existing_object.map(|object| object.etag());
        let mut upload_request =
            uploader.start_incremental_upload(bucket.to_owned(), key.to_owned(), offset, initial_etag);

        // Write some data
        let append_data = [0xaa; 128];
        expected_content.extend_from_slice(&append_data);
        offset += upload_request
            .write(offset, &append_data)
            .await
            .expect("write should succeed") as u64;

        // The buffer should be updated
        let buffer = upload_request.buffer.as_ref().unwrap();
        assert_eq!(buffer_size, buffer.data.capacity());
        assert_eq!(&append_data, &buffer.data[..buffer.len()]);

        // Write more data to make the buffer full
        let append_data = [0xab; 128];
        expected_content.extend_from_slice(&append_data);
        upload_request
            .write(offset, &append_data)
            .await
            .expect("write should succeed");

        // The upload should be started and the buffer should be none
        assert!(upload_request.buffer.is_none());

        // Wait for the upload to complete
        upload_request
            .complete()
            .await
            .expect("upload should complete successfully");

        // Verify content of the object
        let get_request = client
            .get_object(bucket, key, &GetObjectParams::default())
            .await
            .expect("get_object failed");
        let actual = get_request.collect().await.expect("failed to collect body");
        assert_eq!(expected_content, *actual);
    }

    #[test_case(None)]
    #[test_case(Some(MockObject::ramp(0xaa, 2 * 1024 * 1024, ETag::for_tests()).with_computed_checksums(&[ChecksumAlgorithm::Crc32c])))]
    #[test_case(Some(MockObject::constant(0xab, 20, ETag::for_tests()).with_computed_checksums(&[ChecksumAlgorithm::Crc32c])))]
    #[test_case(Some(MockObject::from([]).with_computed_checksums(&[ChecksumAlgorithm::Crc32c])))]
    #[test_case(Some(MockObject::from([0xbb; 128])))]
    #[test_case(Some(MockObject::from([0xbb; 128]).with_computed_checksums(&[ChecksumAlgorithm::Crc64nvme])))]
    #[test_case(Some(MockObject::from([0xbb; 128]).with_computed_checksums(&[ChecksumAlgorithm::Crc32c])))]
    #[test_case(Some(MockObject::from([0xbb; 128]).with_computed_checksums(&[ChecksumAlgorithm::Crc32])))]
    #[test_case(Some(MockObject::from([0xbb; 128]).with_computed_checksums(&[ChecksumAlgorithm::Sha1])))]
    #[test_case(Some(MockObject::from([0xbb; 128]).with_computed_checksums(&[ChecksumAlgorithm::Sha256])))]
    #[tokio::test]
    async fn test_append_not_align_with_buffer(existing_object: Option<MockObject>) {
        let bucket = "bucket";
        let key = "hello";
        let mut expected_content = Vec::new();

        let client = Arc::new(MockClient::config().bucket(bucket).part_size(32).build());
        // Create the "before append" object for the test
        let mut existing_object = existing_object;
        if let Some(object) = &mut existing_object {
            client.add_object(key, object.clone());
            expected_content.extend_from_slice(&object.read(0, object.len()));
        }

        let buffer_size = 256;
        let uploader = new_uploader_for_test(client.clone(), buffer_size, None, None);
        let mut offset = existing_object.as_ref().map_or(0, |object| object.len() as u64);
        let initial_etag = existing_object.map(|object| object.etag());
        let mut upload_request =
            uploader.start_incremental_upload(bucket.to_owned(), key.to_owned(), offset, initial_etag);

        // Write some data and verify that buffer length should not grow larger than configured capacity
        let append_data = [0xaa; 384];
        expected_content.extend_from_slice(&append_data);
        offset += upload_request
            .write(offset, &append_data)
            .await
            .expect("write should succeed") as u64;
        let buffer = upload_request.buffer.as_ref().unwrap();
        assert!(buffer.len() < buffer_size);

        // Write more data and verify buffer length
        let append_data = [0xab; 256];
        expected_content.extend_from_slice(&append_data);
        upload_request
            .write(offset, &append_data)
            .await
            .expect("write should succeed");
        let buffer = upload_request.buffer.as_ref().unwrap();
        assert!(buffer.len() < buffer_size);

        // Wait for the upload to complete
        upload_request
            .complete()
            .await
            .expect("upload should complete successfully");

        // Verify content of the object
        let get_request = client
            .get_object(bucket, key, &GetObjectParams::default())
            .await
            .expect("get_object failed");
        let actual = get_request.collect().await.expect("failed to collect body");
        assert_eq!(expected_content, *actual);
    }

    #[test_case(None, None)]
    #[test_case(None, Some(UploadChecksumAlgorithm::Crc64nvme))]
    #[test_case(None, Some(UploadChecksumAlgorithm::Crc32c))]
    #[test_case(Some(&[]), Some(UploadChecksumAlgorithm::Crc32c))]
    #[test_case(Some(&[ChecksumAlgorithm::Crc64nvme]), None)]
    #[test_case(Some(&[ChecksumAlgorithm::Crc32c]), None)]
    #[test_case(Some(&[ChecksumAlgorithm::Crc32]), None)]
    #[test_case(Some(&[ChecksumAlgorithm::Sha1]), None)]
    #[test_case(Some(&[ChecksumAlgorithm::Sha256]), None)]
    #[tokio::test]
    async fn test_append_respects_checksums(
        existing_object_checksum_algorithms: Option<&[ChecksumAlgorithm]>,
        default_checksum_algorithm: Option<UploadChecksumAlgorithm>,
    ) {
        let bucket = "bucket";
        let key = "hello";

        let client = Arc::new(MockClient::config().bucket(bucket).part_size(32).build());

        let default_algorithm = default_checksum_algorithm.map(ChecksumAlgorithm::from);
        let mut expected_checksum_algorithm = default_algorithm.as_slice();
        let mut expected_content = Vec::new();
        let mut offset = 0;
        let mut initial_etag = None;
        if let Some(algorithms) = existing_object_checksum_algorithms {
            let existing_content = [0xbb; 128];
            let object = MockObject::from(&existing_content).with_computed_checksums(algorithms);
            expected_content.extend_from_slice(&existing_content);
            expected_checksum_algorithm = algorithms;

            offset = object.len() as u64;
            initial_etag = Some(object.etag());
            // Create the "before append" object for the test
            client.add_object(key, object);
        }

        let buffer_size = 256;
        let uploader = new_uploader_for_test(client.clone(), buffer_size, None, default_checksum_algorithm);
        let mut upload_request =
            uploader.start_incremental_upload(bucket.to_owned(), key.to_owned(), offset, initial_etag);

        // Write some data
        let append_data = [0xaa; 384];
        expected_content.extend_from_slice(&append_data);
        upload_request
            .write(offset, &append_data)
            .await
            .expect("write should succeed");

        // Wait for the upload to complete
        upload_request
            .complete()
            .await
            .expect("upload should complete successfully");

        // Verify content of the object
        let get_request = client
            .get_object(
                bucket,
                key,
                &GetObjectParams::default().checksum_mode(Some(ChecksumMode::Enabled)),
            )
            .await
            .expect("get_object failed");

        let checksum = get_request.get_object_checksum().expect("failed to get checksum");
        // A new object uploaded without a checksum gets S3's default CRC64NVME checksum.
        if existing_object_checksum_algorithms.is_none() && default_checksum_algorithm.is_none() {
            expected_checksum_algorithm = &[ChecksumAlgorithm::Crc64nvme];
        }
        assert_eq!(checksum.algorithms(), expected_checksum_algorithm);

        let actual = get_request.collect().await.expect("failed to collect body");
        assert_eq!(expected_content, *actual);
    }

    #[test_case(None)]
    #[test_case(Some(MockObject::ramp(0xaa, 2 * 1024 * 1024, ETag::for_tests()).with_computed_checksums(&[ChecksumAlgorithm::Crc32c])))]
    #[test_case(Some(MockObject::constant(0xab, 20, ETag::for_tests()).with_computed_checksums(&[ChecksumAlgorithm::Crc32c])))]
    #[test_case(Some(MockObject::from([]).with_computed_checksums(&[ChecksumAlgorithm::Crc32c])))]
    #[test_case(Some(MockObject::from([0xbb; 128]).with_computed_checksums(&[ChecksumAlgorithm::Crc32c])))]
    #[tokio::test]
    async fn test_append_empty(existing_object: Option<MockObject>) {
        let bucket = "bucket";
        let key = "hello";
        let mut expected_content = Vec::new();

        let client = Arc::new(MockClient::config().bucket(bucket).part_size(32).build());
        // Create the "before append" object for the test
        let mut existing_object = existing_object;
        if let Some(object) = &mut existing_object {
            client.add_object(key, object.clone());
            expected_content.extend_from_slice(&object.read(0, object.len()));
        }

        let buffer_size = 256;
        let uploader = new_uploader_for_test(client.clone(), buffer_size, None, None);
        let initial_offset = existing_object.as_ref().map_or(0, |object| object.len() as u64);
        let initial_etag = existing_object.map(|object| object.etag());
        let upload_request =
            uploader.start_incremental_upload(bucket.to_owned(), key.to_owned(), initial_offset, initial_etag);
        // Wait for the upload to complete
        upload_request
            .complete()
            .await
            .expect("upload should complete successfully");

        // Verify content of the object
        let get_request = client
            .get_object(bucket, key, &GetObjectParams::default())
            .await
            .expect("get_object failed");
        let actual = get_request.collect().await.expect("failed to collect body");
        assert_eq!(expected_content, *actual);
    }

    #[tokio::test]
    async fn test_append_failure_at_completion() {
        let bucket = "bucket";
        let key = "hello";

        let client = Arc::new(MockClient::config().bucket(bucket).part_size(32).build());
        // Create the "before append" object for the test
        let existing_object = MockObject::from([0xbb; 20]).with_computed_checksums(&[ChecksumAlgorithm::Crc32c]);
        client.add_object(key, existing_object.clone());

        let buffer_size = 256;
        let uploader = new_uploader_for_test(client.clone(), buffer_size, None, None);

        // Test append with a wrong offset
        let initial_offset = (existing_object.len() - 1) as u64;
        let initial_etag = existing_object.etag();
        let mut upload_request =
            uploader.start_incremental_upload(bucket.to_owned(), key.to_owned(), initial_offset, Some(initial_etag));

        let append_data = [0xaa; 128];
        upload_request
            .write(initial_offset, &append_data)
            .await
            .expect("write should succeed");
        // Verify that the request fails at completion
        assert!(matches!(
            upload_request.complete().await,
            Err(UploadError::PutRequestFailed(_))
        ));
    }

    #[tokio::test]
    async fn test_append_partial_failure_at_completion() {
        let bucket = "bucket";
        let key = "hello";
        let mut expected_content = Vec::new();

        let client = Arc::new(MockClient::config().bucket(bucket).part_size(32).build());

        let mut put_single_failures = HashMap::new();
        put_single_failures.insert(2, ObjectClientError::ServiceError(PutObjectError::BadChecksum));
        let failure_client = Arc::new(countdown_failure_client(
            client.clone(),
            CountdownFailureConfig {
                put_single_failures,
                ..Default::default()
            },
        ));

        // Create the "before append" object for the test
        let existing_object = MockObject::from([0xbb; 20]).with_computed_checksums(&[ChecksumAlgorithm::Crc32c]);
        client.add_object(key, existing_object.clone());
        expected_content.extend_from_slice(&existing_object.read(0, existing_object.len()));

        let buffer_size = 256;
        let uploader = new_uploader_for_test(failure_client, buffer_size, None, None);
        let initial_offset = existing_object.len() as u64;
        let initial_etag = existing_object.etag();
        let mut upload_request =
            uploader.start_incremental_upload(bucket.to_owned(), key.to_owned(), initial_offset, Some(initial_etag));

        // Write data more than the buffer capacity as the first append should succeed
        let append_data = [0xab; 384];
        expected_content.extend_from_slice(&append_data[..buffer_size]);
        upload_request
            .write(initial_offset, &append_data)
            .await
            .expect("write should succeed");

        // Verify that the request fails and the error is surfaced
        let result = upload_request.complete().await;
        assert!(matches!(result, Err(UploadError::PutRequestFailed(_))));

        // Verify that object is partially appended from the first request
        let get_request = client
            .get_object(bucket, key, &GetObjectParams::default())
            .await
            .expect("get_object failed");
        let actual = get_request.collect().await.expect("failed to collect body");
        assert_eq!(expected_content, *actual);
    }

    #[tokio::test]
    async fn test_append_failure_during_write() {
        let bucket = "bucket";
        let key = "hello";

        let client = Arc::new(MockClient::config().bucket(bucket).part_size(32).build());
        // Create the "before append" object for the test
        let existing_object = MockObject::from([0xbb; 20]).with_computed_checksums(&[ChecksumAlgorithm::Crc32c]);
        client.add_object(key, existing_object.clone());

        let buffer_size = 256;
        let uploader = new_uploader_for_test(client.clone(), buffer_size, None, None);

        // Test append with a wrong offset
        let mut offset = (existing_object.len() - 1) as u64;
        let initial_etag = existing_object.etag();
        let mut upload_request =
            uploader.start_incremental_upload(bucket.to_owned(), key.to_owned(), offset, Some(initial_etag));

        // Keep writing and it should fail eventually
        let mut write_success_count = 0;
        let max_retries = 10000;
        let append_data = [0xab; 256];
        while write_success_count < max_retries {
            match upload_request.write(offset, &append_data).await {
                Ok(len) => {
                    offset += len as u64;
                    write_success_count += 1;
                }
                Err(e) => {
                    assert!(matches!(e, UploadError::PutRequestFailed(_)));
                    break;
                }
            }
        }
        assert!(
            write_success_count < max_retries,
            "retry count should not have been exhausted"
        );

        // Verify that the pipeline cannot be used after failure
        assert!(matches!(
            upload_request.write(offset, b"some data").await,
            Err(UploadError::UploadAlreadyTerminated)
        ));
        assert!(matches!(
            upload_request.complete().await,
            Err(UploadError::UploadAlreadyTerminated)
        ));
    }

    #[tokio::test]
    async fn test_append_partial_failure_during_write() {
        let bucket = "bucket";
        let key = "hello";
        let mut expected_content = Vec::new();

        let client = Arc::new(MockClient::config().bucket(bucket).part_size(32).build());

        let mut put_single_failures = HashMap::new();
        put_single_failures.insert(2, ObjectClientError::ServiceError(PutObjectError::BadChecksum));
        let failure_client = Arc::new(countdown_failure_client(
            client.clone(),
            CountdownFailureConfig {
                put_single_failures,
                ..Default::default()
            },
        ));

        // Create the "before append" object for the test
        let existing_object = MockObject::from([0xbb; 20]).with_computed_checksums(&[ChecksumAlgorithm::Crc32c]);
        client.add_object(key, existing_object.clone());
        expected_content.extend_from_slice(&existing_object.read(0, existing_object.len()));

        let buffer_size = 256;
        let uploader = new_uploader_for_test(failure_client, buffer_size, None, None);
        let mut offset = existing_object.len() as u64;
        let initial_etag = existing_object.etag();
        let mut upload_request =
            uploader.start_incremental_upload(bucket.to_owned(), key.to_owned(), offset, Some(initial_etag));

        // Keep writing and it should fail eventually
        let mut write_success_count = 0;

        let max_retries = 10000;
        let append_data = [0xab; 256];
        // The first request will succeed so we update the expected content
        expected_content.extend_from_slice(&append_data);
        while write_success_count < max_retries {
            match upload_request.write(offset, &append_data).await {
                Ok(len) => {
                    offset += len as u64;
                    write_success_count += 1;
                }
                Err(e) => {
                    assert!(matches!(e, UploadError::PutRequestFailed(_)));
                    break;
                }
            }
        }
        assert!(
            write_success_count < max_retries,
            "retry count should not have been exhausted"
        );

        // Verify that the pipeline cannot be used after failure
        assert!(matches!(
            upload_request.write(offset, b"some data").await,
            Err(UploadError::UploadAlreadyTerminated)
        ));
        assert!(matches!(
            upload_request.complete().await,
            Err(UploadError::UploadAlreadyTerminated)
        ));

        // Verify that object is partially appended from the first request
        let get_request = client
            .get_object(bucket, key, &GetObjectParams::default())
            .await
            .expect("get_object failed");
        let actual = get_request.collect().await.expect("failed to collect body");
        assert_eq!(expected_content, *actual);
    }

    #[tokio::test]
    #[test_matrix([true, false], [Duration::ZERO, Duration::from_secs(1)])]
    async fn test_append_failure_on_object_replaced(replace_before_start: bool, sleep_before_write: Duration) {
        let bucket = "bucket";
        let key = "hello";

        let client = Arc::new(MockClient::config().bucket(bucket.to_owned()).part_size(32).build());
        // Create the "before append" object for the test
        let existing_object = MockObject::from([0xbb; 20]).with_computed_checksums(&[ChecksumAlgorithm::Crc32c]);
        client.add_object(key, existing_object.clone());

        let buffer_size = 256;
        let uploader = new_uploader_for_test(client.clone(), buffer_size, None, None);

        if replace_before_start {
            // Replace the existing object
            let replacing_object =
                MockObject::from(vec![0xcc; 20]).with_computed_checksums(&[ChecksumAlgorithm::Crc32c]);
            client.add_object(key, replacing_object.clone());
        }

        // Start appending
        let mut offset = existing_object.len() as u64;
        let initial_etag = existing_object.etag();
        let mut upload_request =
            uploader.start_incremental_upload(bucket.to_owned(), key.to_owned(), offset, Some(initial_etag));

        if !replace_before_start {
            // Replace the existing object
            let replacing_object =
                MockObject::from(vec![0xcc; 20]).with_computed_checksums(&[ChecksumAlgorithm::Crc32c]);
            client.add_object(key, replacing_object.clone());
        }

        if !sleep_before_write.is_zero() {
            sleep(sleep_before_write).await;
        }

        // Keep writing and it should fail eventually
        let mut write_success_count = 0;
        let max_retries = 10000;
        let append_data = [0xab; 256];
        while write_success_count < max_retries {
            match upload_request.write(offset, &append_data).await {
                Ok(len) => {
                    offset += len as u64;
                    write_success_count += 1;
                }
                Err(e) => {
                    assert!(matches!(
                        e,
                        UploadError::PutRequestFailed(ObjectClientError::ServiceError(
                            PutObjectError::PreconditionFailed
                        ))
                    ));
                    break;
                }
            }
        }
        assert!(
            write_success_count < max_retries,
            "retry count should not have been exhausted"
        );

        // Verify that the pipeline cannot be used after failure
        assert!(matches!(
            upload_request.write(offset, b"some data").await,
            Err(UploadError::UploadAlreadyTerminated)
        ));
        assert!(matches!(
            upload_request.complete().await,
            Err(UploadError::UploadAlreadyTerminated)
        ));
    }

    #[tokio::test]
    async fn test_append_at_offset_zero_fails_on_object_replaced() {
        let bucket = "bucket";
        let key = "hello";

        let client = Arc::new(MockClient::config().bucket(bucket).part_size(32).build());
        let existing_object = MockObject::from([]).with_computed_checksums(&[ChecksumAlgorithm::Crc32c]);
        client.add_object(key, existing_object.clone());

        let buffer_size = 256;
        let uploader = new_uploader_for_test(client.clone(), buffer_size, None, None);

        // Start appending to the empty object, pinning its ETag.
        let mut upload_request =
            uploader.start_incremental_upload(bucket.to_owned(), key.to_owned(), 0, Some(existing_object.etag()));

        // Replace the object out from under us, invalidating the ETag we pinned.
        const REPLACED_CONTENT: &[u8] = b"replaced";
        client.add_object(
            key,
            MockObject::from(REPLACED_CONTENT).with_computed_checksums(&[ChecksumAlgorithm::Crc32c]),
        );

        // The write only buffers, so it succeeds; the precondition is evaluated by the PutObject
        // that completion issues.
        upload_request
            .write(0, &[0xaa; 128])
            .await
            .expect("buffering a write should succeed");
        let error = upload_request
            .complete()
            .await
            .expect_err("appending to a replaced object should fail");
        assert!(
            matches!(
                error,
                UploadError::PutRequestFailed(ObjectClientError::ServiceError(PutObjectError::PreconditionFailed))
            ),
            "expected a precondition failure, got {error:?}"
        );

        // The failed upload must not have modified the object.
        let get_request = client
            .get_object(bucket, key, &GetObjectParams::default())
            .await
            .expect("get_object failed");
        let actual = get_request.collect().await.expect("failed to collect body");
        assert_eq!(REPLACED_CONTENT, &*actual);
    }

    #[test_case(None)]
    #[test_case(Some(MockObject::from([]).with_computed_checksums(&[ChecksumAlgorithm::Crc32c])))]
    #[test_case(Some(MockObject::from([0xbb; 20]).with_computed_checksums(&[ChecksumAlgorithm::Crc32c])))]
    #[tokio::test]
    async fn test_append_without_etag_is_unconditional(existing_object: Option<MockObject>) {
        let bucket = "bucket";
        let key = "hello";

        let client = Arc::new(MockClient::config().bucket(bucket).part_size(32).build());
        if let Some(object) = existing_object {
            client.add_object(key, object);
        }

        let buffer_size = 256;
        let uploader = new_uploader_for_test(client.clone(), buffer_size, None, None);

        // Offset 0 with no ETag, as `FileHandleState` sets up a create or an `O_TRUNC` overwrite.
        let mut upload_request = uploader.start_incremental_upload(bucket.to_owned(), key.to_owned(), 0, None);

        let content = [0xaa; 128];
        upload_request
            .write(0, &content)
            .await
            .expect("write should be buffered");
        upload_request
            .complete()
            .await
            .expect("unconditional upload should succeed");

        let get_request = client
            .get_object(bucket, key, &GetObjectParams::default())
            .await
            .expect("get_object failed");
        let actual = get_request.collect().await.expect("failed to collect body");
        assert_eq!(content, *actual);
    }

    #[tokio::test]
    async fn test_append_failure_on_out_of_order() {
        let bucket = "bucket";
        let key = "hello";

        let client = Arc::new(MockClient::config().bucket(bucket).part_size(32).build());

        let buffer_size = 256;
        let uploader = new_uploader_for_test(client.clone(), buffer_size, None, None);
        let mut upload_request = uploader.start_incremental_upload(bucket.to_owned(), key.to_owned(), 0, None);

        // Write some data
        let append_data = [0xaa; 128];
        upload_request
            .write(0, &append_data)
            .await
            .expect("write should succeed");

        let next_offset = append_data.len() as u64;
        let wrong_offset = next_offset + 1;
        let error = upload_request
            .write(wrong_offset, &append_data)
            .await
            .expect_err("out-of-order write should fail");

        assert!(matches!(error, UploadError::OutOfOrderWrite { .. }));
    }

    #[test_case(Some("aws:kmr"), Some("some_key_alias"))]
    #[test_case(Some("aws:kms"), Some("some_key_ali`s"))]
    #[test_case(None, Some("some_key_alias"))]
    #[test_case(Some("aws:kms"), None)]
    #[tokio::test]
    async fn test_append_with_corrupted_sse_test(sse_type_corrupted: Option<&str>, key_id_corrupted: Option<&str>) {
        let bucket = "bucket";
        let key = "hello";

        let client = Arc::new(MockClient::config().bucket(bucket).part_size(32).build());
        // Create the "before append" object for the test
        let existing_object = MockObject::from([0xbb; 20]).with_computed_checksums(&[ChecksumAlgorithm::Crc32c]);
        client.add_object(key, existing_object.clone());

        let buffer_size = 256;
        let server_side_encryption =
            ServerSideEncryption::new(Some("aws:kms".to_string()), Some("some_key_alias".to_string()));
        let mut uploader = new_uploader_for_test(client.clone(), buffer_size, Some(server_side_encryption), None);

        // Corrupt the server side encryption settings
        uploader
            .server_side_encryption
            .corrupt_data(sse_type_corrupted.map(String::from), key_id_corrupted.map(String::from));

        let initial_offset = existing_object.len() as u64;
        let initial_etag = existing_object.etag();
        let mut upload_request =
            uploader.start_incremental_upload(bucket.to_owned(), key.to_owned(), initial_offset, Some(initial_etag));

        let append_data = [0xaa; 128];
        upload_request
            .write(initial_offset, &append_data)
            .await
            .expect("write should succeed");

        // Verify that the request fails at completion
        assert!(matches!(
            upload_request.complete().await,
            Err(UploadError::SseCorruptedError(_))
        ));
    }

    #[tokio::test]
    async fn test_append_with_good_sse_test() {
        let bucket = "bucket";
        let key = "hello";
        let mut expected_content = Vec::new();

        let client = Arc::new(MockClient::config().bucket(bucket).part_size(32).build());
        // Create the "before append" object for the test
        let existing_object = MockObject::from([0xbb; 20]).with_computed_checksums(&[ChecksumAlgorithm::Crc32c]);
        client.add_object(key, existing_object.clone());
        expected_content.extend_from_slice(&existing_object.read(0, existing_object.len()));

        let buffer_size = 256;
        let server_side_encryption =
            ServerSideEncryption::new(Some("aws:kms".to_string()), Some("some_key_alias".to_string()));
        let uploader = new_uploader_for_test(client.clone(), buffer_size, Some(server_side_encryption), None);

        let initial_offset = existing_object.len() as u64;
        let initial_etag = existing_object.etag();
        let mut upload_request =
            uploader.start_incremental_upload(bucket.to_owned(), key.to_owned(), initial_offset, Some(initial_etag));

        let append_data = [0xaa; 128];
        expected_content.extend_from_slice(&append_data);
        upload_request
            .write(initial_offset, &append_data)
            .await
            .expect("write should succeed");
        upload_request
            .complete()
            .await
            .expect("upload with sse should complete successfully");

        // Verify content of the object
        let get_request = client
            .get_object(bucket, key, &GetObjectParams::default())
            .await
            .expect("get_object failed");
        let actual = get_request.collect().await.expect("failed to collect body");
        assert_eq!(expected_content, *actual);
    }

    #[test_case(8 * 1024, 128, 10)]
    #[test_case(8 * 1024, 16 * 1024, 20)]
    #[tokio::test]
    async fn test_append_on_low_memory(part_size: usize, write_size: usize, part_count: usize) {
        let bucket = "bucket";
        let key = "hello";

        let client = Arc::new(MockClient::config().bucket(bucket).part_size(part_size).build());
        // `MemoryLimiter::new` reserves max(mem_limit/8, 128 MiB) for non-buffer use,
        // so set `mem_limit` just above that floor to leave room for exactly one part.
        // This serializes writes through the allocation queue, exercising the wait-then-wake
        // path on every part.
        const NON_BUFFER_FLOOR: usize = 128 * 1024 * 1024;
        let pool = PagedPool::config()
            .with_candidate_sizes([CandidateSize::new(part_size)])
            .with_memory_limit(NON_BUFFER_FLOOR + part_size)
            .build();

        assert_eq!(pool.memory_available_for_reservation(), part_size);

        let uploader = Uploader::new(
            client.clone(),
            Runtime::new(ThreadPool::builder().pool_size(1).create().unwrap()),
            pool,
            UploaderConfig::new(part_size),
        );

        let mut offset = 0;
        let mut upload_request = uploader.start_incremental_upload(bucket.to_owned(), key.to_owned(), offset, None);
        let mut expected_content = Vec::new();

        // Write enough data to fill multiple parts
        while expected_content.len() < part_count * part_size {
            let append_data = vec![0xaa; write_size];
            expected_content.extend_from_slice(&append_data);
            offset += upload_request
                .write(offset, &append_data)
                .await
                .expect("write should succeed") as u64;
        }

        // Wait for the upload to complete
        upload_request
            .complete()
            .await
            .expect("upload should complete successfully");

        // Verify content of the object
        let get_request = client
            .get_object(bucket, key, &GetObjectParams::default())
            .await
            .expect("get_object failed");
        let actual = get_request.collect().await.expect("failed to collect body");
        assert_eq!(expected_content, *actual);
    }

    /// Two concurrent handles sharing a pool that fits exactly one part at a time.
    /// Each handle's PUT completion must free a buffer that the other handle is waiting
    /// on through the pool's allocation queue.
    #[tokio::test]
    async fn test_append_two_handles_share_one_part() {
        let bucket = "bucket";
        let part_size = 8 * 1024;
        let part_count = 4;

        let client = Arc::new(MockClient::config().bucket(bucket).part_size(part_size).build());
        // `MemoryLimiter::new` reserves max(mem_limit/8, 128 MiB) for non-buffer use,
        // so set `mem_limit` just above that floor to leave room for exactly one part.
        const LIMITER_MIN_RESERVED: usize = 128 * 1024 * 1024;
        let pool = PagedPool::config()
            .with_candidate_sizes([CandidateSize::new(part_size)])
            .with_memory_limit(LIMITER_MIN_RESERVED + part_size)
            .build();
        assert_eq!(pool.memory_available_for_reservation(), part_size);

        let uploader = Uploader::new(
            client.clone(),
            Runtime::new(ThreadPool::builder().pool_size(1).create().unwrap()),
            pool.clone(),
            UploaderConfig::new(part_size),
        );

        async fn drive_handle<Client>(
            mut request: AppendUploadRequest<Client>,
            part_size: usize,
            part_count: usize,
        ) -> Vec<u8>
        where
            Client: ObjectClient + Send + Sync + 'static,
        {
            let mut written = Vec::new();
            let mut offset = 0u64;
            for i in 0..part_count {
                let data = vec![i as u8; part_size];
                written.extend_from_slice(&data);
                offset += request.write(offset, &data).await.expect("write should succeed") as u64;
            }
            request.complete().await.expect("upload should complete");
            written
        }

        let request_a = uploader.start_incremental_upload(bucket.to_owned(), "key_a".to_owned(), 0, None);
        let request_b = uploader.start_incremental_upload(bucket.to_owned(), "key_b".to_owned(), 0, None);
        let (expected_a, expected_b) = tokio::join!(
            drive_handle(request_a, part_size, part_count),
            drive_handle(request_b, part_size, part_count),
        );

        for (key, expected) in [("key_a", expected_a), ("key_b", expected_b)] {
            let get_request = client
                .get_object(bucket, key, &GetObjectParams::default())
                .await
                .expect("get_object failed");
            let actual = get_request.collect().await.expect("failed to collect body");
            assert_eq!(expected, *actual, "content mismatch for {key}");
        }

        assert_eq!(pool.memory_available_for_reservation(), part_size);
    }
}
