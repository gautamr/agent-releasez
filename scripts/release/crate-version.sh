#!/bin/sh
# Print the version of the arz crate: the `version` key of the [package] table of
# crates/arz/Cargo.toml. The release workflow compares a pushed tag with it (ARZ-10).
set -eu
root=$(CDPATH='' cd -- "$(dirname -- "$0")/../.." && pwd)
version=$(awk '
  /^\[package\]/ { in_package = 1; next }
  /^\[/ { in_package = 0 }
  in_package && /^version[ \t]*=/ {
    value = $0
    sub(/^version[ \t]*=[ \t]*"/, "", value)
    sub(/".*$/, "", value)
    print value
    exit
  }
' "$root/crates/arz/Cargo.toml")
if [ -z "$version" ]; then
  echo "crate-version: no version found in crates/arz/Cargo.toml" >&2
  exit 1
fi
printf '%s\n' "$version"
