//! Mountpoint's S3 request logs for the requests of the SDK client.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use aws_sdk_s3::config::interceptors::{
    BeforeSerializationInterceptorContextRef, BeforeTransmitInterceptorContextRef, FinalizerInterceptorContextRef,
};
use aws_sdk_s3::config::{ConfigBag, Intercept, RuntimeComponents};
use aws_sdk_s3::error::{BoxError, ErrorMetadata};
use aws_sdk_s3::operation::delete_object::{DeleteObjectError, DeleteObjectInput};
use aws_sdk_s3::operation::head_object::{HeadObjectError, HeadObjectInput};
use aws_sdk_s3::operation::list_objects_v2::{ListObjectsV2Error, ListObjectsV2Input};
use aws_sdk_s3::operation::rename_object::{RenameObjectError, RenameObjectInput};
use aws_smithy_runtime_api::client::interceptors::context::{Error as OperationError, Input};
use aws_smithy_runtime_api::client::orchestrator::Metadata;
use aws_smithy_types::config_bag::{Storable, StoreReplace};
use percent_encoding::percent_decode_str;
use tracing::Level;

use crate::s3::REQUEST_LOG_TARGET;

/// Log an event for `$request` at `$level` under [REQUEST_LOG_TARGET], with the request's number,
/// operation and parameters, followed by `$fields`. The parameters that the request doesn't have
/// are left out.
macro_rules! log_request {
    ($level:expr, $request:expr, $message:literal $(, $($fields:tt)*)?) => {{
        let request: &Request = $request;
        let params = &request.params;
        tracing::event!(
            target: REQUEST_LOG_TARGET,
            $level,
            id = request.id,
            operation = %request.operation,
            bucket = params.bucket.as_deref(),
            key = params.key.as_deref(),
            src_key = params.src_key.as_deref(),
            prefix = params.prefix.as_deref(),
            delimiter = params.delimiter.as_deref(),
            max_keys = params.max_keys,
            continued = params.continued,
            $($($fields)*,)?
            $message
        )
    }};
}

/// Log `$outcome`, the outcome of an attempt or of `$request`, with `$count` (the attempt's number
/// or the number of attempts) and `$duration`, as in [log_request].
macro_rules! log_outcome {
    ($level:expr, $request:expr, $message:literal, $count:ident = $value:expr, $duration:expr, $outcome:expr) => {{
        let outcome: &Outcome = $outcome;
        log_request!(
            $level,
            $request,
            $message,
            $count = $value,
            duration = ?$duration,
            http_status = outcome.http_status,
            error_code = outcome.error_code.as_deref().map(tracing::field::display),
            request_id = outcome.request_id.as_deref().map(tracing::field::display),
            extended_request_id = outcome.extended_request_id.as_deref().map(tracing::field::display),
            error = outcome.error.as_deref().map(tracing::field::display)
        )
    }};
}

/// Logs the client's requests under [REQUEST_LOG_TARGET], with these lines for each request:
///
/// * `new request` (DEBUG) when it starts;
/// * `S3 request attempt failed` (DEBUG) for each attempt that fails and is retried, when the retry
///   starts;
/// * `S3 request finished` (DEBUG) or `S3 request failed` (WARN, DEBUG for HTTP 404) when it ends;
/// * `S3 request canceled` (DEBUG) instead, if it is dropped during an attempt or during the delay
///   before a retry.
///
/// Each line has a request number (`id`) that is unique in the process. It also has the operation's
/// name (`operation`, such as `HeadObject`) and the request's parameters: the bucket, the key, the
/// source key of a RenameObject request (`src_key`) and the `prefix`, `delimiter`, `max_keys` and
/// `continued` (whether the request has a continuation token) of a ListObjectsV2 request. Every line
/// but `new request` also has the duration of the request or of the attempt, with the number of
/// attempts (`attempts`) or the attempt's number (`attempt`). The lines of a failed attempt, a
/// finished request or a failed request also have the HTTP status, S3 error code, request id,
/// extended request id and error of the attempt or of the request's last attempt, where it has them.
///
/// Only HeadObject, ListObjectsV2, DeleteObject and RenameObject requests have their parameters
/// logged. A request that fails before it is serialized, such as one without a bucket, isn't
/// logged. Neither are the `CreateSession` requests for S3 Express One Zone sessions: the SDK's
/// session provider sends them without the client's interceptors.
#[derive(Debug)]
pub(super) struct LoggingInterceptor;

impl Intercept for LoggingInterceptor {
    fn name(&self) -> &'static str {
        "LoggingInterceptor"
    }

    // The operation's name (`Metadata`) is in the config bag from this hook on. The client's
    // interceptors run `read_before_execution` before the operation's configuration is applied.
    fn read_before_serialization(
        &self,
        context: &BeforeSerializationInterceptorContextRef<'_>,
        _runtime_components: &RuntimeComponents,
        cfg: &mut ConfigBag,
    ) -> Result<(), BoxError> {
        let now = Instant::now();
        let request = Request {
            id: NEXT_REQUEST_ID.fetch_add(1, Ordering::Relaxed),
            operation: cfg.load::<Metadata>().map_or("Unknown", Metadata::name).to_owned(),
            params: Params::of(context.input()),
            start: now,
            attempts: 0,
            attempt_start: now,
            last_attempt: None,
            ended: false,
        };
        log_request!(Level::DEBUG, &request, "new request");
        cfg.interceptor_state().store_put(request);
        Ok(())
    }

    fn read_before_attempt(
        &self,
        _context: &BeforeTransmitInterceptorContextRef<'_>,
        _runtime_components: &RuntimeComponents,
        cfg: &mut ConfigBag,
    ) -> Result<(), BoxError> {
        if let Some(request) = cfg.get_mut_from_interceptor_state::<Request>() {
            // The SDK only starts another attempt after one that failed.
            if let Some((duration, outcome)) = request.last_attempt.take() {
                log_outcome!(
                    Level::DEBUG,
                    request,
                    "S3 request attempt failed",
                    attempt = request.attempts,
                    duration,
                    &outcome
                );
            }
            request.attempts += 1;
            request.attempt_start = Instant::now();
        }
        Ok(())
    }

    fn read_after_attempt(
        &self,
        context: &FinalizerInterceptorContextRef<'_>,
        _runtime_components: &RuntimeComponents,
        cfg: &mut ConfigBag,
    ) -> Result<(), BoxError> {
        if let Some(request) = cfg.get_mut_from_interceptor_state::<Request>() {
            request.last_attempt = Some((request.attempt_start.elapsed(), Outcome::of(context)));
        }
        Ok(())
    }

    fn read_after_execution(
        &self,
        context: &FinalizerInterceptorContextRef<'_>,
        _runtime_components: &RuntimeComponents,
        cfg: &mut ConfigBag,
    ) -> Result<(), BoxError> {
        let Some(request) = cfg.get_mut_from_interceptor_state::<Request>() else {
            return Ok(());
        };
        request.ended = true;
        let duration = request.start.elapsed();
        let outcome = Outcome::of(context);
        if !outcome.failed {
            log_outcome!(
                Level::DEBUG,
                request,
                "S3 request finished",
                attempts = request.attempts,
                duration,
                &outcome
            );
        } else if outcome.http_status == Some(404) {
            // HTTP 404 is an expected outcome, such as for the lookup of a name that doesn't exist.
            log_outcome!(
                Level::DEBUG,
                request,
                "S3 request failed",
                attempts = request.attempts,
                duration,
                &outcome
            );
        } else {
            log_outcome!(
                Level::WARN,
                request,
                "S3 request failed",
                attempts = request.attempts,
                duration,
                &outcome
            );
        }
        Ok(())
    }
}

/// The number of the next request of the clients that [build_sdk_client](super::build_sdk_client)
/// builds in the process. It ties together the lines of each request, which interleave with those
/// of concurrent requests. A short, sequential number is easier to read than the SDK's invocation id
/// (`amz-sdk-invocation-id`), a UUID that the SDK only creates after serialization, once
/// `new request` is already logged.
static NEXT_REQUEST_ID: AtomicU64 = AtomicU64::new(0);

/// A request in progress, kept in the request's config bag, which drops it with the request. If it
/// is dropped before the request ends, it logs the request as canceled.
#[derive(Debug)]
struct Request {
    id: u64,
    /// The name of the operation, such as `HeadObject`.
    operation: String,
    params: Params,
    start: Instant,
    /// The number of attempts started.
    attempts: u32,
    attempt_start: Instant,
    /// The duration and outcome of the last attempt that ended, until the next attempt starts.
    last_attempt: Option<(Duration, Outcome)>,
    /// Whether the request's end is logged.
    ended: bool,
}

impl Storable for Request {
    type Storer = StoreReplace<Self>;
}

impl Drop for Request {
    fn drop(&mut self) {
        if !self.ended {
            log_request!(
                Level::DEBUG,
                self,
                "S3 request canceled",
                attempts = self.attempts,
                duration = ?self.start.elapsed()
            );
        }
    }
}

/// The parameters of a request that its log lines show.
#[derive(Debug, Default)]
struct Params {
    bucket: Option<String>,
    key: Option<String>,
    src_key: Option<String>,
    prefix: Option<String>,
    delimiter: Option<String>,
    max_keys: Option<i32>,
    continued: Option<bool>,
}

impl Params {
    /// The parameters of `input`. Only the inputs of HeadObject, ListObjectsV2, DeleteObject and
    /// RenameObject requests have parameters.
    fn of(input: &Input) -> Self {
        let owned = |value: Option<&str>| value.map(str::to_owned);
        if let Some(input) = input.downcast_ref::<HeadObjectInput>() {
            Self {
                bucket: owned(input.bucket()),
                key: owned(input.key()),
                ..Default::default()
            }
        } else if let Some(input) = input.downcast_ref::<ListObjectsV2Input>() {
            Self {
                bucket: owned(input.bucket()),
                prefix: owned(input.prefix()),
                delimiter: owned(input.delimiter()),
                max_keys: input.max_keys(),
                continued: Some(input.continuation_token().is_some()),
                ..Default::default()
            }
        } else if let Some(input) = input.downcast_ref::<DeleteObjectInput>() {
            Self {
                bucket: owned(input.bucket()),
                key: owned(input.key()),
                ..Default::default()
            }
        } else if let Some(input) = input.downcast_ref::<RenameObjectInput>() {
            Self {
                bucket: owned(input.bucket()),
                key: owned(input.key()),
                // The rename source is the source key, percent-encoded by the metadata client.
                src_key: input
                    .rename_source()
                    .map(|source| percent_decode_str(source).decode_utf8_lossy().into_owned()),
                ..Default::default()
            }
        } else {
            Self::default()
        }
    }
}

/// The outcome of an attempt or of a request.
#[derive(Debug)]
struct Outcome {
    failed: bool,
    http_status: Option<u16>,
    error_code: Option<String>,
    request_id: Option<String>,
    extended_request_id: Option<String>,
    /// S3's error message for an error response with an S3 error code or message. For other errors,
    /// the error and its sources, separated by `: `.
    error: Option<String>,
}

impl Outcome {
    fn of(context: &FinalizerInterceptorContextRef<'_>) -> Self {
        let response = context.response();
        let header = |name: &str| {
            response
                .and_then(|response| response.headers().get(name))
                .map(str::to_owned)
        };
        let error = context.output_or_error().and_then(Result::err);
        let meta = error
            .and_then(|error| error.as_operation_error())
            .and_then(error_metadata)
            .filter(|meta| meta.code().is_some() || meta.message().is_some());
        Self {
            failed: error.is_some(),
            http_status: response.map(|response| response.status().as_u16()),
            error_code: meta.and_then(ErrorMetadata::code).map(str::to_owned),
            request_id: header("x-amz-request-id"),
            extended_request_id: header("x-amz-id-2"),
            error: match meta {
                Some(meta) => meta.message().map(str::to_owned),
                None => error.map(|error| error_chain(error)),
            },
        }
    }
}

/// The error metadata of `error`, if it is the error of a HeadObject, ListObjectsV2, DeleteObject
/// or RenameObject request.
fn error_metadata(error: &OperationError) -> Option<&ErrorMetadata> {
    if let Some(error) = error.downcast_ref::<HeadObjectError>() {
        Some(error.meta())
    } else if let Some(error) = error.downcast_ref::<ListObjectsV2Error>() {
        Some(error.meta())
    } else if let Some(error) = error.downcast_ref::<DeleteObjectError>() {
        Some(error.meta())
    } else if let Some(error) = error.downcast_ref::<RenameObjectError>() {
        Some(error.meta())
    } else {
        None
    }
}

/// `error` and its sources, separated by `: `.
fn error_chain(error: &(dyn std::error::Error + 'static)) -> String {
    let mut chain = error.to_string();
    let mut source = error.source();
    while let Some(error) = source {
        chain.push_str(": ");
        chain.push_str(&error.to_string());
        source = error.source();
    }
    chain
}
