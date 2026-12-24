#!/bin/sh
# Usage: release-files.sh <version>
# Print, one per line, the names of the archives a release of <version> carries besides their
# .sha256 files and SHA256SUMS: one per target of release-targets.sh. The release job checks,
# attests and uploads exactly these names, so a missing or an extra file stops the release.
# <version> was validated as semver by check-tag.sh.
set -eu
version=${1:?usage: release-files.sh <version>}
case "$version" in
  '' | *[!A-Za-z0-9.-]*) echo "release-files: bad version" >&2; exit 1 ;;
esac
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
"$here/release-targets.sh" | while read -r target; do
  echo "arz-$version-$target.tar.gz"
done
