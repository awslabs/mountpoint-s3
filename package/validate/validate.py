#!/usr/bin/env python3

"""
Script for validating a Mountpoint release package.

This script validates the RPM and DEB packages and the gzip archive built for a Mountpoint release.
"""

import argparse
import os
import subprocess
import sys
from pathlib import Path

CONTAINER_ARTIFACTS_DIR = "/artifacts"

# Extension of the release package file the validate script for each package installs.
PACKAGE_EXTENSIONS = {
    "deb-ubuntu": "deb",
    "rpm-al2023": "rpm",
    "gzip-al2023": "tar.gz",
    "rpm-suse": "suse.rpm",
}


def artifact_mounts(args: argparse.Namespace, package: str) -> list[str]:
    """Check the local artifacts exist and return the docker arguments to mount them read-only."""

    file_name = f"mount-s3-{args.version}-{args.arch}.{PACKAGE_EXTENSIONS[package]}"
    mounts = []
    for name in (file_name, f"{file_name}.asc"):
        path = (args.artifacts_dir / name).resolve()
        if not path.is_file():
            raise Exception(f"missing artifact {name} in {args.artifacts_dir}")  # noqa: TRY002
        mounts.append(f"-v={path}:{CONTAINER_ARTIFACTS_DIR}/{name}:ro")
    mounts.append(f"--env=ARTIFACTS_DIR={CONTAINER_ARTIFACTS_DIR}")
    return mounts


def validate(args: argparse.Namespace) -> int:
    """Top-level driver."""

    package = f"{args.artifact}-{args.os}"
    if package == "deb-ubuntu":
        image = "public.ecr.aws/ubuntu/ubuntu:20.04"
    elif package == "rpm-al2023" or package == "gzip-al2023":
        image = "public.ecr.aws/amazonlinux/amazonlinux:2023"
    elif package == "rpm-suse":
        image = "registry.suse.com/bci/bci-base:15.6"
    else:
        raise Exception(  # noqa: TRY002
            f"unsupported OS {args.os} for {args.artifact}. Supported combinations are: deb-ubuntu, rpm-al2023, gzip-al2023, rpm-suse"
        )

    print("Validating Mountpoint Release Package")
    print(f"\tVersion: {args.version}")
    print(f"\tArch: {args.arch}")
    print(f"\tOS: {args.os}")
    print(f"\tArtifact: {args.artifact}")
    print(f"\tBucket: {args.bucket}")
    if args.artifacts_dir:
        print(f"\tArtifacts: {args.artifacts_dir}")
    print("\n")

    validate_script = f"validate-{package}.sh"
    scripts_dir = os.path.dirname(os.path.realpath(__file__))
    mounts = artifact_mounts(args, package) if args.artifacts_dir else []

    subprocess.run(["docker", "pull", image])  # noqa: PLW1510
    result = subprocess.run(  # noqa: PLW1510
        [
            "docker",
            "run",
            "--rm",
            "--cap-add=SYS_ADMIN",
            "--device=/dev/fuse",
            f"-v={scripts_dir}:/scripts",
            *mounts,
            f"--env=ARCH={args.arch}",
            f"--env=VERSION={args.version}",
            f"--env=BUCKET={args.bucket}",
            image,
            "/bin/bash",
            f"/scripts/{validate_script}",
        ]
    )
    return result.returncode


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("--version", help="the version number for the Mountpoint release", required=True)
    p.add_argument("--arch", help="the architecture to validate", required=True, choices=["x86_64", "arm64"])
    p.add_argument("--artifact", help="the artifact to validate", required=True, choices=["deb", "rpm", "gzip"])
    p.add_argument("--os", help="the OS to validate on", required=True, choices=["ubuntu", "al2023", "suse"])
    p.add_argument("--bucket", help="the public bucket to mount", required=True)
    p.add_argument(
        "--artifacts-dir",
        type=Path,
        help="validate the package and its .asc signature from this local directory instead of downloading them"
        " from the public release bucket (the signing KEYS are still downloaded from the public bucket)",
    )

    args = p.parse_args()

    sys.exit(validate(args))
