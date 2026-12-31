## Unreleased (SDK branch)

### Breaking changes

* AWS credential resolution changes:
  * When a credentials source is configured but fails, such as a role or web identity whose STS request fails, a `credential_process` command that fails, a `source_profile` loop or a shared file that fails to parse, Mountpoint fails to mount with that source's error. Previously, Mountpoint would move on to the next source, such as the instance's role from instance metadata.
  * Roles from a profile get session names such as `assume-role-from-profile-<timestamp>` in place of `aws-common-runtime-profile-config-<timestamp>`, unless the profile's `role_session_name` sets one. Web identity sessions get names such as `web-identity-token-<timestamp>` in place of random UUIDs, unless `AWS_ROLE_SESSION_NAME` sets one. Web identity configured in a profile takes its session name from the profile's `role_session_name` alone, with `web-identity-token-profile-<timestamp>` as the default. Previously, `AWS_ROLE_SESSION_NAME` would take precedence there too. Update the IAM policies and CloudTrail queries that match the old names.
  * A profile with both `source_profile` and `credential_source` makes Mountpoint fail to mount. Previously, Mountpoint would silently ignore `credential_source` and use `source_profile`.
  * The output of a `credential_process` command must now include `"Version": 1`.
  * Setting `AWS_EC2_METADATA_V1_DISABLED`, or the profile's `ec2_metadata_v1_disabled`, to `true` turns off the IMDSv1 fallback. Previously, Mountpoint would ignore both. The fallback is deprecated. A future release will use only IMDSv2.
* `AWS_EC2_METADATA_DISABLED` disables instance metadata only when it is `true`, for credentials and to detect the region and the instance type. It now also applies to profiles with `credential_source = Ec2InstanceMetadata`. Previously, other values, such as `1`, would also disable it, except for these profiles, which would ignore it.
* STS endpoint and region changes for roles and web identity:
  * The STS endpoint settings, `AWS_ENDPOINT_URL_STS`, `AWS_ENDPOINT_URL`, and the `endpoint_url` and `services` settings of a profile, must now be URLs, such as `https://sts.example.com`. A host name without `https://`, the only form that worked before, makes the role fail.
  * Roles from a profile now send their STS requests to `AWS_ENDPOINT_URL` when `AWS_ENDPOINT_URL_STS` isn't set. If `AWS_ENDPOINT_URL` is an S3 endpoint, also set `AWS_ENDPOINT_URL_STS`, or use `--endpoint-url`, which applies only to S3.
  * Roles from a profile whose `services` section has no `sts` entry send their STS requests to the profile's `endpoint_url`. Previously, they would use the regional STS endpoint.
  * In a chain of roles, where the `source_profile` of a role is itself a role, every STS request goes to the region and endpoint of the selected profile. Previously, each request would use the settings of its own profile.
  * Web identity from environment variables ignores the STS endpoint settings of the profile, `endpoint_url` and `services`. Previously, it would use them when the region came from the profile rather than from `AWS_REGION` or `AWS_DEFAULT_REGION`.
  * Web identity configured in a profile now ignores a `region` in `~/.aws/credentials`. Without a region in `AWS_REGION`, `AWS_DEFAULT_REGION` or `~/.aws/config`, it uses the global STS endpoint, `sts.amazonaws.com`, rather than failing.
  * Web identity uses an STS endpoint set with `AWS_ENDPOINT_URL_STS`, or, for web identity configured in a profile, the `sts` entry of the profile's `services` section. Previously, such an endpoint would make web identity fail.
  * Roles and web identity ignore a blank STS endpoint setting: `AWS_ENDPOINT_URL_STS` or `AWS_ENDPOINT_URL` set to only whitespace, or an empty `endpoint_url` in a profile or in the `sts` entry of its `services` section. Previously, such a setting would make them fail.
  * A role with an STS endpoint but no region sends its STS request to that endpoint. Previously, the role would fail.
  * A role from a profile with an empty `region =` setting uses the global STS endpoint, `sts.amazonaws.com`, rather than failing.
* A CA bundle (`--ca-bundle` or `AWS_CA_BUNDLE`) fails the mount unless Mountpoint can read every certificate in it. Each certificate's `-----BEGIN CERTIFICATE-----` must start a line. Previously, bundles that join files without a final newline or that indent a certificate would mount.

### New features

* Add support for IAM Identity Center (SSO) profiles. After `aws sso login`, Mountpoint gets credentials with the token that the AWS CLI caches.

### Other changes

* Mountpoint sends the file system's metadata requests (HeadObject, ListObjectsV2, DeleteObject and RenameObject) with the AWS SDK for Rust:
  * They are signed with the same credentials as Mountpoint's other requests. They include the ListObjectsV2 request with which Mountpoint checks at startup that it has permission to list the bucket.
  * Mountpoint sends at most as many metadata requests at once as it sends other S3 requests: one for each 0.4 Gbps of the target throughput (`--maximum-throughput-gbps`), and at least 10. Metadata requests have a limit of their own: they don't wait for reads and writes.
  * RenameObject requests are labelled `RenameObject` in the `s3.request_*` metrics. Previously, Mountpoint would label them `PutObject`.
  * Their first-byte latency (`s3.request_first_byte_latency`) runs from handing the request to the HTTP client to receiving the response headers. It now includes sending the request and, when no idle connection is available, opening a connection with its TLS handshake.
  * Their total latency (`s3.request_total_latency`) includes parsing the response, such as the listing of a ListObjectsV2 request.
  * Mountpoint logs them under the target `mountpoint_s3_fs::s3::request`: a failed request as `S3 request failed` at the WARN level (DEBUG for HTTP 404), with the operation, HTTP status, S3 error code and request ids. With `--debug`, it also logs when each request starts, finishes or is canceled and when one of its attempts fails and is retried.
* `--debug-crt` is renamed `--debug-s3-client`. The old name still works. It enables the debug logs of the libraries that Mountpoint uses, such as the AWS Common Runtime and the AWS SDK for Rust. `--debug` enables the debug logs of Mountpoint only.
* The credentials of roles from a profile last for STS's default duration of 1 hour rather than 15 minutes.

## Unreleased

## v1.26.0 (December 10, 2026)

* Mountpoint is now built and packaged on AL2023, but still uses glibc 2.17. The mount-s3.rpm includes a SHA256 digest which is required for certain FIPS enabled operating systems. ([#2045](https://github.com/awslabs/mountpoint-s3/pull/2045))
* Fix the file state after a failed upload. With `--incremental-upload`, a failed `fsync`, or a failed `close` from another process, left the file unusable: later opens, reads, appends and deletes failed. When an upload deferred by a `close` from another process failed, the next `open` failed too, while the writer's `close` reported success. The `open` now sees the file as it was last uploaded. The writer's `close` reports the error. A failed upload of a file in a new directory no longer makes the directory disappear. ([#2071](https://github.com/awslabs/mountpoint-s3/pull/2071))
* Renaming or deleting a file whose upload was deferred by a `close` from another process, or renaming another file onto it, now completes the upload first instead of failing. ([#2071](https://github.com/awslabs/mountpoint-s3/pull/2071))
* Reduce the number of threads and file descriptors Mountpoint uses on instances with more than 192 vCPUs. In our testing, this also lowered Mountpoint's CPU usage while maintaining or slightly improving throughput. ([#2083](https://github.com/awslabs/mountpoint-s3/pull/2083))
* Fix Mountpoint switching to a different AWS credentials source when the one it is using fails. ([#2049](https://github.com/awslabs/mountpoint-s3/pull/2049))
* Fix the local disk cache (`--cache`) exceeding `--max-cache-size`, or leaving less than 5% of its file system free without `--max-cache-size`, by up to one block per cache write in progress. ([#2041](https://github.com/awslabs/mountpoint-s3/pull/2041))
* Fix renaming files in directory buckets when the object key of the file, which includes its directories and the `--prefix`, has non-ASCII characters, a newline, a `%` followed by two hexadecimal digits or a space at the start or end. Such renames failed or renamed another file. For example, renaming `a%41b.txt` renamed `aAb.txt` if that file existed. Otherwise the rename failed with "No such file or directory". ([#2077](https://github.com/awslabs/mountpoint-s3/pull/2077))
* Update the internal S3 client to use the latest release of the AWS Common Runtime (CRT) libraries. ([#2049](https://github.com/awslabs/mountpoint-s3/pull/2049), [#2087](https://github.com/awslabs/mountpoint-s3/pull/2087))

## v1.25.0 (November 12, 2026)

### Breaking changes

* Amazon Linux 2 reached end of support on June 30, 2026 and is no longer tested. Mountpoint for Amazon S3 releases may continue to install and run on it, but we recommend upgrading to Amazon Linux 2023. ([#2033](https://github.com/awslabs/mountpoint-s3/pull/2033))
* Mountpoint now fails to start when `AWS_MAX_ATTEMPTS` is not a positive integer. Previously `0` selected 4 attempts and other invalid values were silently ignored. ([#1996](https://github.com/awslabs/mountpoint-s3/pull/1996))

### Other changes
* Fix Mountpoint failing to start with a 30 second timeout when `--cache` contains a large cache left over from a previous run. Mountpoint no longer enforces a timeout while it removes the old cache, so starting can take as long as the removal does, and it prints a warning if the removal takes longer than 30 seconds. The rest of the mount still fails if it makes no progress for 30 seconds. ([#2024](https://github.com/awslabs/mountpoint-s3/pull/2024))
* Detect the EC2 instance type from the instance's DMI tables before querying IMDS. Where IMDS is disabled or unreachable, the default target throughput now matches the instance's network bandwidth instead of falling back to 10 Gbps. This can increase memory and network usage; use `--maximum-throughput-gbps 10` to keep the previous target. ([#2006](https://github.com/awslabs/mountpoint-s3/pull/2006))
* Add the unstable `UNSTABLE_MOUNTPOINT_DISABLE_RETRY_QUOTA` environment variable. When set to `true`, Mountpoint keeps retrying throttled requests up to the maximum number of attempts even while S3 keeps throttling, instead of failing them without retrying once its retry quota runs out. See [the configuration documentation](https://github.com/awslabs/mountpoint-s3/blob/main/doc/CONFIGURATION.md#retry-quota). ([#2032](https://github.com/awslabs/mountpoint-s3/pull/2032))
* Fix `AWS_MAX_ATTEMPTS=1` still retrying failed S3 requests up to 3 times. ([#1996](https://github.com/awslabs/mountpoint-s3/pull/1996))
* Fix Mountpoint failing to start when `AWS_MAX_ATTEMPTS` is set to more than 64. ([#2010](https://github.com/awslabs/mountpoint-s3/pull/2010))
* Use a single event loop thread to query the EC2 instance metadata service (IMDS) at startup, instead of a number of threads that scales with the CPU count. ([#2034](https://github.com/awslabs/mountpoint-s3/pull/2034))
* Fix memory allocator background threads not running when Mountpoint runs in background mode (the default, without `--foreground`). These threads return freed memory to the operating system, which otherwise happens on the threads serving file system requests. ([#1999](https://github.com/awslabs/mountpoint-s3/pull/1999))
* Fix S3 CRT client metrics (`s3.client.*`) not updating on every metrics publication cycle for requests lasting longer than five seconds. These gauges are now sampled when metrics are published, rather than only when a new S3 request starts. ([#1957](https://github.com/awslabs/mountpoint-s3/pull/1957) by @ziwon)
* Fix files and directories created through Mountpoint being reported as missing after an earlier lookup of the same name failed, when negative metadata caching is enabled (`--metadata-ttl` or `--negative-metadata-ttl`). Lookups could return `ENOENT` until the negative cache entry expired once the kernel had forgotten the new inode. ([#1985](https://github.com/awslabs/mountpoint-s3/pull/1985) by @samridh10exe)
* Fix existing directories incorrectly appearing as missing when S3 returns an empty page of listing results. ([#1954](https://github.com/awslabs/mountpoint-s3/pull/1954) by @cayoub-oai)
* Fix directory listings ending early when S3 returns an empty page of listing results. `readdir` now keeps listing until it finds entries or reaches the last page. ([#2023](https://github.com/awslabs/mountpoint-s3/pull/2023) by @Manishram-ai)
* Fix a deadlock that could make the file system hang when the kernel forgets a file or directory while another file in the same directory is renamed, or while the directory is opened for listing with files still being written in it. ([#1995](https://github.com/awslabs/mountpoint-s3/pull/1995))
* Make `--incremental-upload` consistently check for concurrent writes when appending (i.e. without `O_TRUNC`), even at offset 0. Previously, appending to an existing empty object could silently overwrite another writer's changes instead of failing with `EIO`. ([#1970](https://github.com/awslabs/mountpoint-s3/pull/1970) by @yerzhan7)
* Update the internal S3 client to use the latest release of the AWS Common Runtime (CRT) libraries. ([#1967](https://github.com/awslabs/mountpoint-s3/pull/1967), [#2010](https://github.com/awslabs/mountpoint-s3/pull/2010), [#2020](https://github.com/awslabs/mountpoint-s3/pull/2020))

## v1.24.0 (August 24, 2026)

### New features

* Mountpoint now supports setting a target for total memory usage via the `--memory-target` CLI argument. This target is not a guaranteed limit but Mountpoint manages the memory available for data buffers to stay within the target: under memory pressure it slows down I/O, reclaims buffers it no longer needs and reduces prefetching. See [the configuration documentation](https://github.com/awslabs/mountpoint-s3/blob/main/doc/CONFIGURATION.md#configuring-memory-usage). ([#1936](https://github.com/awslabs/mountpoint-s3/pull/1936))

### Breaking changes

* Mountpoint now limits how many files can be open for writing at the same time, derived from `--memory-target` and `--write-part-size`. Once the limit is reached, opening a file for writing fails with `ENOMEM` until an existing write file handle is closed. See [the configuration documentation](https://github.com/awslabs/mountpoint-s3/blob/main/doc/CONFIGURATION.md#maximum-number-of-files-open-for-writing) for how the limit is calculated. ([#1936](https://github.com/awslabs/mountpoint-s3/pull/1936))

### Other changes

* Mountpoint now fails at startup if `--read-part-size` exceeds the memory available for data buffers and `--memory-target` was set explicitly. If the memory target is the default, the read part size is reduced to fit and a warning is logged instead. ([#1936](https://github.com/awslabs/mountpoint-s3/pull/1936))
* Add experimental metrics for observing memory pressure: `experimental.pool.allocation_queue_depth`, `experimental.pool.allocation_queue_wait`, `experimental.mem.cursor_resets`, `experimental.mem.seek_window_resets`, and `experimental.fs.write_handle_limit_exceeded`. See [the metrics documentation](https://github.com/awslabs/mountpoint-s3/blob/main/doc/METRICS.md). ([#1936](https://github.com/awslabs/mountpoint-s3/pull/1936))
* Change memory pool metrics in logs. `pool.reserved_bytes` is replaced by `pool.acquired_bytes` and `pool.bytes_in_use`, `pool.allocated_bytes` and `pool.allocate_latency_us` are new, and the `size` dimension on `pool.allocated_pages`, `pool.empty_pages`, `pool.slack_bytes` and `pool.trim_pages` is renamed to `buffer_size`. ([#1936](https://github.com/awslabs/mountpoint-s3/pull/1936))
* `--read-only` may now be used with a FUSE file descriptor mount point (`/dev/fd/N`), where it is accepted as a statement that the caller performed the mount read-only. Mountpoint refuses file system operations that would modify a read-only mount with `EROFS`. ([#1939](https://github.com/awslabs/mountpoint-s3/pull/1939) by @yerzhan7)
* Fix cgroup memory limit detection for inherited limits from parent slices. ([#1933](https://github.com/awslabs/mountpoint-s3/pull/1933) by @Priyankakarumuru1)
* Update the EC2 instance network throughput table used to auto-configure the default target throughput. ([#1895](https://github.com/awslabs/mountpoint-s3/pull/1895) by @jet-tong)

## v1.23.0 (July 20, 2026)

* Add `--ca-bundle` flag (and `AWS_CA_BUNDLE` environment variable fallback) for trusting a custom certificate authority when Mountpoint makes HTTPS calls. ([#1834](https://github.com/awslabs/mountpoint-s3/pull/1834) by @yerzhan7)
* Add support for CRC64NVME full-object checksums on uploads. The `--upload-checksums` argument now accepts `crc64nvme` in addition to the existing `crc32c` and `off` values. CRC32C continues to use S3's composite (checksum-of-checksums) format on multipart uploads; CRC64NVME uses S3's `FULL_OBJECT` mode. Both algorithms work end-to-end on atomic and incremental upload paths. Note for downstream consumers: on multipart objects, `GetObjectAttributes` reports `ChecksumType: FULL_OBJECT` for CRC64NVME (vs. `COMPOSITE` for CRC32C), and the `x-amz-checksum-crc64nvme` header value is the full-object hash with no `-<part-count>` suffix. Tooling that strips the composite `-N` suffix or assumes `COMPOSITE` should branch on the algorithm. ([#1838](https://github.com/awslabs/mountpoint-s3/pull/1838) by @alecrubin)
* Add support for automatic content type detection on file uploads. When the `--infer-content-type` flag is specified, Mountpoint will infer the `Content-Type` of new objects based on their file extension instead of using the default `binary/octet-stream`. ([#1790](https://github.com/awslabs/mountpoint-s3/pull/1790) by @Zxilly)
* Fix credential resolution when using a source profile with STS Web Identity. ([#1889](https://github.com/awslabs/mountpoint-s3/pull/1889) by @passaro)
* Fix memory limiter ignoring container cgroup memory limits, which could cause out-of-memory issues in memory-constrained containers. ([#1806](https://github.com/awslabs/mountpoint-s3/pull/1806) by @yerzhan7)
* Reduce peak memory usage of incremental (append) uploads by removing an unnecessary buffer copy in the internal S3 client. ([#1882](https://github.com/awslabs/mountpoint-s3/pull/1882) by @yerzhan7)
* Add additional debug information to FUSE operation logs including the ID of the process triggering the file system operation. ([#1718](https://github.com/awslabs/mountpoint-s3/pull/1718) by @mansi153)
* Allow mounting on top of `autofs` managed directories. ([#1762](https://github.com/awslabs/mountpoint-s3/pull/1762) by @kiron1)

## v1.22.3 (April 28, 2026)

* Improve error message when S3 Express session creation fails. ([#1793](https://github.com/awslabs/mountpoint-s3/pull/1793))
* Update the internal S3 client to use the latest release of the AWS Common Runtime (CRT) libraries. ([#1819](https://github.com/awslabs/mountpoint-s3/pull/1819))

## v1.22.2 (Mar 20, 2026)

* Signing key rotation: We have updated the GnuPG key used to sign new Mountpoint for Amazon S3 releases. If you are following the [Verifying the signature of the Mountpoint for Amazon S3 package](https://github.com/awslabs/mountpoint-s3/blob/main/doc/INSTALL.md#optional-verifying-the-signature-of-the-mountpoint-for-amazon-s3-package) instructions, make sure to use the latest version of the KEYS file.
* Update the internal S3 client to use the latest release of the AWS Common Runtime (CRT) libraries. ([#1778](https://github.com/awslabs/mountpoint-s3/pull/1778))

## v1.22.1 (March 9, 2026)

* Fix a race condition where concurrent operations after closing a truncated file could result in I/O errors on subsequent reads. The issue was introduced in v1.22.0. ([#1781](https://github.com/awslabs/mountpoint-s3/pull/1781))
* Fix incorrect validation of default data cache limit which would cause Mountpoint to preserve less than 5% of available space ([#1779](https://github.com/awslabs/mountpoint-s3/pull/1779))

## v1.22.0 (January 22, 2026)

### Breaking changes

* Address an issue where opening a file for reading/writing immediately after the file had been closed would occasionally fail. Since this release, opening a new file handle after close will succeed and trigger the completion of a deferred upload if required. As a consequence, duplicate references to the closed file handle will become invalid and read or write operations on them will fail. See [this section in the semantics documentation](https://github.com/awslabs/mountpoint-s3/blob/main/doc/SEMANTICS.md#close-and-re-open) for details. ([#1704](https://github.com/awslabs/mountpoint-s3/pull/1704))

### Other changes

* Add metric to track cache hit rate in logs. ([#1716](https://github.com/awslabs/mountpoint-s3/pull/1716))
* Remove redundant cache metrics in logs. ([#1716](https://github.com/awslabs/mountpoint-s3/pull/1716), [#1721](https://github.com/awslabs/mountpoint-s3/pull/1721))
* Update cache metrics for consistency. ([#1721](https://github.com/awslabs/mountpoint-s3/pull/1721), [#1738](https://github.com/awslabs/mountpoint-s3/pull/1738))
* Add cache metrics for OTLP export. ([#1724](https://github.com/awslabs/mountpoint-s3/pull/1724))

## v1.21.0 (Oct 30, 2025)

### New features

* Mountpoint for Amazon S3 adds support for exporting metrics using OTel Protocol. See [METRICS documentation](https://github.com/awslabs/mountpoint-s3/blob/main/doc/METRICS.md). ([1685](https://github.com/awslabs/mountpoint-s3/pull/1685))

### Other changes

* Change default logging level from WARN to INFO to improve visibility of Mountpoint operational messages. ([#1605](https://github.com/awslabs/mountpoint-s3/pull/1605), [#1668](https://github.com/awslabs/mountpoint-s3/pull/1668))
* Change FUSE and S3 request metric names in logs. ([#1630](https://github.com/awslabs/mountpoint-s3/pull/1630), [#1653](https://github.com/awslabs/mountpoint-s3/pull/1653))
* Change metric logging format to add metric units. ([#1677](https://github.com/awslabs/mountpoint-s3/pull/1677))
* Fixed "file does not exist" errors during concurrent directory listing operations. ([#1648](https://github.com/awslabs/mountpoint-s3/pull/1648))

## v1.20.0 (Sep 12, 2025)

* Adopt a unified memory pool to reduce overall memory usage. ([#1511](https://github.com/awslabs/mountpoint-s3/pull/1511))
* Log messages now include the thread ID that logged the message, like "ThreadId(01)", after the level. ([#1460](https://github.com/awslabs/mountpoint-s3/pull/1460))
* Fix issue preventing incremental upload to handle very large write part sizes. ([#1538](https://github.com/awslabs/mountpoint-s3/pull/1538))
* Fix race condition that could cause Mountpoint to panic on unlink. ([#1596](https://github.com/awslabs/mountpoint-s3/pull/1596))
* Downgrade ioctl operation logging level from WARN to DEBUG to reduce log noise. ([#1598](https://github.com/awslabs/mountpoint-s3/pull/1598))
* Support NO_PROXY environment variable similar to curl. ([#1520](https://github.com/awslabs/mountpoint-s3/pull/1520), [#532](https://github.com/awslabs/aws-c-http/pull/532), [#322](https://github.com/awslabs/mountpoint-s3/issues/322))

## v1.19.0 (Jun 19, 2025)

* Add support for renaming files using the RenameObject API when mounting directory buckets in S3 Express One Zone. ([#1468](https://github.com/awslabs/mountpoint-s3/pull/1468))

## v1.18.0 (May 30, 2025)

### New features

* Allow launching Mountpoint from the `/etc/fstab` file. See [Automatically mounting an S3 bucket at boot](https://github.com/awslabs/mountpoint-s3/blob/main/doc/CONFIGURATION.md#automatically-mounting-an-s3-bucket-at-boot) for more details ([#1441](https://github.com/awslabs/mountpoint-s3/pull/1441), [#1362](https://github.com/awslabs/mountpoint-s3/pull/1362), [#1434](https://github.com/awslabs/mountpoint-s3/pull/1434))
* Allow passing in s3:// URIs as the first argument to Mountpoint. The `--prefix` option is not allowed if using an S3 URI. ([#1434](https://github.com/awslabs/mountpoint-s3/pull/1434))
* Allow passing in s3:// URIs to the `--cache-xz` parameter. Use of prefixes is still unsupported. ([#1434](https://github.com/awslabs/mountpoint-s3/pull/1434))

## v1.17.0 (May 12, 2025)

### New features

* Allow changing log level dynamically with `USR2` signal. See [Changing logging verbosity at runtime](https://github.com/awslabs/mountpoint-s3/blob/main/doc/LOGGING.md#changing-logging-verbosity-at-runtime) for more details. ([#1367](https://github.com/awslabs/mountpoint-s3/pull/1367))

### Other changes

* Fix compatibility issue with S3-like services by removing `Content-Length: 0` header from GET, HEAD, and DELETE requests.
  ([#1381](https://github.com/awslabs/mountpoint-s3/issues/1381), [awslabs/aws-c-s3#516](https://github.com/awslabs/aws-c-s3/pull/516))
* Enable caching of credentials when `--profile` CLI argument is used. ([#1398](https://github.com/awslabs/mountpoint-s3/pull/1398))
* Update target throughput settings for new EC2 instance types. ([#1369](https://github.com/awslabs/mountpoint-s3/pull/1369))

## v1.16.2 (April 9, 2025)

* Address an issue introduced in v1.16.0 that could affect throughput and memory usage in
  workloads with many concurrent random read operations.
  ([#1355](https://github.com/awslabs/mountpoint-s3/pull/1355))

## v1.16.1 (April 3, 2025)

* Reduce memory usage for strings in inode metadata. ([#1346](https://github.com/awslabs/mountpoint-s3/pull/1346))

## v1.16.0 (April 1, 2025)

### New features

* Mountpoint for Amazon S3 adds support for S3 Access Points for directory buckets in AWS Dedicated Local Zones. ([aws-c-s3#502](https://github.com/awslabs/aws-c-s3/pull/502/))

### Other changes

* Reduce memory usage when using the `--prefix` flag. ([#1303](https://github.com/awslabs/mountpoint-s3/pull/1303))
* Add support for endpoint override in credential providers. ([aws-c-auth#263](https://github.com/awslabs/aws-c-auth/pull/263/))
* Address an issue in GetObject requests that could result in read operations to fail.
  ([#1334](https://github.com/awslabs/mountpoint-s3/pull/1334))

### Breaking changes

* The logging target used by a significant amount of Mountpoint code has changed. Some logs originally written under the `mountpoint_s3` target are now written under `mountpoint_s3_fs`. You may need to update any code configuring or filtering logging. ([#1304](https://github.com/awslabs/mountpoint-s3/pull/1304))

## v1.15.0 (February 27, 2025)

### New features

* Add a new command-line argument `--negative-metadata-ttl` to independently set the time-to-live (TTL) for cached negative entries.
  ([#1246](https://github.com/awslabs/mountpoint-s3/pull/1246))

### Other changes

* Add support for appending to objects originally uploaded with a CRC64-NVME checksum. ([#1235](https://github.com/awslabs/mountpoint-s3/pull/1235))
* Add a package for SUSE Linux Enterprise Server (SLES). ([#1278](https://github.com/awslabs/mountpoint-s3/pull/1278))
* Add retries for the ECS credentials provider. ([aws-c-auth#259](https://github.com/awslabs/aws-c-auth/pull/259/))

### Breaking changes

* CLI flags `--sse` and `--sse-kms-key-id` are now applied to object uploads to the xz cache. ([#1257](https://github.com/awslabs/mountpoint-s3/pull/1257))

## v1.14.0 (January 10, 2025)

### New features

* Mountpoint now supports specifying an open FUSE file descriptor in place of the mount path by using the syntax `/dev/fd/N`.
  See [mounthelper.go](https://github.com/awslabs/mountpoint-s3/tree/main/examples/fuse-fd-mount-point/mounthelper.go) as an example usage and see [Configuring mount point](https://github.com/awslabs/mountpoint-s3/blob/main/doc/CONFIGURATION.md#providing-a-fuse-file-descriptor-for-mounting) about more details on configuring this feature. ([#1103](https://github.com/awslabs/mountpoint-s3/pull/1103))

## v1.13.1 (January 10, 2025)

Erroneously includes the FUSE file descriptor feature released in 1.14.0.

### Other changes

* Fix an issue where an interrupt during `readdir` syscall leads to an error. ([#965](https://github.com/awslabs/mountpoint-s3/pull/965))
* Fix an issue where the source bucket of a shared cache block was not correctly validated ([#1208](https://github.com/awslabs/mountpoint-s3/pull/1208))

## v1.13.0 (December 2, 2024)

### New features

* Amazon S3 introduces support for AWS Dedicated Local Zones. (awslabs/aws-c-s3#465)

## v1.12.0 (November 25, 2024)

### New features

* Mountpoint now offers a new command-line flag `--incremental-upload`, available when mounting directory buckets in S3 Express One Zone. When set, Mountpoint will perform all uploads incrementally and support appending to existing objects. ([#1165](https://github.com/awslabs/mountpoint-s3/pull/1165))

### Other changes

* Implement statfs to report non-zero synthetic values. This may unblock applications which rely on verifying there is available space before creating new files. ([#1118](https://github.com/awslabs/mountpoint-s3/pull/1118))

## v1.11.0 (November 21, 2024)

### New features

* Mountpoint now offers a new command-line argument `--cache-xz <BUCKET>` which enables caching of object content to the specified bucket on S3 Express One Zone. To get started, see the [shared cache section of the configuration documentation](https://github.com/awslabs/mountpoint-s3/blob/main/doc/CONFIGURATION.md#shared-cache). ([#1145](https://github.com/awslabs/mountpoint-s3/pull/1145))

### Other changes

* Fix an issue where `fstat` would fail and return `ESTALE` when invoked on a file descriptor after a successful `fsync`. ([#1085](https://github.com/awslabs/mountpoint-s3/pull/1085))
* Mountpoint now configures FUSE to allow up to 64 background requests to be in flight. This is expected to improve read throughput for some use cases. ([#1137](https://github.com/awslabs/mountpoint-s3/pull/1137))

## v1.10.0 (October 15, 2024)

### New features

* Mountpoint now automatically adjusts its prefetcher read window size based on available system memory. This reduces the risk of Mountpoint potentially consuming all available system memory in cases where a large number of file handles are read from concurrently. ([#1013](https://github.com/awslabs/mountpoint-s3/pull/1013))

### Breaking changes

* When configured to log to a directory, Mountpoint now includes a random string following the timestamp in the file name.
  Previously, multiple Mountpoint processes would write to the same log file causing log entries to be interleaved.
  ([#1041](https://github.com/awslabs/mountpoint-s3/pull/1041))

### Other changes

* When updating the local disk cache, Mountpoint now writes to disk asynchronously, without blocking the read path. The change favours cold cache reads but may result in additional initial cache misses in highly concurrent workloads. ([#1029](https://github.com/awslabs/mountpoint-s3/pull/1029))

## v1.9.1 (September 19, 2024)

### Other changes

* Add AWS ISO partitions to STS credential provider. ([awslabs/aws-c-auth#253](https://github.com/awslabs/aws-c-auth/pull/253))
* Fix an issue where `--bind` argument would not be picked up correctly. ([#1020](https://github.com/awslabs/mountpoint-s3/pull/1020))

## v1.9.0

### New features

* Mountpoint now supports specifying one or more network interfaces using `--bind <INTERFACE_NAME>` to be used when making requests to Amazon S3. This feature is work-in-progress and we welcome feedback on it. ([#943](https://github.com/awslabs/mountpoint-s3/pull/943))

### Other changes

* Fix an issue where `credential_process` field would not be picked up correctly when using `source_profile`. ([awslabs/aws-c-auth#245](https://github.com/awslabs/aws-c-auth/pull/245))
* Fix an issue where `credential_process` field would not be picked up correctly when using `--profile <AWS_PROFILE>`. ([awslabs/aws-c-auth#245](https://github.com/awslabs/aws-c-auth/pull/245))
* Re-implement prefetcher using CRT's flow-control: customers may experience improvement in bandwidth when reading multiple files concurrently and reduced memory consumption. ([#980](https://github.com/awslabs/mountpoint-s3/pull/980))

## v1.8.0

### New features

* Mountpoint now offers two new command-line arguments `--read-part-size <SIZE>` and `--write-part-size <SIZE>` which allow to specify different part sizes to be used when reading and writing respectively. ([#949](https://github.com/awslabs/mountpoint-s3/pull/949))

### Other changes

* Support added for providing `external_id` when defining AWS profiles in a config file. ([#962](https://github.com/awslabs/mountpoint-s3/pull/962))
* Fix issue where empty environment variables for STS web identity credentials could cause segmentation fault. ([#963](https://github.com/awslabs/mountpoint-s3/pull/963))

## v1.7.2 (June 17, 2024)

### Other changes

* Fix an issue where reading a file through Mountpoint could fail, even if the corresponding S3 GetObject request had succeeded. ([#917](https://github.com/awslabs/mountpoint-s3/pull/917))

## v1.7.1 (June 14, 2024)

### Breaking changes
* Mountpoint supports specifying KMS server-side encryption for new object uploads using the key ARN only. Mountpoint now validates the value provided with `--sse-kms-key-id` at mount time. This prevents an issue where Mountpoint could crash when uploading a file with KMS key identifiers other than the key ARN. ([#908](https://github.com/awslabs/mountpoint-s3/pull/908))

## v1.7.0 (June 6, 2024)

### New features
* Metadata caching can now be configured independently of data caching. When passing the `--metadata-ttl <seconds>` argument without also specifying `--cache <directory>`, Mountpoint will cache file metadata in memory for up to the given TTL, but will not cache object data. The `--metadata-ttl` argument also accepts two special values: `minimal` to enable only the minimal necessary caching, and `indefinite` to cache indefinitely. These modes can help accelerate workloads that touch many files but do not need to cache object data for re-use (for example, listing a directory and then reading each file within it once). ([#855](https://github.com/awslabs/mountpoint-s3/pull/855))

### Breaking changes
* The `--metadata-ttl 0` setting is no longer supported and will be removed in a future release. The new `--metadata-ttl minimal` has a similar effect, but behaves better when latency for S3 requests is high. ([#855](https://github.com/awslabs/mountpoint-s3/pull/855))
* When using the `--cache` flag, the default metadata TTL is now set to 60 seconds (`--metadata-ttl 60`) instead of 1 second. ([#855](https://github.com/awslabs/mountpoint-s3/pull/855))
* Mountpoint now uses [STS regionalized endpoints](https://docs.aws.amazon.com/sdkref/latest/guide/feature-sts-regionalized-endpoints.html) when assuming IAM roles configured in a CLI profile. If you specify a region in your CLI profile and want Mountpoint to use a role from that profile you have to make sure Mountpoint can access STS regionalized endpoints. This allows Mountpoint to assume an IAM role in regions outside of the `aws` partition. ([#877](https://github.com/awslabs/mountpoint-s3/pull/877))

### Other changes
* The checksum algorithm to use for uploads to S3 can now be chosen with the `--upload-checksums <ALGORITHM>` command-line argument. The only supported values in this release are `crc32c` (the default, and the existing behavior) and `off`, which disables including checksums in uploads. The `off` value allows uploads to S3 implementations that do not support [additional checksums](https://aws.amazon.com/blogs/aws/new-additional-checksum-algorithms-for-amazon-s3/). This option defaults to `off` when the bucket name is an S3 on Outposts bucket access point (either an ARN or a bucket alias). ([#849](https://github.com/awslabs/mountpoint-s3/pull/849))
* Fixed an issue where Mountpoint did not send the `Content-Length` header when creating multi-part uploads. ([#875](https://github.com/awslabs/mountpoint-s3/pull/875))
* Fixed an issue where Mountpoint could not assume an IAM role specified in a CLI profile with `EcsContainer` as a credential source. ([#875](https://github.com/awslabs/mountpoint-s3/pull/875))
* Added support for `AWS_ENDPOINT_URL` environment variable. ([#895](https://github.com/awslabs/mountpoint-s3/pull/895))

## v1.6.0 (April 11, 2024)

### New features
* Mountpoint for Amazon S3 now supports specifying an AWS Key Management Service (AWS KMS) key for server-side encryption with KMS (SSE-KMS) when mounting an S3 bucket or prefix. ([#839](https://github.com/awslabs/mountpoint-s3/pull/839))

### Breaking changes
* No breaking changes.

### Other changes
* Mountpoint now retries S3 requests up to a total of 10 attempts (up from 4), which should make file operations more robust to transient failures or throttling. The maximum number of attempts can be overridden by setting the `AWS_MAX_ATTEMPTS` environment variable. ([#830](https://github.com/awslabs/mountpoint-s3/pull/830))
* Fix an issue where Mountpoint could become unresponsive after opening too many files in write mode. ([#832](https://github.com/awslabs/mountpoint-s3/pull/832))
* Add support for `rewinddir` by restarting `readdir` if offset is zero. ([#825](https://github.com/awslabs/mountpoint-s3/pull/825))

## v1.5.0 (March 7, 2024)

### New features
* When caching is enabled, Mountpoint also remembers when objects do **not** exist, in order to reduce repeated lookups. ([#696](https://github.com/awslabs/mountpoint-s3/pull/696))

### Other changes
* Cancel S3 requests when dropped. Addresses an issue where the prefetcher could keep streaming up to 2GB of data that would never be used. ([#794](https://github.com/awslabs/mountpoint-s3/pull/794))
* Improve read throughput in more non-sequential access patterns by better accounting for the progress of in-flight prefetch requests. ([#797](https://github.com/awslabs/mountpoint-s3/pull/797))
* Stop limiting the number of connections based on the number of known IPs when connecting to S3. Improves maximum throughput on S3 Express. ([#796](https://github.com/awslabs/mountpoint-s3/pull/796))

## v1.4.1 (February 16, 2024)

### Other changes
* Fix an issue where read file handles could be closed too early, leading to bad file descriptor errors on subsequent reads. As a consequence of this fix, opening an existing file to overwrite it **immediately** after closing a read file handle may occasionally fail with an "Operation not permitted" error. In such cases, Mountpoint logs will also report that the file is "not writable while being read". ([#751](https://github.com/awslabs/mountpoint-s3/pull/751))
* File handles are no longer initialized lazily. Lazy initialization was introduced in version 1.4.0 but is reverted in this change. If upgrading from 1.4.0, you may see errors that were previously deferred until read/write now raised at open time. ([#751](https://github.com/awslabs/mountpoint-s3/pull/751))

## v1.4.0 (January 26, 2024)

### New features
* Allow file overwrites when mounting with `--allow-overwrite` option. The upload will start as soon as Mountpoint receives `write` request and cannot be aborted. Once it is started the file is guaranteed to be overwritten. ([#487](https://github.com/awslabs/mountpoint-s3/pull/487))

### Breaking changes
* No breaking changes.

### Other changes
* Update default network throughput values for newer EC2 instance types. ([#702](https://github.com/awslabs/mountpoint-s3/pull/702))
* Improve error logging for various unsupported operations. ([#699](https://github.com/awslabs/mountpoint-s3/pull/699))
* Fix a race condition where calling `mknod` and `forget` under the same directory could cause Mountpoint to hang indefinitely. ([#711](https://github.com/awslabs/mountpoint-s3/pull/711))

## v1.3.2 (January 11, 2024)

### Breaking changes
* No breaking changes.

### Other changes
* Log messages now include file names and S3 keys more consistently.
  ([#665](https://github.com/awslabs/mountpoint-s3/pull/665))
* Successful mount message is now output to stdout for both foreground and background mode.
  ([#668](https://github.com/awslabs/mountpoint-s3/pull/668))
* Added new metric tracking contiguous reads.
  This new metric may be used to help understand how much data is being read successfully using prefetching
  before needing to discard prefetched progress when seeking around the file.
  ([#629](https://github.com/awslabs/mountpoint-s3/pull/629))
* Fix a race condition where FUSE `read` operations may have completed and subsequently sent back to the Kernel
  while locks were still being held on a file handle.
  If a FUSE `release` operation was executed while the file handle was still held by `read`,
  this would result in the file handle never being deallocated.
  ([#691](https://github.com/awslabs/mountpoint-s3/pull/691))

## v1.3.1 (November 30, 2023)

### Breaking changes
* No breaking changes.

### Other changes
* Fix an issue where Mountpoint could crash on launch when overriding the default part size with values that are not multiples of 1024. ([#649](https://github.com/awslabs/mountpoint-s3/pull/649))

## v1.3.0 (November 28, 2023)

### New features
* Mountpoint now supports resolving S3 Express One Zone endpoints and the new SigV4-Express signing algorithm will be used for S3 Express One Zone buckets. Note that `readdir` results on these buckets will not be ordered because ListObjectsV2 is unordered on S3 Express. ([#642](https://github.com/awslabs/mountpoint-s3/pull/642))

### Breaking changes
* No breaking changes.

### Other changes
* New Mountpoint cache directories will be created with owner access only permission. Additionally, the cache directory will be removed entirely at mount time rather than just the contents. ([#637](https://github.com/awslabs/mountpoint-s3/pull/637))

## v1.2.0 (November 22, 2023)

### New features
* Introduced optional caching of object metadata and content, in order to allow reduced cost and improved performance for repeated reads to the same files. To get started, see the [caching section of the configuration documentation](https://github.com/awslabs/mountpoint-s3/blob/main/doc/CONFIGURATION.md#caching-configuration). ([#622](https://github.com/awslabs/mountpoint-s3/pull/622))

### Breaking changes
* No breaking changes.

## v1.1.1 (November 14, 2023)

### Breaking changes
* No breaking changes.

### Other changes
* Some applications that read directory entries out of order (for example, [PHP](https://github.com/awslabs/mountpoint-s3/issues/477)) will now work correctly. ([#581](https://github.com/awslabs/mountpoint-s3/pull/581))
* Fixed a bug that caused file creation to fail if a file with the same name had previously been created with Mountpoint and then deleted remotely. ([#584](https://github.com/awslabs/mountpoint-s3/pull/584))
* Fixed an issue where Mountpoint could time out or hang on launch if IMDS was not available. ([#601](https://github.com/awslabs/mountpoint-s3/pull/601))

## v1.1.0 (October 23, 2023)

### Breaking changes
* Mountpoint will now complete file uploads at `close` time, and `close` will return an error if the upload was not successful. Before this change, `close` did not wait for the upload to complete, which could cause confusing results for applications that try to read a file they just wrote. ([#526](https://github.com/awslabs/mountpoint-s3/pull/526))

### Other changes
* Fixed a bug that caused poor performance for sequential reads in some cases ([#488](https://github.com/awslabs/mountpoint-s3/pull/488)). A workaround we have previously shared for this issue (setting the `--max-threads` argument to `1`) is no longer necessary with this fix. ([#556](https://github.com/awslabs/mountpoint-s3/pull/556))
* Introduced the `--user-agent-prefix <PREFIX>` CLI argument to optionally allow specifying an additional prefix for the HTTP User-Agent header sent with all S3 requests. ([#548](https://github.com/awslabs/mountpoint-s3/pull/548))

## v1.0.2 (September 22, 2023)

### Breaking changes
* No breaking changes.

### Other changes
* New Mountpoint releases are built on CentOS 7 instead of Amazon Linux 2. This lowers the minimum requirement to run Mountpoint to glibc 2.17 or newer. ([#517](https://github.com/awslabs/mountpoint-s3/pull/517))
* Fixed a bug where writing to a file for longer than five minutes will result in a panic. ([#513](https://github.com/awslabs/mountpoint-s3/pull/513))
* Updated the prefetcher to cancel discarded tasks and free up some unused resources on random read workloads. ([#505](https://github.com/awslabs/mountpoint-s3/pull/505))
* Fixed an issue with internal resource cleanup which could lead to Mountpoint hanging after a high number of file uploads. ([#529](https://github.com/awslabs/mountpoint-s3/pull/529))

## v1.0.1 (August 31, 2023)

### Breaking changes
* The permissions CLI flags `--allow-other` and `--allow-root` are now mutually exclusive. `--allow-other` implies `--allow-root`, and so should be used if you want the effect of both flags. ([#475](https://github.com/awslabs/mountpoint-s3/pull/475))

### Other changes
* Added new metrics for object writes, IO sizes, file handles, and directory operations. The existing `fuse.bytes_read` metric has been renamed to `fuse.total_bytes` and is now keyed by operation (`read`/`write`). ([#461](https://github.com/awslabs/mountpoint-s3/pull/461))
* When running in background mode (the default), Mountpoint now correctly closes standard input and output once mounting succeeds. This should fix issues with scripts that try to fork Mountpoint as a background process, which may previously have hung. ([#489](https://github.com/awslabs/mountpoint-s3/pull/489))
* Mountpoint can now read objects in the S3 Glacier Flexible Retrieval and S3 Glacier Deep Archive storage classes if they have been restored. Mountpoint cannot issue restore requests, but if you issue a restore request separately, the restored objects will be readable. ([#467](https://github.com/awslabs/mountpoint-s3/pull/467))

## v1.0.0 (August 8, 2023)

### Breaking changes

* Logging to disk is now disabled by default.
  Logs will no longer be written to `$HOME/.mountpoint-s3/` and should be configured using `--log-directory <DIRECTORY>`.
* Bucket options of `--virtual-addressing` is now removed and `--path-addressing` is changed to `--force-path-style`.
  If `--force-path-style` is not provided, addressing style of endpoint will be resolved automatically.
* The `--thread-count` option has been removed and replaced with `--max-threads` which sets the maximum
  number of threads the FUSE daemon will dynamically spawn to handle requests.

### Other changes

* New bucket options of `--transfer-acceleration` and `--dual-stack` have been added.
* ARN is now also supported as <BUCKET_NAME> to mount the corresponding resource using Mountpoint.

## v0.4.1 (August 4, 2023)

An interim release of the Mountpoint alpha.

## v0.4.0 (August 2, 2023)

An interim release of the Mountpoint alpha.

## v0.3.0 (June 30, 2023)

Initial change log entry.
