//! A [MetadataClient] that sends the superblock's requests with an S3 client from the AWS SDK for
//! Rust.

use std::future::Future;
use std::num::NonZeroUsize;
use std::pin::Pin;
use std::str::FromStr;
use std::sync::LazyLock;
use std::task::{Context, Poll};
use std::time::SystemTime;

use async_trait::async_trait;
use aws_sdk_s3::config::http::HttpResponse;
use aws_sdk_s3::config::interceptors::BeforeTransmitInterceptorContextMut;
use aws_sdk_s3::config::{ConfigBag, Intercept, RuntimeComponents};
use aws_sdk_s3::error::{BoxError, ProvideErrorMetadata as _, SdkError};
use aws_sdk_s3::operation::list_objects_v2::builders::ListObjectsV2FluentBuilder;
use aws_sdk_s3::operation::{RequestId as _, RequestIdExt as _};
use aws_sdk_s3::primitives::DateTime;
use aws_sdk_s3::types::{Object, OptionalObjectAttributes, RequestPayer};
use mountpoint_s3_client::types::RestoreStatus;
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use regex::Regex;
use thiserror::Error;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc2822;
use tokio::runtime::Handle;
use tokio::sync::Semaphore;

use crate::superblock::{
    ErrorMeta, HeadInfo, ListPage, ListedObject, MetadataClient, MetadataError, MetadataErrorKind, MetadataErrorSource,
};
use crate::sync::Arc;

const HEAD_OBJECT: &str = "HeadObject";
const LIST_OBJECTS: &str = "ListObjectsV2";
const DELETE_OBJECT: &str = "DeleteObject";
const RENAME_OBJECT: &str = "RenameObject";

/// The characters to percent-encode in the source key of a RenameObject request. S3
/// percent-decodes `x-amz-rename-source` to get the source key. Every character except the
/// unreserved characters of RFC 3986 and `/` is encoded.
const RENAME_SOURCE_ENCODE_SET: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~')
    .remove(b'/');

/// A [MetadataClient] that sends the superblock's requests with an S3 client from the AWS SDK for
/// Rust (see [build_sdk_client](super::sdk_client::build_sdk_client)).
///
/// The SDK client's futures must be polled and dropped inside a Tokio runtime. This client's
/// futures enter the client's runtime while they are polled and when they are dropped, so they can
/// be polled and dropped anywhere, inside or outside a runtime. Dropping a request's future cancels
/// the request.
#[derive(Debug, Clone)]
pub struct SdkMetadataClient {
    /// Sends the requests.
    client: aws_sdk_s3::Client,
    /// The runtime the requests run on. The SDK client's futures need a Tokio runtime. The
    /// superblock polls this client's futures on threads that aren't part of one.
    tokio_handle: Handle,
    /// The requester-pays setting of each request, if any.
    request_payer: Option<RequestPayer>,
    /// The expected bucket owner of each request, if any.
    bucket_owner: Option<Arc<str>>,
    /// The permits of the requests in flight, if their number is limited.
    request_permits: Option<Arc<Semaphore>>,
}

impl SdkMetadataClient {
    /// A metadata client sending requests with `client` on the runtime of `tokio_handle`.
    ///
    /// If `tokio_handle` belongs to a current-thread runtime, requests polled on other threads only
    /// make progress while the runtime's own thread drives it. A file system mounted with FUSE polls
    /// the requests on its worker threads: it needs a multi-thread runtime.
    pub fn new(client: aws_sdk_s3::Client, tokio_handle: Handle) -> Self {
        Self {
            client,
            tokio_handle,
            request_payer: None,
            bucket_owner: None,
            request_permits: None,
        }
    }

    /// Set the `x-amz-request-payer` value (e.g. `requester`) of HeadObject, ListObjectsV2 and
    /// DeleteObject requests.
    pub fn request_payer(mut self, request_payer: &str) -> Self {
        self.request_payer = Some(RequestPayer::from(request_payer));
        self
    }

    /// Send at most `max_requests` requests at once. The others wait, in the order they arrive. A
    /// request holds its permit until it completes, across the SDK's retries and the backoff before
    /// each.
    pub fn max_requests_in_flight(mut self, max_requests: NonZeroUsize) -> Self {
        let permits = max_requests.get().min(Semaphore::MAX_PERMITS);
        self.request_permits = Some(Arc::new(Semaphore::new(permits)));
        self
    }

    /// Set the expected bucket owner (`x-amz-expected-bucket-owner`) of every request.
    pub fn bucket_owner(mut self, bucket_owner: &str) -> Self {
        self.bucket_owner = Some(Arc::from(bucket_owner));
        self
    }

    /// Check that `bucket` can be listed at `prefix`, with a ListObjectsV2 request for no keys.
    ///
    /// A 301 response, or a 400 response whose code isn't `AccessDenied`, `InvalidToken`,
    /// `ExpiredToken` or `SignatureDoesNotMatch`, that carries the bucket's region
    /// (`x-amz-bucket-region`) means that the request went to a region other than the bucket's: the
    /// error is [BucketCheckError::IncorrectRegion]. S3 also sends the bucket's region with other
    /// errors, such as a 403 `AccessDenied` in the bucket's own region.
    pub async fn check_bucket(&self, bucket: &str, prefix: &str) -> Result<(), BucketCheckError> {
        let request = self.list_objects_request(bucket, None, "", 0, prefix);
        self.run(async move {
            request.send().await.map(|_| ()).map_err(|error| {
                let region = error
                    .raw_response()
                    .filter(|response| match response.status().as_u16() {
                        301 => true,
                        400 => !matches!(
                            error.code(),
                            Some("AccessDenied" | "InvalidToken" | "ExpiredToken" | "SignatureDoesNotMatch")
                        ),
                        _ => false,
                    })
                    .and_then(|response| response.headers().get("x-amz-bucket-region"))
                    .map(str::to_owned);
                let error = request_error(LIST_OBJECTS, error, no_such_bucket_error);
                match region {
                    Some(region) => BucketCheckError::IncorrectRegion { region, source: error },
                    None => BucketCheckError::Request(error),
                }
            })
        })
        .await
    }

    /// A ListObjectsV2 request with the client's request settings.
    fn list_objects_request(
        &self,
        bucket: &str,
        continuation_token: Option<String>,
        delimiter: &str,
        max_keys: usize,
        prefix: &str,
    ) -> ListObjectsV2FluentBuilder {
        self.client
            .list_objects_v2()
            .bucket(bucket)
            .set_continuation_token(continuation_token)
            .delimiter(delimiter)
            .max_keys(i32::try_from(max_keys).unwrap_or(i32::MAX))
            .prefix(prefix)
            .optional_object_attributes(OptionalObjectAttributes::RestoreStatus)
            .set_request_payer(self.request_payer.clone())
            .set_expected_bucket_owner(self.bucket_owner.as_deref().map(str::to_owned))
    }

    /// Wait for `request`, entering the Tokio runtime while it is polled and when it is dropped, as
    /// the SDK client's futures need. With a limit on the requests in flight, `request` starts once
    /// it has a permit. Dropping the returned future drops `request`, which cancels the request.
    async fn run<T>(&self, request: impl Future<Output = T> + Send) -> T {
        let permits = self.request_permits.clone();
        InRuntime {
            tokio_handle: self.tokio_handle.clone(),
            future: Some(Box::pin(async move {
                let _permit = match &permits {
                    Some(permits) => Some(permits.acquire().await.expect("the semaphore is never closed")),
                    None => None,
                };
                request.await
            })),
        }
        .await
    }
}

/// The failures of [SdkMetadataClient::check_bucket].
#[derive(Debug, Error)]
pub enum BucketCheckError {
    /// S3 answered with the bucket's region: the request was sent to another region.
    #[error("the bucket is in region {region}")]
    IncorrectRegion {
        region: String,
        #[source]
        source: MetadataError,
    },
    /// The request failed for another reason.
    #[error(transparent)]
    Request(MetadataError),
}

#[async_trait]
impl MetadataClient for SdkMetadataClient {
    async fn head_object(&self, bucket: &str, key: &str) -> Result<HeadInfo, MetadataError> {
        let request = self
            .client
            .head_object()
            .bucket(bucket)
            .key(key)
            .set_request_payer(self.request_payer.clone())
            .set_expected_bucket_owner(self.bucket_owner.as_deref().map(str::to_owned));
        self.run(async move {
            let output = request
                .send()
                .await
                .map_err(|error| request_error(HEAD_OBJECT, error, head_object_error))?;
            let size = output
                .content_length
                .ok_or_else(|| missing(HEAD_OBJECT, "Content-Length"))?;
            Ok(HeadInfo {
                size: u64::try_from(size).map_err(|_| invalid(HEAD_OBJECT, format!("Content-Length {size}")))?,
                last_modified: offset_date_time(
                    HEAD_OBJECT,
                    output
                        .last_modified
                        .ok_or_else(|| missing(HEAD_OBJECT, "Last-Modified"))?,
                )?,
                etag: output.e_tag.ok_or_else(|| missing(HEAD_OBJECT, "ETag"))?,
                storage_class: output.storage_class.map(|class| class.as_str().to_owned()),
                restore_status: output
                    .restore
                    .map(|header| parse_restore_header(&header).ok_or_else(|| invalid(HEAD_OBJECT, header)))
                    .transpose()?,
            })
        })
        .await
    }

    async fn list_objects(
        &self,
        bucket: &str,
        continuation_token: Option<String>,
        delimiter: &str,
        max_keys: usize,
        prefix: &str,
    ) -> Result<ListPage, MetadataError> {
        let request = self.list_objects_request(bucket, continuation_token, delimiter, max_keys, prefix);
        self.run(async move {
            let output = request
                .send()
                .await
                .map_err(|error| request_error(LIST_OBJECTS, error, no_such_bucket_error))?;
            // A truncated page without a continuation token would end the listing early.
            let truncated = output
                .is_truncated
                .ok_or_else(|| missing(LIST_OBJECTS, "IsTruncated"))?;
            if truncated != output.next_continuation_token.is_some() {
                return Err(invalid(LIST_OBJECTS, "IsTruncated doesn't match NextContinuationToken"));
            }
            Ok(ListPage {
                objects: output
                    .contents
                    .unwrap_or_default()
                    .into_iter()
                    .map(listed_object)
                    .collect::<Result<_, _>>()?,
                common_prefixes: output
                    .common_prefixes
                    .unwrap_or_default()
                    .into_iter()
                    .map(|prefix| prefix.prefix.ok_or_else(|| missing(LIST_OBJECTS, "Prefix")))
                    .collect::<Result<_, _>>()?,
                next_continuation_token: output.next_continuation_token,
            })
        })
        .await
    }

    async fn delete_object(&self, bucket: &str, key: &str) -> Result<(), MetadataError> {
        let request = self
            .client
            .delete_object()
            .bucket(bucket)
            .key(key)
            .set_request_payer(self.request_payer.clone())
            .set_expected_bucket_owner(self.bucket_owner.as_deref().map(str::to_owned));
        self.run(async move {
            request
                .send()
                .await
                .map(|_| ())
                .map_err(|error| request_error(DELETE_OBJECT, error, no_such_bucket_error))
        })
        .await
    }

    async fn rename_object(
        &self,
        bucket: &str,
        src_key: &str,
        dst_key: &str,
        overwrite: bool,
    ) -> Result<(), MetadataError> {
        // No requester-pays setting: the SDK doesn't model it for RenameObject, and directory buckets,
        // the only buckets that support RenameObject, don't support Requester Pays (see
        // https://docs.aws.amazon.com/AmazonS3/latest/userguide/s3-express-differences.html#s3-express-differences-unsupported-features).
        let mut request = self
            .client
            .rename_object()
            .bucket(bucket)
            .key(dst_key)
            .rename_source(utf8_percent_encode(src_key, RENAME_SOURCE_ENCODE_SET).to_string())
            .set_destination_if_none_match((!overwrite).then(|| "*".to_owned()))
            .customize();
        if let Some(bucket_owner) = &self.bucket_owner {
            request = request.interceptor(ExpectedBucketOwner(bucket_owner.clone()));
        }
        self.run(async move {
            request
                .send()
                .await
                .map(|_| ())
                .map_err(|error| request_error(RENAME_OBJECT, error, rename_object_error))
        })
        .await
    }
}

/// Adds the expected bucket owner to RenameObject requests: the SDK doesn't model it there, but S3
/// Express One Zone checks it. A value that isn't a valid header value fails the request.
#[derive(Debug)]
struct ExpectedBucketOwner(Arc<str>);

impl Intercept for ExpectedBucketOwner {
    fn name(&self) -> &'static str {
        "ExpectedBucketOwner"
    }

    fn modify_before_signing(
        &self,
        context: &mut BeforeTransmitInterceptorContextMut<'_>,
        _runtime_components: &RuntimeComponents,
        _cfg: &mut ConfigBag,
    ) -> Result<(), BoxError> {
        context
            .request_mut()
            .headers_mut()
            .try_insert("x-amz-expected-bucket-owner", self.0.to_string())?;
        Ok(())
    }
}

/// A future that enters a Tokio runtime each time it is polled, and when it is dropped.
struct InRuntime<F> {
    tokio_handle: Handle,
    /// The inner future, taken out only to drop it inside the runtime.
    future: Option<Pin<Box<F>>>,
}

impl<F: Future> Future for InRuntime<F> {
    type Output = F::Output;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<F::Output> {
        let this = self.get_mut();
        let _guard = this.tokio_handle.enter();
        this.future
            .as_mut()
            .expect("the future is only taken when dropped")
            .as_mut()
            .poll(cx)
    }
}

impl<F> Drop for InRuntime<F> {
    fn drop(&mut self) {
        // Dropping an SDK request can spawn a task, for example when the HTTP client returns the
        // request's connection to its pool.
        let _guard = self.tokio_handle.enter();
        self.future.take();
    }
}

/// The failures of an [SdkMetadataClient] request, the source of its [MetadataError]s.
#[derive(Debug, Error)]
enum SdkMetadataError {
    /// The SDK client returned an error.
    #[error("{operation} request failed")]
    Request {
        operation: &'static str,
        meta: ErrorMeta,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    /// The response is missing a field the superblock needs, or has an invalid value.
    #[error("invalid {operation} response: {reason}")]
    InvalidResponse { operation: &'static str, reason: String },
}

impl MetadataErrorSource for SdkMetadataError {
    fn error_meta(&self) -> ErrorMeta {
        match self {
            SdkMetadataError::Request { meta, .. } => meta.clone(),
            SdkMetadataError::InvalidResponse { .. } => ErrorMeta::default(),
        }
    }
}

/// A [MetadataError] for an SDK error.
///
/// `operation_error` tells, from the response's HTTP status and S3 error code, whether the response
/// is one of the operation's own errors, and its kind. Those are outcomes of the operation, such as
/// a missing key or an existing destination, rather than S3 failures. Their metadata has no
/// status, error code or message. Any other failure is of kind [Other](MetadataErrorKind::Other).
/// Its metadata has the response's status, error code and message, except that throttling (HTTP
/// 503) always reports the `SlowDown` code and message, as a HeadObject response has no body to read
/// them from. The metadata of every failure with a response has the response's request ids.
fn request_error<E>(
    operation: &'static str,
    error: SdkError<E, HttpResponse>,
    operation_error: impl FnOnce(Option<u16>, Option<&str>) -> Option<MetadataErrorKind>,
) -> MetadataError
where
    E: aws_sdk_s3::error::ProvideErrorMetadata + std::error::Error + Send + Sync + 'static,
{
    let status = error.raw_response().map(|response| response.status().as_u16());
    let request_ids = ErrorMeta {
        request_id: error.request_id().map(str::to_owned),
        extended_request_id: error.extended_request_id().map(str::to_owned),
        ..Default::default()
    };
    let (kind, meta) = match (operation_error(status, error.code()), status) {
        (Some(kind), _) => (kind, request_ids),
        (None, Some(503)) => (
            MetadataErrorKind::Other,
            ErrorMeta {
                http_status: Some(503),
                error_code: Some("SlowDown".to_owned()),
                error_message: Some("Please reduce your request rate.".to_owned()),
                ..request_ids
            },
        ),
        (None, _) => (
            MetadataErrorKind::Other,
            ErrorMeta {
                http_status: status.map(i32::from),
                error_code: error.code().map(str::to_owned),
                error_message: error.message().map(str::to_owned),
                ..request_ids
            },
        ),
    };
    MetadataError::new(
        kind,
        SdkMetadataError::Request {
            operation,
            meta,
            source: Box::new(error),
        },
    )
}

/// HeadObject's own error: a missing key. HeadObject responses have no body: the status alone tells
/// a missing key.
fn head_object_error(status: Option<u16>, _code: Option<&str>) -> Option<MetadataErrorKind> {
    (status == Some(404)).then_some(MetadataErrorKind::NotFound)
}

/// The own error of ListObjectsV2 and DeleteObject: a missing bucket. A missing key isn't an error
/// for DeleteObject.
fn no_such_bucket_error(status: Option<u16>, code: Option<&str>) -> Option<MetadataErrorKind> {
    (status == Some(404) && code == Some("NoSuchBucket")).then_some(MetadataErrorKind::Other)
}

/// RenameObject's own errors: a missing source, a failed precondition, a bucket without
/// RenameObject, and invalid requests, such as a destination key that is too long.
fn rename_object_error(status: Option<u16>, code: Option<&str>) -> Option<MetadataErrorKind> {
    match (status?, code) {
        (404, _) => Some(MetadataErrorKind::NotFound),
        (412, _) => Some(MetadataErrorKind::PreconditionFailed),
        (501, _) => Some(MetadataErrorKind::NotImplemented),
        // S3 answers `KeyTooLongError` for a destination key over 1024 bytes. `KeyTooLong` is also accepted.
        (400, Some("KeyTooLongError" | "KeyTooLong")) => Some(MetadataErrorKind::KeyTooLong),
        (400, Some(_)) => Some(MetadataErrorKind::Other),
        _ => None,
    }
}

fn invalid(operation: &'static str, reason: impl Into<String>) -> MetadataError {
    MetadataError::new(
        MetadataErrorKind::Other,
        SdkMetadataError::InvalidResponse {
            operation,
            reason: reason.into(),
        },
    )
}

fn missing(operation: &'static str, field: &str) -> MetadataError {
    invalid(operation, format!("no {field}"))
}

fn offset_date_time(operation: &'static str, date_time: DateTime) -> Result<OffsetDateTime, MetadataError> {
    OffsetDateTime::from_unix_timestamp_nanos(date_time.as_nanos())
        .map_err(|_| invalid(operation, format!("date {date_time}")))
}

fn system_time(operation: &'static str, date_time: DateTime) -> Result<SystemTime, MetadataError> {
    SystemTime::try_from(date_time).map_err(|_| invalid(operation, format!("date {date_time}")))
}

fn listed_object(object: Object) -> Result<ListedObject, MetadataError> {
    let size = object.size.ok_or_else(|| missing(LIST_OBJECTS, "Size"))?;
    let restore_status = match object.restore_status {
        None => None,
        Some(status) if status.is_restore_in_progress == Some(true) => Some(RestoreStatus::InProgress),
        Some(status) => Some(RestoreStatus::Restored {
            expiry: system_time(
                LIST_OBJECTS,
                status
                    .restore_expiry_date
                    .ok_or_else(|| missing(LIST_OBJECTS, "RestoreExpiryDate"))?,
            )?,
        }),
    };
    Ok(ListedObject {
        key: object.key.ok_or_else(|| missing(LIST_OBJECTS, "Key"))?,
        size: u64::try_from(size).map_err(|_| invalid(LIST_OBJECTS, format!("Size {size}")))?,
        last_modified: offset_date_time(
            LIST_OBJECTS,
            object
                .last_modified
                .ok_or_else(|| missing(LIST_OBJECTS, "LastModified"))?,
        )?,
        etag: object.e_tag.ok_or_else(|| missing(LIST_OBJECTS, "ETag"))?,
        storage_class: object.storage_class.map(|class| class.as_str().to_owned()),
        restore_status,
    })
}

/// `x-amz-restore` of a restore in progress, e.g. `ongoing-request="true"`.
static RESTORE_IN_PROGRESS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^ongoing-request="(?<ongoing>[^"]*)"$"#).unwrap());

/// `x-amz-restore` of a completed restore, e.g.
/// `ongoing-request="false", expiry-date="Fri, 21 Dec 2012 00:00:00 GMT"`.
static RESTORE_DONE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^ongoing-request="[^"]*",\s*expiry-date="(?<expiry>[^"]*)"$"#).unwrap());

/// The restore status in an `x-amz-restore` header, or `None` if the header is invalid.
fn parse_restore_header(header: &str) -> Option<RestoreStatus> {
    if let Some(caps) = RESTORE_IN_PROGRESS_RE.captures(header) {
        // A completed restore always has an expiry date.
        return bool::from_str(&caps["ongoing"])
            .ok()
            .filter(|ongoing| *ongoing)
            .map(|_| RestoreStatus::InProgress);
    }
    let caps = RESTORE_DONE_RE.captures(header)?;
    let expiry = OffsetDateTime::parse(&caps["expiry"], &Rfc2822).ok()?;
    Some(RestoreStatus::Restored { expiry: expiry.into() })
}

#[cfg(test)]
mod tests {
    //! The requests [SdkMetadataClient] sends and how it reads their responses, with a local HTTP
    //! server standing in for S3. As in the superblock, the client's futures are polled outside the
    //! Tokio runtime its requests run on.

    use std::sync::mpsc;
    use std::time::Duration;

    use aws_sdk_s3::config::http::HttpRequest;
    use aws_sdk_s3::config::{Credentials, HttpClient, IntoShared, RuntimeComponents, SharedCredentialsProvider};
    use aws_smithy_runtime_api::client::http::{
        HttpConnector, HttpConnectorFuture, HttpConnectorSettings, SharedHttpConnector,
    };
    use futures::FutureExt as _;
    use futures::executor::block_on;
    use mountpoint_s3_client::config::{Allocator, EndpointConfig, Uri};
    use test_case::test_case;
    use time::macros::datetime;
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::logging::testing::LockedWriter;
    use crate::s3::sdk_client::{SdkClientAuth, SdkClientConfig, build_sdk_client};

    const BUCKET: &str = "amzn-s3-demo-bucket";
    const BUCKET_OWNER: &str = "111122223333";
    const REQUEST_ID: &str = "4442587FB7D0A2F9";
    const EXTENDED_REQUEST_ID: &str = "vlR7PnpV2Ce81l0PRw6jlUpck7Jo5ZsQjryTjKlc5aLWGVHPZLj5NeC6qMa0emYBDXOo6QBU0Wo=";

    /// A local HTTP server, and the runtime the client's requests run on.
    struct Fixture {
        server: MockServer,
        runtime: tokio::runtime::Runtime,
    }

    impl Fixture {
        fn new() -> Self {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(1)
                .enable_all()
                .build()
                .unwrap();
            let server = runtime.block_on(MockServer::start());
            Self { server, runtime }
        }

        fn respond(&self, mock: Mock) {
            self.runtime.block_on(mock.mount(&self.server));
        }

        fn sdk_client(&self) -> aws_sdk_s3::Client {
            let uri = Uri::new_from_str(&Allocator::default(), self.server.uri()).unwrap();
            let endpoint_config = EndpointConfig::new("us-east-1").endpoint(uri);
            let credentials = Credentials::new("AKIAIOSFODNN7EXAMPLE", "secret", None, None, "test");
            let auth = SdkClientAuth::Provider(SharedCredentialsProvider::new(credentials));
            build_sdk_client(&SdkClientConfig::new(endpoint_config, auth)).unwrap()
        }

        /// A client that sends requester-pays and expected-bucket-owner settings.
        fn client(&self) -> SdkMetadataClient {
            SdkMetadataClient::new(self.sdk_client(), self.runtime.handle().clone())
                .request_payer("requester")
                .bucket_owner(BUCKET_OWNER)
        }

        /// The only request the server received.
        fn request(&self) -> wiremock::Request {
            let mut requests = self.runtime.block_on(self.server.received_requests()).unwrap();
            assert_eq!(requests.len(), 1, "expected one request: {requests:?}");
            requests.remove(0)
        }
    }

    fn header<'a>(request: &'a wiremock::Request, name: &str) -> Option<&'a str> {
        request.headers.get(name).map(|value| value.to_str().unwrap())
    }

    fn query(request: &wiremock::Request) -> Vec<(String, String)> {
        let mut query: Vec<_> = request.url.query_pairs().map(|(k, v)| (k.into(), v.into())).collect();
        query.sort();
        query
    }

    fn error_body(code: &str) -> String {
        format!("<Error><Code>{code}</Code><Message>{code} message</Message></Error>")
    }

    /// With a limit of 2, a request is sent only once another one ends. A dropped request gives its
    /// permit back, whether it was sent or still waiting.
    #[test]
    fn test_max_requests_in_flight() {
        let fixture = Fixture::new();
        let (received, received_rx) = mpsc::sync_channel(10);
        let (dropped, _dropped_rx) = mpsc::sync_channel(10);
        let http_client = UnresponsiveHttpClient { received, dropped };
        let sdk_client = fixture.sdk_client();
        let sdk_client =
            aws_sdk_s3::Client::from_conf(sdk_client.config().to_builder().http_client(http_client).build());
        let client = SdkMetadataClient::new(sdk_client, fixture.runtime.handle().clone())
            .max_requests_in_flight(NonZeroUsize::new(2).unwrap());
        let assert_sent = || {
            received_rx
                .recv_timeout(Duration::from_secs(10))
                .expect("a request should be sent");
        };
        let assert_none_sent = || assert_eq!(received_rx.try_recv(), Err(mpsc::TryRecvError::Empty));

        let mut first = client.head_object(BUCKET, "key1");
        let mut second = client.head_object(BUCKET, "key2");
        let mut third = client.head_object(BUCKET, "key3");
        for request in [&mut first, &mut second, &mut third] {
            assert!(request.now_or_never().is_none());
        }
        assert_sent();
        assert_sent();
        assert_none_sent();

        // A request in flight gives its permit back when it is dropped.
        drop(first);
        assert!((&mut third).now_or_never().is_none());
        assert_sent();

        // A waiting request gives back the permit it was handed when it is dropped.
        let mut fourth = client.head_object(BUCKET, "key4");
        assert!((&mut fourth).now_or_never().is_none());
        assert_none_sent();
        drop(second);
        drop(fourth);
        let mut fifth = client.head_object(BUCKET, "key5");
        assert!((&mut fifth).now_or_never().is_none());
        assert_sent();
        assert_none_sent();
    }

    #[test]
    fn test_max_requests_in_flight_across_retries() {
        let fixture = Fixture::new();
        fixture.respond(
            Mock::given(method("HEAD"))
                .and(path(format!("/{BUCKET}/key0")))
                .respond_with(ResponseTemplate::new(503))
                .up_to_n_times(1),
        );
        fixture.respond(
            Mock::given(method("HEAD")).respond_with(
                ResponseTemplate::new(200)
                    .insert_header("content-length", "5")
                    .insert_header("last-modified", "Fri, 21 Dec 2012 00:00:00 GMT")
                    .insert_header("etag", "\"etag\""),
            ),
        );
        let client = fixture.client().max_requests_in_flight(NonZeroUsize::new(1).unwrap());

        let heads = block_on(futures::future::join(
            client.head_object(BUCKET, "key0"),
            client.head_object(BUCKET, "key1"),
        ));
        assert!(heads.0.is_ok() && heads.1.is_ok(), "{heads:?}");
        // The second request waits while the first one backs off and is retried.
        let requests = fixture.runtime.block_on(fixture.server.received_requests()).unwrap();
        let paths: Vec<_> = requests.iter().map(|request| request.url.path()).collect();
        assert_eq!(
            paths,
            [
                format!("/{BUCKET}/key0"),
                format!("/{BUCKET}/key0"),
                format!("/{BUCKET}/key1")
            ]
        );
    }

    #[test]
    fn test_head_object() {
        let fixture = Fixture::new();
        fixture.respond(
            Mock::given(method("HEAD"))
                .and(path(format!("/{BUCKET}/dir/key")))
                .respond_with(
                    ResponseTemplate::new(200)
                        .insert_header("content-length", "5")
                        .insert_header("last-modified", "Fri, 21 Dec 2012 00:00:00 GMT")
                        .insert_header("etag", "\"etag\"")
                        .insert_header("x-amz-storage-class", "GLACIER")
                        .insert_header(
                            "x-amz-restore",
                            r#"ongoing-request="false", expiry-date="Sat, 22 Dec 2012 00:00:00 GMT""#,
                        ),
                ),
        );

        let head = block_on(fixture.client().head_object(BUCKET, "dir/key")).unwrap();
        assert_eq!(head.size, 5);
        assert_eq!(head.last_modified, datetime!(2012-12-21 00:00:00 UTC));
        assert_eq!(head.etag, "\"etag\"");
        assert_eq!(head.storage_class.as_deref(), Some("GLACIER"));
        let Some(RestoreStatus::Restored { expiry }) = head.restore_status else {
            panic!("unexpected restore status: {:?}", head.restore_status);
        };
        assert_eq!(OffsetDateTime::from(expiry), datetime!(2012-12-22 00:00:00 UTC));

        let request = fixture.request();
        assert_eq!(header(&request, "x-amz-request-payer"), Some("requester"));
        assert_eq!(header(&request, "x-amz-expected-bucket-owner"), Some(BUCKET_OWNER));
        assert_eq!(header(&request, "x-amz-checksum-mode"), None);
    }

    #[test]
    fn test_head_object_standard_storage_class() {
        let fixture = Fixture::new();
        fixture.respond(
            Mock::given(method("HEAD")).respond_with(
                ResponseTemplate::new(200)
                    .insert_header("content-length", "0")
                    .insert_header("last-modified", "Fri, 21 Dec 2012 00:00:00 GMT")
                    .insert_header("etag", "\"etag\""),
            ),
        );

        let head = block_on(fixture.client().head_object(BUCKET, "key")).unwrap();
        assert_eq!(head.size, 0);
        assert_eq!(head.storage_class, None);
        assert!(head.restore_status.is_none());
    }

    #[test]
    fn test_head_object_invalid_restore_header() {
        let fixture = Fixture::new();
        fixture.respond(
            Mock::given(method("HEAD")).respond_with(
                ResponseTemplate::new(200)
                    .insert_header("content-length", "5")
                    .insert_header("last-modified", "Fri, 21 Dec 2012 00:00:00 GMT")
                    .insert_header("etag", "\"etag\"")
                    .insert_header("x-amz-restore", r#"ongoing-request="false""#),
            ),
        );

        let error = block_on(fixture.client().head_object(BUCKET, "key")).unwrap_err();
        assert_eq!(error.kind(), &MetadataErrorKind::Other);
    }

    const LIST_RESPONSE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<ListBucketResult xmlns="http://s3.amazonaws.com/doc/2006-03-01/">
  <Name>amzn-s3-demo-bucket</Name><Prefix>dir/</Prefix><Delimiter>/</Delimiter><MaxKeys>1000</MaxKeys>
  <KeyCount>4</KeyCount><IsTruncated>true</IsTruncated><NextContinuationToken>next</NextContinuationToken>
  <Contents>
    <Key>dir/a</Key><LastModified>2012-12-21T00:00:00.123Z</LastModified><ETag>&quot;etag-a&quot;</ETag>
    <Size>5</Size><StorageClass>STANDARD</StorageClass>
  </Contents>
  <Contents>
    <Key>dir/b</Key><LastModified>2012-12-21T00:00:00.000Z</LastModified><ETag>&quot;etag-b&quot;</ETag>
    <Size>7</Size><StorageClass>GLACIER</StorageClass>
    <RestoreStatus><IsRestoreInProgress>false</IsRestoreInProgress><RestoreExpiryDate>2012-12-22T00:00:00.000Z</RestoreExpiryDate></RestoreStatus>
  </Contents>
  <Contents>
    <Key>dir/c</Key><LastModified>2012-12-21T00:00:00.000Z</LastModified><ETag>&quot;etag-c&quot;</ETag>
    <Size>0</Size><StorageClass>DEEP_ARCHIVE</StorageClass>
    <RestoreStatus><IsRestoreInProgress>true</IsRestoreInProgress></RestoreStatus>
  </Contents>
  <CommonPrefixes><Prefix>dir/sub/</Prefix></CommonPrefixes>
</ListBucketResult>"#;

    #[test]
    fn test_list_objects() {
        let fixture = Fixture::new();
        fixture.respond(
            Mock::given(method("GET"))
                .and(path(format!("/{BUCKET}/")))
                .and(query_param("list-type", "2"))
                .respond_with(ResponseTemplate::new(200).set_body_string(LIST_RESPONSE)),
        );

        let page = block_on(
            fixture
                .client()
                .list_objects(BUCKET, Some("token".to_owned()), "/", 1000, "dir/"),
        )
        .unwrap();
        assert_eq!(page.common_prefixes, ["dir/sub/"]);
        assert_eq!(page.next_continuation_token.as_deref(), Some("next"));
        let [a, b, c] = &page.objects[..] else {
            panic!("unexpected objects: {:?}", page.objects);
        };
        assert_eq!(
            (a.key.as_str(), a.size, a.etag.as_str(), a.storage_class.as_deref()),
            ("dir/a", 5, "\"etag-a\"", Some("STANDARD"))
        );
        assert_eq!(a.last_modified, datetime!(2012-12-21 00:00:00.123 UTC));
        assert!(a.restore_status.is_none());
        let Some(RestoreStatus::Restored { expiry }) = b.restore_status else {
            panic!("unexpected restore status: {:?}", b.restore_status);
        };
        assert_eq!(OffsetDateTime::from(expiry), datetime!(2012-12-22 00:00:00 UTC));
        assert!(matches!(c.restore_status, Some(RestoreStatus::InProgress)));

        let request = fixture.request();
        let expected_query = [
            ("continuation-token", "token"),
            ("delimiter", "/"),
            ("list-type", "2"),
            ("max-keys", "1000"),
            ("prefix", "dir/"),
        ]
        .map(|(k, v)| (k.to_owned(), v.to_owned()));
        assert_eq!(query(&request), expected_query);
        assert_eq!(
            header(&request, "x-amz-optional-object-attributes"),
            Some("RestoreStatus")
        );
        assert_eq!(header(&request, "x-amz-request-payer"), Some("requester"));
        assert_eq!(header(&request, "x-amz-expected-bucket-owner"), Some(BUCKET_OWNER));
    }

    #[test]
    fn test_delete_object() {
        let fixture = Fixture::new();
        fixture.respond(
            Mock::given(method("DELETE"))
                .and(path(format!("/{BUCKET}/dir/key")))
                .respond_with(ResponseTemplate::new(204)),
        );

        block_on(fixture.client().delete_object(BUCKET, "dir/key")).unwrap();

        let request = fixture.request();
        assert_eq!(header(&request, "x-amz-request-payer"), Some("requester"));
        assert_eq!(header(&request, "x-amz-expected-bucket-owner"), Some(BUCKET_OWNER));
    }

    #[test_case(true; "overwrite")]
    #[test_case(false; "no overwrite")]
    fn test_rename_object(overwrite: bool) {
        let fixture = Fixture::new();
        fixture.respond(
            Mock::given(method("PUT"))
                .and(path(format!("/{BUCKET}/dir/dst")))
                .and(query_param("renameObject", ""))
                .respond_with(ResponseTemplate::new(200)),
        );

        let src_key = "dir/a b+c%41é\t ";
        block_on(fixture.client().rename_object(BUCKET, src_key, "dir/dst", overwrite)).unwrap();

        let request = fixture.request();
        assert_eq!(
            header(&request, "x-amz-rename-source"),
            Some("dir/a%20b%2Bc%2541%C3%A9%09%20")
        );
        let expected_if_none_match = (!overwrite).then_some("*");
        assert_eq!(header(&request, "if-none-match"), expected_if_none_match);
        assert!(header(&request, "x-amz-client-token").is_some_and(|token| !token.is_empty()));
        assert_eq!(header(&request, "x-amz-expected-bucket-owner"), Some(BUCKET_OWNER));
        assert_eq!(header(&request, "x-amz-request-payer"), None);
    }

    #[test_case(true, None; "truncated without token")]
    #[test_case(false, Some("next"); "not truncated with token")]
    fn test_list_objects_truncation_mismatch(truncated: bool, token: Option<&str>) {
        let fixture = Fixture::new();
        let token = token
            .map(|t| format!("<NextContinuationToken>{t}</NextContinuationToken>"))
            .unwrap_or_default();
        let body = format!(
            "<ListBucketResult><Name>{BUCKET}</Name><IsTruncated>{truncated}</IsTruncated>{token}</ListBucketResult>"
        );
        fixture.respond(Mock::given(method("GET")).respond_with(ResponseTemplate::new(200).set_body_string(body)));

        let error = block_on(fixture.client().list_objects(BUCKET, None, "/", 1000, "")).unwrap_err();
        assert_eq!(error.kind(), &MetadataErrorKind::Other);
    }

    /// The superblock's operations, to send each one to a server that answers with an error.
    #[derive(Debug, Clone, Copy)]
    enum Operation {
        Head,
        List,
        Delete,
        Rename,
    }

    /// The error metadata a failed request reports, besides the response's request ids.
    #[derive(Debug, Clone, Copy)]
    enum ExpectedMeta {
        /// None: the response is one of the operation's own errors.
        None,
        /// The response's status, and the code and message of its error body, if any.
        Response,
        /// Throttling: the `SlowDown` code and message.
        SlowDown,
    }

    #[test_case(Operation::Head, 404, None, MetadataErrorKind::NotFound, ExpectedMeta::None; "head not found")]
    #[test_case(Operation::Head, 403, None, MetadataErrorKind::Other, ExpectedMeta::Response; "head forbidden")]
    #[test_case(Operation::Head, 503, None, MetadataErrorKind::Other, ExpectedMeta::SlowDown; "head throttled")]
    #[test_case(Operation::List, 404, Some("NoSuchBucket"), MetadataErrorKind::Other, ExpectedMeta::None; "list no such bucket")]
    #[test_case(Operation::List, 403, Some("AccessDenied"), MetadataErrorKind::Other, ExpectedMeta::Response; "list access denied")]
    #[test_case(Operation::List, 503, Some("SlowDown"), MetadataErrorKind::Other, ExpectedMeta::SlowDown; "list throttled")]
    #[test_case(Operation::Delete, 404, Some("NoSuchBucket"), MetadataErrorKind::Other, ExpectedMeta::None; "delete no such bucket")]
    #[test_case(Operation::Delete, 403, Some("AccessDenied"), MetadataErrorKind::Other, ExpectedMeta::Response; "delete access denied")]
    #[test_case(Operation::Rename, 404, Some("NoSuchKey"), MetadataErrorKind::NotFound, ExpectedMeta::None; "rename no such key")]
    #[test_case(Operation::Rename, 412, Some("PreconditionFailed"), MetadataErrorKind::PreconditionFailed, ExpectedMeta::None; "rename precondition failed")]
    #[test_case(Operation::Rename, 501, Some("NotImplemented"), MetadataErrorKind::NotImplemented, ExpectedMeta::None; "rename not implemented")]
    #[test_case(Operation::Rename, 400, Some("KeyTooLongError"), MetadataErrorKind::KeyTooLong, ExpectedMeta::None; "rename key too long, KeyTooLongError")]
    #[test_case(Operation::Rename, 400, Some("KeyTooLong"), MetadataErrorKind::KeyTooLong, ExpectedMeta::None; "rename key too long, KeyTooLong")]
    #[test_case(Operation::Rename, 400, Some("InvalidRequest"), MetadataErrorKind::Other, ExpectedMeta::None; "rename invalid request")]
    #[test_case(Operation::Rename, 403, Some("AccessDenied"), MetadataErrorKind::Other, ExpectedMeta::Response; "rename access denied")]
    fn test_errors(
        operation: Operation,
        status: u16,
        code: Option<&str>,
        expected_kind: MetadataErrorKind,
        expected_meta: ExpectedMeta,
    ) {
        let fixture = Fixture::new();
        let response = ResponseTemplate::new(status)
            .insert_header("x-amz-request-id", REQUEST_ID)
            .insert_header("x-amz-id-2", EXTENDED_REQUEST_ID);
        let response = match code {
            Some(code) => response.set_body_string(error_body(code)),
            None => response,
        };
        fixture.respond(Mock::given(wiremock::matchers::any()).respond_with(response));

        let client = fixture.client();
        let error = block_on(async {
            match operation {
                Operation::Head => client.head_object(BUCKET, "key").await.map(|_| ()),
                Operation::List => client.list_objects(BUCKET, None, "/", 1000, "").await.map(|_| ()),
                Operation::Delete => client.delete_object(BUCKET, "key").await,
                Operation::Rename => client.rename_object(BUCKET, "src", "dst", false).await,
            }
        })
        .unwrap_err();

        assert_eq!(error.kind(), &expected_kind);
        let request_ids = ErrorMeta {
            request_id: Some(REQUEST_ID.to_owned()),
            extended_request_id: Some(EXTENDED_REQUEST_ID.to_owned()),
            ..Default::default()
        };
        let expected_meta = match expected_meta {
            ExpectedMeta::None => request_ids,
            ExpectedMeta::Response => ErrorMeta {
                http_status: Some(status.into()),
                error_code: code.map(str::to_owned),
                error_message: code.map(|code| format!("{code} message")),
                ..request_ids
            },
            ExpectedMeta::SlowDown => ErrorMeta {
                http_status: Some(503),
                error_code: Some("SlowDown".to_owned()),
                error_message: Some("Please reduce your request rate.".to_owned()),
                ..request_ids
            },
        };
        assert_eq!(error.error_meta(), expected_meta);
    }

    /// A bucket owner that isn't a valid header value fails each request before it is sent.
    #[test]
    fn test_invalid_bucket_owner() {
        let fixture = Fixture::new();
        fixture.respond(Mock::given(wiremock::matchers::any()).respond_with(ResponseTemplate::new(200)));
        let client =
            SdkMetadataClient::new(fixture.sdk_client(), fixture.runtime.handle().clone()).bucket_owner("1111\n");

        let head = block_on(client.head_object(BUCKET, "key")).unwrap_err();
        assert_eq!(head.kind(), &MetadataErrorKind::Other);
        let rename = block_on(client.rename_object(BUCKET, "src", "dst", true)).unwrap_err();
        assert_eq!(rename.kind(), &MetadataErrorKind::Other);
        assert!(
            fixture
                .runtime
                .block_on(fixture.server.received_requests())
                .unwrap()
                .is_empty()
        );
    }

    /// An HTTP client that never answers. It reports each request it receives, and when the request
    /// is dropped.
    #[derive(Debug, Clone)]
    struct UnresponsiveHttpClient {
        received: mpsc::SyncSender<()>,
        dropped: mpsc::SyncSender<()>,
    }

    /// Reports when the request holding it is dropped.
    struct DropReporter(mpsc::SyncSender<()>);

    impl Drop for DropReporter {
        fn drop(&mut self) {
            let _ = self.0.send(());
        }
    }

    impl HttpConnector for UnresponsiveHttpClient {
        fn call(&self, _request: HttpRequest) -> HttpConnectorFuture {
            let reporter = DropReporter(self.dropped.clone());
            self.received.send(()).unwrap();
            HttpConnectorFuture::new(async move {
                let _reporter = reporter;
                std::future::pending().await
            })
        }
    }

    impl HttpClient for UnresponsiveHttpClient {
        fn http_connector(
            &self,
            _settings: &HttpConnectorSettings,
            _components: &RuntimeComponents,
        ) -> SharedHttpConnector {
            self.clone().into_shared()
        }
    }

    /// Dropping a future that was polled drops its inner future inside the runtime, as code that
    /// spawns a task when it is dropped needs.
    #[test]
    fn test_dropping_in_runtime_enters_the_runtime() {
        struct SpawnOnDrop;

        impl Drop for SpawnOnDrop {
            fn drop(&mut self) {
                tokio::spawn(async {});
            }
        }

        let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
        let mut future = InRuntime {
            tokio_handle: runtime.handle().clone(),
            future: Some(Box::pin(async {
                let _spawn_on_drop = SpawnOnDrop;
                std::future::pending::<()>().await
            })),
        };
        assert!((&mut future).now_or_never().is_none());
        drop(future);
    }

    #[test]
    fn test_dropping_a_request_cancels_it() {
        let fixture = Fixture::new();
        let (received, received_rx) = mpsc::sync_channel(1);
        let (dropped, dropped_rx) = mpsc::sync_channel(1);
        let http_client = UnresponsiveHttpClient { received, dropped };
        let sdk_client = fixture.sdk_client();
        let sdk_client =
            aws_sdk_s3::Client::from_conf(sdk_client.config().to_builder().http_client(http_client).build());
        let client = SdkMetadataClient::new(sdk_client, fixture.runtime.handle().clone());

        let mut request = client.head_object(BUCKET, "key");
        assert!((&mut request).now_or_never().is_none());
        received_rx
            .recv_timeout(Duration::from_secs(10))
            .expect("the request should be sent");
        assert_eq!(dropped_rx.try_recv(), Err(mpsc::TryRecvError::Empty));

        drop(request);
        dropped_rx
            .recv_timeout(Duration::from_secs(10))
            .expect("dropping the future should cancel the request");
    }

    /// Run `f` with a subscriber that records the S3 request logs on this thread, where the tests
    /// poll the client's futures. Return the result of `f` and the events, one per line, without
    /// timestamps.
    fn with_logs<T>(f: impl FnOnce() -> T) -> (T, Vec<String>) {
        use tracing_subscriber::layer::SubscriberExt as _;

        let writer = LockedWriter::default();
        let layer = tracing_subscriber::fmt::layer()
            .with_ansi(false)
            .without_time()
            .with_writer({
                let writer = writer.clone();
                move || writer.clone()
            });
        let subscriber = tracing_subscriber::registry()
            .with(tracing_subscriber::EnvFilter::new(
                "off,mountpoint_s3_fs::s3::request=debug",
            ))
            .with(layer);
        let result = tracing::subscriber::with_default(subscriber, f);
        (result, writer.get_string().lines().map(str::to_owned).collect())
    }

    /// Assert that `logs` are the `expected` lines of one request, each given as its level, its
    /// message and the fields that follow the request's fields `request`. The fields are regular
    /// expressions. Every line has the same request number.
    fn assert_logs(logs: &[String], request: &str, expected: &[(&str, &str, &str)]) {
        assert_eq!(logs.len(), expected.len(), "unexpected logs: {logs:#?}");
        let mut ids = Vec::new();
        for (line, (level, message, fields)) in logs.iter().zip(expected) {
            let pattern = format!(r"^ *{level} mountpoint_s3_fs::s3::request: {message} id=(\d+) {request}{fields}$");
            let captures = Regex::new(&pattern)
                .unwrap()
                .captures(line)
                .unwrap_or_else(|| panic!("{line:?} doesn't match {pattern:?}"));
            ids.push(captures[1].to_owned());
        }
        ids.dedup();
        assert_eq!(ids.len(), 1, "the lines should have one request number: {logs:#?}");
    }

    /// The fields of each operation's requests, after the request number, as a regular expression.
    fn request_fields(operation: Operation) -> String {
        match operation {
            Operation::Head => format!(r#"operation=HeadObject bucket="{BUCKET}" key="key""#),
            Operation::List => format!(
                r#"operation=ListObjectsV2 bucket="{BUCKET}" prefix="" delimiter="/" max_keys=1000 continued=false"#
            ),
            Operation::Delete => format!(r#"operation=DeleteObject bucket="{BUCKET}" key="key""#),
            Operation::Rename => format!(r#"operation=RenameObject bucket="{BUCKET}" key="dst" src_key="s rc""#),
        }
    }

    #[test]
    fn test_request_logs() {
        let fixture = Fixture::new();
        fixture.respond(
            Mock::given(method("HEAD")).respond_with(
                ResponseTemplate::new(200)
                    .insert_header("content-length", "5")
                    .insert_header("last-modified", "Fri, 21 Dec 2012 00:00:00 GMT")
                    .insert_header("etag", "\"etag\"")
                    .insert_header("x-amz-request-id", REQUEST_ID)
                    .insert_header("x-amz-id-2", EXTENDED_REQUEST_ID),
            ),
        );

        let (head, logs) = with_logs(|| block_on(fixture.client().head_object(BUCKET, "key")));
        head.unwrap();
        let finished = format!(
            r" attempts=1 duration=\S+ http_status=200 request_id={REQUEST_ID} extended_request_id={}",
            regex::escape(EXTENDED_REQUEST_ID),
        );
        assert_logs(
            &logs,
            &request_fields(Operation::Head),
            &[
                ("DEBUG", "new request", ""),
                ("DEBUG", "S3 request finished", &finished),
            ],
        );
    }

    /// A failed request is logged at WARN (DEBUG for HTTP 404) with its HTTP status, S3 error code,
    /// request ids and error. HeadObject responses have no body: the SDK reports the error code
    /// `NotFound` for HTTP 404 and no error code for other statuses.
    #[test_case(Operation::Head, 403, None, None, "WARN"; "head forbidden")]
    #[test_case(Operation::Head, 404, None, Some("NotFound"), "DEBUG"; "head not found")]
    #[test_case(Operation::List, 403, Some("AccessDenied"), Some("AccessDenied"), "WARN"; "list access denied")]
    #[test_case(Operation::Delete, 403, Some("AccessDenied"), Some("AccessDenied"), "WARN"; "delete access denied")]
    #[test_case(Operation::Rename, 412, Some("PreconditionFailed"), Some("PreconditionFailed"), "WARN"; "rename precondition failed")]
    fn test_failed_request_logs(
        operation: Operation,
        status: u16,
        code: Option<&str>,
        logged_code: Option<&str>,
        level: &str,
    ) {
        let fixture = Fixture::new();
        let response = ResponseTemplate::new(status)
            .insert_header("x-amz-request-id", REQUEST_ID)
            .insert_header("x-amz-id-2", EXTENDED_REQUEST_ID);
        let response = match code {
            Some(code) => response.set_body_string(error_body(code)),
            None => response,
        };
        fixture.respond(Mock::given(wiremock::matchers::any()).respond_with(response));

        let client = fixture.client();
        let (result, logs) = with_logs(|| {
            block_on(async {
                match operation {
                    Operation::Head => client.head_object(BUCKET, "key").await.map(|_| ()),
                    Operation::List => client.list_objects(BUCKET, None, "/", 1000, "").await.map(|_| ()),
                    Operation::Delete => client.delete_object(BUCKET, "key").await,
                    Operation::Rename => client.rename_object(BUCKET, "s rc", "dst", false).await,
                }
            })
        });
        result.unwrap_err();
        let error_code = logged_code
            .map(|code| format!(" error_code={code}"))
            .unwrap_or_default();
        let error = match (logged_code, code) {
            (Some(_), Some(code)) if !matches!(operation, Operation::Head) => format!(" error={code} message"),
            (Some(_), _) => String::new(),
            (None, _) => " error=.+".to_owned(),
        };
        let failed = format!(
            r" attempts=1 duration=\S+ http_status={status}{error_code} request_id={REQUEST_ID} extended_request_id={}{error}",
            regex::escape(EXTENDED_REQUEST_ID),
        );
        assert_logs(
            &logs,
            &request_fields(operation),
            &[("DEBUG", "new request", ""), (level, "S3 request failed", &failed)],
        );
    }

    /// An attempt that fails and is retried is logged when the retry starts.
    #[test]
    fn test_retried_request_logs() {
        let fixture = Fixture::new();
        fixture.respond(
            Mock::given(method("GET"))
                .respond_with(
                    ResponseTemplate::new(503)
                        .insert_header("x-amz-request-id", REQUEST_ID)
                        .insert_header("x-amz-id-2", EXTENDED_REQUEST_ID)
                        .set_body_string(error_body("SlowDown")),
                )
                .up_to_n_times(1)
                .with_priority(1),
        );
        fixture.respond(
            Mock::given(method("GET")).respond_with(ResponseTemplate::new(200).set_body_string(format!(
                "<ListBucketResult><Name>{BUCKET}</Name><IsTruncated>false</IsTruncated></ListBucketResult>"
            ))),
        );

        let client = fixture.client();
        let (list, logs) = with_logs(|| block_on(client.list_objects(BUCKET, None, "/", 1000, "")));
        list.unwrap();
        let attempt_failed = format!(
            r" attempt=1 duration=\S+ http_status=503 error_code=SlowDown request_id={REQUEST_ID} extended_request_id={} error=SlowDown message",
            regex::escape(EXTENDED_REQUEST_ID),
        );
        assert_logs(
            &logs,
            &request_fields(Operation::List),
            &[
                ("DEBUG", "new request", ""),
                ("DEBUG", "S3 request attempt failed", &attempt_failed),
                (
                    "DEBUG",
                    "S3 request finished",
                    r" attempts=2 duration=\S+ http_status=200",
                ),
            ],
        );
    }

    #[test]
    fn test_canceled_request_logs() {
        let fixture = Fixture::new();
        let (received, received_rx) = mpsc::sync_channel(1);
        let (dropped, _dropped_rx) = mpsc::sync_channel(1);
        let http_client = UnresponsiveHttpClient { received, dropped };
        let sdk_client = fixture.sdk_client();
        let sdk_client =
            aws_sdk_s3::Client::from_conf(sdk_client.config().to_builder().http_client(http_client).build());
        let client = SdkMetadataClient::new(sdk_client, fixture.runtime.handle().clone());

        let ((), logs) = with_logs(|| {
            let mut request = client.head_object(BUCKET, "key");
            assert!((&mut request).now_or_never().is_none());
            received_rx
                .recv_timeout(Duration::from_secs(10))
                .expect("the request should be sent");
            drop(request);
        });
        assert_logs(
            &logs,
            &request_fields(Operation::Head),
            &[
                ("DEBUG", "new request", ""),
                ("DEBUG", "S3 request canceled", r" attempts=1 duration=\S+"),
            ],
        );
    }

    #[test_case(r#"ongoing-request="false", expiry-date="Fri, 21 Dec 2012 00:00:00 GMT""#; "from documentation")]
    #[test_case(r#"ongoing-request="false",expiry-date="Fri, 21 Dec 2012 00:00:00 GMT""#; "no whitespace")]
    #[test_case("ongoing-request=\"false\",   \t   \t  expiry-date=\"Fri, 21 Dec 2012 00:00:00 GMT\""; "lots of whitespaces")]
    fn test_parse_restore_header_done(header: &str) {
        let Some(RestoreStatus::Restored { expiry }) = parse_restore_header(header) else {
            panic!("unexpected restore status");
        };
        assert_eq!(OffsetDateTime::from(expiry), datetime!(2012-12-21 00:00:00 UTC));
    }

    #[test]
    fn test_parse_restore_header_in_progress() {
        assert!(matches!(
            parse_restore_header(r#"ongoing-request="true""#),
            Some(RestoreStatus::InProgress)
        ));
    }

    #[test_case(r#"ongoing-request="false", expiry-date="not a date""#; "not a date")]
    #[test_case(r#"ongoing-request="false""#; "done without expiry")]
    #[test_case(r#"ongoing-request="maybe""#; "not a boolean")]
    #[test_case(""; "empty")]
    fn test_parse_restore_header_invalid(header: &str) {
        assert!(parse_restore_header(header).is_none());
    }
}
