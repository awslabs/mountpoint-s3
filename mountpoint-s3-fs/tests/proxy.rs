//! Tests of the proxy environment variables on a mount's S3 clients: the CRT client and the SDK
//! client that sends the file system's metadata requests.

mod common;

use mountpoint_s3_client::ObjectClient;
use mountpoint_s3_client::config::AddressingStyle;
use mountpoint_s3_client::user_agent::UserAgent;
use mountpoint_s3_fs::MetadataClient;
use mountpoint_s3_fs::memory::{CandidateSize, PagedPool};
use mountpoint_s3_fs::s3::config::{AuthConfig, ClientConfig, PartConfig, Region, TargetThroughputSetting};
use mountpoint_s3_fs::s3::{Bucket, Prefix, S3Path};
use rusty_fork::rusty_fork_test;
use tokio::runtime::Handle;
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, ResponseTemplate};

use common::http::{LIST_OBJECTS_RESPONSE, RecordingProxy, bind_local, remove_proxy_variables};

const BUCKET: &str = "amzn-s3-demo-bucket";

/// Set `HTTP_PROXY` to a local proxy and `NO_PROXY` to `no_proxy`, with no other proxy variable.
/// Then create a mount's clients, without signing, for a local S3 server that answers every request
/// as S3 answers a listing. The metadata client checks the bucket and sends a HeadObject request.
/// The CRT client then lists the bucket with a delimiter. Return the S3 server's URI, the targets
/// that the proxy recorded and the methods of the requests that reached the S3 server.
///
/// Only call it in a forked test process, in which no other thread is running yet.
fn send_s3_requests(no_proxy: Option<&str>) -> (String, Vec<String>, Vec<String>) {
    let (proxy_listener, proxy_addr) = bind_local();
    // SAFETY: the test runs in a forked process, in which no other thread is running yet.
    unsafe {
        remove_proxy_variables();
        std::env::set_var("HTTP_PROXY", format!("http://{proxy_addr}"));
        if let Some(no_proxy) = no_proxy {
            std::env::set_var("NO_PROXY", no_proxy);
        }
    }

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let proxy = RecordingProxy::start(proxy_listener);
        let server = MockServer::start().await;
        Mock::given(any())
            .respond_with(ResponseTemplate::new(200).set_body_string(LIST_OBJECTS_RESPONSE))
            .mount(&server)
            .await;

        let config = ClientConfig {
            region: Region::new_user_specified("us-east-1".to_owned()),
            endpoint_url: Some(server.uri()),
            addressing_style: AddressingStyle::Path,
            dual_stack: false,
            transfer_acceleration: false,
            auth_config: AuthConfig::NoSigning,
            requester_pays: false,
            expected_bucket_owner: None,
            throughput_target: TargetThroughputSetting::Default,
            bind: None,
            part_config: PartConfig::with_part_size(8 * 1024 * 1024),
            user_agent: UserAgent::new(None),
            tls_config: None,
        };
        let pool = PagedPool::config()
            .with_candidate_sizes([CandidateSize::new(8 * 1024 * 1024)])
            .with_minimum_memory_limit()
            .build();
        let s3_path = S3Path::new(Bucket::new(BUCKET).unwrap(), Prefix::empty());
        let clients = config
            .create_clients(pool, Some(&s3_path), Handle::current())
            .await
            .expect("the clients should be created");
        // The server's response isn't a valid HeadObject response: only the request matters.
        let _ = clients.metadata_client.head_object(BUCKET, "key").await;
        ObjectClient::list_objects(&clients.client, BUCKET, None, "/", 1, "")
            .await
            .expect("the listing should succeed");

        let methods = server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .map(|request| request.method.to_string())
            .collect();
        (server.uri(), proxy.targets(), methods)
    })
}

rusty_fork_test! {
    /// The CRT client and the metadata client send their requests through the proxy in
    /// `HTTP_PROXY`.
    #[test]
    fn s3_requests_go_through_the_proxy() {
        let (origin, targets, methods) = send_s3_requests(None);
        // The proxy records the first request of each connection: the bucket check, on the metadata
        // client's connection, and the CRT client's listing.
        assert_eq!(targets.len(), 2, "{targets:?}");
        let check = format!("GET {origin}/{BUCKET}/?list-type=2&delimiter=&max-keys=0");
        assert!(targets[0].starts_with(&check), "{targets:?}");
        let listing = format!("GET {origin}/{BUCKET}/?list-type=2&delimiter=%2F");
        assert!(targets[1].starts_with(&listing), "{targets:?}");
        assert_eq!(methods, ["GET", "HEAD", "GET"]);
    }

    /// The CRT client and the metadata client send their requests directly to a host in
    /// `NO_PROXY`.
    #[test]
    fn s3_requests_skip_the_proxy_for_a_host_in_no_proxy() {
        let (_, targets, methods) = send_s3_requests(Some("127.0.0.1"));
        assert!(targets.is_empty(), "{targets:?}");
        assert_eq!(methods, ["GET", "HEAD", "GET"]);
    }
}
