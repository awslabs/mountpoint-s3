//! Tests of the SDK client that sends the file system's metadata requests, with its connections
//! bound to network interfaces. Only Linux supports binding to network interfaces.

#![cfg(target_os = "linux")]

mod common;

use std::num::NonZeroUsize;

use mountpoint_s3_client::config::{Allocator, EndpointConfig, TlsConfig, Uri};
use mountpoint_s3_fs::s3::sdk_client::{SdkClientAuth, SdkClientConfig, build_sdk_client};
use rusty_fork::rusty_fork_test;
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, ResponseTemplate};

use common::http::{
    LIST_OBJECTS_RESPONSE, RecordingProxy, TestPki, bind_local, remove_proxy_variables, start_https_server,
};

const BUCKET: &str = "amzn-s3-demo-bucket";

/// A local server that answers every request with an empty `ListObjectsV2` result.
async fn start_server() -> MockServer {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_string(LIST_OBJECTS_RESPONSE))
        .mount(&server)
        .await;
    server
}

/// The configuration of an SDK client that sends its requests to `endpoint` with one attempt per
/// request, bound to `interfaces`.
fn sdk_client_config(endpoint: &str, interfaces: &[&str]) -> SdkClientConfig {
    let uri = Uri::new_from_str(&Allocator::default(), endpoint).unwrap();
    SdkClientConfig::new(EndpointConfig::new("us-east-1").endpoint(uri), SdkClientAuth::NoSigning)
        .max_attempts(NonZeroUsize::new(1).unwrap())
        .network_interface_names(interfaces.iter().map(|interface| interface.to_string()).collect())
}

/// An SDK client that sends its requests to `server` with one attempt per request, bound to
/// `interfaces`.
fn sdk_client(server: &MockServer, interfaces: &[&str]) -> aws_sdk_s3::Client {
    build_sdk_client(&sdk_client_config(&server.uri(), interfaces)).unwrap()
}

/// With network interfaces, the client trusts the CA bundle of its TLS configuration: it reaches a
/// local HTTPS server whose certificate is signed by a test CA, which no default trust store holds.
#[tokio::test(flavor = "multi_thread")]
async fn interfaces_use_the_ca_bundle() {
    let dir = tempfile::tempdir().unwrap();
    let pki = TestPki::generate();
    let ca_bundle = pki.write_ca_bundle(dir.path());
    let (listener, endpoint) = bind_local();
    let requests = start_https_server(listener, &pki, LIST_OBJECTS_RESPONSE);

    let config = sdk_client_config(&format!("https://{endpoint}"), &["lo"])
        .tls_config(&TlsConfig::new().with_trust_store_path(&ca_bundle));
    let client = build_sdk_client(&config).unwrap();
    client
        .list_objects_v2()
        .bucket(BUCKET)
        .send()
        .await
        .expect("the request should succeed");
    assert_eq!(requests.get(), 1);
}

rusty_fork_test! {
    /// With network interfaces, the SDK client's requests go through the proxy in `HTTP_PROXY`.
    #[test]
    fn requests_through_an_interface_go_through_the_proxy() {
        let (proxy_listener, proxy_addr) = bind_local();
        // SAFETY: the test runs in a forked process, in which no other thread is running yet.
        unsafe {
            remove_proxy_variables();
            std::env::set_var("HTTP_PROXY", format!("http://{proxy_addr}"));
        }

        let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
        runtime.block_on(async {
            let proxy = RecordingProxy::start(proxy_listener);
            let server = start_server().await;
            let client = sdk_client(&server, &["lo"]);

            client
                .list_objects_v2()
                .bucket(BUCKET)
                .send()
                .await
                .expect("the request should succeed");
            assert_eq!(server.received_requests().await.unwrap().len(), 1);
            let targets = proxy.targets();
            let expected = format!("GET {}/{BUCKET}/", server.uri());
            assert!(
                targets.len() == 1 && targets[0].starts_with(&expected),
                "the request should go through the proxy: {targets:?}"
            );
        });
    }
}

/// Tests of a mount's metadata client with the network interfaces of the mount, against S3.
#[cfg(feature = "s3_tests")]
mod s3_tests {
    use mountpoint_s3_client::config::AddressingStyle;
    use mountpoint_s3_client::user_agent::UserAgent;
    use mountpoint_s3_fs::memory::{CandidateSize, PagedPool};
    use mountpoint_s3_fs::s3::config::{AuthConfig, ClientConfig, PartConfig, Region, TargetThroughputSetting};
    use mountpoint_s3_fs::{MetadataClient, MetadataErrorKind};
    use rusty_fork::rusty_fork_test;
    use tokio::runtime::Handle;

    use crate::common::s3::{get_test_bucket_and_prefix, get_test_endpoint_url, get_test_region};

    /// The configuration of a mount's clients, bound to `interface`.
    fn client_config(interface: &str) -> ClientConfig {
        ClientConfig {
            region: Region::new_user_specified(get_test_region()),
            endpoint_url: get_test_endpoint_url(),
            addressing_style: AddressingStyle::Automatic,
            dual_stack: false,
            transfer_acceleration: false,
            auth_config: AuthConfig::Default,
            requester_pays: false,
            expected_bucket_owner: None,
            throughput_target: TargetThroughputSetting::Default,
            bind: Some(vec![interface.to_owned()]),
            part_config: PartConfig::with_part_size(8 * 1024 * 1024),
            user_agent: UserAgent::new(None),
            tls_config: None,
        }
    }

    /// The interface of the host's default route, from `ip route`.
    fn default_route_interface() -> String {
        let output = std::process::Command::new("ip")
            .arg("route")
            .output()
            .expect("`ip route` should run");
        assert!(output.status.success(), "`ip route` should succeed");
        let routes = String::from_utf8_lossy(&output.stdout);
        let default_route = routes
            .lines()
            .find(|line| line.starts_with("default"))
            .expect("the host should have a default route");
        let fields: Vec<&str> = default_route.split_whitespace().collect();
        let dev = fields
            .iter()
            .position(|field| *field == "dev")
            .expect("the route's device");
        fields[dev + 1].to_owned()
    }

    rusty_fork_test! {
        /// A mount's metadata client sends its requests through the mount's network interfaces:
        /// through the interface of the default route, they reach S3. Through the loopback
        /// interface, they don't.
        #[test]
        fn metadata_client_uses_the_mount_interfaces() {
            // SAFETY: the test runs in a forked process, in which no other thread is running yet.
            unsafe {
                std::env::set_var("AWS_MAX_ATTEMPTS", "1");
            }
            let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
            runtime.block_on(async {
                let (bucket, prefix) = get_test_bucket_and_prefix("metadata_client_uses_the_mount_interfaces");
                let key = format!("{prefix}missing");
                let head_object = |interface: String| {
                    let (bucket, key) = (bucket.clone(), key.clone());
                    async move {
                        let pool = PagedPool::config()
                            .with_candidate_sizes([CandidateSize::new(8 * 1024 * 1024)])
                            .with_minimum_memory_limit()
                            .build();
                        let clients = client_config(&interface)
                            .create_clients(pool, None, Handle::current())
                            .await
                            .expect("the clients should be created");
                        clients.metadata_client.head_object(&bucket, &key).await
                    }
                };

                let err = head_object(default_route_interface()).await.unwrap_err();
                assert_eq!(err.kind(), &MetadataErrorKind::NotFound, "{err:?}");
                let err = head_object("lo".to_owned()).await.unwrap_err();
                assert_eq!(err.kind(), &MetadataErrorKind::Other, "{err:?}");
            });
        }
    }
}
