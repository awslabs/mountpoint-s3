//! Mountpoint's S3 request metrics for the requests of the SDK client.

use std::time::Instant;

use aws_sdk_s3::config::interceptors::{
    BeforeDeserializationInterceptorContextRef, BeforeTransmitInterceptorContextRef, FinalizerInterceptorContextRef,
};
use aws_sdk_s3::config::{ConfigBag, Intercept, RuntimeComponents};
use aws_sdk_s3::error::BoxError;
use aws_smithy_runtime_api::client::orchestrator::Metadata;
use aws_smithy_types::config_bag::{Storable, StoreReplace};
use mountpoint_s3_client::metrics::{
    ATTR_HTTP_STATUS, ATTR_S3_REQUEST, S3_REQUEST_CANCELED, S3_REQUEST_COUNT, S3_REQUEST_ERRORS,
    S3_REQUEST_FIRST_BYTE_LATENCY, S3_REQUEST_TOTAL_LATENCY,
};

/// Records Mountpoint's S3 request metrics for each attempt of the client's requests:
/// [S3_REQUEST_COUNT], [S3_REQUEST_ERRORS], [S3_REQUEST_CANCELED], [S3_REQUEST_FIRST_BYTE_LATENCY]
/// and [S3_REQUEST_TOTAL_LATENCY]. Each metric is labelled ([ATTR_S3_REQUEST]) with the name of
/// the operation, such as `HeadObject`.
///
/// * The first-byte latency runs from handing the request to the HTTP client to receiving the
///   response headers. It includes opening a connection with its TLS handshake when the client has
///   no idle connection to reuse.
/// * The total latency of an attempt runs from its start, before the client resolves its
///   credentials and endpoint and signs it, to the start of the next attempt or the end of the
///   request. It includes reading and deserializing the response, except the body of a streaming
///   response. The total latency of an attempt that is retried includes the delay before the retry.
/// * An attempt whose response status isn't 2xx is an error. Its [ATTR_HTTP_STATUS] label is the
///   status.
/// * Any other attempt is canceled if the request is dropped during the attempt or during the delay
///   before a retry.
/// * An attempt that gets no response and isn't canceled, such as one that can't connect or times
///   out, is an error. Its [ATTR_HTTP_STATUS] label is `-1`.
#[derive(Debug)]
pub(super) struct MetricsInterceptor;

impl Intercept for MetricsInterceptor {
    fn name(&self) -> &'static str {
        "MetricsInterceptor"
    }

    fn read_before_attempt(
        &self,
        _context: &BeforeTransmitInterceptorContextRef<'_>,
        _runtime_components: &RuntimeComponents,
        cfg: &mut ConfigBag,
    ) -> Result<(), BoxError> {
        // On a retry, the previous attempt ends here.
        if let Some(previous) = cfg.get_mut_from_interceptor_state::<Attempt>() {
            previous.record(false);
        }
        let operation = cfg.load::<Metadata>().map_or("Unknown", Metadata::name).to_owned();
        cfg.interceptor_state().store_put(Attempt {
            operation,
            start: Instant::now(),
            transmit_start: None,
            status: None,
            recorded: false,
        });
        Ok(())
    }

    fn read_before_transmit(
        &self,
        _context: &BeforeTransmitInterceptorContextRef<'_>,
        _runtime_components: &RuntimeComponents,
        cfg: &mut ConfigBag,
    ) -> Result<(), BoxError> {
        if let Some(attempt) = cfg.get_mut_from_interceptor_state::<Attempt>() {
            attempt.transmit_start = Some(Instant::now());
        }
        Ok(())
    }

    fn read_after_transmit(
        &self,
        context: &BeforeDeserializationInterceptorContextRef<'_>,
        _runtime_components: &RuntimeComponents,
        cfg: &mut ConfigBag,
    ) -> Result<(), BoxError> {
        if let Some(attempt) = cfg.get_mut_from_interceptor_state::<Attempt>() {
            attempt.response_received(context.response().status().as_u16());
        }
        Ok(())
    }

    fn read_after_execution(
        &self,
        _context: &FinalizerInterceptorContextRef<'_>,
        _runtime_components: &RuntimeComponents,
        cfg: &mut ConfigBag,
    ) -> Result<(), BoxError> {
        if let Some(last) = cfg.get_mut_from_interceptor_state::<Attempt>() {
            last.record(false);
        }
        Ok(())
    }
}

/// The metrics of a request's last attempt, kept in the request's config bag until they are
/// recorded, when the next attempt starts or the request ends.
///
/// The config bag drops it when the request is dropped. An [Attempt] dropped before its metrics
/// are recorded records them for a canceled request.
#[derive(Debug)]
struct Attempt {
    /// The name of the operation, such as `HeadObject`.
    operation: String,
    start: Instant,
    /// When the request was handed to the HTTP client.
    transmit_start: Option<Instant>,
    /// The response status, once the response headers are received.
    status: Option<u16>,
    /// Whether the attempt's count, total latency and outcome are recorded.
    recorded: bool,
}

impl Storable for Attempt {
    type Storer = StoreReplace<Self>;
}

impl Attempt {
    /// Record the first-byte latency of a response with `status`.
    fn response_received(&mut self, status: u16) {
        self.status = Some(status);
        if let Some(transmit_start) = self.transmit_start {
            metrics::histogram!(S3_REQUEST_FIRST_BYTE_LATENCY, ATTR_S3_REQUEST => self.operation.clone())
                .record(transmit_start.elapsed().as_micros() as f64);
        }
    }

    /// Record the attempt's count, total latency and outcome, unless they are recorded already.
    /// `canceled` tells whether the request was dropped before it ended.
    fn record(&mut self, canceled: bool) {
        if std::mem::replace(&mut self.recorded, true) {
            return;
        }
        let operation = &self.operation;
        metrics::histogram!(S3_REQUEST_TOTAL_LATENCY, ATTR_S3_REQUEST => operation.clone())
            .record(self.start.elapsed().as_micros() as f64);
        metrics::counter!(S3_REQUEST_COUNT, ATTR_S3_REQUEST => operation.clone()).increment(1);
        let failed = match self.status {
            Some(status) => !(200..300).contains(&status),
            None => !canceled,
        };
        if failed {
            let status = self.status.map_or(-1, i32::from).to_string();
            metrics::counter!(S3_REQUEST_ERRORS, ATTR_S3_REQUEST => operation.clone(), ATTR_HTTP_STATUS => status)
                .increment(1);
        } else if canceled {
            metrics::counter!(S3_REQUEST_CANCELED, ATTR_S3_REQUEST => operation.clone()).increment(1);
        }
    }
}

impl Drop for Attempt {
    fn drop(&mut self) {
        self.record(true);
    }
}
