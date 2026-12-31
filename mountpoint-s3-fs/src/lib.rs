//! The file system of Mountpoint for Amazon S3, which serves an S3 bucket over FUSE.
//!
//! ```text
//!                    S3FuseFilesystem
//!                           |
//!                     S3Filesystem
//!             +-------------+--------------+
//!             | Metablock                  | DataClient
//!             v                            v
//!        Superblock               PrefetchUploadClient
//!   inode and metadata caches       |               |
//!             |                 Prefetcher        Uploader
//!       MetadataClient         + data caches   uploads, appends
//!             |                     |               |
//!             +-----------> ObjectClient <----------+
//!                           (S3CrtClient)
//! ```
//!
//! [S3FuseFilesystem](fuse::S3FuseFilesystem) passes the FUSE requests to an [S3Filesystem], which
//! keeps the state of open files and their handles. The file system asks a
//! [Metablock](metablock::Metablock) for inodes, lookups and directory listings. It asks a
//! [DataClient](data_client::DataClient) for object data.
//!
//! The [Superblock] implements the metablock with caches over a [MetadataClient], which every
//! [ObjectClient](mountpoint_s3_client::ObjectClient) implements. `ManifestMetablock`, behind the
//! `manifest` feature, serves the metadata of a manifest instead.
//! [PrefetchUploadClient](data_client::PrefetchUploadClient) implements the data client with the
//! [Uploader](upload::Uploader) and the [Prefetcher](prefetch::Prefetcher), which reads through the
//! data caches when they are configured.
//!
//! In tests, `InMemoryMetadata` and `InMemoryData` serve both interfaces from one `MockBucket`.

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
