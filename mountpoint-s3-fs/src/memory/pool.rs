use std::time::Duration;

use mountpoint_s3_client::config::{Cancellation, CancellationToken, MemoryPool, MetaRequest};

use crate::prefetch::CursorId;
use crate::sync::thread::{self, JoinHandle};
use crate::sync::{Arc, RwLock};

use super::allocation_queue::AllocationQueue;
use super::buffers::{PoolBuffer, PoolBufferMut};
use super::limiter::{CursorHandle, MemoryLimiter};
use super::pages::{MAX_BUFFERS_PER_PAGE, Page, PagedBufferPtr};
use super::stats::{BufferKind, SizePoolStats};

pub use super::limiter::MINIMUM_MEM_LIMIT;

/// Maximum size for a primary buffer.
///
/// Buffers larger than this size will be allocated from secondary memory.
pub const MAX_BUFFER_SIZE: usize = 64 * 1024 * 1024;

/// Default size for a primary buffer.
///
/// Used when no other valid buffer size is provided when creating the pool.
pub const DEFAULT_BUFFER_SIZE: usize = 8 * 1024 * 1024;

/// A pool of reusable fixed-size buffers allocated in large pages.
///
/// This type implements [MemoryPool] and can be configured as a custom memory pool
/// for a [S3CrtClient](mountpoint_s3_client::S3CrtClient).
/// It can also return mutable buffers ([PoolBufferMut]) to use in other scenarios,
/// such as reading cache blocks from disk or buffering incremental uploads.
///
/// The pool is configured by providing a set of sizes for the buffers, e.g. read
/// and write part sizes, cache block size. For each of these sizes, the pool will
/// maintain a [SizePool] instance, which will allocate "pages" of
/// [BUFFERS_PER_PAGE](super::pages::Page::BUFFERS_PER_PAGE) (16) buffers on demand.
///
/// When a buffer of a given size is requested, the pool will return a buffer from one
/// of 2 logical areas: **primary** and **secondary**:
///
/// - **primary**: the [SizePool] with the smallest buffer size large enough to contain
///   the requested size is selected. If any of its existing pages has a free buffer,
///   it is marked as reserved and returned, otherwise a new page is allocated.
/// - **secondary**: if the requested size is larger than the maximum buffer size in
///   [SizePool]s, a buffer of the exact size is allocated and returned.
///
/// When a primary buffer is dropped, it will automatically be released back to the pool,
/// so it can be reused. Secondary buffers will also notify the pool on drop, but only
/// for tracking.
///
/// The [`trim`](Self::trim) method can be invoked to free all empty pages, i.e. with no
/// currently reserved buffers, across [SizePool]s.
///
/// When reserving a buffer, a [BufferKind] parameter is required to keep track of the
/// usage. Requests through the [MemoryPool] interface will map the originating
/// [MetaRequestType] to [BufferKind].
#[derive(Debug, Clone)]
pub struct PagedPool {
    pub(super) inner: Arc<PagedPoolInner>,
}

impl PagedPool {
    /// Configuration for a [PagedPool].
    pub fn config() -> PagedPoolConfig {
        Default::default()
    }

    /// Create a new [PagedPool] with the given configuration.
    pub fn new(config: &PagedPoolConfig) -> Self {
        let ordered_sizes: &[CandidateSize] = config.ordered_sizes();
        let limiter = Arc::new(MemoryLimiter::new(config.memory_limit(), config.largest_prunable_size));

        let inner = Arc::new(PagedPoolInner::new(ordered_sizes, limiter));

        // Spawn a background thread to process pending allocation requests.
        inner.spawn_process_pending_thread();

        // Spawn the background pool maintenance thread.
        // The thread serves two responsibilities on a single OS thread:
        //   - **Periodic trim**: every `maintenance_interval`, run [`Self::trim`] to release
        //     empty pages back to the system allocator.
        //   - **Pressure pruning**: on [`MemoryLimiter::trigger_pruning`], wake
        //     immediately and run pruning rounds until the allocation queue drains.
        super::maintenance::spawn_pool_maintenance_thread(&inner, config.maintenance_interval);

        Self { inner }
    }

    /// Trim empty pages in the pool.
    pub fn trim(&self) -> bool {
        self.inner.trim()
    }

    /// Return the memory in use in bytes for the given kind of buffer.
    pub fn acquired_bytes(&self, kind: BufferKind) -> usize {
        self.inner.limiter.acquired_bytes(kind)
    }

    /// Return the total memory in use in bytes across all buffer kinds.
    pub fn total_acquired_bytes(&self) -> usize {
        self.inner.limiter.total_acquired_bytes()
    }

    /// Get a new empty mutable buffer from the pool with the requested capacity.
    /// If `cursor_id` is provided, `on_pool_acquire` will decrement the limiter's
    /// reservation counters for per-cursor memory tracking.
    pub fn get_buffer_mut(&self, capacity: usize, kind: BufferKind, cursor_id: Option<CursorId>) -> PoolBufferMut {
        let buffer = self.get_buffer(capacity, kind, cursor_id);
        PoolBufferMut::new(buffer)
    }

    /// Async equivalent of [Self::get_buffer_mut]
    pub async fn get_buffer_mut_async(
        &self,
        capacity: usize,
        kind: BufferKind,
        cursor_id: Option<CursorId>,
    ) -> PoolBufferMut {
        let buffer = self
            .inner
            .get_buffer_async(capacity, kind, cursor_id, None)
            .await
            .expect("get_buffer_async without a cancellation token always returns a buffer");
        PoolBufferMut::new(buffer)
    }

    /// Take a buffer from the pool, but only if it can be served *right now* without queueing.
    ///
    /// Returns `None` when the allocation queue is non-empty — so an opportunistic caller can never
    /// jump ahead of a reader or writer already parked in either lane — or when serving the request
    /// would exceed the memory limit. Unlike [Self::get_buffer_mut] this never forces an over-limit
    /// allocation, and unlike [Self::get_buffer_mut_async] it never parks the caller.
    pub fn try_get_buffer_mut(
        &self,
        capacity: usize,
        kind: BufferKind,
        cursor_id: Option<CursorId>,
    ) -> Option<PoolBufferMut> {
        if self.inner.is_memory_pressure() {
            return None;
        }
        self.inner
            .try_get_buffer(capacity, kind, cursor_id, false)
            .map(PoolBufferMut::new)
    }

    fn get_buffer(&self, size: usize, kind: BufferKind, cursor_id: Option<CursorId>) -> PoolBuffer {
        self.inner
            .try_get_buffer(size, kind, cursor_id, true)
            .expect("forced allocations cannot fail")
    }

    #[cfg(test)]
    fn page_count(&self) -> usize {
        self.inner
            .ordered_size_pools
            .iter()
            .map(|pool| pool.pages.read().unwrap().len())
            .sum()
    }

    #[cfg(test)]
    fn acquired_buffer_count(&self, kind: BufferKind) -> usize {
        self.inner
            .ordered_size_pools
            .iter()
            .map(|pool| pool.stats.acquired_buffers(kind))
            .sum()
    }

    /// Internal access for the maintenance module (sibling), used by maintenance tests
    /// (which are gated `not(feature = "shuttle")`).
    #[cfg(test)]
    #[cfg_attr(feature = "shuttle", allow(dead_code))]
    pub(super) fn inner(&self) -> &Arc<PagedPoolInner> {
        &self.inner
    }

    /// The configured memory limit in bytes.
    pub fn mem_limit(&self) -> usize {
        self.inner.limiter.mem_limit()
    }

    /// The buffer budget available to writes, i.e. `data_buffer_budget - prunable_reserved`.
    pub fn write_buffer_budget(&self) -> usize {
        self.inner.limiter.write_buffer_budget()
    }

    /// Create a new cursor and return the shared state handle.
    pub fn create_cursor(&self) -> CursorHandle {
        self.inner.limiter.create_cursor(self)
    }

    /// Reset a cursor: immediately drop its in-flight request and buffered data,
    /// reclaiming all reserved memory.
    ///
    /// Returns whether the cursor was actually reset.
    pub fn reset_cursor(&self, cursor_id: CursorId) -> bool {
        self.inner.limiter.request_reset(cursor_id)
    }

    /// Memory that can be reserved while respecting the memory limit.
    pub fn memory_available_for_reservation(&self) -> usize {
        self.inner.limiter.memory_available_for_reservation()
    }

    /// Check if the given cursor has an active read overlapping the specified range.
    pub fn has_active_read_in_range(&self, cursor_id: CursorId, offset: u64, size: usize) -> bool {
        self.inner.limiter.has_active_read_in_range(cursor_id, offset, size)
    }

    /// Promote any pending speculative allocation queue entries for `cursor_id` to high priority.
    /// Called when a FUSE read arrives for the cursor.
    pub(super) fn upgrade_pending(&self, cursor_id: CursorId) {
        self.inner.allocation_queue.upgrade(cursor_id);
    }

    // ─── Internal components exposed to the rest of the `memory` module. ──────────

    pub(super) fn limiter(&self) -> &MemoryLimiter {
        &self.inner.limiter
    }
}

impl MemoryPool for PagedPool {
    type Buffer = PoolBuffer;

    async fn get_buffer_async(
        &self,
        size: usize,
        meta_request: &MetaRequest,
        token: CancellationToken,
    ) -> Result<Self::Buffer, Cancellation> {
        let kind = meta_request.meta_request_type().into();
        let cursor_id = meta_request.custom_id().map(CursorId::new_from_raw);
        self.inner.get_buffer_async(size, kind, cursor_id, Some(token)).await
    }

    fn trim(&self) -> bool {
        self.trim()
    }
}

#[derive(Debug)]
pub(super) struct PagedPoolInner {
    ordered_size_pools: Vec<SizePool>,
    limiter: Arc<MemoryLimiter>,
    allocation_queue: AllocationQueue,
}

impl PagedPoolInner {
    pub(super) fn new(ordered_sizes: &[CandidateSize], limiter: Arc<MemoryLimiter>) -> Self {
        let ordered_size_pools = ordered_sizes
            .iter()
            .map(|candidate| SizePool {
                pages: Default::default(),
                stats: Arc::new(SizePoolStats::new(candidate.bytes(), limiter.clone())),
            })
            .collect();

        Self {
            ordered_size_pools,
            limiter,
            allocation_queue: AllocationQueue::new(),
        }
    }

    /// Reference to the inner [`MemoryLimiter`] for sibling modules (e.g. the maintenance thread).
    pub(super) fn limiter(&self) -> &MemoryLimiter {
        &self.limiter
    }

    /// Returns `true` while there is at least one queued allocation request.
    pub(super) fn is_memory_pressure(&self) -> bool {
        self.allocation_queue.has_pending()
    }

    /// How long the next-to-be-served waiter has been queued, or `None` if
    /// the queue is empty (or only contains cancelled entries).
    pub(super) fn head_waited(&self) -> Option<Duration> {
        self.allocation_queue.head_queued_at().map(|t| t.elapsed())
    }

    fn get_pool_for_size(&self, size: usize) -> Option<&SizePool> {
        if size == 0 {
            return None;
        }

        let index = self.ordered_size_pools.partition_point(|p| p.stats.buffer_size < size);
        if index == self.ordered_size_pools.len() {
            return None;
        }

        Some(&self.ordered_size_pools[index])
    }

    /// Get a buffer asynchronously through the priority queue.
    ///
    /// **Fast path:** if the queue is empty and memory is available, acquire the buffer and returns immediately.
    ///
    /// **Slow path:** pushes the request into the allocation queue and awaits a buffer.
    /// Priority is determined from the cursor's active-read state:
    /// - cursor with an active FUSE read → high priority
    /// - cursor without an active read (speculative prefetch) → low priority
    /// - no cursor (upload) → high priority (write syscall is blocked)
    ///
    /// `token` is an optional cancellation token. When the reservation is cancelled while
    /// queued, this method resolves to `Err(Cancellation)`. The queue prunes the request without
    /// allocating a buffer for it, unless the cancellation races with the allocation. Callers
    /// that pass `None` (disk cache, incremental upload) always receive `Ok`.
    async fn get_buffer_async(
        &self,
        size: usize,
        kind: BufferKind,
        cursor_id: Option<CursorId>,
        token: Option<CancellationToken>,
    ) -> Result<PoolBuffer, Cancellation> {
        // Fast path: if the queue is empty, try to acquire immediately.
        if !self.allocation_queue.has_pending()
            && let Some(buffer) = self.try_get_buffer(size, kind, cursor_id, false)
        {
            return Ok(buffer);
        }

        let queued = token.clone();
        let rx = match cursor_id {
            Some(id) => self
                .allocation_queue
                .push_read(id, size, kind, queued, || self.limiter.has_active_read(id)),
            None => self.allocation_queue.push_write(size, kind, queued),
        };
        // After pushing, try to wake immediately in case memory freed between the fast-path
        // check above and the push (avoids the race where a buffer drop called trigger_process_pending
        // before the entry was in the queue).
        self.limiter.trigger_process_pending();
        // Nudge the maintenance thread: it may be parked on its long idle interval, in which
        // case it would otherwise sleep up to that interval before noticing the new waiter.
        self.limiter.trigger_pruning();

        match rx.await {
            // Reservation cancelled while queued: abandon it so the CRT bridge leaves its
            // already-errored ticket future untouched. This takes precedence over a buffer the
            // queue allocated concurrently with the cancellation, which is dropped.
            _ if token.is_some_and(|token| token.is_cancelled()) => Err(Cancellation),
            Ok(buffer) => Ok(buffer),
            // Unreachable: `rx` only errors if its `Sender` is dropped, but a parked caller keeps
            // the pool (and its queue) alive, and the cancelled case is handled above. Force-allocate
            // defensively so callers without a token never observe `Err`.
            Err(_) => Ok(self
                .try_get_buffer(size, kind, cursor_id, true)
                .expect("forced allocations cannot fail")),
        }
    }

    /// Get a buffer from the pool if available or allocates new memory if allowed.
    ///
    /// Steps:
    /// - If the requested size is compatible with the pool configuration:
    ///   - Return an unused buffer from an existing page if available.
    ///   - Otherwise, try to allocate a new page within the memory limit:
    ///     - Return a buffer from the new page if successful.
    /// - In all other cases:
    ///   - Try to allocate and return a single buffer.
    ///
    /// Returns `None` if allocating the required memory would exceed the memory limit.
    ///
    /// **NOTE:** guarantees to return `Some` if invoked with `ignore_limit == true`.
    pub(super) fn try_get_buffer(
        &self,
        size: usize,
        kind: BufferKind,
        cursor_id: Option<CursorId>,
        ignore_limit: bool,
    ) -> Option<PoolBuffer> {
        let buffer = if let Some(pool) = self.get_pool_for_size(size)
            && let Some(buffer_ptr) = pool.try_acquire(kind)
        {
            metrics::histogram!("pool.acquired_bytes", "type" => "primary", "kind" => kind.as_str())
                .record(size as f64);
            metrics::histogram!("pool.slack_bytes", "buffer_size" => format!("{}", pool.buffer_size()), "kind" => kind.as_str())
                    .record((pool.buffer_size() - size) as f64);

            PoolBuffer::new_primary(buffer_ptr, size)
        } else {
            metrics::histogram!("pool.acquired_bytes", "type" => "secondary", "kind" => kind.as_str())
                .record(size as f64);
            PoolBuffer::try_new_secondary(size, kind, self.limiter.clone(), ignore_limit)?
        };
        self.limiter.on_pool_acquire(size, cursor_id);
        Some(buffer)
    }

    pub(super) fn trim(&self) -> bool {
        let mut removed = false;
        for pool in &self.ordered_size_pools {
            if pool.stats.empty_pages() == 0 {
                continue;
            }
            let mut write = pool.pages.write().unwrap();
            let len = write.len();
            // Freed pages in a tier can have different buffer counts (small-page fallback), so
            // tally by count to decrement the matching `pool.allocated_pages` label below.
            let mut freed_by_count: [usize; MAX_BUFFERS_PER_PAGE + 1] = [0; MAX_BUFFERS_PER_PAGE + 1];
            write.retain(|p| {
                if p.invalidate_if_empty() {
                    freed_by_count[p.buffer_count()] += 1;
                    false
                } else {
                    true
                }
            });

            let pages_freed = len - write.len();
            if pages_freed > 0 {
                tracing::trace!(
                    buffer_size = pool.stats.buffer_size,
                    pages_freed,
                    "free empty memory pool pages"
                );
                removed = true;
                for (buffer_count, &page_count) in freed_by_count.iter().enumerate() {
                    if page_count > 0 {
                        metrics::gauge!(
                            "pool.allocated_pages",
                            "buffer_size" => format!("{}", pool.stats.buffer_size),
                            "buffer_count" => format!("{}", buffer_count),
                        )
                        .decrement(page_count as f64);
                    }
                }
            }
            metrics::histogram!("pool.trim_pages", "buffer_size" => format!("{}", pool.stats.buffer_size))
                .record(pages_freed as f64);
        }

        self.limiter.trigger_process_pending();

        removed
    }

    /// Attempt to fulfill pending allocation requests from the queue.
    ///
    /// Called whenever memory is freed — on buffer drop, cursor release, or pool trim.
    /// Loops until no more entries can be fulfilled or the queue is empty.
    fn process_pending(&self) {
        while self
            .allocation_queue
            .try_fulfill_front(|pending| self.try_get_buffer(pending.size, pending.kind, pending.cursor_id, false))
        {
        }
    }

    /// Spawn a background thread to process pending allocation requests.
    fn spawn_process_pending_thread(self: &Arc<Self>) -> JoinHandle<()> {
        let weak = Arc::downgrade(self);
        let pending_signal = self.limiter.pending_signal().clone();
        thread::Builder::new()
            .name("mem-pool-pending".to_string())
            .spawn(move || {
                loop {
                    pending_signal.wait_timeout(Duration::from_secs(1));
                    let Some(pool) = weak.upgrade() else {
                        break;
                    };
                    pool.process_pending();
                }
            })
            .expect("failed to spawn pool process pending thread")
    }
}

#[derive(Debug)]
struct SizePool {
    pages: RwLock<Vec<Page>>,
    stats: Arc<SizePoolStats>,
}

impl SizePool {
    /// Acquire an unused buffer from an existing page if available, or
    /// from a newly allocated page.
    ///
    /// Returns `None` if allocating a new page would hit the memory limit.
    fn try_acquire(&self, kind: BufferKind) -> Option<PagedBufferPtr> {
        {
            // Fast path: reserve a buffer from the existing pages (under a read lock).
            let read_pages = self.pages.read().unwrap();
            if let Some(buffer_ptr) = self.try_get_buffer_ptr(read_pages.iter(), kind) {
                return Some(buffer_ptr);
            }
        }

        // Slow path: we could not find an available buffer on the first round, so we need
        // a write lock to be able to add a page. But first, we check the existing pages again
        // in case a buffer became available while we waited for the lock or another concurrent
        // reserve already added a new page.
        let mut write_pages = self.pages.write().unwrap();
        if let Some(buffer_ptr) = self.try_get_buffer_ptr(write_pages.iter(), kind) {
            return Some(buffer_ptr);
        }

        tracing::trace!(size = self.stats.buffer_size, "allocate new memory pool page");
        // Try to allocate a new page with the maximum buffer count first. If there is not enough
        // memory, keep retrying by halving the count.
        let mut buffer_count = MAX_BUFFERS_PER_PAGE;
        while buffer_count > 0 {
            let Some(page) = Page::try_new(&self.stats, buffer_count) else {
                buffer_count /= 2;
                continue;
            };

            let buffer_ptr = page.try_acquire(kind).expect("acquire should succeed on a new page");
            write_pages.push(page);
            return Some(buffer_ptr);
        }
        None
    }

    fn try_get_buffer_ptr<'a>(
        &self,
        mut pages: impl Iterator<Item = &'a Page>,
        kind: BufferKind,
    ) -> Option<PagedBufferPtr> {
        pages.find_map(|page| page.try_acquire(kind))
    }

    fn buffer_size(&self) -> usize {
        self.stats.buffer_size
    }
}

/// A buffer size the pool maintains a [SizePool] for, and whether allocations of that size are
/// prunable (reclaimable on demand, e.g. prefetch reads).
///
/// The limiter keeps a budget reserve for prunable sizes so non-prunable allocations can't consume
/// the whole budget and starve them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CandidateSize {
    bytes: usize,
    prunable: bool,
}

impl CandidateSize {
    /// A non-prunable candidate size (the default).
    pub fn new(bytes: usize) -> Self {
        Self { bytes, prunable: false }
    }

    /// A prunable candidate size: the limiter keeps a reserve for it so it is not starved.
    pub fn prunable(bytes: usize) -> Self {
        Self { bytes, prunable: true }
    }

    pub fn bytes(&self) -> usize {
        self.bytes
    }

    pub fn is_prunable(&self) -> bool {
        self.prunable
    }
}

/// Configuration for a [PagedPool].
///
/// Defaults:
/// - memory limit: [MINIMUM_MEM_LIMIT],
/// - buffer size: [DEFAULT_BUFFER_SIZE],
/// - maintenance interval: 60s.
#[derive(Debug, Clone)]
pub struct PagedPoolConfig {
    ordered_sizes: Vec<CandidateSize>,
    largest_prunable_size: usize,
    mem_limit: usize,
    maintenance_interval: Duration,
}

impl Default for PagedPoolConfig {
    fn default() -> Self {
        Self {
            ordered_sizes: Default::default(),
            largest_prunable_size: 0,
            mem_limit: MINIMUM_MEM_LIMIT,
            maintenance_interval: Duration::from_secs(60),
        }
    }
}

impl PagedPoolConfig {
    /// Configure primary memory with the given [CandidateSize] buffer sizes, if valid.
    ///
    /// Ignores invalid (0 or greater than [MAX_BUFFER_SIZE]) or duplicate sizes; falls back to
    /// [DEFAULT_BUFFER_SIZE] if none are valid. On a size collision the prunable candidate wins.
    pub fn with_candidate_sizes<I>(&mut self, buffer_sizes: I) -> &mut Self
    where
        I: IntoIterator<Item = CandidateSize>,
    {
        let mut sizes: Vec<CandidateSize> = buffer_sizes.into_iter().collect();
        self.largest_prunable_size = sizes
            .iter()
            .filter(|s| s.prunable && s.bytes > 0)
            .map(|s| s.bytes)
            .max()
            .unwrap_or(0);
        sizes.retain(|s| s.bytes > 0 && s.bytes <= MAX_BUFFER_SIZE);
        // Sort by size; keep a prunable candidate ahead of a non-prunable one of the same size so
        // dedup (which keeps the first) preserves prunability when sizes coincide.
        sizes.sort_by(|a, b| a.bytes.cmp(&b.bytes).then(b.prunable.cmp(&a.prunable)));
        sizes.dedup_by_key(|s| s.bytes);
        self.ordered_sizes = sizes;
        self
    }

    /// Configure the pool with the specified memory limit.
    pub fn with_memory_limit(&mut self, mem_limit: usize) -> &mut Self {
        self.mem_limit = mem_limit;
        self
    }

    /// Configure the pool without effective memory limiting.
    ///
    /// This is a convenience for tests and examples that don't need memory budgeting.
    /// The internal limiter uses `u64::MAX` as its limit, so it never rejects reservations.
    pub fn with_no_memory_limit(&mut self) -> &mut Self {
        self.with_memory_limit(usize::MAX)
    }

    /// Configure the pool with [MINIMUM_MEM_LIMIT] as the memory limit.
    pub fn with_minimum_memory_limit(&mut self) -> &mut Self {
        self.with_memory_limit(MINIMUM_MEM_LIMIT)
    }

    /// Configure the interval between runs of background maintenance tasks.
    pub fn with_maintenance_interval(&mut self, interval: Duration) -> &mut Self {
        self.maintenance_interval = interval;
        self
    }

    /// Build a [PagedPool] with this configuration.
    pub fn build(&self) -> PagedPool {
        PagedPool::new(self)
    }

    fn ordered_sizes(&self) -> &[CandidateSize] {
        if self.ordered_sizes.is_empty() {
            const DEFAULT: &[CandidateSize] = &[CandidateSize {
                bytes: DEFAULT_BUFFER_SIZE,
                prunable: false,
            }];
            DEFAULT
        } else {
            &self.ordered_sizes
        }
    }

    fn memory_limit(&self) -> usize {
        self.mem_limit
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};
    use std::ops::Deref;
    use std::thread::{self, sleep};
    use std::time::Duration;

    use super::*;

    use bytes::Bytes;
    use rand::RngExt;
    use test_case::{test_case, test_matrix};

    fn copy_from_slice(pool: &PagedPool, original: &[u8]) -> Bytes {
        let mut buffer = pool.get_buffer(original.len(), BufferKind::Other, None);
        buffer.as_mut().clone_from_slice(original);
        buffer.into_bytes()
    }

    #[test_case(&[1, 2, 3], &[5, 10])]
    #[test_case(&vec![42u8; 1000], &[128, 1024])]
    fn test_from_slice(original: &[u8], buffer_sizes: &[usize]) {
        let pool = PagedPool::config()
            .with_candidate_sizes(buffer_sizes.iter().map(|&b| CandidateSize::new(b)))
            .with_no_memory_limit()
            .build();
        let bytes = copy_from_slice(&pool, original);
        assert_eq!(original, bytes.as_ref());
    }

    #[test_case(&[5, 10, 1024])]
    fn test_pages(buffer_sizes: &[usize]) {
        let pool = PagedPool::config()
            .with_candidate_sizes(buffer_sizes.iter().map(|&b| CandidateSize::new(b)))
            .with_no_memory_limit()
            .build();

        for &size in buffer_sizes {
            let original = vec![1u8; size];

            assert_eq!(pool.page_count(), 0);
            assert_eq!(pool.acquired_buffer_count(BufferKind::Other), 0);

            let mut buffers = Vec::new();
            for _ in 0..16 {
                buffers.push(copy_from_slice(&pool, &original));
            }
            assert_eq!(pool.page_count(), 1);
            assert_eq!(pool.acquired_buffer_count(BufferKind::Other), 16);

            buffers.push(copy_from_slice(&pool, &original));
            assert_eq!(pool.page_count(), 2);
            assert_eq!(pool.acquired_buffer_count(BufferKind::Other), 17);

            assert!(!pool.trim());

            drop(buffers);

            assert_eq!(pool.page_count(), 2);
            assert_eq!(pool.acquired_buffer_count(BufferKind::Other), 0);

            assert!(pool.trim());
            assert_eq!(pool.page_count(), 0);
            assert_eq!(pool.acquired_buffer_count(BufferKind::Other), 0);
        }
    }

    #[test_matrix(&[1, 2, 3, 4, 5, 6, 7], &[5, 10], [Duration::MAX, Duration::from_millis(10)])]
    #[test_matrix(&vec![42u8; 1000], &[128, 1024], [Duration::MAX, Duration::from_millis(10)])]
    #[test_matrix(&vec![42u8; 10000], &[128, 1024, 2024, 8192], [Duration::MAX, Duration::from_millis(10)])]
    fn stress_test(original: &[u8], buffer_sizes: &[usize], schedule: Duration) {
        let pool = PagedPool::config()
            .with_candidate_sizes(buffer_sizes.iter().map(|&b| CandidateSize::new(b)))
            .with_no_memory_limit()
            .with_maintenance_interval(schedule)
            .build();

        let num_threads = 10000;
        thread::scope(|scope| {
            for i in 0..num_threads {
                let pool = pool.clone();
                scope.spawn(move || {
                    let len = rand::rng().random_range(1..original.len());
                    let original = &original[..len];
                    let bytes = copy_from_slice(&pool, &original[..len]);
                    assert_eq!(original, bytes.deref());

                    sleep(Duration::from_millis(i as u64 % 10));

                    let bytes = copy_from_slice(&pool, &bytes);
                    assert_eq!(original, bytes.deref());
                });
            }
        });

        let page_count = pool.page_count();
        if page_count > 0 {
            pool.trim();
            assert_eq!(pool.page_count(), 0);
        }
    }

    #[test]
    fn test_acquired_bytes() {
        let buffer_size = 1024;
        let reservations = HashMap::from([(BufferKind::GetObject, 10), (BufferKind::Other, 20)]);
        let pool = PagedPool::config()
            .with_candidate_sizes([CandidateSize::new(buffer_size)])
            .with_no_memory_limit()
            .build();
        let mut buffers = Vec::new();
        for (&kind, &count) in &reservations {
            for _ in 0..count {
                buffers.push(pool.get_buffer(buffer_size, kind, None).into_bytes());
            }
        }

        for (&kind, &count) in &reservations {
            let reserved = pool.acquired_bytes(kind);
            assert_eq!(reserved, count * buffer_size);
        }
    }

    #[test_case(&[1024 * 1028, 8 * 1024 * 1028, 8 * 1024 * 1028])]
    #[test_case(&[10, 8, 10])]
    #[test_case(&[8, 8, 10])]
    fn test_ordered_pool_sizes(buffer_sizes: &[usize]) {
        let mut config = PagedPool::config();
        config.with_candidate_sizes(buffer_sizes.iter().map(|&b| CandidateSize::new(b)));

        let ordered_bytes: Vec<usize> = config.ordered_sizes().iter().map(|s| s.bytes()).collect();
        assert!(ordered_bytes.iter().is_sorted(), "Sizes should be sorted");
        let unique: HashSet<_> = ordered_bytes.iter().collect();
        assert_eq!(ordered_bytes.len(), unique.len(), "Sizes should be unique");
    }

    /// The reserve is sized from the *largest prunable* candidate, ignoring non-prunable sizes.
    #[test]
    fn largest_prunable_candidate_sizes_the_reserve() {
        const READ: usize = 256 * 1024;
        const CACHE: usize = 1024 * 1024;
        const WRITE: usize = 8 * 1024 * 1024;
        const MEM_LIMIT: usize = 512 * 1024 * 1024;
        let data_budget = MEM_LIMIT - 128 * 1024 * 1024; // additional_mem_reserved floors at 128 MiB
        let pool = PagedPool::config()
            .with_candidate_sizes([
                CandidateSize::prunable(READ),
                CandidateSize::prunable(CACHE),
                CandidateSize::new(WRITE),
            ])
            .with_memory_limit(MEM_LIMIT)
            .build();
        // Reserve is the max prunable size (CACHE), not the max overall size (WRITE) nor the read.
        assert_eq!(pool.write_buffer_budget(), data_budget - CACHE);
    }

    /// A prunable candidate larger than [MAX_BUFFER_SIZE] is dropped from `ordered_sizes` (served
    /// from secondary memory instead), but the reserve must still account for its full size.
    #[test]
    fn prunable_reserve_honours_sizes_above_max_buffer_size() {
        const BIG_READ: usize = MAX_BUFFER_SIZE * 2;
        const MEM_LIMIT: usize = 4 * 1024 * 1024 * 1024;
        let data_budget = MEM_LIMIT - MEM_LIMIT / 8; // additional_mem_reserved == mem_limit / 8 here
        let pool = PagedPool::config()
            .with_candidate_sizes([CandidateSize::prunable(BIG_READ), CandidateSize::new(8 * 1024 * 1024)])
            .with_memory_limit(MEM_LIMIT)
            .build();
        assert_eq!(pool.write_buffer_budget(), data_budget - BIG_READ);
    }

    mod allocation_queue_tests {
        use futures::executor::block_on;

        use super::*;

        fn tight_pool(buffer_size: usize) -> PagedPool {
            // Use a small limit — just enough for one page (16 buffers) plus overhead.
            // This keeps the "fill all memory" loop fast in debug builds.
            let additional_reserved = (buffer_size * 16).max(128 * 1024 * 1024);
            let mem_limit = buffer_size * 16 + additional_reserved;
            PagedPool::config()
                .with_candidate_sizes([CandidateSize::new(buffer_size)])
                .with_memory_limit(mem_limit)
                .build()
        }

        #[test]
        fn test_fast_path_when_room_available() {
            let pool = tight_pool(1024);
            let buffer = block_on(pool.inner.get_buffer_async(256, BufferKind::GetObject, None, None)).unwrap();
            assert!(buffer.capacity() >= 256);
        }

        #[test]
        fn test_queues_when_no_room() {
            const BUF: usize = 1024;
            let pool = tight_pool(BUF);

            // Fill all available memory.
            let mut blockers = Vec::new();
            while let Some(buffer) = pool.inner.try_get_buffer(BUF, BufferKind::Other, None, false) {
                blockers.push(buffer);
            }

            // Spawn a request — it should enqueue since there's no room.
            let pool_clone = pool.clone();
            let _handle = std::thread::spawn(move || {
                block_on(
                    pool_clone
                        .inner
                        .get_buffer_async(BUF, BufferKind::GetObject, None, None),
                )
            });

            // Wait for the request to enter the queue (retry for up to 100ms).
            for _ in 0..100 {
                if pool.inner.is_memory_pressure() {
                    return; // Success
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            panic!("request did not enter queue within 100ms");
        }

        /// `is_memory_pressure` reflects the queue's emptiness.
        /// This is the primitive the maintenance loop relies on.
        #[test]
        fn test_is_memory_pressure_tracks_queue() {
            const BUF: usize = 1024;
            let pool = tight_pool(BUF);
            assert!(!pool.inner.is_memory_pressure());

            // Fill memory and enqueue a waiter.
            let mut blockers = Vec::new();
            while let Some(buffer) = pool.inner.try_get_buffer(BUF, BufferKind::Other, None, false) {
                blockers.push(buffer);
            }
            let pool_clone = pool.clone();
            let _handle = std::thread::spawn(move || {
                block_on(
                    pool_clone
                        .inner
                        .get_buffer_async(BUF, BufferKind::GetObject, None, None),
                )
            });
            for _ in 0..100 {
                if pool.inner.is_memory_pressure() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            assert!(pool.inner.is_memory_pressure(), "pressure should track queue");

            // Drop a buffer — `try_wake_pending` will fulfill the waiter and clear pressure.
            blockers.pop();
            for _ in 0..100 {
                if !pool.inner.is_memory_pressure() {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            panic!("pressure did not clear after waiter was fulfilled");
        }

        #[test]
        fn test_wakes_when_buffer_dropped() {
            const BUF: usize = 1024;
            let pool = tight_pool(BUF);

            let mut blockers = Vec::new();
            while let Some(buffer) = pool.inner.try_get_buffer(BUF, BufferKind::Other, None, false) {
                blockers.push(buffer);
            }

            let (tx, rx) = std::sync::mpsc::channel();
            let pool_clone = pool.clone();
            std::thread::spawn(move || {
                let buffer = block_on(
                    pool_clone
                        .inner
                        .get_buffer_async(BUF, BufferKind::GetObject, None, None),
                )
                .unwrap();
                let _ = tx.send(buffer);
            });

            // Wait for the request to enter the queue before freeing memory.
            for _ in 0..1000 {
                if pool.inner.is_memory_pressure() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            blockers.pop(); // free one buffer — should wake the pending request

            let buffer = rx.recv_timeout(std::time::Duration::from_secs(5)).expect("timed out");
            assert!(buffer.capacity() >= BUF);
        }

        #[test]
        fn test_high_priority_served_before_low() {
            const BUF: usize = 1024;
            let pool = tight_pool(BUF);

            // Fill all memory.
            let mut blockers = Vec::new();
            while let Some(buffer) = pool.inner.try_get_buffer(BUF, BufferKind::Other, None, false) {
                blockers.push(buffer);
            }

            // Push both requests directly to the queue so ordering is deterministic.
            // Low priority first (speculative read, hence no active read), then high priority (upload).
            let low_rx = pool.inner.allocation_queue.push_read(
                CursorId::new_from_raw(1),
                BUF,
                BufferKind::GetObject,
                None,
                || false,
            );
            let high_rx = pool.inner.allocation_queue.push_write(BUF, BufferKind::PutObject, None);

            // Receive via threads + mpsc channels so we can use recv_timeout.
            let (low_tx, low_mpsc) = std::sync::mpsc::channel();
            let (high_tx, high_mpsc) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let _ = low_tx.send(block_on(low_rx).unwrap());
            });
            std::thread::spawn(move || {
                let _ = high_tx.send(block_on(high_rx).unwrap());
            });

            // Both are now in the queue. Free one buffer — high priority must be served first.
            blockers.pop();
            let high_buf = high_mpsc
                .recv_timeout(std::time::Duration::from_secs(5))
                .expect("timed out");
            assert!(high_buf.capacity() >= BUF);

            // Free another — low priority now gets served.
            blockers.pop();
            let low_buf = low_mpsc
                .recv_timeout(std::time::Duration::from_secs(5))
                .expect("timed out");
            assert!(low_buf.capacity() >= BUF);
        }

        #[test]
        fn test_set_active_read_upgrades_speculative_to_high() {
            const BUF: usize = 1024;
            let pool = tight_pool(BUF);

            // Fill all memory.
            let mut blockers = Vec::new();
            while let Some(buffer) = pool.inner.try_get_buffer(BUF, BufferKind::Other, None, false) {
                blockers.push(buffer);
            }

            let cursor = pool.create_cursor();
            let cursor_id = cursor.id();

            // Push a speculative (low-priority) request for this cursor.
            let (tx, rx) = std::sync::mpsc::channel();
            let pool1 = pool.clone();
            std::thread::spawn(move || {
                let buf = block_on(
                    pool1
                        .inner
                        .get_buffer_async(BUF, BufferKind::GetObject, Some(cursor_id), None),
                )
                .unwrap();
                let _ = tx.send(buf);
            });
            // Wait for it to enter the queue as low priority.
            for _ in 0..1000 {
                if pool.inner.is_memory_pressure() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }

            // Simulate a FUSE read arriving — should upgrade the entry to high priority.
            let _guard = cursor.set_active_read(0, BUF);

            // Verify the entry is now in the high-priority queue by freeing one buffer
            // and checking it gets served (would time out if stuck in low queue behind nothing).
            blockers.pop();
            let buffer = rx
                .recv_timeout(std::time::Duration::from_secs(5))
                .expect("timed out after upgrade");
            assert!(buffer.capacity() >= BUF);
        }

        /// Reproduces the race where concurrent fast-path allocations could both observe room for
        /// the same bytes and overshoot the memory limit.
        ///
        /// We fill memory leaving exactly one free buffer slot, then release many threads
        /// simultaneously (via a [Barrier]) into the fast path and poll each once. The
        /// The CAS on `pending_allocations` ensures exactly one thread can claim the last slot;
        /// last slot; the rest must queue. Before the fix, several threads passed a plain
        /// `can_allocate` check concurrently and all allocated, reserving more buffers than the
        /// budget allows.
        #[test]
        fn test_fast_path_does_not_overshoot_limit_under_contention() {
            use std::sync::Barrier;

            const BUF: usize = 1024;
            // Run several rounds to make the timing-dependent race likely to surface.
            for _ in 0..50 {
                let pool = tight_pool(BUF);

                // Fill memory leaving exactly one free buffer slot.
                let mut blockers = Vec::new();
                while let Some(buffer) = pool.inner.try_get_buffer(BUF, BufferKind::Other, None, false) {
                    blockers.push(buffer);
                }
                let budget_buffers = blockers.len();
                blockers.pop(); // free exactly one slot

                const RACERS: usize = 16;
                let barrier = Arc::new(Barrier::new(RACERS));
                let granted: Vec<PoolBuffer> = std::thread::scope(|scope| {
                    let handles: Vec<_> = (0..RACERS)
                        .map(|_| {
                            let pool = pool.clone();
                            let barrier = barrier.clone();
                            scope.spawn(move || {
                                let mut fut =
                                    Box::pin(pool.inner.get_buffer_async(BUF, BufferKind::GetObject, None, None));
                                // Release all racers into the fast path at once for maximum contention.
                                barrier.wait();
                                let waker = futures::task::noop_waker();
                                let mut cx = std::task::Context::from_waker(&waker);
                                match std::future::Future::poll(fut.as_mut(), &mut cx) {
                                    // Without a cancellation token the fast path never resolves to `Err`.
                                    std::task::Poll::Ready(buffer) => Some(buffer.expect("fast path returns a buffer")),
                                    std::task::Poll::Pending => None,
                                }
                            })
                        })
                        .collect();
                    // Collect the won buffers so they stay reserved while we assert below.
                    handles.into_iter().filter_map(|h| h.join().unwrap()).collect()
                });

                // Exactly one racer may take the single free slot; the rest must have queued.
                assert_eq!(
                    granted.len(),
                    1,
                    "exactly one fast-path allocation should win the last slot"
                );
                // And the pool must never have exceeded its buffer budget while the winner holds its buffer.
                assert_eq!(
                    pool.acquired_buffer_count(BufferKind::Other) + pool.acquired_buffer_count(BufferKind::GetObject),
                    budget_buffers,
                    "total reserved buffers must not exceed the budget",
                );
                drop(granted);
            }
        }

        #[test]
        fn test_cancelled_reservation_abandoned_without_allocating() {
            use std::sync::Arc;
            use std::sync::atomic::{AtomicBool, Ordering};

            const BUF: usize = 1024;
            let pool = tight_pool(BUF);

            // Fill all available memory so further requests must queue.
            let mut blockers = Vec::new();
            while let Some(buffer) = pool.inner.try_get_buffer(BUF, BufferKind::Other, None, false) {
                blockers.push(buffer);
            }

            // Request A: queues with a cancellation token we later cancel (simulating the CRT
            // erroring the reservation's ticket future after a cancel).
            let cancelled = Arc::new(AtomicBool::new(false));
            let token = CancellationToken::from_flag(cancelled.clone());
            let (a_tx, a_rx) = std::sync::mpsc::channel();
            let pool_a = pool.clone();
            std::thread::spawn(move || {
                let result = block_on(
                    pool_a
                        .inner
                        .get_buffer_async(BUF, BufferKind::GetObject, None, Some(token)),
                );
                let _ = a_tx.send(result);
            });
            // Wait for A to enter the queue.
            for _ in 0..1000 {
                if pool.inner.is_memory_pressure() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            assert!(pool.inner.is_memory_pressure(), "request A should be queued");

            // Request B: queues behind A, no cancellation token (always wants its buffer).
            let (b_tx, b_rx) = std::sync::mpsc::channel();
            let pool_b = pool.clone();
            std::thread::spawn(move || {
                let result = block_on(pool_b.inner.get_buffer_async(BUF, BufferKind::GetObject, None, None));
                let _ = b_tx.send(result);
            });
            // Give B a moment to enqueue behind A.
            std::thread::sleep(std::time::Duration::from_millis(20));

            // Cancel A, then free exactly one buffer. A resolves to `Err(Cancellation)` and the
            // single freed buffer is delivered to the live waiter B.
            cancelled.store(true, Ordering::SeqCst);
            blockers.pop();

            let a_result = a_rx
                .recv_timeout(std::time::Duration::from_secs(5))
                .expect("A timed out");
            assert_eq!(
                a_result.err(),
                Some(Cancellation),
                "cancelled reservation must be abandoned",
            );

            let b_result = b_rx
                .recv_timeout(std::time::Duration::from_secs(5))
                .expect("B timed out");
            assert!(
                b_result.expect("live waiter B must be served").capacity() >= BUF,
                "the freed buffer should go to the live waiter",
            );
        }

        /// With a read reserve configured, non-read allocations must stop one read-part
        /// short of the budget, leaving that slice allocatable only by reads. This is the
        /// pool-level guarantee behind the `held_writes_vs_reads` starvation fix.
        #[test]
        fn read_reserve_keeps_last_slice_for_reads() {
            const BUF: usize = 1024;
            let additional_reserved = (BUF * 16).max(128 * 1024 * 1024);
            let mem_limit = BUF * 16 + additional_reserved;
            let pool = PagedPool::config()
                .with_candidate_sizes([CandidateSize::prunable(BUF)])
                .with_memory_limit(mem_limit)
                .build();

            // Fill the budget with non-read (upload) buffers. The reduced ceiling
            // (mem_limit - BUF) stops them one buffer short of the full budget.
            let mut writes = Vec::new();
            while let Some(buffer) = pool.inner.try_get_buffer(BUF, BufferKind::Append, None, false) {
                writes.push(buffer);
            }

            // A further non-read allocation is denied — the last slice is off-limits to writes.
            assert!(
                pool.inner
                    .try_get_buffer(BUF, BufferKind::PutObject, None, false)
                    .is_none(),
                "non-read allocation must not consume the read-reserved slice"
            );

            // But prunable allocations (reads and disk-cache read-backs) can still claim the slice.
            assert!(
                pool.inner
                    .try_get_buffer(BUF, BufferKind::GetObject, None, false)
                    .is_some(),
                "read allocation must succeed into the reserved slice"
            );
            assert!(
                pool.inner
                    .try_get_buffer(BUF, BufferKind::DiskCache, None, false)
                    .is_some(),
                "disk-cache allocation must succeed into the reserved slice"
            );
        }
    }
}
