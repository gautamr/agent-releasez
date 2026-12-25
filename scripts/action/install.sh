#!/usr/bin/env bash
# Usage: install.sh <bin-dir>
# Install arz, git-cliff and oasdiff into <bin-dir> for this machine, each verified before it is
# put there (ARZ-14). Nothing unverified is ever run: a download that fails its check is deleted
# and the script exits 1 before anything is installed from it.
#
# Environment:
#   ARZ_VERSION      the arz release to install (empty: ARZ_PIN of versions.sh)
#   ARZ_BINARY       an arz binary to use instead of a release (built by the caller; not verified)
#   ARZ_ACTION_REF   the ref the workflow pinned the Action to; when it is a full commit and
#                    ARZ_VERSION is empty, the release must have been built from that commit
#   ARZ_REPOSITORY   where arz releases come from (default gautamr/agent-releasez)
#   ARZ_RELEASE_BASE the download base of arz releases (default https://github.com/<repository>/
#                    releases/download); only https, or file:// for the Action's own tests
#   GH_TOKEN         for gh attestation verify
set -euo pipefail
bin=${1:?usage: install.sh <bin-dir>}
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
# shellcheck source=scripts/action/versions.sh
. "$here/versions.sh"
fail() { echo "::error title=arz action::$*" >&2; exit 1; }

repository=${ARZ_REPOSITORY:-gautamr/agent-releasez}
case "$repository" in
  */* | '') ;;
  *) fail "ARZ_REPOSITORY must be <owner>/<repository>" ;;
esac
case "$repository" in
  *[!A-Za-z0-9._/-]*) fail "ARZ_REPOSITORY may contain only letters, digits, '.', '_', '-' and one '/'" ;;
esac
base=${ARZ_RELEASE_BASE:-https://github.com/$repository/releases/download}
case "$base" in
  https://*) arz_proto='=https' ;;
  file://*) arz_proto='=file' ;;
  *) fail "ARZ_RELEASE_BASE must be an https:// URL" ;;
esac

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) target=x86_64-unknown-linux-musl oasdiff_asset=linux_amd64 ;;
  Linux-aarch64 | Linux-arm64) target=aarch64-unknown-linux-musl oasdiff_asset=linux_arm64 ;;
  Darwin-arm64) target=aarch64-apple-darwin oasdiff_asset=darwin_all ;;
  *) fail "arz has no release for $(uname -s) $(uname -m); use a Linux (x86_64, arm64) or macOS (arm64) runner" ;;
esac

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d ' ' -f 1
  else shasum -a 256 "$1" | cut -d ' ' -f 1
  fi
}

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# fetch <protocols> <url> <file>
fetch() {
  curl --proto "$1" --tlsv1.2 --fail --silent --show-error --location --retry 3 --output "$3" "$2" \
    || fail "cannot download $2"
}

# verify <file> <expected sha-256>: the file is deleted and the script fails on a mismatch.
verify() {
  case "$2" in
    [0-9a-f]*) ;;
    *) rm -f "$1"; fail "no SHA-256 to check $(basename "$1") against" ;;
  esac
  [ "${#2}" -eq 64 ] || { rm -f "$1"; fail "no SHA-256 to check $(basename "$1") against"; }
  actual=$(sha256 "$1")
  if [ "$actual" != "$2" ]; then
    rm -f "$1"
    fail "the SHA-256 of $(basename "$1") does not match: expected $2, got $actual; nothing was installed from it"
  fi
}

# take <archive> <name> <dest>: unpack the archive and copy the one regular file called <name>.
take() {
  mkdir "$work/unpack"
  tar -xzf "$1" -C "$work/unpack"
  found=$(find "$work/unpack" -type f -name "$2" | head -n 1)
  [ -n "$found" ] || fail "$(basename "$1") holds no $2"
  cp "$found" "$3"
  chmod 755 "$3"
  rm -rf "$work/unpack"
}

mkdir -p "$bin"

# arz: the release's SHA256SUMS, then its build provenance attestation, before it is unpacked.
if [ -n "${ARZ_BINARY:-}" ]; then
  [ -f "$ARZ_BINARY" ] && [ -x "$ARZ_BINARY" ] || fail "binary $ARZ_BINARY is not an executable file"
  cp "$ARZ_BINARY" "$bin/arz"
  echo "::notice title=arz action::using the arz binary given by the binary input; it was not downloaded or verified"
else
  version=${ARZ_VERSION:-$ARZ_PIN}
  case "$version" in
    '' | *[!0-9A-Za-z.-]* | [!0-9]*) fail "version must be a release version such as 0.1.0" ;;
  esac
  archive=arz-$version-$target.tar.gz
  fetch "$arz_proto" "$base/v$version/SHA256SUMS" "$work/SHA256SUMS"
  fetch "$arz_proto" "$base/v$version/$archive" "$work/$archive"
  expected=$(awk -v name="$archive" '$2 == name { print $1 }' "$work/SHA256SUMS")
  verify "$work/$archive" "$expected"
  # The Action pinned to a commit installs the release built from that very commit, so a tag put on
  # another commit cannot hand it a build (the ARZ-14 security review). With an explicit version,
  # or the Action pinned to a tag, the tag and the signer workflow are what bind it.
  digest=()
  case "${ARZ_ACTION_REF:-}" in
    [0-9a-f]*)
      if [ -z "${ARZ_VERSION:-}" ] && [ "${#ARZ_ACTION_REF}" -eq 40 ] && [ -z "$(printf '%s' "$ARZ_ACTION_REF" | tr -d '0-9a-f')" ]; then
        digest=(--source-digest "$ARZ_ACTION_REF")
      fi
      ;;
  esac
  gh attestation verify "$work/$archive" \
    --repo "$repository" \
    --signer-workflow "$repository/.github/workflows/release.yml" \
    --source-ref "refs/tags/v$version" \
    "${digest[@]}" \
    --deny-self-hosted-runners > /dev/null \
    || { rm -f "$work/$archive"; fail "the build provenance attestation of $archive does not verify (pin the Action to the commit of tag v$version, or set version); nothing was installed from it"; }
  take "$work/$archive" arz "$bin/arz"
  [ "$(env -u GH_TOKEN "$bin/arz" --version)" = "arz $version" ] || { rm -f "$bin/arz"; fail "the installed arz is not version $version"; }
fi

# git-cliff and oasdiff: pinned digests, so the download host cannot change them.
case "$target" in
  x86_64-unknown-linux-musl) cliff_sha=$GIT_CLIFF_SHA256_X86_64_UNKNOWN_LINUX_MUSL oasdiff_sha=$OASDIFF_SHA256_LINUX_AMD64 ;;
  aarch64-unknown-linux-musl) cliff_sha=$GIT_CLIFF_SHA256_AARCH64_UNKNOWN_LINUX_MUSL oasdiff_sha=$OASDIFF_SHA256_LINUX_ARM64 ;;
  aarch64-apple-darwin) cliff_sha=$GIT_CLIFF_SHA256_AARCH64_APPLE_DARWIN oasdiff_sha=$OASDIFF_SHA256_DARWIN_ALL ;;
esac
cliff=git-cliff-$GIT_CLIFF_VERSION-$target.tar.gz
fetch '=https' "https://github.com/orhun/git-cliff/releases/download/v$GIT_CLIFF_VERSION/$cliff" "$work/$cliff"
verify "$work/$cliff" "$cliff_sha"
take "$work/$cliff" git-cliff "$bin/git-cliff"

oasdiff=oasdiff_${OASDIFF_VERSION}_$oasdiff_asset.tar.gz
fetch '=https' "https://github.com/oasdiff/oasdiff/releases/download/v$OASDIFF_VERSION/$oasdiff" "$work/$oasdiff"
verify "$work/$oasdiff" "$oasdiff_sha"
take "$work/$oasdiff" oasdiff "$bin/oasdiff"

echo "arz action: installed $(env -u GH_TOKEN "$bin/arz" --version), git-cliff $GIT_CLIFF_VERSION and oasdiff $OASDIFF_VERSION in $bin"
