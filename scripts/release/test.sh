#!/bin/sh
# Tests of the release scripts (ARZ-10), run by `mise run release:test` and by the release
# workflow before it builds anything. Each case says what must hold; the first failure stops.
set -eu
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH='' cd -- "$here/../.." && pwd)
fail() { echo "release test: $*" >&2; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

version=$("$here/crate-version.sh")
case "$version" in
  [0-9]*.[0-9]*.[0-9]*) ;;
  *) fail "crate-version printed '$version'" ;;
esac

# check-tag: the crate's own version passes; a wrong version, build metadata, a leading zero, no
# v, a line break and shell text fail, and none of them is run.
[ "$("$here/check-tag.sh" "v$version")" = "$version" ] || fail "v$version was refused"
# shellcheck disable=SC2016 # the single-quoted tag must stay unexpanded: it tests that nothing runs it
for bad in "v9.9.9" "v$version+build.1" "v01.0.0" "$version" "v$version
v$version" 'v$(touch '"$work"'/ran).0.0' "v$version; touch $work/ran"; do
  if "$here/check-tag.sh" "$bad" > /dev/null 2>&1; then fail "a bad tag passed"; fi
done
[ ! -e "$work/ran" ] || fail "a tag was run as code"

# release-targets and release-files: three targets, one archive each, named for mise.
[ "$("$here/release-targets.sh" | wc -l | tr -d ' ')" = 3 ] || fail "release-targets names not 3 targets"
[ "$("$here/release-files.sh" 1.2.3 | head -n 1)" = arz-1.2.3-aarch64-apple-darwin.tar.gz ] \
  || fail "release-files names an unexpected first archive"
if "$here/release-files.sh" '1.2.3/../x' > /dev/null 2>&1; then fail "release-files took a path"; fi

# package: the archive holds arz, LICENSE and README.md in one folder, its sum checks, and two
# runs give the same bytes.
printf '#!/bin/sh\necho arz %s\n' "$version" > "$work/arz"
"$here/package.sh" x86_64-unknown-linux-musl 1.2.3 "$work/arz" "$work/a" > /dev/null
"$here/package.sh" x86_64-unknown-linux-musl 1.2.3 "$work/arz" "$work/b" > /dev/null
archive=arz-1.2.3-x86_64-unknown-linux-musl.tar.gz
cmp "$work/a/$archive" "$work/b/$archive" || fail "two packages differ"
# GNU tar lists the folder too and bsdtar does not, so only the files are compared.
listing=$(tar -tzf "$work/a/$archive" | grep -v '/$' | LC_ALL=C sort | tr '\n' ' ')
[ "$listing" = "arz-1.2.3-x86_64-unknown-linux-musl/LICENSE arz-1.2.3-x86_64-unknown-linux-musl/README.md arz-1.2.3-x86_64-unknown-linux-musl/arz " ] \
  || fail "the archive holds: $listing"
(cd "$work/a" && if command -v sha256sum > /dev/null 2>&1; then sha256sum --check --quiet "$archive.sha256"; else shasum -a 256 --check --quiet "$archive.sha256"; fi) \
  || fail "the sum does not check"
if "$here/package.sh" 'x86_64;rm' 1.2.3 "$work/arz" "$work/c" > /dev/null 2>&1; then fail "package took shell text"; fi

# collect-release-files: the archives of every target are taken; an extra file, an extra artifact
# or a missing archive fails.
make_artifacts() {
  rm -rf "$work/artifacts" "$work/dist"
  for target in $("$here/release-targets.sh"); do
    mkdir -p "$work/artifacts/arz-$target"
    touch "$work/artifacts/arz-$target/arz-1.2.3-$target.tar.gz" "$work/artifacts/arz-$target/arz-1.2.3-$target.tar.gz.sha256"
  done
}
make_artifacts
"$here/collect-release-files.sh" 1.2.3 "$work/artifacts" "$work/dist" > /dev/null || fail "collect refused good artifacts"
[ "$(find "$work/dist" -type f | wc -l | tr -d ' ')" = 6 ] || fail "collect did not take 6 files"
make_artifacts
touch "$work/artifacts/arz-aarch64-apple-darwin/extra"
if "$here/collect-release-files.sh" 1.2.3 "$work/artifacts" "$work/dist" > /dev/null 2>&1; then fail "collect took an extra file"; fi
make_artifacts
mkdir "$work/artifacts/arz-other"
if "$here/collect-release-files.sh" 1.2.3 "$work/artifacts" "$work/dist" > /dev/null 2>&1; then fail "collect took an extra artifact"; fi
make_artifacts
rm "$work/artifacts/arz-x86_64-unknown-linux-musl/arz-1.2.3-x86_64-unknown-linux-musl.tar.gz"
if "$here/collect-release-files.sh" 1.2.3 "$work/artifacts" "$work/dist" > /dev/null 2>&1; then fail "collect passed a missing archive"; fi

# changelog-section and release-notes, on a changelog of their own so that they do not depend on
# what CHANGELOG.md holds today: a version takes its section; a version without one gives no
# notes; a pre-release takes the Unreleased section and the install lines.
cat > "$work/CHANGELOG.md" <<'EOF'
# Changelog

## [Unreleased]

- Something not released yet.

## [99.0.0] - 2026-01-01

- Something released.
EOF
export ARZ_CHANGELOG="$work/CHANGELOG.md"
[ "$("$here/changelog-section.sh" 99.0.0)" = "- Something released." ] || fail "the section of 99.0.0 is wrong"
[ -z "$("$here/release-notes.sh" 98.0.0)" ] || fail "a version without a section got notes"
notes=$("$here/release-notes.sh" 99.0.0-rc.1)
case "$notes" in
  *"mise use github:gautamr/agent-releasez@99.0.0-rc.1"*"gh attestation verify"*) ;;
  *) fail "the notes of a pre-release lack the install or verify lines" ;;
esac
case "$notes" in *"Something not released yet."*) ;; *) fail "the notes of a pre-release lack the Unreleased section" ;; esac
unset ARZ_CHANGELOG

# The real CHANGELOG.md: an Unreleased heading, and a section for the crate's version once it is
# released (the release pull request adds it, so a tag never meets a version without notes).
grep -q '^## \[Unreleased\]' "$root/CHANGELOG.md" || fail "CHANGELOG.md has no Unreleased heading"
crate=$("$here/crate-version.sh")
if [ "$crate" != 0.0.0 ]; then
  [ -n "$("$here/changelog-section.sh" "$crate")" ] || fail "CHANGELOG.md has no section for $crate"
fi
[ -f "$root/LICENSE" ] && [ -f "$root/README.md" ] || fail "LICENSE or README.md is missing"
echo "release test: all cases pass"
