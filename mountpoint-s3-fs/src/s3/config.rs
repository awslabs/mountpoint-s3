use std::env;
use std::fmt::Display;
use std::num::NonZeroUsize;

use anyhow::Context as _;
use futures::future::BoxFuture;
use humansize::{BINARY, format_size};
use mountpoint_s3_client::S3CrtClient;
use mountpoint_s3_client::config::{
    AddressingStyle, Allocator, EndpointConfig, S3ClientAuthConfig, S3ClientConfig, TlsConfig, Uri,
};
use mountpoint_s3_client::user_agent::UserAgent;
use tracing::warn;

use crate::memory::{PagedPool, data_buffer_budget_for};
use tokio::runtime::{Handle, RuntimeFlavor};

use super::S3Path;
use super::credentials::{SdkCredentialsChain, SdkCredentialsConfig, SharedCredentials};
use super::sdk_client::{SdkClientAuth, SdkClientConfig, build_sdk_client};
use super::sdk_metadata_client::{BucketCheckError, SdkMetadataClient};

/// Configuration for the S3 Client to use in Mountpoint.
#[derive(Debug)]
pub struct ClientConfig {
    /// AWS region
    pub region: Region,

    /// S3 endpoint URL
    pub endpoint_url: Option<String>,

    /// The addressing style for endpoint resolution
    pub addressing_style: AddressingStyle,

    /// Use dual-stack endpoints when accessing S3
    pub dual_stack: bool,

    /// Use S3 Transfer Acceleration when accessing S3. This must be enabled on the bucket
    pub transfer_acceleration: bool,

    /// Authentication configuration
    pub auth_config: AuthConfig,

    /// Set the 'x-amz-request-payer' to 'requester' on S3 requests
    pub requester_pays: bool,

    /// Account ID of the expected bucket owner
    pub expected_bucket_owner: Option<String>,

    /// Target throughput in Gbps
    pub throughput_target: TargetThroughputSetting,

    /// One or more network interfaces to use when accessing S3
    pub bind: Option<Vec<String>>,

    /// Part size for multi-part GET and PUT
    pub part_config: PartConfig,

    /// Value for the user-agent header
    pub user_agent: UserAgent,

    /// Optional TLS configuration (for example, a custom CA trust store).
    pub tls_config: Option<TlsConfig>,
}

/// How the client authenticates its requests to S3.
#[derive(Debug, Clone, Default)]
pub enum AuthConfig {
    /// Sign requests with credentials from the default credentials chain
    /// ([SdkCredentialsChain::Default]).
    #[default]
    Default,
    /// Sign requests with credentials from the given profile in the shared config and credentials
    /// files ([SdkCredentialsChain::Profile]).
    Profile(String),
    /// Do not sign requests.
    NoSigning,
}

#[derive(Debug)]
pub struct PartConfig {
    /// Part size for GET in bytes
    pub read_size_bytes: usize,

    /// Part size for multi-part PUT in bytes
    pub write_size_bytes: usize,
}

impl PartConfig {
    pub fn with_part_size(part_size: usize) -> Self {
        Self {
            read_size_bytes: part_size,
            write_size_bytes: part_size,
        }
    }

    pub fn with_read_write_sizes(read_size_bytes: usize, write_size_bytes: usize) -> Self {
        Self {
            read_size_bytes,
            write_size_bytes,
        }
    }

    /// Validate and clamp read_part_size against the memory budget.
    /// Must be called BEFORE creating the PagedPool.
    ///
    /// - If user explicitly set both memory and part size AND they conflict → FAIL
    /// - If memory is default (auto-detected) and conflict → CLAMP and warn
    pub fn validate(mut self, memory_limit: MemoryLimitSetting) -> anyhow::Result<Self> {
        let mem_limit = memory_limit.bytes();
        let data_buffer_budget = data_buffer_budget_for(mem_limit);
        let reserved = mem_limit.saturating_sub(data_buffer_budget);

        if self.read_size_bytes > data_buffer_budget {
            if memory_limit.is_user_specified() {
                // User explicitly set both → FAIL IMMEDIATELY
                anyhow::bail!(
                    "read part size ({}) exceeds the memory available for data buffers ({}). \
                     The memory target is {}, of which {} is reserved for Mountpoint overhead. \
                     Increase --memory-target or decrease --read-part-size.",
                    format_size(self.read_size_bytes, BINARY),
                    format_size(data_buffer_budget, BINARY),
                    format_size(mem_limit, BINARY),
                    format_size(reserved, BINARY)
                );
            } else {
                // Memory was auto-detected → CLAMP and warn
                tracing::warn!(
                    "read part size ({}) exceeds the memory available for data buffers ({}). \
                     The auto-detected memory target is {}, of which {} is reserved for Mountpoint overhead. \
                     Clamping read part size to {}.",
                    format_size(self.read_size_bytes, BINARY),
                    format_size(data_buffer_budget, BINARY),
                    format_size(mem_limit, BINARY),
                    format_size(reserved, BINARY),
                    format_size(data_buffer_budget, BINARY)
                );
                self.read_size_bytes = data_buffer_budget;
            }
        }
        Ok(self)
    }
}

#[derive(Debug)]
pub struct Region {
    /// Region name
    name: String,
    /// Whether the region was provided by the user
    user_specified: bool,
}

impl Region {
    pub fn new_user_specified(region: String) -> Self {
        Self {
            name: region,
            user_specified: true,
        }
    }

    pub fn new_inferred(region: String) -> Self {
        Self {
            name: region,
            user_specified: false,
        }
    }

    pub fn as_str(&self) -> &str {
        &self.name
    }
}

impl Display for Region {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

/// Target throughput setting.
#[derive(Debug, Clone, Copy)]
pub enum TargetThroughputSetting {
    Default,
    User { gbps: f64 },
    Instance { gbps: f64 },
}

impl TargetThroughputSetting {
    pub const DEFAULT_TARGET_THROUGHPUT_GBPS: f64 = 10.0;

    pub fn value(&self) -> f64 {
        match self {
            TargetThroughputSetting::Default => Self::DEFAULT_TARGET_THROUGHPUT_GBPS,
            TargetThroughputSetting::User { gbps } => *gbps,
            TargetThroughputSetting::Instance { gbps } => *gbps,
        }
    }
}

/// Memory limit setting.
#[derive(Debug, Clone, Copy)]
pub enum MemoryLimitSetting {
    /// Default memory limit (95% of system memory)
    Default(usize),
    /// User-specified memory limit via --memory-target
    User(usize),
}

impl MemoryLimitSetting {
    pub fn bytes(&self) -> usize {
        match self {
            MemoryLimitSetting::Default(bytes) => *bytes,
            MemoryLimitSetting::User(bytes) => *bytes,
        }
    }

    pub fn is_user_specified(&self) -> bool {
        matches!(self, MemoryLimitSetting::User(_))
    }
}

/// The S3 clients of a mount, created by [ClientConfig::create_clients]. They sign with the same
/// credentials and send their requests to the same endpoint.
#[derive(Debug, Clone)]
pub struct S3Clients {
    /// The client for object data: reads, uploads and the S3 Express One Zone data cache.
    pub client: S3CrtClient,
    /// The client for the superblock's metadata requests: HeadObject, ListObjectsV2, DeleteObject
    /// and RenameObject.
    pub metadata_client: SdkMetadataClient,
}

impl ClientConfig {
    /// Create the S3 clients of a mount.
    ///
    /// `tokio_handle` runs the clients' Tokio-based components: the SDK credentials chain and the
    /// metadata client's requests. Its runtime must be multi-thread, with the I/O and time drivers
    /// enabled. The caller keeps it running for as long as the clients exist. With
    /// `validate_on_s3_path`, it loads the credentials and checks the bucket before it returns;
    /// without it, the credentials are first fetched for the clients' first request. If S3 answers
    /// the check with the bucket's region and the region isn't user-specified, both clients use the
    /// bucket's region. A second redirect fails the check.
    ///
    /// Creating the clients fails if `tokio_handle` belongs to a current-thread runtime. The file
    /// system polls the metadata client's requests on the FUSE worker threads. The CRT client
    /// queries the credentials on its own threads. A current-thread runtime only runs their tasks,
    /// I/O and timers while its own thread drives it: they would wait for as long as that thread
    /// blocks.
    pub async fn create_clients(
        self,
        memory_pool: PagedPool,
        validate_on_s3_path: Option<&S3Path>,
        tokio_handle: Handle,
    ) -> anyhow::Result<S3Clients> {
        self.create_clients_boxed(memory_pool, validate_on_s3_path, tokio_handle)
            .await
    }

    fn create_clients_boxed<'a>(
        self,
        memory_pool: PagedPool,
        validate_on_s3_path: Option<&'a S3Path>,
        tokio_handle: Handle,
    ) -> BoxFuture<'a, anyhow::Result<S3Clients>> {
        // Boxed, so that the crates that await `create_clients`, such as the `mount-s3` binary,
        // don't compile their own copy of the SDK's request code.
        Box::pin(async move {
            anyhow::ensure!(
                tokio_handle.runtime_flavor() != RuntimeFlavor::CurrentThread,
                "the S3 clients need a multi-thread Tokio runtime: the given handle belongs to a current-thread runtime"
            );
            let credentials = self.sdk_credentials(tokio_handle.clone()).await?;
            let (auth_config, sdk_auth) = match &credentials {
                // `Default` and `Profile` select the SDK credentials chain: both clients sign with its
                // credentials, from one cache.
                Some(credentials) => (
                    credentials.auth_config(),
                    SdkClientAuth::SharedCredentials(credentials.clone()),
                ),
                // `NoSigning` (`--no-sign-request`): neither client signs its requests.
                None => (S3ClientAuthConfig::NoSigning, SdkClientAuth::NoSigning),
            };
            let max_attempts = max_attempts()?;
            let retry_quota = !disable_retry_quota();

            let mut endpoint_config = EndpointConfig::new(self.region.as_str())
                .addressing_style(self.addressing_style)
                .use_accelerate(self.transfer_acceleration)
                .use_dual_stack(self.dual_stack);

            if let Some(uri) = &self.endpoint_url {
                if !self.region.user_specified {
                    tracing::warn!(
                        "endpoint specified but region unspecified. using {} as the signing region.",
                        self.region
                    );
                }

                let endpoint_uri =
                    Uri::new_from_str(&Allocator::default(), uri).context("Failed to parse endpoint URL")?;
                endpoint_config = endpoint_config.endpoint(endpoint_uri);
            }

            let mut sdk_client_config = SdkClientConfig::new(endpoint_config.clone(), sdk_auth)
                .max_attempts(max_attempts)
                .retry_quota(retry_quota)
                .user_agent(self.user_agent.clone());
            if let Some(tls_config) = &self.tls_config {
                sdk_client_config = sdk_client_config.tls_config(tls_config);
            }
            if let Some(interfaces) = &self.bind {
                sdk_client_config = sdk_client_config.network_interface_names(interfaces.clone());
            }
            let mut metadata_client = self.metadata_client(&sdk_client_config, tokio_handle.clone())?;

            if let Some(s3_path) = validate_on_s3_path {
                if let Some(credentials) = &credentials {
                    // Load the credentials before the bucket check, so that a mount without credentials
                    // fails with "failed to load AWS credentials" and the chain's reason, not with the
                    // check's request error.
                    credentials.load().await?;
                }
                let check = match metadata_client
                    .check_bucket(&s3_path.bucket, s3_path.prefix.as_str())
                    .await
                {
                    // A region the user specified is never corrected.
                    Err(BucketCheckError::IncorrectRegion {
                        region: bucket_region, ..
                    }) if !self.region.user_specified => {
                        warn!(
                            "bucket {} is in region {}, not {}. redirecting...",
                            s3_path.bucket, bucket_region, self.region
                        );
                        endpoint_config = endpoint_config.region(&bucket_region);
                        sdk_client_config = sdk_client_config.endpoint_config(endpoint_config.clone());
                        metadata_client = self.metadata_client(&sdk_client_config, tokio_handle.clone())?;
                        metadata_client
                            .check_bucket(&s3_path.bucket, s3_path.prefix.as_str())
                            .await
                    }
                    check => check,
                };
                check.with_context(|| {
                    format!(
                        "initial ListObjectsV2 failed for bucket {} in region {}",
                        s3_path.bucket,
                        endpoint_config.get_region()
                    )
                })?;
            }

            let mut client_config = S3ClientConfig::new()
                .auth_config(auth_config)
                .throughput_target_gbps(self.throughput_target.value())
                .read_part_size(self.part_config.read_size_bytes)
                .write_part_size(self.part_config.write_size_bytes)
                .read_backpressure(true)
                .initial_read_window(self.part_config.read_size_bytes)
                .user_agent(self.user_agent)
                .memory_pool(memory_pool);
            if let Some(interfaces) = &self.bind {
                client_config = client_config.network_interface_names(interfaces.clone());
            }
            if self.requester_pays {
                client_config = client_config.request_payer("requester");
            }
            if let Some(owner) = &self.expected_bucket_owner {
                client_config = client_config.bucket_owner(owner);
            }
            if let Some(tls_config) = &self.tls_config {
                client_config = client_config.tls_config(tls_config.clone());
            }
            client_config = client_config.max_attempts(max_attempts).retry_quota(retry_quota);

            const ENV_VAR_KEY_CRT_ELG_THREADS: &str = "UNSTABLE_CRT_EVENTLOOP_THREADS";
            if let Some(crt_elg_threads) = std::env::var_os(ENV_VAR_KEY_CRT_ELG_THREADS) {
                let crt_elg_threads = crt_elg_threads.to_string_lossy().parse::<u16>().unwrap_or_else(|_| {
                    panic!(
                        "Invalid value for environment variable {ENV_VAR_KEY_CRT_ELG_THREADS}. Must be positive integer."
                    )
                });
                client_config = client_config.event_loop_threads(crt_elg_threads);
            }

            // The CRT client resolves its endpoints from the configuration that the bucket check
            // settled, as the metadata client does.
            let client = S3CrtClient::new(client_config.endpoint_config(endpoint_config))?;
            Ok(S3Clients {
                client,
                metadata_client,
            })
        })
    }

    /// The metadata client for `sdk_client_config`, with the requester-pays and expected-bucket-owner
    /// settings of this configuration.
    fn metadata_client(
        &self,
        sdk_client_config: &SdkClientConfig,
        tokio_handle: Handle,
    ) -> anyhow::Result<SdkMetadataClient> {
        let sdk_client = build_sdk_client(sdk_client_config).context("Failed to create the S3 metadata client")?;
        let mut metadata_client = SdkMetadataClient::new(sdk_client, tokio_handle)
            .max_requests_in_flight(requests_in_flight_for_throughput(self.throughput_target.value()));
        if self.requester_pays {
            metadata_client = metadata_client.request_payer("requester");
        }
        if let Some(owner) = &self.expected_bucket_owner {
            metadata_client = metadata_client.bucket_owner(owner);
        }
        Ok(metadata_client)
    }

    /// The shared credentials over the SDK chain for the configured authentication, or `None` for
    /// [AuthConfig::NoSigning].
    async fn sdk_credentials(&self, tokio_handle: Handle) -> anyhow::Result<Option<SharedCredentials>> {
        let chain = match &self.auth_config {
            AuthConfig::Default => SdkCredentialsChain::Default,
            AuthConfig::Profile(name) => SdkCredentialsChain::Profile(name.clone()),
            AuthConfig::NoSigning => return Ok(None),
        };
        let mut credentials_config = SdkCredentialsConfig::new(chain);
        if let Some(tls_config) = &self.tls_config {
            credentials_config = credentials_config.tls_config(tls_config);
        }
        Ok(Some(
            SharedCredentials::from_sdk(credentials_config, tokio_handle).await?,
        ))
    }
}

/// The maximum number of attempts of each S3 request, for both clients: `AWS_MAX_ATTEMPTS` if it is
/// set, or else 10.
///
/// # Errors
/// Values of `AWS_MAX_ATTEMPTS` that are not positive integers are rejected.
fn max_attempts() -> anyhow::Result<NonZeroUsize> {
    // Transient errors are really bad for file systems: applications don't usually expect them.
    // Mountpoint makes more attempts than the SDK default. With backoffs of up to 500 ms before the
    // first retry, doubling up to 20 s, and full jitter, the 9 retries of 10 attempts wait about 46 s
    // in all on average.
    const DEFAULT_MAX_ATTEMPTS: NonZeroUsize = NonZeroUsize::new(10).unwrap();
    let Some(value) = env::var_os("AWS_MAX_ATTEMPTS") else {
        return Ok(DEFAULT_MAX_ATTEMPTS);
    };
    value
        .to_str()
        .and_then(|value| value.parse().ok())
        .with_context(|| format!("AWS_MAX_ATTEMPTS must be a positive integer, got {value:?}"))
}

/// Return whether both S3 clients should retry failed requests without a retry quota.
fn disable_retry_quota() -> bool {
    const ENV_VAR_KEY: &str = "UNSTABLE_MOUNTPOINT_DISABLE_RETRY_QUOTA";
    let disable = env::var_os(ENV_VAR_KEY).is_some_and(|x| x.eq_ignore_ascii_case("TRUE") || x == "1");
    if disable {
        warn!("{ENV_VAR_KEY} is set and 'truthy', disabling the retry quota");
    }
    disable
}

/// The number of requests to send at once for a throughput target of `throughput_target_gbps`:
/// one per 0.4 Gbps, rounded up, from 10 to 10,000. The CRT client sizes its connections the same
/// way for a positive target (`aws_s3_client_new` and `s_get_ideal_connection_number_from_throughput`
/// in aws-c-s3's `source/s3_client.c`).
fn requests_in_flight_for_throughput(throughput_target_gbps: f64) -> NonZeroUsize {
    let requests = ((throughput_target_gbps / 0.4).ceil() as usize).clamp(10, 10_000);
    NonZeroUsize::new(requests).expect("at least 10")
}

#[cfg(test)]
mod tests {
    use mountpoint_s3_client::types::HeadObjectParams;
    use rusty_fork::rusty_fork_test;
    use test_case::test_case;

    use super::*;
    use crate::memory::{CandidateSize, PagedPool};
    use crate::s3::{Bucket, Prefix};
    use crate::superblock::MetadataClient as _;
    use mountpoint_s3_client::ObjectClient;
    use tokio::runtime::{Builder, Runtime};

    #[test_case(1.0 => 10; "at least 10")]
    #[test_case(10.0 => 25; "default target")]
    #[test_case(15.0 => 38; "rounded up")]
    #[test_case(100.0 => 250; "large instance")]
    #[test_case(5000.0 => 10_000; "at most 10000")]
    fn test_requests_in_flight_for_throughput(throughput_target_gbps: f64) -> usize {
        requests_in_flight_for_throughput(throughput_target_gbps).get()
    }

    #[test]
    fn test_read_part_size_within_budget_no_clamp() {
        // read_part_size < budget → should use requested size, no error
        let mem_limit = MemoryLimitSetting::Default(1024 * 1024 * 1024); // 1 GB
        let part_config = PartConfig::with_part_size(8 * 1024 * 1024).validate(mem_limit); // 8 MB - well within budget

        assert!(part_config.is_ok(), "Should succeed when read_part_size < budget");
        assert_eq!(
            part_config.unwrap().read_size_bytes,
            8 * 1024 * 1024,
            "read_size_bytes should remain unchanged"
        );
    }

    #[test]
    fn test_read_part_size_exceeds_budget_user_specified_fails() {
        // User set memory + read_part_size > budget → should fail during validation
        let mem_limit_bytes: usize = 512 * 1024 * 1024; // 512 MB
        let memory_limit = MemoryLimitSetting::User(mem_limit_bytes);

        let budget = data_buffer_budget_for(mem_limit_bytes);
        let excessive_size = budget + 1; // Just over budget

        let result = PartConfig::with_part_size(excessive_size).validate(memory_limit);
        assert!(
            result.is_err(),
            "Should fail when user set memory and read_part_size > budget"
        );
        let err = result.unwrap_err();
        let err_msg = err.to_string();
        assert!(
            err_msg.contains("exceeds the memory available for data buffers"),
            "Error should mention data buffers: {}",
            err
        );
        assert!(
            err_msg.contains("reserved for Mountpoint overhead"),
            "Error should explain reserved memory: {}",
            err
        );
    }

    #[test]
    fn test_read_part_size_exceeds_budget_default_clamps() {
        // Default memory + read_part_size > budget → should clamp and succeed
        let mem_limit_bytes: usize = 512 * 1024 * 1024; // 512 MB
        let memory_limit = MemoryLimitSetting::Default(mem_limit_bytes);

        let budget = data_buffer_budget_for(mem_limit_bytes);
        let excessive_size = budget + 100 * 1024 * 1024; // 100 MB over budget

        let part_config = PartConfig::with_part_size(excessive_size).validate(memory_limit);
        assert!(
            part_config.is_ok(),
            "Should succeed (with clamping) when memory is default and read_part_size > budget"
        );

        let part_config = part_config.unwrap();

        // Verify the read_size_bytes was clamped to budget
        assert_eq!(
            part_config.read_size_bytes, budget,
            "read_size_bytes should be clamped to budget"
        );

        // Verify write_size_bytes was NOT clamped
        assert_eq!(
            part_config.write_size_bytes, excessive_size,
            "write_size_bytes should remain unchanged"
        );

        // Now create pool and client with clamped value to verify end-to-end flow
        let pool = PagedPool::config()
            .with_candidate_sizes([CandidateSize::new(part_config.read_size_bytes)])
            .with_memory_limit(mem_limit_bytes)
            .build();

        let config = ClientConfig {
            region: Region::new_inferred("us-east-1".to_string()),
            endpoint_url: None,
            addressing_style: AddressingStyle::Automatic,
            dual_stack: false,
            transfer_acceleration: false,
            auth_config: AuthConfig::NoSigning,
            requester_pays: false,
            expected_bucket_owner: None,
            throughput_target: TargetThroughputSetting::Default,
            bind: None,
            part_config,
            user_agent: UserAgent::new(None),
            tls_config: None,
        };

        let tokio_runtime = new_runtime();
        let client = tokio_runtime
            .block_on(config.create_clients(pool, None, tokio_runtime.handle().clone()))
            .unwrap()
            .client;
        assert_eq!(
            client.read_part_size(),
            budget,
            "Client should use clamped size equal to budget"
        );
    }

    fn test_client_config(auth_config: AuthConfig) -> ClientConfig {
        ClientConfig {
            region: Region::new_inferred("us-east-1".to_string()),
            endpoint_url: None,
            addressing_style: AddressingStyle::Automatic,
            dual_stack: false,
            transfer_acceleration: false,
            auth_config,
            requester_pays: false,
            expected_bucket_owner: None,
            throughput_target: TargetThroughputSetting::Default,
            bind: None,
            part_config: PartConfig::with_part_size(8 * 1024 * 1024),
            user_agent: UserAgent::new(None),
            tls_config: None,
        }
    }

    /// A multi-thread runtime for the code under test. Build it only after setting up the
    /// environment: it starts threads.
    fn new_runtime() -> Runtime {
        Builder::new_multi_thread().enable_all().build().unwrap()
    }

    fn test_pool() -> PagedPool {
        PagedPool::config()
            .with_candidate_sizes([CandidateSize::new(8 * 1024 * 1024)])
            .with_memory_limit(512 * 1024 * 1024)
            .build()
    }

    #[tokio::test]
    async fn current_thread_runtime_fails_client_creation() {
        let config = test_client_config(AuthConfig::NoSigning);
        let Err(err) = config.create_clients(test_pool(), None, Handle::current()).await else {
            panic!("a current-thread runtime should be rejected");
        };
        assert!(format!("{err:#}").contains("multi-thread Tokio runtime"), "{err:#}");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn multi_thread_runtime_creates_the_clients() {
        let config = test_client_config(AuthConfig::NoSigning);
        config
            .create_clients(test_pool(), None, Handle::current())
            .await
            .expect("a multi-thread runtime should be accepted");
    }

    rusty_fork_test! {
        #[test]
        fn missing_profile_fails_client_creation() {
            let dir = tempfile::tempdir().unwrap();
            // SAFETY: the test runs in its own forked process, which has no other thread yet.
            unsafe {
                std::env::set_var("AWS_CONFIG_FILE", dir.path().join("config"));
                std::env::set_var("AWS_SHARED_CREDENTIALS_FILE", dir.path().join("credentials"));
            }
            // Built after setting the environment: it starts threads.
            let tokio_runtime = new_runtime();
            let config = test_client_config(AuthConfig::Profile("missing".to_owned()));
            let err = tokio_runtime
                .block_on(config.create_clients(test_pool(), None, tokio_runtime.handle().clone()))
                .unwrap_err();
            assert!(format!("{err:#}").contains("invalid AWS credentials"), "{err:#}");
        }

        #[test]
        fn bucket_check_without_credentials_fails_with_the_reason() {
            let dir = tempfile::tempdir().unwrap();
            isolate_environment(dir.path());
            // Built after setting the environment: it starts threads.
            let tokio_runtime = new_runtime();
            let config = test_client_config(AuthConfig::Default);
            let err = tokio_runtime
                .block_on(config.create_clients(test_pool(), Some(&test_s3_path()), tokio_runtime.handle().clone()))
                .unwrap_err();
            let message = format!("{err:#}");
            assert!(message.starts_with("failed to load AWS credentials"), "{message}");
            assert!(message.contains("instance metadata is disabled"), "{message}");
        }

        /// Both clients sign with the credentials loaded before the bucket check, from the one
        /// cache. They send the request settings.
        #[test]
        fn clients_sign_with_the_loaded_credentials() {
            let dir = tempfile::tempdir().unwrap();
            isolate_environment(dir.path());
            let runs = dir.path().join("runs");
            let script = dir.path().join("credential-process.sh");
            std::fs::write(
                &script,
                format!(
                    "#!/bin/sh\necho run >> {runs:?}\necho '{{\"Version\": 1, \"AccessKeyId\": \"{PROCESS_ACCESS_KEY_ID}\", \"SecretAccessKey\": \"secret\"}}'\n"
                ),
            )
            .unwrap();
            std::fs::set_permissions(&script, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
            std::fs::write(
                dir.path().join("config"),
                format!("[default]\ncredential_process = {}\n", script.display()),
            )
            .unwrap();
            // Built after setting the environment: it starts threads.
            let tokio_runtime = new_runtime();
            let server = tokio_runtime.block_on(async {
                let server = wiremock::MockServer::start().await;
                wiremock::Mock::given(wiremock::matchers::any())
                    .respond_with(wiremock::ResponseTemplate::new(200).set_body_string(LIST_OBJECTS_RESPONSE))
                    .mount(&server)
                    .await;
                server
            });

            let mut config = test_client_config(AuthConfig::Default);
            config.endpoint_url = Some(server.uri());
            config.addressing_style = AddressingStyle::Path;
            config.requester_pays = true;
            config.expected_bucket_owner = Some("111122223333".to_owned());
            let clients = tokio_runtime
                .block_on(config.create_clients(test_pool(), Some(&test_s3_path()), tokio_runtime.handle().clone()))
                .unwrap();
            // The server's response isn't a valid HeadObject response: only the request matters.
            let _ = tokio_runtime.block_on(clients.metadata_client.head_object(test_s3_path().bucket.as_str(), "key"));
            tokio_runtime
                .block_on(ObjectClient::list_objects(&clients.client, test_s3_path().bucket.as_str(), None, "/", 1, ""))
                .unwrap();

            // The credential process ran once, for the load before the bucket check. All the
            // requests are signed with the credentials of that load.
            assert_eq!(std::fs::read_to_string(&runs).unwrap().lines().count(), 1);
            let requests = tokio_runtime.block_on(server.received_requests()).unwrap();
            assert_eq!(requests.len(), 3, "{requests:?}");
            for request in &requests {
                let header = |name| request.headers.get(name).map(|value| value.to_str().unwrap());
                let authorization = header("authorization").unwrap();
                assert!(authorization.contains(&format!("Credential={PROCESS_ACCESS_KEY_ID}/")), "{authorization}");
                assert_eq!(header("x-amz-request-payer"), Some("requester"));
                assert_eq!(header("x-amz-expected-bucket-owner"), Some("111122223333"));
            }
            assert_eq!(requests[1].method, wiremock::http::Method::HEAD);
        }
    }

    /// Both clients send the configured user agent. The metadata client sends it as its only
    /// `User-Agent` header, next to the SDK's `x-amz-user-agent`. The CRT client follows it with
    /// the CRT's own entries.
    #[test]
    fn clients_send_the_user_agent() {
        let tokio_runtime = new_runtime();
        let server = tokio_runtime.block_on(async {
            let server = wiremock::MockServer::start().await;
            wiremock::Mock::given(wiremock::matchers::any())
                .respond_with(wiremock::ResponseTemplate::new(200))
                .mount(&server)
                .await;
            server
        });
        let mut user_agent = UserAgent::new(Some("custom-prefix mountpoint-s3/1.0.0".to_owned()));
        user_agent.value("mp-readonly").key_value("mp-cache-ttl", "60");
        let mut config = test_client_config(AuthConfig::NoSigning);
        config.endpoint_url = Some(server.uri());
        config.addressing_style = AddressingStyle::Path;
        config.user_agent = user_agent.clone();
        let clients = tokio_runtime
            .block_on(config.create_clients(test_pool(), None, tokio_runtime.handle().clone()))
            .unwrap();
        // The server's responses aren't valid HeadObject responses: only the requests matter.
        let bucket = test_s3_path().bucket;
        let params = HeadObjectParams::new();
        let _ = tokio_runtime.block_on(ObjectClient::head_object(
            &clients.client,
            bucket.as_str(),
            "key",
            &params,
        ));
        let _ = tokio_runtime.block_on(clients.metadata_client.head_object(bucket.as_str(), "key"));

        let requests = tokio_runtime.block_on(server.received_requests()).unwrap();
        assert_eq!(requests.len(), 2, "{requests:?}");
        let header_values = |request: &wiremock::Request, name: &str| -> Vec<String> {
            let values = request.headers.get_all(name).iter();
            values.map(|value| value.to_str().unwrap().to_owned()).collect()
        };
        let expected = user_agent.build();
        let crt_user_agent = header_values(&requests[0], "user-agent");
        let [crt_user_agent] = crt_user_agent.as_slice() else {
            panic!("expected one User-Agent header: {crt_user_agent:?}");
        };
        let (mountpoint_entries, crt_entries) = crt_user_agent
            .split_once(" CRTS3NativeClient/")
            .unwrap_or_else(|| panic!("unexpected User-Agent header: {crt_user_agent}"));
        assert_eq!(mountpoint_entries, expected, "CRT entries: {crt_entries}");
        assert_eq!(header_values(&requests[1], "user-agent"), [expected]);
        assert_eq!(header_values(&requests[1], "x-amz-user-agent").len(), 1);
    }

    const PROCESS_ACCESS_KEY_ID: &str = "AKIACREDPROCESS";

    const LIST_OBJECTS_RESPONSE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<ListBucketResult xmlns="http://s3.amazonaws.com/doc/2006-03-01/"><Name>amzn-s3-demo-bucket</Name><Prefix></Prefix><KeyCount>0</KeyCount><MaxKeys>0</MaxKeys><IsTruncated>false</IsTruncated></ListBucketResult>"#;

    fn test_s3_path() -> S3Path {
        S3Path::new(Bucket::new("amzn-s3-demo-bucket").unwrap(), Prefix::empty())
    }

    /// Point every credential source at `dir` or turn it off: no `AWS_*` variables from the test's
    /// environment, shared files and `HOME` in `dir`, and no instance metadata.
    ///
    /// Only call it in a forked test process, which has a single thread at this point.
    fn isolate_environment(dir: &std::path::Path) {
        for (key, _) in std::env::vars_os() {
            if key.to_string_lossy().starts_with("AWS_") {
                // SAFETY: the test runs in its own forked, single-threaded process.
                unsafe { std::env::remove_var(key) };
            }
        }
        // SAFETY: the test runs in its own forked, single-threaded process.
        unsafe {
            std::env::set_var("HOME", dir);
            std::env::set_var("AWS_CONFIG_FILE", dir.join("config"));
            std::env::set_var("AWS_SHARED_CREDENTIALS_FILE", dir.join("credentials"));
            std::env::set_var("AWS_EC2_METADATA_DISABLED", "true");
        }
    }

    #[test]
    fn sdk_credentials_for_auth_config() {
        let tokio_runtime = new_runtime();
        let sdk_credentials = |auth_config| {
            tokio_runtime
                .block_on(test_client_config(auth_config).sdk_credentials(tokio_runtime.handle().clone()))
                .unwrap()
        };
        assert!(sdk_credentials(AuthConfig::Default).is_some());
        assert!(sdk_credentials(AuthConfig::NoSigning).is_none());
    }

    #[test]
    fn test_read_part_size_with_separate_read_write_sizes() {
        // Test the --read-part-size override case (separate from --part-size)
        let mem_limit_bytes: usize = 512 * 1024 * 1024; // 512 MB
        let memory_limit = MemoryLimitSetting::User(mem_limit_bytes);

        let budget = data_buffer_budget_for(mem_limit_bytes);
        let excessive_read_size = budget + 1; // Just over budget
        let normal_write_size = 8 * 1024 * 1024; // 8 MB - within budget

        // Should fail because read_part_size exceeds budget (even though write is fine)
        let result = PartConfig::with_read_write_sizes(excessive_read_size, normal_write_size).validate(memory_limit);
        assert!(result.is_err(), "Should fail when read_part_size exceeds budget");
        let err = result.unwrap_err();
        let err_msg = err.to_string();
        assert!(
            err_msg.contains("exceeds the memory available for data buffers"),
            "Error should mention data buffers: {}",
            err
        );
    }
}
