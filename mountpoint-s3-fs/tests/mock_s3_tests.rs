use std::num::NonZeroUsize;

use common::make_test_filesystem_with_metadata;
use mountpoint_s3_client::S3CrtClient;
use mountpoint_s3_client::config::{
    AddressingStyle, Allocator, EndpointConfig, S3ClientAuthConfig, S3ClientConfig, Uri,
};
use mountpoint_s3_client::error_metadata::ClientErrorMetadata;
use mountpoint_s3_fs::fs::error_metadata::{ErrorMetadata, MOUNTPOINT_ERROR_CLIENT};
use mountpoint_s3_fs::fs::{INodeNo, OpenFlags, RenameFlags, ToErrno};
use mountpoint_s3_fs::s3::sdk_client::{SdkClientAuth, SdkClientConfig, build_sdk_client};
use mountpoint_s3_fs::s3::sdk_metadata_client::SdkMetadataClient;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

use mountpoint_s3_fs::memory::{CandidateSize, PagedPool};
use mountpoint_s3_fs::{S3Filesystem, S3FilesystemConfig};
use test_case::test_case;

mod common;

/// The request ids of the error responses.
const REQUEST_ID: &str = "765b43b1b388405cb10ac1c510e7b6cd";
const EXTENDED_REQUEST_ID: &str = "00000000000000000000000000000000000/000000000000000000==";

/// The expected bucket owner of the file systems' requests.
const BUCKET_OWNER: &str = "111122223333";

#[test_case(true, false; "directory after empty pages")]
#[test_case(true, true; "directory shadows file after empty pages")]
#[test_case(false, true; "file after exhausted listing")]
#[test_case(false, false; "missing after exhausted listing")]
#[tokio::test]
async fn test_lookup_empty_list_pages(directory_exists: bool, file_exists: bool) {
    let bucket = "bucket";
    let key = "directory";
    let (fs, server) = create_fs_with_mock_s3(bucket, Default::default()).await;

    Mock::given(method("HEAD"))
        .and(path(format!("/{bucket}/{key}")))
        .respond_with(
            ResponseTemplate::new(if file_exists { 200 } else { 404 }).append_headers([
                ("ETag", "71a5b8dcb22444f1b2b899dedc1e4122"),
                ("Last-Modified", "Tue, 10 Jan 2023 23:39:32 GMT"),
                ("Content-Length", "1024"),
            ]),
        )
        .mount(&server)
        .await;

    // S3 can return multiple empty, truncated pages before any live keys.
    for page in 0..3 {
        let token = (page > 0).then(|| format!("page-{page}"));
        let mut response = list_empty_response(bucket, key);
        if page < 2 {
            response = response.replace(
                "<IsTruncated>false</IsTruncated>",
                &format!(
                    "<IsTruncated>true</IsTruncated><NextContinuationToken>page-{}</NextContinuationToken>",
                    page + 1
                ),
            );
        } else if directory_exists {
            response = response.replace(
                "<KeyCount>0</KeyCount>",
                &format!("<KeyCount>1</KeyCount><CommonPrefixes><Prefix>{key}/child/</Prefix></CommonPrefixes>"),
            );
        }

        Mock::given(method("GET"))
            .and(path(format!("/{bucket}/")))
            .and(query_param("list-type", "2"))
            .and(query_param("prefix", format!("{key}/")))
            .and(query_param("delimiter", "/"))
            .and(query_param("max-keys", "1"))
            .and(move |request: &wiremock::Request| {
                request
                    .url
                    .query_pairs()
                    .find(|(name, _)| name == "continuation-token")
                    .map(|(_, value)| value.into_owned())
                    == token
            })
            .respond_with(ResponseTemplate::new(200).set_body_string(response))
            .expect(1)
            .mount(&server)
            .await;
    }

    let result = fs.lookup(INodeNo::ROOT, key.as_ref()).await;
    if directory_exists || file_exists {
        let entry = result.expect("lookup should find an existing entry after empty pages");
        let expected_kind = if directory_exists {
            fuser::FileType::Directory
        } else {
            fuser::FileType::RegularFile
        };
        assert_eq!(entry.attr.kind, expected_kind);
    } else {
        let err = result.expect_err("lookup should fail after exhausting the listing");
        assert_eq!(i32::from(err.to_errno()), libc::ENOENT);
    }
}

#[test_case(true, false; "head object")]
#[test_case(false, true; "list object")]
#[test_case(true, true; "both list and head")]
#[tokio::test]
async fn test_lookup_throttled_mock(head_object_throttled: bool, list_object_throttled: bool) {
    let bucket = "bucket";
    let key = "throttled";
    let list_503_response = r#"
    <?xml version=\"1.0\" encoding=\"UTF-8\"?>
    <Error>
        <Code>SlowDown</Code>
        <RequestId>765b43b1b388405cb10ac1c510e7b6cd</RequestId>
        <HostId>00000000000000000000000000000000000/000000000000000000==</HostId>
    </Error>
    "#
    .to_string();
    let head_object_503_headers = vec![("x-amz-request-id", REQUEST_ID), ("x-amz-id-2", EXTENDED_REQUEST_ID)];
    let head_object_ok_headers = vec![
        ("ETag", "71a5b8dcb22444f1b2b899dedc1e4122"),
        ("Date", "Thu, 12 Jan 2023 00:04:21 GMT"),
        ("Last-Modified", "Tue, 10 Jan 2023 23:39:32 GMT"),
        ("Accept-Ranges", "bytes"),
        ("Content-Range", "bytes 0-65535/65536"),
        ("Content-Type", "binary/octet-stream"),
        ("Content-Length", "1024"),
    ];

    let (fs, server) = create_fs_with_mock_s3(bucket, Default::default()).await;

    // lookup will issue 2 S3 calls, let's mock them
    // those are the *assumed* S3 responses, based on: https://docs.aws.amazon.com/AmazonS3/latest/API/ErrorResponses.html
    let (list_http_code, list_response) = if list_object_throttled {
        (503, list_503_response)
    } else {
        (200, list_empty_response(bucket, key))
    };
    let (head_object_http_code, head_object_headers) = if head_object_throttled {
        (503, head_object_503_headers)
    } else {
        (200, head_object_ok_headers)
    };
    Mock::given(method("GET"))
        .and(path(format!("/{bucket}/")))
        .and(query_param("list-type", "2"))
        .and(query_param("prefix", format!("{key}/")))
        .respond_with(
            ResponseTemplate::new(list_http_code)
                .append_headers([("x-amz-request-id", REQUEST_ID), ("x-amz-id-2", EXTENDED_REQUEST_ID)])
                .set_body_string(list_response),
        )
        .mount(&server)
        .await;

    let head_response = ResponseTemplate::new(head_object_http_code).append_headers(head_object_headers);
    Mock::given(method("HEAD"))
        .and(path(format!("/{bucket}/{key}")))
        .respond_with(head_response)
        .mount(&server)
        .await;

    // perform a lookup
    let err = fs
        .lookup(INodeNo::ROOT, key.as_ref())
        .await
        .expect_err("lookup must fail");
    let actual_errno = nix::errno::Errno::from_raw(i32::from(err.to_errno()));
    let expected_errno = nix::errno::Errno::EIO;
    assert_eq!(
        actual_errno, expected_errno,
        "lookup failure due to HTTP 503 must return {expected_errno:?}",
    );
    let metadata = err.meta();
    assert_eq!(
        *metadata,
        ErrorMetadata {
            client_error_meta: ClientErrorMetadata {
                http_code: Some(503),
                error_code: Some("SlowDown".to_string()),
                error_message: Some("Please reduce your request rate.".to_string()),
            },
            error_code: Some(MOUNTPOINT_ERROR_CLIENT.to_string()),
            s3_bucket_name: Some(bucket.to_string()),
            s3_object_key: Some(key.to_string()),
            s3_request_id: Some(REQUEST_ID.to_string()),
            s3_extended_request_id: Some(EXTENDED_REQUEST_ID.to_string()),
        }
    );
}

#[tokio::test]
async fn test_lookup_unhandled_error_mock() {
    let bucket = "bucket";
    let key = "unhandled";
    let (fs, server) = create_fs_with_mock_s3(bucket, Default::default()).await;
    Mock::given(method("GET"))
        .and(path(format!("/{bucket}/")))
        .and(query_param("list-type", "2"))
        .and(query_param("prefix", format!("{key}/")))
        .respond_with(ResponseTemplate::new(200).set_body_string(list_empty_response(bucket, key)))
        .mount(&server)
        .await;
    Mock::given(method("HEAD"))
        .and(path(format!("/{bucket}/{key}")))
        // let's say S3 adds 409 response code for HeadObject in future
        .respond_with(
            ResponseTemplate::new(409)
                .append_headers([("x-amz-request-id", REQUEST_ID), ("x-amz-id-2", EXTENDED_REQUEST_ID)]),
        )
        .mount(&server)
        .await;
    // perform a lookup
    let err = fs
        .lookup(INodeNo::ROOT, key.as_ref())
        .await
        .expect_err("lookup must fail");
    let metadata = err.meta();
    assert_eq!(
        *metadata,
        ErrorMetadata {
            client_error_meta: ClientErrorMetadata {
                http_code: Some(409),
                error_code: None,
                error_message: None,
            },
            error_code: Some(MOUNTPOINT_ERROR_CLIENT.to_string()),
            s3_bucket_name: Some(bucket.to_string()),
            s3_object_key: Some(key.to_string()),
            s3_request_id: Some(REQUEST_ID.to_string()),
            s3_extended_request_id: Some(EXTENDED_REQUEST_ID.to_string()),
        }
    );
    // Mountpoint logs the error's message for the failed file system operation. Only the SDK's
    // formatting of its error puts the request ids there, which the log relies on.
    let message = format!("{err:#}");
    assert!(message.contains(REQUEST_ID), "{message}");
    assert!(message.contains(EXTENDED_REQUEST_ID), "{message}");
}

#[tokio::test]
async fn test_read_unhandled_error_mock() {
    let bucket = "bucket";
    let key = "unhandled";
    let head_object_ok_headers = [
        ("ETag", "71a5b8dcb22444f1b2b899dedc1e4122"),
        ("Date", "Thu, 12 Jan 2023 00:04:21 GMT"),
        ("Last-Modified", "Tue, 10 Jan 2023 23:39:32 GMT"),
        ("Accept-Ranges", "bytes"),
        ("Content-Range", "bytes 0-65535/65536"),
        ("Content-Type", "binary/octet-stream"),
        ("Content-Length", "1024"),
    ];
    let get_object_error_resp = r#"<?xml version="1.0" encoding="UTF-8"?><Error><Code>NotARealError</Code><Message>This error is made up.</Message><RequestId>CM0R497NB0WAQ977</RequestId><HostId>w1TqUKGaIuNAIgzqm/L2azuzgEBINxTngWPbV1iH2IvpLsVCCTKHJTh4HsGp4JnggHqVkA+KN1MGqHDw1+WEuA==</HostId></Error>"#;

    let (fs, server) = create_fs_with_mock_s3(bucket, Default::default()).await;

    // set up a mock for a successful lookup but a failed read
    Mock::given(method("GET"))
        .and(path(format!("/{bucket}/")))
        .and(query_param("list-type", "2"))
        .and(query_param("prefix", format!("{key}/")))
        .respond_with(ResponseTemplate::new(200).set_body_string(list_empty_response(bucket, key)))
        .mount(&server)
        .await;

    let head_response = ResponseTemplate::new(200).append_headers(head_object_ok_headers);
    Mock::given(method("HEAD"))
        .and(path(format!("/{bucket}/{key}")))
        .respond_with(head_response)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path(format!("/{bucket}/{key}")))
        .respond_with(ResponseTemplate::new(418).set_body_string(get_object_error_resp))
        .mount(&server)
        .await;

    // perform a read
    let entry = fs
        .lookup(INodeNo::ROOT, key.as_ref())
        .await
        .expect("lookup must succeed");
    let fh = fs
        .open(entry.attr.ino, OpenFlags::empty(), 0)
        .await
        .expect("open must succeed")
        .fh;
    let err = fs
        .read(entry.attr.ino, fh, 0, 4096, 0, None)
        .await
        .expect_err("read must fail");
    let metadata = err.meta();
    assert_eq!(
        *metadata,
        ErrorMetadata {
            client_error_meta: ClientErrorMetadata {
                http_code: Some(418),
                error_code: Some("NotARealError".to_string()),
                error_message: Some("This error is made up.".to_string()),
            },
            error_code: Some(MOUNTPOINT_ERROR_CLIENT.to_string()),
            s3_bucket_name: Some(bucket.to_string()),
            s3_object_key: Some(key.to_string()),
            ..Default::default()
        }
    );
}

/// The metadata requests of a file system carry its requester-pays and expected-bucket-owner
/// settings. RenameObject has no requester-pays setting, which directory buckets don't support.
#[tokio::test]
async fn test_metadata_request_headers() {
    let bucket = "bucket";
    let config = S3FilesystemConfig {
        allow_delete: true,
        ..Default::default()
    };
    let (fs, server) = create_fs_with_mock_s3(bucket, config).await;
    // Every key but the rename's destination exists.
    Mock::given(method("HEAD"))
        .and(path(format!("/{bucket}/renamed")))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    Mock::given(method("HEAD"))
        .respond_with(ResponseTemplate::new(200).append_headers([
            ("ETag", "71a5b8dcb22444f1b2b899dedc1e4122"),
            ("Last-Modified", "Tue, 10 Jan 2023 23:39:32 GMT"),
            ("Content-Length", "1024"),
        ]))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/{bucket}/")))
        .and(query_param("list-type", "2"))
        .respond_with(ResponseTemplate::new(200).set_body_string(list_empty_response(bucket, "")))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(query_param("renameObject", ""))
        .respond_with(ResponseTemplate::new(200))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;

    fs.lookup(INodeNo::ROOT, "file".as_ref())
        .await
        .expect("lookup should succeed");
    fs.rename(
        INodeNo::ROOT,
        "file".as_ref(),
        INodeNo::ROOT,
        "renamed".as_ref(),
        RenameFlags::empty(),
    )
    .await
    .expect("rename should succeed");
    fs.lookup(INodeNo::ROOT, "other".as_ref())
        .await
        .expect("lookup should succeed");
    fs.unlink(INodeNo::ROOT, "other".as_ref())
        .await
        .expect("unlink should succeed");

    let requests = server.received_requests().await.expect("the server records requests");
    let mut operations = Vec::new();
    for request in &requests {
        let header = |name| request.headers.get(name).map(|value| value.to_str().unwrap());
        let is_rename = request.url.query_pairs().any(|(name, _)| name == "renameObject");
        let operation = match request.method.as_str() {
            "PUT" if is_rename => "RenameObject",
            "HEAD" => "HeadObject",
            "GET" => "ListObjectsV2",
            "DELETE" => "DeleteObject",
            method => panic!("unexpected request: {method} {}", request.url),
        };
        operations.push(operation);
        assert_eq!(header("x-amz-expected-bucket-owner"), Some(BUCKET_OWNER), "{operation}");
        if is_rename {
            assert_eq!(header("x-amz-request-payer"), None, "{operation}");
        } else {
            assert_eq!(header("x-amz-request-payer"), Some("requester"), "{operation}");
        }
    }
    operations.sort();
    operations.dedup();
    assert_eq!(
        operations,
        ["DeleteObject", "HeadObject", "ListObjectsV2", "RenameObject"]
    );
}

/// Create a file system with `config` on a bucket of a wiremock server. Its clients send
/// requester-pays and expected-bucket-owner settings with every request, as `mount-s3` does with
/// `--requester-pays` and `--expected-bucket-owner`. Its metadata requests go through an
/// `SdkMetadataClient`.
async fn create_fs_with_mock_s3(bucket: &str, config: S3FilesystemConfig) -> (S3Filesystem<S3CrtClient>, MockServer) {
    let server = MockServer::start().await;
    let endpoint = server.uri();
    let endpoint = Uri::new_from_str(&Allocator::default(), endpoint).expect("must be a valid uri");
    let endpoint_config = EndpointConfig::new("PLACEHOLDER")
        .addressing_style(AddressingStyle::Path) // mock server responds to path style requests only
        .endpoint(endpoint);
    let part_size = 1024 * 1024;
    let pool = PagedPool::config()
        .with_candidate_sizes([CandidateSize::new(part_size)])
        .with_minimum_memory_limit()
        .build();
    let client_config = S3ClientConfig::default()
        .endpoint_config(endpoint_config.clone())
        .auth_config(S3ClientAuthConfig::NoSigning)
        .memory_pool(pool.clone())
        .read_backpressure(true)
        .max_attempts(NonZeroUsize::new(3).unwrap()) // retry S3 request 3 times (which equals the existing default)
        .request_payer("requester")
        .bucket_owner(BUCKET_OWNER);
    let client = S3CrtClient::new(client_config).expect("must be able to create a CRT client");
    let metadata_config =
        SdkClientConfig::new(endpoint_config, SdkClientAuth::NoSigning).max_attempts(NonZeroUsize::new(3).unwrap());
    let metadata_client = SdkMetadataClient::new(
        build_sdk_client(&metadata_config).expect("must be able to create an SDK client"),
        tokio::runtime::Handle::current(),
    )
    .request_payer("requester")
    .bucket_owner(BUCKET_OWNER);
    (
        make_test_filesystem_with_metadata(client, metadata_client, pool, bucket, &Default::default(), config),
        server,
    )
}

fn list_empty_response(bucket: &str, prefix: &str) -> String {
    let template = r#"
    <ListBucketResult xmlns="http://s3.amazonaws.com/doc/2006-03-01/">
        <Name>__BUCKET__</Name>
        <Prefix>__PREFIX__/</Prefix>
        <KeyCount>0</KeyCount>
        <MaxKeys>1000</MaxKeys>
        <IsTruncated>false</IsTruncated>
    </ListBucketResult>
    "#;
    template.replace("__PREFIX__", prefix).replace("__BUCKET__", bucket)
}
