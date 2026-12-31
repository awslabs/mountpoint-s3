//! Checks that Mountpoint raises its soft open-files limit before it creates the S3 client.
//!
//! This runs `mountpoint_s3::run` in-process and changes the process-wide limit, so it lives in
//! its own test binary with a single test.
// Linux only: the hard limit is usually unlimited on macOS, where Mountpoint leaves the limit as is.
#![cfg(target_os = "linux")]

use std::sync::{Arc, Mutex};

use clap::Parser;
use mountpoint_s3::CliArgs;
use mountpoint_s3_client::S3CrtClient;
use mountpoint_s3_fs::Runtime;
use mountpoint_s3_fs::memory::PagedPool;
use mountpoint_s3_fs::s3::config::ClientConfig;
use mountpoint_s3_fs::s3::{S3Path, S3Personality};
use nix::sys::resource::{RLIM_INFINITY, Resource, getrlimit, setrlimit};

#[test]
fn soft_limit_raised_before_client_is_built() {
    let (_, hard) = getrlimit(Resource::RLIMIT_NOFILE).unwrap();
    // Mountpoint leaves the limit as is when there's no finite hard limit to raise it to.
    if hard == RLIM_INFINITY {
        return;
    }
    let lowered = (hard / 2).min(1024);
    setrlimit(Resource::RLIMIT_NOFILE, lowered, hard).unwrap();

    let mount_point = tempfile::tempdir().unwrap();
    // `--memory-target` skips the memory lookup, which used to raise the limit as a side effect.
    let args = CliArgs::try_parse_from([
        "mount-s3".as_ref(),
        "test-bucket".as_ref(),
        mount_point.path().as_os_str(),
        "--foreground".as_ref(),
        "--region=us-east-1".as_ref(),
        "--memory-target=1024".as_ref(),
    ])
    .unwrap();

    let limit_at_build = Arc::new(Mutex::new(None));
    let client_builder = {
        let limit_at_build = limit_at_build.clone();
        move |_: ClientConfig,
              _: PagedPool,
              _: &S3Path,
              _: Option<S3Personality>|
              -> anyhow::Result<(S3CrtClient, Runtime, S3Personality)> {
            *limit_at_build.lock().unwrap() = Some(getrlimit(Resource::RLIMIT_NOFILE).unwrap());
            anyhow::bail!("stop before creating a client");
        }
    };

    let err = mountpoint_s3::run(client_builder, args).expect_err("the client builder fails the mount");
    assert!(format!("{err:#}").contains("stop before creating a client"), "{err:#}");

    let (soft, hard_at_build) = limit_at_build.lock().unwrap().expect("client builder was called");
    assert_eq!(hard_at_build, hard);
    assert_eq!(
        soft, hard,
        "soft limit was {soft} (lowered to {lowered}) when the client was built"
    );
}
