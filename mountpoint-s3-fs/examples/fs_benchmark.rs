use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::time::Instant;

use clap::{Parser, value_parser};
use mountpoint_s3_client::config::{AddressingStyle, RustLogAdapter};
use mountpoint_s3_client::user_agent::UserAgent;
use mountpoint_s3_fs::fuse::S3FuseFilesystem;
use mountpoint_s3_fs::fuse::config::{FuseOptions, FuseSessionConfig, MountPoint};
use mountpoint_s3_fs::fuse::session::FuseSession;
use mountpoint_s3_fs::memory::{CandidateSize, PagedPool};
use mountpoint_s3_fs::prefetch::Prefetcher;
use mountpoint_s3_fs::s3::config::{ClientConfig, PartConfig, Region, S3Clients, TargetThroughputSetting};
use mountpoint_s3_fs::s3::{Bucket, S3Path};
use mountpoint_s3_fs::{Runtime, S3Filesystem, S3FilesystemConfig, Superblock, SuperblockConfig};
use tempfile::tempdir;
use tikv_jemallocator::Jemalloc;
use tokio::runtime::Handle;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::Subscriber;
use tracing_subscriber::util::SubscriberInitExt;

#[cfg(target_os = "linux")]
use std::os::unix::fs::OpenOptionsExt;

#[global_allocator]
static GLOBAL: Jemalloc = Jemalloc;

// Keep in sync with the `mount-s3` binary's jemalloc config, see `mountpoint-s3/src/main.rs`.
#[unsafe(export_name = "_rjem_malloc_conf")]
pub static MALLOC_CONF: &[u8] = b"abort_conf:true,background_thread:true,narenas:32\0";

fn init_tracing_subscriber() {
    RustLogAdapter::try_init().expect("unable to install CRT log adapter");

    let subscriber = Subscriber::builder()
        .with_env_filter(EnvFilter::from_default_env())
        .with_ansi(supports_color::on(supports_color::Stream::Stderr).is_some())
        .with_writer(std::io::stderr)
        .finish();

    subscriber.try_init().expect("unable to install global subscriber");
}

#[derive(Parser, Debug)]
#[clap(about = "Read a single file from a path and ignore its contents.")]
pub struct CliArgs {
    #[clap(help = "S3 bucket to mount")]
    pub bucket: String,

    #[clap(help = "Path to read relative to the mountpoint")]
    pub file_path: PathBuf,

    #[clap(long, help = "AWS region of the bucket", default_value = "us-east-1")]
    pub region: String,

    #[clap(long, help = "Buffer reader capacity in kibibytes", default_value_t = 128)]
    pub buffer_capacity_kb: usize,

    #[clap(long, help = "Open file with O_DIRECT option")]
    pub direct: bool,

    #[clap(
        long,
        help = "Target throughput in gigabits per second",
        value_name = "N",
        value_parser = value_parser!(u64).range(1..),
        alias = "throughput-target-gbps",
    )]
    pub maximum_throughput_gbps: Option<f64>,

    #[clap(long, help = "Number of times to run the benchmark", default_value_t = 1)]
    pub iterations: usize,
}

fn main() -> io::Result<()> {
    init_tracing_subscriber();

    const KB: usize = 1 << 10;
    const MB: usize = 1 << 20;

    let args = CliArgs::parse();

    let file_path = args.file_path;
    let direct = args.direct;

    // The clients' Tokio runtime, leaked so that it runs until the process exits: dropping it would
    // wait for any blocking task still running.
    let tokio_runtime = tokio::runtime::Runtime::new().expect("Failed to build the Tokio runtime");
    let tokio_handle = tokio_runtime.handle().clone();
    std::mem::forget(tokio_runtime);

    let temp_dir = tempdir().expect("Should be able to create temp directory");
    let mountpoint = temp_dir.path();
    let session = mount_file_system(
        mountpoint,
        &args.bucket,
        &args.region,
        args.maximum_throughput_gbps,
        tokio_handle,
    );

    #[cfg(not(target_os = "linux"))]
    if direct {
        panic!("O_DIRECT only supported on Linux");
    }

    for i in 0..args.iterations {
        let file_path = mountpoint.join(&file_path);
        let file = if direct {
            let mut open = OpenOptions::new();
            open.read(true);
            #[cfg(target_os = "linux")]
            open.custom_flags(libc::O_DIRECT);
            open.open(&file_path)?
        } else {
            File::open(&file_path)?
        };
        let mut received_size: u64 = 0;
        let mut op_counter: u64 = 0;

        let start = Instant::now();
        let mut reader = BufReader::with_capacity(args.buffer_capacity_kb * KB, file);
        loop {
            let length = {
                let buffer = reader.fill_buf()?;
                op_counter += 1;
                received_size += buffer.len() as u64;
                buffer.len()
            };
            if length == 0 {
                break;
            }
            reader.consume(length);
        }

        let elapsed = start.elapsed();

        println!(
            "{}: requested {} ops in {:.2}s: {:.2} IOPS",
            i,
            op_counter,
            elapsed.as_secs_f64(),
            (op_counter as f64) / elapsed.as_secs_f64()
        );

        println!(
            "{}: received {} bytes in {:.2}s: {:.2} MiB/s",
            i,
            received_size,
            elapsed.as_secs_f64(),
            (received_size as f64) / elapsed.as_secs_f64() / MB as f64
        );
    }

    drop(session);
    Ok(())
}

fn mount_file_system(
    mountpoint: &Path,
    bucket_name: &str,
    region: &str,
    throughput_target_gbps: Option<f64>,
    tokio_handle: Handle,
) -> FuseSession {
    let part_size = 8 * 1024 * 1024;
    let pool = PagedPool::config()
        .with_candidate_sizes([CandidateSize::new(part_size)])
        .with_minimum_memory_limit()
        .build();
    let throughput_target = match throughput_target_gbps {
        Some(gbps) => TargetThroughputSetting::User { gbps },
        None => TargetThroughputSetting::Default,
    };
    let client_config = ClientConfig {
        region: Region::new_user_specified(region.to_owned()),
        endpoint_url: None,
        addressing_style: AddressingStyle::Automatic,
        dual_stack: false,
        transfer_acceleration: false,
        auth_config: Default::default(),
        requester_pays: false,
        expected_bucket_owner: None,
        throughput_target,
        bind: None,
        part_config: PartConfig::with_part_size(part_size),
        user_agent: UserAgent::new(None),
        tls_config: None,
    };
    // The CRT client reads the objects. The metadata client sends the superblock's requests to the
    // same endpoint, with the same credentials.
    let S3Clients {
        client,
        metadata_client,
    } = tokio_handle
        .block_on(client_config.create_clients(pool.clone(), None, tokio_handle.clone()))
        .expect("Failed to create S3 clients");
    let runtime = Runtime::new(client.event_loop_group());

    let filesystem_config = S3FilesystemConfig {
        read_only: true,
        ..Default::default()
    };

    let s3_path = S3Path::new(
        Bucket::new(bucket_name).expect("invalid bucket name"),
        Default::default(),
    );
    println!(
        "Mounting {} to path {}",
        s3_path.bucket_description(),
        mountpoint.to_str().unwrap()
    );
    let prefetcher_builder = Prefetcher::default_builder(client.clone());
    let superblock = Superblock::new(
        metadata_client,
        s3_path,
        SuperblockConfig {
            cache_config: filesystem_config.cache_config.clone(),
            s3_personality: filesystem_config.s3_personality,
        },
    );
    let fs = S3Filesystem::new(client, prefetcher_builder, pool, runtime, superblock, filesystem_config);

    let options = FuseOptions {
        read_only: true,
        auto_unmount: true,
        ..Default::default()
    };
    let max_threads = 1;
    let config = FuseSessionConfig::new(MountPoint::Directory(mountpoint.to_path_buf()), options, max_threads)
        .expect("should create session config");
    FuseSession::new(S3FuseFilesystem::new(fs, None), config).expect("should have started FUSE session successfully")
}
