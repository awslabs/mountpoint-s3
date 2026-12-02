//! An S3 client from the AWS SDK for Rust, configured from the same options as Mountpoint's CRT
//! client, so that requests sent through either client go to the same endpoint and carry the same
//! request-level settings.
//!
//! The SDK client is configured explicitly from these options only. It does not load the SDK's
//! shared configuration (`aws_config::load_defaults`), which would read the region, endpoint and
//! other settings from the SDK's own environment variables and profile files.

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use aws_sdk_s3::config::interceptors::BeforeTransmitInterceptorContextMut;
use aws_sdk_s3::config::retry::{RetryConfig, RetryPartition, TokenBucket};
use aws_sdk_s3::config::timeout::TimeoutConfig;
use aws_sdk_s3::config::{
    BehaviorVersion, ConfigBag, HttpClient, IdentityCache, Intercept, Region, RequestChecksumCalculation,
    ResponseChecksumValidation, RuntimeComponents, RuntimeComponentsBuilder, SharedCredentialsProvider,
    SharedHttpClient, StalledStreamProtectionConfig,
};
use aws_smithy_http_client::ConnectorBuilder;
use aws_smithy_http_client::proxy::ProxyConfig;
use aws_smithy_http_client::tls::{self, TlsContext, TrustStore};
use aws_smithy_runtime_api::box_error::BoxError;
use aws_smithy_runtime_api::client::connector_metadata::ConnectorMetadata;
use aws_smithy_runtime_api::client::http::{HttpConnectorSettings, SharedHttpConnector};
use mountpoint_s3_client::config::{
    AddressingStyle, Allocator, EndpointConfig, INITIAL_RETRY_BACKOFF, MAX_RETRY_BACKOFF, TlsConfig, Uri,
};
use mountpoint_s3_client::user_agent::UserAgent;
use thiserror::Error;

use self::request_logging::LoggingInterceptor;
use self::request_metrics::MetricsInterceptor;
use super::credentials::SharedCredentials;

mod request_logging;
mod request_metrics;

/// How the SDK client authenticates its requests.
#[derive(Debug, Clone)]
pub enum SdkClientAuth {
    /// Sign requests with the credentials in the cache of a [SharedCredentials], the same
    /// credentials a CRT client configured with [SharedCredentials::auth_config] signs with. The
    /// SDK client has no identity cache of its own: it reads the shared cache for every request,
    /// so both clients switch to new credentials when the cache refreshes them. For S3 Express One
    /// Zone buckets, the SDK uses these credentials to create sessions, and signs requests with the
    /// session credentials.
    SharedCredentials(SharedCredentials),
    /// Sign requests with credentials from the given provider, behind the SDK's default identity
    /// cache. For S3 Express One Zone buckets, the SDK uses these credentials to create sessions,
    /// and signs requests with the session credentials.
    Provider(SharedCredentialsProvider),
    /// Send requests unsigned (anonymous access).
    NoSigning,
}

/// Configuration for an S3 client from the AWS SDK for Rust, built with [build_sdk_client].
///
/// The options mirror those of the CRT client's
/// [S3ClientConfig](mountpoint_s3_client::config::S3ClientConfig) that affect where requests go
/// and how they are authenticated.
#[derive(Debug, Clone)]
pub struct SdkClientConfig {
    endpoint_config: EndpointConfig,
    auth: SdkClientAuth,
    max_attempts: Option<NonZeroUsize>,
    retry_quota: bool,
    trust_store_path: Option<PathBuf>,
    network_interface_names: Vec<String>,
    user_agent: UserAgent,
}

impl SdkClientConfig {
    /// Create a configuration for clients that resolve endpoints from `endpoint_config` and
    /// authenticate requests with `auth`.
    pub fn new(endpoint_config: EndpointConfig, auth: SdkClientAuth) -> Self {
        Self {
            endpoint_config,
            auth,
            max_attempts: None,
            retry_quota: true,
            trust_store_path: None,
            network_interface_names: Vec::new(),
            user_agent: UserAgent::new(None),
        }
    }

    /// Set the configuration that the client resolves endpoints from, in place of the one given to
    /// [SdkClientConfig::new].
    pub fn endpoint_config(mut self, endpoint_config: EndpointConfig) -> Self {
        self.endpoint_config = endpoint_config;
        self
    }

    /// Set the maximum number of attempts for each request. Without it, the SDK's standard retry
    /// strategy makes up to 3 attempts.
    pub fn max_attempts(mut self, max_attempts: NonZeroUsize) -> Self {
        self.max_attempts = Some(max_attempts);
        self
    }

    /// Set whether retries are limited by the standard retry strategy's
    /// [retry quota](https://docs.aws.amazon.com/sdkref/latest/guide/feature-retry-behavior.html#retry-quota-token-bucket)
    /// (the default). Without it, failed requests are retried up to the maximum number of attempts,
    /// even while S3 keeps failing requests.
    pub fn retry_quota(mut self, retry_quota: bool) -> Self {
        self.retry_quota = retry_quota;
        self
    }

    /// The TLS configuration for the client's HTTPS requests. Its CA bundle, if any, replaces the
    /// default trust store.
    pub fn tls_config(mut self, tls_config: &TlsConfig) -> Self {
        self.trust_store_path = tls_config.trust_store_path.clone();
        self
    }

    /// Bind the client's connections to the given network interfaces, with `SO_BINDTODEVICE`. With
    /// several interfaces, the client sends each request attempt through the next interface, in
    /// turn. By default, without interfaces, connections follow the host's routes.
    ///
    /// Binding to an interface is only supported on Linux. It needs Linux 5.7 or later, or the
    /// `CAP_NET_RAW` capability. An interface that doesn't exist fails [build_sdk_client].
    pub fn network_interface_names(mut self, network_interface_names: Vec<String>) -> Self {
        self.network_interface_names = network_interface_names;
        self
    }

    /// Set the user agent that the client sends as the `User-Agent` header of its requests (see
    /// [build_sdk_client]). Without it, the client sends the user agent of [UserAgent::new] without a
    /// prefix, as the CRT client does.
    pub fn user_agent(mut self, user_agent: UserAgent) -> Self {
        self.user_agent = user_agent;
        self
    }
}

/// How long an attempt can go without progress before it fails: the time for which the CRT S3
/// client lets a connection's throughput stay below 1 byte per second before it closes the
/// connection and retries the request (`s_default_throughput_failure_interval_seconds` in
/// aws-c-s3's `s3_client.c`, which Mountpoint's CRT client doesn't override).
const STALL_TIMEOUT: Duration = Duration::from_secs(30);

/// Errors returned by [build_sdk_client].
#[derive(Debug, Error)]
pub enum SdkClientError {
    /// The endpoint URL from the `AWS_ENDPOINT_URL` environment variable could not be parsed.
    #[error("invalid S3 endpoint")]
    InvalidEndpoint(#[source] Box<dyn std::error::Error + Send + Sync>),
    /// The endpoint URL in [EndpointConfig] is not valid UTF-8.
    #[error("the S3 endpoint URL is not valid UTF-8")]
    EndpointNotUtf8,
    /// The CA bundle in [SdkClientConfig::tls_config] could not be loaded.
    #[error("failed to load the CA bundle for the S3 client")]
    CaBundle(#[source] CaBundleError),
    /// [SdkClientConfig::network_interface_names] is set on a platform other than Linux.
    #[error("binding to network interfaces is only supported on Linux")]
    NetworkInterfacesNotSupported,
    /// A network interface in [SdkClientConfig::network_interface_names] doesn't exist.
    #[error("network interface {0} not found")]
    NetworkInterfaceNotFound(String),
}

/// Error loading the CA bundle that replaces the default trust store of an HTTPS client for the AWS
/// SDK for Rust.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum CaBundleError {
    /// The CA bundle could not be read.
    #[error("failed to read the CA bundle {path:?}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    /// The CA bundle holds no certificates or a certificate that the HTTPS client can't read or use
    /// as a trust anchor.
    #[error("invalid CA bundle {path:?}: {reason}")]
    Invalid { path: PathBuf, reason: String },
    /// The TLS configuration could not be built from the CA bundle.
    #[error("invalid TLS configuration")]
    Tls(#[source] aws_smithy_http_client::HttpClientError),
}

/// Build an S3 client from the AWS SDK for Rust with the given configuration.
///
/// The client resolves endpoints from the region, FIPS, dual-stack, transfer acceleration and
/// addressing style in [EndpointConfig], and from its endpoint URL or, if it has none, the
/// `AWS_ENDPOINT_URL` environment variable.
///
/// The client also sets:
/// * a pinned [BehaviorVersion], so that SDK upgrades don't change its defaults silently;
/// * the SDK's standard retries, with the CRT client's backoff ([INITIAL_RETRY_BACKOFF] and
///   [MAX_RETRY_BACKOFF]), the configured maximum number of attempts and, unless it is turned off,
///   the retry quota;
/// * a 30 s read timeout and stalled-stream protection with a 30 s grace period, like the CRT
///   client's check that a connection's throughput doesn't stay below 1 byte per second for 30 s.
///   An attempt that gets no response headers within 30 s fails and is retried, as does one whose
///   response body stays below 1 byte per second for 30 s;
/// * request checksums and response checksum validation only when an operation requires them;
/// * session authentication for S3 Express One Zone buckets, whatever the value of
///   `AWS_S3_DISABLE_EXPRESS_SESSION_AUTH`;
/// * with a CA bundle in [SdkClientConfig::tls_config], an HTTPS client whose trust store is only the
///   certificates in the bundle;
/// * with [SdkClientConfig::network_interface_names], one HTTPS client per network interface, whose
///   connections are bound to that interface. The client sends each request attempt through the next
///   of them, in turn;
/// * the user agent of [SdkClientConfig::user_agent] as the only `User-Agent` header of each
///   request, except the `CreateSession` requests for S3 Express One Zone sessions, which carry the
///   SDK's own user agent. The SDK's user agent also stays in the `x-amz-user-agent` header of every
///   request;
/// * an interceptor that records Mountpoint's S3 request metrics (`s3.request_count`,
///   `s3.request_errors`, `s3.request_canceled`, `s3.request_first_byte_latency` and
///   `s3.request_total_latency`) for each attempt of its requests, except the `CreateSession`
///   requests for S3 Express One Zone sessions, which record none;
/// * an interceptor that logs each request under the target
///   [REQUEST_LOG_TARGET](super::REQUEST_LOG_TARGET): a failed request at WARN (HTTP 404 at
///   DEBUG), with its HTTP status, request ids and error; at DEBUG, also when each request starts,
///   finishes or is canceled and when one of its attempts fails and is retried. Successful requests
///   log nothing above DEBUG. Each line has a request number and the operation's name, such as
///   `HeadObject`. The lines of HeadObject, ListObjectsV2, DeleteObject and RenameObject requests
///   also have the bucket and the key or the listing's parameters. A failed one of these requests
///   also logs its S3 error code. The `CreateSession` requests for S3 Express One Zone sessions
///   aren't logged.
///
/// The client's futures need a Tokio runtime to run on. Building the client doesn't need one.
/// Building it reads the CA bundle, if any, with blocking I/O.
///
/// # Errors
///
/// Returns [SdkClientError::InvalidEndpoint] if `AWS_ENDPOINT_URL` is used and can't be parsed,
/// [SdkClientError::EndpointNotUtf8] if the endpoint URL in [EndpointConfig] isn't valid UTF-8,
/// [SdkClientError::CaBundle] if the CA bundle can't be read or holds no valid certificates,
/// [SdkClientError::NetworkInterfacesNotSupported] if network interfaces are set on a platform other
/// than Linux, and [SdkClientError::NetworkInterfaceNotFound] if one of them doesn't exist.
pub fn build_sdk_client(config: &SdkClientConfig) -> Result<aws_sdk_s3::Client, SdkClientError> {
    let endpoint_config = &config.endpoint_config;
    // Later behavior versions change the retry behavior (Retry Behavior 2.1) and add read timeouts.
    // The SDK deprecates each behavior version once a newer one exists, so the pinned version is
    // deprecated until Mountpoint moves to a newer one.
    #[allow(deprecated)]
    let behavior_version = BehaviorVersion::v2026_01_12();
    let mut builder = aws_sdk_s3::Config::builder()
        .behavior_version(behavior_version)
        .region(Region::new(endpoint_config.get_region().to_owned()))
        .use_fips(endpoint_config.get_fips())
        .use_dual_stack(endpoint_config.get_dual_stack())
        .accelerate(endpoint_config.get_accelerate())
        .force_path_style(endpoint_config.get_addressing_style() == AddressingStyle::Path)
        .request_checksum_calculation(RequestChecksumCalculation::WhenRequired)
        .response_checksum_validation(ResponseChecksumValidation::WhenRequired)
        .interceptor(MetricsInterceptor)
        .interceptor(LoggingInterceptor)
        .interceptor(UserAgentHeader(config.user_agent.clone().build()))
        // Fails an attempt whose response body stays below 1 byte per second for the grace period.
        .stalled_stream_protection(
            StalledStreamProtectionConfig::enabled()
                .grace_period(STALL_TIMEOUT)
                .build(),
        )
        // Bounds the time from dispatching an attempt, connecting included, to receiving its response
        // headers. The SDK merges this configuration with its default one, which only sets a connect
        // timeout.
        .timeout_config(TimeoutConfig::builder().read_timeout(STALL_TIMEOUT).build())
        // When unset, the SDK reads `AWS_S3_DISABLE_EXPRESS_SESSION_AUTH` from the environment.
        // Requests to S3 Express One Zone buckets are always signed with session credentials.
        .disable_s3_express_session_auth(false);

    if let Some(endpoint_url) = endpoint_url(endpoint_config)? {
        builder = builder.endpoint_url(endpoint_url);
    }

    let mut retry_config = RetryConfig::standard()
        .with_initial_backoff(INITIAL_RETRY_BACKOFF)
        .with_max_backoff(MAX_RETRY_BACKOFF);
    if let Some(max_attempts) = config.max_attempts {
        retry_config = retry_config.with_max_attempts(u32::try_from(max_attempts.get()).unwrap_or(u32::MAX));
    }
    builder = builder.retry_config(retry_config);
    if !config.retry_quota {
        // A partition of the client's own, whose token bucket allows every retry. Without one, the
        // client takes its retries from the token bucket that the S3 clients of the process share
        // for its region.
        let partition = RetryPartition::custom("no-retry-quota").token_bucket(TokenBucket::unlimited());
        builder = builder.retry_partition(partition.build());
    }

    builder = match &config.auth {
        // `SharedCredentials` is the credentials cache of this client. It replaces the SDK's
        // identity cache so that the CRT client can share it: both clients sign with the same
        // credentials and switch to new ones together.
        //
        // S3 Express One Zone sessions are still cached: the SDK's session provider has its own
        // cache, keyed by bucket and credentials.
        SdkClientAuth::SharedCredentials(credentials) => builder
            .credentials_provider(credentials.clone())
            .identity_cache(IdentityCache::no_cache()),
        SdkClientAuth::Provider(provider) => builder.credentials_provider(provider.clone()),
        SdkClientAuth::NoSigning => builder.allow_no_auth(),
    };

    if let Some(http_client) = http_client(config)? {
        builder = builder.http_client(http_client);
    }

    Ok(aws_sdk_s3::Client::from_conf(builder.build()))
}

/// Starts seeding the random number generator of aws-lc, the cryptography library behind the TLS
/// connections of the clients that [build_sdk_client] builds. The seeding runs on a background
/// thread: this function returns at once.
///
/// aws-lc seeds this generator from CPU jitter entropy the first time the process asks it for random
/// bytes, which takes tens of milliseconds. Without this call, the first TLS handshake of these
/// clients waits for it. Call it early in the process that sends the requests, so that the seeding
/// runs alongside the rest of its startup.
pub fn seed_random_generator() {
    // The results of spawning the thread and of `fill` are ignored. The seeding only saves time:
    // without it, the first TLS handshake seeds the generator.
    let _ = std::thread::Builder::new().spawn(|| {
        let _ = rustls::crypto::aws_lc_rs::default_provider()
            .secure_random
            .fill(&mut [0u8; 1]);
    });
}

/// The HTTP client for the CA bundle and the network interfaces of `config`. It is `None` if
/// `config` sets neither, for the SDK's default HTTPS client.
fn http_client(config: &SdkClientConfig) -> Result<Option<SharedHttpClient>, SdkClientError> {
    let tls_context = config
        .trust_store_path
        .as_deref()
        .map(ca_bundle_tls_context)
        .transpose()
        .map_err(SdkClientError::CaBundle)?;
    let proxy_config = ProxyConfig::from_env();
    if config.network_interface_names.is_empty() {
        return Ok(tls_context.map(|tls_context| https_client(tls_context, proxy_config, None)));
    }
    if !cfg!(target_os = "linux") {
        return Err(SdkClientError::NetworkInterfacesNotSupported);
    }
    if let Some(missing) = config
        .network_interface_names
        .iter()
        .find(|interface| nix::net::if_::if_nametoindex(interface.as_str()).is_err())
    {
        return Err(SdkClientError::NetworkInterfaceNotFound(missing.clone()));
    }
    let tls_context = tls_context.unwrap_or_default();
    let clients = config
        .network_interface_names
        .iter()
        .map(|interface| https_client(tls_context.clone(), proxy_config.clone(), Some(interface.clone())))
        .collect();
    Ok(Some(SharedHttpClient::new(RoundRobinHttpClient::new(clients))))
}

/// A TLS context whose trust store is only the certificates in the PEM file at `ca_bundle_path`.
pub(crate) fn ca_bundle_tls_context(ca_bundle_path: &Path) -> Result<TlsContext, CaBundleError> {
    let pem = std::fs::read(ca_bundle_path).map_err(|source| CaBundleError::Read {
        path: ca_bundle_path.to_owned(),
        source,
    })?;
    check_ca_bundle(&pem).map_err(|reason| CaBundleError::Invalid {
        path: ca_bundle_path.to_owned(),
        reason,
    })?;
    let trust_store = TrustStore::empty().with_native_roots(false).with_pem_certificate(pem);
    TlsContext::builder()
        .with_trust_store(trust_store)
        .build()
        .map_err(CaBundleError::Tls)
}

/// An HTTPS client for the AWS SDK for Rust with the given TLS context and proxy configuration,
/// whose connections are bound to `interface`, if any.
///
/// Only Linux supports binding to an interface: elsewhere, `interface` must be `None`.
#[cfg_attr(not(target_os = "linux"), allow(unused_variables))]
pub(crate) fn https_client(
    tls_context: TlsContext,
    proxy_config: ProxyConfig,
    interface: Option<String>,
) -> SharedHttpClient {
    aws_smithy_http_client::Builder::new().build_with_connector_fn(move |settings, runtime_components| {
        let mut builder = ConnectorBuilder::default()
            .tls_provider(tls::Provider::Rustls(tls::rustls_provider::CryptoMode::AwsLc))
            .tls_context(tls_context.clone());
        builder.set_connector_settings(settings.cloned());
        if let Some(components) = runtime_components {
            builder.set_sleep_impl(components.sleep_impl());
        }
        builder.set_proxy_config(Some(proxy_config.clone()));
        #[cfg(target_os = "linux")]
        if let Some(interface) = &interface {
            builder.set_interface(interface);
        }
        builder.build()
    })
}

/// An HTTP client that sends each request attempt through the next of its clients, in turn.
///
/// The SDK asks its HTTP client for a connector for each attempt. Each of the clients keeps its
/// connectors, which hold its connection pool.
#[derive(Debug)]
struct RoundRobinHttpClient {
    clients: Vec<SharedHttpClient>,
    next: AtomicUsize,
}

impl RoundRobinHttpClient {
    /// A client over `clients`, which must not be empty.
    fn new(clients: Vec<SharedHttpClient>) -> Self {
        Self {
            clients,
            next: AtomicUsize::new(0),
        }
    }
}

impl HttpClient for RoundRobinHttpClient {
    fn http_connector(&self, settings: &HttpConnectorSettings, components: &RuntimeComponents) -> SharedHttpConnector {
        let index = self.next.fetch_add(1, Ordering::Relaxed) % self.clients.len();
        self.clients[index].http_connector(settings, components)
    }

    fn validate_base_client_config(
        &self,
        runtime_components: &RuntimeComponentsBuilder,
        cfg: &ConfigBag,
    ) -> Result<(), BoxError> {
        // The SDK's HTTPS clients load the trust store here, when the SDK client is built.
        for client in &self.clients {
            client.validate_base_client_config(runtime_components, cfg)?;
        }
        Ok(())
    }

    fn connector_metadata(&self) -> Option<ConnectorMetadata> {
        self.clients[0].connector_metadata()
    }
}

/// Check that a PEM CA bundle holds at least one certificate, that the HTTPS client reads every
/// certificate in it and that each can be a trust anchor. The HTTPS client panics on a bundle that
/// it can't parse. It skips without an error a certificate whose `-----BEGIN CERTIFICATE-----`
/// doesn't start a line.
fn check_ca_bundle(pem: &[u8]) -> Result<(), String> {
    use rustls::pki_types::CertificateDer;
    use rustls::pki_types::pem::PemObject as _;

    const BEGIN: &[u8] = b"-----BEGIN CERTIFICATE-----";
    let mut roots = rustls::RootCertStore::empty();
    for certificate in CertificateDer::pem_slice_iter(pem) {
        let certificate = certificate.map_err(|e| e.to_string())?;
        roots.add(certificate).map_err(|e| e.to_string())?;
    }
    let found = pem.windows(BEGIN.len()).filter(|window| *window == BEGIN).count();
    if roots.len() < found {
        return Err(format!(
            "only {} of its {found} certificates could be read: check that each \"-----BEGIN CERTIFICATE-----\" is at the start of a line",
            roots.len()
        ));
    }
    if roots.is_empty() {
        return Err("no certificates found".to_owned());
    }
    Ok(())
}

/// The endpoint URL to use: the one in `endpoint_config` or, if it has none, the value of
/// `AWS_ENDPOINT_URL`, if set and valid Unicode.
///
/// A non-empty path gets a trailing `/`: with path-style addressing, the SDK's endpoint rules
/// append the bucket to the endpoint's path without a separator (`/base` and `bucket` to
/// `/basebucket`).
fn endpoint_url(endpoint_config: &EndpointConfig) -> Result<Option<String>, SdkClientError> {
    let uri = match endpoint_config.get_endpoint() {
        Some(uri) => uri,
        None => match std::env::var("AWS_ENDPOINT_URL") {
            Ok(url) => Uri::new_from_str(&Allocator::default(), &url)
                .map_err(|e| SdkClientError::InvalidEndpoint(Box::new(e)))?,
            Err(_) => return Ok(None),
        },
    };
    let mut url = uri
        .as_os_str()
        .to_str()
        .ok_or(SdkClientError::EndpointNotUtf8)?
        .to_owned();
    let path = uri.path().as_encoded_bytes();
    if !path.is_empty() && !path.ends_with(b"/") {
        url.push('/');
    }
    Ok(Some(url))
}

const USER_AGENT: &str = "user-agent";

/// Sets the `User-Agent` header of each request to Mountpoint's user agent.
///
/// The SDK adds its own `User-Agent` header just before signing. This interceptor replaces it after
/// signing, which keeps the signature valid: SigV4 doesn't sign `User-Agent`. The SDK's
/// `x-amz-user-agent` header, which is signed, stays as it is. A user agent that isn't a valid
/// header value fails the request.
#[derive(Debug)]
struct UserAgentHeader(String);

impl Intercept for UserAgentHeader {
    fn name(&self) -> &'static str {
        "UserAgentHeader"
    }

    fn modify_before_transmit(
        &self,
        context: &mut BeforeTransmitInterceptorContextMut<'_>,
        _runtime_components: &RuntimeComponents,
        _cfg: &mut ConfigBag,
    ) -> Result<(), BoxError> {
        context
            .request_mut()
            .headers_mut()
            .try_insert(USER_AGENT, self.0.clone())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    //! Tests that the SDK client resolves the same endpoints as the CRT client configured from the
    //! same options.
    //!
    //! Endpoints are compared without sending anything over the network: the CRT side is its endpoint
    //! resolution ([EndpointConfig::resolve_for_bucket], which the CRT client uses to build every
    //! request), and the SDK side is the request the SDK client sends to an HTTP client that records it
    //! and answers `200 OK`.

    use std::sync::{Arc, Mutex};

    use aws_sdk_s3::config::http::{HttpRequest, HttpResponse};
    use aws_sdk_s3::config::{Credentials, HttpClient, IntoShared, RuntimeComponents};
    use aws_sdk_s3::primitives::SdkBody;
    use aws_smithy_runtime_api::client::http::{
        HttpConnector, HttpConnectorFuture, HttpConnectorSettings, SharedHttpConnector,
    };
    use aws_smithy_runtime_api::http::StatusCode;
    use mountpoint_s3_client::config::S3ClientConfig;
    use mountpoint_s3_client::{NewClientError, S3CrtClient};
    use rusty_fork::rusty_fork_test;
    use test_case::test_case;

    use super::*;

    const BUCKET: &str = "amzn-s3-demo-bucket";
    const KEY: &str = "dir/key";
    const ACCESS_KEY_ID: &str = "AKIAIOSFODNN7EXAMPLE";
    const SECRET_ACCESS_KEY: &str = "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY";

    /// Where a request goes and how it is signed.
    #[derive(Debug, PartialEq, Eq)]
    struct ResolvedRequest {
        /// Scheme, authority and path of the request for [KEY].
        url: String,
        /// Region and service name in the SigV4 credential scope.
        signing_scope: Option<(String, String)>,
    }

    /// The CRT client's request for `key` in `bucket`: the resolved endpoint URL followed by
    /// `/<key>`, as in `S3CrtClient`'s request templates, and the region and name of its auth scheme.
    fn crt_request(endpoint_config: &EndpointConfig, bucket: &str, key: &str) -> Result<ResolvedRequest, String> {
        let resolved = endpoint_config
            .resolve_for_bucket(bucket)
            .map_err(|e| format!("{e:?}"))?;
        let uri = resolved.uri().map_err(|e| format!("{e:?}"))?;
        let auth_scheme = resolved.auth_scheme().map_err(|e| format!("{e:?}"))?;
        let url = format!(
            "{}://{}{}/{key}",
            uri.scheme().to_str().unwrap(),
            uri.authority().to_str().unwrap(),
            uri.path().to_str().unwrap(),
        );
        Ok(ResolvedRequest {
            url,
            signing_scope: Some((
                auth_scheme.signing_region().to_owned(),
                auth_scheme.signing_name().to_owned(),
            )),
        })
    }

    /// The SDK client's HeadObject request for `key` in `bucket`, captured before it is sent.
    async fn sdk_request(config: &SdkClientConfig, bucket: &str, key: &str) -> Result<ResolvedRequest, String> {
        let client = build_sdk_client(config).map_err(|e| format!("{e:?}"))?;
        let http_client = CapturingHttpClient::default();
        let requests = http_client.requests.clone();
        let client = aws_sdk_s3::Client::from_conf(client.config().to_builder().http_client(http_client).build());
        client
            .head_object()
            .bucket(bucket)
            .key(key)
            .send()
            .await
            .map_err(|e| error_chain(&e))?;
        let requests = requests.lock().unwrap();
        assert_eq!(requests.len(), 1, "expected a single request, got {requests:?}");
        let request = &requests[0];
        let url = request.uri.split('?').next().unwrap().to_owned();
        let signing_scope = request.header("authorization").map(|authorization| {
            // AWS4-HMAC-SHA256 Credential=<key id>/<date>/<region>/<service>/aws4_request, ...
            let credential = authorization
                .split("Credential=")
                .nth(1)
                .and_then(|c| c.split(',').next())
                .unwrap_or_else(|| panic!("unexpected authorization header: {authorization}"));
            let parts: Vec<&str> = credential.split('/').collect();
            (parts[2].to_owned(), parts[3].to_owned())
        });
        Ok(ResolvedRequest { url, signing_scope })
    }

    fn error_chain<E: std::error::Error>(error: &E) -> String {
        let mut message = error.to_string();
        let mut source = error.source();
        while let Some(e) = source {
            message.push_str(": ");
            message.push_str(&e.to_string());
            source = e.source();
        }
        message
    }

    /// A request recorded by [CapturingHttpClient].
    #[derive(Debug, Clone)]
    struct CapturedRequest {
        uri: String,
        headers: Vec<(String, String)>,
    }

    impl CapturedRequest {
        fn header(&self, name: &str) -> Option<&str> {
            self.headers
                .iter()
                .find(|(n, _)| n.eq_ignore_ascii_case(name))
                .map(|(_, v)| v.as_str())
        }
    }

    /// The requests recorded by a [CapturingHttpClient].
    type CapturedRequests = Arc<Mutex<Vec<CapturedRequest>>>;

    /// An HTTP client that records every request and answers `200 OK` with an empty body.
    #[derive(Debug, Clone, Default)]
    struct CapturingHttpClient {
        requests: CapturedRequests,
    }

    impl HttpConnector for CapturingHttpClient {
        fn call(&self, request: HttpRequest) -> HttpConnectorFuture {
            let captured = CapturedRequest {
                uri: request.uri().to_owned(),
                headers: request
                    .headers()
                    .iter()
                    .map(|(n, v)| (n.to_owned(), v.to_owned()))
                    .collect(),
            };
            self.requests.lock().unwrap().push(captured);
            let response = HttpResponse::new(StatusCode::try_from(200).unwrap(), SdkBody::empty());
            HttpConnectorFuture::ready(Ok(response))
        }
    }

    impl HttpClient for CapturingHttpClient {
        fn http_connector(
            &self,
            _settings: &HttpConnectorSettings,
            _components: &RuntimeComponents,
        ) -> SharedHttpConnector {
            self.clone().into_shared()
        }
    }

    fn static_credentials() -> SdkClientAuth {
        let credentials = Credentials::new(ACCESS_KEY_ID, SECRET_ACCESS_KEY, None, None, "test");
        SdkClientAuth::Provider(SharedCredentialsProvider::new(credentials))
    }

    fn endpoint(url: &str) -> Uri {
        Uri::new_from_str(&Allocator::default(), url).unwrap()
    }

    /// Assert that both clients resolve `endpoint_config` and `bucket` to `expected_url` (or both fail
    /// to resolve them, if `None`), with the same signing scope.
    async fn assert_endpoint_parity(endpoint_config: EndpointConfig, bucket: &str, expected_url: Option<&str>) {
        let crt = crt_request(&endpoint_config, bucket, KEY);
        let sdk = sdk_request(
            &SdkClientConfig::new(endpoint_config, static_credentials()),
            bucket,
            KEY,
        )
        .await;
        match expected_url {
            Some(expected_url) => {
                let crt = crt.expect("CRT endpoint resolution should succeed");
                let sdk = sdk.expect("SDK request should succeed");
                assert_eq!(crt.url, expected_url);
                assert_eq!(sdk, crt);
            }
            None => {
                assert!(crt.is_err(), "CRT endpoint resolution should fail, got {crt:?}");
                assert!(sdk.is_err(), "SDK request should fail, got {sdk:?}");
            }
        }
    }

    #[test_case(EndpointConfig::new("us-east-1"), BUCKET, Some("https://amzn-s3-demo-bucket.s3.us-east-1.amazonaws.com/dir/key"); "region us-east-1")]
    #[test_case(EndpointConfig::new("eu-west-1"), BUCKET, Some("https://amzn-s3-demo-bucket.s3.eu-west-1.amazonaws.com/dir/key"); "region eu-west-1")]
    #[test_case(EndpointConfig::new("cn-north-1"), BUCKET, Some("https://amzn-s3-demo-bucket.s3.cn-north-1.amazonaws.com.cn/dir/key"); "region in the China partition")]
    #[test_case(EndpointConfig::new("us-gov-west-1"), BUCKET, Some("https://amzn-s3-demo-bucket.s3.us-gov-west-1.amazonaws.com/dir/key"); "region in the GovCloud partition")]
    #[test_case(EndpointConfig::new("not a region"), BUCKET, None; "invalid region")]
    #[test_case(EndpointConfig::new("eu-west-1"), "amzn.s3.demo.bucket", Some("https://s3.eu-west-1.amazonaws.com/amzn.s3.demo.bucket/dir/key"); "automatic addressing, bucket with dots")]
    #[test_case(EndpointConfig::new("eu-west-1").addressing_style(AddressingStyle::Path), BUCKET, Some("https://s3.eu-west-1.amazonaws.com/amzn-s3-demo-bucket/dir/key"); "path style")]
    #[test_case(EndpointConfig::new("eu-west-1").use_dual_stack(true), BUCKET, Some("https://amzn-s3-demo-bucket.s3.dualstack.eu-west-1.amazonaws.com/dir/key"); "dual-stack")]
    #[test_case(EndpointConfig::new("eu-west-1").use_dual_stack(true).addressing_style(AddressingStyle::Path), BUCKET, Some("https://s3.dualstack.eu-west-1.amazonaws.com/amzn-s3-demo-bucket/dir/key"); "dual-stack, path style")]
    #[test_case(EndpointConfig::new("eu-west-1").use_accelerate(true), BUCKET, Some("https://amzn-s3-demo-bucket.s3-accelerate.amazonaws.com/dir/key"); "transfer acceleration")]
    #[test_case(EndpointConfig::new("eu-west-1").use_accelerate(true).use_dual_stack(true), BUCKET, Some("https://amzn-s3-demo-bucket.s3-accelerate.dualstack.amazonaws.com/dir/key"); "transfer acceleration, dual-stack")]
    #[test_case(EndpointConfig::new("eu-west-1").use_accelerate(true).addressing_style(AddressingStyle::Path), BUCKET, None; "transfer acceleration, path style")]
    #[test_case(EndpointConfig::new("eu-west-1").use_accelerate(true), "amzn.s3.demo.bucket", None; "transfer acceleration, bucket with dots")]
    #[test_case(EndpointConfig::new("us-east-1").use_fips(true), BUCKET, Some("https://amzn-s3-demo-bucket.s3-fips.us-east-1.amazonaws.com/dir/key"); "FIPS")]
    #[test_case(EndpointConfig::new("us-gov-west-1").use_fips(true), BUCKET, Some("https://amzn-s3-demo-bucket.s3-fips.us-gov-west-1.amazonaws.com/dir/key"); "FIPS, GovCloud")]
    #[test_case(EndpointConfig::new("us-east-1").use_fips(true).use_dual_stack(true), BUCKET, Some("https://amzn-s3-demo-bucket.s3-fips.dualstack.us-east-1.amazonaws.com/dir/key"); "FIPS, dual-stack")]
    #[test_case(EndpointConfig::new("us-east-1").use_fips(true).addressing_style(AddressingStyle::Path), BUCKET, Some("https://s3-fips.us-east-1.amazonaws.com/amzn-s3-demo-bucket/dir/key"); "FIPS, path style")]
    #[test_case(EndpointConfig::new("us-east-1").use_fips(true).use_accelerate(true), BUCKET, None; "FIPS, transfer acceleration")]
    #[test_case(EndpointConfig::new("eu-west-1").endpoint(endpoint("https://s3.example.com")), BUCKET, Some("https://amzn-s3-demo-bucket.s3.example.com/dir/key"); "endpoint URL")]
    #[test_case(EndpointConfig::new("eu-west-1").endpoint(endpoint("https://s3.example.com")).addressing_style(AddressingStyle::Path), BUCKET, Some("https://s3.example.com/amzn-s3-demo-bucket/dir/key"); "endpoint URL, path style")]
    #[test_case(EndpointConfig::new("eu-west-1").endpoint(endpoint("http://s3.example.com:8080/base")), BUCKET, Some("http://amzn-s3-demo-bucket.s3.example.com:8080/base/dir/key"); "endpoint URL with scheme, port and path")]
    #[test_case(EndpointConfig::new("eu-west-1").endpoint(endpoint("http://s3.example.com:8080/base")).addressing_style(AddressingStyle::Path), BUCKET, Some("http://s3.example.com:8080/base/amzn-s3-demo-bucket/dir/key"); "endpoint URL with a path, path style")]
    #[test_case(EndpointConfig::new("eu-west-1").endpoint(endpoint("https://s3.example.com/")).addressing_style(AddressingStyle::Path), BUCKET, Some("https://s3.example.com/amzn-s3-demo-bucket/dir/key"); "endpoint URL with a trailing slash, path style")]
    #[test_case(EndpointConfig::new("eu-west-1").endpoint(endpoint("http://127.0.0.1:9000")), BUCKET, Some("http://127.0.0.1:9000/amzn-s3-demo-bucket/dir/key"); "endpoint URL with an IP address")]
    #[test_case(EndpointConfig::new("eu-west-1").endpoint(endpoint("http://127.0.0.1:9000/base")), BUCKET, Some("http://127.0.0.1:9000/base/amzn-s3-demo-bucket/dir/key"); "endpoint URL with an IP address and a path")]
    #[test_case(EndpointConfig::new("eu-west-1").endpoint(endpoint("https://s3.example.com")).use_dual_stack(true), BUCKET, None; "endpoint URL, dual-stack")]
    #[test_case(EndpointConfig::new("us-east-1").endpoint(endpoint("https://s3.example.com")).use_fips(true), BUCKET, None; "endpoint URL, FIPS")]
    #[test_case(EndpointConfig::new("eu-west-1").endpoint(endpoint("https://s3.example.com")).use_accelerate(true), BUCKET, None; "endpoint URL, transfer acceleration")]
    #[test_case(EndpointConfig::new("eu-west-1").endpoint(endpoint("not a url")), BUCKET, None; "invalid endpoint URL")]
    #[tokio::test]
    async fn test_endpoint_parity(endpoint_config: EndpointConfig, bucket: &str, expected_url: Option<&str>) {
        assert_endpoint_parity(endpoint_config, bucket, expected_url).await;
    }

    /// With an endpoint URL whose path is only `/` and virtual-hosted addressing, the CRT client
    /// sends `//<key>`, which S3 reads as the key `/<key>`, and the SDK client sends `/<key>`.
    #[tokio::test]
    async fn test_endpoint_url_with_trailing_slash() {
        let endpoint_config = EndpointConfig::new("eu-west-1").endpoint(endpoint("https://s3.example.com/"));
        let crt = crt_request(&endpoint_config, BUCKET, KEY).unwrap();
        assert_eq!(crt.url, "https://amzn-s3-demo-bucket.s3.example.com//dir/key");
        let sdk = sdk_request(
            &SdkClientConfig::new(endpoint_config, static_credentials()),
            BUCKET,
            KEY,
        )
        .await
        .unwrap();
        assert_eq!(sdk.url, "https://amzn-s3-demo-bucket.s3.example.com/dir/key");
    }

    #[tokio::test]
    async fn test_no_signing() {
        let config = SdkClientConfig::new(EndpointConfig::new("eu-west-1"), SdkClientAuth::NoSigning);
        let request = sdk_request(&config, BUCKET, KEY)
            .await
            .expect("SDK request should succeed");
        assert_eq!(request.signing_scope, None, "request should not be signed");
    }

    /// The parts of a request received by [HttpServer] that the tests check.
    #[derive(Debug)]
    struct ReceivedRequest {
        /// Whether this is an S3 Express One Zone `CreateSession` request.
        create_session: bool,
        /// Whether the request carries an S3 Express One Zone session token.
        session_token: bool,
    }

    /// A local HTTP server that answers S3 Express One Zone `CreateSession` requests with session
    /// credentials, and every other request with `200 OK` and an empty body.
    struct HttpServer(wiremock::MockServer);

    impl HttpServer {
        async fn start_express() -> Self {
            let server = wiremock::MockServer::start().await;
            wiremock::Mock::given(wiremock::matchers::query_param_contains("session", ""))
                .respond_with(wiremock::ResponseTemplate::new(200).set_body_string(CREATE_SESSION_RESPONSE))
                .with_priority(1)
                .mount(&server)
                .await;
            wiremock::Mock::given(wiremock::matchers::any())
                .respond_with(wiremock::ResponseTemplate::new(200))
                .mount(&server)
                .await;
            Self(server)
        }

        fn uri(&self) -> String {
            self.0.uri()
        }

        /// The requests received so far.
        async fn received_requests(&self) -> Vec<ReceivedRequest> {
            let mut received = Vec::new();
            for request in self.0.received_requests().await.unwrap() {
                received.push(ReceivedRequest {
                    create_session: request.url.query_pairs().any(|(key, _)| key == "session"),
                    session_token: request.headers.contains_key("x-amz-s3session-token"),
                });
            }
            received
        }
    }

    fn block_on<F: Future>(future: F) -> F::Output {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(future)
    }

    /// The URL the CRT client sends requests to, after applying `AWS_ENDPOINT_URL`.
    fn crt_client_url(endpoint_config: EndpointConfig) -> Result<String, String> {
        let client =
            S3CrtClient::new(S3ClientConfig::new().endpoint_config(endpoint_config)).map_err(|e| e.to_string())?;
        crt_request(&client.endpoint_config(), BUCKET, KEY).map(|request| request.url)
    }

    fn sdk_client_url(endpoint_config: EndpointConfig) -> Result<String, String> {
        let config = SdkClientConfig::new(endpoint_config, static_credentials());
        block_on(sdk_request(&config, BUCKET, KEY)).map(|request| request.url)
    }

    // Run in forked processes, as they set environment variables.
    rusty_fork_test! {
        #[test]
        fn test_aws_endpoint_url_env() {
            // SAFETY: the test runs in a forked process, so this doesn't affect other tests.
            unsafe { std::env::set_var("AWS_ENDPOINT_URL", "https://s3.example.com"); }
            let endpoint_config = EndpointConfig::new("eu-west-1");
            let crt_url = crt_client_url(endpoint_config.clone()).unwrap();
            assert_eq!(crt_url, "https://amzn-s3-demo-bucket.s3.example.com/dir/key");
            assert_eq!(sdk_client_url(endpoint_config).unwrap(), crt_url);
        }

        #[test]
        fn test_endpoint_url_takes_precedence_over_env() {
            // SAFETY: the test runs in a forked process, so this doesn't affect other tests.
            unsafe { std::env::set_var("AWS_ENDPOINT_URL", "https://s3.example.com"); }
            let endpoint_config = EndpointConfig::new("eu-west-1").endpoint(endpoint("https://s3.example.org"));
            let crt_url = crt_client_url(endpoint_config.clone()).unwrap();
            assert_eq!(crt_url, "https://amzn-s3-demo-bucket.s3.example.org/dir/key");
            assert_eq!(sdk_client_url(endpoint_config).unwrap(), crt_url);
        }

        #[test]
        fn test_invalid_aws_endpoint_url_env() {
            // SAFETY: the test runs in a forked process, so this doesn't affect other tests.
            unsafe { std::env::set_var("AWS_ENDPOINT_URL", "htp:/bad:url"); }
            let endpoint_config = EndpointConfig::new("eu-west-1");
            let crt_result = S3CrtClient::new(S3ClientConfig::new().endpoint_config(endpoint_config.clone()));
            assert!(matches!(crt_result, Err(NewClientError::InvalidEndpoint(_))));
            let sdk_result = build_sdk_client(&SdkClientConfig::new(endpoint_config, static_credentials()));
            assert!(matches!(sdk_result, Err(SdkClientError::InvalidEndpoint(_))));
        }

        #[test]
        fn test_express_session_auth_env_ignored() {
            // SAFETY: the test runs in a forked process, so this doesn't affect other tests.
            unsafe { std::env::set_var("AWS_S3_DISABLE_EXPRESS_SESSION_AUTH", "true"); }
            let requests = block_on(async {
                let server = HttpServer::start_express().await;
                let config = SdkClientConfig::new(
                    EndpointConfig::new("us-west-2").endpoint(endpoint(&server.uri())),
                    static_credentials(),
                );
                let client = build_sdk_client(&config).unwrap();
                let _ = client.head_object().bucket(EXPRESS_BUCKET).key(KEY).send().await;
                server.received_requests().await
            });
            let create_session: Vec<bool> = requests.iter().map(|request| request.create_session).collect();
            assert_eq!(create_session, [true, false], "the client should still create a session: {requests:?}");
            assert!(requests[1].session_token, "the request should be signed with the session credentials");
        }
    }

    const EXPRESS_BUCKET: &str = "amzn-s3-demo-bucket--usw2-az1--x-s3";

    const CREATE_SESSION_RESPONSE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<CreateSessionResult xmlns="http://s3.amazonaws.com/doc/2006-03-01/"><Credentials><SessionToken>TESTSESSIONTOKEN</SessionToken><SecretAccessKey>TESTSECRETKEY</SecretAccessKey><AccessKeyId>ASIATESTKEYID</AccessKeyId><Expiration>2099-01-01T00:00:00Z</Expiration></Credentials></CreateSessionResult>"#;

    #[test]
    fn unreadable_ca_bundle_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let err = ca_bundle_tls_context(&dir.path().join("missing.pem")).unwrap_err();
        assert!(matches!(err, CaBundleError::Read { .. }), "{err:?}");
    }

    #[test_case(""; "empty")]
    #[test_case("not a certificate\n"; "no certificates")]
    #[test_case("-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----\n"; "bad certificate")]
    fn invalid_ca_bundle_is_an_error(contents: &str) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ca.pem");
        std::fs::write(&path, contents).unwrap();
        let err = ca_bundle_tls_context(&path).unwrap_err();
        assert!(matches!(err, CaBundleError::Invalid { .. }), "{err:?}");
    }

    /// A bundle of two certificates, the second after `separator` and with each of its lines after
    /// `indent`.
    #[test_case("\n", "" => true; "on their own lines")]
    #[test_case("", "" => false; "joined without a newline")]
    #[test_case("\n", "  " => false; "indented")]
    fn ca_bundle_needs_each_certificate_at_the_start_of_a_line(separator: &str, indent: &str) -> bool {
        let first = ca_certificate_pem();
        let second: String = ca_certificate_pem()
            .lines()
            .map(|line| format!("{indent}{line}\n"))
            .collect();
        let bundle = format!("{}{separator}{second}", first.trim_end());
        check_ca_bundle(bundle.as_bytes()).is_ok()
    }

    /// The PEM certificate of a new certificate authority.
    fn ca_certificate_pem() -> String {
        let mut params = rcgen::CertificateParams::new(Vec::<String>::new()).unwrap();
        params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
        params.self_signed(&rcgen::KeyPair::generate().unwrap()).unwrap().pem()
    }

    #[tokio::test]
    async fn round_robin_client_sends_each_attempt_through_the_next_client() {
        let clients = [CapturingHttpClient::default(), CapturingHttpClient::default()];
        let round_robin = RoundRobinHttpClient::new(clients.iter().map(|c| c.clone().into_shared()).collect());
        let config = SdkClientConfig::new(EndpointConfig::new("us-east-1"), static_credentials());
        let client = build_sdk_client(&config).unwrap();
        let config = client
            .config()
            .to_builder()
            .http_client(SharedHttpClient::new(round_robin));
        let client = aws_sdk_s3::Client::from_conf(config.build());
        for expected in [[1, 0], [1, 1], [2, 1], [2, 2]] {
            client.head_object().bucket(BUCKET).key(KEY).send().await.unwrap();
            let counts: Vec<usize> = clients.iter().map(|c| c.requests.lock().unwrap().len()).collect();
            assert_eq!(counts, expected);
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn missing_network_interface_fails_client_creation() {
        let config = SdkClientConfig::new(EndpointConfig::new("us-east-1"), static_credentials())
            .network_interface_names(vec!["lo".to_owned(), "mp-missing0".to_owned()]);
        let err = build_sdk_client(&config).unwrap_err();
        assert!(
            matches!(&err, SdkClientError::NetworkInterfaceNotFound(name) if name == "mp-missing0"),
            "{err:?}"
        );
    }
}

#[cfg(test)]
mod shared_credentials_tests {
    //! End-to-end tests in which an SDK client and a CRT client sign requests to a local server
    //! with credentials from the same [SharedCredentials].

    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use aws_credential_types::Credentials;
    use aws_credential_types::provider::{ProvideCredentials, future};
    use mountpoint_s3_client::config::S3ClientConfig;
    use mountpoint_s3_client::types::HeadObjectParams;
    use mountpoint_s3_client::{ObjectClient, S3CrtClient};
    use test_case::test_case;
    use tokio::runtime::Handle;

    use super::*;
    use crate::s3::sdk_metadata_client::SdkMetadataClient;

    const BUCKET: &str = "amzn-s3-demo-bucket";
    const EXPRESS_BUCKET: &str = "amzn-s3-demo-bucket--usw2-az1--x-s3";
    const KEY: &str = "key";
    const SECRET_ACCESS_KEY: &str = "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY";

    /// How long before their expiration time the cache refreshes credentials.
    const REFRESH_BEFORE_EXPIRATION: Duration = Duration::from_secs(5 * 60);

    /// How long the cache keeps the first credentials in the tests that refresh them: long enough
    /// for the requests before the refresh, short enough to keep the tests quick.
    const FIRST_CREDENTIALS_LIFETIME: Duration = Duration::from_secs(4);

    /// The access key ID a [CountingSource] returns for its `n`-th fetch (from 1).
    fn access_key_id(n: usize) -> String {
        format!("AKIAIOSFODNN7EXAMPL{n}")
    }

    /// A credentials source that counts its fetches and returns different credentials for each
    /// one. The credentials of the first fetch expire so that the cache keeps them for
    /// [FIRST_CREDENTIALS_LIFETIME]; later ones don't expire.
    #[derive(Debug, Clone, Default)]
    struct CountingSource {
        fetches: Arc<AtomicUsize>,
        /// The expiration time of the credentials of the first fetch, once it has run.
        first_expiration: Arc<Mutex<Option<SystemTime>>>,
    }

    impl CountingSource {
        fn fetches(&self) -> usize {
            self.fetches.load(Ordering::SeqCst)
        }

        fn first_expiration(&self) -> SystemTime {
            self.first_expiration
                .lock()
                .unwrap()
                .expect("the first fetch should have returned credentials that expire")
        }

        fn shared_credentials(&self) -> SharedCredentials {
            SharedCredentials::new(self.clone(), Handle::current()).unwrap()
        }
    }

    impl ProvideCredentials for CountingSource {
        fn provide_credentials<'a>(&'a self) -> future::ProvideCredentials<'a>
        where
            Self: 'a,
        {
            let n = self.fetches.fetch_add(1, Ordering::SeqCst) + 1;
            future::ProvideCredentials::new(async move {
                // Take a little time, so that concurrent requests overlap.
                tokio::time::sleep(Duration::from_millis(50)).await;
                let expiration = (n == 1).then(|| {
                    let expiration = expiration_after(FIRST_CREDENTIALS_LIFETIME);
                    *self.first_expiration.lock().unwrap() = Some(expiration);
                    expiration
                });
                Ok(Credentials::new(
                    access_key_id(n),
                    SECRET_ACCESS_KEY,
                    Some(format!("token-{n}")),
                    expiration,
                    "CountingSource",
                ))
            })
        }
    }

    /// An expiration time for credentials that the cache keeps for about `lifetime`, in whole
    /// seconds (the precision of the CRT's expiration times).
    fn expiration_after(lifetime: Duration) -> SystemTime {
        let expiration = SystemTime::now() + REFRESH_BEFORE_EXPIRATION + lifetime;
        UNIX_EPOCH + Duration::from_secs(expiration.duration_since(UNIX_EPOCH).unwrap().as_secs())
    }

    /// Wait until the cache is due to refresh credentials that expire at `expiration`.
    async fn wait_for_refresh(expiration: SystemTime) {
        let refresh_at = expiration - REFRESH_BEFORE_EXPIRATION + Duration::from_millis(200);
        if let Ok(wait) = refresh_at.duration_since(SystemTime::now()) {
            tokio::time::sleep(wait).await;
        }
    }

    /// A local HTTP server that answers every request with `200 OK` (and S3 Express One Zone
    /// `CreateSession` requests with session credentials), and records which access key ID signed
    /// each request.
    struct SigningServer {
        server: wiremock::MockServer,
        /// How many of the received requests [SigningServer::new_requests] has returned.
        seen: Mutex<usize>,
    }

    /// A request received by [SigningServer].
    #[derive(Debug, Clone, PartialEq, Eq)]
    struct SignedRequest {
        /// Whether this is an S3 Express One Zone `CreateSession` request.
        create_session: bool,
        /// The access key ID in the request's SigV4 credential scope.
        access_key_id: String,
    }

    const SESSION_ACCESS_KEY_ID: &str = "ASIATESTKEYID";

    const CREATE_SESSION_RESPONSE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<CreateSessionResult xmlns="http://s3.amazonaws.com/doc/2006-03-01/"><Credentials><SessionToken>TESTSESSIONTOKEN</SessionToken><SecretAccessKey>TESTSECRETKEY</SecretAccessKey><AccessKeyId>ASIATESTKEYID</AccessKeyId><Expiration>2099-01-01T00:00:00Z</Expiration></Credentials></CreateSessionResult>"#;

    impl SigningServer {
        async fn start() -> Self {
            let server = wiremock::MockServer::start().await;
            wiremock::Mock::given(wiremock::matchers::query_param_contains("session", ""))
                .respond_with(wiremock::ResponseTemplate::new(200).set_body_string(CREATE_SESSION_RESPONSE))
                .with_priority(1)
                .mount(&server)
                .await;
            wiremock::Mock::given(wiremock::matchers::any())
                .respond_with(wiremock::ResponseTemplate::new(200))
                .mount(&server)
                .await;
            Self {
                server,
                seen: Mutex::new(0),
            }
        }

        fn endpoint_config(&self, region: &str) -> EndpointConfig {
            let uri = Uri::new_from_str(&Allocator::default(), self.server.uri()).unwrap();
            EndpointConfig::new(region).endpoint(uri)
        }

        /// The requests received since the last call, in order.
        async fn new_requests(&self) -> Vec<SignedRequest> {
            let received = self.server.received_requests().await.unwrap();
            let mut seen = self.seen.lock().unwrap();
            let requests = received[*seen..]
                .iter()
                .map(|request| {
                    let authorization = request.headers.get("authorization").unwrap().to_str().unwrap();
                    let (_, credential) = authorization.split_once("Credential=").unwrap();
                    let (access_key_id, _) = credential.split_once('/').unwrap();
                    SignedRequest {
                        create_session: request.url.query_pairs().any(|(key, _)| key == "session"),
                        access_key_id: access_key_id.to_owned(),
                    }
                })
                .collect();
            *seen = received.len();
            requests
        }

        /// The access key IDs that signed the requests received since the last call, without
        /// consecutive duplicates (the CRT client may retry a request after an invalid response).
        async fn new_signing_keys(&self) -> Vec<String> {
            signing_keys(&self.new_requests().await)
        }
    }

    fn signing_keys(requests: &[SignedRequest]) -> Vec<String> {
        let mut keys: Vec<String> = requests.iter().map(|r| r.access_key_id.clone()).collect();
        keys.dedup();
        keys
    }

    /// An SDK client authenticated with `sdk_auth` and a CRT client that signs with `credentials`,
    /// both sending their requests to `server`.
    fn clients(
        server: &SigningServer,
        region: &str,
        credentials: &SharedCredentials,
        sdk_auth: SdkClientAuth,
    ) -> (aws_sdk_s3::Client, S3CrtClient) {
        let endpoint_config = server.endpoint_config(region);
        let sdk_client = build_sdk_client(&SdkClientConfig::new(endpoint_config.clone(), sdk_auth)).unwrap();
        let crt_config = S3ClientConfig::new()
            .endpoint_config(endpoint_config)
            .auth_config(credentials.auth_config());
        let crt_client = S3CrtClient::new(crt_config).unwrap();
        (sdk_client, crt_client)
    }

    // The local server's responses are not valid S3 responses, so the requests below may fail:
    // only the requests matter.

    async fn sdk_head(client: &aws_sdk_s3::Client, bucket: &str) {
        let _ = client.head_object().bucket(bucket).key(KEY).send().await;
    }

    async fn crt_head(client: &S3CrtClient, bucket: &str) {
        let _ = client.head_object(bucket, KEY, &HeadObjectParams::new()).await;
    }

    /// Which client's requests find the credentials in the cache due for a refresh.
    #[derive(Debug, Clone, Copy)]
    enum Refresher {
        Sdk,
        Crt,
        /// Concurrent requests from both clients.
        Both,
    }

    /// Both clients sign with the credentials in the shared cache, which fetches them once per
    /// refresh, and switch to new credentials together when the cache refreshes them, whichever
    /// client's requests trigger the refresh.
    #[test_case(Refresher::Sdk; "SDK client refreshes")]
    #[test_case(Refresher::Crt; "CRT client refreshes")]
    #[test_case(Refresher::Both; "both clients refresh")]
    #[tokio::test(flavor = "multi_thread")]
    async fn test_both_clients_sign_from_one_cache(refresher: Refresher) {
        let source = CountingSource::default();
        let credentials = source.shared_credentials();
        let server = SigningServer::start().await;
        let sdk_auth = SdkClientAuth::SharedCredentials(credentials.clone());
        let (sdk_client, crt_client) = clients(&server, "us-east-1", &credentials, sdk_auth);

        // Concurrent requests from both clients on an empty cache share one fetch.
        futures::join!(
            sdk_head(&sdk_client, BUCKET),
            sdk_head(&sdk_client, BUCKET),
            crt_head(&crt_client, BUCKET),
            crt_head(&crt_client, BUCKET),
        );
        sdk_head(&sdk_client, BUCKET).await;
        crt_head(&crt_client, BUCKET).await;
        assert_eq!(server.new_signing_keys().await, [access_key_id(1)]);
        assert_eq!(source.fetches(), 1);

        // Once the cache is due for a refresh, the next requests fetch new credentials, once, and
        // both clients sign with them from then on.
        wait_for_refresh(source.first_expiration()).await;
        match refresher {
            Refresher::Sdk => {
                sdk_head(&sdk_client, BUCKET).await;
                crt_head(&crt_client, BUCKET).await;
            }
            Refresher::Crt => {
                crt_head(&crt_client, BUCKET).await;
                sdk_head(&sdk_client, BUCKET).await;
            }
            Refresher::Both => {
                futures::join!(
                    sdk_head(&sdk_client, BUCKET),
                    sdk_head(&sdk_client, BUCKET),
                    crt_head(&crt_client, BUCKET),
                    crt_head(&crt_client, BUCKET),
                );
            }
        }
        futures::join!(sdk_head(&sdk_client, BUCKET), crt_head(&crt_client, BUCKET));
        assert_eq!(server.new_signing_keys().await, [access_key_id(2)]);
        assert_eq!(source.fetches(), 2);
    }

    /// A mount's metadata requests, sent by an [SdkMetadataClient] on the shared runtime, and its
    /// data requests, sent by the CRT client, sign with the same credentials and switch to new
    /// credentials together.
    #[tokio::test(flavor = "multi_thread")]
    async fn test_metadata_and_data_requests_switch_credentials_together() {
        use crate::superblock::MetadataClient as _;

        let source = CountingSource::default();
        let credentials = source.shared_credentials();
        let server = SigningServer::start().await;
        let sdk_auth = SdkClientAuth::SharedCredentials(credentials.clone());
        let (sdk_client, crt_client) = clients(&server, "us-east-1", &credentials, sdk_auth);
        let metadata_client = SdkMetadataClient::new(sdk_client, Handle::current());
        let metadata_requests = || async {
            let _ = metadata_client.head_object(BUCKET, KEY).await;
            let _ = metadata_client.list_objects(BUCKET, None, "/", 1000, "").await;
        };

        metadata_requests().await;
        assert_eq!(server.new_signing_keys().await, [access_key_id(1)]);
        crt_head(&crt_client, BUCKET).await;
        assert_eq!(server.new_signing_keys().await, [access_key_id(1)]);

        wait_for_refresh(source.first_expiration()).await;
        metadata_requests().await;
        assert_eq!(server.new_signing_keys().await, [access_key_id(2)]);
        crt_head(&crt_client, BUCKET).await;
        assert_eq!(server.new_signing_keys().await, [access_key_id(2)]);
        assert_eq!(source.fetches(), 2);
    }

    /// On S3 Express One Zone, both clients create their sessions with the credentials in the
    /// shared cache, and create new sessions with the new credentials after a refresh.
    #[tokio::test(flavor = "multi_thread")]
    async fn test_express_sessions_follow_the_cache() {
        let source = CountingSource::default();
        let credentials = source.shared_credentials();
        let server = SigningServer::start().await;
        let sdk_auth = SdkClientAuth::SharedCredentials(credentials.clone());
        let (sdk_client, crt_client) = clients(&server, "us-west-2", &credentials, sdk_auth);

        let check_requests = |requests: Vec<SignedRequest>, base_key: String| {
            let (sessions, others): (Vec<_>, Vec<_>) = requests.into_iter().partition(|r| r.create_session);
            assert_eq!(sessions.len(), 2, "each client should create a session: {sessions:?}");
            assert_eq!(signing_keys(&sessions), [base_key]);
            assert_eq!(signing_keys(&others), [SESSION_ACCESS_KEY_ID]);
        };

        sdk_head(&sdk_client, EXPRESS_BUCKET).await;
        crt_head(&crt_client, EXPRESS_BUCKET).await;
        check_requests(server.new_requests().await, access_key_id(1));

        wait_for_refresh(source.first_expiration()).await;
        sdk_head(&sdk_client, EXPRESS_BUCKET).await;
        crt_head(&crt_client, EXPRESS_BUCKET).await;
        check_requests(server.new_requests().await, access_key_id(2));
        assert_eq!(source.fetches(), 2);
    }

    /// Why the SDK client must not cache credentials itself: with the SDK's default identity cache
    /// over the shared credentials, it keeps signing with credentials that the shared cache has
    /// replaced.
    #[tokio::test(flavor = "multi_thread")]
    async fn test_sdk_identity_cache_would_outlive_the_shared_cache() {
        let source = CountingSource::default();
        let credentials = source.shared_credentials();
        let server = SigningServer::start().await;
        let provider = SharedCredentialsProvider::new(credentials.clone());
        let (sdk_client, crt_client) = clients(&server, "us-east-1", &credentials, SdkClientAuth::Provider(provider));

        sdk_head(&sdk_client, BUCKET).await;
        crt_head(&crt_client, BUCKET).await;
        assert_eq!(server.new_signing_keys().await, [access_key_id(1)]);

        wait_for_refresh(source.first_expiration()).await;
        crt_head(&crt_client, BUCKET).await;
        assert_eq!(server.new_signing_keys().await, [access_key_id(2)]);
        sdk_head(&sdk_client, BUCKET).await;
        assert_eq!(server.new_signing_keys().await, [access_key_id(1)]);
    }
}
