#![cfg(feature = "s3_tests")]

pub mod common;
use aws_sdk_s3::primitives::ByteStream;
use bytes::Bytes;
use common::creds::{assert_no_permissions_error, get_no_permissions_provider};
use common::*;
use mountpoint_s3_client::config::{S3ClientAuthConfig, S3ClientConfig};
use mountpoint_s3_client::error::{CopyObjectError, ObjectClientError};
use mountpoint_s3_client::{ObjectClient, S3CrtClient};
use test_case::test_case;

#[tokio::test]
async fn test_copy_objects() {
    let sdk_client = get_test_sdk_client().await;
    let (bucket, prefix) = get_test_bucket_and_prefix("test_copy_objects");

    let key = format!("{prefix}/hello");
    let body = b"hello world!";
    sdk_client
        .put_object()
        .bucket(&bucket)
        .key(&key)
        .body(ByteStream::from(Bytes::from_static(body)))
        .send()
        .await
        .unwrap();

    let client: S3CrtClient = get_test_client();
    let copy_key = format!("{prefix}/hello2");

    let _result = client
        .copy_object(&bucket, &key, &bucket, &copy_key, &Default::default())
        .await
        .expect("copy_object operation should succeed");

    sdk_client
        .head_object()
        .bucket(&bucket)
        .key(&copy_key)
        .send()
        .await
        .expect("copied object should exist");
}

// Copy an object whose key has characters that the client percent-encodes in the copy source.
#[test_case("a%41b.txt"; "percent escape")]
#[test_case("é日本.txt"; "non-ASCII")]
#[test_case("a\tb.txt"; "tab")]
#[test_case("a\nb.txt"; "newline")]
#[test_case("a.txt "; "trailing space")]
#[test_case("a b+c&d=e?f#g.txt"; "other special characters")]
#[tokio::test]
async fn test_copy_object_special_characters(name: &str) {
    let sdk_client = get_test_sdk_client().await;
    let (bucket, prefix) = get_test_bucket_and_prefix("test_copy_object_special_characters");
    let key = format!("{prefix}{name}");
    sdk_client
        .put_object()
        .bucket(&bucket)
        .key(&key)
        .body(ByteStream::from(Bytes::from_static(b"data")))
        .send()
        .await
        .unwrap();

    let client: S3CrtClient = get_test_client();
    let copy_key = format!("{prefix}copied {name}");
    client
        .copy_object(&bucket, &key, &bucket, &copy_key, &Default::default())
        .await
        .expect("copy_object operation should succeed");

    let head = sdk_client
        .head_object()
        .bucket(&bucket)
        .key(&copy_key)
        .send()
        .await
        .expect("copied object should exist");
    assert_eq!(head.content_length(), Some(4));
}

#[tokio::test]
async fn test_copy_object_no_permission() {
    let (bucket, prefix) = get_test_bucket_and_prefix("test_copy_object_no_permission");

    let provider = get_no_permissions_provider().await;
    let config = S3ClientConfig::new()
        .auth_config(S3ClientAuthConfig::Provider(provider))
        .endpoint_config(get_test_endpoint_config());
    let client: S3CrtClient = get_test_client_with_config(config);

    let key = format!("{prefix}/hello");
    let copy_key = format!("{prefix}/hello2");

    let err = client
        .copy_object(&bucket, &key, &bucket, &copy_key, &Default::default())
        .await
        .expect_err("should fail if no permission to access S3");
    assert_no_permissions_error!(err);
}

#[tokio::test]
async fn test_copy_object_non_existing_key() {
    let (bucket, prefix) = get_test_bucket_and_prefix("test_copy_objects");
    let key = format!("{prefix}/hello");
    let copy_key = format!("{prefix}/hello2");

    let client: S3CrtClient = get_test_client();
    let result = client
        .copy_object(&bucket, &key, &bucket, &copy_key, &Default::default())
        .await;

    assert!(matches!(
        result,
        Err(ObjectClientError::ServiceError(CopyObjectError::NotFound))
    ));
}

// TODO: Add integration test for cross bucket copy but before that need to set up a new environment variable for a new bucket.
