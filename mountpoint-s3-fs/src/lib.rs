#![deny(clippy::undocumented_unsafe_blocks)]

mod async_util;
pub mod autoconfigure;
pub mod checksums;
mod config;
pub mod content_type;
pub mod data_cache;
pub mod data_client;
pub mod fs;
pub mod fuse;
pub mod logging;
#[cfg(feature = "manifest")]
pub mod manifest;
pub mod memory;
pub mod metablock;
pub mod metrics;
pub mod metrics_otel;
pub mod object;
pub mod prefetch;
pub mod s3;
mod superblock;
mod sync;
pub mod upload;
mod util;

pub use async_util::Runtime;
pub use config::MountpointConfig;
pub use fs::{S3Filesystem, S3FilesystemConfig, ServerSideEncryption};
#[cfg(any(test, feature = "mock"))]
pub use superblock::InMemoryMetadata;
pub use superblock::{
    HeadInfo, ListPage, ListedObject, MetadataClient, MetadataError, MetadataErrorKind, MetadataErrorSource,
    Superblock, SuperblockConfig,
};

/// Enable tracing and CRT logging when running unit tests.
#[cfg(test)]
#[ctor::ctor(unsafe)]
fn init_tracing_subscriber() {
    let _ = mountpoint_s3_client::config::RustLogAdapter::try_init();
    let _ = tracing_subscriber::fmt::try_init();
}

#[cfg(test)]
#[ctor::ctor(unsafe)]
fn init_crt() {
    mountpoint_s3_client::config::io_library_init(&mountpoint_s3_client::config::Allocator::default());
    mountpoint_s3_client::config::s3_library_init(&mountpoint_s3_client::config::Allocator::default());
}
