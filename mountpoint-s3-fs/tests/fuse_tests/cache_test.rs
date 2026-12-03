use anyhow::{Context, anyhow};
use mountpoint_s3_fs::data_cache::{CacheLimit, DEFAULT_CACHE_MIN_AVAILABLE_RATIO, DiskDataCache, DiskDataCacheConfig};
use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use tracing::{debug, info, warn};

use crate::common::cache::CacheTestWrapper;
use crate::common::fuse::{self, TestSessionConfig};

#[cfg(feature = "s3_tests")]
use {
    crate::common::fuse::s3_session::create_crt_client,
    crate::common::fuse::{MountedSession, create_fuse_session},
    crate::common::s3::{get_sdk_client_auth_for, get_test_metadata_client, get_test_prefix, get_test_s3_path},
    mountpoint_s3_client::S3CrtClient,
    mountpoint_s3_fs::Runtime,
    mountpoint_s3_fs::data_cache::DataCache,
    mountpoint_s3_fs::memory::{CandidateSize, PagedPool},
    mountpoint_s3_fs::object::ObjectId,
    mountpoint_s3_fs::prefetch::Prefetcher,
    mountpoint_s3_fs::s3::S3Path,
    rand::RngExt,
    std::time::Duration,
    test_case::test_case,
};

#[cfg(feature = "s3express_tests")]
use {
    crate::common::s3::{get_express_bucket, get_express_sse_kms_bucket, get_standard_bucket, get_test_kms_key_id},
    mountpoint_s3_client::ObjectClient,
    mountpoint_s3_fs::data_cache::{BlockIndex, ExpressDataCache, ExpressDataCacheConfig, build_prefix, get_s3_key},
};

#[cfg(all(feature = "s3express_tests", feature = "second_account_tests"))]
use crate::common::s3::{get_bucket_owner, get_external_express_bucket, get_test_endpoint_config};

#[cfg(feature = "s3_tests")]
const CACHE_BLOCK_SIZE: u64 = 1024 * 1024;
#[cfg(feature = "s3_tests")]
const CLIENT_PART_SIZE: usize = 8 * 1024 * 1024;

/// A test that checks that an invalid block may not be served from the cache
#[tokio::test]
#[cfg(feature = "s3express_tests")]
async fn express_invalid_block_read() {
    use mountpoint_s3_client::checksums::crc32c;
    use mountpoint_s3_client::types::{PutObjectSingleParams, UploadChecksum};
    use mountpoint_s3_fs::s3::{Bucket, Prefix};

    let bucket = get_standard_bucket();
    let cache_bucket = get_express_bucket();
    let prefix = get_test_prefix("express_invalid_block_read");

    // Mount the bucket
    let pool = PagedPool::config()
        .with_candidate_sizes([
            CandidateSize::new(CACHE_BLOCK_SIZE as usize),
            CandidateSize::new(CLIENT_PART_SIZE),
        ])
        .with_no_memory_limit()
        .build();
    let client = create_crt_client(CLIENT_PART_SIZE, CLIENT_PART_SIZE, Default::default(), pool.clone());
    let cache = CacheTestWrapper::new(ExpressDataCache::new(
        client.clone(),
        ExpressDataCacheConfig::new(&cache_bucket, &bucket),
    ));
    let s3_path = S3Path::new(Bucket::new(bucket.clone()).unwrap(), Prefix::new(&prefix).unwrap());
    let mount = mount_bucket(client.clone(), cache.clone(), pool, s3_path);

    // Put an object to the mounted bucket
    let object_key = "key";
    let full_object_key = format!("{prefix}{object_key}");
    let object_data = "object_data";
    let result = client
        .put_object_single(&bucket, &full_object_key, &Default::default(), object_data)
        .await
        .expect("put object must succeed");
    let object_etag = result.etag.into_inner();

    // Read data twice, expect cache hits and no errors
    let path = mount.path().join(object_key);

    let put_block_count = cache.put_block_count();
    let read = fs::read(&path).expect("read should succeed");
    assert_eq!(read, object_data.as_bytes());
    cache.wait_for_put(Duration::from_secs(10), put_block_count);

    let read = fs::read(&path).expect("read should succeed");
    assert_eq!(read, object_data.as_bytes());

    assert_eq!(cache.get_block_invalid_count(), 0, "no invalid blocks yet");
    assert!(cache.get_block_hit_count() > 0, "reads should result in a cache hit");

    // Corrupt the cache block by replacing it with an object holding no metadata
    let object_id = get_object_id(&prefix, object_key, &object_etag);
    let block_key = get_express_cache_block_key(&bucket, &object_id, 0);
    let corrupted_block = "corrupted_block";
    let checksum = crc32c::checksum(corrupted_block.as_bytes());
    let put_object_params = PutObjectSingleParams::default().checksum(Some(UploadChecksum::Crc32c(checksum)));
    client
        .put_object_single(&cache_bucket, &block_key, &put_object_params, corrupted_block)
        .await
        .expect("put object must succeed");

    // Expect a successful read from the source bucket. We expect cache errors being recorded because of the corrupted block.
    let path = mount.path().join(object_key);
    let read = fs::read(&path).expect("read should succeed");
    assert_eq!(read, object_data.as_bytes());
    assert!(
        cache.get_block_invalid_count() > 0,
        "read should result in cache errors"
    );
}

#[test_case("key", 100, 1024; "simple")]
#[test_case("£", 100, 1024; "non-ascii key")]
#[test_case("key", 1024, 1024; "long key")]
#[test_case("key", 100, 1024 * 1024; "big file")]
#[cfg(feature = "s3express_tests")]
fn express_cache_write_read(key_suffix: &str, key_size: usize, object_size: usize) {
    use mountpoint_s3_fs::s3::{Bucket, Prefix};

    let pool = PagedPool::config()
        .with_candidate_sizes([
            CandidateSize::new(CACHE_BLOCK_SIZE as usize),
            CandidateSize::new(CLIENT_PART_SIZE),
        ])
        .with_no_memory_limit()
        .build();
    let client = create_crt_client(CLIENT_PART_SIZE, CLIENT_PART_SIZE, Default::default(), pool.clone());
    let bucket_name = get_standard_bucket();
    let express_bucket_name = get_express_bucket();
    let cache = ExpressDataCache::new(
        client.clone(),
        ExpressDataCacheConfig::new(&express_bucket_name, &bucket_name),
    );

    let prefix = get_test_prefix("express_cache_write_read");
    let s3_path = S3Path::new(Bucket::new(bucket_name).unwrap(), Prefix::new(&prefix).unwrap());
    cache_write_read_base(client, s3_path, key_suffix, key_size, object_size, cache, pool)
}

#[test_case("key", 100, 1024; "simple")]
#[test_case("£", 100, 1024; "non-ascii key")]
#[test_case("key", 1024, 1024; "long key")]
#[test_case("key", 100, 1024 * 1024; "big file")]
#[cfg(feature = "s3_tests")]
fn disk_cache_write_read(key_suffix: &str, key_size: usize, object_size: usize) {
    let cache_dir = tempfile::tempdir().unwrap();
    let cache_config = DiskDataCacheConfig {
        cache_directory: cache_dir.path().to_path_buf(),
        block_size: CACHE_BLOCK_SIZE,
        limit: Default::default(),
    };
    let pool = PagedPool::config()
        .with_candidate_sizes([
            CandidateSize::new(CACHE_BLOCK_SIZE as usize),
            CandidateSize::new(CLIENT_PART_SIZE),
        ])
        .with_no_memory_limit()
        .build();
    let cache = DiskDataCache::new(cache_config, pool.clone());

    let client = create_crt_client(CLIENT_PART_SIZE, CLIENT_PART_SIZE, Default::default(), pool.clone());

    let s3_path = get_test_s3_path("disk_cache_write_read");
    cache_write_read_base(client, s3_path, key_suffix, key_size, object_size, cache, pool);
}

#[test_case(Some("AES256".to_string()), None, get_express_sse_kms_bucket(); "overriding to AES256")]
#[test_case(Some("aws:kms".to_string()), Some(get_test_kms_key_id()), get_express_sse_kms_bucket(); "enforcing aws:kms with a key")]
#[test_case(Some("aws:kms".to_string()), None, get_express_sse_kms_bucket(); "enforcing aws:kms without a key")]
#[test_case(Some("AES256".to_string()), None, get_express_bucket(); "enforcing AES256")]
#[test_case(None, None, get_express_bucket(); "using the default, AES256")]
#[test_case(None, None, get_express_sse_kms_bucket(); "using the default, aws:kms")]
#[cfg(feature = "s3express_tests")]
fn express_cache_write_read_sse(sse_type: Option<String>, kms_key_id: Option<String>, cache_bucket: String) {
    use mountpoint_s3_fs::ServerSideEncryption;
    use mountpoint_s3_fs::data_cache::ExpressDataCacheConfig;
    use mountpoint_s3_fs::s3::{Bucket, Prefix};

    let pool = PagedPool::config()
        .with_candidate_sizes([
            CandidateSize::new(CACHE_BLOCK_SIZE as usize),
            CandidateSize::new(CLIENT_PART_SIZE),
        ])
        .with_no_memory_limit()
        .build();
    let client = create_crt_client(CLIENT_PART_SIZE, CLIENT_PART_SIZE, Default::default(), pool.clone());
    let bucket_name = get_standard_bucket();
    let config = ExpressDataCacheConfig::new(&cache_bucket, &bucket_name)
        .sse(ServerSideEncryption::new(sse_type.clone(), kms_key_id.clone()));
    let cache = ExpressDataCache::new(client.clone(), config);

    let prefix = get_test_prefix("express_cache_write_read");
    let s3_path = S3Path::new(Bucket::new(bucket_name).unwrap(), Prefix::new(&prefix).unwrap());
    cache_write_read_base(client, s3_path, "key", 100, 1024, cache, pool)
}

#[tokio::test]
#[cfg(feature = "s3express_tests")]
async fn express_cache_read_empty() {
    let pool = PagedPool::config()
        .with_candidate_sizes([
            CandidateSize::new(CACHE_BLOCK_SIZE as usize),
            CandidateSize::new(CLIENT_PART_SIZE),
        ])
        .with_no_memory_limit()
        .build();
    let client = create_crt_client(CLIENT_PART_SIZE, CLIENT_PART_SIZE, Default::default(), pool);
    let bucket_name = get_standard_bucket();
    let express_bucket_name = get_express_bucket();
    let cache = ExpressDataCache::new(client, ExpressDataCacheConfig::new(&express_bucket_name, &bucket_name));

    cache_read_empty(cache, "express_cache_read_empty").await;
}

#[tokio::test]
#[cfg(feature = "s3_tests")]
async fn disk_cache_read_empty() {
    let cache_dir = tempfile::tempdir().unwrap();
    let cache_config = DiskDataCacheConfig {
        cache_directory: cache_dir.path().to_path_buf(),
        block_size: CACHE_BLOCK_SIZE,
        limit: Default::default(),
    };
    let pool = PagedPool::config()
        .with_candidate_sizes([CandidateSize::new(CACHE_BLOCK_SIZE as usize)])
        .with_no_memory_limit()
        .build();
    let cache = DiskDataCache::new(cache_config, pool);

    cache_read_empty(cache, "disk_cache_read_empty").await;
}

#[tokio::test]
#[cfg(feature = "s3express_tests")]
async fn express_cache_verify_fail_non_express() {
    use mountpoint_s3_fs::data_cache::DataCacheError;

    let pool = PagedPool::config()
        .with_candidate_sizes([
            CandidateSize::new(CACHE_BLOCK_SIZE as usize),
            CandidateSize::new(CLIENT_PART_SIZE),
        ])
        .with_no_memory_limit()
        .build();
    let client = create_crt_client(CLIENT_PART_SIZE, CLIENT_PART_SIZE, Default::default(), pool);
    let bucket_name = get_standard_bucket();
    let cache_bucket_name = get_standard_bucket();
    let cache = ExpressDataCache::new(
        client.clone(),
        ExpressDataCacheConfig::new(&cache_bucket_name, &bucket_name),
    );
    let err = cache
        .verify_cache_valid()
        .await
        .expect_err("cannot use standard bucket as shared cache");

    if let DataCacheError::IoFailure(err) = err {
        let body = format!("{err:?}");
        assert!(body.contains("<Code>InvalidStorageClass</Code>"));
    } else {
        panic!("wrong error type");
    }
}

#[tokio::test]
#[cfg(feature = "s3express_tests")]
async fn express_cache_verify_fail_forbidden() {
    use crate::common::creds::get_scoped_down_credentials;
    use mountpoint_s3_client::config::{
        Allocator, CredentialsProvider, CredentialsProviderStaticOptions, S3ClientAuthConfig,
    };
    use mountpoint_s3_fs::{
        data_cache::DataCacheError,
        memory::{CandidateSize, PagedPool},
    };

    let bucket_name = get_standard_bucket();
    let cache_bucket_name = get_express_bucket();

    // No `s3express:CreateSession` in this policy, so we should get a forbidden error.
    let policy = r#"{"Statement": [
        {"Effect": "Allow", "Action": ["s3:GetObject", "s3:PutObject", "s3:DeleteObject", "s3:AbortMultipartUpload"], "Resource": "arn:aws:s3:::__BUCKET__/*"},
        {"Effect": "Allow", "Action": "s3:ListBucket", "Resource": "arn:aws:s3:::__BUCKET__"}
    ]}"#;
    let policy = policy.replace("__BUCKET__", &cache_bucket_name);
    let credentials = get_scoped_down_credentials(policy).await;

    // Build a S3CrtClient that uses a static credentials provider with the creds we just got
    let config = CredentialsProviderStaticOptions {
        access_key_id: credentials.access_key_id(),
        secret_access_key: credentials.secret_access_key(),
        session_token: credentials.session_token(),
    };
    let provider = CredentialsProvider::new_static(&Allocator::default(), config).unwrap();

    let pool = PagedPool::config()
        .with_candidate_sizes([
            CandidateSize::new(CACHE_BLOCK_SIZE as usize),
            CandidateSize::new(CLIENT_PART_SIZE),
        ])
        .with_no_memory_limit()
        .build();
    let client = create_crt_client(
        CLIENT_PART_SIZE,
        CLIENT_PART_SIZE,
        S3ClientAuthConfig::Provider(provider),
        pool,
    );

    let cache = ExpressDataCache::new(
        client.clone(),
        ExpressDataCacheConfig::new(&cache_bucket_name, &bucket_name),
    );
    let err = cache.verify_cache_valid().await.expect_err("cache must be write-able");

    if let DataCacheError::IoFailure(err) = err {
        let body = format!("{err:?}");
        const PATTERN: &str = "Failed to create S3 Express session";
        assert!(
            body.contains(PATTERN),
            "expected pattern {PATTERN:?} to appear in the following body: {body:?}",
        )
    } else {
        panic!("wrong error type");
    }
}

#[allow(clippy::too_many_arguments)]
#[cfg(feature = "s3_tests")]
fn cache_write_read_base<Cache>(
    client: S3CrtClient,
    s3_path: S3Path,
    key_suffix: &str,
    key_size: usize,
    object_size: usize,
    cache: Cache,
    pool: PagedPool,
) where
    Cache: DataCache + Send + Sync + 'static,
{
    // Mount a bucket
    let cache = CacheTestWrapper::new(cache);
    let mount = mount_bucket(client, cache.clone(), pool, s3_path.clone());

    // Write an object, no caching happens yet
    let key = get_random_key(s3_path.prefix.as_str(), key_suffix, key_size);
    let path = mount.path().join(&key);
    let written = random_binary_data(object_size);
    fs::write(&path, &written).expect("write should succeed");
    let put_block_count = cache.put_block_count();
    assert_eq!(put_block_count, 0, "no cache writes should happen yet");

    // First read should be from the source bucket and be cached
    let read = fs::read(&path).expect("read should succeed");
    assert_eq!(read, written);

    // Cache population is async, wait for it to happen
    cache.wait_for_put(Duration::from_secs(10), put_block_count);

    // Second read should be from the cache
    let cache_hits_before_read = cache.get_block_hit_count();
    let read = fs::read(&path).expect("read from the cache should succeed");
    assert_eq!(read, written);
    assert!(
        cache.get_block_hit_count() > cache_hits_before_read,
        "read should result in a cache hit"
    );
}

#[cfg(feature = "s3_tests")]
async fn cache_read_empty<Cache>(cache: Cache, test_name: &str)
where
    Cache: DataCache + Send + Sync + 'static,
{
    let prefix = get_test_prefix(test_name);

    // Try reading a block that hasn't had anything written to it
    let block = cache
        .get_block(&get_object_id(&prefix, "does-not-exist", "etag"), 0, 0, 1000, None)
        .await
        .expect("should not return an error");
    assert!(block.is_none());
}

/// A test that checks that data is not written to the bucket owned by an unexpected account
#[test_case(get_express_bucket(), true, true; "bucket owned by the expected account")]
#[test_case(get_external_express_bucket(), true, false; "bucket owned by another account")]
#[test_case(get_external_express_bucket(), false, false; "bucket owned by another account, not checked")]
#[cfg(all(feature = "s3express_tests", feature = "second_account_tests"))]
#[tokio::test]
async fn express_cache_expected_bucket_owner(cache_bucket: String, owner_checked: bool, owner_matches: bool) {
    use mountpoint_s3_client::config::S3ClientConfig;
    use mountpoint_s3_fs::data_cache::DataCacheError;
    use mountpoint_s3_fs::s3::{Bucket, Prefix};

    let bucket_owner = get_bucket_owner();
    // Configure the client to enforce the bucket owner
    let mut client_config = S3ClientConfig::default()
        .part_size(CLIENT_PART_SIZE)
        .auth_config(crate::common::s3::get_crt_client_auth_config_for(Default::default()))
        .endpoint_config(get_test_endpoint_config())
        .read_backpressure(true)
        .initial_read_window(CLIENT_PART_SIZE);
    if owner_checked {
        client_config = client_config.bucket_owner(&bucket_owner);
    }
    let client = S3CrtClient::new(client_config).unwrap();

    // Create cache and mount a bucket
    let bucket = get_standard_bucket();
    let prefix = get_test_prefix("express_expected_bucket_owner");
    let cache_config = ExpressDataCacheConfig::new(&cache_bucket, &bucket);
    let pool = PagedPool::config()
        .with_candidate_sizes([
            CandidateSize::new(cache_config.block_size as usize),
            CandidateSize::new(CLIENT_PART_SIZE),
        ])
        .with_no_memory_limit()
        .build();
    let cache = ExpressDataCache::new(client.clone(), cache_config);
    let cache_valid = cache.verify_cache_valid().await;
    if owner_checked && !owner_matches {
        match cache_valid {
            Err(DataCacheError::IoFailure(err)) => {
                let body = format!("{err:?}");
                assert!(body.contains("Forbidden"));
            }
            _ => panic!("expected S3RequestError::Forbidden, got: {cache_valid:?}"),
        }
    } else {
        cache_valid.expect("should succeed if not enforcing bucket owner");
    }

    let cache = CacheTestWrapper::new(cache);
    let s3_path = S3Path::new(Bucket::new(bucket).unwrap(), Prefix::new(&prefix).unwrap());
    let mount = mount_bucket(client, cache.clone(), pool, s3_path);

    // Write an object, no caching happens yet
    let key = get_random_key(&prefix, "key", 100);
    let path = mount.path().join(&key);
    let written = random_binary_data(CACHE_BLOCK_SIZE as usize);
    fs::write(&path, &written).expect("write should succeed");

    // First read should be from the source bucket and be cached
    let put_block_count = cache.put_block_count();
    let read = fs::read(&path).expect("read should succeed");
    assert_eq!(read, written);

    // Cache population is async, wait for it to happen
    cache.wait_for_put(Duration::from_secs(10), put_block_count);

    if owner_checked && !owner_matches {
        assert_eq!(cache.put_block_fail_count(), cache.put_block_count());
    } else {
        assert_eq!(cache.put_block_fail_count(), 0);
    }
}

/// Generates random data of the specified size
#[cfg(feature = "s3_tests")]
fn random_binary_data(size_in_bytes: usize) -> Vec<u8> {
    let seed = rand::rng().random();
    let mut rng = SmallRng::seed_from_u64(seed);
    let mut data = vec![0; size_in_bytes];
    rng.fill_bytes(&mut data);
    data
}

/// Creates a random key which has a size of at least `min_size_in_bytes`
/// The `key_prefix` is not included in the return value.
#[cfg(feature = "s3_tests")]
fn get_random_key(key_prefix: &str, key_suffix: &str, min_size_in_bytes: usize) -> String {
    let random_suffix: u64 = rand::rng().random();
    let last_key_part = format!("{key_suffix}{random_suffix}"); // part of the key after all the "/"
    let full_key = format!("{key_prefix}{last_key_part}");
    let full_key_size = full_key.len();
    let padding_size = min_size_in_bytes.saturating_sub(full_key_size);
    let padding = "0".repeat(padding_size);
    format!("{last_key_part}{padding}")
}

#[cfg(feature = "s3_tests")]
fn mount_bucket<Cache>(client: S3CrtClient, cache: Cache, pool: PagedPool, s3_path: S3Path) -> MountedSession
where
    Cache: DataCache + Send + Sync + 'static,
{
    let mount_point = tempfile::tempdir().unwrap();
    let runtime = Runtime::new(client.event_loop_group());
    let prefetcher_builder = Prefetcher::caching_builder(cache, client.clone());
    let metadata_client = get_test_metadata_client(get_sdk_client_auth_for(&Default::default(), None));
    create_fuse_session(
        client,
        metadata_client,
        prefetcher_builder,
        pool,
        runtime,
        s3_path,
        mount_point,
        Default::default(),
    )
}

#[cfg(feature = "s3_tests")]
fn get_object_id(prefix: &str, key: &str, etag: &str) -> ObjectId {
    ObjectId::new(format!("{prefix}{key}"), etag.into())
}

#[cfg(feature = "s3express_tests")]
fn get_express_cache_block_key(bucket: &str, cache_key: &ObjectId, block_idx: BlockIndex) -> String {
    let block_key_prefix = build_prefix(bucket, CACHE_BLOCK_SIZE);
    get_s3_key(&block_key_prefix, cache_key, block_idx)
}

/// Get filesystem statistics for a given path
fn get_filesystem_stats(path: &Path) -> (u64, u64) {
    let stat = nix::sys::statvfs::statvfs(path).expect("Failed to get filesystem stats");
    let block_size = stat.block_size() as u64;
    (
        stat.blocks() as u64 * block_size,
        stat.blocks_available() as u64 * block_size,
    )
}

/// Test that the cache respects the available space limit (default 5% free) during sequential reads.
///
/// An isolated loop device filesystem is used for the cache, ensuring Mountpoint calculates the 95% limit based on the isolated filesystem, not the entire host.
///
/// Note: requires `sudo` for loop device mount/umount operations.
#[tokio::test]
async fn available_space_cache_limit_test_mock() {
    const FILE_SIZE: usize = 4 * 1024 * 1024; // 4 MiB per file
    const NUM_FILES: usize = 50; // 50 files = 200 MiB total data
    const TOLERANCE_RATIO: f64 = 0.02; // 2% tolerance for filesystem metadata overhead
    const LOOP_DEVICE_SIZE_MIB: u64 = 128; // 128 MiB loop device - total data (200 MiB) intentionally exceeds this

    let loop_fs = LoopDeviceFilesystem::new(LOOP_DEVICE_SIZE_MIB).expect("Failed to create loop device filesystem");
    let cache_path = loop_fs.mount_path().to_path_buf();

    let test_session = fuse::mock_server_session::new_with_cache(|block_size, pool| {
        let cache_config = DiskDataCacheConfig {
            cache_directory: cache_path.clone(),
            block_size,
            limit: CacheLimit::AvailableSpace {
                min_ratio: DEFAULT_CACHE_MIN_AVAILABLE_RATIO,
            },
        };
        CacheTestWrapper::new(DiskDataCache::new(cache_config, pool))
    })("available_space_cache_limit_test", TestSessionConfig::default())
    .await;

    // Create test files
    let mut rng = SmallRng::seed_from_u64(0x12345678);
    let mut file_data = vec![0u8; FILE_SIZE];

    for i in 0..NUM_FILES {
        rng.fill_bytes(&mut file_data);
        let key = format!("file-{}.bin", i + 1);
        test_session.client().put_object(&key, &file_data).await.unwrap();
    }

    let (total_space, initial_available) = get_filesystem_stats(&cache_path);
    let mut min_available_space = initial_available;
    let mut has_violation = false;

    // Sequential read pattern - read each file once
    for i in 0..NUM_FILES {
        let key = format!("file-{}.bin", i + 1);
        let path = test_session.mount_path().join(&key);

        let mut file = File::open(&path).unwrap();
        let mut buffer = Vec::new();
        file.read_to_end(&mut buffer).unwrap();

        assert_eq!(buffer.len(), FILE_SIZE, "File {} has incorrect size", key);

        // Check filesystem available space
        let (_, current_available) = get_filesystem_stats(&cache_path);
        min_available_space = min_available_space.min(current_available);

        let available_ratio = current_available as f64 / total_space as f64;
        let used_percent = ((total_space - current_available) as f64 / total_space as f64) * 100.0;

        // Check if we're preserving at least 5% available space of total filesystem with 2% tolerance.
        // This margin is necessary because Mountpoint currently slightly exceeds the limit occasionally.
        let tolerance = (total_space as f64 * TOLERANCE_RATIO) as u64;
        let min_required_available = (total_space as f64 * DEFAULT_CACHE_MIN_AVAILABLE_RATIO) as u64;

        if current_available < min_required_available.saturating_sub(tolerance) {
            has_violation = true;
            let shortage = min_required_available - current_available;
            let shortage_pct = (shortage as f64 / total_space as f64) * 100.0;
            warn!(
                "File {}: Available space {} bytes ({:.1}% used) - BELOW minimum {} bytes (shortage: {} bytes, {:.2}%)",
                i + 1,
                current_available,
                used_percent,
                min_required_available,
                shortage,
                shortage_pct
            );
        } else if (i + 1) % 10 == 0 {
            debug!(
                "File {}: Used space {} bytes, Available {} bytes ({:.1}% used, {:.1}% free)",
                i + 1,
                total_space - current_available,
                current_available,
                used_percent,
                available_ratio * 100.0
            );
        }
    }

    let min_available_space_percent = (min_available_space as f64 / total_space as f64) * 100.0;
    let (_, final_available) = get_filesystem_stats(&cache_path);
    let final_used_percent = ((total_space - final_available) as f64 / total_space as f64) * 100.0;
    info!(
        "Filesystem Total: {} MiB, Initial available: {} MiB, Min available: {} MiB ({:.1}%), Final usage: {:.1}%",
        total_space / (1024 * 1024),
        initial_available / (1024 * 1024),
        min_available_space / (1024 * 1024),
        min_available_space_percent,
        final_used_percent,
    );

    // Assert that eviction actually triggered - the cache should have gotten close to the limit.
    let max_expected_available = (total_space as f64 * (DEFAULT_CACHE_MIN_AVAILABLE_RATIO + TOLERANCE_RATIO)) as u64;
    assert!(
        min_available_space <= max_expected_available,
        "Cache eviction may not have triggered - available space never got close to the limit. \
        Min available: {} bytes ({:.1}%), expected to reach within {:.1}% above the {:.1}% minimum",
        min_available_space,
        min_available_space_percent,
        TOLERANCE_RATIO * 100.0,
        DEFAULT_CACHE_MIN_AVAILABLE_RATIO * 100.0,
    );

    // Assert no violations (with the tolerance)
    assert!(
        !has_violation,
        "Cache violated available space limit. Min available: {} bytes ({:.1}%), Required: {:.1}% (tolerance: {:.1}%)",
        min_available_space,
        min_available_space_percent,
        DEFAULT_CACHE_MIN_AVAILABLE_RATIO * 100.0,
        TOLERANCE_RATIO * 100.0
    );
}

/// Represents an isolated loop device filesystem for cache testing
struct LoopDeviceFilesystem {
    mount_path: PathBuf,
    /// Kept alive to ensure the temp directory is not deleted before `Drop` unmounts the loop device.
    _temp_dir: tempfile::TempDir,
}

impl LoopDeviceFilesystem {
    /// Create a new loop device filesystem with the specified size in MiB
    fn new(size_mib: u64) -> anyhow::Result<Self> {
        let temp_dir = tempfile::tempdir().context("failed to create temporary directory")?;
        let image_path = temp_dir.path().join("cache-device.img");
        let mount_path = temp_dir.path().join("cache-mount");

        fs::create_dir_all(&mount_path).context("failed to create directories for loopback setup")?;

        // Create a sparse file for the loop device
        let file = File::create(&image_path).context("failed to create image file")?;
        file.set_len(size_mib * 1024 * 1024)?;
        drop(file);

        // Create ext4 filesystem on the image
        let output = Command::new("mkfs.ext4")
            .arg("-F")
            .arg(&image_path)
            .output()
            .context("failed to execute mkfs.ext4")?;
        if !output.status.success() {
            return Err(anyhow!("mkfs.ext4 failed: {}", String::from_utf8_lossy(&output.stderr)));
        }

        let output = Command::new("sudo")
            .args(["mount", "-o", "loop"])
            .arg(&image_path)
            .arg(&mount_path)
            .output()
            .context("failed to execute sudo")?;
        if !output.status.success() {
            return Err(anyhow!("mount failed: {}", String::from_utf8_lossy(&output.stderr)));
        }

        // Make the mount point writable
        let output = Command::new("sudo").args(["chmod", "777"]).arg(&mount_path).output()?;
        if !output.status.success() {
            warn!("chmod failed: {}", String::from_utf8_lossy(&output.stderr));
        }

        Ok(Self {
            mount_path,
            _temp_dir: temp_dir,
        })
    }

    /// Get the mount path for the loop device
    fn mount_path(&self) -> &Path {
        &self.mount_path
    }
}

impl Drop for LoopDeviceFilesystem {
    fn drop(&mut self) {
        let _ = Command::new("sudo").arg("umount").arg(&self.mount_path).output();
    }
}
