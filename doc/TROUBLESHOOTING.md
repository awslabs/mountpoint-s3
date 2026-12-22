# Troubleshooting

This document enumerates a few examples of common error messages, what they mean, and how to resolve them.

Mountpoint is optimized for applications that need high read throughput to large objects, potentially from many clients at once,
and to write new objects sequentially from a single client at a time.
To achieve this, Mountpoint does not implement all the features of a POSIX file system and this may affect compatibility with your application.
For more detailed information, please refer to Mountpoint's [semantics documentation](../doc/SEMANTICS.md).
This document aims to capture errors from the latest versions of Mountpoint.
If you are using an older version of Mountpoint, please refer to older versions of this document.

A great first step for troubleshooting Mountpoint is to inspect its logs,
which are emitted to `journald` by default. See the [logging documentation](LOGGING.md) for more details on how to access Mountpoint logs.

## Random writes

Mountpoint supports writing to a file sequentially. Random writes, or 'out-of-order' writes, will return an error to FUSE which may appear in applications with the error message "Invalid argument".
For example, the following code seeks one byte into the file and writes a single byte using `dd`.

```
$ dd if=/dev/random of=out seek=1 count=1
dd: writing to 'out': Invalid argument
```

In Mountpoint's logs, a warning message will be emitted similar to below:

```
WARN write{req=52 ino=49 fh=3 offset=512 length=512 name="out"}:
mountpoint_s3_fs::fuse: write failed: upload error: out of order write NOT supported by Mountpoint, aborting the upload; expected offset 0 but got 512
```

To work around this, write your file to a temporary location such as `/tmp/`, and copy or move to the mounted directory
after the file is written.

## Writing to an existing file

Trying to open an existing file for writing using Mountpoint without the `--allow-overwrite` flag will fail with the error: `Operation not permitted`.
For example, overwriting an existing file in Mountpoint would result in the following error:

```
$ echo "Overwriting a file..." > existing-file.txt
operation not permitted: existing-file.txt
```

Log entries for overwriting a file looks like one of the following depending on the Mountpoint version:

```
WARN setattr{req=11 ino=2 name="existing-file.txt"}:
mountpoint_s3_fs::fuse: setattr failed: inode error: inode 2 (full key "existing-file.txt") is a remote inode and its attributes cannot be modified
```

```
WARN setattr{req=11 ino=2 name="existing-file.txt"}:
mountpoint_s3_fs::fuse: setattr failed: file overwrite is disabled by default, you need to remount with --allow-overwrite flag and open the file in truncate mode (O_TRUNC) to overwrite it
```

If you want to overwrite a file using Mountpoint, please use `--allow-overwrite` CLI flag during mounting the bucket on a directory.

## Deleting files

Trying to delete a file using Mountpoint (without `--allow-delete` CLI flag), for example test-file.txt, `Operation not permitted` error will be emitted as follows:

```
$ rm test-file.txt
rm: cannot remove 'test-file.txt': Operation not permitted
```

In Mountpoint's logs, a message similar to the one below should be emitted:

```
WARN unlink{req=8 parent=1 name="test-file.txt"}:
mountpoint_s3_fs::fuse: unlink failed: Deletes are disabled. Use '--allow-delete' mount option to enable it.
```

In order to delete files using Mountpoint, you must opt-in using the `--allow-delete` CLI flag.
To learn more about how file deletion works in Mountpoint, please review the [file deletion section of Mountpoint's semantics documentation](https://github.com/awslabs/mountpoint-s3/blob/main/doc/SEMANTICS.md#deletes).

## Listing a directory containing files and directories of the same name

A file system directory cannot contain both a file and a directory of the same name. If your bucket's directory structure would result in this state, only the directory will be accessible. The object will not be accessible.

For example, if a bucket contains the following object keys:

* a
* a/b

When listing the contents of a directory `mnt` with the objects listed above, only the directory `a` would be returned:

```
$ ls mnt/
a
```

Mountpoint logs will show an entry like this:

```
WARN readdir{req=5 ino=1 fh=2 offset=17}:
mountpoint_s3_fs::inode::readdir::ordered: file 'a' (full key "a") is omitted because another directory 'a' exist with the same name
```

When listing the contents of an S3 Express One Zone directory bucket,
both a file and directory of the same name may be shown without the above warning being emitted.
However, only the directory remains accessible to other file operations.
This issue is tracked in [#725](https://github.com/awslabs/mountpoint-s3/issues/725).

For more details on how Mountpoint maps S3 object keys to files and directories, see the [semantics documentation](https://github.com/awslabs/mountpoint-s3/blob/main/doc/SEMANTICS.md#mapping-s3-object-keys-to-files-and-directories).

## Renaming a file/directory

Mountpoint supports file rename for objects stored in S3 Express One Zone only.
Renaming a file is not currently supported on Amazon S3 general purpose buckets,
nor objects stored outside of S3 Express One Zone.

> [!IMPORTANT]
> File rename support for objects stored in S3 Express One Zone was added in Mountpoint v1.19.0.
> Please ensure the Mountpoint version you are using is at least as new as this.

### Renaming a directory

Attempting to rename a directory is not supported and will return an error (EPERM):

```
$ mv directory-a/ directory-b/
mv: cannot move 'directory-a' to 'directory-b': Operation not permitted
```

Mountpoint logs should show the following message:

```
WARN rename{req=982 parent=1 name="directory-a" newparent=1 newname="directory-b"}:
mountpoint_s3_fs::fuse: rename failed with errno 1: inode error: inode 2 (key "directory-a/") is a directory and cannot be renamed
```

### Rename rejected where unsupported

Attempting to rename a file where unsupported, such as on general purpose buckets, will return an error (ENOSYS):

```
$ mv hello.txt new_hello.txt
mv: cannot move 'hello.txt' to 'new_hello.txt': Function not implemented
```

Mountpoint logs should show the following message:

```
WARN rename{req=764 parent=1 name="hello.txt" newparent=1 newname="new_hello.txt"}:
mountpoint_s3_fs::fuse: rename failed with errno 38: inode error: rename is not supported on this bucket
```

### Rename rejected due to existing destination

When not mounted with `--allow-overwrite`, file renames where the destination exists will return an error (EEXIST).

```
$ mv hello.txt existing.txt
mv: cannot move 'hello.txt' to 'existing.txt': File exists
```

Mountpoint logs should show the following message:

```
WARN rename{req=1020 parent=1 name="hello.txt" newparent=1 newname="existing.txt"}:
mountpoint_s3_fs::fuse: rename failed with errno 17: inode error: rename destination "existing.txt" already exists, cannot rename inode 4 (key "hello.txt")
```

## Accessing Glacier objects

Objects in Glacier Flexible Retrieval storage class, Glacier Deep Archive storage class, and non-instant access tiers of S3 Intelligent-Tiering storage class are not accessible with Mountpoint.
When trying to access objects in these storage classes, Mountpoint logs will show entries like:

```
WARN lookup{req=6 ino=1 name="class_GLACIER"}:
mountpoint_s3_fs::inode: objects in the GLACIER and DEEP_ARCHIVE storage classes are only accessible if restored
```

To access objects in these storage classes with Mountpoint, restore or copy them to another storage class first.
To learn more about working with archived objects, see the [S3 User Guide](https://docs.aws.amazon.com/AmazonS3/latest/userguide/archived-objects.html).

## Modifying metadata

Mountpoint does not support modifying metadata such as file modification times and file size.
For example, attempting to update the file modification time using `touch` will result in the following error:

```
$ touch -a -m -t 201512180130.09 init.txt
touch: init.txt: Operation not permitted
```

Mountpoint logs should contain an error similar to below:

```
WARN setattr{req=4 ino=21 name="init.txt"}:
mountpoint_s3_fs::fuse: setattr failed: inode error: inode 21 (full key "init.txt") is a remote inode and its attributes cannot be modified
```

## Invalid Hostname for DNS resolution

Mountpoint by default resolves endpoint for requests in [virtual hosted style](https://docs.aws.amazon.com/AmazonS3/latest/userguide/VirtualHosting.html).
If your storage provider does not support virtual style hosted bucket, you may receive the following error:

```
Error: Failed to create S3 client

Caused by:
    0: initial ListObjectsV2 failed for bucket my-bucket in region us-east-1
    1: Client error
    2: Unknown CRT error
    3: CRT error 1059: aws-c-io: AWS_IO_DNS_INVALID_NAME, Host name was invalid for dns resolution.
Error: Failed to create mount process
```

In this case, try using `--force-path-style` CLI option when you are mounting the bucket using Mountpoint.

For more details on how Mountpoint handles endpoint, please see our [configuration documentation](https://github.com/awslabs/mountpoint-s3/blob/main/doc/CONFIGURATION.md#endpoints-and-aws-privatelink).

## Directory disappears after deleting all the files within it

The Amazon S3 data model is a flat structure, with no hierarchy of subdirectories.
Mountpoint automatically infers a directory structure for your bucket by treating the `/` separator after prefix in your object keys as a delimiter between directories.

If all the files within a prefix are deleted, the prefix itself and the corresponding directory cease to exist.
In this case, it is expected that Mountpoint will no longer show the directory or be able to create new files within it. You can recreate the directory with `mkdir` and then continue creating new files within it. Alternatively, you can prevent a directory from disappearing by creating an empty, hidden file (for example, `.keep`) inside it.

For more details on how Mountpoint maps S3 object keys to files and directories, see the [semantics documentation](https://github.com/awslabs/mountpoint-s3/blob/main/doc/SEMANTICS.md#mapping-s3-object-keys-to-files-and-directories).

## Slow metadata operations

If you're seeing slower performance than expected for things like opening files or reading file attributes, there are some actions that can be taken to mitigate this.

Mountpoint supports Linux file system operations using FUSE.
To communicate with Mountpoint, the Linux kernel refers to files and directories using inode numbers and sends many requests with reference to the parent directory.
As an example, opening file `a/c.txt` will cause the kernel to lookup `a`, then lookup `c.txt` within `a`, and then finally open `c.txt`.
The deeper the file system structure, the more lookups incurred.
Each lookup may incur requests to S3.

There are two recommendations for this scenario:

- Use `--prefix <PREFIX>` to reduce the depth of the file system structure.
  For example, if all files to be accessed are in `a/b/` then use `--prefix a/b/` to avoid any lookups to those two parts of the path.
- If your bucket content isn't expected to change or your application can tolerate stale file system content, leverage metadata caching which allows lookups to be cached.
  Learn more in our [configuration documentation](https://github.com/awslabs/mountpoint-s3/blob/main/doc/CONFIGURATION.md#caching-configuration).

## Slower throughput than expected

If you're seeing slower throughput than expected (i.e. significantly slower than the network bandwidth for an EC2 instance type), there may be a few areas to investigate.

Throughput may be reduced by memory pressure, especially in containers with a low memory limit: see the [memory pressure section](https://github.com/awslabs/mountpoint-s3/blob/main/doc/TROUBLESHOOTING.md#slow-reads-or-writes-under-memory-pressure).

If you're only reading from one file at a given time, the network interface may not be fully saturated.
Mountpoint supports Linux file system operations using FUSE.
Operations on files pass through several subsystems including the Linux VFS layer as well as the Mountpoint process.
These steps are serial, and so reading from a single file sequentially will be bounded by CPU performance rather than the available network throughput.
When possible, we recommend reading from files in parallel from multiple file handles (multiple calls to `open`) to maximize throughput.

> [!NOTE]
> Some common utilities like `cp` will operate on files one-by-one, even when used with flags like `--recursive`.
> In these instances, we recommend using tools to parallelize the operations such as [GNU Parallel](https://www.gnu.org/software/parallel/).

Request retries may also introduce delays in processing requests.
We recommend reviewing Mountpoint logs to confirm if requests may be failing and incurring retries.
For example, throttled requests being retried may introduce latency to file system requests.
Learn more about how to use Mountpoint logging in our [logging documentation](https://github.com/awslabs/mountpoint-s3/blob/main/doc/LOGGING.md).
To further debug throttling errors, see the [throttling errors section](https://github.com/awslabs/mountpoint-s3/blob/main/doc/TROUBLESHOOTING.md#throttling-errors) of this page.

## Slow reads or writes under memory pressure

Mountpoint may slow down read and write operations under memory pressure, resulting in reduced throughput and increased latency. When Mountpoint reaches its memory budget, it starts issuing fewer parallel requests, reducing or stopping speculative prefetching, and even discarding data already prefetched, in order to prioritize I/O operations that applications are waiting on. 

When Mountpoint is under memory pressure, the following metrics are emitted:

| Metric | Meaning |
|--------|---------|
| `pool.allocation_queue_wait` | Time buffer allocations spent waiting for memory to be released |
| `pool.allocation_queue_depth` | Buffer allocations currently waiting for memory |
| `mem.cursor_resets` | Prefetched data discarded to reclaim memory |
| `mem.seek_window_resets` | Backward seek windows cleared to reclaim memory |

Metrics can be written to the logs (with `--log-metrics`, see our [logging documentation](https://github.com/awslabs/mountpoint-s3/blob/main/doc/LOGGING.md#metrics)) or exported using OpenTelemetry (see our [metrics documentation](https://github.com/awslabs/mountpoint-s3/blob/main/doc/METRICS.md)). Note that the above metrics are prefixed with `experimental.` when exported.

To reduce memory pressure, increase `--memory-target` if the host or container has memory to spare, reduce the number of files your application keeps open at the same time, or lower `--read-part-size` and `--write-part-size`.
For more about the memory target, see [Mountpoint's configuration documentation](https://github.com/awslabs/mountpoint-s3/blob/main/doc/CONFIGURATION.md#configuring-memory-usage).

## Throttling Errors

When looking at the logs, throttling errors will appear as failed requests with `http_status=503` or `http_status=429`. For example:

```
[WARN] lookup{req=20094 ino=109 name="***"}:
list_objects{id=16589 bucket=*** continued=false delimiter=/ max_keys=1 prefix=***}: mountpoint_s3_client::s3_crt_client:
request failed request_type=Default http_status=503 range=None duration=426.995805ms ttfb=Some(7.681499ms) request_id=***

[WARN] open{req=20158 ino=1706 pid=1759}:
list_objects{id=16643 bucket=*** continued=false delimiter=/ max_keys=1 prefix=***}: mountpoint_s3_client::s3_crt_client:
request failed request_type=Default http_status=503 range=None duration=314.021865ms ttfb=Some(8.180981ms) request_id=***
```

The 503 or 429 status codes means the request limits have been exceeded.
Mountpoint itself does not do any throttling. These errors are returned from S3 or from dependent services, like STS which is used to provide credentials.

Amazon S3 automatically scales to high request rates.
Your application can achieve at least 3,500 PUT/COPY/POST/DELETE or 5,500 GET/HEAD requests per second per partitioned Amazon S3 prefix.
You can reduce the impact of throttling errors by distributing objects across multiple prefixes in your bucket.

By default, Mountpoint retries a throttled request up to a total of 10 attempts, with jittered exponential backoff between attempts.
To avoid adding load while S3 is throttling, Mountpoint also keeps a retry quota for each mount.
All requests share it, and it refills as requests succeed.
If S3 keeps throttling and the quota runs out, Mountpoint returns the error to your application (usually `EIO`) without retrying.
`AWS_MAX_ATTEMPTS` changes the number of attempts per request, but not the retry quota.
This is the AWS SDKs' [standard retry mode](https://docs.aws.amazon.com/sdkref/latest/guide/feature-retry-behavior.html).

If your application retries after an error, use exponential backoff with full jitter that spreads retries over tens of seconds, for example starting at 1 second and doubling up to 20 seconds between attempts.
Retrying within a second or two adds to the request rate on a prefix that S3 is already throttling, so throttling can last longer.
You can also leave the retrying to Mountpoint, by turning off its retry quota with the unstable `UNSTABLE_MOUNTPOINT_DISABLE_RETRY_QUOTA` environment variable.
See [Mountpoint's configuration documentation](https://github.com/awslabs/mountpoint-s3/blob/main/doc/CONFIGURATION.md#retry-quota) for the trade-offs, including raising `--max-threads`.

**Avoid polling for files that don't exist yet.**
Each check, for example `stat`, `open` or listing the directory, sends requests to S3 even when the file isn't there.
A lookup sends up to two requests for each path component that isn't cached.
With a [metadata TTL](https://github.com/awslabs/mountpoint-s3/blob/main/doc/CONFIGURATION.md#metadata-cache) other than `minimal`, Mountpoint remembers missing files for the negative metadata TTL, so repeated `stat` or `open` calls don't reach S3, but new files take up to that long to appear.
Listing a directory always sends requests to S3.
When your application checks the same prefix repeatedly, these requests add up and can cause S3 to throttle the prefix.
While a prefix is throttled, checks for missing files can fail with `EIO` instead of `ENOENT`.

To find out when new objects are created, use [Amazon S3 Event Notifications](https://docs.aws.amazon.com/AmazonS3/latest/userguide/EventNotifications.html) or [Amazon EventBridge](https://docs.aws.amazon.com/AmazonS3/latest/userguide/EventBridge.html).
For example, send `s3:ObjectCreated:*` events to an Amazon SQS queue or an Amazon SNS topic, and open the file through Mountpoint only after the event arrives.
If you can't use events, poll less often.

For more details on optimizing Amazon S3 performance and avoiding throttling errors, see the [S3 best practices documentation](https://docs.aws.amazon.com/AmazonS3/latest/userguide/optimizing-performance.html).

## Unable to upload large files

Amazon S3 supports object uploads of sizes up to 48.8 TiB and a maximum part count of 10,000, as documented in the [S3 User Guide](https://docs.aws.amazon.com/AmazonS3/latest/userguide/qfacts.html).
Mountpoint uses a part size of 8MiB by default which is optimal for reading and writing most objects, however this does limit upload size to 80,000 MiB (78.1 GiB).

If you encounter this limit, you may see error messages in your application similar to the one shown below for `dd`:

```
dd: error writing ‘/mnt/s3-bucket/200GiB-file’: File too large
```

You should also see an error message in Mountpoint's logs:

```
WARN write{req=100 ino=5 fh=2 offset=83886080000 length=1048576 pid=100 name="200GiB-file"}:
mountpoint_s3_fs::fuse: write failed: upload error: object exceeded maximum upload size of 83886080000 bytes
```

For workloads uploading files larger than 78GiB, we recommend configuring a larger part size using the `--write-part-size` command-line argument, which takes a number of bytes.
For more information, see [Mountpoint's configuration documentation](https://github.com/awslabs/mountpoint-s3/blob/main/doc/CONFIGURATION.md#maximum-object-size).

## Cannot open file for writing

Mountpoint caps how many files may be open for writing at the same time, because each one reserves a part-sized buffer until it is closed.
Once the cap is reached, opening a file for writing fails with `ENOMEM` ("Cannot allocate memory") and Mountpoint logs an error:

```
WARN open{req=25 ino=2 pid=1234}:
mountpoint_s3_fs::fuse: open failed with errno 12: cannot open file for writing: exceeded max allowed concurrent write file handles of 47 based on memory target 512MiB (part size is 8MiB). Increase --memory-target or decrease --write-part-size to allow for more concurrent writes, or close existing open-for-write file handles and retry open() operation.
```

Mountpoint logs the cap at startup, and increments the `fs.write_handle_limit_exceeded` metric each time an open is rejected.
To resolve this, close write file handles your application no longer needs, or raise the cap by increasing `--memory-target` or decreasing `--write-part-size`.
For how the cap is calculated, see [Mountpoint's configuration documentation](https://github.com/awslabs/mountpoint-s3/blob/main/doc/CONFIGURATION.md#maximum-number-of-files-open-for-writing).

## Credentials errors

If you are seeing errors such as "No signing credentials available, see CRT debug logs" or "No signing credentials found",
this means that Mountpoint was unable to load credentials to sign the request it was attempting to make.
This could be due to no credentials being available or an error with the credentials provider.

We recommend reviewing the AWS Common Runtime (CRT) client logs to identify the issue by using the `--debug-crt` command-line argument.
The output is verbose, however it should be possible to identify the error coming from the AWS CRT.
Review [Mountpoint's logging documentation](https://github.com/awslabs/mountpoint-s3/blob/main/doc/LOGGING.md#advanced-logging-verbosity-options) for more information on how to configure logging.

As an example, the logs below shows some error emitted when using an invalid `credential_source` property in an AWS Profile.

```
DEBUG awscrt::AWSProfile: Creating profile collection from file at "/home/ec2-user/.aws/config"
INFO awscrt::AuthCredentialsProvider: static: profile my-profile has role_arn property is set to arn:aws:iam::111122223333:role/my-iam-role, attempting to create an STS credentials provider.
DEBUG awscrt::AuthCredentialsProvider: static: computed session_name as aws-common-runtime-profile-config-19
INFO awscrt::AuthCredentialsProvider: static: credential_source property set to SomeWrongSource
ERROR awscrt::AuthCredentialsProvider: static: invalid credential_source property: SomeWrongSource
```

For more information on how to configure the AWS credentials Mountpoint uses,
see [Mountpoint's configuration documentation](https://github.com/awslabs/mountpoint-s3/blob/main/doc/CONFIGURATION.md#aws-credentials).
