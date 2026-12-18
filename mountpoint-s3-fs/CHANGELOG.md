## Unreleased (v0.14.0)

* `S3Filesystem` reads and writes object data through the new `data_client::DataClient` trait instead of an `ObjectClient`. `data_client::PrefetchUploadClient` implements it with the `Prefetcher` and the `Uploader`. ([#2094](https://github.com/awslabs/mountpoint-s3/pull/2094))
* Move the prefetch and upload settings from `S3FilesystemConfig` to `PrefetcherConfig` and `UploaderConfig`, which `MountpointConfig` and `PrefetchUploadClient::new` take. ([#2094](https://github.com/awslabs/mountpoint-s3/pull/2094))
* `Uploader::start_incremental_upload` no longer takes a `checksum_algorithm` argument. `AppendUploadRequest::complete` returns only the `Option<PutObjectResult>`. The new `AppendUploadRequest::commit` uploads what an incremental upload wrote so far and keeps the upload open for further writes. ([#2094](https://github.com/awslabs/mountpoint-s3/pull/2094))
* Add `data_client::InMemoryData` to the `mock` feature: a `DataClient` that reads and writes the objects of a `MockBucket` directly, for tests. ([#2094](https://github.com/awslabs/mountpoint-s3/pull/2094))

## v0.13.0 (December 10, 2026)

* Fix `S3Filesystem` leaving a file or a file handle out of sync with S3 after a failed upload or `open`. A failed incremental commit, in `fsync` or in a `flush` from another process, finishes writing the file. A failed `open` releases the reader or writer that it registered for the file. A failed pending upload marks its handle as failed, so that the opener's `close` and `fsync` report the error. An `open` whose pending upload failed opens the file once more instead of failing with the upload error. An `open` of a file that no longer exists fails with the new `InodeError::StaleFile` (`ESTALE`) instead of `ENOENT`. A failed upload no longer makes the local directories that contain the file remote. ([#2071](https://github.com/awslabs/mountpoint-s3/pull/2071))
* `S3Filesystem::rename` and `S3Filesystem::unlink` complete a pending upload of the file, or of the file that a rename replaces, instead of failing. ([#2071](https://github.com/awslabs/mountpoint-s3/pull/2071))
* `Uploader::start_incremental_upload` takes a new `checksum_algorithm` argument, and `AppendUploadRequest::complete` now returns `(Option<PutObjectResult>, Option<ChecksumAlgorithm>)`, so that an incremental upload restarted after a commit sends no HeadObject request. ([#2071](https://github.com/awslabs/mountpoint-s3/pull/2071))
* Add a `S3FilesystemConfig::max_upload_parts` option for testing, which sets the maximum number of parts of an atomic upload, and so the largest file that an atomic upload writes. The default is S3's limit of 10,000 parts. ([#2048](https://github.com/awslabs/mountpoint-s3/pull/2048))
* Update to latest S3 client.
* Fix `DiskDataCache` exceeding its `CacheLimit` by up to one block per `put_block` in progress. A put now makes room for its own block and for the blocks that other puts are still writing before it writes. ([#2041](https://github.com/awslabs/mountpoint-s3/pull/2041))

## v0.12.0 (November 12, 2026)

* Add experimental environment variable `UNSTABLE_MOUNTPOINT_DISABLE_RETRY_QUOTA` to turn off the S3 client's retry quota. ([#2032](https://github.com/awslabs/mountpoint-s3/pull/2032))
* Remove `checksums::combine_checksums`. Use `mountpoint_s3_client::checksums::crc32c::combine` instead. ([#2019](https://github.com/awslabs/mountpoint-s3/pull/2019))
* Align with fuser 0.17. `S3Filesystem` now uses fuser's types, such as `INodeNo`, `FileHandle` and `Errno`, instead of raw integers. `InodeNo` and `FUSE_ROOT_INODE` are replaced by `INodeNo` and `INodeNo::ROOT`. ([#2005](https://github.com/awslabs/mountpoint-s3/pull/2005))
* Update to latest S3 client.
* `Superblock` now issues its S3 requests through the new `MetadataClient` trait, which covers the HeadObject, ListObjectsV2, DeleteObject and RenameObject requests it makes, with errors classified by `MetadataError`. Every `ObjectClient` implements `MetadataClient`, so existing uses of `Superblock` are unchanged. The new `mock` feature adds `InMemoryMetadata`, an in-memory `MetadataClient` over a `MockBucket` for tests. ([#1998](https://github.com/awslabs/mountpoint-s3/pull/1998))
* Incremental uploads now send an `If-Match` precondition whenever the ETag of the object being written is known, including when the write starts at offset 0. Previously, appending to an existing *empty* object issued an unconditional `PutObject`, which could silently overwrite a concurrent modification. ([#1970](https://github.com/awslabs/mountpoint-s3/pull/1970))
* Fix directory listings ending early when S3 returns an empty page of listing results. `readdir` now keeps listing until it finds entries or reaches the last page. ([#2023](https://github.com/awslabs/mountpoint-s3/pull/2023))
* Fix existing directories incorrectly appearing as missing when S3 returns an empty page of listing results. Mountpoint now checks subsequent pages before deciding a directory does not exist. ([#1954](https://github.com/awslabs/mountpoint-s3/pull/1954))
* Sample registered client metric pollers on each metrics publication cycle, immediately before publishing, alongside process metrics. ([#1957](https://github.com/awslabs/mountpoint-s3/pull/1957))
* Purge the negative metadata cache entry when a file or directory is created, so later lookups no longer return `ENOENT` for it after its inode is forgotten. ([#1985](https://github.com/awslabs/mountpoint-s3/pull/1985))
* Fix a deadlock in `Superblock` when the kernel forgets an inode while another operation (renaming a file or opening the directory for listing) runs in the same directory. ([#1995](https://github.com/awslabs/mountpoint-s3/pull/1995))

## v0.11.0 (August 24, 2026)

* `S3FilesystemConfig::read_only` is now enforced by the file system, which refuses operations that would modify the mount with the new `InodeError::ReadOnlyMount` (`EROFS`) instead of relying on the kernel to do so. `FuseOptions::read_only` is now also accepted with a `MountPoint::FileDescriptor` mount point, where it records that the caller performed the mount read-only. `MountpointConfig::create_fuse_session` now fails if `FuseOptions::read_only` and `S3FilesystemConfig::read_only` disagree. ([#1939](https://github.com/awslabs/mountpoint-s3/pull/1939))
* Remove the `mem_limiter` module. `MemoryLimiter` and related types now live in `memory`, and the memory limit is configured on the pool with `PagedPool::config()` rather than through `S3FilesystemConfig::mem_limit`, which has been removed. ([#1936](https://github.com/awslabs/mountpoint-s3/pull/1936))
* Add `memory::WriteHandleLimiter`, which caps the number of concurrently open write file handles, and `InodeError::WriteHandleLimitExceeded`, which maps to `ENOMEM`. ([#1936](https://github.com/awslabs/mountpoint-s3/pull/1936))
* Fix cgroup memory limit detection for inherited limits from parent slices. ([#1933](https://github.com/awslabs/mountpoint-s3/pull/1933))
* Bump `libgit2-sys` build dependency to 0.18.7+1.9.6 ([#1916](https://github.com/awslabs/mountpoint-s3/pull/1916))
* Update EC2 instance network throughput table. ([#1895](https://github.com/awslabs/mountpoint-s3/pull/1895))

## v0.10.0 (July 20, 2026)

* Add `tls_config` field on `s3::config::ClientConfig` so callers can configure a custom CA trust store through to the underlying S3 client. ([#1834](https://github.com/awslabs/mountpoint-s3/pull/1834))
* Allow mounting on top of `autofs` managed directories. ([#1762](https://github.com/awslabs/mountpoint-s3/pull/1762))
* Fix memory limiter ignoring container cgroup memory limits, which could cause out-of-memory issues in memory-constrained containers. ([#1806](https://github.com/awslabs/mountpoint-s3/pull/1806))
* Add `S3FilesystemConfig::content_type_detection` option to configure automatic content type inference for new uploads. When set to `ContentTypeDetection::Auto`, Mountpoint will infer the `Content-Type` of new objects based on their file extension. ([#1790](https://github.com/awslabs/mountpoint-s3/pull/1790))
* Add additional debug information to FUSE operation logs including the ID of the process triggering the file system operation. Some FUSE operations have a new log printed where they didn't already have one. ([#1718](https://github.com/awslabs/mountpoint-s3/pull/1718))

## v0.9.3 (April 28, 2026)

* Update to latest S3 client. ([#1793](https://github.com/awslabs/mountpoint-s3/pull/1793))

## v0.9.2 (March 20, 2026)

* Update to latest CRT dependencies.

## v0.9.1 (March 9, 2026)

* Fix a race condition where concurrent operations after closing a truncated file could result in I/O errors on subsequent reads. The issue was introduced in `mountpoint-s3-fs` v0.9.0. ([#1781](https://github.com/awslabs/mountpoint-s3/pull/1781))
* Fix incorrect validation of default data cache limit which would cause Mountpoint to preserve less than 5% of available space ([#1779](https://github.com/awslabs/mountpoint-s3/pull/1779))
* Upgrade cargo dependencies.

## v0.9.0 (January 22, 2026)

* Update Mountpoint's semantics to enable opening a new file handle on an inode if all the existing open handles have been flushed. ([#1704](https://github.com/awslabs/mountpoint-s3/pull/1704))
* Upgrade cargo dependencies.

## v0.8.4 (December 22, 2025)

* Add metric to track cache hit rate in logs. ([#1716](https://github.com/awslabs/mountpoint-s3/pull/1716))
* Remove redundant cache metrics in logs. ([#1716](https://github.com/awslabs/mountpoint-s3/pull/1716), [#1721](https://github.com/awslabs/mountpoint-s3/pull/1721))
* Update cache metrics for consistency. ([#1721](https://github.com/awslabs/mountpoint-s3/pull/1721), [#1738](https://github.com/awslabs/mountpoint-s3/pull/1738))
* Add cache metrics for OTLP export. ([#1724](https://github.com/awslabs/mountpoint-s3/pull/1724))
* Improve memory limiter accuracy and make `initial_request_size` configurable. ([#1707](https://github.com/awslabs/mountpoint-s3/pull/1707))

## v0.8.3 (October 30, 2025)

* Update to latest S3 client. ([#1683](https://github.com/awslabs/mountpoint-s3/pull/1683))
* Change metric logging format to add metric units ([#1677](https://github.com/awslabs/mountpoint-s3/pull/1677))
* Remove `otlp_integration` feature flag. ([#1685](https://github.com/awslabs/mountpoint-s3/pull/1685))

## v0.8.2 (October 27, 2025)

* Change FUSE and S3 request metric names in logs. ([#1630](https://github.com/awslabs/mountpoint-s3/pull/1630), [#1653](https://github.com/awslabs/mountpoint-s3/pull/1653))
* Keep a constant memory reservation for backwards seek for each file handle. ([#1631](https://github.com/awslabs/mountpoint-s3/pull/1631))

## v0.8.1 (October 17, 2025)

* Upgrade toolchain to Rust 1.90. ([#1650](https://github.com/awslabs/mountpoint-s3/pull/1650))
* Emit a `event.ready` when error logging is enabled. ([#1647](https://github.com/awslabs/mountpoint-s3/pull/1647))

## v0.8.0 (September 30, 2025)

* Downgrade setattr logging level from INFO to DEBUG to reduce log noise. ([#1605](https://github.com/awslabs/mountpoint-s3/pull/1605))
* Add integrity checks for the  `ManifestMetablock` under the `manifest` feature flag. ([#1563](https://github.com/awslabs/mountpoint-s3/pull/1563))

## v0.7.1 (September 15, 2025)

* Fix race condition that could cause Mountpoint to panic on unlink. ([#1596](https://github.com/awslabs/mountpoint-s3/pull/1596))
* Downgrade ioctl operation logging level from WARN to DEBUG to reduce log noise. ([#1598](https://github.com/awslabs/mountpoint-s3/pull/1598))
* Introduce experimental support for publishing OTEL metrics to an endpoint, under the `otlp_integration` feature. ([1552](https://github.com/awslabs/mountpoint-s3/pull/1552) and [1550](https://github.com/awslabs/mountpoint-s3/pull/1550))
* Add experimental environment variable `UNSTABLE_CRT_EVENTLOOP_THREADS` to configure EventLoopGroup thread count. ([#1579](https://github.com/awslabs/mountpoint-s3/pull/1579))
* Replace `httpmock` dependency with `wiremock` which is more frequently updated. ([#1589](https://github.com/awslabs/mountpoint-s3/pull/1589))

## v0.7.0 (July 28, 2025)

* Adopt a unified memory pool to reduce overall memory usage. ([#1511](https://github.com/awslabs/mountpoint-s3/pull/1511))
* Replace `S3Uri` with `S3Path` and consolidate related types like `Bucket` and `Prefix` into the `s3` module.
  ([#1535](https://github.com/awslabs/mountpoint-s3/pull/1535))

## v0.6.0 (July 23, 2025)

* Introduce `Metablock` abstraction and adjust the interface between `S3Filesystem` and implementors of `Metablock`. ([#1500](https://github.com/awslabs/mountpoint-s3/pull/1500), [#1488](https://github.com/awslabs/mountpoint-s3/pull/1488))
* Upgrade to Rust 2024. ([#1498](https://github.com/awslabs/mountpoint-s3/pull/1498))
* Introduce `ManifestMetablock` under the `manifest` feature flag, which allows loading S3 metadata from disk. ([#1506](https://github.com/awslabs/mountpoint-s3/pull/1506))

## v0.5.0 (Jun 19, 2025)

* Add support for renaming files on buckets supporting the RenameObject API. ([#1468](https://github.com/awslabs/mountpoint-s3/pull/1468))

## v0.4.0 (May 30, 2025)

* `S3Path::new` now takes a `BucketName` instead of a `String`. ([#1434](https://github.com/awslabs/mountpoint-s3/pull/1434))
* Adds `BucketNameOrS3Uri`, built using `try_from(String)` and can then be converted into either a `BucketName` or an `S3Uri` to be used with `S3Path`. ([#1434](https://github.com/awslabs/mountpoint-s3/pull/1434))

## v0.3.0 (May 27, 2025)

* Added ability to configure an error logger which can be used to report errors returned by fuse operations. Use method `MountpointConfig::error_logger` to configure the callback. ([#1416](https://github.com/awslabs/mountpoint-s3/pull/1416))
* `PrefetchReadError::GetRequestFailed` error variant has changed. It now contains an additional field `metadata`. ([#1411](https://github.com/awslabs/mountpoint-s3/pull/1411))
* Improve safety checks when reading disk cache blocks. ([#1427](https://github.com/awslabs/mountpoint-s3/pull/1427))

## v0.2.0 (May 9, 2025)

* Updated `network_performance.sh` to set maximum throughput correctly for newer instances (i.e. `trn2.48xlarge`, `i7ie.6xlarge`).
  ([#1369](https://github.com/awslabs/mountpoint-s3/pull/1369))
* Allow changing log level dynamically with `USR2` signal. See [Changing logging verbosity at runtime](https://github.com/awslabs/mountpoint-s3/blob/main/doc/LOGGING.md#changing-logging-verbosity-at-runtime) for more details. ([#1367](https://github.com/awslabs/mountpoint-s3/pull/1367))
* Use the Runtime type in the prefetcher. ([#1382](https://github.com/awslabs/mountpoint-s3/pull/1382))
* Move CliArgs and related functions to the mountpoint-s3 crate. ([#1401](https://github.com/awslabs/mountpoint-s3/pull/1401))
* Update underlying S3 client version. ([#1405](https://github.com/awslabs/mountpoint-s3/pull/1405/))

## v0.1.3 (April 9, 2025)

* Address an issue introduced in v0.1.1 that could affect throughput and memory usage in
  workloads with many concurrent random read operations.
  ([#1355](https://github.com/awslabs/mountpoint-s3/pull/1355))

## v0.1.2 (April 3, 2025)

* Reduce memory usage for strings in inode metadata.
  ([#1346](https://github.com/awslabs/mountpoint-s3/pull/1346))

## v0.1.1 (April 1, 2025)

* Address an issue in GetObject requests that could result in read operations to fail.
  ([#1334](https://github.com/awslabs/mountpoint-s3/pull/1334))

## v0.1.0 (March 14, 2025)

* Extract all of the `mountpoint-s3` binary code into this library crate
  ([#1304](https://github.com/awslabs/mountpoint-s3/pull/1304))
