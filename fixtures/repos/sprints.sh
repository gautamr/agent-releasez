#!/bin/sh
# Releases and sprint tags of one component (SPEC §2.3): release tags app-v*, and each sprint
# tagged sprint/app/<n> on the commit of its last release. Some commits are made just before
# midnight and released just after, to show that dates never decide which sprint holds them.
# Usage: sh fixtures/repos/sprints.sh <new directory>
set -eu
. "$(dirname "$0")/lib.sh"
init "$1"

# at <seconds after 2026-01-01T00:00:00Z>: the time of the next commit or tag.
at() {
  tick=$((1767225600 + $1 - 3600))
}

write .arz.toml 'version = 1

[components.app]
tags = "app-v*"'
write README.md "# app"
at 0
commit "chore: start"
tag app-v1.0.0
tag sprint/app/1

# Sprint 2: two releases.
write src/a.txt "a"
at 84000 # 2026-01-01T23:20:00Z
commit "feat: add a"
write src/b.txt "b"
at 86340 # 2026-01-01T23:59:00Z, just before midnight
commit "fix: b before midnight"
at 86460 # 2026-01-02T00:01:00Z, released just after
tag app-v1.1.0
write src/c.txt "c"
at 90000
commit "feat: add c"
tag app-v1.2.0

# Sprint 3: one release, from a merged side branch. Its commit is made at 23:59, before the
# sprint 2 close is tagged at 23:59:30 and before midnight, yet it belongs to sprint 3: the close
# is on app-v1.2.0, and the commit is released after it.
git switch -q -c side
write src/d.txt "d"
at 172740 # 2026-01-02T23:59:00Z
commit "feat: d on a side branch"
git switch -q main
at 172770 # 2026-01-02T23:59:30Z
tag sprint/app/2
at 172800
merge side "Merge branch 'side'"
at 172860 # 2026-01-03T00:01:00Z
tag app-v1.3.0
tag sprint/app/3

# A tag that is no release of app.
tag other-v1.0.0
