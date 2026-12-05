#!/bin/sh
# A monorepo with two components, api (services/api) and web (apps/web), a sibling folder that
# shares the api prefix's first letters, and a repository cliff.toml that filters and skips
# commits, which must not drop any from the facts.
# Usage: sh fixtures/repos/monorepo.sh <new directory>
set -eu
. "$(dirname "$0")/lib.sh"
init "$1"

write .arz.toml 'version = 1
cliff = "cliff.toml"
audiences = ["engineering", "integrators"]

[components.api]
path = "services/api"

[components.web]
path = "apps/web"
audiences = ["engineering"]'
write cliff.toml '[changelog]
body = ""

[git]
conventional_commits = true
filter_unconventional = true
filter_commits = true
commit_parsers = [
  { message = "^chore\\(deps\\)", skip = true },
  { message = "^feat", group = "New" },
  { message = "^fix", group = "Fixed" },
]'
commit "chore: configure arz"
tag start

write services/api/main.rs "fn main() {}"
commit "feat(api): first endpoint"
write apps/web/index.html "<p>hello</p>"
commit "feat(web): first page"
write services/apiary/notes.txt "bees"
commit "docs: the apiary is not the api"
write services/api/lib.rs "pub fn helper() {}"
write apps/web/app.js "helper()"
commit "refactor: share a helper across api and web"
write README.md "# monorepo"
commit "docs: readme"
commit "chore: an empty commit"
git switch -q -c side
write services/api/side.rs "fn side() {}"
commit "fix(api): a fix on a side branch"
git switch -q main
write apps/web/package-lock.json "{}"
commit "chore(deps): bump web dependencies"
merge side "Merge branch 'side'"
tag end
