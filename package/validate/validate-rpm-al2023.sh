#! /bin/sh
set -e

dnf install -y --allowerasing wget gnupg2
cd /tmp

if [ -n "$ARTIFACTS_DIR" ]; then
    cp "$ARTIFACTS_DIR"/mount-s3-"$VERSION"-"$ARCH".rpm "$ARTIFACTS_DIR"/mount-s3-"$VERSION"-"$ARCH".rpm.asc .
else
    wget https://s3.amazonaws.com/mountpoint-s3-release/$VERSION/$ARCH/mount-s3-$VERSION-$ARCH.rpm
    wget https://s3.amazonaws.com/mountpoint-s3-release/$VERSION/$ARCH/mount-s3-$VERSION-$ARCH.rpm.asc
fi

wget https://s3.amazonaws.com/mountpoint-s3-release/public_keys/KEYS
gpg --import KEYS
gpg --verify mount-s3-$VERSION-$ARCH.rpm.asc mount-s3-$VERSION-$ARCH.rpm

dnf install -y ./mount-s3-$VERSION-$ARCH.rpm

. $(dirname "$0")/test-mount-s3.sh