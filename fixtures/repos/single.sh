#!/bin/sh
# A single repository with no .arz.toml: one component, `default`, for the whole repository.
# Usage: sh fixtures/repos/single.sh <new directory>
set -eu
. "$(dirname "$0")/lib.sh"
init "$1"

write README.md "# app"
commit "chore: start"
tag v1.0.0

write src/a.txt "a"
commit "feat(core): add a"
write src/b.txt "b"
commit "$(printf 'fix(core)!: move b\n\nWhy it moved.\n\nBREAKING CHANGE: b now lives in src/b.txt\nRefs: #1')"
git switch -q -c side
write src/side.txt "side"
commit "feat: side work"
git switch -q main
write src/c.txt "c"
commit "random unconventional message"
write Cargo.lock "x 1.0.1"
commit "chore(deps): bump x"
commit "chore: an empty commit"
merge side "Merge branch 'side'"
commit "$(printf 'docs: a tab\there, a bidi override \342\200\256 and an escape \033[31m')"
tag v1.1.0

# A branch rebased away from main after v1.0.0: neither end is an ancestor of the other.
git switch -q -c rebased v1.0.0
write src/a.txt "a, rewritten"
commit "feat(core): add a, rewritten"
git switch -q main
