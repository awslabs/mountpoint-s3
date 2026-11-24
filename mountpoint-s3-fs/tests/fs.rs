//! Manually implemented tests executing the FUSE protocol against [S3Filesystem]

use std::ffi::OsString;
use std::ops::Add;
use std::time::{Duration, SystemTime};

use fuser::{FileHandle, FileType};
use mountpoint_s3_client::ObjectClient;
#[cfg(all(feature = "s3_tests", not(feature = "s3express_tests")))]
use mountpoint_s3_client::PutObjectRequest;
use mountpoint_s3_client::S3CrtClient;
use mountpoint_s3_client::config::S3ClientConfig;
#[cfg(all(feature = "s3_tests", not(feature = "s3express_tests")))]
use mountpoint_s3_client::error_metadata::ClientErrorMetadata;
#[cfg(feature = "s3_tests")]
use mountpoint_s3_fs::fs::error_metadata::MOUNTPOINT_ERROR_LOOKUP_NONEXISTENT;
#[cfg(all(feature = "s3_tests", not(feature = "s3express_tests")))]
use mountpoint_s3_fs::fs::error_metadata::{ErrorMetadata, MOUNTPOINT_ERROR_CLIENT};
use mountpoint_s3_fs::fs::{CacheConfig, INodeNo, OpenFlags, RenameFlags, TimeToLive, ToErrno};
use mountpoint_s3_fs::memory::{CandidateSize, PagedPool};
use mountpoint_s3_fs::s3::{Prefix, S3Personality};
use mountpoint_s3_fs::{S3Filesystem, S3FilesystemConfig};
use nix::unistd::{getgid, getuid};
use rand::rngs::SmallRng;
use rand::{RngExt, SeedableRng};
use test_case::test_case;

mod common;
#[path = "fs/error_mapping.rs"]
mod error_mapping;
#[cfg(all(feature = "s3_tests", not(feature = "s3express_tests")))]
use common::creds::get_scoped_down_credentials;
use common::mock_server::{
    AddObjectRequest, Error, MockServer, MockServerGuard, Occurrence, Operation, RestoreStatus, bucket_for,
};
#[cfg(feature = "s3_tests")]
use common::s3::{
    get_sdk_client_auth_for, get_test_bucket_and_prefix, get_test_endpoint_config, get_test_metadata_client,
};
use common::{DirectoryReply, assert_attr, make_test_filesystem_with_metadata};
#[cfg(all(feature = "s3_tests", not(feature = "s3express_tests")))]
use common::{get_crt_client_auth_config, s3::deny_single_object_access_policy};

/// The smallest part size that S3 accepts for multipart uploads.
const MIN_PART_SIZE: usize = 5 * 1024 * 1024;

/// Returns a configuration for a CRT client of `server` with read backpressure and an initial read
/// window of 256 KiB. The client keeps its default part size, because it doesn't accept parts below
/// 5 MiB.
fn test_crt_client_config(server: &MockServer) -> S3ClientConfig {
    server
        .crt_client_config()
        .read_backpressure(true)
        .initial_read_window(256 * 1024)
}

/// Create a file system on the bucket of a local mock server, with a CRT client that has the
/// settings of [test_crt_client_config]. See [make_mock_server_filesystem_with_client_config] for
/// the server, its bucket and the returned guard.
async fn make_mock_server_filesystem(
    prefix: &Prefix,
    config: S3FilesystemConfig,
) -> MockServerGuard<S3Filesystem<S3CrtClient>> {
    make_mock_server_filesystem_with_client_config(prefix, config, test_crt_client_config).await
}

/// Create a file system on the bucket of a local mock server, under `prefix` and with `config`.
/// The server's bucket follows the personality in `config` ([bucket_for]). The file system uses a
/// CRT client with the configuration that `client_config` returns for the server for data, and the
/// server's SDK metadata client ([MockServer::metadata_client]) for metadata. The returned
/// guard keeps the server running. Tests seed and inspect the bucket through
/// [MockServerGuard::server].
async fn make_mock_server_filesystem_with_client_config(
    prefix: &Prefix,
    config: S3FilesystemConfig,
    client_config: impl FnOnce(&MockServer) -> S3ClientConfig,
) -> MockServerGuard<S3Filesystem<S3CrtClient>> {
    let server = MockServer::config()
        .bucket(bucket_for(config.s3_personality))
        .build()
        .await;
    let client = S3CrtClient::new(client_config(&server)).expect("failed to create the CRT client");
    let pool = PagedPool::config()
        .with_candidate_sizes([CandidateSize::new(client.read_part_size())])
        .with_minimum_memory_limit()
        .build();
    let fs =
        make_test_filesystem_with_metadata(client, server.metadata_client(), pool, server.bucket(), prefix, config);
    server.guard(fs)
}

#[test_case(""; "unprefixed")]
#[test_case("test_prefix/"; "prefixed")]
#[tokio::test]
async fn test_read_dir_root(prefix: &str) {
    let prefix = Prefix::new(prefix).expect("valid prefix");
    let fs = make_mock_server_filesystem(&prefix, Default::default()).await;
    let server = fs.server();

    server
        .add_object(
            &format!("{prefix}file1.txt"),
            AddObjectRequest::new(vec![0xa1; 15]).etag("test_etag_1"),
        )
        .await;
    server
        .add_object(
            &format!("{prefix}file2.txt"),
            AddObjectRequest::new(vec![0xa2; 15]).etag("test_etag_2"),
        )
        .await;
    server
        .add_object(
            &format!("{prefix}file3.txt"),
            AddObjectRequest::new(vec![0xa3; 15]).etag("test_etag_3"),
        )
        .await;

    let uid = getuid().into();
    let gid = getgid().into();
    let dir_perm: u16 = 0o755;
    let file_perm: u16 = 0o644;

    // Listing the root directory doesn't require resolving it first, can just opendir the root inode
    let dir_handle = fs.opendir(INodeNo::ROOT, OpenFlags::empty()).await.unwrap().fh;
    let mut reply = Default::default();
    fs.readdirplus(INodeNo::ROOT, dir_handle, 0, &mut reply).await.unwrap();

    assert_eq!(reply.entries.len(), 2 + 3);

    // TODO `stat` on these needs to work
    assert_eq!(reply.entries[0].name, ".");
    assert_eq!(reply.entries[0].ino, INodeNo::ROOT);
    assert_attr(reply.entries[0].attr, FileType::Directory, 0, uid, gid, dir_perm);
    assert_eq!(reply.entries[1].name, "..");
    assert_eq!(reply.entries[1].ino, INodeNo::ROOT);
    assert_attr(reply.entries[1].attr, FileType::Directory, 0, uid, gid, dir_perm);

    let mut offset = reply.entries[0].offset.max(reply.entries[1].offset);
    for (i, reply) in reply.entries.iter().skip(2).enumerate() {
        let expected: OsString = format!("file{}.txt", i + 1).into();
        assert_eq!(reply.name, expected);
        assert_eq!(reply.attr.kind, FileType::RegularFile);
        assert!(reply.ino > INodeNo::ROOT);

        let attr = fs.getattr(reply.ino).await.unwrap();
        assert_eq!(attr.attr.ino, reply.ino);
        assert_attr(attr.attr, FileType::RegularFile, 15, uid, gid, file_perm);

        let fh = fs.open(reply.ino, OpenFlags::empty(), 0).await.unwrap().fh;
        let bytes_read = fs
            .read(reply.ino, fh, 0, 4096, 0, None)
            .await
            .expect("fs read should succeed");
        assert_eq!(&bytes_read[..], &[0xa0 + (i as u8 + 1); 15]);
        fs.release(reply.ino, fh, 0, None, true).await.unwrap();

        offset = offset.max(reply.offset);
    }

    assert!(offset > 0);

    let mut reply = Default::default();
    fs.readdir(INodeNo::ROOT, dir_handle, offset, &mut reply).await.unwrap();
    assert_eq!(reply.entries.len(), 0);

    fs.releasedir(INodeNo::ROOT, dir_handle, 0).await.unwrap();
}

#[test_case(""; "unprefixed")]
#[test_case("test_prefix/"; "prefixed")]
#[tokio::test]
async fn test_read_dir_nested(prefix: &str) {
    let prefix = Prefix::new(prefix).expect("valid prefix");
    let fs = make_mock_server_filesystem(&prefix, Default::default()).await;
    let server = fs.server();

    server
        .add_object(
            &format!("{prefix}dir1/file1.txt"),
            AddObjectRequest::new(vec![0xa1; 15]).etag("test_etag_1"),
        )
        .await;
    server
        .add_object(
            &format!("{prefix}dir1/file2.txt"),
            AddObjectRequest::new(vec![0xa2; 15]).etag("test_etag_2"),
        )
        .await;
    server
        .add_object(
            &format!("{prefix}dir2/file3.txt"),
            AddObjectRequest::new(vec![0xa3; 15]).etag("test_etag_3"),
        )
        .await;

    let uid = getuid().into();
    let gid = getgid().into();
    let dir_perm: u16 = 0o755;
    let file_perm: u16 = 0o644;

    let entry = fs.lookup(INodeNo::ROOT, "dir1".as_ref()).await.unwrap();
    assert_eq!(entry.attr.kind, FileType::Directory);
    let dir_ino = entry.attr.ino;

    let dir_handle = fs.opendir(dir_ino, OpenFlags::empty()).await.unwrap().fh;
    let mut reply = Default::default();
    fs.readdirplus(dir_ino, dir_handle, 0, &mut reply).await.unwrap();

    assert_eq!(reply.entries.len(), 2 + 2);

    assert_eq!(reply.entries[0].name, ".");
    assert_eq!(reply.entries[0].ino, dir_ino);
    assert_attr(reply.entries[0].attr, FileType::Directory, 0, uid, gid, dir_perm);
    assert_eq!(reply.entries[1].name, "..");
    assert_eq!(reply.entries[1].ino, INodeNo::ROOT);
    assert_attr(reply.entries[1].attr, FileType::Directory, 0, uid, gid, dir_perm);

    let mut offset = reply.entries[0].offset.max(reply.entries[1].offset);
    for (i, reply) in reply.entries.iter().skip(2).enumerate() {
        let expected: OsString = format!("file{}.txt", i + 1).into();
        assert_eq!(reply.name, expected);
        assert_eq!(reply.attr.kind, FileType::RegularFile);
        assert!(reply.ino > INodeNo::ROOT);

        let attr = fs.getattr(reply.ino).await.unwrap();
        assert_eq!(attr.attr.ino, reply.ino);
        assert_attr(attr.attr, FileType::RegularFile, 15, uid, gid, file_perm);

        let fh = fs.open(reply.ino, OpenFlags::empty(), 0).await.unwrap().fh;
        let bytes_read = fs
            .read(reply.ino, fh, 0, 4096, 0, None)
            .await
            .expect("fs read should succeed");
        assert_eq!(&bytes_read[..], &[0xa0 + (i as u8 + 1); 15]);
        fs.release(reply.ino, fh, 0, None, true).await.unwrap();

        offset = offset.max(reply.offset);
    }

    assert!(offset > 0);

    let mut reply = Default::default();
    fs.readdir(dir_ino, dir_handle, offset, &mut reply).await.unwrap();
    assert_eq!(reply.entries.len(), 0);

    fs.releasedir(dir_ino, dir_handle, 0).await.unwrap();
}

#[tokio::test]
async fn test_lookup_negative_cached() {
    let fs_config = S3FilesystemConfig {
        cache_config: CacheConfig::new(TimeToLive::Duration(Duration::from_secs(600))),
        ..Default::default()
    };
    let fs = make_mock_server_filesystem(&Default::default(), fs_config).await;
    let server = fs.server();

    let head_counter = server.new_counter(Operation::HeadObject);
    let list_counter = server.new_counter(Operation::ListObjectsV2);

    let _ = fs
        .lookup(INodeNo::ROOT, "file1.txt".as_ref())
        .await
        .expect_err("should fail as no object exists");
    assert_eq!(head_counter.count(), 1);
    assert_eq!(list_counter.count(), 1);

    // Check negative caching
    let _ = fs
        .lookup(INodeNo::ROOT, "file1.txt".as_ref())
        .await
        .expect_err("should fail as no object exists");
    assert_eq!(head_counter.count(), 1);
    assert_eq!(list_counter.count(), 1);

    server
        .add_object("file1.txt", AddObjectRequest::new(vec![0xa1; 15]).etag("test_etag"))
        .await;

    let _ = fs
        .lookup(INodeNo::ROOT, "file1.txt".as_ref())
        .await
        .expect_err("should fail as mountpoint should use negative cache");
    assert_eq!(head_counter.count(), 1);
    assert_eq!(list_counter.count(), 1);

    // Use readdirplus to discover the new file
    {
        let dir_handle = fs.opendir(INodeNo::ROOT, OpenFlags::empty()).await.unwrap().fh;
        let mut reply = Default::default();
        fs.readdirplus(INodeNo::ROOT, dir_handle, 0, &mut reply).await.unwrap();

        assert_eq!(reply.entries.len(), 2 + 1);

        let mut entries = reply.entries.iter();
        let _ = entries.next().expect("should have current directory");
        let _ = entries.next().expect("should have parent directory");

        let entry = entries.next().expect("should have file1.txt in entries");
        let expected = OsString::from("file1.txt");
        assert_eq!(entry.name, expected);
        assert_eq!(entry.attr.kind, FileType::RegularFile);
    }
    assert_eq!(head_counter.count(), 1);
    assert_eq!(list_counter.count(), 2);

    let _ = fs
        .lookup(INodeNo::ROOT, "file1.txt".as_ref())
        .await
        .expect("should succeed as object is cached and exists");
    assert_eq!(head_counter.count(), 1);
    assert_eq!(list_counter.count(), 2);
}

#[tokio::test]
async fn test_lookup_then_open_cached() {
    let fs_config = S3FilesystemConfig {
        cache_config: CacheConfig::new(TimeToLive::Duration(Duration::from_secs(600))),
        ..Default::default()
    };
    let fs = make_mock_server_filesystem(&Default::default(), fs_config).await;
    let server = fs.server();

    server
        .add_object("file1.txt", AddObjectRequest::new(vec![0xa1; 15]).etag("test_etag"))
        .await;

    let head_counter = server.new_counter(Operation::HeadObject);
    let list_counter = server.new_counter(Operation::ListObjectsV2);

    let entry = fs.lookup(INodeNo::ROOT, "file1.txt".as_ref()).await.unwrap();
    let ino = entry.attr.ino;
    assert_eq!(head_counter.count(), 1);
    assert_eq!(list_counter.count(), 1);

    let fh = fs.open(ino, OpenFlags::empty(), 0).await.unwrap().fh;
    fs.release(ino, fh, 0, None, true).await.unwrap();
    assert_eq!(head_counter.count(), 1);
    assert_eq!(list_counter.count(), 1);

    let fh = fs.open(entry.attr.ino, OpenFlags::empty(), 0).await.unwrap().fh;
    fs.release(ino, fh, 0, None, true).await.unwrap();
    assert_eq!(head_counter.count(), 1);
    assert_eq!(list_counter.count(), 1);
}

#[tokio::test]
async fn test_lookup_then_open_no_cache() {
    let fs_config = S3FilesystemConfig {
        cache_config: CacheConfig::new(TimeToLive::Minimal),
        ..Default::default()
    };
    let fs = make_mock_server_filesystem(&Default::default(), fs_config).await;
    let server = fs.server();

    server
        .add_object("file1.txt", AddObjectRequest::new(vec![0xa1; 15]).etag("test_etag"))
        .await;

    let head_counter = server.new_counter(Operation::HeadObject);
    let list_counter = server.new_counter(Operation::ListObjectsV2);

    let entry = fs.lookup(INodeNo::ROOT, "file1.txt".as_ref()).await.unwrap();
    let ino = entry.attr.ino;
    assert_eq!(head_counter.count(), 1);
    assert_eq!(list_counter.count(), 1);

    let fh = fs.open(ino, OpenFlags::empty(), 0).await.unwrap().fh;
    fs.release(ino, fh, 0, None, true).await.unwrap();
    assert_eq!(head_counter.count(), 2);
    assert_eq!(list_counter.count(), 2);

    let fh = fs.open(entry.attr.ino, OpenFlags::empty(), 0).await.unwrap().fh;
    fs.release(ino, fh, 0, None, true).await.unwrap();
    assert_eq!(head_counter.count(), 3);
    assert_eq!(list_counter.count(), 3);
}

#[tokio::test]
async fn test_readdir_then_open_cached() {
    let fs_config = S3FilesystemConfig {
        cache_config: CacheConfig::new(TimeToLive::Duration(Duration::from_secs(600))),
        ..Default::default()
    };
    let fs = make_mock_server_filesystem(&Default::default(), fs_config).await;
    let server = fs.server();

    server
        .add_object("file1.txt", AddObjectRequest::new(vec![0xa1; 15]).etag("test_etag"))
        .await;

    // Repeat to check readdir is not currently served from cache
    for _ in 0..2 {
        let head_counter = server.new_counter(Operation::HeadObject);
        let list_counter = server.new_counter(Operation::ListObjectsV2);

        let dir_ino = INodeNo::ROOT;
        let dir_handle = fs.opendir(dir_ino, OpenFlags::empty()).await.unwrap().fh;
        let mut reply = Default::default();
        fs.readdirplus(dir_ino, dir_handle, 0, &mut reply).await.unwrap();

        assert_eq!(reply.entries.len(), 2 + 1);

        let mut entries = reply.entries.iter();
        let _ = entries.next().expect("should have current directory");
        let _ = entries.next().expect("should have parent directory");

        let entry = entries.next().expect("should have file1.txt in entries");
        let expected = OsString::from("file1.txt");
        assert_eq!(entry.name, expected);
        assert_eq!(entry.attr.kind, FileType::RegularFile);

        assert_eq!(head_counter.count(), 0);
        assert_eq!(list_counter.count(), 1);

        let fh = fs.open(entry.ino, OpenFlags::empty(), 0).await.unwrap().fh;

        assert_eq!(head_counter.count(), 0);
        assert_eq!(list_counter.count(), 1);
        fs.release(entry.ino, fh, 0, None, true).await.unwrap();
        fs.releasedir(dir_ino, dir_handle, 0).await.unwrap();

        assert_eq!(head_counter.count(), 0);
        assert_eq!(list_counter.count(), 1);
    }
}

#[tokio::test]
async fn test_unlink_cached() {
    let fs_config = S3FilesystemConfig {
        cache_config: CacheConfig::new(TimeToLive::Duration(Duration::from_secs(600))),
        allow_delete: true,
        ..Default::default()
    };
    let fs = make_mock_server_filesystem(&Default::default(), fs_config).await;
    let server = fs.server();

    server
        .add_object("file1.txt", AddObjectRequest::new(vec![0xa1; 15]).etag("test_etag"))
        .await;

    let parent_ino = INodeNo::ROOT;
    let head_counter = server.new_counter(Operation::HeadObject);
    let list_counter = server.new_counter(Operation::ListObjectsV2);

    let _entry = fs
        .lookup(parent_ino, "file1.txt".as_ref())
        .await
        .expect("should find file as object exists");
    assert_eq!(head_counter.count(), 1);
    assert_eq!(list_counter.count(), 1);

    server.remove_object("file1.txt").await;
    let _entry = fs
        .lookup(parent_ino, "file1.txt".as_ref())
        .await
        .expect("lookup should still see obj");
    assert_eq!(head_counter.count(), 1);
    assert_eq!(list_counter.count(), 1);

    fs.unlink(parent_ino, "file1.txt".as_ref())
        .await
        .expect("unlink should unlink cached object");
    assert_eq!(head_counter.count(), 1);
    assert_eq!(list_counter.count(), 1);

    let _entry = fs
        .lookup(parent_ino, "file1.txt".as_ref())
        .await
        .expect_err("cached entry should now be gone");
    assert_eq!(head_counter.count(), 2);
    assert_eq!(list_counter.count(), 2);
}

#[tokio::test]
async fn test_mknod_cached() {
    let fs_config = S3FilesystemConfig {
        cache_config: CacheConfig::new(TimeToLive::Duration(Duration::from_secs(600))),
        ..Default::default()
    };
    let fs = make_mock_server_filesystem(&Default::default(), fs_config).await;
    let server = fs.server();

    let parent = INodeNo::ROOT;
    let head_counter = server.new_counter(Operation::HeadObject);
    let list_counter = server.new_counter(Operation::ListObjectsV2);

    server
        .add_object("file1.txt", AddObjectRequest::new(vec![0xa1; 15]).etag("test_etag"))
        .await;

    let mode = libc::S_IFREG | libc::S_IRWXU; // regular file + 0700 permissions
    let err_no = fs
        .mknod(parent, "file1.txt".as_ref(), mode, 0, 0)
        .await
        .expect_err("file already exists")
        .to_errno();
    assert_eq!(i32::from(err_no), libc::EEXIST, "expected EEXIST but got {err_no:?}");
    assert_eq!(head_counter.count(), 1);
    assert_eq!(list_counter.count(), 1);

    server.remove_object("file1.txt").await;

    let err_no = fs
        .mknod(parent, "file1.txt".as_ref(), mode, 0, 0)
        .await
        .expect_err("should fail as directory entry still cached")
        .to_errno();
    assert_eq!(i32::from(err_no), libc::EEXIST, "expected EEXIST but got {err_no:?}");
    assert_eq!(head_counter.count(), 1);
    assert_eq!(list_counter.count(), 1);
}

#[test_case(1024 * 1024; "small")]
#[test_case(50 * 1024 * 1024; "large")]
#[tokio::test]
async fn test_random_read(object_size: usize) {
    let fs = make_mock_server_filesystem(&Default::default(), Default::default()).await;
    let server = fs.server();

    let mut rng = SmallRng::seed_from_u64(0x12345678 + object_size as u64);
    let mut expected = vec![0; object_size];
    rng.fill(&mut expected[..]);
    server
        .add_object("file", AddObjectRequest::new(expected.clone()).etag("test_etag"))
        .await;

    // Find the object
    let dir_handle = fs.opendir(INodeNo::ROOT, OpenFlags::empty()).await.unwrap().fh;
    let mut reply = Default::default();
    fs.readdirplus(INodeNo::ROOT, dir_handle, 0, &mut reply).await.unwrap();

    assert_eq!(reply.entries.len(), 2 + 1);

    assert_eq!(reply.entries[2].name, "file");
    let ino = reply.entries[2].ino;

    let fh = fs.open(ino, OpenFlags::empty(), 0).await.unwrap().fh;

    let mut rng = SmallRng::seed_from_u64(0x12345678);
    for _ in 0..10 {
        let offset = rng.random_range(0..object_size);
        // TODO do we need to bound it? should work anyway, just partial read, right?
        let length = rng.random_range(0..(object_size - offset).min(1024 * 1024)) + 1;
        let bytes_read = fs
            .read(ino, fh, offset as u64, length as u32, 0, None)
            .await
            .expect("fs read should succeed");
        assert_eq!(bytes_read.len(), length);
        assert_eq!(&bytes_read[..], &expected[offset..offset + length]);
    }

    fs.release(ino, fh, 0, None, true).await.unwrap();
    fs.releasedir(INodeNo::ROOT, dir_handle, 0).await.unwrap();
}

#[test_case(""; "unprefixed")]
#[test_case("test_prefix/"; "prefixed")]
#[tokio::test]
async fn test_implicit_directory_shadow(prefix: &str) {
    let prefix = Prefix::new(prefix).expect("valid prefix");
    let fs = make_mock_server_filesystem(&prefix, Default::default()).await;
    let server = fs.server();

    // Make an object that matches a directory name. We want this object to be shadowed by the
    // directory.
    server
        .add_object(
            &format!("{prefix}dir1/"),
            AddObjectRequest::new(vec![0xa1; 15]).etag("test_etag_1"),
        )
        .await;
    server
        .add_object(
            &format!("{prefix}dir1/file2.txt"),
            AddObjectRequest::new(vec![0xa2; 15]).etag("test_etag_2"),
        )
        .await;

    let entry = fs.lookup(INodeNo::ROOT, "dir1".as_ref()).await.unwrap();
    assert_eq!(entry.attr.kind, FileType::Directory);
    let dir_ino = entry.attr.ino;

    let dir_handle = fs.opendir(dir_ino, OpenFlags::empty()).await.unwrap().fh;
    let mut reply = Default::default();
    fs.readdirplus(dir_ino, dir_handle, 0, &mut reply).await.unwrap();

    assert_eq!(reply.entries.len(), 2 + 1);

    assert_eq!(reply.entries[0].name, ".");
    assert_eq!(reply.entries[0].ino, dir_ino);
    assert_eq!(reply.entries[1].name, "..");
    assert_eq!(reply.entries[1].ino, INodeNo::ROOT);

    assert_eq!(reply.entries[2].name, "file2.txt");
    assert_eq!(reply.entries[2].attr.kind, FileType::RegularFile);

    let fh = fs.open(reply.entries[2].ino, OpenFlags::empty(), 0).await.unwrap().fh;
    let bytes_read = fs
        .read(reply.entries[2].ino, fh, 0, 4096, 0, None)
        .await
        .expect("fs read should succeed");
    assert_eq!(&bytes_read[..], &[0xa2; 15]);
    fs.release(reply.entries[2].ino, fh, 0, None, true).await.unwrap();

    // Explicitly looking up the shadowed file should fail
    let entry = fs.lookup(INodeNo::ROOT, "dir1/".as_ref()).await;
    assert!(matches!(entry, Err(e) if i32::from(e.to_errno()) == libc::EINVAL));

    // TODO test removing the directory, removing the file

    fs.releasedir(dir_ino, dir_handle, 0).await.unwrap();
}

#[test_case(1024; "small")]
#[test_case(50 * 1024; "large")]
#[tokio::test]
async fn test_sequential_write(write_size: usize) {
    const OBJECT_SIZE: usize = 50 * 1024;

    let fs = make_mock_server_filesystem(&Default::default(), Default::default()).await;
    let server = fs.server();

    let mut rng = SmallRng::seed_from_u64(0x12345678 + OBJECT_SIZE as u64);
    let mut body = vec![0u8; OBJECT_SIZE];
    rng.fill(&mut body[..]);

    server
        .add_object(
            "dir1/file1.bin",
            AddObjectRequest::new(vec![0xa1; 15]).etag("test_etag"),
        )
        .await;

    // Find the dir1 directory
    let entry = fs.lookup(INodeNo::ROOT, "dir1".as_ref()).await.unwrap();
    assert_eq!(entry.attr.kind, FileType::Directory);
    let dir_ino = entry.attr.ino;

    // Write the object into that directory
    let mode = libc::S_IFREG | libc::S_IRWXU; // regular file + 0700 permissions
    let dentry = fs.mknod(dir_ino, "file2.bin".as_ref(), mode, 0, 0).await.unwrap();
    assert_eq!(dentry.attr.size, 0);
    let file_ino = dentry.attr.ino;

    let fh = fs.open(file_ino, OpenFlags::O_WRONLY, 0).await.unwrap().fh;

    let mut offset = 0;
    for data in body.chunks(write_size) {
        let written = fs
            .write(file_ino, fh, offset, data, fuser::WriteFlags::empty(), 0, None)
            .await
            .unwrap();
        assert_eq!(written as usize, data.len());
        offset += written as u64;
    }

    fs.release(file_ino, fh, 0, None, false).await.unwrap();

    // Check that the object made it to S3 as we expected
    let actual = server.object_content("dir1/file2.bin").await.unwrap();
    assert_eq!(&actual[..], &body[..]);

    // And now check that we can read it out of the file system too. We need to emulate the kernel's
    // handling of ESTALE, which will retry after re-looking-up.
    let stat = match fs.getattr(file_ino).await {
        Ok(stat) => stat,
        Err(e) if i32::from(e.to_errno()) == libc::ESTALE => {
            let entry = fs.lookup(dir_ino, "file2.bin".as_ref()).await.unwrap();
            assert_ne!(entry.attr.ino, file_ino);
            fs.getattr(entry.attr.ino).await.unwrap()
        }
        Err(e) => panic!("unexpected getattr failure: {e:?}"),
    };
    assert_eq!(stat.attr.size, body.len() as u64);

    let dentry = fs.lookup(dir_ino, "file2.bin".as_ref()).await.unwrap();
    let size = dentry.attr.size as usize;
    assert_eq!(size, body.len());
    let file_ino = dentry.attr.ino;

    // First let's check that we can't write it again
    let result = fs
        .open(file_ino, OpenFlags::O_WRONLY, 0)
        .await
        .expect_err("file should not be overwritable")
        .to_errno();
    assert_eq!(i32::from(result), libc::EPERM);

    // But read-only should work
    let fh = fs.open(file_ino, OpenFlags::empty(), 0).await.unwrap().fh;

    let mut offset = 0;
    while offset < size {
        let length = 1024.min(size - offset);
        let bytes_read = fs
            .read(file_ino, fh, offset as u64, length as u32, 0, None)
            .await
            .expect("fs read should succeed");
        assert_eq!(bytes_read.len(), length);
        assert_eq!(&bytes_read[..], &body[offset..offset + length]);
        offset += length;
    }

    fs.release(file_ino, fh, 0, None, true).await.unwrap();
}

#[test_case(-27; "earlier offset")]
#[test_case(28; "later offset")]
#[tokio::test]
async fn test_unordered_write_fails(offset: i64) {
    let fs = make_mock_server_filesystem(&Default::default(), Default::default()).await;

    let mode = libc::S_IFREG | libc::S_IRWXU; // regular file + 0700 permissions
    let dentry = fs.mknod(INodeNo::ROOT, "file2.bin".as_ref(), mode, 0, 0).await.unwrap();
    assert_eq!(dentry.attr.size, 0);
    let file_ino = dentry.attr.ino;

    let fh = fs.open(file_ino, OpenFlags::O_WRONLY, 0).await.unwrap().fh;

    let slice = &[0xaa; 27];
    let written = fs
        .write(file_ino, fh, 0, slice, fuser::WriteFlags::empty(), 0, None)
        .await
        .unwrap();
    assert_eq!(written, 27);

    let err = fs
        .write(
            file_ino,
            fh,
            u64::from(written).checked_add_signed(offset).unwrap(),
            slice,
            fuser::WriteFlags::empty(),
            0,
            None,
        )
        .await
        .expect_err("writes to out-of-order offsets should fail")
        .to_errno();
    assert_eq!(i32::from(err), libc::EINVAL);

    let err = fs
        .write(file_ino, fh, written as u64, slice, fuser::WriteFlags::empty(), 0, None)
        .await
        .expect_err("any write after an error should fail")
        .to_errno();
    assert_eq!(i32::from(err), libc::EINVAL);
}

#[test_case(OpenFlags::O_SYNC; "O_SYNC")]
#[test_case(OpenFlags::O_DSYNC; "O_DSYNC")]
#[tokio::test]
async fn test_sync_flags_fail(flag: OpenFlags) {
    let fs = make_mock_server_filesystem(&Default::default(), Default::default()).await;

    let mode = libc::S_IFREG | libc::S_IRWXU; // regular file + 0700 permissions
    let dentry = fs.mknod(INodeNo::ROOT, "file2.bin".as_ref(), mode, 0, 0).await.unwrap();
    let file_ino = dentry.attr.ino;

    let err = fs
        .open(file_ino, flag, 0)
        .await
        .expect_err("open should fail due to use of O_SYNC/O_DSYNC flag")
        .to_errno();
    assert_eq!(i32::from(err), libc::EINVAL);
}

#[tokio::test]
async fn test_duplicate_write_fails() {
    let fs = make_mock_server_filesystem(&Default::default(), Default::default()).await;

    let mode = libc::S_IFREG | libc::S_IRWXU; // regular file + 0700 permissions
    let dentry = fs.mknod(INodeNo::ROOT, "file2.bin".as_ref(), mode, 0, 0).await.unwrap();
    assert_eq!(dentry.attr.size, 0);
    let file_ino = dentry.attr.ino;

    let _opened = fs.open(file_ino, OpenFlags::O_WRONLY, 0).await.unwrap();

    let err = fs
        .open(file_ino, OpenFlags::O_WRONLY, 0)
        .await
        .expect_err("should not be able to write twice")
        .to_errno();
    assert_eq!(i32::from(err), libc::EPERM);
}

#[tokio::test]
async fn test_upload_aborted_on_write_failure() {
    const FILE_NAME: &str = "foo.bin";
    const WRITE_SIZE: usize = 1024 * 1024;

    // The server accepts the first part of the upload and rejects the following ones.
    let fs = make_test_filesystem_with_failing_upload(FILE_NAME, MIN_PART_SIZE, 1).await;
    let server = fs.server();

    let mode = libc::S_IFREG | libc::S_IRWXU; // regular file + 0700 permissions
    let dentry = fs.mknod(INodeNo::ROOT, FILE_NAME.as_ref(), mode, 0, 0).await.unwrap();
    assert_eq!(dentry.attr.size, 0);
    let file_ino = dentry.attr.ino;

    let fh = fs.open(file_ino, OpenFlags::O_WRONLY, 0).await.unwrap().fh;

    let data = vec![0xaa; WRITE_SIZE];
    let mut offset = fs
        .write(file_ino, fh, 0, &data, fuser::WriteFlags::empty(), 0, None)
        .await
        .expect("first write should succeed") as usize;
    assert!(server.is_upload_in_progress(FILE_NAME).await);

    let write_error = loop {
        match fs
            .write(file_ino, fh, offset as u64, &data, fuser::WriteFlags::empty(), 0, None)
            .await
        {
            Ok(written) => {
                offset += written as usize;
                // A fallback that bounds the loop if no write fails.
                assert!(offset < 10 * MIN_PART_SIZE, "no write failed after {offset} bytes");
                // Once the client has sent the second part, slow down the writes until one of them
                // reports the failure of that part.
                if offset > 2 * MIN_PART_SIZE {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            }
            Err(err) => break err.to_errno(),
        }
    };
    assert_eq!(i32::from(write_error), libc::EIO);

    let err = fs
        .write(file_ino, fh, 0, &data, fuser::WriteFlags::empty(), 0, None)
        .await
        .expect_err("subsequent writes should fail")
        .to_errno();
    assert_eq!(i32::from(err), libc::EIO);

    // The client aborts the failed upload in the background.
    server.wait_for_no_upload_in_progress(FILE_NAME).await;
    assert!(!server.contains_key(FILE_NAME).await);

    let err = fs
        .fsync(file_ino, fh, true)
        .await
        .expect_err("subsequent fsync should fail")
        .to_errno();
    assert_eq!(i32::from(err), libc::EIO);

    fs.release(file_ino, fh, 0, None, true)
        .await
        .expect("release succeeds (no op)");
}

/// Create a file system whose CRT client uploads parts of `part_size`. The server rejects the
/// UploadPart requests for `key` after the first `accepted_parts`, with an error that the client
/// doesn't retry. See [make_mock_server_filesystem_with_client_config] for the server and the
/// returned guard.
async fn make_test_filesystem_with_failing_upload(
    key: &str,
    part_size: usize,
    accepted_parts: u32,
) -> MockServerGuard<S3Filesystem<S3CrtClient>> {
    let fs = make_mock_server_filesystem_with_client_config(&Default::default(), Default::default(), |server| {
        test_crt_client_config(server).part_size(part_size)
    })
    .await;
    fs.server().inject_error(
        Operation::UploadPart,
        Some(key),
        Error::AccessDenied,
        accepted_parts,
        Occurrence::Always,
    );
    fs
}

#[tokio::test]
async fn test_upload_aborted_on_fsync_failure() {
    const FILE_NAME: &str = "foo.bin";

    let fs = make_test_filesystem_with_failing_upload(FILE_NAME, MIN_PART_SIZE, 0).await;
    let server = fs.server();

    let mode = libc::S_IFREG | libc::S_IRWXU; // regular file + 0700 permissions
    let dentry = fs.mknod(INodeNo::ROOT, FILE_NAME.as_ref(), mode, 0, 0).await.unwrap();
    assert_eq!(dentry.attr.size, 0);
    let file_ino = dentry.attr.ino;

    let fh = fs.open(file_ino, OpenFlags::O_WRONLY, 0).await.unwrap().fh;

    _ = fs
        .write(file_ino, fh, 0, &[0xaa; 27], fuser::WriteFlags::empty(), 0, None)
        .await
        .expect("first write should succeed");

    assert!(server.is_upload_in_progress(FILE_NAME).await);

    let err = fs
        .fsync(file_ino, fh, true)
        .await
        .expect_err("subsequent fsync should fail")
        .to_errno();
    assert_eq!(i32::from(err), libc::EIO);

    // The client aborts the failed upload in the background.
    server.wait_for_no_upload_in_progress(FILE_NAME).await;
    assert!(!server.contains_key(FILE_NAME).await);

    fs.release(file_ino, fh, 0, None, true)
        .await
        .expect("release succeeds (no op)");
}

#[tokio::test]
async fn test_upload_aborted_on_release_failure() {
    const FILE_NAME: &str = "foo.bin";

    let fs = make_test_filesystem_with_failing_upload(FILE_NAME, MIN_PART_SIZE, 0).await;
    let server = fs.server();

    let mode = libc::S_IFREG | libc::S_IRWXU; // regular file + 0700 permissions
    let dentry = fs.mknod(INodeNo::ROOT, FILE_NAME.as_ref(), mode, 0, 0).await.unwrap();
    assert_eq!(dentry.attr.size, 0);
    let file_ino = dentry.attr.ino;

    let fh = fs.open(file_ino, OpenFlags::O_WRONLY, 0).await.unwrap().fh;

    _ = fs
        .write(file_ino, fh, 0, &[0xaa; 27], fuser::WriteFlags::empty(), 0, None)
        .await
        .expect("first write should succeed");

    assert!(server.is_upload_in_progress(FILE_NAME).await);

    let err = fs
        .release(file_ino, fh, 0, None, true)
        .await
        .expect_err("subsequent release should fail")
        .to_errno();
    assert_eq!(i32::from(err), libc::EIO);

    // The client aborts the failed upload in the background.
    server.wait_for_no_upload_in_progress(FILE_NAME).await;
    assert!(!server.contains_key(FILE_NAME).await);
}

#[tokio::test]
async fn test_stat_block_size() {
    let fs = make_mock_server_filesystem(&Default::default(), Default::default()).await;
    let server = fs.server();

    server
        .add_object("file0.txt", AddObjectRequest::new(vec![0xa1; 0]).etag("test_etag_1"))
        .await;
    server
        .add_object("file1.txt", AddObjectRequest::new(vec![0xa2; 1]).etag("test_etag_2"))
        .await;
    server
        .add_object(
            "file4096.txt",
            AddObjectRequest::new(vec![0xa3; 4096]).etag("test_etag_3"),
        )
        .await;
    server
        .add_object(
            "file4097.txt",
            AddObjectRequest::new(vec![0xa3; 4097]).etag("test_etag_4"),
        )
        .await;

    let lookup = fs.lookup(INodeNo::ROOT, "file0.txt".as_ref()).await.unwrap();
    assert_eq!(lookup.attr.blocks, 0);
    assert_eq!(lookup.attr.blksize, 4096);

    let lookup = fs.lookup(INodeNo::ROOT, "file1.txt".as_ref()).await.unwrap();
    assert_eq!(lookup.attr.blocks, 1);
    assert_eq!(lookup.attr.blksize, 4096);

    let lookup = fs.lookup(INodeNo::ROOT, "file4096.txt".as_ref()).await.unwrap();
    assert_eq!(lookup.attr.blocks, 8);
    assert_eq!(lookup.attr.blksize, 4096);

    let lookup = fs.lookup(INodeNo::ROOT, "file4097.txt".as_ref()).await.unwrap();
    assert_eq!(lookup.attr.blocks, 9);
    assert_eq!(lookup.attr.blksize, 4096);
}

#[test_case("foo"; "remove file")]
#[test_case("bar/foo"; "remove directory")]
#[tokio::test]
async fn test_lookup_removes_old_children(key: &str) {
    let fs = make_mock_server_filesystem(&Default::default(), Default::default()).await;
    let server = fs.server();

    server
        .add_object(key, AddObjectRequest::new(vec![0xa1; 0]).etag("test_etag"))
        .await;

    let child_name = key.split_once('/').map(|(p, _)| p).unwrap_or(key);

    // Ensure the file is visible in mountpoint
    fs.lookup(INodeNo::ROOT, child_name.as_ref()).await.unwrap();

    // Remove the object from the bucket.
    server.remove_object(key).await;

    fs.lookup(INodeNo::ROOT, child_name.as_ref())
        .await
        .expect_err("the child should not be visible");

    fs.mknod(INodeNo::ROOT, child_name.as_ref(), libc::S_IFREG | libc::S_IRWXU, 0, 0)
        .await
        .expect("should create a new child with the same name");
}

#[test_case(""; "unprefixed")]
#[test_case("test_prefix/"; "prefixed")]
#[tokio::test]
async fn test_local_dir(prefix: &str) {
    let prefix = Prefix::new(prefix).expect("valid prefix");
    let fs = make_mock_server_filesystem(&prefix, Default::default()).await;
    let server = fs.server();

    // Create local directory
    let dirname = "local";
    let dir_entry = fs
        .mkdir(INodeNo::ROOT, dirname.as_ref(), libc::S_IFDIR, 0)
        .await
        .unwrap();

    assert_eq!(dir_entry.attr.kind, FileType::Directory);
    let dir_ino = dir_entry.attr.ino;

    assert!(!server.contains_prefix(&format!("{prefix}{dirname}")).await);

    let lookup_entry = fs.lookup(INodeNo::ROOT, dirname.as_ref()).await.unwrap();
    assert_eq!(lookup_entry.attr, dir_entry.attr);

    // Write an object into the directory
    let filename = "file.bin";
    let mode = libc::S_IFREG | libc::S_IRWXU; // regular file + 0700 permissions
    let file_entry = fs.mknod(dir_ino, filename.as_ref(), mode, 0, 0).await.unwrap();
    let file_ino = file_entry.attr.ino;
    let file_handle = fs.open(file_ino, OpenFlags::O_WRONLY, 0).await.unwrap().fh;

    fs.release(file_ino, file_handle, 0, None, false).await.unwrap();

    // Remove the new object from the bucket.
    server.remove_object(&format!("{prefix}{dirname}/{filename}")).await;

    // Verify that the directory disappeared
    let lookup = fs.lookup(INodeNo::ROOT, dirname.as_ref()).await;
    assert!(matches!(lookup, Err(e) if i32::from(e.to_errno()) == libc::ENOENT));
}

#[tokio::test]
async fn test_directory_shadowing_lookup() {
    let fs = make_mock_server_filesystem(&Default::default(), Default::default()).await;
    let server = fs.server();

    // Add an object
    let name = "foo";
    server.add_object(name, AddObjectRequest::new("foo")).await;

    let lookup_entry = fs.lookup(INodeNo::ROOT, name.as_ref()).await.unwrap();
    assert_eq!(lookup_entry.attr.kind, FileType::RegularFile);

    // Add another object, whose prefix shadows the first
    let nested = format!("{name}/bar");
    server.add_object(&nested, AddObjectRequest::new("bar")).await;

    let lookup_entry = fs.lookup(INodeNo::ROOT, name.as_ref()).await.unwrap();
    assert_eq!(lookup_entry.attr.kind, FileType::Directory);

    // Remove the second object
    server.remove_object(&nested).await;

    let lookup_entry = fs.lookup(INodeNo::ROOT, name.as_ref()).await.unwrap();
    assert_eq!(lookup_entry.attr.kind, FileType::RegularFile);
}

#[tokio::test]
async fn test_directory_shadowing_readdir() {
    let fs = make_mock_server_filesystem(&Default::default(), Default::default()).await;
    let server = fs.server();

    // Add `foo/bar` as a file
    server.add_object("foo/bar", AddObjectRequest::new("foo/bar")).await;

    let foo_dir = fs.lookup(INodeNo::ROOT, "foo".as_ref()).await.unwrap();
    assert_eq!(foo_dir.attr.kind, FileType::Directory);

    let bar_dentry = {
        let dir_handle = fs.opendir(foo_dir.attr.ino, OpenFlags::empty()).await.unwrap().fh;
        let mut reply = Default::default();
        fs.readdir(foo_dir.attr.ino, dir_handle, 0, &mut reply).await.unwrap();
        fs.releasedir(foo_dir.attr.ino, dir_handle, 0).await.unwrap();

        // Skip . and .. to get to the `bar` dentry
        reply.entries.get(2).unwrap().clone()
    };
    // The `bar` dentry should be a file
    assert_eq!(bar_dentry.attr.kind, FileType::RegularFile);
    assert_eq!(bar_dentry.name, "bar");

    // Lookup should be consistent with readdir
    let bar_file = fs.lookup(foo_dir.attr.ino, "bar".as_ref()).await.unwrap();
    assert_eq!(bar_file.attr.kind, FileType::RegularFile);
    assert_eq!(bar_file.attr.ino, bar_dentry.attr.ino);

    // Add another object that shadows the first `bar` file with a directory
    server.add_object("foo/bar/baz", AddObjectRequest::new("bar")).await;

    let bar_dentry_new = {
        let dir_handle = fs.opendir(foo_dir.attr.ino, OpenFlags::empty()).await.unwrap().fh;
        let mut reply = Default::default();
        fs.readdir(bar_file.attr.ino, dir_handle, 0, &mut reply).await.unwrap();
        fs.releasedir(bar_file.attr.ino, dir_handle, 0).await.unwrap();

        // Skip . and .. to get to the `bar` dentry
        reply.entries.get(2).unwrap().clone()
    };
    // The `bar` dentry should now be a directory and a different
    // inode to the original `bar`
    assert_eq!(bar_dentry_new.attr.kind, FileType::Directory);
    assert_eq!(bar_dentry.name, "bar");
    assert_ne!(bar_dentry_new.attr.ino, bar_dentry.attr.ino);

    // Lookup should again be consistent with readdir
    let bar_dir = fs.lookup(foo_dir.attr.ino, "bar".as_ref()).await.unwrap();
    assert_eq!(bar_dir.attr.kind, FileType::Directory);
    assert_eq!(bar_dir.attr.ino, bar_dentry_new.attr.ino);

    // Remove the second object, revealing the original `bar` file again
    server.remove_object("foo/bar/baz").await;

    let bar_dentry = {
        let dir_handle = fs.opendir(foo_dir.attr.ino, OpenFlags::empty()).await.unwrap().fh;
        let mut reply = Default::default();
        fs.readdir(foo_dir.attr.ino, dir_handle, 0, &mut reply).await.unwrap();
        fs.releasedir(foo_dir.attr.ino, dir_handle, 0).await.unwrap();

        // Skip . and .. to get to the `bar` dentry
        reply.entries.get(2).unwrap().clone()
    };
    // The `bar` dentry should be a file again and a different inode to
    // the `bar` directory above that's now gone. We're ambivalent about
    // whether it's the same inode as the original file we saw above.
    assert_eq!(bar_dentry.attr.kind, FileType::RegularFile);
    assert_eq!(bar_dentry.name, "bar");
    assert_ne!(bar_dentry.attr.ino, bar_dentry_new.attr.ino);

    // Lookup should be consistent with readdir
    let bar_file = fs.lookup(foo_dir.attr.ino, "bar".as_ref()).await.unwrap();
    assert_eq!(bar_file.attr.kind, FileType::RegularFile);
    assert_eq!(bar_file.attr.ino, bar_dentry.attr.ino);
}

#[tokio::test]
async fn test_readdir_vs_readdirplus() {
    let fs = make_mock_server_filesystem(&Default::default(), Default::default()).await;
    let server = fs.server();

    server.add_object("bar", AddObjectRequest::new("bar")).await;
    server.add_object("baz/foo", AddObjectRequest::new("foo")).await;

    let readdir_entries = {
        let dir_handle = fs.opendir(INodeNo::ROOT, OpenFlags::empty()).await.unwrap().fh;
        let mut reply = Default::default();
        fs.readdir(INodeNo::ROOT, dir_handle, 0, &mut reply).await.unwrap();
        fs.releasedir(INodeNo::ROOT, dir_handle, 0).await.unwrap();

        // Skip . and ..
        reply.entries.into_iter().skip(2).collect::<Vec<_>>()
    };

    assert_eq!(
        readdir_entries.iter().map(|e| &e.name).collect::<Vec<_>>(),
        &["bar", "baz"]
    );

    for entry in readdir_entries {
        let err = fs
            .getattr(entry.ino)
            .await
            .expect_err("readdir should not add inodes to the superblock")
            .to_errno();
        assert_eq!(i32::from(err), libc::ENOENT);
    }

    let readdirplus_entries = {
        let dir_handle = fs.opendir(INodeNo::ROOT, OpenFlags::empty()).await.unwrap().fh;
        let mut reply = Default::default();
        fs.readdirplus(INodeNo::ROOT, dir_handle, 0, &mut reply).await.unwrap();
        fs.releasedir(INodeNo::ROOT, dir_handle, 0).await.unwrap();

        // Skip . and ..
        reply.entries.into_iter().skip(2).collect::<Vec<_>>()
    };

    assert_eq!(
        readdirplus_entries.iter().map(|e| &e.name).collect::<Vec<_>>(),
        &["bar", "baz"]
    );

    for entry in readdirplus_entries {
        let attr = fs
            .getattr(entry.ino)
            .await
            .expect("readdirplus should add inodes to the superblock");
        assert_eq!(entry.ino, attr.attr.ino);
    }
}

#[tokio::test]
async fn test_flexible_retrieval_objects() {
    const NAMES: &[&str] = &[
        "GLACIER",
        "GLACIER_IR",
        "DEEP_ARCHIVE",
        "GLACIER_RESTORED",
        "DEEP_ARCHIVE_RESTORED",
    ];

    let fs = make_mock_server_filesystem(&Default::default(), Default::default()).await;
    let server = fs.server();

    for name in NAMES {
        let mut object =
            AddObjectRequest::new("hello world").storage_class(name.replace("_RESTORED", "").as_str().into());
        if name.contains("_RESTORED") {
            object = object.restore_status(RestoreStatus::Restored {
                expiry: SystemTime::now().add(Duration::from_secs(3600)),
            });
        }
        server.add_object(name, object).await;
    }

    let dir_handle = fs.opendir(INodeNo::ROOT, OpenFlags::empty()).await.unwrap().fh;
    let mut reply = Default::default();
    fs.readdirplus(INodeNo::ROOT, dir_handle, 0, &mut reply).await.unwrap();
    fs.releasedir(INodeNo::ROOT, dir_handle, 0).await.unwrap();

    // Skip . and ..
    let iter = reply.entries.into_iter().skip(2);
    for entry in iter {
        let flexible_retrieval = entry.name == "GLACIER" || entry.name == "DEEP_ARCHIVE";
        assert_eq!(flexible_retrieval, entry.attr.perm == 0);

        let getattr = fs.getattr(entry.ino).await.unwrap();
        assert_eq!(flexible_retrieval, getattr.attr.perm == 0);

        let open = fs.open(entry.ino, OpenFlags::empty(), 0).await;
        if flexible_retrieval {
            let err = open.expect_err("can't open flexible retrieval objects");
            assert_eq!(i32::from(err.to_errno()), libc::EACCES);
        } else {
            let open = open.expect("instant retrieval files are readable");
            fs.release(entry.ino, open.fh, 0, None, true).await.unwrap();
        }
    }

    // Try via the non-readdir path
    for name in NAMES {
        let flexible_retrieval = *name == "GLACIER" || *name == "DEEP_ARCHIVE";

        let file_name = format!("{name}2");
        let mut object =
            AddObjectRequest::new("hello world").storage_class(name.replace("_RESTORED", "").as_str().into());
        if name.contains("_RESTORED") {
            object = object.restore_status(RestoreStatus::Restored {
                expiry: SystemTime::now().add(Duration::from_secs(3600)),
            });
        }
        server.add_object(&file_name, object).await;

        let lookup = fs.lookup(INodeNo::ROOT, file_name.as_ref()).await.unwrap();

        let getattr = fs.getattr(lookup.attr.ino).await.unwrap();
        assert_eq!(flexible_retrieval, getattr.attr.perm == 0);

        let open = fs.open(lookup.attr.ino, OpenFlags::empty(), 0).await;
        if flexible_retrieval {
            let err = open.expect_err("can't open flexible retrieval objects");
            assert_eq!(i32::from(err.to_errno()), libc::EACCES);
        } else {
            let open = open.expect("instant retrieval files are readable");
            fs.release(lookup.attr.ino, open.fh, 0, None, true).await.unwrap();
        }
    }
}

#[tokio::test]
async fn test_readdir_rewind_ordered() {
    let fs = make_mock_server_filesystem(&Default::default(), Default::default()).await;
    let server = fs.server();

    for i in 0..10 {
        server
            .add_object(&format!("foo{i}"), AddObjectRequest::new("foo"))
            .await;
    }

    let dir_handle = fs.opendir(INodeNo::ROOT, OpenFlags::empty()).await.unwrap().fh;

    let mut reply = DirectoryReply::new(5);
    fs.readdirplus(INodeNo::ROOT, dir_handle, 0, &mut reply).await.unwrap();
    let entries = reply
        .entries
        .iter()
        .map(|e| (e.ino, e.name.clone()))
        .collect::<Vec<_>>();
    assert_eq!(entries.len(), 5);

    // Trying to read out of order should fail (only offsets in the range of the previous response, or the one immediately following, are valid)
    assert!(reply.entries.back().unwrap().offset > 1);
    fs.readdirplus(INodeNo::ROOT, dir_handle, 6, &mut Default::default())
        .await
        .expect_err("out of order");

    // Requesting the same buffer size should work fine
    let new_entries = ls(&fs, dir_handle, 0, 5).await;
    assert_eq!(entries, new_entries);

    // Requesting a smaller buffer works fine and returns a prefix
    let new_entries = ls(&fs, dir_handle, 0, 3).await;
    assert_eq!(&entries[..3], new_entries);

    // Requesting same offset (non zero) works fine by returning last response
    let _ = ls(&fs, dir_handle, 0, 5).await;
    let new_entries = ls(&fs, dir_handle, 5, 5).await;
    let new_entries_repeat = ls(&fs, dir_handle, 5, 5).await;
    assert_eq!(new_entries, new_entries_repeat);

    // Request all entries
    let new_entries = ls(&fs, dir_handle, 0, 20).await;
    assert_eq!(new_entries.len(), 12); // 10 files + 2 dirs (. and ..) = 12 entries

    // Request more entries but there is no more
    let new_entries = ls(&fs, dir_handle, 12, 20).await;
    assert_eq!(new_entries.len(), 0);

    // Request everything from zero one more time
    let new_entries = ls(&fs, dir_handle, 0, 20).await;
    assert_eq!(new_entries.len(), 12); // 10 files + 2 dirs (. and ..) = 12 entries

    // And we can resume the stream from the end of the first request
    // but let's rewind first
    let _ = ls(&fs, dir_handle, 0, 5).await;
    let mut next_page = DirectoryReply::new(0);
    fs.readdirplus(
        INodeNo::ROOT,
        dir_handle,
        reply.entries.back().unwrap().offset,
        &mut next_page,
    )
    .await
    .unwrap();
    assert_eq!(next_page.entries.len(), 7); // 10 directory entries + . + .. = 12, minus the 5 we already saw
    assert_eq!(next_page.entries.front().unwrap().name, "foo3");

    for entry in reply.entries {
        // We know we're in the root dir, so the . and .. entries will both be INodeNo::ROOT
        if entry.ino != INodeNo::ROOT {
            // Each inode in this list should be remembered twice since we did two `readdirplus`es.
            // Forget will panic if this makes the lookup count underflow.
            fs.forget(entry.ino, 2).await;
        }
    }
}

#[tokio::test]
async fn test_readdir_rewind_unordered() {
    let config = S3FilesystemConfig {
        s3_personality: S3Personality::ExpressOneZone,
        ..Default::default()
    };
    let fs = make_mock_server_filesystem(&Default::default(), config).await;
    let server = fs.server();

    for i in 0..10 {
        server
            .add_object(&format!("foo{i}"), AddObjectRequest::new("foo"))
            .await;
    }

    let dir_handle = fs.opendir(INodeNo::ROOT, OpenFlags::empty()).await.unwrap().fh;

    // Requesting same offset (non zero) works fine by returning last response
    let _ = ls(&fs, dir_handle, 0, 5).await;
    let new_entries = ls(&fs, dir_handle, 5, 5).await;
    let new_entries_repeat = ls(&fs, dir_handle, 5, 5).await;
    assert_eq!(new_entries, new_entries_repeat);

    // Request all entries
    let new_entries = ls(&fs, dir_handle, 0, 20).await;
    assert_eq!(new_entries.len(), 12); // 10 files + 2 dirs (. and ..) = 12 entries

    // Request more entries but there is no more
    let new_entries = ls(&fs, dir_handle, 12, 20).await;
    assert_eq!(new_entries.len(), 0);

    // Request everything from zero one more time
    let new_entries = ls(&fs, dir_handle, 0, 20).await;
    assert_eq!(new_entries.len(), 12); // 10 files + 2 dirs (. and ..) = 12 entries
}

#[test_case(Default::default())]
#[test_case(S3FilesystemConfig {s3_personality: S3Personality::ExpressOneZone, ..Default::default()})]
#[tokio::test]
async fn test_readdir_rewind_with_new_files(s3_fs_config: S3FilesystemConfig) {
    let fs = make_mock_server_filesystem(&Default::default(), s3_fs_config).await;
    let server = fs.server();

    for i in 0..10 {
        server
            .add_object(&format!("foo{i}"), AddObjectRequest::new("foo"))
            .await;
    }

    let dir_handle = fs.opendir(INodeNo::ROOT, OpenFlags::empty()).await.unwrap().fh;

    // Let's add a new local file
    let file_name = "newfile.bin";
    new_local_file(&fs, file_name).await;

    // Let's add a new remote file
    server.add_object("foo10", AddObjectRequest::new("foo")).await;

    // Requesting same offset (non zero) works fine by returning last response
    let _ = ls(&fs, dir_handle, 0, 5).await;
    let new_entries = ls(&fs, dir_handle, 5, 5).await;
    let new_entries_repeat = ls(&fs, dir_handle, 5, 5).await;
    assert_eq!(new_entries, new_entries_repeat);

    // Request all entries
    let new_entries = ls(&fs, dir_handle, 0, 20).await;
    assert_eq!(new_entries.len(), 14); // 10 original remote files + 1 new local file + 1 new remote file + 2 dirs (. and ..) = 13 entries

    // assert entries contain new local file
    assert!(
        new_entries
            .iter()
            .any(|(_, name)| name.as_os_str().to_str().unwrap() == file_name)
    );

    // Request more entries but there is no more
    let new_entries = ls(&fs, dir_handle, 14, 20).await;
    assert_eq!(new_entries.len(), 0);

    // Request everything from zero one more time
    let new_entries = ls(&fs, dir_handle, 0, 20).await;
    assert_eq!(new_entries.len(), 14); // 10 original remote files + 1 new local file + 1 new remote file + 2 dirs (. and ..) = 13 entries
}

#[tokio::test]
async fn test_readdir_rewind_with_local_files_only() {
    let fs = make_mock_server_filesystem(&Default::default(), Default::default()).await;

    let dir_handle = fs.opendir(INodeNo::ROOT, OpenFlags::empty()).await.unwrap().fh;

    // Let's add a new local file
    let file_name = "newfile.bin";
    new_local_file(&fs, file_name).await;

    // Requesting same offset (non zero) works fine by returning last response
    let _ = ls(&fs, dir_handle, 0, 5).await;
    let new_entries = ls(&fs, dir_handle, 3, 5).await;
    let new_entries_repeat = ls(&fs, dir_handle, 3, 5).await;
    assert_eq!(new_entries, new_entries_repeat);

    // Request all entries
    let new_entries = ls(&fs, dir_handle, 0, 20).await;
    assert_eq!(new_entries.len(), 3); // 1 new local file + 2 dirs (. and ..) = 3 entries

    // assert entries contain new local file
    assert!(new_entries.iter().any(|(_, name)| name == file_name));

    // Request more entries but there is no more
    let new_entries = ls(&fs, dir_handle, 3, 20).await;
    assert_eq!(new_entries.len(), 0);

    // Request everything from zero one more time
    let new_entries = ls(&fs, dir_handle, 0, 20).await;
    assert_eq!(new_entries.len(), 3); // 1 new local file + 2 dirs (. and ..) = 3 entries
}

// Check that request with an out-of-order offset which is in bounds of previously cached response is served well.
// This is relevant for situation when user application is interrupted in a readdir system call, which makes the
// kernel partially discard previous response and request some entries from it again:
//
// FUSE( 10) READDIRPLUS fh FileHandle(1), offset 0, size 4096
// FUSE( 11) INTERRUPT unique RequestId(10)
// FUSE( 12) READDIRPLUS fh FileHandle(1), offset 1, size 4096  <-- out-of-order offset `1`
// FUSE( 14) READDIRPLUS fh FileHandle(1), offset 25, size 4096
#[test_case(1, 25; "first in the beginning, second in full")]
#[test_case(24, 25; "first in the end, second in full")]
#[test_case(0, 26; "first in full, second in the beginning")]
#[test_case(0, 49; "first in full, second in the end")]
#[tokio::test]
async fn test_readdir_repeat_response_partial(first_repeated_offset: usize, second_repeated_offset: usize) {
    let fs = make_mock_server_filesystem(&Default::default(), Default::default()).await;
    let server = fs.server();

    for i in 0..48 {
        // "." and ".." make it a round 50 in total
        server
            .add_object(&format!("foo{i}"), AddObjectRequest::new("foo"))
            .await;
    }

    let dir_handle = fs.opendir(INodeNo::ROOT, OpenFlags::empty()).await.unwrap().fh;
    let max_entries = 25;

    // first request should just succeed
    let first_response = ls(&fs, dir_handle, 0, max_entries).await;
    assert!(first_response.len() == max_entries);

    // request some entries from the first response again
    let second_response = ls(&fs, dir_handle, first_repeated_offset as u64, max_entries).await;
    assert_eq!(&first_response[first_repeated_offset..], &second_response[..]);

    // read till the end
    let third_response = ls(&fs, dir_handle, 25, max_entries).await;
    assert!(third_response.len() == max_entries);

    // request some entries from the last response again
    let repeated_response = ls(&fs, dir_handle, second_repeated_offset as u64, max_entries).await;
    assert_eq!(&third_response[second_repeated_offset - 25..], &repeated_response[..]);

    // final response must be empty, signaling about EOF
    let final_response = ls(&fs, dir_handle, 50, max_entries).await;
    assert!(final_response.is_empty());
}

#[tokio::test]
async fn test_readdir_repeat_response_after_rewind() {
    let fs = make_mock_server_filesystem(&Default::default(), Default::default()).await;
    let server = fs.server();

    for i in 0..73 {
        // "." and ".." make it a round 75 in total
        server
            .add_object(&format!("foo{i}"), AddObjectRequest::new("foo"))
            .await;
    }

    let dir_handle = fs.opendir(INodeNo::ROOT, OpenFlags::empty()).await.unwrap().fh;
    let max_entries = 25;

    // read the first response, we'll later use it as an expected result
    let first_response = ls(&fs, dir_handle, 0, max_entries).await;
    assert!(first_response.len() == max_entries);

    // proceed in the stream, so we have a new response cached
    let second_response = ls(&fs, dir_handle, 25, max_entries).await;
    assert!(second_response.len() == max_entries);

    // ask for offset 0, causing a rewind (new S3 request)
    let rewinded_response = ls(&fs, dir_handle, 0, max_entries).await;
    assert_eq!(first_response, rewinded_response);

    // ask for offset 1, check that the correct cached response is used
    let repeated_response = ls(&fs, dir_handle, 1, max_entries).await;
    assert_eq!(&first_response[1..], repeated_response);
}

#[cfg(feature = "s3_tests")]
#[tokio::test]
async fn test_lookup_404_not_an_error() {
    let name = "test_lookup_404_not_an_error";
    let (bucket, prefix) = get_test_bucket_and_prefix(name);
    let part_size = 1024 * 1024;
    let pool = PagedPool::config()
        .with_candidate_sizes([CandidateSize::new(part_size)])
        .with_minimum_memory_limit()
        .build();
    let client_config = S3ClientConfig::default()
        .auth_config(common::s3::get_crt_client_auth_config_for(Default::default()))
        .endpoint_config(get_test_endpoint_config())
        .read_backpressure(true)
        .memory_pool(pool.clone());
    let client = S3CrtClient::new(client_config).expect("must be able to create a CRT client");
    let metadata_client = get_test_metadata_client(get_sdk_client_auth_for(&Default::default(), None));
    let fs = make_test_filesystem_with_metadata(
        client,
        metadata_client,
        pool,
        &bucket,
        &prefix.parse().expect("prefix must be valid"),
        Default::default(),
    );
    let err = fs
        .lookup(INodeNo::ROOT, name.as_ref())
        .await
        .expect_err("lookup must fail");
    // ensure inexistent object has a dedicated error code
    assert_eq!(
        err.meta().error_code.as_deref(),
        Some(MOUNTPOINT_ERROR_LOOKUP_NONEXISTENT)
    );
}

// For S3 Express issues with permissions will in most cases be observed before the mount as it uses
// a single `s3express:CreateSession` action to grant access to ListObjectsV2 and all other operations.
// We perform ListObjectsV2 before the mount, which ensures that all further calls to S3 will be allowed
// unless a policy was modified while Mountpoint is running. We will test mount errors separately.
#[cfg(all(feature = "s3_tests", not(feature = "s3express_tests")))]
#[tokio::test]
async fn test_lookup_forbidden() {
    let name = "test_lookup_forbidden";
    let (bucket, prefix) = get_test_bucket_and_prefix(name);
    let key = format!("{}{}", prefix, name);
    let policy = deny_single_object_access_policy(&bucket, &key);

    let part_size = 1024 * 1024;
    let pool = PagedPool::config()
        .with_candidate_sizes([CandidateSize::new(part_size)])
        .with_minimum_memory_limit()
        .build();
    let credentials = get_scoped_down_credentials(&policy).await;
    let auth_config = get_crt_client_auth_config(credentials.clone());
    let metadata_client = get_test_metadata_client(get_sdk_client_auth_for(&auth_config, Some(&credentials)));
    let client_config = S3ClientConfig::default()
        .auth_config(auth_config)
        .endpoint_config(get_test_endpoint_config())
        .read_backpressure(true)
        .memory_pool(pool.clone());
    let client = S3CrtClient::new(client_config).expect("must be able to create a CRT client");

    // create an empty file
    client
        .put_object(&bucket, &key, &Default::default())
        .await
        .expect("must be able to create a put object request")
        .complete()
        .await
        .expect("uploading an object must succeeed");

    // try to lookup file with a S3 policy that disallows that
    let fs = make_test_filesystem_with_metadata(
        client,
        metadata_client,
        pool,
        &bucket,
        &prefix.parse().expect("prefix must be valid"),
        Default::default(),
    );
    let err = fs
        .lookup(INodeNo::ROOT, name.as_ref())
        .await
        .expect_err("lookup must fail");
    let metadata = err.meta();
    // S3 identifies each response with a request id and an extended request id.
    let request_id = metadata.s3_request_id.clone();
    let extended_request_id = metadata.s3_extended_request_id.clone();
    assert!(request_id.as_ref().is_some_and(|id| !id.is_empty()), "{metadata:?}");
    assert!(
        extended_request_id.as_ref().is_some_and(|id| !id.is_empty()),
        "{metadata:?}"
    );
    assert_eq!(
        *metadata,
        ErrorMetadata {
            client_error_meta: ClientErrorMetadata {
                http_code: Some(403), // here we assume that HeadObject fails with 403 code
                error_code: None,
                error_message: None,
            },
            error_code: Some(MOUNTPOINT_ERROR_CLIENT.to_string()),
            s3_bucket_name: Some(bucket.to_string()),
            s3_object_key: Some(key.to_string()),
            s3_request_id: request_id,
            s3_extended_request_id: extended_request_id,
        }
    );
}

async fn new_local_file(fs: &S3Filesystem<S3CrtClient>, filename: &str) {
    let mode = libc::S_IFREG | libc::S_IRWXU; // regular file + 0700 permissions
    let dentry = fs.mknod(INodeNo::ROOT, filename.as_ref(), mode, 0, 0).await.unwrap();
    assert_eq!(dentry.attr.size, 0);
    let file_ino = dentry.attr.ino;

    let fh = fs.open(file_ino, OpenFlags::O_WRONLY, 0).await.unwrap().fh;

    let slice = &[0xaa; 27];
    let written = fs
        .write(file_ino, fh, 0, slice, fuser::WriteFlags::empty(), 0, None)
        .await
        .unwrap();
    assert_eq!(written as usize, slice.len());
    fs.fsync(file_ino, fh, true).await.unwrap();
}

async fn ls(
    fs: &S3Filesystem<S3CrtClient>,
    dir_handle: FileHandle,
    offset: u64,
    max_entries: usize,
) -> Vec<(INodeNo, OsString)> {
    let mut reply = DirectoryReply::new(max_entries);
    fs.readdirplus(INodeNo::ROOT, dir_handle, offset, &mut reply)
        .await
        .unwrap();
    reply
        .entries
        .iter()
        .map(|e| (e.ino, e.name.clone()))
        .collect::<Vec<_>>()
}

#[tokio::test]
async fn test_rename_support_is_cached() {
    const FILE_NAME: &str = "a.txt";

    let fs = make_mock_server_filesystem(&Default::default(), Default::default()).await;
    let server = fs.server();

    // Put one object into the bucket
    server.add_object(FILE_NAME, AddObjectRequest::new("content")).await;

    let counter = server.new_counter(Operation::RenameObject);
    // Try to rename twice
    let err = fs
        .rename(
            INodeNo::ROOT,
            FILE_NAME.as_ref(),
            INodeNo::ROOT,
            "b.txt".as_ref(),
            RenameFlags::empty(),
        )
        .await
        .expect_err("rename should fail");
    assert_eq!(
        i32::from(err.to_errno()),
        libc::ENOSYS,
        "rename should fail with ENOSYS"
    );
    let err = fs
        .rename(
            INodeNo::ROOT,
            FILE_NAME.as_ref(),
            INodeNo::ROOT,
            "b.txt".as_ref(),
            RenameFlags::empty(),
        )
        .await
        .expect_err("rename should fail");
    assert_eq!(
        i32::from(err.to_errno()),
        libc::ENOSYS,
        "rename should again fail with ENOSYS"
    );
    assert_eq!(counter.count(), 1, "The second failed rename should have been cached");
}
