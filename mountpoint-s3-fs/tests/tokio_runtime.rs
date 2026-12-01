//! Tests that Mountpoint's S3 clients and file system can be created and used inside a caller's
//! Tokio runtime, as libraries and `#[tokio::test]` tests use them.
//!
//! The tests create the clients with [ClientConfig::create_clients] for the bucket of a local mock
//! server. The clients sign with the default credentials chain, which finds the server's
//! credentials in the environment.

mod common;

use common::make_test_filesystem_with_metadata;
use common::mock_server::{ACCESS_KEY, AddObjectRequest, MockServer, Operation, REGION, SECRET_KEY};
use mountpoint_s3_client::S3CrtClient;
use mountpoint_s3_client::config::AddressingStyle;
use mountpoint_s3_client::user_agent::UserAgent;
use mountpoint_s3_fs::S3Filesystem;
use mountpoint_s3_fs::fs::{INodeNo, OpenFlags};
use mountpoint_s3_fs::memory::{CandidateSize, PagedPool};
use mountpoint_s3_fs::s3::config::{AuthConfig, ClientConfig, PartConfig, Region, S3Clients, TargetThroughputSetting};
use mountpoint_s3_fs::s3::{Bucket, Prefix, S3Path};
use tokio::runtime::Handle;

const PART_SIZE: usize = 8 * 1024 * 1024;
const KEY: &str = "key";
const CONTENT: &[u8] = b"hello world";

/// Put the mock server's credentials in the environment, for the default credentials chain.
/// These tests are a test binary of their own, so the variables don't reach other tests.
#[ctor::ctor(unsafe)]
fn set_credentials() {
    // SAFETY: constructors run before `main`, on the process's only thread.
    unsafe {
        std::env::set_var("AWS_ACCESS_KEY_ID", ACCESS_KEY);
        std::env::set_var("AWS_SECRET_ACCESS_KEY", SECRET_KEY);
        std::env::remove_var("AWS_SESSION_TOKEN");
    }
}

/// Inside a current-thread runtime, as in `#[tokio::test]`, the clients run on a multi-thread
/// runtime that the caller owns.
#[tokio::test]
async fn current_thread_runtime_with_a_multi_thread_handle() {
    let server = MockServer::config().build().await;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    serve_requests(&server, runtime.handle().clone()).await;
    // Tokio doesn't allow dropping a runtime inside another one: shut it down without waiting.
    runtime.shutdown_background();
}

/// Inside a multi-thread runtime, the clients can run on the same runtime.
#[tokio::test(flavor = "multi_thread")]
async fn multi_thread_runtime() {
    let server = MockServer::config().build().await;
    serve_requests(&server, Handle::current()).await;
}

/// The clients don't run on a current-thread runtime.
#[tokio::test]
async fn current_thread_handle_is_rejected() {
    let server = MockServer::config().build().await;
    let error = client_config(&server)
        .create_clients(pool(), Some(&s3_path(&server)), Handle::current())
        .await
        .expect_err("a current-thread runtime should be rejected");
    assert!(format!("{error:#}").contains("multi-thread Tokio runtime"), "{error:#}");
}

/// Read an object twice with clients and a file system created with `tokio_handle`: first on the
/// test's thread, then on another thread that polls the requests with
/// `futures::executor::block_on`, as the FUSE worker threads do, while the test's thread blocks.
async fn serve_requests(server: &MockServer, tokio_handle: Handle) {
    server.add_object(KEY, AddObjectRequest::new(CONTENT)).await;
    let pool = pool();
    let S3Clients {
        client,
        metadata_client,
    } = client_config(server)
        .create_clients(pool.clone(), Some(&s3_path(server)), tokio_handle)
        .await
        .expect("failed to create the clients");
    let fs = make_test_filesystem_with_metadata(
        client,
        metadata_client,
        pool,
        server.bucket(),
        &Prefix::empty(),
        Default::default(),
    );
    let head_counter = server.new_counter(Operation::HeadObject);

    read_object(&fs).await;
    std::thread::scope(|scope| {
        scope.spawn(|| futures::executor::block_on(read_object(&fs)));
    });
    // In each read, the lookup and the open (which revalidates the inode) each send a HeadObject
    // request.
    assert_eq!(head_counter.count(), 4);
}

/// Look up, open and read the object.
async fn read_object(fs: &S3Filesystem<S3CrtClient>) {
    let entry = fs
        .lookup(INodeNo::ROOT, KEY.as_ref())
        .await
        .expect("lookup should succeed");
    let ino = entry.attr.ino;
    let fh = fs
        .open(ino, OpenFlags::empty(), 0)
        .await
        .expect("open should succeed")
        .fh;
    let data = fs.read(ino, fh, 0, 4096, 0, None).await.expect("read should succeed");
    assert_eq!(&data[..], CONTENT);
    fs.release(ino, fh, 0, None, true)
        .await
        .expect("release should succeed");
}

/// The configuration of clients for the server's bucket, with the default credentials chain.
fn client_config(server: &MockServer) -> ClientConfig {
    ClientConfig {
        region: Region::new_user_specified(REGION.to_owned()),
        endpoint_url: Some(server.endpoint_url()),
        addressing_style: AddressingStyle::Path,
        dual_stack: false,
        transfer_acceleration: false,
        auth_config: AuthConfig::Default,
        requester_pays: false,
        expected_bucket_owner: None,
        throughput_target: TargetThroughputSetting::Default,
        bind: None,
        part_config: PartConfig::with_part_size(PART_SIZE),
        user_agent: UserAgent::new(None),
        tls_config: None,
    }
}

fn pool() -> PagedPool {
    PagedPool::config()
        .with_candidate_sizes([CandidateSize::new(PART_SIZE)])
        .with_minimum_memory_limit()
        .build()
}

fn s3_path(server: &MockServer) -> S3Path {
    S3Path::new(Bucket::new(server.bucket()).unwrap(), Prefix::empty())
}
