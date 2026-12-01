//! Tests that the file system's metadata requests record the same S3 request metrics whether the
//! CRT client or the SDK metadata client sends them, to a local mock server. The metrics differ only
//! in the operation label of RenameObject requests.
//!
//! The CRT client records metrics on its own threads. Each test installs a global recorder to
//! collect them, in a process of its own ([rusty_fork]).

mod common;

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::num::NonZeroUsize;
use std::time::{Duration, Instant};

use common::mock_server::{
    AddObjectRequest, DIRECTORY_BUCKET, Error, GENERAL_PURPOSE_BUCKET, MockServer, Occurrence, Operation,
};
use common::test_recorder::{Metric, TestRecorder};
use mountpoint_s3_client::S3CrtClient;
use mountpoint_s3_fs::MetadataClient;
use mountpoint_s3_fs::s3::sdk_client::build_sdk_client;
use mountpoint_s3_fs::s3::sdk_metadata_client::SdkMetadataClient;
use rusty_fork::rusty_fork_test;
use tokio::net::TcpSocket;
use tokio::runtime::Handle;

const KEY: &str = "file";

/// How long the tests wait for the server to receive a request and for the clients to record the
/// expected metrics.
const TIMEOUT: Duration = Duration::from_secs(10);

/// The client that sends the metadata requests.
#[derive(Debug, Clone, Copy)]
enum Path {
    /// The CRT client, through its `MetadataClient` implementation.
    Crt,
    /// The SDK metadata client.
    Sdk,
}

/// The metadata client of `path` for `server`, with up to `max_attempts` attempts per request.
fn metadata_client(path: Path, server: &MockServer, max_attempts: usize) -> Box<dyn MetadataClient> {
    let max_attempts = NonZeroUsize::new(max_attempts).unwrap();
    match path {
        Path::Crt => {
            let config = server.crt_client_config().max_attempts(max_attempts);
            Box::new(S3CrtClient::new(config).expect("failed to create the CRT client"))
        }
        Path::Sdk => {
            let config = server.sdk_client_config().max_attempts(max_attempts);
            let client = build_sdk_client(&config).expect("failed to create the SDK client");
            Box::new(SdkMetadataClient::new(client, Handle::current()))
        }
    }
}

/// A metadata request and the server's answer.
#[derive(Debug, Clone, Copy)]
enum Case {
    /// HeadObject for an object.
    HeadObject,
    /// ListObjectsV2 of the bucket.
    ListObjects,
    /// DeleteObject for an object.
    DeleteObject,
    /// RenameObject of an object, in a directory bucket.
    RenameObject,
    /// HeadObject for a key that doesn't exist.
    HeadObjectNotFound,
    /// HeadObject that the server throttles once, then answers.
    HeadObjectRetried,
    /// HeadObject to a server that has stopped, with a retry.
    HeadObjectNoServer,
    /// RenameObject that the server never answers, dropped while it waits for the response.
    RenameObjectDropped,
    /// RenameObject that the server throttles once, then never answers, dropped while its retry
    /// waits for the response.
    RenameObjectRetriedDropped,
}

impl Case {
    /// Send the request of this case with the client of `path`, to a new server. Then wait until
    /// `recorded` holds, before the client and the server are dropped. The CRT client records the
    /// metrics of a dropped request only once it has canceled the request. If the server closed
    /// the connection first, the request would fail instead.
    async fn run(self, path: Path, recorded: impl FnMut() -> bool) {
        let bucket = match self {
            Self::RenameObject | Self::RenameObjectDropped | Self::RenameObjectRetriedDropped => DIRECTORY_BUCKET,
            _ => GENERAL_PURPOSE_BUCKET,
        };
        let server = MockServer::config().bucket(bucket).build().await;
        server.add_object(KEY, AddObjectRequest::new(vec![0xaa; 3])).await;
        let max_attempts = match self {
            Self::HeadObjectRetried | Self::HeadObjectNoServer | Self::RenameObjectRetriedDropped => 2,
            _ => 1,
        };
        let client = metadata_client(path, &server, max_attempts);
        match self {
            Self::HeadObject => {
                client
                    .head_object(bucket, KEY)
                    .await
                    .expect("HeadObject should succeed");
            }
            Self::ListObjects => {
                client
                    .list_objects(bucket, None, "/", 1000, "")
                    .await
                    .expect("ListObjectsV2 should succeed");
            }
            Self::DeleteObject => {
                client
                    .delete_object(bucket, KEY)
                    .await
                    .expect("DeleteObject should succeed");
            }
            Self::RenameObject => {
                client
                    .rename_object(bucket, KEY, "renamed", true)
                    .await
                    .expect("RenameObject should succeed");
            }
            Self::HeadObjectNotFound => {
                client
                    .head_object(bucket, "missing")
                    .await
                    .expect_err("HeadObject should fail");
            }
            Self::HeadObjectRetried => {
                server.inject_error(Operation::HeadObject, Some(KEY), Error::SlowDown, 0, Occurrence::Once);
                client
                    .head_object(bucket, KEY)
                    .await
                    .expect("HeadObject should succeed when retried");
            }
            Self::HeadObjectNoServer => {
                let _port = stop(server).await;
                client
                    .head_object(bucket, KEY)
                    .await
                    .expect_err("HeadObject should fail");
            }
            Self::RenameObjectDropped | Self::RenameObjectRetriedDropped => {
                let requests = if let Self::RenameObjectRetriedDropped = self {
                    server.inject_error(Operation::RenameObject, None, Error::SlowDown, 0, Occurrence::Once);
                    2
                } else {
                    1
                };
                server.withhold_response(Operation::RenameObject);
                let received = server.new_counter(Operation::RenameObject);
                let mut request = client.rename_object(bucket, KEY, "renamed", true);
                tokio::select! {
                    result = &mut request => panic!("RenameObject should get no response, got {result:?}"),
                    arrived = wait_until(|| received.count() == requests) => {
                        assert!(arrived, "the server should receive {requests} RenameObject requests");
                    }
                }
                drop(request);
            }
        }
        wait_until(recorded).await;
    }
}

/// Stop `server`. Return a socket bound to its address without listening: connections to the
/// address are refused for as long as the socket exists.
async fn stop(server: MockServer) -> TcpSocket {
    let address: SocketAddr = server
        .endpoint_url()
        .trim_start_matches("http://")
        .parse()
        .expect("the server URL should have an IP address and a port");
    drop(server);
    let deadline = Instant::now() + TIMEOUT;
    loop {
        let socket = TcpSocket::new_v4().expect("failed to create a socket");
        // Binding fails while the server's listener is open.
        match socket.bind(address) {
            Ok(()) => return socket,
            Err(error) => assert!(Instant::now() < deadline, "the server should stop: {error}"),
        }
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
}

/// Wait until `condition` holds, for up to [TIMEOUT]. Returns whether it holds.
async fn wait_until(mut condition: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + TIMEOUT;
    while !condition() {
        if Instant::now() > deadline {
            return false;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    true
}

/// The S3 request metrics recorded so far, each as its name and labels, such as
/// `s3.request_errors{http_status=404,s3_request=HeadObject}`, with the counter's value or the
/// histogram's number of values.
fn request_metrics(recorder: &TestRecorder) -> BTreeMap<String, u64> {
    recorder
        .metrics()
        .into_iter()
        .filter(|(key, _)| key.name().starts_with("s3.request_"))
        .map(|(key, metric)| {
            let mut labels: Vec<String> = key
                .labels()
                .map(|label| format!("{}={}", label.key(), label.value()))
                .collect();
            labels.sort();
            let value = match metric.as_ref() {
                Metric::Counter(_) => metric.counter(),
                Metric::Histogram(_) => metric.histogram().len() as u64,
                Metric::Gauge(_) => panic!("{key} should not be a gauge"),
            };
            (format!("{}{{{}}}", key.name(), labels.join(",")), value)
        })
        .collect()
}

/// Check that the request of `case` records the `expected` S3 request metrics, as in
/// [request_metrics], on both paths.
fn check(case: Case, expected: &[(&str, u64)]) {
    check_paths(case, expected, expected);
}

/// Check that the request of `case` records the S3 request metrics `crt_expected` on the CRT path
/// and `sdk_expected` on the SDK path.
fn check_paths(case: Case, crt_expected: &[(&str, u64)], sdk_expected: &[(&str, u64)]) {
    let recorder = TestRecorder::default();
    metrics::set_global_recorder(recorder.clone()).expect("failed to set the global recorder");
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    for (path, expected) in [(Path::Crt, crt_expected), (Path::Sdk, sdk_expected)] {
        let expected: BTreeMap<String, u64> = expected
            .iter()
            .map(|(name, value)| (name.to_string(), *value))
            .collect();
        recorder.clear();
        let recorded = runtime.block_on(async {
            case.run(path, || request_metrics(&recorder) == expected).await;
            request_metrics(&recorder)
        });
        assert_eq!(recorded, expected, "unexpected metrics on the {path:?} path");
    }
}

rusty_fork_test! {
    #[test]
    fn test_head_object() {
        check(Case::HeadObject, &[
            ("s3.request_count{s3_request=HeadObject}", 1),
            ("s3.request_first_byte_latency{s3_request=HeadObject}", 1),
            ("s3.request_total_latency{s3_request=HeadObject}", 1),
        ]);
    }

    #[test]
    fn test_list_objects() {
        check(Case::ListObjects, &[
            ("s3.request_count{s3_request=ListObjectsV2}", 1),
            ("s3.request_first_byte_latency{s3_request=ListObjectsV2}", 1),
            ("s3.request_total_latency{s3_request=ListObjectsV2}", 1),
        ]);
    }

    #[test]
    fn test_delete_object() {
        check(Case::DeleteObject, &[
            ("s3.request_count{s3_request=DeleteObject}", 1),
            ("s3.request_first_byte_latency{s3_request=DeleteObject}", 1),
            ("s3.request_total_latency{s3_request=DeleteObject}", 1),
        ]);
    }

    /// The CRT client labels RenameObject requests `PutObject`. The SDK client creates an S3
    /// Express One Zone session first, which records no metrics.
    #[test]
    fn test_rename_object() {
        check_paths(
            Case::RenameObject,
            &[
                ("s3.request_count{s3_request=PutObject}", 1),
                ("s3.request_first_byte_latency{s3_request=PutObject}", 1),
                ("s3.request_total_latency{s3_request=PutObject}", 1),
            ],
            &[
                ("s3.request_count{s3_request=RenameObject}", 1),
                ("s3.request_first_byte_latency{s3_request=RenameObject}", 1),
                ("s3.request_total_latency{s3_request=RenameObject}", 1),
            ],
        );
    }

    #[test]
    fn test_error_response() {
        check(Case::HeadObjectNotFound, &[
            ("s3.request_count{s3_request=HeadObject}", 1),
            ("s3.request_errors{http_status=404,s3_request=HeadObject}", 1),
            ("s3.request_first_byte_latency{s3_request=HeadObject}", 1),
            ("s3.request_total_latency{s3_request=HeadObject}", 1),
        ]);
    }

    /// Each attempt is a request.
    #[test]
    fn test_retried_request() {
        check(Case::HeadObjectRetried, &[
            ("s3.request_count{s3_request=HeadObject}", 2),
            ("s3.request_errors{http_status=503,s3_request=HeadObject}", 1),
            ("s3.request_first_byte_latency{s3_request=HeadObject}", 2),
            ("s3.request_total_latency{s3_request=HeadObject}", 2),
        ]);
    }

    /// Each attempt without a response fails with the HTTP status `-1`.
    #[test]
    fn test_no_response() {
        check(Case::HeadObjectNoServer, &[
            ("s3.request_count{s3_request=HeadObject}", 2),
            ("s3.request_errors{http_status=-1,s3_request=HeadObject}", 2),
            ("s3.request_total_latency{s3_request=HeadObject}", 2),
        ]);
    }

    /// Dropping a request before its response cancels its attempt. The CRT client labels
    /// RenameObject requests `PutObject`.
    #[test]
    fn test_dropped_request() {
        check_paths(
            Case::RenameObjectDropped,
            &[
                ("s3.request_canceled{s3_request=PutObject}", 1),
                ("s3.request_count{s3_request=PutObject}", 1),
                ("s3.request_total_latency{s3_request=PutObject}", 1),
            ],
            &[
                ("s3.request_canceled{s3_request=RenameObject}", 1),
                ("s3.request_count{s3_request=RenameObject}", 1),
                ("s3.request_total_latency{s3_request=RenameObject}", 1),
            ],
        );
    }

    /// Dropping a request during its retry cancels the retry. The throttled attempt is an error.
    /// The CRT client labels RenameObject requests `PutObject`.
    #[test]
    fn test_dropped_retry() {
        check_paths(
            Case::RenameObjectRetriedDropped,
            &[
                ("s3.request_canceled{s3_request=PutObject}", 1),
                ("s3.request_count{s3_request=PutObject}", 2),
                ("s3.request_errors{http_status=503,s3_request=PutObject}", 1),
                ("s3.request_first_byte_latency{s3_request=PutObject}", 1),
                ("s3.request_total_latency{s3_request=PutObject}", 2),
            ],
            &[
                ("s3.request_canceled{s3_request=RenameObject}", 1),
                ("s3.request_count{s3_request=RenameObject}", 2),
                ("s3.request_errors{http_status=503,s3_request=RenameObject}", 1),
                ("s3.request_first_byte_latency{s3_request=RenameObject}", 1),
                ("s3.request_total_latency{s3_request=RenameObject}", 2),
            ],
        );
    }
}
