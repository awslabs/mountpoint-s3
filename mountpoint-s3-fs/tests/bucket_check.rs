//! Tests of the startup bucket check, with a local HTTP server standing in for S3: the request that
//! the metadata client sends, how it classifies the check's errors, and the region redirect that
//! `ClientConfig::create_clients` follows.

mod common;

use mountpoint_s3_client::ObjectClient;
use mountpoint_s3_client::config::{AddressingStyle, Allocator, EndpointConfig, Uri};
use mountpoint_s3_client::user_agent::UserAgent;
use mountpoint_s3_fs::MetadataClient as _;
use mountpoint_s3_fs::memory::{CandidateSize, PagedPool};
use mountpoint_s3_fs::s3::config::{AuthConfig, ClientConfig, PartConfig, Region, TargetThroughputSetting};
use mountpoint_s3_fs::s3::sdk_client::{SdkClientAuth, SdkClientConfig, build_sdk_client};
use mountpoint_s3_fs::s3::sdk_metadata_client::{BucketCheckError, SdkMetadataClient};
use mountpoint_s3_fs::s3::{Bucket, Prefix, S3Path};
use rusty_fork::rusty_fork_test;
use test_case::test_case;
use tokio::runtime::{Handle, Runtime};
use wiremock::matchers::{any, header_regex, method, path, query_param};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

use common::http::LIST_OBJECTS_RESPONSE;

const BUCKET: &str = "amzn-s3-demo-bucket";
const BUCKET_OWNER: &str = "111122223333";

/// The bucket check lists no keys at the prefix, with the request settings.
#[tokio::test]
async fn check_bucket_request() {
    let server = MockServer::start().await;
    let body = format!("<ListBucketResult><Name>{BUCKET}</Name><IsTruncated>false</IsTruncated></ListBucketResult>");
    Mock::given(method("GET"))
        .and(path(format!("/{BUCKET}/")))
        .and(query_param("list-type", "2"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    metadata_client(&server).check_bucket(BUCKET, "dir/").await.unwrap();

    let requests = server.received_requests().await.unwrap();
    let [request] = &requests[..] else {
        panic!("expected one request: {requests:?}");
    };
    let mut query: Vec<_> = request
        .url
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    query.sort();
    let expected_query = [
        ("delimiter", ""),
        ("list-type", "2"),
        ("max-keys", "0"),
        ("prefix", "dir/"),
    ]
    .map(|(k, v)| (k.to_owned(), v.to_owned()));
    assert_eq!(query, expected_query);
    assert_eq!(header(request, "x-amz-request-payer"), Some("requester"));
    assert_eq!(header(request, "x-amz-expected-bucket-owner"), Some(BUCKET_OWNER));
}

/// A failed bucket check is a region error for a 301 response, or a 400 response that isn't an
/// access error, with the bucket's region. Other responses with the bucket's region, such as a
/// 403 from the bucket's own region, aren't.
#[test_case(301, "PermanentRedirect", true, true; "permanent redirect")]
#[test_case(400, "AuthorizationHeaderMalformed", true, true; "authorization header malformed")]
#[test_case(301, "PermanentRedirect", false, false; "redirect without region")]
#[test_case(400, "AccessDenied", true, false; "400 access denied")]
#[test_case(400, "InvalidToken", true, false; "invalid token")]
#[test_case(400, "ExpiredToken", true, false; "expired token")]
#[test_case(400, "SignatureDoesNotMatch", true, false; "400 signature does not match")]
#[test_case(403, "AccessDenied", true, false; "403 access denied")]
#[test_case(404, "NoSuchBucket", false, false; "no such bucket")]
#[test_case(503, "SlowDown", true, false; "throttled")]
#[tokio::test]
async fn check_bucket_errors(status: u16, code: &str, with_region: bool, incorrect_region: bool) {
    let server = MockServer::start().await;
    let response = ResponseTemplate::new(status).set_body_string(format!(
        "<Error><Code>{code}</Code><Message>{code} message</Message></Error>"
    ));
    let response = match with_region {
        true => response.insert_header("x-amz-bucket-region", "us-west-2"),
        false => response,
    };
    Mock::given(any()).respond_with(response).mount(&server).await;

    let error = metadata_client(&server).check_bucket(BUCKET, "").await.unwrap_err();
    let source = match (&error, incorrect_region) {
        (BucketCheckError::IncorrectRegion { region, source }, true) => {
            assert_eq!(region, "us-west-2");
            source
        }
        (BucketCheckError::Request(source), false) => source,
        _ => panic!("wrong error: {error:?}"),
    };
    assert!(format!("{source:?}").contains(code), "{source:?}");
}

rusty_fork_test! {
    /// A bucket in another region than the inferred one: both clients sign their requests for the
    /// bucket's region.
    #[test]
    fn create_clients_follows_the_region_redirect() {
        let (runtime, server, config) = redirect_setup(false, Region::new_inferred("us-east-1".to_owned()));
        let clients = runtime
            .block_on(config.create_clients(test_pool(), Some(&test_s3_path()), runtime.handle().clone()))
            .unwrap();
        // The server's response isn't a valid HeadObject response: only the request matters.
        let _ = runtime.block_on(clients.metadata_client.head_object(BUCKET, "key"));
        runtime
            .block_on(ObjectClient::list_objects(&clients.client, BUCKET, None, "/", 1, ""))
            .unwrap();

        let requests = runtime.block_on(server.received_requests()).unwrap();
        let regions: Vec<_> = requests.iter().map(signing_region).collect();
        assert_eq!(regions, ["us-east-1", "eu-west-1", "eu-west-1", "eu-west-1"], "{requests:?}");
        assert_eq!(requests[2].method, wiremock::http::Method::HEAD);
    }

    /// The bucket check doesn't correct a region the user specified.
    #[test]
    fn create_clients_keeps_the_specified_region() {
        let (runtime, server, config) = redirect_setup(false, Region::new_user_specified("us-east-1".to_owned()));
        let err = runtime
            .block_on(config.create_clients(test_pool(), Some(&test_s3_path()), runtime.handle().clone()))
            .unwrap_err();
        assert!(
            format!("{err:#}").starts_with("initial ListObjectsV2 failed for bucket amzn-s3-demo-bucket in region us-east-1"),
            "{err:#}"
        );
        assert_eq!(runtime.block_on(server.received_requests()).unwrap().len(), 1);
    }

    /// The bucket check follows one redirect: a second one fails the check.
    #[test]
    fn create_clients_follows_one_redirect() {
        let (runtime, server, config) = redirect_setup(true, Region::new_inferred("us-east-1".to_owned()));
        let err = runtime
            .block_on(config.create_clients(test_pool(), Some(&test_s3_path()), runtime.handle().clone()))
            .unwrap_err();
        assert!(
            format!("{err:#}").starts_with("initial ListObjectsV2 failed for bucket amzn-s3-demo-bucket in region eu-west-1"),
            "{err:#}"
        );
        assert_eq!(runtime.block_on(server.received_requests()).unwrap().len(), 2);
    }
}

/// A metadata client for `server` that sends requester-pays and expected-bucket-owner settings.
fn metadata_client(server: &MockServer) -> SdkMetadataClient {
    let uri = Uri::new_from_str(&Allocator::default(), server.uri()).unwrap();
    let endpoint_config = EndpointConfig::new("us-east-1").endpoint(uri);
    let sdk_client = build_sdk_client(&SdkClientConfig::new(endpoint_config, SdkClientAuth::NoSigning)).unwrap();
    SdkMetadataClient::new(sdk_client, Handle::current())
        .request_payer("requester")
        .bucket_owner(BUCKET_OWNER)
}

fn header<'a>(request: &'a Request, name: &str) -> Option<&'a str> {
    request.headers.get(name).map(|value| value.to_str().unwrap())
}

/// Credentials from the environment, a client configuration in `region`, and a server that
/// redirects the requests signed for `us-east-1` to `eu-west-1`, as S3 does for a bucket in
/// `eu-west-1`. With `always_redirect`, the server redirects every request.
///
/// Only call it in a forked test process, in which no other thread is running yet.
fn redirect_setup(always_redirect: bool, region: Region) -> (Runtime, MockServer, ClientConfig) {
    let dir = tempfile::tempdir().unwrap();
    // SAFETY: the test runs in a forked process, in which no other thread is running yet.
    unsafe {
        isolate_environment(dir.path());
        std::env::set_var("AWS_ACCESS_KEY_ID", "AKIAIOSFODNN7EXAMPLE");
        std::env::set_var("AWS_SECRET_ACCESS_KEY", "secret");
    }
    // Built after setting the environment: it starts threads.
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    let server = runtime.block_on(async {
        let server = MockServer::start().await;
        let redirected = if always_redirect {
            Mock::given(any())
        } else {
            Mock::given(header_regex("authorization", "/us-east-1/s3/aws4_request"))
        };
        redirected
            .respond_with(
                ResponseTemplate::new(301)
                    .insert_header("x-amz-bucket-region", "eu-west-1")
                    .set_body_string(PERMANENT_REDIRECT_RESPONSE),
            )
            .with_priority(1)
            .mount(&server)
            .await;
        Mock::given(any())
            .respond_with(ResponseTemplate::new(200).set_body_string(LIST_OBJECTS_RESPONSE))
            .mount(&server)
            .await;
        server
    });
    let config = ClientConfig {
        region,
        endpoint_url: Some(server.uri()),
        addressing_style: AddressingStyle::Path,
        dual_stack: false,
        transfer_acceleration: false,
        auth_config: AuthConfig::Default,
        requester_pays: false,
        expected_bucket_owner: None,
        throughput_target: TargetThroughputSetting::Default,
        bind: None,
        part_config: PartConfig::with_part_size(8 * 1024 * 1024),
        user_agent: UserAgent::new(None),
        tls_config: None,
    };
    (runtime, server, config)
}

/// Point every credential source at `dir` or turn it off: no `AWS_*` variables from the test's
/// environment, shared files and `HOME` in `dir`, and no instance metadata.
///
/// # Safety
///
/// Only call it while no other thread is running, as in a forked test process.
unsafe fn isolate_environment(dir: &std::path::Path) {
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("AWS_") {
            // SAFETY: the caller ensures that no other thread is running.
            unsafe { std::env::remove_var(key) };
        }
    }
    // SAFETY: the caller ensures that no other thread is running.
    unsafe {
        std::env::set_var("HOME", dir);
        std::env::set_var("AWS_CONFIG_FILE", dir.join("config"));
        std::env::set_var("AWS_SHARED_CREDENTIALS_FILE", dir.join("credentials"));
        std::env::set_var("AWS_EC2_METADATA_DISABLED", "true");
    }
}

/// The region in the credential scope of a request's signature.
fn signing_region(request: &Request) -> String {
    let authorization = header(request, "authorization").unwrap();
    let scope = authorization.split("Credential=").nth(1).unwrap();
    scope.split('/').nth(2).unwrap().to_owned()
}

fn test_pool() -> PagedPool {
    PagedPool::config()
        .with_candidate_sizes([CandidateSize::new(8 * 1024 * 1024)])
        .with_minimum_memory_limit()
        .build()
}

fn test_s3_path() -> S3Path {
    S3Path::new(Bucket::new(BUCKET).unwrap(), Prefix::empty())
}

const PERMANENT_REDIRECT_RESPONSE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Error><Code>PermanentRedirect</Code><Message>The bucket you are attempting to access must be addressed using the specified endpoint. Please send all future requests to this endpoint.</Message><Endpoint>amzn-s3-demo-bucket.s3-eu-west-1.amazonaws.com</Endpoint><Bucket>amzn-s3-demo-bucket</Bucket><RequestId>CM0Z9YFABRVSWXDJ</RequestId></Error>"#;
