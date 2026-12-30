#!/bin/bash
# Print the commits compared and a Markdown table comparing the stripped size of `mount-s3` in the
# package of each architecture with the latest release's and, if BASE_REF is set, with the base branch's
# sizes in the size directory. Then write the package sizes to the size directory. Set the step output
# `changed` to true if a size differs from the base branch's by at least CHANGE_THRESHOLD_PERCENT.
#
# Usage: check-binary-size.sh <packages dir> <releases dir> <size dir>
#
# For each architecture, <packages dir>/packages-<arch>/ has the package archive,
# <releases dir>/<arch>.tar.gz is the latest release's archive and <size dir>/<arch> has a size in bytes.
# COMMIT is the commit of the packages. BASE_KEY, if set, is the cache key of the base branch's sizes,
# which ends with their commit.
set -euo pipefail
# Also exit on errors inside command substitutions, such as a failed measurement.
shopt -s inherit_errexit

if [ $# -ne 3 ]; then
  echo "Usage: $0 <packages dir> <releases dir> <size dir>" >&2
  exit 2
fi

work_dir=$(mktemp -d "${RUNNER_TEMP:-/tmp}/binary-size.XXXXXX")
trap 'rm -rf "$work_dir"' EXIT

# Print the version and the stripped binary size, in bytes, of the package archive $1.
measure() {
  local dir version size
  dir=$(mktemp -d "$work_dir/package.XXXXXX")
  tar -xzf "$1" -C "$dir"
  strip -o "$dir/mount-s3.stripped" "$dir/bin/mount-s3"
  version=$(cat "$dir/VERSION")
  size=$(stat -c %s "$dir/mount-s3.stripped")
  echo "$version $size"
}

# Print a Markdown link to commit $1.
commit_link() {
  echo "[\`${1:0:7}\`]($GITHUB_SERVER_URL/$GITHUB_REPOSITORY/commit/$1)"
}

# Print a size in bytes as MiB.
mib() {
  awk -v b="$1" 'BEGIN { printf "%.2f MiB", b / 1048576 }'
}

# Print the change from $2 to $1 bytes, in KiB or MiB, and as a percentage.
change() {
  awk -v new="$1" -v old="$2" 'BEGIN {
    d = new - old
    if (d >= 1048576 || d <= -1048576) printf "%+.2f MiB", d / 1048576; else printf "%+.1f KiB", d / 1024
    printf " (%+.2f%%)", d * 100 / old
  }'
}

mkdir -p "$3"
rows=
changed=false
for arch in x86_64 aarch64; do
  release=$(measure "$2/$arch.tar.gz")
  package=$(measure "$1/packages-$arch"/mount-s3*.tar.gz)
  read -r release_version release_size <<< "$release"
  read -r _ size <<< "$package"

  row="| $arch | $(mib "$size") |"
  if [ -n "${BASE_REF:-}" ]; then
    if [ -f "$3/$arch" ]; then
      base_size=$(cat "$3/$arch")
      if ! [[ "$base_size" =~ ^[1-9][0-9]*$ ]]; then
        echo "Invalid size in $3/$arch" >&2
        exit 1
      fi
      row+=" $(mib "$base_size") | $(change "$size" "$base_size") |"
      if awk -v new="$size" -v old="$base_size" -v t="$CHANGE_THRESHOLD_PERCENT" \
        'BEGIN { p = (new - old) * 100 / old; exit !(p >= t || -p >= t) }'; then
        changed=true
      fi
    else
      row+=" not available | not available |"
    fi
  fi
  rows+="$row $(mib "$release_size") | $(change "$size" "$release_size") |"$'\n'
  echo "$size" > "$3/$arch"
done

measured="Measured at $(commit_link "$COMMIT")"
if [ -n "${BASE_KEY:-}" ]; then
  base_commit=${BASE_KEY##*-}
  if [[ "$base_commit" =~ ^[0-9a-f]{40}$ ]]; then
    measured+=", against \`$BASE_REF\` at $(commit_link "$base_commit")"
  else
    measured+=", against \`$BASE_REF\` at an unknown commit (invalid cache key)"
  fi
fi

echo "## Binary size"
echo
echo "$measured."
echo
if [ -n "${BASE_REF:-}" ]; then
  echo "| Architecture | This build | \`$BASE_REF\` | Change from \`$BASE_REF\` | $release_version | Change from $release_version |"
  echo "|---|---|---|---|---|---|"
else
  echo "| Architecture | This build | $release_version | Change from $release_version |"
  echo "|---|---|---|---|"
fi
printf '%s' "$rows"

echo "changed=$changed" >> "${GITHUB_OUTPUT:-/dev/null}"
