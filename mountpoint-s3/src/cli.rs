use std::fmt::Debug;
use std::num::NonZeroU16;
use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context as _, anyhow};
use clap::{ArgGroup, Parser, ValueEnum, value_parser};
use mountpoint_s3_client::config::{AWSCRT_LOG_TARGET, AddressingStyle, S3ClientAuthConfig, TlsConfig};
use mountpoint_s3_client::instance_info::InstanceInfo;
use mountpoint_s3_client::user_agent::UserAgent;
use mountpoint_s3_fs::content_type::ContentTypeDetection;
use mountpoint_s3_fs::data_cache::{CacheLimit, DataCacheConfig, DiskDataCacheConfig, ExpressDataCacheConfig};
use mountpoint_s3_fs::fs::{CacheConfig, ServerSideEncryption, TimeToLive, UploadChecksumAlgorithm};
use mountpoint_s3_fs::fuse::config::{FuseOptions, FuseSessionConfig, MountPoint};
use mountpoint_s3_fs::logging::{LoggingConfig, prepare_log_file_name};
use mountpoint_s3_fs::memory::{MINIMUM_MEM_LIMIT, effective_total_memory};
use mountpoint_s3_fs::s3::config::{ClientConfig, MemoryLimitSetting, PartConfig, TargetThroughputSetting};
use mountpoint_s3_fs::s3::{Bucket, Prefix, S3Path, S3PathError, S3Personality};
use mountpoint_s3_fs::{S3FilesystemConfig, autoconfigure, metrics};

use crate::build_info;

const CLIENT_OPTIONS_HEADER: &str = "Client options";
const MOUNT_OPTIONS_HEADER: &str = "Mount options";
const BUCKET_OPTIONS_HEADER: &str = "Bucket options";
const AWS_CREDENTIALS_OPTIONS_HEADER: &str = "AWS credentials options";
const LOGGING_OPTIONS_HEADER: &str = "Logging options";
const CACHING_OPTIONS_HEADER: &str = "Caching options";
const ADVANCED_OPTIONS_HEADER: &str = "Advanced options";

const MOUNTPOINT_LOG_TARGET: &str = "mountpoint_s3";
const FSTAB_DOCS: &str = "
Alternative fstab style:
  mount-s3 <BUCKET> <DIRECTORY> -o <OPTIONS>

Arguments:
  <BUCKET_NAME>
          Name of bucket, or an S3 URI, to mount
  <DIRECTORY>
          Location to mount bucket at
  <OPTIONS>
          fstab style options. Comma separated list of CLI options, with backslash escapes for commas, backslashes, and double quotes.
          Use of `--` to prefix arguments is not allowed.";

#[derive(Parser, Debug)]
#[clap(
    name = "mount-s3",
    about = "Mountpoint for Amazon S3",
    long_about = "Mountpoint for Amazon S3\n\n\
Learn more in Mountpoint's configuration documentation:\n\
https://github.com/awslabs/mountpoint-s3/blob/main/doc/CONFIGURATION.md",
    version = build_info::FULL_VERSION,
    group(
        ArgGroup::new("cache_group")
            .multiple(true),
    ),
    after_help = FSTAB_DOCS,
)]
pub struct CliArgs {
    #[clap(
        help = "Name of bucket, or an S3 URI, to mount",
        value_parser = parse_bucket_name_or_s3_uri,
    )]
    pub bucket_name: BucketNameOrS3Uri,

    #[clap(
        help = "Directory or FUSE file descriptor to mount the bucket at",
        long_help = "\
Directory or FUSE file descriptor to mount the bucket at.

For directory mount points, the passed path must be an existing directory.

For FUSE file descriptors (Linux-only), it should be of the format `/dev/fd/N`.\
        ",
        value_name = "DIRECTORY"
    )]
    pub mount_point: PathBuf,

    #[clap(
        long,
        help = "Prefix inside the bucket to mount, ending in '/' [default: mount the entire bucket]",
        help_heading = BUCKET_OPTIONS_HEADER
    )]
    pub prefix: Option<Prefix>,

    #[clap(
        long,
        help = "AWS region of the bucket [default: auto-detect region]",
        help_heading = BUCKET_OPTIONS_HEADER
    )]
    pub region: Option<String>,

    #[clap(
        long,
        help = "S3 endpoint URL [default: auto-detect endpoint]",
        help_heading = BUCKET_OPTIONS_HEADER
    )]
    pub endpoint_url: Option<String>,

    #[clap(long, help = "Force path-style addressing", help_heading = BUCKET_OPTIONS_HEADER)]
    pub force_path_style: bool,

    #[clap(long, help = "Use S3 Transfer Acceleration when accessing S3. This must be enabled on the bucket.", help_heading = BUCKET_OPTIONS_HEADER)]
    pub transfer_acceleration: bool,

    #[clap(long, help = "Use dual-stack endpoints when accessing S3", help_heading = BUCKET_OPTIONS_HEADER)]
    pub dual_stack: bool,

    #[clap(long, help = "Set the 'x-amz-request-payer' to 'requester' on S3 requests", help_heading = BUCKET_OPTIONS_HEADER)]
    pub requester_pays: bool,

    #[clap(long, help = "Type of S3 bucket to use [default: inferred from bucket name]", help_heading = BUCKET_OPTIONS_HEADER)]
    pub bucket_type: Option<BucketType>,

    #[clap(
        long,
        help = "Do not sign requests. Credentials will not be loaded if this argument is provided.",
        help_heading = AWS_CREDENTIALS_OPTIONS_HEADER
    )]
    pub no_sign_request: bool,

    #[clap(long, help = "Use a specific profile from your credential file.", help_heading = AWS_CREDENTIALS_OPTIONS_HEADER)]
    pub profile: Option<String>,

    #[clap(
        long,
        help = "Mount file system in read-only mode",
        help_heading = MOUNT_OPTIONS_HEADER
    )]
    pub read_only: bool,

    #[clap(long, help = "Set the storage class for new objects", help_heading = BUCKET_OPTIONS_HEADER)]
    pub storage_class: Option<String>,

    #[clap(
        long,
        help = "Allow delete operations on file system",
        help_heading = MOUNT_OPTIONS_HEADER
    )]
    pub allow_delete: bool,

    #[clap(
        long,
        help = "Allow overwrite operations on file system",
        help_heading = MOUNT_OPTIONS_HEADER
    )]
    pub allow_overwrite: bool,

    #[clap(
        long,
        help = "Enable incremental uploads and support for appending to existing objects",
        help_heading = MOUNT_OPTIONS_HEADER,
    )]
    pub incremental_upload: bool,

    #[clap(long, help = "Automatically unmount on exit", help_heading = MOUNT_OPTIONS_HEADER)]
    pub auto_unmount: bool,

    #[clap(long, help = "Allow root user to access file system", help_heading = MOUNT_OPTIONS_HEADER)]
    pub allow_root: bool,

    #[clap(
        long,
        help = "Allow other users, including root, to access file system",
        help_heading = MOUNT_OPTIONS_HEADER,
        conflicts_with = "allow_root"
    )]
    pub allow_other: bool,

    #[clap(
        long,
        help = "Maximum throughput in Gbps [default: auto-detected on EC2 instances, 10 Gbps elsewhere]",
        value_name = "N",
        value_parser = value_parser!(u64).range(1..),
        help_heading = CLIENT_OPTIONS_HEADER
    )]
    pub maximum_throughput_gbps: Option<u64>,

    #[clap(
        long,
        help = "Maximum number of FUSE daemon threads",
        value_name = "N",
        default_value = "16",
        value_parser = value_parser!(u64).range(1..),
        help_heading = CLIENT_OPTIONS_HEADER
    )]
    pub max_threads: u64,

    #[clap(
        long,
        help = "Limit S3 client event loop threads to at most N without increasing the default",
        value_name = "N",
        help_heading = CLIENT_OPTIONS_HEADER
    )]
    pub max_event_loop_threads: Option<NonZeroU16>,

    #[clap(
        long,
        help = "Maximum memory usage target [default: 95% of total (or cgroup-limited) memory, minimum: 512 MiB]",
        long_help = "\
Target for Mountpoint's total memory usage, in MiB.

Mountpoint manages the memory used to buffer reads and writes to stay within this target but it is
not a guaranteed limit. Lowering it may reduce throughput and increase latency. The target caps how
many files can be open for writing at the same time. Once that cap is reached, opening a file for
writing fails with ENOMEM.

Defaults to 95% of total (or cgroup-limited) memory.\
        ",
        value_name = "MiB",
        value_parser = value_parser!(u64).range(512..),
        help_heading = CLIENT_OPTIONS_HEADER
    )]
    pub memory_target: Option<u64>,

    #[clap(
        long,
        help = "Part size for multi-part GET and PUT in bytes",
        default_value = "8388608",
        value_name = "SIZE",
        value_parser = value_parser!(u64).range(1..usize::MAX as u64),
        help_heading = CLIENT_OPTIONS_HEADER
    )]
    pub part_size: u64,

    #[clap(
        long,
        help = "Part size for GET in bytes [default: 8388608]",
        value_name = "SIZE",
        value_parser = value_parser!(u64).range(1..usize::MAX as u64),
        help_heading = CLIENT_OPTIONS_HEADER,
        conflicts_with = "part_size",
    )]
    pub read_part_size: Option<u64>,

    #[clap(
        long,
        help = "Part size for multi-part PUT in bytes [default: 8388608]",
        value_name = "SIZE",
        value_parser = value_parser!(u64).range(1..usize::MAX as u64),
        help_heading = CLIENT_OPTIONS_HEADER,
        conflicts_with = "part_size",
    )]
    pub write_part_size: Option<u64>,

    #[clap(
        long,
        env = "AWS_CA_BUNDLE",
        help = "The CA certificate bundle used to verify HTTPS connections.",
        long_help = "\
The CA certificate bundle used to verify HTTPS connections made by Mountpoint.

When set, this bundle is used in place of the operating-system default trust \
store.\
        ",
        value_name = "PATH",
        help_heading = CLIENT_OPTIONS_HEADER,
    )]
    pub ca_bundle: Option<PathBuf>,

    #[clap(
        long,
        help = "Owner UID [default: current user's UID]",
        value_parser = value_parser!(u32).range(1..),
        help_heading = MOUNT_OPTIONS_HEADER
    )]
    pub uid: Option<u32>,

    #[clap(
        long,
        help = "Owner GID [default: current user's GID]",
        value_parser = value_parser!(u32).range(1..),
        help_heading = MOUNT_OPTIONS_HEADER
    )]
    pub gid: Option<u32>,

    #[clap(
        long,
        help = "Directory permissions [default: 0755]",
        value_parser = parse_perm_bits,
        help_heading = MOUNT_OPTIONS_HEADER
    )]
    pub dir_mode: Option<u16>,

    #[clap(
        long,
        help = "File permissions [default: 0644]",
        value_parser = parse_perm_bits,
        help_heading = MOUNT_OPTIONS_HEADER
    )]
    pub file_mode: Option<u16>,

    #[clap(short, long, help = "Run as foreground process")]
    pub foreground: bool,

    #[clap(
        long,
        help = "Account ID of the expected bucket owner. \
            If the bucket is owned by a different account, S3 requests fail with an access denied error.",
        help_heading = BUCKET_OPTIONS_HEADER,
        value_name = "AWS_ACCOUNT_ID"
    )]
    pub expected_bucket_owner: Option<String>,

    #[clap(
        short,
        long,
        help = "Write log files to a directory [default: logs written to syslog]",
        help_heading = LOGGING_OPTIONS_HEADER,
        value_name = "DIRECTORY",
    )]
    pub log_directory: Option<PathBuf>,

    #[clap(long, help = "Enable logging of summarized performance metrics", help_heading = LOGGING_OPTIONS_HEADER)]
    pub log_metrics: bool,

    #[clap(
        long,
        help = "OTLP endpoint for publishing metrics",
        help_heading = LOGGING_OPTIONS_HEADER,
        value_name = "ENDPOINT"
    )]
    pub otlp_endpoint: Option<String>,

    #[clap(
        long,
        help = "OTLP metrics export interval in seconds [default: 60]",
        help_heading = LOGGING_OPTIONS_HEADER,
        value_name = "SECONDS",
        value_parser = value_parser!(u64).range(1..),
        requires = "otlp_endpoint"
    )]
    pub otlp_export_interval: Option<u64>,

    #[clap(short, long, help = "Enable debug logging for Mountpoint", help_heading = LOGGING_OPTIONS_HEADER)]
    pub debug: bool,

    #[clap(long, help = "Enable debug logging for AWS Common Runtime", help_heading = LOGGING_OPTIONS_HEADER)]
    pub debug_crt: bool,

    #[clap(
        long,
        help = "Disable all logging. You will still see stdout messages.",
        help_heading = LOGGING_OPTIONS_HEADER,
        conflicts_with_all(["log_directory", "debug", "debug_crt", "log_metrics"])
    )]
    pub no_log: bool,

    #[clap(
        long,
        help = "Enable caching of object content to the given directory and set metadata TTL to 60 seconds",
        help_heading = CACHING_OPTIONS_HEADER,
        value_name = "DIRECTORY",
        group = "cache_group",
    )]
    pub cache: Option<PathBuf>,

    #[clap(
        long,
        help = "Time-to-live (TTL) for cached metadata in seconds [default: minimal, or 60 seconds if --cache is set]",
        value_name = "SECONDS|indefinite|minimal",
        help_heading = CACHING_OPTIONS_HEADER,
    )]
    pub metadata_ttl: Option<TimeToLive>,

    #[clap(
        long,
        help = "Time-to-live (TTL) for cached negative entries in seconds [default: same as metadata TTL]",
        value_name = "SECONDS|indefinite|minimal",
        help_heading = CACHING_OPTIONS_HEADER,
    )]
    pub negative_metadata_ttl: Option<TimeToLive>,

    #[clap(
        long,
        help = "Maximum size of the cache directory in MiB [default: preserve 5% of available space]",
        value_name = "MiB",
        value_parser = value_parser!(u64),
        help_heading = CACHING_OPTIONS_HEADER,
        requires = "cache",
    )]
    pub max_cache_size: Option<u64>,

    #[cfg(feature = "block_size")]
    #[clap(
        long,
        help = "Size of a cache block in KiB [Default: 1024 (1 MiB)]",
        help_heading = CACHING_OPTIONS_HEADER,
        value_name = "KiB",
        requires = "cache_group",
    )]
    pub cache_block_size: Option<u64>,

    #[clap(
        long,
        help = "Enable caching of object content to the specified bucket on S3 Express One Zone (same region only)",
        help_heading = CACHING_OPTIONS_HEADER,
        value_name = "BUCKET",
        group = "cache_group",
        value_parser = parse_bucket_name_or_s3_uri,
    )]
    pub cache_xz: Option<BucketNameOrS3Uri>,

    #[clap(
        long,
        help = "Configure a string to be prepended to the 'User-Agent' HTTP request header for all S3 requests",
        value_name = "PREFIX",
        help_heading = ADVANCED_OPTIONS_HEADER,
    )]
    pub user_agent_prefix: Option<String>,

    #[clap(
        long,
        help = "Server-side encryption algorithm to use when uploading new objects",
        help_heading = BUCKET_OPTIONS_HEADER,
        value_parser = clap::builder::PossibleValuesParser::new(["aws:kms", "aws:kms:dsse", "AES256"]))]
    pub sse: Option<String>,

    #[clap(
        long,
        help = "AWS Key Management Service (KMS) key ARN to use with KMS server-side encryption when uploading new objects. Key ID, Alias and Alias ARN are all not supported.",
        help_heading = BUCKET_OPTIONS_HEADER,
        requires = "sse",
        value_parser = parse_kms_key_arn,
        value_name = "AWS_KMS_KEY_ARN",
    )]
    pub sse_kms_key_id: Option<String>,

    #[clap(
        long,
        help = "Checksum algorithm to use for S3 uploads [default: crc32c]",
        help_heading = BUCKET_OPTIONS_HEADER,
        value_name = "ALGORITHM",
    )]
    pub upload_checksums: Option<UploadChecksums>,

    #[clap(
        long,
        help = "Automatically infer the Content-Type of uploaded objects from their file extension. Content-Type is not updated on rename.",
        help_heading = BUCKET_OPTIONS_HEADER,
    )]
    pub infer_content_type: bool,

    #[clap(
        long,
        help = "One or more network interfaces for Mountpoint to use when accessing S3. Requires Linux 5.7+ or running as root. This feature is a work-in-progress.",
        help_heading = CLIENT_OPTIONS_HEADER,
        value_name = "NETWORK_INTERFACE",
    )]
    pub bind: Option<Vec<String>>,

    #[clap(skip)]
    pub is_fstab: bool,
}

#[derive(Debug, Clone, Copy)]
pub enum BucketType {
    GeneralPurpose,
    Directory,
}

impl BucketType {
    pub fn to_personality(self) -> S3Personality {
        match self {
            Self::GeneralPurpose => S3Personality::Standard,
            Self::Directory => S3Personality::ExpressOneZone,
        }
    }
}

impl ValueEnum for BucketType {
    fn value_variants<'a>() -> &'a [Self] {
        &[Self::GeneralPurpose, Self::Directory]
    }

    fn to_possible_value(&self) -> Option<clap::builder::PossibleValue> {
        match self {
            Self::GeneralPurpose => Some(clap::builder::PossibleValue::new("general-purpose")),
            Self::Directory => Some(clap::builder::PossibleValue::new("directory")),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum UploadChecksums {
    Crc32c,
    Crc64nvme,
    Off,
}

impl ValueEnum for UploadChecksums {
    fn value_variants<'a>() -> &'a [Self] {
        &[Self::Crc32c, Self::Crc64nvme, Self::Off]
    }

    fn to_possible_value(&self) -> Option<clap::builder::PossibleValue> {
        match self {
            Self::Crc32c => Some(clap::builder::PossibleValue::new("crc32c")),
            Self::Crc64nvme => Some(clap::builder::PossibleValue::new("crc64nvme")),
            Self::Off => Some(clap::builder::PossibleValue::new("off")),
        }
    }
}

impl CliArgs {
    fn addressing_style(&self) -> AddressingStyle {
        if self.force_path_style {
            AddressingStyle::Path
        } else {
            AddressingStyle::Automatic
        }
    }

    pub fn s3_path(&self) -> anyhow::Result<S3Path> {
        let prefix = self.prefix.as_ref().cloned().unwrap_or_default();
        let s3path = match self.bucket_name.clone() {
            BucketNameOrS3Uri::S3Uri(s3uri) => {
                if prefix.as_str().is_empty() {
                    s3uri
                } else {
                    return Err(anyhow!("explicit prefix option not allowed with S3 URI"));
                }
            }
            BucketNameOrS3Uri::BucketName(bucket_name) => S3Path::new(bucket_name, prefix),
        };
        Ok(s3path)
    }

    pub fn memory_limit_setting(&self) -> MemoryLimitSetting {
        if let Some(memory_target) = self.memory_target {
            return MemoryLimitSetting::User(memory_target as usize * 1024 * 1024);
        }

        let default = (effective_total_memory() as f64 * 0.95) as usize;
        MemoryLimitSetting::Default(default.max(MINIMUM_MEM_LIMIT))
    }

    fn upload_checksum_algorithm(&self, s3_personality: S3Personality) -> Option<UploadChecksumAlgorithm> {
        // Written in this awkward way to force us to update it if we add new checksum types
        match self.upload_checksums {
            Some(UploadChecksums::Crc32c) => Some(UploadChecksumAlgorithm::Crc32c),
            Some(UploadChecksums::Crc64nvme) => Some(UploadChecksumAlgorithm::Crc64nvme),
            Some(UploadChecksums::Off) => None,
            None => {
                // Default to CRC32C if supported
                if s3_personality.supports_additional_checksums() {
                    Some(UploadChecksumAlgorithm::Crc32c)
                } else {
                    tracing::info!("disabling upload checksums because target S3 personality does not support them");
                    None
                }
            }
        }
    }

    pub fn filesystem_config(&self, sse: ServerSideEncryption, s3_personality: S3Personality) -> S3FilesystemConfig {
        let mut filesystem_config = S3FilesystemConfig::default();
        if let Some(uid) = self.uid {
            filesystem_config.uid = uid;
        }
        if let Some(gid) = self.gid {
            filesystem_config.gid = gid;
        }
        if let Some(dir_mode) = self.dir_mode {
            filesystem_config.dir_mode = dir_mode;
        }
        if let Some(file_mode) = self.file_mode {
            filesystem_config.file_mode = file_mode;
        }
        filesystem_config.storage_class = self.storage_class.clone();
        filesystem_config.read_only = self.read_only;
        filesystem_config.allow_delete = self.allow_delete;
        filesystem_config.allow_overwrite = self.allow_overwrite;
        filesystem_config.incremental_upload = self.incremental_upload;
        filesystem_config.s3_personality = s3_personality;
        filesystem_config.server_side_encryption = sse;
        filesystem_config.cache_config = self.cache_config();
        filesystem_config.upload_checksum_algorithm = self.upload_checksum_algorithm(s3_personality);
        filesystem_config.content_type_detection = if self.infer_content_type {
            ContentTypeDetection::Auto
        } else {
            ContentTypeDetection::Disabled
        };
        filesystem_config
    }

    pub fn cache_block_size_in_bytes(&self) -> u64 {
        #[cfg(feature = "block_size")]
        if let Some(kib) = self.cache_block_size {
            return kib * 1024;
        }
        1024 * 1024 // 1 MiB block size - default for disk cache and for express cache
    }

    fn cache_config(&self) -> CacheConfig {
        let mut metadata_cache_ttl = self.metadata_ttl.unwrap_or_else(|| {
            if self.cache.is_some() || self.cache_xz.is_some() {
                // When the data cache is enabled, use 1min as metadata-ttl.
                TimeToLive::Duration(Duration::from_secs(60))
            } else {
                TimeToLive::Minimal
            }
        });
        if matches!(metadata_cache_ttl, TimeToLive::Duration(Duration::ZERO)) {
            const ZERO_TTL_WARNING: &str = "The '--metadata-ttl 0' setting is no longer supported, is now interpreted as 'minimal', and will be removed in a future release. Use '--metadata-ttl minimal' instead";
            tracing::warn!("{}", ZERO_TTL_WARNING);
            if !self.foreground {
                // Ensure warning is visible even when not redirecting logs to stdout.
                use owo_colors::{OwoColorize, Stream::Stderr, Style};
                eprintln!(
                    "{}: {}",
                    "warning".if_supports_color(Stderr, |text| text.style(Style::new().yellow().bold())),
                    ZERO_TTL_WARNING
                );
            }
            metadata_cache_ttl = TimeToLive::Minimal;
        }
        tracing::trace!("using metadata TTL setting {metadata_cache_ttl:?}");
        let mut cache_config = CacheConfig::new(metadata_cache_ttl);
        if let Some(negative_cache_ttl) = self.negative_metadata_ttl {
            cache_config = cache_config.with_negative_metadata_ttl(negative_cache_ttl);
        }
        cache_config
    }

    fn cache_express_bucket_name(&self) -> Option<S3Path> {
        let bucket_name = self.cache_xz.to_owned()?;
        let s3path = match bucket_name {
            BucketNameOrS3Uri::BucketName(bucket_name) => S3Path::new(bucket_name, Prefix::empty()),
            BucketNameOrS3Uri::S3Uri(s3_uri) => s3_uri,
        };
        Some(s3path)
    }

    fn express_data_cache_config(&self, sse: ServerSideEncryption) -> anyhow::Result<Option<ExpressDataCacheConfig>> {
        match self.cache_express_bucket_name() {
            Some(express_path) => {
                if !express_path.prefix.as_str().is_empty() {
                    return Err(anyhow!("cache-xz argument must not contain a prefix"));
                }
                let bucket_name = &self.s3_path()?.bucket;
                let express_bucket_name = express_path.bucket.as_str();
                let config = ExpressDataCacheConfig::new(express_bucket_name, bucket_name)
                    .block_size(self.cache_block_size_in_bytes())
                    .sse(sse);
                Ok(Some(config))
            }
            None => Ok(None),
        }
    }

    fn disk_data_cache_config(&self) -> Option<DiskDataCacheConfig> {
        let path = self.cache.as_ref()?;
        let cache_limit = match self.max_cache_size {
            // Fallback to no data cache.
            Some(0) => return None,
            Some(max_size_in_mib) => CacheLimit::TotalSize {
                max_size: (max_size_in_mib * 1024 * 1024) as usize,
            },
            None => CacheLimit::default(),
        };
        let cache_config = DiskDataCacheConfig {
            cache_directory: path.clone(),
            block_size: self.cache_block_size_in_bytes(),
            limit: cache_limit,
        };
        Some(cache_config)
    }

    pub fn data_cache_config(&self, sse: ServerSideEncryption) -> anyhow::Result<DataCacheConfig> {
        let disk_cache_config = self.disk_data_cache_config();
        let express_cache_config = self.express_data_cache_config(sse)?;
        match (&disk_cache_config, &express_cache_config) {
            (None, Some(_)) => {
                tracing::trace!("using S3 Express One Zone bucket as a cache for object content");
            }
            (Some(_), None) => {
                tracing::trace!("using local disk as a cache for object content");
            }
            (Some(_), Some(_)) => {
                tracing::trace!("using both local disk and S3 Express One Zone bucket as a cache for object content");
            }
            _ => {
                tracing::trace!("using no cache");
            }
        }
        Ok(DataCacheConfig {
            disk_cache_config,
            express_cache_config,
        })
    }

    /// The server-side encryption configuration.
    ///
    /// Disallow specifying `--sse-kms-key-id` when `--sse=AES256` as this is not allowed by the S3 API.
    pub fn server_side_encryption(&self) -> anyhow::Result<ServerSideEncryption> {
        if self.sse_kms_key_id.is_some() && self.sse.as_deref() == Some("AES256") {
            return Err(anyhow!("--sse-kms-key-id can not be used with --sse AES256"));
        }
        Ok(ServerSideEncryption::new(self.sse.clone(), self.sse_kms_key_id.clone()))
    }

    /// Generates a logging configuration based on the CLI arguments.
    ///
    /// This includes random string generation which can change with each invocation,
    /// so once created the [LoggingConfig] should be cloned if another owned copy is required.
    pub fn make_logging_config(&self) -> LoggingConfig {
        let default_filter = if self.no_log {
            String::from("off")
        } else {
            let mut filter = if self.debug {
                String::from("debug")
            } else {
                format!("warn,{MOUNTPOINT_LOG_TARGET}=info")
            };
            let crt_verbosity = if self.debug_crt { "debug" } else { "off" };
            filter.push_str(&format!(",{AWSCRT_LOG_TARGET}={crt_verbosity}"));
            // Only turn off metrics if neither --log-metrics nor --debug is set.
            // In debug mode, we want to see all available information including metrics.
            if !self.log_metrics && !self.debug {
                filter.push_str(&format!(",{}=off", metrics::TARGET_NAME));
            }
            filter
        };

        let log_file = self.log_directory.as_ref().map(|dir| prepare_log_file_name(dir));

        LoggingConfig {
            log_file,
            log_to_stdout: self.foreground,
            default_filter,
        }
    }

    /// Human-readable description of the bucket being mounted
    pub fn bucket_description(&self) -> anyhow::Result<String> {
        let s3_path = self.s3_path()?;
        Ok(s3_path.bucket_description())
    }

    fn clone_fd_from_env(&self) -> bool {
        std::env::var("UNSTABLE_MOUNTPOINT_CLONE_FUSE_FD")
            .map(|v| v.to_lowercase() == "true")
            .unwrap_or(false)
    }

    pub fn fuse_session_config(&self) -> anyhow::Result<FuseSessionConfig> {
        let mount_point = MountPoint::new(&self.mount_point).context("Failed to create mount point")?;
        let fuse_options = FuseOptions {
            read_only: self.read_only,
            auto_unmount: self.auto_unmount,
            allow_root: self.allow_root,
            allow_other: self.allow_other,
            clone_fd: self.clone_fd_from_env(),
        };
        FuseSessionConfig::new(mount_point, fuse_options, self.max_threads as usize)
    }

    fn user_agent(&self, instance_info: &InstanceInfo, version: &str) -> UserAgent {
        let user_agent_prefix = if let Some(custom_prefix) = &self.user_agent_prefix {
            format!("{custom_prefix} mountpoint-s3/{version}")
        } else {
            format!("mountpoint-s3/{version}")
        };
        let mut user_agent = UserAgent::new_with_instance_info(Some(user_agent_prefix), instance_info);
        if self.read_only {
            user_agent.value("mp-readonly");
        }
        if self.is_fstab {
            user_agent.value("mp-fstab");
        }
        match (&self.cache, self.cache_express_bucket_name()) {
            (None, None) => (),
            (None, Some(_)) => {
                user_agent.key_value("mp-cache", "shared");
            }
            (Some(_), None) => {
                user_agent.key_value("mp-cache", "local");
            }
            (Some(_), Some(_)) => {
                user_agent.key_values("mp-cache", &["shared", "local"]);
            }
        }
        if let Some(ttl) = self.metadata_ttl {
            user_agent.key_value("mp-cache-ttl", &ttl.to_string());
        }
        if let Some(interfaces) = &self.bind {
            user_agent.key_value("mp-nw-interfaces", &interfaces.len().to_string());
        }
        if self.otlp_endpoint.is_some() {
            user_agent.value("mp-otlp");
        }
        user_agent
    }

    fn throughput_target_gbps(&self, instance_info: &InstanceInfo) -> TargetThroughputSetting {
        let throughput_target_gbps = self.maximum_throughput_gbps.map(|t| TargetThroughputSetting::User { gbps: t as f64 }).unwrap_or_else(|| {
            match autoconfigure::network_throughput(instance_info) {
                Ok(throughput) => TargetThroughputSetting::Instance { gbps: throughput },
                Err(e) => {
                    tracing::warn!(
                        "failed to detect network throughput. Using {} gbps as throughput. \
                        Use --maximum-throughput-gbps CLI flag to configure a target throughput appropriate for the instance. Detection failed due to: {:?}",
                        TargetThroughputSetting::DEFAULT_TARGET_THROUGHPUT_GBPS,
                        e,
                        );
                    TargetThroughputSetting::Default
                }
            }
        });
        tracing::info!("target network throughput {} Gbps", throughput_target_gbps.value());
        throughput_target_gbps
    }

    pub fn personality(&self) -> Option<S3Personality> {
        self.bucket_type.map(|bucket_type| bucket_type.to_personality())
    }

    fn part_config(&self) -> PartConfig {
        PartConfig::with_read_write_sizes(
            self.read_part_size.unwrap_or(self.part_size) as usize,
            self.write_part_size.unwrap_or(self.part_size) as usize,
        )
    }

    fn auth_config(&self) -> S3ClientAuthConfig {
        if self.no_sign_request {
            S3ClientAuthConfig::NoSigning
        } else if let Some(profile_name) = self.profile.clone() {
            S3ClientAuthConfig::Profile(profile_name)
        } else {
            S3ClientAuthConfig::Default
        }
    }

    pub fn client_config(&self, version: &str, memory_limit: MemoryLimitSetting) -> anyhow::Result<ClientConfig> {
        let instance_info = InstanceInfo::new();
        let user_agent = self.user_agent(&instance_info, version);
        let throughput_target = self.throughput_target_gbps(&instance_info);
        let region = autoconfigure::get_region(&instance_info, self.region.clone());

        Ok(ClientConfig {
            region,
            endpoint_url: self.endpoint_url.clone(),
            addressing_style: self.addressing_style(),
            dual_stack: self.dual_stack,
            transfer_acceleration: self.transfer_acceleration,
            auth_config: self.auth_config(),
            requester_pays: self.requester_pays,
            expected_bucket_owner: self.expected_bucket_owner.clone(),
            throughput_target,
            max_event_loop_threads: self.max_event_loop_threads,
            bind: self.bind.clone(),
            part_config: self.part_config().validate(memory_limit)?,
            user_agent,
            tls_config: self
                .ca_bundle
                .clone()
                .map(|p| TlsConfig::new().with_trust_store_path(p)),
        })
    }
}

fn parse_perm_bits(perm_bit_str: &str) -> Result<u16, anyhow::Error> {
    let perm = u16::from_str_radix(perm_bit_str, 8).map_err(|_| anyhow!("must be a valid octal number"))?;
    if perm > 0o777 {
        Err(anyhow!("only user/group/other permissions are supported"))
    } else {
        Ok(perm)
    }
}

/// Validate a kms-key-id CLI parameter. Currently, Mountpoint only supports KMS Key ARNs.
fn parse_kms_key_arn(kms_key_arn: &str) -> anyhow::Result<String> {
    if kms_key_arn.starts_with("arn:") && kms_key_arn.contains(":key") {
        Ok(kms_key_arn.to_owned())
    } else {
        Err(anyhow!(
            "KMS Key ARN is only accepted as a key identifier, Key Alias ARN is not accepted"
        ))
    }
}

#[derive(Debug, Clone)]
pub enum BucketNameOrS3Uri {
    BucketName(Bucket),
    S3Uri(S3Path),
}

fn parse_bucket_name_or_s3_uri(bucket_name_or_uri: &str) -> Result<BucketNameOrS3Uri, S3PathError> {
    if bucket_name_or_uri.starts_with("s3://") {
        Ok(BucketNameOrS3Uri::S3Uri(S3Path::parse_s3_uri(bucket_name_or_uri)?))
    } else {
        Ok(BucketNameOrS3Uri::BucketName(Bucket::new(
            bucket_name_or_uri.to_owned(),
        )?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;

    #[test_case("s3://bucket--eun1-az1--x-s3", true; "s3:// example bucket")]
    #[test_case("s3://bucket--eun1-az1--x-s3/", true; "s3:// example bucket with empty prefix")]
    #[test_case("bucket--eun1-az1--x-s3", true; "raw example bucket")]
    #[test_case("bucket--eun1-az1--x-s3/", false; "raw example bucket with /")]
    #[test_case("s3://bucket--eun1-az1--x-s3/prefix", false; "s3:// example bucket with invalid prefix")]
    #[test_case("s3://bucket--eun1-az1--x-s3/prefix/", false; "s3:// example bucket with prefix (prefixes not allowed)")]
    fn validate_s3_express_cache_bucket_name(bucket_name: &str, valid: bool) {
        fn _parse_cli_args(bucket_name: &str) -> Option<()> {
            let cli_args =
                CliArgs::try_parse_from(["mount-s3", "bucket", "test/location", "--cache-xz", bucket_name]).ok()?;
            let sse = cli_args.server_side_encryption().unwrap();
            let _express_data_cache_config = cli_args.express_data_cache_config(sse).ok()??;
            Some(())
        }
        assert_eq!(
            valid,
            _parse_cli_args(bucket_name).is_some(),
            "bucket_name: {bucket_name}, expected: {valid}"
        );
    }

    #[test_case("s3://bucket", Ok(("bucket".to_string(), "".to_string())); "s3:// example bucket")]
    #[test_case("s3://bucket/", Ok(("bucket".to_string(), "".to_string())); "s3:// example bucket with empty prefix")]
    #[test_case("bucket", Ok(("bucket".to_string(), "".to_string())); "raw example bucket")]
    #[test_case("arn:aws:s3::00000000:accesspoint/s3-bucket-test.mrap", Ok(("arn:aws:s3::00000000:accesspoint/s3-bucket-test.mrap".to_string(), "".to_string())); "ARN example")]
    #[test_case("arn:aws:s3-outposts:us-east-1:555555555555:outpost/outpost-id/accesspoint/accesspoint-name", Ok(("arn:aws:s3-outposts:us-east-1:555555555555:outpost/outpost-id/accesspoint/accesspoint-name".to_string(), "".to_string())); "S3 outpost accesspoint ARN")]
    #[test_case("s3://arn:aws:s3-outposts:us-east-1:555555555555:outpost/outpost-id/accesspoint/accesspoint-name", Err("the bucket must have a valid name (only letters, numbers, . and -). ARNs are not supported in s3:// URIs".to_string()); "S3 URI with ARN without trailing slash")]
    #[test_case("s3://arn:aws:s3-outposts:us-east-1:555555555555:outpost/outpost-id/accesspoint/accesspoint-name/", Err("the bucket must have a valid name (only letters, numbers, . and -). ARNs are not supported in s3:// URIs".to_string()); "S3 URI with ARN")]
    #[test_case("s3://bucket/prefix/", Ok(("bucket".to_string(), "prefix/".to_string())); "s3:// example bucket with prefix")]
    #[test_case("s3://bucket/prefix", Err("invalid bucket prefix".to_string()); "s3:// example bucket with prefix with missing delimeter")]
    fn validate_bucket_path(bucket_name: &str, expected_path: Result<(String, String), String>) {
        fn get_err(bucket_name: &str) -> Result<(String, String), anyhow::Error> {
            let cli_args = CliArgs::try_parse_from(["mount-s3", bucket_name, "test/location"])?;
            cli_args
                .s3_path()
                .map(|path| (path.bucket.to_string(), path.prefix.as_str().to_string()))
        }
        let s3_path = get_err(bucket_name);
        match (s3_path, expected_path) {
            (Ok(s3_path), Ok(expected_path)) => {
                assert_eq!(
                    expected_path, s3_path,
                    "bucket_name: {s3_path:?}, expected: {expected_path:?}",
                );
            }
            (Err(err), Err(should_contain)) => {
                assert!(
                    format!("{err:#}").contains(&should_contain),
                    "Actual error `{err:#}` does not contain string {should_contain:?}"
                )
            }
            (s3_path, expected_path) => {
                panic!("bucket_name: {s3_path:?}, expected: {expected_path:?}");
            }
        }
    }

    // https://docs.aws.amazon.com/kms/latest/developerguide/concepts.html#key-id
    #[test_case("arn:aws:kms:eu-west-1:151381207180:key/dabe1478-fe48-47ca-b6f8-ca044b643a82", true; "KMS Key ARN")]
    #[test_case("arn:aws:kms:us-west-2:111122223333:key/mrk-1234abcd12ab34cd56ef1234567890ab", true; "Multi-region KMS Key ARN")]
    #[test_case("", false; "empty")]
    #[test_case("1234abcd-12ab-34cd-56ef-1234567890ab", false; "KMS Key ID")]
    #[test_case("mrk-1234abcd12ab34cd56ef1234567890ab", false; "Multi-region KMS Key ID")]
    #[test_case("alias/ExampleAlias", false; "KMS Key alias name")]
    #[test_case("arn:aws:kms:us-west-2:111122223333:alias/ExampleAlias", false; "KMS Key alias ARN")]
    fn test_parse_kms_key_arn(kms_key_id: &str, valid: bool) {
        let parsed = parse_kms_key_arn(kms_key_id);
        if valid {
            assert_eq!(parsed.expect("valid kms key identifier"), kms_key_id);
        } else {
            parsed.expect_err("invalid kms key identifier");
        }
    }

    #[test]
    fn parse_infer_content_type_flag() {
        let cli_args = CliArgs::try_parse_from(["mount-s3", "bucket", "test/location", "--infer-content-type"])
            .expect("new content type flag should parse");

        assert!(cli_args.infer_content_type);
        let filesystem_config = cli_args.filesystem_config(ServerSideEncryption::default(), S3Personality::Standard);
        assert_eq!(filesystem_config.content_type_detection, ContentTypeDetection::Auto);
    }

    #[test]
    fn event_loop_thread_limit_is_optional() {
        let args = CliArgs::try_parse_from(["mount-s3", "bucket", "test/location"]).unwrap();
        assert_eq!(args.max_event_loop_threads, None);
    }

    #[test_case(1)]
    #[test_case(u16::MAX)]
    fn event_loop_thread_limit_caps_the_client_default(limit: u16) {
        use mountpoint_s3_client::config::EventLoopGroup;
        use mountpoint_s3_fs::memory::{CandidateSize, PagedPool};

        let args = CliArgs::try_parse_from([
            "mount-s3",
            "bucket",
            "test/location",
            "--region",
            "us-east-1",
            "--no-sign-request",
            "--maximum-throughput-gbps",
            "10",
            "--max-event-loop-threads",
            &limit.to_string(),
        ])
        .unwrap();
        let memory = args.memory_limit_setting();
        let config = args.client_config("test", memory).unwrap();
        assert_eq!(config.max_event_loop_threads, NonZeroU16::new(limit));
        let pool = PagedPool::config()
            .with_candidate_sizes([CandidateSize::new(config.part_config.read_size_bytes)])
            .with_memory_limit(memory.bytes())
            .build();
        let client = config.create_client(pool, None).unwrap();
        let expected = limit.min(EventLoopGroup::default_loop_count());
        assert_eq!(client.event_loop_group().get_loop_count(), usize::from(expected));
    }

    #[test]
    fn ca_bundle_flag_threads_through_to_client_config() {
        let ca = PathBuf::from("/some/path/flag-ca.pem");
        let cli_args = CliArgs::try_parse_from([
            "mount-s3",
            "bucket",
            "test/location",
            "--ca-bundle",
            ca.to_str().unwrap(),
        ])
        .expect("parse succeeds");

        let memory_limit = cli_args.memory_limit_setting();
        let tls = cli_args
            .client_config("test", memory_limit)
            .expect("client config should build")
            .tls_config
            .expect("Some");
        assert_eq!(tls.trust_store_path.as_deref(), Some(ca.as_path()));
    }

    #[test_case("crc32c", S3Personality::Standard, Some(UploadChecksumAlgorithm::Crc32c); "crc32c flag")]
    #[test_case("crc64nvme", S3Personality::Standard, Some(UploadChecksumAlgorithm::Crc64nvme); "crc64nvme flag")]
    #[test_case("off", S3Personality::Standard, None; "off flag")]
    #[test_case("crc64nvme", S3Personality::Outposts, Some(UploadChecksumAlgorithm::Crc64nvme); "explicit flag overrides personality")]
    fn parse_upload_checksums_flag(
        flag_value: &str,
        personality: S3Personality,
        expected: Option<UploadChecksumAlgorithm>,
    ) {
        let cli_args =
            CliArgs::try_parse_from(["mount-s3", "bucket", "test/location", "--upload-checksums", flag_value])
                .expect("--upload-checksums should parse");
        let filesystem_config = cli_args.filesystem_config(ServerSideEncryption::default(), personality);
        assert_eq!(filesystem_config.upload_checksum_algorithm, expected);
    }

    #[test_case(S3Personality::Standard, Some(UploadChecksumAlgorithm::Crc32c); "standard defaults to crc32c")]
    #[test_case(S3Personality::ExpressOneZone, Some(UploadChecksumAlgorithm::Crc32c); "express defaults to crc32c")]
    #[test_case(S3Personality::Outposts, None; "outposts disables upload checksums by default")]
    fn upload_checksums_default(personality: S3Personality, expected: Option<UploadChecksumAlgorithm>) {
        let cli_args = CliArgs::try_parse_from(["mount-s3", "bucket", "test/location"])
            .expect("CliArgs without --upload-checksums should parse");
        let filesystem_config = cli_args.filesystem_config(ServerSideEncryption::default(), personality);
        assert_eq!(filesystem_config.upload_checksum_algorithm, expected);
    }

    #[test]
    fn parse_upload_checksums_rejects_unknown_value() {
        let result = CliArgs::try_parse_from(["mount-s3", "bucket", "test/location", "--upload-checksums", "md5"]);
        assert!(result.is_err(), "unsupported checksum algorithm should be rejected");
    }

    #[test]
    fn memory_limit_setting_default() {
        // Test that when --memory-target is NOT set, we get Default variant
        let cli_args = CliArgs::try_parse_from(["mount-s3", "bucket", "test/location"]).expect("CLI args should parse");

        let memory_limit = cli_args.memory_limit_setting();
        assert!(
            !memory_limit.is_user_specified(),
            "Should be Default when --memory-target not provided"
        );
        assert!(
            memory_limit.bytes() >= mountpoint_s3_fs::memory::MINIMUM_MEM_LIMIT,
            "Default memory should be at least MINIMUM_MEM_LIMIT"
        );
    }

    #[test]
    fn memory_limit_setting_user_specified() {
        // Test that when --memory-target IS set, we get User variant
        let cli_args = CliArgs::try_parse_from(["mount-s3", "bucket", "test/location", "--memory-target", "1024"])
            .expect("CLI args should parse");

        let memory_limit = cli_args.memory_limit_setting();
        assert!(
            memory_limit.is_user_specified(),
            "Should be User when --memory-target is provided"
        );
        assert_eq!(
            memory_limit.bytes(),
            1024 * 1024 * 1024,
            "Should match the specified 1024 MiB"
        );
    }

    #[test_case("--read-part-size", "8388608",   true  ; "read-part within budget ok")]
    #[test_case("--part-size",      "8388608",   true  ; "part-size within budget ok")]
    #[test_case("--read-part-size", "524288000", false ; "read-part over budget fails")]
    #[test_case("--part-size",      "524288000", false ; "part-size over budget fails")]
    fn validate_read_part_size(flag: &str, value: &str, ok: bool) {
        let args = CliArgs::try_parse_from([
            "mount-s3",
            "bucket",
            "test/location",
            "--memory-target",
            "512",
            flag,
            value,
        ])
        .expect("parse");
        let memory_limit = args.memory_limit_setting();
        let result = args.client_config(build_info::FULL_VERSION, memory_limit);
        assert_eq!(result.is_ok(), ok);
        if !ok {
            let msg = result.unwrap_err().to_string();
            assert!(msg.contains("exceeds the memory available for data buffers"), "{msg}");
            assert!(msg.contains("reserved for Mountpoint overhead"), "{msg}");
        }
    }
}
