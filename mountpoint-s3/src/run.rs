use std::ffi::{CStr, OsString, c_int};
use std::fs::File;
use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use std::{env, fs};

use anyhow::{Context as _, anyhow};
use mountpoint_s3_client::{ObjectClient, S3CrtClient};
use mountpoint_s3_fs::data_cache::{DataCacheConfig, ManagedCacheDir};
use mountpoint_s3_fs::fuse::session::FuseSession;
use mountpoint_s3_fs::logging::init_logging;
use mountpoint_s3_fs::memory::{CandidateSize, PagedPool};
use mountpoint_s3_fs::metrics::{MetricsConfig, MetricsSinkHandle};
use mountpoint_s3_fs::s3::config::{ClientConfig, S3Clients};
use mountpoint_s3_fs::s3::sdk_client;
use mountpoint_s3_fs::s3::sdk_metadata_client::SdkMetadataClient;
use mountpoint_s3_fs::s3::{S3Path, S3Personality};
use mountpoint_s3_fs::{MetadataClient, MountpointConfig, Runtime, Superblock, SuperblockConfig, metrics};
use nix::sys::signal::Signal;
use nix::unistd::ForkResult;
use tokio::runtime::Handle;

use crate::cli::CliArgs;
use crate::mount_progress::{MOUNT_PROGRESS_TIMEOUT, MountProgressReader, MountProgressReporter, MountStatus};
use crate::{build_info, parse_cli_args};

/// Initialize metrics based on CLI arguments.
/// Returns a handle that must be kept alive for the duration of metrics collection.
fn init_metrics(
    log_metrics_otlp: &Option<String>,
    log_metrics_otlp_interval: Option<u64>,
) -> anyhow::Result<MetricsSinkHandle> {
    let otlp_config = log_metrics_otlp.as_deref().map(|endpoint| {
        let mut config = mountpoint_s3_fs::metrics::OtlpConfig::new(endpoint);
        if let Some(interval) = log_metrics_otlp_interval {
            config = config.with_interval_secs(interval);
        }
        config
    });
    match otlp_config {
        Some(config) => metrics::install(Some(MetricsConfig::Otlp(config)))
            .map_err(|e| anyhow!("Failed to initialize metrics: {}", e)),
        None => metrics::install(None).map_err(|e| anyhow!("Failed to initialize metrics: {}", e)),
    }
}

/// Run Mountpoint with the given [CliArgs].
pub fn run(client_builder: impl ClientBuilder, args: CliArgs) -> anyhow::Result<()> {
    let successful_mount_msg = format!(
        "{} is mounted at {}",
        args.bucket_description()?,
        args.mount_point.display()
    );

    if args.foreground {
        let _logging = init_logging(args.make_logging_config()).context("failed to initialize logging")?;
        let tokio_handle = start_tokio_runtime()?;
        let otlp_endpoint = args.otlp_endpoint.clone();
        let metrics = init_metrics(&otlp_endpoint, args.otlp_export_interval)?;

        create_pid_file()?;

        // mount file system as a foreground process
        let session = mount(args, client_builder, &metrics, tokio_handle, None)?;

        println!("{successful_mount_msg}");

        session.join().context("failed to join session")?;
    } else {
        // mount file system as a background process

        // create a pipe for interprocess communication.
        // child process will report its status via this pipe.
        let (read_fd, write_fd) = nix::unistd::pipe().context("Failed to create a pipe")?;

        // Prepare logging configuration up front, so the values are shared between the two processes.
        let logging_config = args.make_logging_config();

        // Don't share args across the fork. It should just be plain data, so probably fine to be
        // copy-on-write, but just in case we ever add something more fancy to the struct.
        drop(args);

        // jemalloc turns its background threads off in a forked child, so note whether they are on
        // here and turn them back on in the child, which then runs with the same allocator setup as
        // a foreground mount.
        let jemalloc_background_threads = jemalloc_background_threads_enabled();

        // SAFETY: Child process has full ownership of its resources.
        // There is no shared data between parent and child processes other than logging configuration.
        let pid = unsafe { nix::unistd::fork() };
        match pid.expect("Failed to fork mount process") {
            ForkResult::Child => {
                // Before anything else, so the whole mount process runs with them. Failing to start
                // them fails the mount, as a foreground mount fails to start if jemalloc can't create
                // its first background thread.
                let jemalloc_restored = jemalloc_background_threads.then(enable_jemalloc_background_threads);

                // close unused file descriptor, we only write from this end.
                drop(read_fd);

                // Reports progress and the mount status to the parent. If the child exits before
                // reporting a status, dropping this closes the pipe and the parent reports a failure.
                let reporter = MountProgressReporter::new(write_fd);

                let args = parse_cli_args(false);
                let _logging = init_logging(logging_config).context("failed to initialize logging")?;
                if let Some(Err(e)) = jemalloc_restored {
                    return Err(anyhow!("failed to start background threads: mallctl error code {e}"));
                }
                // Started after the fork, as threads don't survive `fork()`.
                let tokio_handle = start_tokio_runtime()?;
                let otlp_endpoint = args.otlp_endpoint.clone();
                let metrics = init_metrics(&otlp_endpoint, args.otlp_export_interval)?;

                create_pid_file()?;

                // Opened before mounting, so that a failure is reported like any other mount failure.
                let dev_null = File::options()
                    .read(true)
                    .write(true)
                    .open("/dev/null")
                    .context("couldn't open /dev/null")?;

                let session = mount(args, client_builder, &metrics, tokio_handle, Some(&reporter));

                match session {
                    Ok(session) => {
                        // Logging is set up and the mount succeeded, so we can hang up
                        // stdin/out/err now to cleanly daemonize ourselves. They point to /dev/null
                        // rather than being closed, so that files and sockets opened later can't
                        // reuse fds 0-2 and receive writes meant for stderr (e.g. from jemalloc or
                        // a panic). Done before reporting success, so that a failure here fails the mount.
                        nix::unistd::dup2_stdin(&dev_null).context("couldn't redirect stdin")?;
                        nix::unistd::dup2_stdout(&dev_null).context("couldn't redirect stdout")?;
                        nix::unistd::dup2_stderr(&dev_null).context("couldn't redirect stderr")?;
                        drop(dev_null);

                        tracing::trace!("FUSE session created OK, sending message back to parent process");
                        reporter.report_success().context("Failed to write data to the pipe")?;
                        tracing::trace!("message sent back to parent process");

                        session.join().context("failed to join session")?;
                    }
                    Err(e) => {
                        tracing::trace!("FUSE session creation failed, sending message back to parent process");
                        reporter.report_failure().context("Failed to write data to the pipe")?;
                        tracing::trace!("message sent back to parent process");
                        return Err(anyhow!(e));
                    }
                }
            }
            ForkResult::Parent { child } => {
                let _logging = init_logging(logging_config).context("failed to initialize logging")?;

                // close unused file descriptor, we only read from this end.
                drop(write_fd);

                // Each message from the child, including heartbeats sent while it cleans up the
                // cache directory, restarts the timeout.
                let status = MountProgressReader::new(read_fd).wait_for_status();
                match status {
                    Ok(MountStatus::Success) => {
                        println!("{successful_mount_msg}");
                        tracing::debug!("success status flag received from child process")
                    }
                    Ok(MountStatus::Failed) => {
                        nix::sys::wait::waitpid(child, None).context("Failed to wait for child process to exit")?;
                        return Err(anyhow!("Failed to create mount process"));
                    }
                    Ok(MountStatus::TimedOut) => {
                        tracing::error!(
                            "no message from child process for {} seconds, considering it stuck",
                            MOUNT_PROGRESS_TIMEOUT.as_secs(),
                        );
                        // kill child process before returning error.
                        if let Err(e) = nix::sys::signal::kill(child, Signal::SIGTERM) {
                            tracing::error!("Unable to kill hanging child process with SIGTERM: {:?}", e);
                        }
                        return Err(anyhow!(
                            "Timeout while waiting for mount process to be ready: no progress for {} seconds",
                            MOUNT_PROGRESS_TIMEOUT.as_secs()
                        ));
                    }
                    Err(e) => {
                        // The child may still be running, so stop it rather than wait for it to exit.
                        tracing::error!("failed to wait for child process status: {e:#}");
                        if let Err(e) = nix::sys::signal::kill(child, Signal::SIGTERM) {
                            tracing::error!("Unable to kill child process with SIGTERM: {:?}", e);
                        }
                        return Err(e.context("Failed to create mount process"));
                    }
                };
            }
        }
    }

    Ok(())
}

/// Number of worker threads of the Tokio runtime. A small fixed number rather than Tokio's default
/// of one per CPU, as the runtime only runs the client's tasks, which mostly wait on network I/O.
const TOKIO_WORKER_THREADS: usize = 2;

/// Start the multi-thread Tokio runtime that the client's Tokio-based components, such as those
/// built on the AWS SDK for Rust, spawn their tasks on, and return a handle to it. Its threads are
/// named `mp-tokio-<n>`, so they can be told apart in `top -H` and stack dumps.
///
/// The runtime is never shut down: it runs until the process exits. The client can still be in use
/// after the FUSE session ends, as the FUSE worker threads and the background tasks that hold it are
/// not joined, and a runtime that has shut down cancels new tasks and fails timers and I/O.
fn start_tokio_runtime() -> anyhow::Result<Handle> {
    let thread_index = AtomicUsize::new(0);
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(TOKIO_WORKER_THREADS)
        .thread_name_fn(move || {
            let index = thread_index.fetch_add(1, Ordering::Relaxed);
            format!("mp-tokio-{index}")
        })
        .enable_all()
        .build()
        .context("failed to start the Tokio runtime")?;
    let handle = runtime.handle().clone();
    std::mem::forget(runtime);
    Ok(handle)
}

/// Mount the file system. The client's Tokio-based components spawn their tasks through
/// `tokio_handle`. When running in the background, `progress` reports to the parent process.
fn mount(
    args: CliArgs,
    client_builder: impl ClientBuilder,
    metrics: &MetricsSinkHandle,
    tokio_handle: Handle,
    progress: Option<&MountProgressReporter>,
) -> anyhow::Result<FuseSession> {
    // Start the seeding first, so that it runs alongside the rest of the startup.
    sdk_client::seed_random_generator();

    tracing::info!("mount-s3 {}", build_info::FULL_VERSION);
    tracing::debug!("{:?}", args);

    let fuse_session_config = args.fuse_session_config()?;
    let sse = args.server_side_encryption()?;

    let memory_limit = args.memory_limit_setting();
    let client_config = args.client_config(build_info::FULL_VERSION, memory_limit)?;

    // Set up a paged memory pool with the validated read_size_bytes
    let pool = PagedPool::config()
        .with_candidate_sizes([
            CandidateSize::prunable(args.cache_block_size_in_bytes() as usize),
            CandidateSize::prunable(client_config.part_config.read_size_bytes),
            CandidateSize::new(client_config.part_config.write_size_bytes),
        ])
        .with_memory_limit(memory_limit.bytes())
        .with_maintenance_interval(Duration::from_secs(60))
        .build();

    let s3_path = args.s3_path()?;
    let MountClients {
        client,
        metadata_client,
        runtime,
        s3_personality,
    } = client_builder.build(client_config, pool.clone(), &s3_path, args.personality(), tokio_handle)?;

    {
        let client = client.clone();
        metrics.register_poller(move || client.poll_client_metrics());
    }

    let bucket_description = args.bucket_description()?;
    tracing::debug!("using S3 personality {s3_personality:?} for {bucket_description}");

    let filesystem_config = args.filesystem_config(sse.clone(), s3_personality);
    let mut data_cache_config = args.data_cache_config(sse)?;

    let managed_cache_dir = setup_disk_cache_directory(&mut data_cache_config, progress)?;

    tracing::debug!(?fuse_session_config, "creating fuse session");
    let mount_point_path = format!("{}", fuse_session_config.mount_point());

    let superblock = Superblock::new(
        metadata_client,
        s3_path,
        SuperblockConfig {
            cache_config: filesystem_config.cache_config.clone(),
            s3_personality: filesystem_config.s3_personality,
        },
    );

    let mut fuse_session = MountpointConfig::new(fuse_session_config, filesystem_config, data_cache_config)?
        .create_fuse_session(superblock, client, runtime, pool)?;
    tracing::info!("successfully mounted {} at {}", bucket_description, mount_point_path);

    if let Some(managed_cache_dir) = managed_cache_dir {
        fuse_session.run_on_close(Box::new(move || {
            drop(managed_cache_dir);
        }));
    }
    Ok(fuse_session)
}

/// jemalloc's `background_thread` control: a read-write `bool` (see `man jemalloc`).
const JEMALLOC_BACKGROUND_THREAD: &CStr = c"background_thread";

/// Whether jemalloc's background threads are enabled in this process: `false` if they are disabled
/// or jemalloc doesn't support them on this platform.
fn jemalloc_background_threads_enabled() -> bool {
    let mut enabled = false;
    let mut len = size_of::<bool>();
    // SAFETY: the control is a `bool`, and `enabled` and `len` describe a `bool` buffer that
    // outlives the call.
    let ret = unsafe {
        tikv_jemalloc_sys::mallctl(
            JEMALLOC_BACKGROUND_THREAD.as_ptr(),
            (&raw mut enabled).cast(),
            &raw mut len,
            ptr::null_mut(),
            0,
        )
    };
    ret == 0 && enabled
}

/// Enable jemalloc's background threads. jemalloc starts them on demand, up to its configured
/// maximum (`max_background_threads`), which a fork preserves.
///
/// Returns `mallctl`'s error code on failure. The codes are jemalloc's own, which reuse errno
/// values with different meanings (e.g. `EFAULT` if it can't start a thread).
fn enable_jemalloc_background_threads() -> Result<(), c_int> {
    let mut enabled = true;
    // SAFETY: the control is a `bool`, and `enabled` is a `bool` that outlives the call.
    let ret = unsafe {
        tikv_jemalloc_sys::mallctl(
            JEMALLOC_BACKGROUND_THREAD.as_ptr(),
            ptr::null_mut(),
            ptr::null_mut(),
            (&raw mut enabled).cast(),
            size_of::<bool>(),
        )
    };
    match ret {
        0 => Ok(()),
        code => Err(code),
    }
}

/// The clients of a mount, built by a `ClientBuilder`.
pub struct MountClients<Client, Metadata> {
    /// The client for object data.
    pub client: Client,
    /// The client for the superblock's metadata requests.
    pub metadata_client: Metadata,
    /// The runtime of the file system's own tasks.
    pub runtime: Runtime,
    /// The S3 personality of the bucket.
    pub s3_personality: S3Personality,
}

/// Builder for the clients of a mount: an [ObjectClient] for object data, and a [MetadataClient]
/// for the superblock.
pub trait ClientBuilder {
    type Client: ObjectClient + Clone + Send + Sync + 'static;
    type Metadata: MetadataClient + Clone + 'static;

    /// Build new client instances.
    ///
    /// Components of the clients that need Tokio spawn their tasks through `tokio_handle`, on a
    /// multi-thread runtime that runs until the process exits.
    fn build(
        self,
        client_config: ClientConfig,
        pool: PagedPool,
        s3_path: &S3Path,
        personality: Option<S3Personality>,
        tokio_handle: Handle,
    ) -> anyhow::Result<MountClients<Self::Client, Self::Metadata>>;
}

impl<F, C, M> ClientBuilder for F
where
    F: FnOnce(ClientConfig, PagedPool, &S3Path, Option<S3Personality>, Handle) -> anyhow::Result<MountClients<C, M>>,
    C: ObjectClient + Clone + Send + Sync + 'static,
    M: MetadataClient + Clone + 'static,
{
    type Client = C;
    type Metadata = M;

    fn build(
        self,
        client_config: ClientConfig,
        pool: PagedPool,
        s3_path: &S3Path,
        personality: Option<S3Personality>,
        tokio_handle: Handle,
    ) -> anyhow::Result<MountClients<Self::Client, Self::Metadata>> {
        self(client_config, pool, s3_path, personality, tokio_handle)
    }
}

/// Create the real S3 clients.
///
/// The CRT client runs on its own event loop group. The credentials chain both clients sign with
/// and the metadata client's requests run on the Tokio runtime.
pub fn create_s3_client(
    client_config: ClientConfig,
    pool: PagedPool,
    s3_path: &S3Path,
    personality: Option<S3Personality>,
    tokio_handle: Handle,
) -> anyhow::Result<MountClients<S3CrtClient, SdkMetadataClient>> {
    let S3Clients {
        client,
        metadata_client,
    } = tokio_handle
        .block_on(client_config.create_clients(pool, Some(s3_path), tokio_handle.clone()))
        .context("Failed to create S3 client")?;

    let runtime = Runtime::new(client.event_loop_group());
    let s3_personality =
        personality.unwrap_or_else(|| S3Personality::infer_from_bucket(&s3_path.bucket, &client.endpoint_config()));

    Ok(MountClients {
        client,
        metadata_client,
        runtime,
        s3_personality,
    })
}

/// Create the cache directory, removing any directory left over from a previous run.
///
/// Removing a large leftover directory can take minutes. While it runs, `progress` sends heartbeats
/// to the parent process, so the parent doesn't time out waiting for the mount.
fn setup_disk_cache_directory(
    cache_config: &mut DataCacheConfig,
    progress: Option<&MountProgressReporter>,
) -> anyhow::Result<Option<ManagedCacheDir>> {
    let Some(disk_cache_config) = &mut cache_config.disk_cache_config else {
        return Ok(None);
    };
    let cache_key = env_unstable_cache_key();
    // Removing a leftover cache directory can take minutes, so send heartbeats to the parent
    // until it's done. Dropping the heartbeat stops it, including on the error return below.
    let heartbeat = progress.map(MountProgressReporter::start_heartbeat);
    let managed_cache_dir = ManagedCacheDir::new_from_parent_with_cache_key(
        &disk_cache_config.cache_directory,
        cache_key.as_deref(),
        should_cleanup_cache_dir(),
    )
    .context("failed to create cache directory")?;
    drop(heartbeat);
    disk_cache_config.cache_directory = managed_cache_dir.as_path_buf();
    Ok(Some(managed_cache_dir))
}

/// Return if [ManagedCacheDir] should be configured with cleanup disabled or not.
///
/// This allows cache directories to be reused, which is useful for testing/benchmarking.
/// We do not recommend using this configuration option in production and it may be removed at any time without notice.
fn should_cleanup_cache_dir() -> bool {
    const ENV_CONFIG_KEY_NAME: &str = "UNSTABLE_MOUNTPOINT_DISABLE_CACHE_CLEANUP";
    let disable_cleanup =
        std::env::var_os(ENV_CONFIG_KEY_NAME).is_some_and(|x| x.eq_ignore_ascii_case("TRUE") || x == "1");
    if disable_cleanup {
        tracing::warn!("{ENV_CONFIG_KEY_NAME} is set and 'truthy', disabling cache cleanup");
    }
    !disable_cleanup
}

fn env_unstable_cache_key() -> Option<OsString> {
    env::var_os("UNSTABLE_MOUNTPOINT_CACHE_KEY")
}

/// Creates PID file at location specified by env var, writing the PID of the Mountpoint process.
///
/// The written PID may not match the PID visible in your namespace.
/// This can happen, for example, when using it from the host when Mountpoint runs in a container.
///
/// PID file configuration is available for attaching debug tooling to Mountpoint, and may be removed in the future.
fn create_pid_file() -> anyhow::Result<()> {
    const ENV_PID_FILENAME: &str = "UNSTABLE_MOUNTPOINT_PID_FILE";
    if let Some(val) = std::env::var_os(ENV_PID_FILENAME) {
        let pid = std::process::id();
        fs::write(&val, pid.to_string()).context("failed to write PID to file")?;
        tracing::trace!("PID ({pid}) written to file {val:?}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokio_runtime_threads_are_named() {
        let handle = start_tokio_runtime().unwrap();
        let name = handle
            .block_on(handle.spawn(async { std::thread::current().name().map(str::to_owned) }))
            .unwrap();
        assert!(
            name.as_deref().is_some_and(|name| name.starts_with("mp-tokio-")),
            "unexpected thread name {name:?}"
        );
    }
}
