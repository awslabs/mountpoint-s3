//! Module for the on-disk data cache implementation.

use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::Instant;

use async_trait::async_trait;
use bytes::Bytes;
use linked_hash_map::LinkedHashMap;
use mountpoint_s3_client::checksums::crc32c::{self, Crc32c};
use sha2::{Digest, Sha256};
use tempfile::NamedTempFile;
use thiserror::Error;
use tracing::{debug, trace, warn};
use wincode::config::Configuration;
use wincode::io::std_read::ReadAdapter;
use wincode::io::std_write::WriteAdapter;
use wincode::{SchemaRead, SchemaWrite};

use crate::checksums::IntegrityError;
use crate::data_cache::DataCacheError;
use crate::memory::{BufferKind, PagedPool};
use crate::metrics::defs::{
    ATTR_CACHE, CACHE_DISK, CACHE_EVICT_LATENCY, CACHE_GET_ERRORS, CACHE_GET_IO_SIZE, CACHE_GET_LATENCY,
    CACHE_PUT_ERRORS, CACHE_PUT_IO_SIZE, CACHE_PUT_LATENCY, CACHE_TOTAL_SIZE,
};
use crate::object::ObjectId;
use crate::prefetch::CursorId;
use crate::sync::Mutex;

use super::{BlockIndex, ChecksummedBytes, DataCache, DataCacheResult};

/// Disk and file-layout versioning.
const CACHE_VERSION: &str = "V2";

/// Index where hashed directory names for the cache are split to avoid FS-specific limits.
const HASHED_DIR_SPLIT_INDEX: usize = 2;

/// On-disk implementation of [DataCache].
pub struct DiskDataCache {
    config: DiskDataCacheConfig,
    pool: PagedPool,
    /// Tracks blocks usage. `None` when no cache limit was set.
    usage: Option<Mutex<UsageInfo<DiskBlockKey>>>,
}

/// Configuration for a [DiskDataCache].
#[derive(Debug)]
pub struct DiskDataCacheConfig {
    pub cache_directory: PathBuf,
    /// Size of data blocks.
    pub block_size: u64,
    /// How to limit the cache size.
    pub limit: CacheLimit,
}

/// Limit the cache size.
#[derive(Debug)]
pub enum CacheLimit {
    Unbounded,
    TotalSize { max_size: usize },
    AvailableSpace { min_ratio: f64 },
}

/// Default minimum ratio of available space to preserve when using AvailableSpace cache limit.
/// This preserves 5% of the filesystem's total space as available space.
pub const DEFAULT_CACHE_MIN_AVAILABLE_RATIO: f64 = 0.05;

impl Default for CacheLimit {
    fn default() -> Self {
        CacheLimit::AvailableSpace {
            min_ratio: DEFAULT_CACHE_MIN_AVAILABLE_RATIO,
        }
    }
}

/// Per-sequence preallocation limit (in bytes) for dynamic fields (Strings) in
/// the header. wincode's `with_preallocation_size_limit` applies to each
/// sequence individually. The largest dynamic field is the S3 key, which AWS
/// caps at 1024 bytes; ETags are much smaller. So 1024 is a tight, safe upper
/// bound that rejects a corrupted length prefix as early as possible.
const HEADER_STRING_SIZE_LIMIT: usize = 1024;

/// Wincode configuration for the block header.
const HEADER_CONFIG: Configuration<true, HEADER_STRING_SIZE_LIMIT> =
    Configuration::default().with_preallocation_size_limit::<HEADER_STRING_SIZE_LIMIT>();

/// Describes additional information about the data stored in the block.
///
/// It should be written alongside the block's data
/// and used to verify it contains the correct contents to avoid blocks being mixed up.
#[derive(SchemaWrite, SchemaRead, Debug)]
struct DiskBlockHeader {
    block_idx: BlockIndex,
    block_offset: u64,
    block_len: u64,
    etag: String,
    s3_key: String,
    data_checksum: u32,
    header_checksum: u32,
}

/// Error during creation of a [DiskBlock]
#[derive(Debug, Error)]
enum DiskBlockCreationError {
    /// Data corruption detected when unpacking bytes and checksum
    #[error(transparent)]
    IntegrityError(#[from] IntegrityError),
}

/// Error during access to a [DiskBlock]
#[derive(Debug, Error)]
enum DiskBlockAccessError {
    #[error("checksum over the block's fields did not match the field content")]
    ChecksumError,
    #[error("one or more of the fields in this block were incorrect")]
    FieldMismatchError,
}

/// Error when reading or writing a [DiskBlock]
#[derive(Debug, Error)]
enum DiskBlockReadWriteError {
    #[error("Invalid block length: {0}")]
    InvalidBlockLength(u64),
    #[error("Error decoding the block: {0}")]
    DecodeError(wincode::ReadError),
    #[error("Error encoding the block: {0}")]
    EncodeError(wincode::WriteError),
    #[error("IO error: {0}")]
    IOError(#[from] std::io::Error),
}

impl DiskBlockHeader {
    /// Creates a new [DiskBlockHeader]
    pub fn new(
        block_idx: BlockIndex,
        block_offset: u64,
        block_len: usize,
        etag: String,
        s3_key: String,
        data_checksum: Crc32c,
    ) -> Self {
        let data_checksum = data_checksum.value();
        let header_checksum =
            Self::compute_checksum(block_idx, block_offset, block_len, &etag, &s3_key, data_checksum).value();
        DiskBlockHeader {
            block_idx,
            block_offset,
            block_len: block_len as u64,
            etag,
            s3_key,
            data_checksum,
            header_checksum,
        }
    }

    fn compute_checksum(
        block_idx: BlockIndex,
        block_offset: u64,
        block_len: usize,
        etag: &str,
        s3_key: &str,
        data_checksum: u32,
    ) -> Crc32c {
        let mut hasher = crc32c::Hasher::new();
        hasher.update(&block_idx.to_be_bytes());
        hasher.update(&block_offset.to_be_bytes());
        hasher.update(&block_len.to_be_bytes());
        hasher.update(etag.as_bytes());
        hasher.update(s3_key.as_bytes());
        hasher.update(&data_checksum.to_be_bytes());
        hasher.finalize()
    }

    /// Validate the integrity of the contained data and return the stored data checksum.
    ///
    /// Execute this method before acting on the data contained within.
    pub fn validate(
        &self,
        s3_key: &str,
        etag: &str,
        block_idx: BlockIndex,
        block_offset: u64,
        block_len: usize,
    ) -> Result<Crc32c, DiskBlockAccessError> {
        let s3_key_match = s3_key == self.s3_key;
        let etag_match = etag == self.etag;
        let block_idx_match = block_idx == self.block_idx;
        let block_offset_match = block_offset == self.block_offset;
        let block_size_match = block_len == self.block_len as usize;

        let data_checksum = self.data_checksum;
        if s3_key_match && etag_match && block_idx_match && block_offset_match && block_size_match {
            if Self::compute_checksum(block_idx, block_offset, block_len, etag, s3_key, data_checksum).value()
                != self.header_checksum
            {
                Err(DiskBlockAccessError::ChecksumError)
            } else {
                Ok(Crc32c::new(data_checksum))
            }
        } else {
            warn!(
                s3_key_match,
                etag_match, block_idx_match, block_size_match, "block data did not match expected values",
            );
            Err(DiskBlockAccessError::FieldMismatchError)
        }
    }
}

/// Represents a fixed-size chunk of data that can be serialized.
#[derive(Debug)]
struct DiskBlock {
    /// Information describing the content of `data`, to be used to verify correctness
    header: DiskBlockHeader,
    /// Cached bytes
    data: Bytes,
}

impl DiskBlock {
    /// Create a new [DiskBlock].
    ///
    /// This may return an integrity error if the checksummed byte buffer is found to be corrupt.
    /// However, this check is not guaranteed and it shouldn't be assumed that the data within the block is not corrupt.
    fn new(
        cache_key: ObjectId,
        block_idx: BlockIndex,
        block_offset: u64,
        bytes: ChecksummedBytes,
    ) -> Result<Self, DiskBlockCreationError> {
        let s3_key = cache_key.key().to_owned();
        let etag = cache_key.etag().as_str().to_owned();
        let (data, data_checksum) = bytes.into_inner()?;
        let header = DiskBlockHeader::new(block_idx, block_offset, data.len(), etag, s3_key, data_checksum);

        Ok(DiskBlock { data, header })
    }

    /// Extract the block data, checking that fields such as S3 key, etc. match what we expect.
    ///
    /// Comparing these fields helps ensure we have not corrupted or swapped block data on disk.
    fn data(
        &self,
        cache_key: &ObjectId,
        block_idx: BlockIndex,
        block_offset: u64,
    ) -> Result<ChecksummedBytes, DiskBlockAccessError> {
        let data_checksum = self.header.validate(
            cache_key.key(),
            cache_key.etag().as_str(),
            block_idx,
            block_offset,
            self.data.len(),
        )?;
        let bytes = ChecksummedBytes::new_from_inner_data(self.data.clone(), data_checksum);
        Ok(bytes)
    }

    /// Deserialize an instance from `reader`.
    async fn read(
        reader: &mut impl Read,
        block_size: u64,
        pool: &PagedPool,
        cursor_id: Option<CursorId>,
    ) -> Result<Self, DiskBlockReadWriteError> {
        // Deserialize header directly from the file reader
        let header: DiskBlockHeader = wincode::config::deserialize_from(ReadAdapter::new(&mut *reader), HEADER_CONFIG)?;

        if header.block_len > block_size {
            return Err(DiskBlockReadWriteError::InvalidBlockLength(header.block_len));
        }

        // Allocate pool buffer for exactly block_len (data only)
        let size = header.block_len as usize;
        let mut buffer = pool.get_buffer_mut_async(size, BufferKind::DiskCache, cursor_id).await;

        // Read data directly from file into pool buffer
        buffer.fill_from_reader(reader)?;

        let data = buffer.into_bytes();

        Ok(Self { header, data })
    }

    /// Returns the number of bytes that [Self::write] writes.
    fn serialized_size(&self) -> Result<usize, DiskBlockReadWriteError> {
        let header_length = wincode::config::serialized_size(&self.header, HEADER_CONFIG)? as usize;
        Ok(header_length + self.data.len())
    }

    /// Serialize this instance to `writer` and return the number of bytes written on success.
    fn write(&self, writer: &mut impl Write) -> Result<usize, DiskBlockReadWriteError> {
        let size = self.serialized_size()?;

        // Serialize header directly to writer
        wincode::config::serialize_into(WriteAdapter::new(&mut *writer), &self.header, HEADER_CONFIG)?;
        writer.write_all(&self.data)?;

        Ok(size)
    }
}

impl From<wincode::ReadError> for DiskBlockReadWriteError {
    fn from(value: wincode::ReadError) -> Self {
        DiskBlockReadWriteError::DecodeError(value)
    }
}

impl From<wincode::WriteError> for DiskBlockReadWriteError {
    fn from(value: wincode::WriteError) -> Self {
        DiskBlockReadWriteError::EncodeError(value)
    }
}

impl From<std::io::Error> for DataCacheError {
    fn from(e: std::io::Error) -> Self {
        DataCacheError::IoFailure(e.into())
    }
}

impl From<DiskBlockReadWriteError> for DataCacheError {
    fn from(value: DiskBlockReadWriteError) -> Self {
        match value {
            DiskBlockReadWriteError::IOError(e) => DataCacheError::IoFailure(e.into()),
            _ => DataCacheError::InvalidBlockContent,
        }
    }
}

impl DiskDataCache {
    /// Create a new instance of an [DiskDataCache] with the specified configuration.
    pub fn new(config: DiskDataCacheConfig, pool: PagedPool) -> Self {
        let usage = match &config.limit {
            CacheLimit::Unbounded => None,
            CacheLimit::TotalSize { .. } | CacheLimit::AvailableSpace { .. } => Some(Mutex::new(UsageInfo::new())),
        };
        DiskDataCache { config, pool, usage }
    }

    /// Get the relative path for the given block.
    fn get_path_for_block_key(&self, block_key: &DiskBlockKey) -> PathBuf {
        let mut path = self.config.cache_directory.join(CACHE_VERSION);
        block_key.append_to_path(&mut path);
        path
    }

    async fn read_block(
        &self,
        path: impl AsRef<Path>,
        cache_key: &ObjectId,
        block_idx: BlockIndex,
        block_offset: u64,
        cursor_id: Option<CursorId>,
    ) -> DataCacheResult<Option<ChecksummedBytes>> {
        trace!(
            key = ?cache_key.key(),
            offset = block_offset,
            path = ?path.as_ref(),
            "reading cache block",
        );
        let mut file = match fs::File::open(path.as_ref()) {
            Ok(file) => file,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(err.into()),
        };

        let mut block_version = [0; CACHE_VERSION.len()];
        file.read_exact(&mut block_version)?;
        if block_version != CACHE_VERSION.as_bytes() {
            warn!(
                found_version = ?block_version, expected_version = ?CACHE_VERSION, path = ?path.as_ref(),
                "stale block format found during reading"
            );
            return Err(DataCacheError::InvalidBlockContent);
        }

        let block = DiskBlock::read(&mut file, self.block_size(), &self.pool, cursor_id)
            .await
            .inspect_err(|e| warn!(path = ?path.as_ref(), "block could not be deserialized: {:?}", e))?;
        let bytes = block
            .data(cache_key, block_idx, block_offset)
            .map_err(|err| match err {
                DiskBlockAccessError::ChecksumError | DiskBlockAccessError::FieldMismatchError => {
                    DataCacheError::InvalidBlockContent
                }
            })?;

        Ok(Some(bytes))
    }

    /// Write a block to a temporary file in the directory of `path`, creating the directory if needed.
    ///
    /// Takes the usage lock, so the caller must not hold it.
    fn write_block(&self, path: impl AsRef<Path>, block: DiskBlock) -> DataCacheResult<(NamedTempFile, usize)> {
        let path = path.as_ref();
        let cache_path_for_key = path.parent().expect("path should include cache key in directory name");
        let mut temp_file = {
            // An eviction removes the directory if it is empty. Holding the usage lock until the
            // temporary file exists prevents that from happening before the file is created.
            let _usage = self.usage.as_ref().map(|usage| usage.lock().unwrap());
            fs::DirBuilder::new()
                .mode(0o700)
                .recursive(true)
                .create(cache_path_for_key)?;
            tempfile::Builder::new()
                .permissions(fs::Permissions::from_mode(0o600))
                .tempfile_in(cache_path_for_key)?
        };
        trace!(
            key = block.header.s3_key,
            offset = block.header.block_offset,
            block_path = ?path,
            temp_path = ?temp_file.path(),
            "writing cache block",
        );
        temp_file.write_all(CACHE_VERSION.as_bytes())?;
        let bytes_written = block.write(&mut temp_file)?;
        Ok((temp_file, bytes_written))
    }

    /// Returns `true` if the cache exceeds its limit with its blocks and the room reserved by puts
    /// in progress, including the caller's.
    fn is_limit_exceeded(&self, usage_info: &UsageInfo<DiskBlockKey>) -> bool {
        metrics::gauge!(CACHE_TOTAL_SIZE, ATTR_CACHE => CACHE_DISK).set(usage_info.size as f64);
        match self.config.limit {
            CacheLimit::Unbounded => false,
            CacheLimit::TotalSize { max_size } => usage_info.size.saturating_add(usage_info.reserved) > max_size,
            CacheLimit::AvailableSpace { min_ratio } => {
                let stats = match nix::sys::statvfs::statvfs(&self.config.cache_directory) {
                    Ok(stats) if stats.blocks() == 0 => {
                        warn!("unable to determine available space (0 blocks reported)");
                        return false;
                    }
                    Ok(stats) => stats,
                    Err(error) => {
                        warn!(?error, "unable to determine available space");
                        return false;
                    }
                };
                // `blocks` and `blocks_available` count units of `fragment_size` bytes.
                let fragment_size = stats.fragment_size() as f64;
                let available_bytes = stats.blocks_available() as f64 * fragment_size;
                let total_bytes = stats.blocks() as f64 * fragment_size;
                available_bytes - (usage_info.reserved as f64) < min_ratio * total_bytes
            }
        }
    }

    /// Reserve room for a block of `size` bytes, on top of the room reserved by other puts in
    /// progress, and evict blocks until the cache has room for all the reservations.
    ///
    /// The room is reserved before evicting, so that the room freed by this put is not taken by
    /// other puts. Each eviction takes the usage lock separately, so that other operations can use
    /// the cache between evictions. A put succeeds only once the limit holds with all the reserved
    /// room, so concurrent puts cannot overshoot the limit together. With
    /// [CacheLimit::AvailableSpace], the file system already counts the part of a reserved block
    /// that has been written, so the check is conservative while blocks are being written.
    ///
    /// With [CacheLimit::TotalSize], a block that does not fit next to the reserved room even in
    /// an empty cache fails without evicting anything. In particular, a cache whose `max_size` is
    /// smaller than one block on disk caches nothing.
    fn reserve(&self, size: usize) -> DataCacheResult<Option<Reservation<'_>>> {
        let Some(usage) = &self.usage else {
            return Ok(None);
        };

        let reservation = {
            let mut usage_info = usage.lock().unwrap();
            if let CacheLimit::TotalSize { max_size } = self.config.limit
                && usage_info.reserved.saturating_add(size) > max_size
            {
                debug!(
                    size,
                    reserved = usage_info.reserved,
                    max_size,
                    "no room for the block in the cache"
                );
                return Err(DataCacheError::EvictionFailure);
            }
            usage_info.reserved = usage_info.reserved.saturating_add(size);
            Reservation { usage, size }
        };

        loop {
            let mut usage_info = usage.lock().unwrap();
            if !self.is_limit_exceeded(&usage_info) {
                return Ok(Some(reservation));
            }
            let Some(to_remove) = usage_info.evict_lru() else {
                warn!("cache limit exceeded but nothing to evict");
                reservation.release(&mut usage_info);
                return Err(DataCacheError::EvictionFailure);
            };
            let path_to_remove = self.get_path_for_block_key(&to_remove);
            trace!("evicting block at {}", path_to_remove.display());
            if let Err(remove_err) = fs::remove_file(&path_to_remove)
                && remove_err.kind() != ErrorKind::NotFound
            {
                warn!("unable to evict block: {:?}", remove_err);
            }
            // Removing the directory fails if it holds other blocks, or the temporary file of a put
            // in progress.
            let object_directory = path_to_remove.parent().expect("block path should have a parent");
            if let Err(remove_err) = fs::remove_dir(object_directory)
                && !matches!(remove_err.kind(), ErrorKind::DirectoryNotEmpty | ErrorKind::NotFound)
            {
                warn!("unable to remove directory of evicted block: {:?}", remove_err);
            }
        }
    }
}

/// Room that [DiskDataCache::reserve] reserved for a put in progress. Dropping it releases the
/// room, for example when the write fails.
struct Reservation<'a> {
    usage: &'a Mutex<UsageInfo<DiskBlockKey>>,
    size: usize,
}

impl Reservation<'_> {
    /// Release the room while the caller holds the usage lock.
    fn release(mut self, usage_info: &mut UsageInfo<DiskBlockKey>) {
        usage_info.reserved = usage_info.reserved.saturating_sub(self.size);
        self.size = 0;
    }
}

impl Drop for Reservation<'_> {
    fn drop(&mut self) {
        if self.size > 0 {
            let mut usage_info = self.usage.lock().unwrap();
            usage_info.reserved = usage_info.reserved.saturating_sub(self.size);
        }
    }
}

/// Hash the cache key using its fields as well as the [CACHE_VERSION].
fn hash_cache_key_raw(cache_key: &ObjectId) -> [u8; 32] {
    let s3_key = cache_key.key();
    let etag = cache_key.etag();

    let mut hasher = Sha256::new();
    hasher.update(CACHE_VERSION);
    hasher.update(s3_key);
    hasher.update(etag.as_str());
    hasher.finalize().into()
}

#[async_trait]
impl DataCache for DiskDataCache {
    async fn get_block(
        &self,
        cache_key: &ObjectId,
        block_idx: BlockIndex,
        block_offset: u64,
        _object_size: usize,
        cursor_id: Option<CursorId>,
    ) -> DataCacheResult<Option<ChecksummedBytes>> {
        if block_offset != block_idx * self.config.block_size {
            return Err(DataCacheError::InvalidBlockOffset);
        }
        let start = Instant::now();
        let block_key = DiskBlockKey::new(cache_key, block_idx);
        let path = self.get_path_for_block_key(&block_key);
        let result = match self
            .read_block(&path, cache_key, block_idx, block_offset, cursor_id)
            .await
        {
            Ok(None) => {
                // Cache miss.
                Ok(None)
            }
            Ok(Some(bytes)) => {
                // Cache hit.
                metrics::histogram!(CACHE_GET_IO_SIZE, ATTR_CACHE => CACHE_DISK).record(bytes.len() as f64);
                if let Some(usage) = &self.usage {
                    usage.lock().unwrap().refresh(&block_key);
                }
                Ok(Some(bytes))
            }
            Err(err) => {
                // Invalid block.
                metrics::counter!(CACHE_GET_ERRORS, ATTR_CACHE => CACHE_DISK).increment(1);
                Err(err)
            }
        };
        metrics::histogram!(CACHE_GET_LATENCY, ATTR_CACHE => CACHE_DISK).record(start.elapsed().as_micros() as f64);
        result
    }

    async fn put_block(
        &self,
        cache_key: ObjectId,
        block_idx: BlockIndex,
        block_offset: u64,
        bytes: ChecksummedBytes,
        _object_size: usize,
    ) -> DataCacheResult<()> {
        if block_offset != block_idx * self.config.block_size {
            return Err(DataCacheError::InvalidBlockOffset);
        }
        let start = Instant::now();
        let bytes_len = bytes.len();
        let block_key = DiskBlockKey::new(&cache_key, block_idx);
        let path = self.get_path_for_block_key(&block_key);
        trace!(?cache_key, ?path, "new block will be created in disk cache");

        // Capture the put operation result separately from metrics recording
        // to ensure we can record both success and error metrics consistently
        let put_result = (|| -> DataCacheResult<()> {
            let block = DiskBlock::new(cache_key, block_idx, block_offset, bytes).map_err(|err| match err {
                DiskBlockCreationError::IntegrityError(_e) => DataCacheError::InvalidBlockContent,
            })?;

            let size = block.serialized_size()?;
            let reservation = {
                let eviction_start = Instant::now();
                let result = self.reserve(size);
                metrics::histogram!(CACHE_EVICT_LATENCY, ATTR_CACHE => CACHE_DISK)
                    .record(eviction_start.elapsed().as_micros() as f64);
                result
            }?;

            let (temp_file, size) = self.write_block(&path, block)?;

            if let Some(usage) = &self.usage {
                let mut usage = usage.lock().unwrap();
                _ = temp_file.persist(path).map_err(|e| e.error)?;
                usage.add(block_key, size);
                if let Some(reservation) = reservation {
                    reservation.release(&mut usage);
                }
            } else {
                _ = temp_file.persist(path).map_err(|e| e.error)?;
            }

            Ok(())
        })();

        if put_result.is_ok() {
            metrics::histogram!(CACHE_PUT_IO_SIZE, ATTR_CACHE => CACHE_DISK).record(bytes_len as f64);
        } else {
            metrics::counter!(CACHE_PUT_ERRORS, ATTR_CACHE => CACHE_DISK).increment(1);
        }
        metrics::histogram!(CACHE_PUT_LATENCY, ATTR_CACHE => CACHE_DISK).record(start.elapsed().as_micros() as f64);
        put_result
    }

    fn block_size(&self) -> u64 {
        self.config.block_size
    }
}

/// Key to identify a block in the disk cache, composed of a hash of the S3 key and Etag, and the block index.
/// An S3 key may be up to 1024 UTF-8 bytes long, which exceeds the maximum UNIX file name length.
/// Instead, this key contains a hash of the S3 key and ETag to avoid the limit when used in paths.
/// The risk of collisions is mitigated as we ignore blocks read that contain the wrong S3 key, etc..
#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
struct DiskBlockKey {
    hashed_key: [u8; 32],
    block_index: BlockIndex,
}

impl DiskBlockKey {
    fn new(cache_key: &ObjectId, block_index: BlockIndex) -> Self {
        let hashed_key = hash_cache_key_raw(cache_key);
        Self {
            hashed_key,
            block_index,
        }
    }

    fn hex_key(&self) -> String {
        hex::encode(self.hashed_key)
    }

    fn append_to_path(&self, path: &mut PathBuf) {
        let hashed_cache_key = self.hex_key();

        // Split directories by taking the first few chars of hash to avoid hitting any FS-specific maximum number of directory entries.
        let (first, second) = hashed_cache_key.split_at(HASHED_DIR_SPLIT_INDEX);
        path.push(first);
        path.push(second);

        // Append the block index.
        path.push(format!("{:010}", self.block_index));
    }
}

/// Keeps track of the cached entries in LRU order, their total size, and the room reserved by puts
/// in progress, which are evicting or writing blocks that are not in the entries yet.
struct UsageInfo<K> {
    /// The size of each cached entry, from the least to the most recently used.
    entries: LinkedHashMap<K, usize>,
    /// The total size of the cached entries.
    size: usize,
    /// The room reserved by puts in progress.
    reserved: usize,
}

impl<K> UsageInfo<K>
where
    K: std::hash::Hash + Eq + std::fmt::Debug,
{
    fn new() -> Self {
        Self {
            entries: LinkedHashMap::new(),
            size: 0,
            reserved: 0,
        }
    }

    /// Refresh the given key if present, marking it as the most recently used.
    /// Returns `false` if the key is not in the cache.
    fn refresh(&mut self, key: &K) -> bool {
        self.entries.get_refresh(key).is_some()
    }

    /// Add or replace a key and update the total size.
    fn add(&mut self, key: K, size: usize) {
        if let Some(previous_size) = self.entries.insert(key, size) {
            self.size = self.size.saturating_sub(previous_size);
        }

        self.size = self.size.saturating_add(size);
    }

    /// Remove the least recently used key and update the total size.
    /// Return `None` if empty.
    fn evict_lru(&mut self) -> Option<K> {
        let (key, size) = self.entries.pop_front()?;
        self.size = self.size.saturating_sub(size);
        Some(key)
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;
    use std::{ffi::OsString, io::Cursor};

    use super::*;

    use crate::memory::CandidateSize;
    use futures::StreamExt as _;
    use futures::executor::{ThreadPool, block_on};
    use futures::task::SpawnExt;
    use mountpoint_s3_client::types::ETag;
    use rand::rngs::SmallRng;
    use rand::{RngExt, SeedableRng};
    use test_case::test_case;

    use crate::sync::Arc;

    #[test]
    fn test_block_format_version_requires_update() {
        let cache_key = ObjectId::new("hello-world".to_string(), ETag::for_tests());
        let data = ChecksummedBytes::new("Foo".into());
        let block = DiskBlock::new(cache_key, 100, 100 * 10, data).expect("should succeed as data checksum is valid");
        let expected_bytes: Vec<u8> = vec![
            100, 0, 0, 0, 0, 0, 0, 0, 232, 3, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 116,
            101, 115, 116, 95, 101, 116, 97, 103, 11, 0, 0, 0, 0, 0, 0, 0, 104, 101, 108, 108, 111, 45, 119, 111, 114,
            108, 100, 9, 85, 128, 46, 13, 202, 106, 46, 70, 111, 111,
        ];
        let mut serialized_bytes = Vec::new();
        block.write(&mut serialized_bytes).unwrap();
        assert_eq!(
            expected_bytes, serialized_bytes,
            "serialized disk format appears to have changed, version bump required"
        );
    }

    #[test]
    fn test_hash_cache_key_raw() {
        let s3_key = "a".repeat(266);
        let etag = ETag::for_tests();
        let key = ObjectId::new(s3_key, etag);
        let expected_hash = "1cfd611a26062b33e98d48a84e967ddcc2a42957479a8abd541e29cfa3258639";
        let actual_hash = hex::encode(hash_cache_key_raw(&key));
        assert_eq!(expected_hash, actual_hash);
    }

    #[test]
    fn get_path_for_block_key() {
        let cache_dir = PathBuf::from("mountpoint-cache/");
        let pool = PagedPool::config()
            .with_candidate_sizes([CandidateSize::new(1024)])
            .with_no_memory_limit()
            .build();
        let data_cache = DiskDataCache::new(
            DiskDataCacheConfig {
                cache_directory: cache_dir,
                block_size: 1024,
                limit: CacheLimit::Unbounded,
            },
            pool,
        );

        let s3_key = "a".repeat(266);
        let etag = ETag::for_tests();
        let key = ObjectId::new(s3_key.to_owned(), etag);

        let block_key = DiskBlockKey::new(&key, 5);
        let hashed_cache_key = hex::encode(hash_cache_key_raw(&key));
        let split_hashed_key = hashed_cache_key.split_at(HASHED_DIR_SPLIT_INDEX);
        let expected = vec![
            "mountpoint-cache",
            CACHE_VERSION,
            split_hashed_key.0,
            split_hashed_key.1,
            "0000000005",
        ];
        let path = data_cache.get_path_for_block_key(&block_key);
        let results: Vec<OsString> = path.iter().map(ToOwned::to_owned).collect();
        assert_eq!(expected, results);
    }

    #[test]
    fn get_path_for_block_key_huge_block_index() {
        let cache_dir = PathBuf::from("mountpoint-cache/");
        let pool = PagedPool::config()
            .with_candidate_sizes([CandidateSize::new(1024)])
            .with_no_memory_limit()
            .build();
        let data_cache = DiskDataCache::new(
            DiskDataCacheConfig {
                cache_directory: cache_dir,
                block_size: 1024,
                limit: CacheLimit::Unbounded,
            },
            pool,
        );

        let s3_key = "a".repeat(266);
        let etag = ETag::for_tests();
        let key = ObjectId::new(s3_key.to_owned(), etag);

        let block_key = DiskBlockKey::new(&key, 1000000000000000);
        let hashed_cache_key = hex::encode(hash_cache_key_raw(&key));
        let split_hashed_key = hashed_cache_key.split_at(HASHED_DIR_SPLIT_INDEX);
        let expected = vec![
            "mountpoint-cache",
            CACHE_VERSION,
            split_hashed_key.0,
            split_hashed_key.1,
            "1000000000000000",
        ];
        let path = data_cache.get_path_for_block_key(&block_key);
        let results: Vec<OsString> = path.iter().map(ToOwned::to_owned).collect();
        assert_eq!(expected, results);
    }

    #[test_case(8 * 1024 * 1024, 8 * 1024 * 1024; "matching block and pool buffer sizes")]
    #[test_case(1024 * 1024, 8 * 1024 * 1024; "block size smaller than pool buffer size")]
    #[test_case(8 * 1024 * 1024, 1024 * 1024; "block size larger than pool buffer size")]
    #[tokio::test]
    async fn test_put_get(block_size: u64, pool_buffer_size: usize) {
        let data_1 = ChecksummedBytes::new("Foo".into());
        let data_2 = ChecksummedBytes::new("Bar".into());
        let data_3 = ChecksummedBytes::new("Baz".into());

        let object_1_size = data_1.len() + data_3.len();
        let object_2_size = data_2.len();

        let cache_directory = tempfile::tempdir().unwrap();
        let pool = PagedPool::config()
            .with_candidate_sizes([CandidateSize::new(pool_buffer_size)])
            .with_no_memory_limit()
            .build();
        let cache = DiskDataCache::new(
            DiskDataCacheConfig {
                cache_directory: cache_directory.path().to_path_buf(),
                block_size,
                limit: CacheLimit::Unbounded,
            },
            pool,
        );
        let cache_key_1 = ObjectId::new("a".into(), ETag::for_tests());
        let cache_key_2 = ObjectId::new(
            "long-key_".repeat(100), // at least 900 chars, exceeding easily 255 chars (UNIX filename limit)
            ETag::for_tests(),
        );

        let block = cache
            .get_block(&cache_key_1, 0, 0, object_1_size, None)
            .await
            .expect("cache should be accessible");
        assert!(
            block.is_none(),
            "no entry should be available to return but got {block:?}",
        );

        // PUT and GET, OK?
        cache
            .put_block(cache_key_1.clone(), 0, 0, data_1.clone(), object_1_size)
            .await
            .expect("cache should be accessible");
        let entry = cache
            .get_block(&cache_key_1, 0, 0, object_1_size, None)
            .await
            .expect("cache should be accessible")
            .expect("cache entry should be returned");
        assert_eq!(
            data_1, entry,
            "cache entry returned should match original bytes after put"
        );

        // PUT AND GET a second file, OK?
        cache
            .put_block(cache_key_2.clone(), 0, 0, data_2.clone(), object_2_size)
            .await
            .expect("cache should be accessible");
        let entry = cache
            .get_block(&cache_key_2, 0, 0, object_2_size, None)
            .await
            .expect("cache should be accessible")
            .expect("cache entry should be returned");
        assert_eq!(
            data_2, entry,
            "cache entry returned should match original bytes after put"
        );

        // PUT AND GET a second block in a cache entry, OK?
        cache
            .put_block(cache_key_1.clone(), 1, block_size, data_3.clone(), object_1_size)
            .await
            .expect("cache should be accessible");
        let entry = cache
            .get_block(&cache_key_1, 1, block_size, object_1_size, None)
            .await
            .expect("cache should be accessible")
            .expect("cache entry should be returned");
        assert_eq!(
            data_3, entry,
            "cache entry returned should match original bytes after put"
        );

        // Entry 1's first block still intact
        let entry = cache
            .get_block(&cache_key_1, 0, 0, object_1_size, None)
            .await
            .expect("cache should be accessible")
            .expect("cache entry should be returned");
        assert_eq!(
            data_1, entry,
            "cache entry returned should match original bytes after put"
        );
    }

    #[tokio::test]
    async fn test_put_get_max_size_key() {
        let block_size = 8 * 1024 * 1024;
        let data = ChecksummedBytes::new("Foo".into());
        let data_size = data.len();

        let cache_directory = tempfile::tempdir().unwrap();
        let pool = PagedPool::config()
            .with_candidate_sizes([CandidateSize::new(block_size)])
            .with_no_memory_limit()
            .build();
        let cache = DiskDataCache::new(
            DiskDataCacheConfig {
                cache_directory: cache_directory.path().to_path_buf(),
                block_size: block_size as u64,
                limit: CacheLimit::Unbounded,
            },
            pool,
        );

        // S3 keys can be up to 1024 bytes; use a key at exactly that limit.
        let s3_key = "k".repeat(HEADER_STRING_SIZE_LIMIT);
        let cache_key = ObjectId::new(s3_key, ETag::for_tests());

        cache
            .put_block(cache_key.clone(), 0, 0, data.clone(), data_size)
            .await
            .expect("cache should be accessible");
        let entry = cache
            .get_block(&cache_key, 0, 0, data_size, None)
            .await
            .expect("cache should be accessible")
            .expect("cache entry should be returned");
        assert_eq!(
            data, entry,
            "cache entry with a max-size key should round-trip to the original bytes"
        );
    }

    #[tokio::test]
    async fn test_checksummed_bytes_slice() {
        let data = ChecksummedBytes::new("0123456789".into());
        let slice = data.slice(1..5);

        let cache_directory = tempfile::tempdir().unwrap();
        let pool = PagedPool::config()
            .with_candidate_sizes([CandidateSize::new(8 * 1024 * 1024)])
            .with_no_memory_limit()
            .build();
        let cache = DiskDataCache::new(
            DiskDataCacheConfig {
                cache_directory: cache_directory.path().to_path_buf(),
                block_size: 8 * 1024 * 1024,
                limit: CacheLimit::Unbounded,
            },
            pool,
        );
        let cache_key = ObjectId::new("a".into(), ETag::for_tests());

        cache
            .put_block(cache_key.clone(), 0, 0, slice.clone(), slice.len())
            .await
            .expect("cache should be accessible");
        let entry = cache
            .get_block(&cache_key, 0, 0, slice.len(), None)
            .await
            .expect("cache should be accessible")
            .expect("cache entry should be returned");
        assert_eq!(
            slice.into_bytes().expect("original slice should be valid"),
            entry.into_bytes().expect("returned entry should be valid"),
            "cache entry returned should match original slice after put"
        );
    }

    #[tokio::test]
    async fn test_eviction() {
        const BLOCK_SIZE: usize = 100 * 1024;
        const LARGE_OBJECT_SIZE: usize = 1024 * 1024;
        const SMALL_OBJECT_SIZE: usize = LARGE_OBJECT_SIZE / 2;
        const CACHE_LIMIT: usize = LARGE_OBJECT_SIZE;

        fn create_random(seed: u64, size: usize) -> ChecksummedBytes {
            let mut rng = SmallRng::seed_from_u64(seed);
            let mut body = vec![0u8; size];
            rng.fill(&mut body[..]);

            ChecksummedBytes::new(body.into())
        }

        async fn is_block_in_cache(
            cache: &DiskDataCache,
            cache_key: &ObjectId,
            block_idx: u64,
            expected_bytes: &ChecksummedBytes,
            object_size: usize,
        ) -> bool {
            if let Some(retrieved) = cache
                .get_block(cache_key, block_idx, block_idx * (BLOCK_SIZE) as u64, object_size, None)
                .await
                .expect("cache should be accessible")
            {
                assert_eq!(
                    retrieved.clone().into_bytes().expect("retrieved bytes should be valid"),
                    expected_bytes
                        .clone()
                        .into_bytes()
                        .expect("original bytes should be valid")
                );
                true
            } else {
                false
            }
        }

        let large_object = create_random(0x12345678, LARGE_OBJECT_SIZE);
        let large_object_blocks: Vec<_> = (0..large_object.len())
            .step_by(BLOCK_SIZE)
            .map(|offset| large_object.slice(offset..(large_object.len().min(offset + BLOCK_SIZE))))
            .collect();
        let large_object_key = ObjectId::new("large".into(), ETag::for_tests());

        let small_object = create_random(0x23456789, SMALL_OBJECT_SIZE);
        let small_object_blocks: Vec<_> = (0..small_object.len())
            .step_by(BLOCK_SIZE)
            .map(|offset| small_object.slice(offset..(small_object.len().min(offset + BLOCK_SIZE))))
            .collect();
        let small_object_key = ObjectId::new("small".into(), ETag::for_tests());

        let cache_directory = tempfile::tempdir().unwrap();
        let pool = PagedPool::config()
            .with_candidate_sizes([CandidateSize::new(BLOCK_SIZE)])
            .with_no_memory_limit()
            .build();
        let cache = DiskDataCache::new(
            DiskDataCacheConfig {
                cache_directory: cache_directory.path().to_path_buf(),
                block_size: BLOCK_SIZE as u64,
                limit: CacheLimit::TotalSize { max_size: CACHE_LIMIT },
            },
            pool,
        );

        // Put all of large_object
        for (block_idx, bytes) in large_object_blocks.iter().enumerate() {
            cache
                .put_block(
                    large_object_key.clone(),
                    block_idx as u64,
                    (block_idx * BLOCK_SIZE) as u64,
                    bytes.clone(),
                    LARGE_OBJECT_SIZE,
                )
                .await
                .unwrap();
        }

        // Put all of small_object
        for (block_idx, bytes) in small_object_blocks.iter().enumerate() {
            cache
                .put_block(
                    small_object_key.clone(),
                    block_idx as u64,
                    (block_idx * BLOCK_SIZE) as u64,
                    bytes.clone(),
                    SMALL_OBJECT_SIZE,
                )
                .await
                .unwrap();
        }

        let count_small_object_blocks_in_cache = futures::stream::iter(small_object_blocks.iter().enumerate())
            .filter(|&(block_idx, bytes)| {
                is_block_in_cache(&cache, &small_object_key, block_idx as u64, bytes, SMALL_OBJECT_SIZE)
            })
            .count()
            .await;
        assert_eq!(
            count_small_object_blocks_in_cache,
            small_object_blocks.len(),
            "All blocks for small object should still be in the cache"
        );

        let count_large_object_blocks_in_cache = futures::stream::iter(large_object_blocks.iter().enumerate())
            .filter(|&(block_idx, bytes)| {
                is_block_in_cache(&cache, &large_object_key, block_idx as u64, bytes, LARGE_OBJECT_SIZE)
            })
            .count()
            .await;
        assert!(
            count_large_object_blocks_in_cache < large_object_blocks.len(),
            "Some blocks for the large object should have been evicted"
        );
    }

    /// Returns a cache with a [CacheLimit::TotalSize] of `max_blocks` blocks of `block_size` bytes
    /// of `cache_key`, and the size of one such block on disk.
    fn cache_with_room_for_blocks(
        cache_directory: &Path,
        cache_key: &ObjectId,
        block_size: usize,
        max_blocks: usize,
    ) -> (DiskDataCache, usize) {
        let block = DiskBlock::new(cache_key.clone(), 0, 0, Bytes::from(vec![0u8; block_size]).into()).unwrap();
        let block_disk_size = block.serialized_size().unwrap();
        let pool = PagedPool::config()
            .with_candidate_sizes([CandidateSize::new(block_size)])
            .with_no_memory_limit()
            .build();
        let cache = DiskDataCache::new(
            DiskDataCacheConfig {
                cache_directory: cache_directory.to_path_buf(),
                block_size: block_size as u64,
                limit: CacheLimit::TotalSize {
                    max_size: max_blocks * block_disk_size,
                },
            },
            pool,
        );
        (cache, block_disk_size)
    }

    #[tokio::test]
    async fn test_total_size_limit_includes_the_new_block() {
        const BLOCK_SIZE: usize = 1024;
        const MAX_BLOCKS: usize = 3;
        let cache_directory = tempfile::tempdir().unwrap();
        let cache_key = ObjectId::new("key".into(), ETag::for_tests());
        let (cache, block_disk_size) =
            cache_with_room_for_blocks(cache_directory.path(), &cache_key, BLOCK_SIZE, MAX_BLOCKS);

        for block_idx in 0..2 * MAX_BLOCKS as u64 {
            cache
                .put_block(
                    cache_key.clone(),
                    block_idx,
                    block_idx * BLOCK_SIZE as u64,
                    Bytes::from(vec![0u8; BLOCK_SIZE]).into(),
                    2 * MAX_BLOCKS * BLOCK_SIZE,
                )
                .await
                .unwrap();
            let size = cache.usage.as_ref().unwrap().lock().unwrap().size;
            assert!(
                size <= MAX_BLOCKS * block_disk_size,
                "after block {block_idx}, the cache holds {size} bytes, more than its limit of {MAX_BLOCKS} blocks"
            );
        }
    }

    #[tokio::test]
    async fn test_reserved_room_counts_towards_the_limit() {
        const BLOCK_SIZE: usize = 1024;
        let cache_directory = tempfile::tempdir().unwrap();
        let cache_key = ObjectId::new("key".into(), ETag::for_tests());
        let (cache, block_disk_size) = cache_with_room_for_blocks(cache_directory.path(), &cache_key, BLOCK_SIZE, 2);

        let put = |block_idx: u64| {
            cache.put_block(
                cache_key.clone(),
                block_idx,
                block_idx * BLOCK_SIZE as u64,
                Bytes::from(vec![0u8; BLOCK_SIZE]).into(),
                4 * BLOCK_SIZE,
            )
        };
        put(0).await.unwrap();

        // Another put is writing a block: the cache only has room for one more block, so the next
        // put evicts block 0.
        let reservation = cache.reserve(block_disk_size).unwrap();
        put(1).await.unwrap();
        let block_0 = DiskBlockKey::new(&cache_key, 0);
        let block_1 = DiskBlockKey::new(&cache_key, 1);
        {
            let usage = cache.usage.as_ref().unwrap().lock().unwrap();
            assert!(!usage.entries.contains_key(&block_0), "block 0 should be evicted");
            assert!(usage.entries.contains_key(&block_1));
            assert_eq!(usage.reserved, block_disk_size);
        }

        // Dropping the reservation releases its room.
        drop(reservation);
        assert_eq!(cache.usage.as_ref().unwrap().lock().unwrap().reserved, 0);
        put(2).await.unwrap();
        let usage = cache.usage.as_ref().unwrap().lock().unwrap();
        assert!(usage.entries.contains_key(&block_1), "block 1 should not be evicted");
    }

    /// Returns the paths of the per-object directories in the cache.
    fn object_directories(cache: &DiskDataCache) -> Vec<PathBuf> {
        let root = cache.config.cache_directory.join(CACHE_VERSION);
        let list = |dir: &Path| -> Vec<PathBuf> { fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect() };
        list(&root).iter().flat_map(|prefix_dir| list(prefix_dir)).collect()
    }

    #[tokio::test]
    async fn test_eviction_removes_empty_object_directories() {
        const BLOCK_SIZE: usize = 1024;
        const MAX_BLOCKS: usize = 3;
        let cache_directory = tempfile::tempdir().unwrap();
        let object = |i: usize| ObjectId::new(format!("key{i:03}"), ETag::for_tests());
        let (cache, _) = cache_with_room_for_blocks(cache_directory.path(), &object(0), BLOCK_SIZE, MAX_BLOCKS);
        let put = |cache_key: ObjectId, block_idx: u64| {
            cache.put_block(
                cache_key,
                block_idx,
                block_idx * BLOCK_SIZE as u64,
                Bytes::from(vec![0u8; BLOCK_SIZE]).into(),
                2 * BLOCK_SIZE,
            )
        };
        let object_directory = |cache_key: &ObjectId| {
            let block_path = cache.get_path_for_block_key(&DiskBlockKey::new(cache_key, 0));
            block_path.parent().unwrap().to_owned()
        };

        // The first eviction removes one of the two blocks of object 0, so its directory stays.
        put(object(0), 0).await.unwrap();
        put(object(0), 1).await.unwrap();
        put(object(1), 0).await.unwrap();
        put(object(2), 0).await.unwrap();
        assert!(object_directory(&object(0)).exists());
        let block = cache
            .get_block(&object(0), 1, BLOCK_SIZE as u64, 2 * BLOCK_SIZE, None)
            .await
            .unwrap();
        assert!(block.is_some(), "the other block of object 0 should still be cached");

        // Many more objects than the cache has room for.
        for i in 3..100 {
            put(object(i), 0).await.unwrap();
        }
        let mut directories = object_directories(&cache);
        directories.sort();
        let mut expected: Vec<_> = (100 - MAX_BLOCKS..100).map(|i| object_directory(&object(i))).collect();
        expected.sort();
        assert_eq!(directories, expected, "only cached objects should have a directory");

        // An object whose directory was removed can be cached again.
        put(object(0), 0).await.unwrap();
        let block = cache.get_block(&object(0), 0, 0, 2 * BLOCK_SIZE, None).await.unwrap();
        assert!(block.is_some());
    }

    #[tokio::test]
    async fn test_block_that_cannot_fit_evicts_nothing() {
        const BLOCK_SIZE: usize = 1024;
        let cache_directory = tempfile::tempdir().unwrap();
        let cache_key = ObjectId::new("key".into(), ETag::for_tests());
        let (cache, _) = cache_with_room_for_blocks(cache_directory.path(), &cache_key, BLOCK_SIZE, 2);
        cache
            .put_block(
                cache_key.clone(),
                0,
                0,
                Bytes::from(vec![0u8; BLOCK_SIZE]).into(),
                4 * BLOCK_SIZE,
            )
            .await
            .unwrap();

        // A block larger than the whole cache fails, and leaves the cached block in place.
        let other_key = ObjectId::new("other".into(), ETag::for_tests());
        let result = cache
            .put_block(
                other_key,
                0,
                0,
                Bytes::from(vec![0u8; 3 * BLOCK_SIZE]).into(),
                3 * BLOCK_SIZE,
            )
            .await;
        assert!(matches!(result, Err(DataCacheError::EvictionFailure)), "got {result:?}");
        let usage = cache.usage.as_ref().unwrap().lock().unwrap();
        assert!(usage.entries.contains_key(&DiskBlockKey::new(&cache_key, 0)));
        assert_eq!(usage.reserved, 0);
    }

    #[test_case(false; "write fails")]
    #[test_case(true; "persist fails")]
    #[tokio::test]
    async fn test_failed_put_releases_its_room(persist_fails: bool) {
        const BLOCK_SIZE: usize = 1024;
        let cache_directory = tempfile::tempdir().unwrap();
        let cache_key = ObjectId::new("key".into(), ETag::for_tests());
        let (cache, _) = cache_with_room_for_blocks(cache_directory.path(), &cache_key, BLOCK_SIZE, 2);

        let block_path = cache.get_path_for_block_key(&DiskBlockKey::new(&cache_key, 0));
        if persist_fails {
            // A non-empty directory at the block's path makes the rename into place fail.
            fs::create_dir_all(block_path.join("occupied")).unwrap();
        } else {
            // A file in place of the block's directory makes writing the block fail.
            let block_dir = block_path.parent().unwrap();
            fs::create_dir_all(block_dir.parent().unwrap()).unwrap();
            fs::write(block_dir, b"not a directory").unwrap();
        }

        let result = cache
            .put_block(
                cache_key.clone(),
                0,
                0,
                Bytes::from(vec![0u8; BLOCK_SIZE]).into(),
                BLOCK_SIZE,
            )
            .await;
        assert!(result.is_err(), "the put should fail");
        let usage = cache.usage.as_ref().unwrap().lock().unwrap();
        assert_eq!(usage.reserved, 0, "a failed put should release its room");
        assert_eq!(usage.size, 0);
    }

    #[test]
    fn data_block_extract_checks() {
        let data_1 = ChecksummedBytes::new("Foo".into());

        let cache_key_1 = ObjectId::new("a".into(), ETag::for_tests());
        let cache_key_2 = ObjectId::new("b".into(), ETag::for_tests());
        let cache_key_3 = ObjectId::new("a".into(), ETag::from_str("badetag").unwrap());

        let block = DiskBlock::new(cache_key_1.clone(), 0, 0, data_1.clone()).expect("should have no checksum err");
        block
            .data(&cache_key_1, 1, 0)
            .expect_err("should fail due to incorrect block index");
        block
            .data(&cache_key_1, 0, 1024)
            .expect_err("should fail due to incorrect block offset");
        block
            .data(&cache_key_2, 0, 0)
            .expect_err("should fail due to incorrect s3 key in cache key");
        block
            .data(&cache_key_3, 0, 0)
            .expect_err("should fail due to incorrect etag in cache key");
        let unpacked_bytes = block
            .data(&cache_key_1, 0, 0)
            .expect("should be OK as all fields match");
        assert_eq!(data_1, unpacked_bytes, "data block should return original bytes");
    }

    #[test]
    fn validate_block_header() {
        let block_idx = 0;
        let block_offset = 0;
        let block_size = 4;
        let etag = ETag::for_tests();
        let s3_key = String::from("s3/key");
        let data_checksum = Crc32c::new(42);
        let mut header = DiskBlockHeader::new(
            block_idx,
            block_offset,
            block_size,
            etag.as_str().to_owned(),
            s3_key.clone(),
            data_checksum,
        );

        let checksum = header
            .validate(&s3_key, etag.as_str(), block_idx, block_offset, block_size)
            .expect("should be OK with valid fields and checksum");
        assert_eq!(data_checksum, checksum);

        // Bad fields
        let err = header
            .validate("hello", etag.as_str(), block_idx, block_offset, block_size)
            .expect_err("should fail with invalid s3_key");
        assert!(matches!(err, DiskBlockAccessError::FieldMismatchError));
        let err = header
            .validate(&s3_key, "bad etag", block_idx, block_offset, block_size)
            .expect_err("should fail with invalid etag");
        assert!(matches!(err, DiskBlockAccessError::FieldMismatchError));
        let err = header
            .validate(&s3_key, etag.as_str(), 5, block_offset, block_size)
            .expect_err("should fail with invalid block idx");
        assert!(matches!(err, DiskBlockAccessError::FieldMismatchError));
        let err = header
            .validate(&s3_key, etag.as_str(), block_idx, 1024, block_size)
            .expect_err("should fail with invalid block offset");
        assert!(matches!(err, DiskBlockAccessError::FieldMismatchError));
        let err = header
            .validate(&s3_key, etag.as_str(), block_idx, block_offset, 42)
            .expect_err("should fail with invalid block length");
        assert!(matches!(err, DiskBlockAccessError::FieldMismatchError));

        // Bad checksum
        header.header_checksum = 23;
        let err = header
            .validate(&s3_key, etag.as_str(), block_idx, block_offset, block_size)
            .expect_err("should fail with invalid checksum");
        assert!(matches!(err, DiskBlockAccessError::ChecksumError));
    }

    #[test_case("key")]
    #[test_case("etag")]
    #[test_case("data")]
    fn read_corrupted_block_should_fail(length_to_corrupt: &str) {
        const MAX_LENGTH: u64 = 1024;

        /// Read the `u64` value at the given offset.
        fn get_u64_at(slice: &[u8], offset: usize) -> u64 {
            u64::from_le_bytes(slice[offset..(offset + 8)].try_into().unwrap())
        }

        /// Replace the `u64` value at `offset` with `new_value`.
        fn replace_u64_at(slice: &mut [u8], offset: usize, new_value: u64) {
            slice[offset..(offset + 8)].copy_from_slice(&new_value.to_le_bytes());
        }

        let original_length = 42;
        let data = ChecksummedBytes::new(vec![0u8; original_length].into());
        let cache_key = ObjectId::new("k".into(), ETag::from_str("e").unwrap());
        let block = DiskBlock::new(cache_key.clone(), 0, 0, data).expect("should have no checksum err");

        let mut buf = Vec::new();
        block.write(&mut buf).unwrap();

        // Determine the offset and expected value for the length field under test.
        // These values depends on the serialization format for `DiskBlock` and `DiskBlockHeader`.
        let (offset, expected) = match length_to_corrupt {
            "key" => (24, cache_key.key().len()),
            "etag" => (32 + cache_key.key().len(), cache_key.etag().as_str().len()),
            "data" => (16, original_length),
            _ => panic!("invalid length: {length_to_corrupt}"),
        };

        assert_eq!(
            get_u64_at(&buf, offset) as usize,
            expected,
            "serialized length should match the expected value (have we changed the serialization format?)"
        );

        // "Corrupt" the serialized value with an invalid length.
        replace_u64_at(&mut buf, offset, u64::MAX);

        let pool = PagedPool::config()
            .with_candidate_sizes([CandidateSize::new(MAX_LENGTH as usize)])
            .with_no_memory_limit()
            .build();
        let err = block_on(DiskBlock::read(&mut Cursor::new(buf), MAX_LENGTH, &pool, None))
            .expect_err("deserialization should fail");
        match length_to_corrupt {
            "key" | "etag" => assert!(matches!(err, DiskBlockReadWriteError::DecodeError(_))),
            "data" => assert!(matches!(err, DiskBlockReadWriteError::InvalidBlockLength(_))),
            _ => panic!("invalid length: {length_to_corrupt}"),
        }
    }

    #[test]
    fn test_concurrent_access() {
        let block_size = 1024 * 1024;
        let cache_directory = tempfile::tempdir().unwrap();
        let pool = PagedPool::config()
            .with_candidate_sizes([CandidateSize::new(block_size)])
            .with_no_memory_limit()
            .build();
        let data_cache = DiskDataCache::new(
            DiskDataCacheConfig {
                cache_directory: cache_directory.path().to_path_buf(),
                block_size: block_size as u64,
                limit: CacheLimit::Unbounded,
            },
            pool,
        );
        let data_cache = Arc::new(data_cache);

        let cache_key = ObjectId::new("foo".to_owned(), ETag::for_tests());
        let block_idx = 0;
        let block_offset = 0;
        let object_size = 10 * block_size;

        let pool = ThreadPool::builder().pool_size(32).create().unwrap();

        // Run concurrent tasks getting the same block (and writing on cache miss)
        let mut handles = Vec::new();
        for _ in 0..100 {
            let data_cache = data_cache.clone();
            let cache_key = cache_key.clone();
            let handle = pool
                .spawn_with_handle(async move {
                    let block = data_cache
                        .get_block(&cache_key, block_idx, block_offset, object_size, None)
                        .await
                        .expect("get_block should not return error");
                    if block.is_none() {
                        let bytes: Bytes = vec![0u8; block_size].into();
                        data_cache
                            .put_block(cache_key, block_idx, block_offset, bytes.into(), object_size)
                            .await
                            .expect("put_block should succeed");
                    }
                })
                .unwrap();
            handles.push(handle);
        }

        block_on(async move {
            for handle in handles {
                handle.await
            }
        });
    }

    #[test]
    fn test_concurrent_puts_stay_within_the_limit() {
        const BLOCK_SIZE: usize = 1024;
        const NUM_THREADS: usize = 16;
        // Every put in progress can reserve room for its block, so that no put fails.
        const MAX_BLOCKS: usize = NUM_THREADS;
        const NUM_PUTS: usize = 4 * MAX_BLOCKS;
        let cache_directory = tempfile::tempdir().unwrap();
        let cache_key = ObjectId::new("key".into(), ETag::for_tests());
        let (cache, block_disk_size) =
            cache_with_room_for_blocks(cache_directory.path(), &cache_key, BLOCK_SIZE, MAX_BLOCKS);
        let max_size = MAX_BLOCKS * block_disk_size;
        let cache = Arc::new(cache);

        let pool = ThreadPool::builder().pool_size(NUM_THREADS).create().unwrap();
        let handles: Vec<_> = (0..NUM_PUTS as u64)
            .map(|block_idx| {
                let cache = cache.clone();
                let cache_key = cache_key.clone();
                pool.spawn_with_handle(async move {
                    cache
                        .put_block(
                            cache_key,
                            block_idx,
                            block_idx * BLOCK_SIZE as u64,
                            Bytes::from(vec![0u8; BLOCK_SIZE]).into(),
                            NUM_PUTS * BLOCK_SIZE,
                        )
                        .await
                        .expect("put_block should succeed");
                    let size = cache.usage.as_ref().unwrap().lock().unwrap().size;
                    assert!(size <= max_size, "the cache holds {size} bytes, more than its limit");
                })
                .unwrap()
            })
            .collect();
        block_on(async move {
            for handle in handles {
                handle.await
            }
        });

        // Puts evict only the room they need, so the cache ends up full.
        let usage = cache.usage.as_ref().unwrap().lock().unwrap();
        assert_eq!(usage.reserved, 0);
        assert_eq!(usage.entries.len(), MAX_BLOCKS);
        assert_eq!(usage.size, max_size);
    }

    /// Puts must not fail when another put evicts the last block of the same object, and so removes
    /// the directory they are about to write to.
    #[test]
    fn test_concurrent_puts_and_evictions_of_the_same_objects() {
        const BLOCK_SIZE: usize = 1024;
        const NUM_THREADS: usize = 16;
        // Every put in progress can reserve room for its block, so that no put fails.
        const MAX_BLOCKS: usize = NUM_THREADS;
        const NUM_OBJECTS: usize = MAX_BLOCKS + 4;
        const NUM_PUTS: usize = 5000;
        let cache_directory = tempfile::tempdir().unwrap();
        let object = |i: usize| ObjectId::new(format!("key{i:03}"), ETag::for_tests());
        let (cache, _) = cache_with_room_for_blocks(cache_directory.path(), &object(0), BLOCK_SIZE, MAX_BLOCKS);
        let cache = Arc::new(cache);

        let pool = ThreadPool::builder().pool_size(NUM_THREADS).create().unwrap();
        let handles: Vec<_> = (0..NUM_PUTS)
            .map(|i| {
                let cache = cache.clone();
                let cache_key = object(i % NUM_OBJECTS);
                pool.spawn_with_handle(async move {
                    cache
                        .put_block(cache_key, 0, 0, Bytes::from(vec![0u8; BLOCK_SIZE]).into(), BLOCK_SIZE)
                        .await
                        .expect("put_block should succeed");
                })
                .unwrap()
            })
            .collect();
        block_on(async move {
            for handle in handles {
                handle.await
            }
        });

        let usage = cache.usage.as_ref().unwrap().lock().unwrap();
        for block_key in usage.entries.keys() {
            assert!(cache.get_path_for_block_key(block_key).exists());
        }
        assert_eq!(object_directories(&cache).len(), usage.entries.len());
    }
}
