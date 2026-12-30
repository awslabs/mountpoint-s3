# Validation of a Release Package

The scripts in this directory can be used to validate the artifacts for a released version of Mountpoint.

The `validate.py` python script validates the RPM and DEB packages and the gzip archive for the given Mountpoint release. The script runs a docker container for the specified OS, downloads the Mountpoint package, verifies its signature, and proceeds to installs it. Then, it will use the installed binary to mount the specified bucket and list its content.

To see the available options, run:

    python3 validate.py --help

To validate artifacts downloaded to a local directory (for example, before they are published to the release bucket), pass `--artifacts-dir`.
The directory must contain the package file for the selected artifact and OS together with its `.asc` signature, named as in the release bucket (for example, `mount-s3-1.25.0-x86_64.rpm` and `mount-s3-1.25.0-x86_64.rpm.asc`).
These two files are mounted read-only into the container in place of the download.
The signature is still verified against the public `KEYS` file from the release bucket:

    python3 validate.py --version 1.25.0 --arch x86_64 --artifact rpm --os al2023 --bucket <public-bucket> --artifacts-dir ./artifacts
