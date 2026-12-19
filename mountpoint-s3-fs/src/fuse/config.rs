use std::os::fd::RawFd;
use std::path::{Path, PathBuf};

#[cfg(target_os = "linux")]
use std::os::fd::AsRawFd as _;

use anyhow::anyhow;
use fuser::{MountOption, SessionACL};
use regex::Regex;

/// Configuration for a FUSE background session.
#[derive(Debug)]
pub struct FuseSessionConfig {
    pub(crate) mount_point: MountPoint,
    pub(crate) options: Vec<MountOption>,
    pub(crate) acl: SessionACL,
    pub(crate) max_threads: usize,
    pub(crate) clone_fuse_fd: bool,
}

/// Mount options to be passed to FUSE.
#[derive(Debug, Default)]
pub struct FuseOptions {
    /// Mount file system in read-only mode
    pub read_only: bool,
    /// Automatically unmount on exit
    pub auto_unmount: bool,
    /// Allow root user to access file system
    pub allow_root: bool,
    /// Allow other users, including root, to access file system
    pub allow_other: bool,
    /// UNSTABLE: Use clone_fd optimization?
    pub clone_fd: bool,
    /// Name of the file system shown as the source of the mount (defaults to `mountpoint-s3`)
    pub fs_name: Option<String>,
}

impl FuseSessionConfig {
    pub fn new(mount_point: MountPoint, fuse_options: FuseOptions, max_threads: usize) -> anyhow::Result<Self> {
        let fs_name = fuse_options.fs_name.unwrap_or_else(|| String::from("mountpoint-s3"));
        let mut options = vec![
            MountOption::DefaultPermissions,
            MountOption::FSName(fs_name),
            MountOption::NoAtime,
        ];
        if fuse_options.read_only {
            options.push(MountOption::RO);
        }
        if fuse_options.auto_unmount {
            if !fuse_options.allow_root && !fuse_options.allow_other {
                // fuser 0.17 rejects AutoUnmount with an Owner ACL. Preserve the previous behavior:
                // pass allow_other to the kernel (needed by fusermount for auto_unmount) while
                // the Owner ACL keeps rejecting other users in userspace.
                // This relies on the libfuse mount implementation (the `libfuse` feature), which
                // passes CUSTOM options through to fusermount unchanged.
                tracing::warn!(
                    "Given auto_unmount without allow_root or allow_other; adding allow_other, with userspace permission handling"
                );
                options.push(MountOption::CUSTOM("auto_unmount".to_string()));
                options.push(MountOption::CUSTOM("allow_other".to_string()));
            } else {
                options.push(MountOption::AutoUnmount);
            }
        }

        // Determine SessionACL based on allow_root and allow_other. allow_root takes precedence,
        // so that setting both restricts access to root and the owner.
        let acl = if fuse_options.allow_root {
            SessionACL::RootAndOwner
        } else if fuse_options.allow_other {
            SessionACL::All
        } else {
            SessionACL::Owner
        };

        #[cfg(target_os = "linux")]
        if matches!(mount_point, MountPoint::FileDescriptor(_)) && fuse_options.auto_unmount {
            return Err(anyhow!(
                "Mount option: --auto-unmount is ignored with FUSE fd mount point. \
                It should be passed while performing `mount` syscall in the caller process."
            ));
        }

        Ok(Self {
            mount_point,
            options,
            acl,
            max_threads,
            clone_fuse_fd: fuse_options.clone_fd,
        })
    }

    pub fn mount_point(&self) -> &MountPoint {
        &self.mount_point
    }

    /// Whether this mount is read-only.
    pub(crate) fn read_only(&self) -> bool {
        self.options.contains(&MountOption::RO)
    }
}

/// OS mount point where S3 file system should be mounted.
/// This is typically a [Directory], but may be a different variant for more advanced use cases.
#[derive(Debug)]
pub enum MountPoint {
    /// Directory to mount the new S3 filesystem at.
    Directory(PathBuf),
    /// Use a FUSE file descriptor that has already been opened and mounted.
    #[cfg(target_os = "linux")]
    FileDescriptor(std::os::fd::OwnedFd),
}

impl MountPoint {
    pub fn new(mount_point: impl AsRef<Path>) -> anyhow::Result<Self> {
        match parse_fd_from_mount_point(&mount_point) {
            Some(fd) => MountPoint::from_fd(fd),
            None => MountPoint::from_directory(mount_point),
        }
    }

    #[cfg(not(target_os = "linux"))]
    fn from_fd(_: RawFd) -> anyhow::Result<Self> {
        Err(anyhow!("Passing a FUSE file descriptor only supported on Linux"))
    }

    #[cfg(target_os = "linux")]
    fn from_fd(fd: RawFd) -> anyhow::Result<Self> {
        const FUSE_DEV: &str = "/dev/fuse";

        use procfs::{
            ProcError,
            process::{FDPermissions, FDTarget, Process},
        };
        use std::os::fd::{FromRawFd, OwnedFd};

        let mount_point = format!("/dev/fd/{fd}");

        let process = Process::myself().unwrap();
        let fd_info = match process.fd_from_fd(fd) {
            Ok(fd_info) => fd_info,
            Err(ProcError::NotFound(_)) => {
                return Err(anyhow!("mount point {} is not a valid file descriptor", mount_point));
            }
            Err(err) => {
                return Err(anyhow!(
                    "failed to get file descriptor information for mount point {}: {}",
                    mount_point,
                    err
                ));
            }
        };
        let FDTarget::Path(path) = &fd_info.target else {
            return Err(anyhow!(
                "expected mount point {} to be a {} device file descriptor but got {:?}",
                mount_point,
                FUSE_DEV,
                fd_info.target
            ));
        };
        if path != &PathBuf::from(FUSE_DEV) {
            return Err(anyhow!(
                "expected mount point {} to be a {} file descriptor but got {}",
                mount_point,
                FUSE_DEV,
                path.display()
            ));
        }

        if !fd_info.mode().contains(FDPermissions::READ | FDPermissions::WRITE) {
            return Err(anyhow!(
                "expected mount point {} file descriptor to have read and write permissions but got {:?}",
                mount_point,
                fd_info.mode()
            ));
        }

        // SAFETY: `fd` is validated to be a valid FUSE file descriptor, and it is documented
        // for users of this feature to give ownership of this file descriptor to Mountpoint.
        let owned_fd = unsafe { OwnedFd::from_raw_fd(fd) };

        Ok(MountPoint::FileDescriptor(owned_fd))
    }

    fn from_directory(mount_point: impl AsRef<Path>) -> anyhow::Result<Self> {
        let path = mount_point.as_ref();

        if !path.exists() {
            return Err(anyhow!("mount point {} does not exist", path.display()));
        }

        if !path.is_dir() {
            return Err(anyhow!("mount point {} is not a directory", path.display()));
        }

        #[cfg(target_os = "linux")]
        {
            use procfs::process::Process;

            // This is a best-effort validation, so don't fail if we can't read /proc/self/mountinfo for
            // some reason.
            match Process::myself().and_then(|me| me.mountinfo()) {
                Ok(mounts) => {
                    if is_mount_point_in_use(&mounts.0, path) {
                        return Err(anyhow!("mount point {} is already mounted", path.display()));
                    }
                }
                Err(e) => {
                    tracing::debug!("failed to read mountinfo, not checking for existing mounts: {e:?}");
                }
            };
        }

        Ok(MountPoint::Directory(mount_point.as_ref().to_owned()))
    }
}

impl std::fmt::Display for MountPoint {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            MountPoint::Directory(path) => write!(f, "{}", path.display()),
            #[cfg(target_os = "linux")]
            MountPoint::FileDescriptor(fd) => write!(f, "/dev/fd/{}", fd.as_raw_fd()),
        }
    }
}

/// Returns true if the given path is already mounted with a non-autofs filesystem.
///
/// Directories mounted with `autofs` are not considered in-use because `autofs` is an
/// automounter that will unmount and remount as needed.
#[cfg(target_os = "linux")]
fn is_mount_point_in_use(mounts: &[procfs::process::MountInfo], path: &Path) -> bool {
    mounts
        .iter()
        .any(|mount| mount.mount_point == path && mount.fs_type != "autofs")
}

/// Parses file descriptor from given mount point.
/// The syntax for passing file descriptors as mount points is "/dev/fd/N",
/// and this function basically returns "N".
fn parse_fd_from_mount_point(path: impl AsRef<Path>) -> Option<RawFd> {
    let re = Regex::new(r"^/dev/fd/(?<fd>\d+)$").unwrap();
    let path = path.as_ref().to_str()?;
    let caps = re.captures(path)?;
    let fd = &caps["fd"];
    fd.parse().ok()
}

#[cfg(test)]
mod tests {
    use test_case::test_case;

    use super::*;

    #[test_case(false)]
    #[test_case(true)]
    fn test_read_only_follows_fuse_options(read_only: bool) {
        let config = FuseSessionConfig::new(
            MountPoint::Directory("/mnt/mountpoint-s3-test".into()),
            FuseOptions {
                read_only,
                ..Default::default()
            },
            1,
        )
        .expect("session config should be valid");

        assert_eq!(config.read_only(), read_only);
        assert_eq!(config.options.contains(&MountOption::RO), read_only);
    }

    #[test_case(None, "mountpoint-s3"; "default")]
    #[test_case(Some("my-bucket"), "my-bucket"; "custom")]
    fn test_fs_name_from_fuse_options(fs_name: Option<&str>, expected: &str) {
        let config = FuseSessionConfig::new(
            MountPoint::Directory("/mnt/mountpoint-s3-test".into()),
            FuseOptions {
                fs_name: fs_name.map(String::from),
                ..Default::default()
            },
            1,
        )
        .expect("session config should be valid");

        assert!(config.options.contains(&MountOption::FSName(expected.to_string())));
    }

    #[test_case(false, false, SessionACL::Owner; "empty options")]
    #[test_case(false, true, SessionACL::All; "only allows other")]
    #[test_case(true, false, SessionACL::RootAndOwner; "only allows root")]
    #[test_case(true, true, SessionACL::RootAndOwner; "allows root and other")]
    fn test_session_acl_from_fuse_options(allow_root: bool, allow_other: bool, expected: SessionACL) {
        let config = FuseSessionConfig::new(
            MountPoint::Directory("/mnt/mountpoint-s3-test".into()),
            FuseOptions {
                allow_root,
                allow_other,
                ..Default::default()
            },
            1,
        )
        .expect("session config should be valid");

        assert_eq!(config.acl, expected);
    }

    #[test_case(false, false, SessionACL::Owner, false; "auto_unmount only")]
    #[test_case(true, false, SessionACL::RootAndOwner, true; "auto_unmount with allow_root")]
    #[test_case(false, true, SessionACL::All, true; "auto_unmount with allow_other")]
    fn test_auto_unmount_options(
        allow_root: bool,
        allow_other: bool,
        expected_acl: SessionACL,
        expect_auto_unmount_option: bool,
    ) {
        let config = FuseSessionConfig::new(
            MountPoint::Directory("/mnt/mountpoint-s3-test".into()),
            FuseOptions {
                auto_unmount: true,
                allow_root,
                allow_other,
                ..Default::default()
            },
            1,
        )
        .expect("session config should be valid");

        assert_eq!(config.acl, expected_acl);
        assert_eq!(
            config.options.contains(&MountOption::AutoUnmount),
            expect_auto_unmount_option
        );
        // Without allow_root/allow_other, auto_unmount and allow_other are passed through as raw
        // mount options, while the Owner ACL keeps the mount restricted to the owner.
        let custom = |s: &str| MountOption::CUSTOM(s.to_string());
        assert_eq!(
            config.options.contains(&custom("auto_unmount")),
            !expect_auto_unmount_option
        );
        assert_eq!(
            config.options.contains(&custom("allow_other")),
            !expect_auto_unmount_option
        );
    }

    #[test_case("/dev/fd/3", Some(3); "valid file descriptor")]
    #[test_case("/dev/fd/378", Some(378); "long valid file descriptor")]
    #[test_case("/dev/fd/-1", None; "invalid file descriptor")]
    #[test_case("/mnt/fd/3", None; "a folder with number")]
    #[test_case("/mnt/fd/378", None; "a folder with a longer number")]
    #[test_case("/mnt/mp", None; "a folder")]
    #[test_case("", None; "empty")]
    fn test_parsing_fuse_fd_from_mount_point(mount_point: &str, expected: Option<RawFd>) {
        assert_eq!(expected, parse_fd_from_mount_point(mount_point));
    }

    #[cfg(target_os = "linux")]
    mod mount_point_validation {
        use super::super::*;
        use procfs::process::MountInfo;
        use std::path::Path;

        fn mount_info_from_line(line: &str) -> MountInfo {
            MountInfo::from_line(line).expect("valid mountinfo line")
        }

        #[test]
        fn should_not_reject_autofs_mount() {
            let mounts = vec![mount_info_from_line(
                "100 1 0:100 / /mnt/auto rw,relatime - autofs systemd-1 rw",
            )];
            assert!(
                !is_mount_point_in_use(&mounts, Path::new("/mnt/auto")),
                "autofs mount should not be considered in-use"
            );
        }

        #[test]
        fn should_reject_non_autofs_mount() {
            let mounts = vec![mount_info_from_line(
                "200 1 0:200 / /mnt/data rw,relatime - ext4 /dev/sda1 rw",
            )];
            assert!(
                is_mount_point_in_use(&mounts, Path::new("/mnt/data")),
                "non-autofs mount should be considered in-use"
            );
        }

        #[test]
        fn should_not_reject_unrelated_mount() {
            let mounts = vec![mount_info_from_line(
                "200 1 0:200 / /mnt/other rw,relatime - ext4 /dev/sda1 rw",
            )];
            assert!(
                !is_mount_point_in_use(&mounts, Path::new("/mnt/data")),
                "mount at a different path should not affect the target"
            );
        }

        #[test]
        fn should_not_reject_when_no_mounts() {
            let mounts: Vec<MountInfo> = vec![];
            assert!(
                !is_mount_point_in_use(&mounts, Path::new("/mnt/data")),
                "empty mount list should not reject any path"
            );
        }

        #[test]
        fn should_reject_non_autofs_even_when_autofs_also_present() {
            let mounts = vec![
                mount_info_from_line("100 1 0:100 / /mnt/data rw,relatime - autofs systemd-1 rw"),
                mount_info_from_line("200 1 0:200 / /mnt/data rw,relatime - ext4 /dev/sda1 rw"),
            ];
            assert!(
                is_mount_point_in_use(&mounts, Path::new("/mnt/data")),
                "should reject when a non-autofs mount exists at the same path"
            );
        }
    }
}
