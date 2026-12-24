#!/bin/sh
# Print, one per line, the Rust target triples a release carries (ARZ-10 AC #4): Linux x86_64 and
# arm64 as static musl binaries, and macOS on Apple silicon. The release workflow's build matrix
# must name the same triples; the release job checks that it got exactly these.
set -eu
printf '%s\n' aarch64-apple-darwin aarch64-unknown-linux-musl x86_64-unknown-linux-musl
