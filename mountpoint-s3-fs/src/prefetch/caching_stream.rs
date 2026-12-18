// Copyright (c) 2026 NVIDIA CORPORATION & AFFILIATES. All rights reserved.

use std::ops::Range;
use std::time::Instant;

use futures::task::{Spawn, SpawnExt};
use futures::{Stream, StreamExt, pin_mut};
use mountpoint_s3_client::ObjectClient;
use mountpoint_s3_client::types::GetBodyPart;
use tracing::{Instrument, debug_span, trace, warn};

use crate::async_util::Runtime;
use crate::checksums::{ChecksummedBytes, ChecksummedBytesBuilder};
use crate::data_cache::{BlockIndex, DataCache};
use crate::memory::PagedPool;
use crate::object::ObjectId;
use crate::prefetch::backpressure_controller::ReadWindowAlignmentConfig;
use crate::sync::{Arc, async_channel};

use super::PrefetchReadError;
use super::backpressure_controller::{BackpressureConfig, BackpressureLimiter, new_backpressure_controller};
use super::part::{Part, PartSource};
use super::part_queue::{PartQueueProducer, unbounded_part_queue};
use super::part_stream::{
    ObjectPartStream, RequestRange, RequestReaderOutput, RequestTaskConfig, read_from_client_stream,
};
use super::task::RequestTask;

/// Bound background cache fills across all files. Producers yield after delivering their
/// current block, so queued writes cannot retain the entire download buffer pool.
#[derive(Clone, Debug)]
struct CacheWriteSlots {
    available: async_channel::Receiver<()>,
    returned: async_channel::Sender<()>,
}

impl CacheWriteSlots {
    fn new() -> Self {
        let (returned, available) = async_channel::bounded(16);
        for _ in 0..16 {
            returned.try_send(()).unwrap();
        }
        Self { available, returned }
    }

    async fn acquire(&self) -> CacheWritePermit {
        self.available.recv().await.expect("cache slot sender remains alive");
        CacheWritePermit(self.returned.clone())
    }
}

struct CacheWritePermit(async_channel::Sender<()>);

impl Drop for CacheWritePermit {
    fn drop(&mut self) {
        // The receiver can close when the filesystem is shutting down.
        let _ = self.0.try_send(());
    }
}

/// [ObjectPartStream] implementation which maintains a [DataCache] for the object data
/// retrieved by an [ObjectClient].
#[derive(Debug)]
pub struct CachingPartStream<Cache, Client: ObjectClient + Clone + Send + Sync + 'static> {
    cache: Arc<Cache>,
    runtime: Runtime,
    write_slots: CacheWriteSlots,
    client: Client,
    pool: PagedPool,
}

impl<Cache, Client: ObjectClient + Clone + Send + Sync + 'static> CachingPartStream<Cache, Client> {
    pub fn new(runtime: Runtime, client: Client, pool: PagedPool, cache: Cache) -> Self {
        Self {
            cache: Arc::new(cache),
            write_slots: CacheWriteSlots::new(),
            runtime,
            client,
            pool,
        }
    }
}

impl<Cache, Client> ObjectPartStream<Client> for CachingPartStream<Cache, Client>
where
    Cache: DataCache + Send + Sync + 'static,
    Client: ObjectClient + Clone + Send + Sync + 'static,
{
    fn spawn_request_task(&self, config: RequestTaskConfig) -> RequestTask<Client> {
        let range = config.range;

        let backpressure_config = BackpressureConfig::new(
            &config,
            ReadWindowAlignmentConfig::Disable, // we don't know where S3 request starts, so can not align the read window
        );
        let cursor_state = config.cursor_state.clone();
        let (backpressure_controller, backpressure_limiter) =
            new_backpressure_controller(backpressure_config, cursor_state);
        let (part_queue, part_queue_producer) = unbounded_part_queue();
        trace!(?range, "spawning request");

        let request_task = {
            let request = CachingRequest::new(
                self.client.clone(),
                self.cache.clone(),
                self.runtime.clone(),
                self.write_slots.clone(),
                backpressure_limiter,
                config,
            );
            let span = debug_span!("prefetch", ?range);
            request.get_from_cache(range, part_queue_producer).instrument(span)
        };

        let task_handle = self.runtime.spawn_with_handle(request_task).unwrap();

        RequestTask::from_handle(task_handle, range, part_queue, backpressure_controller)
    }

    fn client(&self) -> &Client {
        &self.client
    }

    fn pool(&self) -> &PagedPool {
        &self.pool
    }
}

#[derive(Debug)]
struct CachingRequest<Client: ObjectClient, Cache> {
    client: Client,
    cache: Arc<Cache>,
    runtime: Runtime,
    write_slots: CacheWriteSlots,
    backpressure_limiter: BackpressureLimiter,
    config: RequestTaskConfig,
}

impl<Client, Cache> CachingRequest<Client, Cache>
where
    Client: ObjectClient + Clone + Send + Sync + 'static,
    Cache: DataCache + Send + Sync + 'static,
{
    fn new(
        client: Client,
        cache: Arc<Cache>,
        runtime: Runtime,
        write_slots: CacheWriteSlots,
        backpressure_limiter: BackpressureLimiter,
        config: RequestTaskConfig,
    ) -> Self {
        Self {
            client,
            cache,
            runtime,
            write_slots,
            backpressure_limiter,
            config,
        }
    }

    // We have changed how often this method is being called after backpressure is used.
    // Before, every time the prefetcher asked for more data and a new RequestTask is
    // spawned, we would first check the cache and fall back to the client at the first
    // cache miss.
    // Now new RequestTasks are only spawned on out-of-order reads, while sequential data
    // is requested via backpressure. This means that a fully sequential read will switch
    // entirely to the client after a single cache miss.
    //
    // In theory, that could mean more requests to S3, but in practice the previous behavior
    // would only be better when we have data cache scattered across the ranges and the new
    // RequestTasks must happen to start somewhere in one of those ranges to benefit from
    // the cache. This change should only affect sequential read workloads.
    async fn get_from_cache(
        mut self,
        range: RequestRange,
        part_queue_producer: PartQueueProducer<Client::ClientError>,
    ) {
        let cache_key = &self.config.object_id;
        let block_size = self.cache.block_size();
        let block_range = self.block_indices_for_byte_range(&range);

        // Scan the blocks and feed them from the cache. If a block is missing or invalid,
        // start a GetObject request on the client for the remainder of the stream.
        // We could check for missing blocks in advance and pre-emptively start a GetObject
        // request, but since this stream is already behind the prefetcher, the delay is
        // already likely negligible.
        let mut block_offset = block_range.start * block_size;
        for block_index in block_range.clone() {
            match self
                .cache
                .get_block(
                    cache_key,
                    block_index,
                    block_offset,
                    range.object_size(),
                    Some(self.backpressure_limiter.cursor_id()),
                )
                .await
            {
                Ok(Some(block)) => {
                    trace!(?cache_key, ?range, block_index, "cache hit");
                    // Cache blocks always contain bytes in the request range
                    let part = try_make_part(&block, block_offset, cache_key, &range, PartSource::Cache).unwrap();

                    part_queue_producer.push(Ok(part));
                    block_offset += block_size;

                    if let Err(e) = self
                        .backpressure_limiter
                        .wait_for_read_window_increment(block_offset)
                        .await
                    {
                        part_queue_producer.push(Err(e));
                        break;
                    }
                    continue;
                }
                Ok(None) => trace!(?cache_key, block_index, ?range, "cache miss - no data for block"),
                Err(error) => warn!(
                    ?cache_key,
                    block_index,
                    ?range,
                    ?error,
                    "error reading block from cache, falling back to S3",
                ),
            }
            // If a block is uncached or reading it fails, fallback to S3 for the rest of the stream.
            return self
                .get_from_client(
                    range.trim_start(block_offset),
                    block_index..block_range.end,
                    part_queue_producer,
                )
                .await;
        }
    }

    async fn get_from_client(
        &mut self,
        range: RequestRange,
        block_range: Range<u64>,
        part_queue_producer: PartQueueProducer<Client::ClientError>,
    ) {
        let bucket = &self.config.bucket;
        let cache_key = &self.config.object_id;
        let initial_request_end_offset = self.config.range.start() + self.config.initial_request_size as u64;
        let block_size = self.cache.block_size();
        assert!(block_size > 0);

        // Always request a range aligned with block boundaries (or to the end of the object).
        let start_offset = block_range.start * block_size;
        let end_offset = (block_range.end * block_size).min(range.object_size() as u64);
        let request_len = (end_offset - start_offset) as usize;
        let block_aligned_byte_range = RequestRange::new(range.object_size(), start_offset, request_len);

        trace!(
            key = cache_key.key(),
            range =? block_aligned_byte_range,
            original_range =? range,
            "fetching data from client"
        );

        let cursor_id = self.backpressure_limiter.cursor_id();
        let request_stream = read_from_client_stream(
            &mut self.backpressure_limiter,
            &self.client,
            bucket.clone(),
            cache_key.clone(),
            initial_request_end_offset,
            block_aligned_byte_range,
            cursor_id,
        );

        let mut part_composer = CachingPartComposer {
            part_queue_producer,
            cache_key: cache_key.clone(),
            original_range: range,
            block_index: block_range.start,
            block_offset: block_range.start * block_size,
            cache: self.cache.clone(),
            runtime: self.runtime.clone(),
            write_slots: self.write_slots.clone(),
        };
        part_composer.try_compose_parts(request_stream, range).await;
    }

    fn block_indices_for_byte_range(&self, range: &RequestRange) -> Range<BlockIndex> {
        let block_size = self.cache.block_size();
        let start_block = range.start() / block_size;
        let mut end_block = range.end() / block_size;
        if !range.is_empty() && !range.end().is_multiple_of(block_size) {
            end_block += 1;
        }

        start_block..end_block
    }
}

struct CachingPartComposer<E: std::error::Error, Cache, Runtime: Spawn> {
    part_queue_producer: PartQueueProducer<E>,
    cache_key: ObjectId,
    original_range: RequestRange,
    block_index: u64,
    block_offset: u64,
    cache: Arc<Cache>,
    runtime: Runtime,
    write_slots: CacheWriteSlots,
}

impl<E, Cache, Runtime> CachingPartComposer<E, Cache, Runtime>
where
    E: std::error::Error + Send + Sync,
    Cache: DataCache + Send + Sync + 'static,
    Runtime: Spawn,
{
    async fn try_compose_parts(
        &mut self,
        request_stream: impl Stream<Item = RequestReaderOutput<E>>,
        range: RequestRange,
    ) {
        if let Err(e) = self.compose_parts(request_stream, range).await {
            trace!(error=?e, "part stream task failed");
            self.part_queue_producer.push(Err(e));
        }
        trace!("part composer finished");
    }

    async fn compose_parts(
        &mut self,
        request_stream: impl Stream<Item = RequestReaderOutput<E>>,
        range: RequestRange,
    ) -> Result<(), PrefetchReadError<E>> {
        let key = self.cache_key.key();
        let block_size = self.cache.block_size();
        let object_size = self.original_range.object_size();

        let mut block_builder = ChecksummedBytesBuilder::new(block_size as usize);

        pin_mut!(request_stream);
        while let Some(next) = request_stream.next().await {
            assert!(
                block_builder.len() < block_size as usize,
                "a full block should have been flushed already"
            );
            let GetBodyPart { offset, data: mut body } = next?;
            let expected_offset = self.block_offset + block_builder.len() as u64;
            if offset != expected_offset {
                warn!(key, offset, expected_offset, "wrong offset for GetObject body part");
                return Err(PrefetchReadError::GetRequestReturnedWrongOffset {
                    offset,
                    expected_offset,
                });
            }

            // Split the body into blocks.
            let mut offset = offset;
            while !body.is_empty() {
                let chunk_len = (block_size as usize)
                    .saturating_sub(block_builder.len())
                    .min(body.len());
                let chunk: ChecksummedBytes = body.split_to(chunk_len).into();

                // We need to return some bytes to the part queue even before we can fill an entire caching block because
                // we want to start the feedback loop for the flow-control window.
                //
                // This is because the read window may not be aligned to block boundaries and therefore not enough to fetch
                // the entire block, but we know it always fetch enough data for the prefetcher to start reading.
                // For example, consider that we got a file system read request with range 2MB to 4MB and we have to start
                // reading from block_offset=0 and block_size=5MB. The first read window might have a range up to 4MB which
                // is enough to serve the read request but if the prefetcher is not able to read anything it cannot tell
                // the stream to move its read window.
                //
                // A side effect from this is the delay on cache updating which makes testing a bit more complicated because
                // the cache is not updated synchronously.
                if let Some(part) = try_make_part(&chunk, offset, &self.cache_key, &self.original_range, PartSource::S3)
                {
                    self.part_queue_producer.push(Ok(part));
                }
                offset += chunk.len() as u64;

                // A full block, except for the object's last one which may be shorter.
                let block_len = (object_size.saturating_sub(self.block_offset as usize)).min(block_size as usize);
                let block = if block_builder.is_empty() && chunk.len() == block_len {
                    // This chunk covers the whole block on its own, so cache it as is.
                    chunk
                } else {
                    block_builder
                        .append(chunk)
                        .inspect_err(|e| warn!(key, error=?e, "integrity check for body part failed"))?;
                    if block_builder.len() < block_size as usize {
                        break;
                    }
                    block_builder.finish()
                };

                // We have a full block: write it to the cache and move on to the next one.
                self.update_cache(block, self.block_index, self.block_offset, &self.cache_key, range)
                    .await;
                self.block_index += 1;
                self.block_offset += block_size;
            }
        }

        if !block_builder.is_empty() {
            // If we still have a partial block, this must be the last block for this object,
            // which can be smaller than block_size (and ends at the end of the object).
            assert_eq!(
                self.block_offset as usize + block_builder.len(),
                self.original_range.object_size(),
                "a partial block is only allowed at the end of the object"
            );
            // Write the last block to the cache.
            self.update_cache(
                block_builder.finish(),
                self.block_index,
                self.block_offset,
                &self.cache_key,
                range,
            )
            .await;
        }
        Ok(())
    }

    async fn update_cache(
        &self,
        block: ChecksummedBytes,
        block_index: u64,
        block_offset: u64,
        object_id: &ObjectId,
        range: RequestRange,
    ) {
        let permit = self.write_slots.acquire().await;
        let object_id = object_id.clone();
        let cache = self.cache.clone();
        self.runtime
            .spawn(async move {
                let _permit = permit;
                let start = Instant::now();
                if let Err(error) = cache
                    .put_block(object_id.clone(), block_index, block_offset, block, range.object_size())
                    .await
                {
                    warn!(key=?object_id, block_index, ?error, "failed to update cache");
                }
                metrics::histogram!("prefetch.cache_update_duration_us").record(start.elapsed().as_micros() as f64);
            })
            .unwrap();
    }
}

/// Creates a Part that can be streamed to the prefetcher if the given bytes
/// are in the request range, otherwise return None.
fn try_make_part(
    bytes: &ChecksummedBytes,
    offset: u64,
    object_id: &ObjectId,
    range: &RequestRange,
    source: PartSource,
) -> Option<Part> {
    let part_range = range.trim_start(offset).trim_end(offset + bytes.len() as u64);
    if part_range.is_empty() {
        return None;
    }
    trace!(?part_range, "creating part trimmed to the request range");
    let trim_start = (part_range.start().saturating_sub(offset)) as usize;
    let trim_end = (part_range.end().saturating_sub(offset)) as usize;
    Some(Part::new(
        object_id.clone(),
        part_range.start(),
        bytes.slice(trim_start..trim_end),
        source,
    ))
}

#[cfg(test)]
mod tests {
    // It's convenient to write test constants like "1 * 1024 * 1024" for symmetry
    #![allow(clippy::identity_op)]

    use std::{thread, time::Duration};

    use futures::executor::{ThreadPool, block_on};
    use mountpoint_s3_client::mock_client::{MockClient, MockObject, Operation};
    use mountpoint_s3_client::types::ETag;
    use test_case::test_case;

    use crate::data_cache::InMemoryDataCache;
    use crate::memory::{CandidateSize, PagedPool};
    use crate::object::ObjectId;

    use super::*;

    const KB: usize = 1024;
    const MB: usize = 1024 * 1024;

    struct DelayedCache {
        inner: InMemoryDataCache,
        release: async_channel::Receiver<()>,
        completed: async_channel::Sender<()>,
    }

    #[async_trait::async_trait]
    impl DataCache for DelayedCache {
        async fn get_block(
            &self,
            key: &ObjectId,
            index: BlockIndex,
            offset: u64,
            size: usize,
            cursor: Option<super::super::CursorId>,
        ) -> crate::data_cache::DataCacheResult<Option<ChecksummedBytes>> {
            self.inner.get_block(key, index, offset, size, cursor).await
        }
        async fn put_block(
            &self,
            key: ObjectId,
            index: BlockIndex,
            offset: u64,
            bytes: ChecksummedBytes,
            size: usize,
        ) -> crate::data_cache::DataCacheResult<()> {
            self.release.recv().await.unwrap();
            self.inner.put_block(key, index, offset, bytes, size).await?;
            self.completed.send(()).await.unwrap();
            Ok(())
        }
        fn block_size(&self) -> u64 {
            self.inner.block_size()
        }
    }

    #[test]
    fn slow_cache_bounds_pending_fills_without_losing_blocks() {
        use futures::{pin_mut, poll};
        use std::task::Poll;
        let (release, blocked) = async_channel::unbounded();
        let (completed, done) = async_channel::unbounded();
        let cache = Arc::new(DelayedCache {
            inner: InMemoryDataCache::new(16),
            release: blocked,
            completed,
        });
        let runtime = Runtime::new(ThreadPool::builder().pool_size(1).create().unwrap());
        let (_queue, producer) = unbounded_part_queue::<MockClient>();
        let id = ObjectId::new("key".to_owned(), ETag::for_tests());
        let range = RequestRange::new(17 * 16, 0, 17 * 16);
        let composer = CachingPartComposer {
            part_queue_producer: producer,
            cache_key: id.clone(),
            original_range: range,
            block_index: 0,
            block_offset: 0,
            cache: cache.clone(),
            runtime,
            write_slots: CacheWriteSlots::new(),
        };
        block_on(async {
            for index in 0..16u64 {
                composer
                    .update_cache(
                        ChecksummedBytes::new(vec![index as u8; 16].into()),
                        index,
                        index * 16,
                        &id,
                        range,
                    )
                    .await;
            }
            let extra = composer.update_cache(ChecksummedBytes::new(vec![16; 16].into()), 16, 256, &id, range);
            pin_mut!(extra);
            let pending = matches!(poll!(&mut extra), Poll::Pending);
            for _ in 0..17 {
                release.send(()).await.unwrap();
            }
            assert!(pending, "a slow cache must not accumulate more than 16 pending fills");
            extra.await;
            for _ in 0..17 {
                done.recv().await.unwrap();
            }
            for index in 0..17u64 {
                let bytes = cache
                    .get_block(&id, index, index * 16, 17 * 16, None)
                    .await
                    .unwrap()
                    .expect("backpressure must preserve cache fills")
                    .into_bytes()
                    .unwrap();
                assert_eq!(&bytes[..], &[index as u8; 16]);
            }
        });
    }

    #[test_case(1 * MB, 8 * MB, 16 * MB, 0, 16 * MB; "whole object")]
    #[test_case(1 * MB, 8 * MB, 16 * MB, 1 * MB, 3 * MB + 512 * KB; "aligned offset")]
    #[test_case(1 * MB, 8 * MB, 16 * MB, 512 * KB, 3 * MB; "non-aligned range")]
    #[test_case(3 * MB, 8 * MB, 14 * MB, 0, 14 * MB; "whole object, size not aligned to parts or blocks")]
    #[test_case(3 * MB, 8 * MB, 14 * MB, 9 * MB, 100 * MB; "aligned offset, size not aligned to parts or blocks")]
    #[test_case(1 * MB, 8 * MB, 100 * KB, 0, 100 * KB; "small object")]
    #[test_case(8 * MB, 5 * MB, 16 * MB, 0, 16 * MB; "cache blocks larger than client parts")]
    fn test_read_from_cache(
        block_size: usize,
        client_part_size: usize,
        object_size: usize,
        offset: usize,
        preferred_size: usize,
    ) {
        let key = "object";
        let seed = 0xaa;
        let object = MockObject::ramp(seed, object_size, ETag::for_tests());
        let id = ObjectId::new(key.to_owned(), object.etag());

        // backpressure config
        let initial_request_size = 1 * MB;
        let max_read_window_size = 64 * MB;
        let read_window_size_multiplier = 2;

        let cache = InMemoryDataCache::new(block_size as u64);
        let bucket = "test-bucket";

        let mock_client = Arc::new(
            MockClient::config()
                .bucket(bucket)
                .part_size(client_part_size)
                .enable_backpressure(true)
                .initial_read_window_size(client_part_size)
                .build(),
        );
        let pool = PagedPool::config()
            .with_candidate_sizes([CandidateSize::new(block_size), CandidateSize::new(client_part_size)])
            .with_minimum_memory_limit()
            .build();
        mock_client.add_object(key, object.clone());

        let runtime = Runtime::new(ThreadPool::builder().pool_size(1).create().unwrap());
        let stream = CachingPartStream::new(runtime, mock_client.clone(), pool.clone(), cache);
        let range = RequestRange::new(object_size, offset as u64, preferred_size);
        let expected_start_block = (range.start() as usize).div_euclid(block_size);
        let expected_end_block = (range.end() as usize).div_ceil(block_size);

        let first_read_count = {
            // First request (from client)
            let get_object_counter = mock_client.new_counter(Operation::GetObject);
            let config = RequestTaskConfig {
                cursor_state: pool.create_cursor().state(),
                bucket: bucket.to_owned(),
                object_id: id.clone(),
                range,
                read_part_size: client_part_size,
                preferred_part_size: 256 * KB,
                initial_request_size,
                max_read_window_size,
                read_window_size_multiplier,
            };
            let request_task = stream.spawn_request_task(config);
            compare_read(&id, &object, request_task);
            get_object_counter.count()
        };
        assert!(first_read_count > 0);

        // Wait until all blocks are saved to the cache before spawning a new request
        let expected_block_count = expected_end_block - expected_start_block;
        while stream.cache.block_count(&id) < expected_block_count {
            thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(expected_block_count, stream.cache.block_count(&id));

        let second_read_count = {
            // Second request (from cache)
            let get_object_counter = mock_client.new_counter(Operation::GetObject);
            let config = RequestTaskConfig {
                cursor_state: pool.create_cursor().state(),
                bucket: bucket.to_owned(),
                object_id: id.clone(),
                range,
                read_part_size: client_part_size,
                preferred_part_size: 256 * KB,
                initial_request_size,
                max_read_window_size,
                read_window_size_multiplier,
            };
            let request_task = stream.spawn_request_task(config);
            compare_read(&id, &object, request_task);
            get_object_counter.count()
        };
        assert_eq!(second_read_count, 0);
    }

    #[test_case(1 * MB, 8 * MB)]
    #[test_case(8 * MB, 8 * MB)]
    #[test_case(1 * MB, 5 * MB + 1)]
    #[test_case(1 * MB + 1, 5 * MB)]
    fn test_get_object_parts(block_size: usize, client_part_size: usize) {
        let key = "object";
        let object_size = 16 * MB;
        let seed = 0xaa;
        let object = MockObject::ramp(seed, object_size, ETag::for_tests());
        let id = ObjectId::new(key.to_owned(), object.etag());

        // backpressure config
        let initial_request_size = 1 * MB;
        let max_read_window_size = 64 * MB;
        let read_window_size_multiplier = 2;

        let cache = InMemoryDataCache::new(block_size as u64);
        let bucket = "test-bucket";

        let mock_client = Arc::new(
            MockClient::config()
                .bucket(bucket)
                .part_size(client_part_size)
                .enable_backpressure(true)
                .initial_read_window_size(client_part_size)
                .build(),
        );
        let pool = PagedPool::config()
            .with_candidate_sizes([CandidateSize::new(block_size), CandidateSize::new(client_part_size)])
            .with_minimum_memory_limit()
            .build();
        mock_client.add_object(key, object.clone());

        let runtime = Runtime::new(ThreadPool::builder().pool_size(1).create().unwrap());
        let stream = CachingPartStream::new(runtime, mock_client, pool.clone(), cache);

        for offset in [0, 512 * KB, 1 * MB, 4 * MB, 9 * MB] {
            for preferred_size in [1 * KB, 512 * KB, 4 * MB, 12 * MB, 16 * MB] {
                let config = RequestTaskConfig {
                    cursor_state: pool.create_cursor().state(),
                    bucket: bucket.to_owned(),
                    object_id: id.clone(),
                    range: RequestRange::new(object_size, offset as u64, preferred_size),
                    read_part_size: client_part_size,
                    preferred_part_size: 256 * KB,
                    initial_request_size,
                    max_read_window_size,
                    read_window_size_multiplier,
                };
                let request_task = stream.spawn_request_task(config);
                compare_read(&id, &object, request_task);
            }
        }
    }

    fn compare_read<Client: ObjectClient>(id: &ObjectId, object: &MockObject, mut request_task: RequestTask<Client>) {
        let mut offset = request_task.start_offset();
        let mut remaining = request_task.total_size();
        while remaining > 0 {
            let part = block_on(request_task.read(remaining)).unwrap();
            let bytes = part.into_bytes(id, offset).unwrap();

            let expected = object.read(offset, bytes.len());
            let bytes = bytes.into_bytes().unwrap();
            assert_eq!(bytes, *expected);

            offset += bytes.len() as u64;
            remaining -= bytes.len();
        }
    }
}
