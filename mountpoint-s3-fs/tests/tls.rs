//! Tests of a custom CA bundle on the SDK client that sends the file system's metadata requests.
//!
//! The clients send their requests to a local HTTPS server whose certificate is signed by a test
//! CA, which no default trust store holds.

mod common;

use std::net::SocketAddr;
use std::num::NonZeroUsize;
use std::path::Path;
use std::time::Duration;

use mountpoint_s3_client::config::{AddressingStyle, Allocator, EndpointConfig, TlsConfig, Uri};
use mountpoint_s3_client::user_agent::UserAgent;
use mountpoint_s3_fs::MetadataClient;
use mountpoint_s3_fs::memory::{CandidateSize, PagedPool};
use mountpoint_s3_fs::s3::config::{AuthConfig, ClientConfig, PartConfig, Region, TargetThroughputSetting};
use mountpoint_s3_fs::s3::sdk_client::{SdkClientAuth, SdkClientConfig, build_sdk_client};
use rusty_fork::rusty_fork_test;
use tokio::runtime::Handle;

use common::http::{
    LIST_OBJECTS_RESPONSE, RecordingProxy, TestPki, bind_local, generate_unrelated_ca_pem, remove_proxy_variables,
    start_https_server,
};

const BUCKET: &str = "amzn-s3-demo-bucket";

/// The configuration of an SDK client that sends its requests to `endpoint` over HTTPS with one
/// attempt per request. With `ca_bundle`, the client trusts only the CA bundle at that path.
fn sdk_client_config(endpoint: SocketAddr, ca_bundle: Option<&Path>) -> SdkClientConfig {
    let uri = Uri::new_from_str(&Allocator::default(), format!("https://{endpoint}")).unwrap();
    let config = SdkClientConfig::new(EndpointConfig::new("us-east-1").endpoint(uri), SdkClientAuth::NoSigning)
        .max_attempts(NonZeroUsize::new(1).unwrap());
    match ca_bundle {
        Some(ca_bundle) => config.tls_config(&TlsConfig::new().with_trust_store_path(ca_bundle)),
        None => config,
    }
}

async fn list_objects(config: &SdkClientConfig) -> Result<(), String> {
    let client = build_sdk_client(config).unwrap();
    let request = client.list_objects_v2().bucket(BUCKET).send();
    match tokio::time::timeout(Duration::from_secs(30), request).await {
        Ok(result) => result.map(|_| ()).map_err(|e| format!("{e:?}")),
        Err(_) => panic!("the request should not time out"),
    }
}

/// A mount's metadata client trusts the CA bundle in the mount's TLS configuration.
#[tokio::test(flavor = "multi_thread")]
async fn metadata_client_trusts_the_ca_bundle() {
    let dir = tempfile::tempdir().unwrap();
    let pki = TestPki::generate();
    let ca_bundle = pki.write_ca_bundle(dir.path());
    let (listener, endpoint) = bind_local();
    let requests = start_https_server(listener, &pki, LIST_OBJECTS_RESPONSE);

    let config = ClientConfig {
        region: Region::new_user_specified("us-east-1".to_owned()),
        endpoint_url: Some(format!("https://{endpoint}")),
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
        tls_config: Some(TlsConfig::new().with_trust_store_path(&ca_bundle)),
    };
    let pool = PagedPool::config()
        .with_candidate_sizes([CandidateSize::new(8 * 1024 * 1024)])
        .with_minimum_memory_limit()
        .build();
    let clients = config
        .create_clients(pool, None, Handle::current())
        .await
        .expect("the clients should be created");
    let request = clients.metadata_client.list_objects(BUCKET, None, "/", 1000, "");
    tokio::time::timeout(Duration::from_secs(30), request)
        .await
        .expect("the request should not time out")
        .expect("the request should succeed");
    assert_eq!(requests.get(), 1);
}

rusty_fork_test! {
    /// The CA bundle replaces the default trust store. Here the default trust store holds the test
    /// CA, through `SSL_CERT_FILE`: a client without a CA bundle trusts the server. A client with a
    /// CA bundle that didn't sign the server's certificate doesn't.
    #[test]
    fn ca_bundle_replaces_the_default_trust_store() {
        let dir = tempfile::tempdir().unwrap();
        let pki = TestPki::generate();
        let test_ca = pki.write_ca_bundle(dir.path());
        let unrelated_ca = dir.path().join("unrelated-ca.pem");
        std::fs::write(&unrelated_ca, generate_unrelated_ca_pem()).unwrap();
        let (listener, endpoint) = bind_local();
        // SAFETY: the test runs in a forked process, in which no other thread is running yet.
        unsafe {
            remove_proxy_variables();
            std::env::remove_var("SSL_CERT_DIR");
            std::env::set_var("SSL_CERT_FILE", &test_ca);
        }

        let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
        runtime.block_on(async {
            let requests = start_https_server(listener, &pki, LIST_OBJECTS_RESPONSE);

            list_objects(&sdk_client_config(endpoint, None))
                .await
                .expect("the default trust store should trust the server");
            let result = list_objects(&sdk_client_config(endpoint, Some(&unrelated_ca))).await;
            assert!(result.is_err(), "the CA bundle should not trust the server");
            assert_eq!(requests.get(), 1, "only the first client's request should reach the server");
        });
    }

    /// With a CA bundle, the SDK client's requests go through the proxy in `HTTPS_PROXY`.
    #[test]
    fn requests_with_a_ca_bundle_go_through_the_proxy() {
        let dir = tempfile::tempdir().unwrap();
        let pki = TestPki::generate();
        let ca_bundle = pki.write_ca_bundle(dir.path());
        let (listener, endpoint) = bind_local();
        let (proxy_listener, proxy_addr) = bind_local();
        // SAFETY: the test runs in a forked process, in which no other thread is running yet.
        unsafe {
            remove_proxy_variables();
            std::env::set_var("HTTPS_PROXY", format!("http://{proxy_addr}"));
        }

        let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
        runtime.block_on(async {
            let proxy = RecordingProxy::start(proxy_listener);
            let requests = start_https_server(listener, &pki, LIST_OBJECTS_RESPONSE);

            list_objects(&sdk_client_config(endpoint, Some(&ca_bundle)))
                .await
                .expect("the request should succeed");
            assert_eq!(requests.get(), 1);
            assert_eq!(proxy.targets(), [format!("CONNECT {endpoint}")]);
        });
    }
}
