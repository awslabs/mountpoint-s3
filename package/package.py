#!/usr/bin/env python3

"""
Build script for compiling a new Mountpoint release package.

This script builds RPM and DEB packages and an archive. It places the outputs in a new `out`
directory in the root of the Mountpoint repository.
"""

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path


def log(msg: str):
    print(f"*** {msg}")
    sys.stdout.flush()


def run(cmd, **kwargs):
    print(f"+++ {cmd}")
    sys.stdout.flush()
    return subprocess.check_output(cmd, **kwargs)


@dataclass
class BuildMetadata:
    output_dir: str
    cargoroot: str
    version: str
    version_string: str
    buildroot: str
    arch: str
    arch_name: str

    def artifact_name(self, extension: str):
        return f"mount-s3-{self.version_string}-{self.arch_name}.{extension}"

    def spec_file_name(self, ext: str):
        if "suse" in ext:
            return "mount-s3-suse.spec"
        return "mount-s3.spec"


OPT_PATH = "opt/aws/mountpoint-s3"

# Oldest glibc the release must still run on (Amazon Linux 2, CentOS 7, RHEL 7).
GLIBC_TARGET = "2.17"

# Instruction-set baseline for the C/C++ code gcc compiles. Amazon Linux 2023's gcc defaults to newer baselines
# (-march=x86-64-v2 on x86_64, -march=armv8.2-a+crypto on aarch64). Previous releases were built with gcc 10 on
# CentOS 7, which used plain x86-64 and armv8-a, so pin those to keep running on the same CPUs.
GCC_ARCH_FLAGS = {
    "x86_64": "-march=x86-64 -mtune=generic",
    "aarch64": "-march=armv8-a -mtune=generic",
}


def check_dependencies(args: argparse.Namespace):
    """Check that all the required dependencies are available so we don't fail mid-build."""

    log("Checking dependencies")

    deps = ["cargo", "cargo-about", "cargo-zigbuild", "/usr/bin/gcc", "/usr/bin/g++", "tar", "pkg-config"]
    if any(map(lambda ext: ext.endswith("rpm"), args.pkg_extensions)):  # noqa: C417
        deps.append("rpmbuild")
    if any(map(lambda ext: ext.endswith("deb"), args.pkg_extensions)):  # noqa: C417
        deps.extend(["ar", "xz", "git"])

    for dep in deps:
        if shutil.which(dep) is None:
            raise Exception(f"`{dep}` must be installed")  # noqa: TRY002

    if subprocess.call(["pkg-config", "--exists", "fuse"]) != 0:
        raise Exception("libfuse not found by pkg-config; install fuse-devel")  # noqa: TRY002
    if subprocess.call(["pkg-config", "--exists", "fuse3"]) == 0:
        raise Exception("libfuse3 should not be installed (fuser would link it)")  # noqa: TRY002


def get_build_metadata(args: argparse.Namespace) -> BuildMetadata:
    """Parse the Cargo metadata to find the version of the crate and its actual location."""

    log(f"Getting Cargo metadata from root dir {args.root_dir}")

    # Parse cargo metadata to find cargo root directory and mount-s3 version
    output = run(["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=args.root_dir)
    output = json.loads(output)
    root_dir = output["workspace_root"]
    version = None
    for package in output["packages"]:
        if package["name"] == "mountpoint-s3":
            version = package["version"]
            break
    if version is None:
        raise Exception(f"couldn't find mountpoint-s3 in Cargo metadata in {root_dir}")  # noqa: TRY002
    if args.expected_version is not None:  # noqa: SIM102
        if args.expected_version != version:
            raise Exception(f"version mismatch: expected {args.expected_version} but found {version} in Cargo metadata")  # noqa: TRY002
    version_string = version
    if not args.official:
        version_string += "+unofficial"

    # Use a temp directory for all our build's intermediate state
    buildroot = tempfile.mkdtemp()

    # Discover the architecture of this host
    arch = run(["uname", "-m"]).decode("ascii").strip()
    arch_name = arch
    if arch == "aarch64":
        # We want to use arm64 in the artifact names
        arch_name = "arm64"

    # Fully resolve output dir
    output_dir = os.path.join(root_dir, "out")
    os.makedirs(output_dir, exist_ok=True)

    metadata = BuildMetadata(
        output_dir=output_dir,
        cargoroot=root_dir,
        version=version,
        version_string=version_string,
        buildroot=buildroot,
        arch=arch,
        arch_name=arch_name,
    )
    return metadata


def build_mountpoint_binary(metadata: BuildMetadata, args: argparse.Namespace) -> str:
    """Compile the Mountpoint binary and make sure it has works/has the right version number.
    Return the path to the binary."""

    env = {
        "PATH": os.environ["PATH"],
        # Keep enough debug info to give line numbers. We can always `strip` in the future if we want to.
        # `--allow-shlib-undefined` allows undefined symbols in the shared libraries we link against. The build
        # image's libfuse is linked against Amazon Linux 2023's glibc and needs symbols newer than zig's glibc 2.17
        # stubs provide (e.g. `pthread_create@GLIBC_2.34`). At runtime the binary loads the host's libfuse, which is
        # linked against the host's own glibc.
        # zig's linker emits no GNU build-id note by default, so ask for one, as previous releases had.
        "RUSTFLAGS": "-C debuginfo=line-tables-only -C link-arg=-Wl,--allow-shlib-undefined"
        " -C link-arg=-Wl,--build-id=sha1",
    }
    target_dir = os.path.join(metadata.buildroot, "cargo-target")
    env["CARGO_TARGET_DIR"] = target_dir
    if args.official:
        # Set empty value to indicate official AWS release without specific release target
        env["MOUNTPOINT_S3_AWS_RELEASE_TARGET"] = ""
    for var in ["HOME", "ZIG_COMMAND", "RUSTUP_HOME", "CARGO_HOME"]:
        if var in os.environ:
            env[var] = os.environ[var]

    # Build the binary
    triple = f"{metadata.arch}-unknown-linux-gnu"
    # Compile the C/C++ code (the CRT that mountpoint-s3-crt-sys builds with the cmake crate, and everything cc-rs
    # builds) with the image's gcc, the compiler family CI tests with, instead of `zig cc`. cargo-zigbuild only points
    # these variables at its zig wrapper when they are unset, and it still installs itself as the linker, so zig
    # links the binary against its glibc 2.17 stubs.
    target_env = triple.replace("-", "_")
    # Same compilers as package/gcc-toolchain.cmake names for the CRT, so cc-rs and cmake cannot pick different ones.
    env[f"CC_{target_env}"] = "/usr/bin/gcc"
    env[f"CXX_{target_env}"] = "/usr/bin/g++"
    env[f"CMAKE_TOOLCHAIN_FILE_{target_env}"] = os.path.join(metadata.cargoroot, "package/gcc-toolchain.cmake")
    env[f"CFLAGS_{target_env}"] = GCC_ARCH_FLAGS[metadata.arch]
    env[f"CXXFLAGS_{target_env}"] = GCC_ARCH_FLAGS[metadata.arch]
    cmd = ["cargo", "zigbuild", "--bin", "mount-s3", "--release", "--target", f"{triple}.{GLIBC_TARGET}"]
    log(f"Building binary in target dir {target_dir} with environment {env}")
    run(cmd, cwd=metadata.cargoroot, env=env)
    binary_path = os.path.join(target_dir, triple, "release/mount-s3")
    if not os.path.exists(binary_path):
        raise Exception(f"binary wasn't found at path {binary_path}")  # noqa: TRY002

    # Validate the binary runs and is the right version
    log(f"Validating binary at {binary_path}")
    output = run([binary_path, "-V"])
    output = output.decode("ascii").strip()
    if args.official:
        if output != f"mount-s3 {metadata.version}":
            raise Exception(f"unexpected compiled version {output}")  # noqa: TRY002
    else:
        # Might not have a known Git hash available, so just check for the 'unofficial' part
        if not output.startswith(f"mount-s3 {metadata.version}-unofficial"):
            raise Exception(f"unexpected compiled version {output}")  # noqa: TRY002

    log(f"Built binary for {output} at {binary_path}")
    return binary_path


def build_attribution(metadata: BuildMetadata) -> str:
    """Build the attribution document for third-party open-source code."""

    template_path = os.path.join(metadata.cargoroot, "package/attribution.hbs")
    config_path = os.path.join(metadata.cargoroot, "package/attribution.toml")
    attribution_path = os.path.join(metadata.buildroot, "THIRD_PARTY_LICENSES")

    log(f"Building attribution document to {attribution_path}")

    cmd = ["cargo", "about", "generate", "--config", config_path, "--output-file", attribution_path, template_path]
    run(cmd, cwd=metadata.cargoroot)

    return attribution_path


def build_package_dir(metadata: BuildMetadata, binary_path: str, attribution_path: str) -> str:
    """Assemble the contents of the directory that will eventually become /opt/aws/mountpoint-s3.
    Return the path to the directory."""

    package_dir = os.path.join(metadata.buildroot, "package")
    bin_dir = os.path.join(package_dir, "bin")
    log(f"Building package directory at {package_dir}")

    os.mkdir(package_dir)
    os.mkdir(bin_dir)

    shutil.copy2(binary_path, bin_dir)

    for path in ["LICENSE", "NOTICE"]:
        shutil.copy2(os.path.join(metadata.cargoroot, path), package_dir)
    shutil.copy2(attribution_path, package_dir)

    with open(os.path.join(package_dir, "VERSION"), "w") as f:
        f.write(metadata.version_string)

    return package_dir


def build_rpm(metadata: BuildMetadata, package_dir: str, ext: str) -> str:
    """Build an RPM package from the contents of the package directory. Return the path to the
    final RPM package."""

    rpm_buildroot = os.path.join(metadata.buildroot, ext)
    os.mkdir(rpm_buildroot)

    rpm_topdir = os.path.join(rpm_buildroot, "rpm-topdir")
    log(f"Building RPM in topdir {rpm_topdir} with {ext} extension")

    # Assemble the contents of the RPM, rooted at /
    rpm_package_dir = os.path.join(rpm_buildroot, "rpm-package")
    rpm_opt_dir = os.path.join(rpm_package_dir, OPT_PATH)
    shutil.copytree(package_dir, rpm_opt_dir)

    # RPM expects the "sources" to be provided in a .tar.gz file, so assemble one out of the package
    # directory we've already built (just for RPM to un-extract it again...)
    os.makedirs(os.path.join(rpm_topdir, "SOURCES"))
    source_tar_path = os.path.join(rpm_topdir, "SOURCES/mount-s3.tar.gz")
    run(["tar", "czvf", source_tar_path, "-C", rpm_package_dir, "opt"])

    # Build the RPM
    spec_file = os.path.join(metadata.cargoroot, f"package/{metadata.spec_file_name(ext)}")
    cmd = [
        "rpmbuild",
        "-bb",
        "--define",
        f"MOUNTPOINT_VERSION {metadata.version_string}",
        "--define",
        f"_topdir {rpm_topdir}",
        # Amazon Linux 2023's rpmbuild defaults to a zstd payload, which the older
        # rpm targets (Amazon Linux 2, CentOS 7, RHEL 7) cannot read. Force xz.
        "--define",
        "_binary_payload w2.xzdio",
        # Amazon Linux 2023's rpmbuild runs brp-strip, which strips the debug info out of the binary. CentOS 7's
        # brp-strip skipped shared objects, and CentOS 7's `file` reports our PIE binary as one, so the RPM used to
        # ship the same binary as the DEB and the archive. Disable brp-strip to keep it that way.
        "--define",
        "__brp_strip %{nil}",
        # Previous releases' RPMs did not carry /usr/lib/.build-id links. Amazon Linux 2023's rpmbuild adds them for
        # any binary with a build-id, so turn them off to keep the package's file list unchanged.
        "--define",
        "_build_id_links none",
        spec_file,
    ]
    run(cmd)

    arch_dir = os.path.join(rpm_topdir, f"RPMS/{metadata.arch}")
    # Annoying to find the RPM by name but there should only be one
    rpms = os.listdir(arch_dir)
    assert len(rpms) == 1
    rpm_path = os.path.join(arch_dir, rpms[0])
    final_rpm_path = os.path.join(
        metadata.output_dir,
        metadata.artifact_name(ext),
    )
    shutil.copy2(rpm_path, final_rpm_path)

    log(f"Built RPM: {final_rpm_path}")

    return final_rpm_path


def get_commit_time(root_dir: str) -> int:
    """Return the commit time of HEAD in the repository at `root_dir`, as seconds since the epoch."""

    # The build container runs as root over a checkout owned by another user, which git refuses as
    # "dubious ownership" unless the directory is marked safe.
    git_log = ["git", "-c", f"safe.directory={root_dir}", "log", "-1", "--no-show-signature", "--format=%ct"]
    try:
        output = run(git_log, cwd=root_dir)
    except subprocess.CalledProcessError as e:
        raise Exception(  # noqa: TRY002
            f"couldn't read the commit time from git in {root_dir}; the DEB build needs a git checkout"
        ) from e
    return int(output.decode("ascii").strip())


def build_deb(metadata: BuildMetadata, package_dir: str, commit_time: int) -> str:
    """Build a DEB package from the contents of the package directory. Return the path to the final
    DEB package."""

    deb_buildroot = Path(metadata.buildroot) / "deb-buildroot"
    log(f"Building DEB in buildroot {deb_buildroot}")

    # Assemble the contents of the DEB, rooted at /
    deb_package_dir = deb_buildroot / "pkg"
    shutil.copytree(package_dir, deb_package_dir / OPT_PATH)
    for link, target in (
        ("usr/bin/mount-s3", f"/{OPT_PATH}/bin/mount-s3"),
        ("usr/sbin/mount.mount-s3", f"/{OPT_PATH}/bin/mount-s3"),
    ):
        link_path = deb_package_dir / link
        link_path.parent.mkdir(parents=True, exist_ok=True)
        link_path.symlink_to(target)

    # Construct the package control file (the package metadata). We need to fill in the version
    # number ourselves, unlike RPM.
    control_root = deb_buildroot / "control"
    control_root.mkdir(parents=True, exist_ok=True)
    control_file_template = os.path.join(metadata.cargoroot, "package/mount-s3.debian-control")
    with open(control_file_template) as f:
        control_file = f.read()
    control_file = control_file.replace("__VERSION__", metadata.version_string)
    # Debian's architecture strings don't match `uname`
    if metadata.arch == "x86_64":
        deb_arch = "amd64"
    elif metadata.arch == "aarch64":
        deb_arch = "arm64"
    else:
        raise Exception(f"unknown architecture {metadata.arch} for DEB package")  # noqa: TRY002
    control_file = control_file.replace("__ARCH__", deb_arch)
    with open(control_root / "control", "w") as f:
        f.write(control_file)

    # Build the DEB
    md5_lines = []
    for path in sorted(deb_package_dir.rglob("*"), key=lambda p: p.relative_to(deb_package_dir).as_posix()):
        if path.is_file() and not path.is_symlink():
            rel = path.relative_to(deb_package_dir).as_posix()
            digest = hashlib.md5(path.read_bytes(), usedforsecurity=False).hexdigest()
            md5_lines.append(f"{digest}  {rel}")
    with open(control_root / "md5sums", "w") as f:
        f.write("\n".join(md5_lines) + "\n")

    # Use the commit's time for the last modified time.
    tar_flags = [
        "--sort=name",
        "--owner=0",
        "--group=0",
        "--numeric-owner",
        f"--mtime=@{commit_time}",
        "--mode=u=rwX,go=rX",
    ]
    run(["tar", *tar_flags, "--xz", "-cf", str(deb_buildroot / "data.tar.xz"), "-C", str(deb_package_dir), "."])
    run(["tar", *tar_flags, "--xz", "-cf", str(deb_buildroot / "control.tar.xz"), "-C", str(control_root), "."])
    with open(deb_buildroot / "debian-binary", "w") as f:
        f.write("2.0\n")

    final_deb_path = os.path.join(metadata.output_dir, metadata.artifact_name("deb"))
    # ar r appends, so drop any stale .deb to keep exactly these three members.
    if os.path.exists(final_deb_path):
        os.remove(final_deb_path)
    run(["ar", "rcD", final_deb_path, "debian-binary", "control.tar.xz", "data.tar.xz"], cwd=str(deb_buildroot))

    log(f"Built DEB: {final_deb_path}")

    return final_deb_path


def build_package_archive(metadata: BuildMetadata, package_dir: str) -> str:
    """Build a .tar.gz archive from the contents of the package directory. Return the path to the
    final .tar.gz archive."""

    archive_path = os.path.join(metadata.output_dir, metadata.artifact_name("tar.gz"))
    run(["tar", "czvf", archive_path, "-C", package_dir, "."])
    return archive_path


def ensure_rustup_toolchain_is_installed(args: argparse.Namespace):
    # Starting with v1.28, rustup will not install active toolchain by default,
    # (see https://blog.rust-lang.org/2025/03/02/Rustup-1.28.0.html#whats-new-in-rustup-1280)
    # and this is needed to install it:
    try:
        # Check if active toolchain is installed
        run(["rustup", "show", "active-toolchain"], cwd=args.root_dir)
    except subprocess.CalledProcessError:
        # If that fails, install toolchain
        run(["rustup", "toolchain", "install"], cwd=args.root_dir)


def build(args: argparse.Namespace) -> str:
    """Top-level build driver."""

    ensure_rustup_toolchain_is_installed(args)

    check_dependencies(args)
    metadata = get_build_metadata(args)

    binary_path = build_mountpoint_binary(metadata, args)
    attribution_path = build_attribution(metadata)

    package_dir = build_package_dir(metadata, binary_path, attribution_path)

    artifacts = []
    for ext in args.pkg_extensions:
        if ext.endswith("rpm"):
            artifacts.append(build_rpm(metadata, package_dir, ext))
        elif ext.endswith("deb"):
            commit_time = get_commit_time(metadata.cargoroot)
            artifacts.append(build_deb(metadata, package_dir, commit_time))
        elif ext.endswith("tar.gz"):
            artifacts.append(build_package_archive(metadata, package_dir))
        else:
            raise Exception(f"unable to infer package type from extension {ext}")  # noqa: TRY002

    for path in artifacts:
        os.chmod(path, 0o755)

    return artifacts


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("--root-dir", help="override the path to the Cargo workspace")
    p.add_argument("--expected-version", help="expected version number for the Mountpoint binary")
    p.add_argument("--official", action="store_true", help="build as an official release")
    p.add_argument(
        "--pkg-extensions",
        type=str,
        nargs='+',
        help="list of package extensions to be built",
        default=["rpm", "suse.rpm", "deb", "tar.gz"],
    )

    args = p.parse_args()

    p = build(args)
    print(p)
