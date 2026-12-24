#!/bin/sh
# Usage: collect-release-files.sh <version> <artifacts-dir> <dist-dir>
# Gather the files of a release from the downloaded build artifacts into <dist-dir> (ARZ-10).
# <artifacts-dir> holds one folder per artifact, named after it (download-artifact without
# merge-multiple). Artifact arz-<target> may contribute only that target's archive and its
# .sha256. Any other file or folder, a missing file, a file that is not a regular file, an
# artifact that is not one of the targets, or a name that would land in <dist-dir> twice fails the
# script, so a job that uploads more than its own files cannot replace a file another job made.
# <dist-dir> must not exist or must be empty. <version> was validated as semver by check-tag.sh.
set -eu
version=${1:?usage: collect-release-files.sh <version> <artifacts-dir> <dist-dir>}
artifacts=${2:?missing artifacts directory}
dist=${3:?missing dist directory}
fail() { echo "collect-release-files: $*" >&2; exit 1; }
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)

case "$version" in
  '' | *[!A-Za-z0-9.-]*) fail "bad version" ;;
esac
[ -d "$artifacts" ] && [ ! -L "$artifacts" ] || fail "$artifacts is not a folder"
mkdir -p "$dist"
[ -z "$(ls -A "$dist")" ] || fail "$dist is not empty"

# take <artifact> <file>...: every entry of the artifact's folder must be one of the files named,
# and each of them must be a regular file; they are copied to <dist-dir> unless the name is there.
take() {
  artifact=$1
  shift
  folder=$artifacts/$artifact
  [ -d "$folder" ] && [ ! -L "$folder" ] || fail "artifact $artifact is missing"
  for entry in "$folder"/* "$folder"/.[!.]* "$folder"/..?*; do
    { [ -e "$entry" ] || [ -L "$entry" ]; } || continue
    name=${entry##*/}
    allowed=false
    for want in "$@"; do
      [ "$name" = "$want" ] && allowed=true
    done
    [ "$allowed" = true ] || fail "artifact $artifact holds an unexpected entry: $name"
  done
  for name in "$@"; do
    file=$folder/$name
    { [ -f "$file" ] && [ ! -L "$file" ]; } || fail "artifact $artifact has no regular file $name"
    { [ ! -e "$dist/$name" ] && [ ! -L "$dist/$name" ]; } || fail "$name would be collected twice"
    cp "$file" "$dist/$name"
  done
}

targets=$("$here/release-targets.sh")
for target in $targets; do
  take "arz-$target" "arz-$version-$target.tar.gz" "arz-$version-$target.tar.gz.sha256"
done

# Nothing else was downloaded: the targets' artifacts are all there is.
for entry in "$artifacts"/* "$artifacts"/.[!.]* "$artifacts"/..?*; do
  { [ -e "$entry" ] || [ -L "$entry" ]; } || continue
  known=false
  for target in $targets; do
    [ "${entry##*/}" = "arz-$target" ] && known=true
  done
  [ "$known" = true ] || fail "unexpected artifact: ${entry##*/}"
done
echo "collect-release-files: the archives of $(printf '%s\n' $targets | wc -l | tr -d ' ') targets in $dist"
