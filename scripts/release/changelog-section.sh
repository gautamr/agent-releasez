#!/bin/sh
# Usage: changelog-section.sh <version>
# Print the body of the CHANGELOG.md section `## [<version>]` (without its heading), up to the next
# `## ` heading, with leading and trailing blank lines removed. Print nothing if there is no such
# section. The release workflow uses it for the notes of a GitHub release (ARZ-10). ARZ_CHANGELOG
# names another file, for the release scripts' own tests.
set -eu
version=${1:?usage: changelog-section.sh <version>}
root=$(CDPATH='' cd -- "$(dirname -- "$0")/../.." && pwd)
awk -v version="$version" '
  # A section heading is `## [<version>]`, optionally followed by a date. Compare as text, not as a pattern.
  /^## / {
    if (in_section) exit
    prefix = "## [" version "]"
    in_section = (substr($0, 1, length(prefix)) == prefix)
    next
  }
  in_section { lines[++count] = $0 }
  END {
    first = 1
    while (first <= count && lines[first] ~ /^[ \t]*$/) first++
    last = count
    while (last >= first && lines[last] ~ /^[ \t]*$/) last--
    for (i = first; i <= last; i++) print lines[i]
  }
' "${ARZ_CHANGELOG:-$root/CHANGELOG.md}"
