#!/bin/sh
# Components released by version rule (SPEC §2.4, §3.1; ARZ-29). `api` has the contract rule and
# `app` the default semver rule; each stretch of history starts at a release tag (on a commit of
# its own, which no component owns) and ends at a `case/<name>` tag, so `arz version --to-ref case/<name>` reads one case on its own. `lib` and
# `tool` have release tag globs that no tag matches, `tool` with its own initial version. The
# history ends in app commits after app-v2.1.1, so HEAD is a case too.
#
# api (the contract changes decide)        release tag, then case                  next version
#   api-v0.3.0  a breaking and a compatible change  case/api-0x-breaking       0.4.0
#   api-v0.4.0  a compatible change only            case/api-0x-compatible      0.4.1
#   api-v0.4.1  commits, no contract change         case/api-none               nothing to release
#   api-v1.0.0  a may-break change (WARN) only      case/api-1x-warn            2.0.0
#   api-v2.0.0  a compatible change only            case/api-1x-compatible      2.0.1
#   api-v2.0.1  the OpenAPI file is removed         case/api-spec-removed       3.0.0
#   api-v3.0.0  commits, no OpenAPI file at all     case/api-no-openapi         nothing to release
# app (Conventional Commits decide)
#   app-v0.4.1  fix, feat, breaking feat            case/app-0x-breaking        0.5.0
#   app-v0.5.0  feat, fix                           case/app-0x-feat            0.6.0
#   app-v0.6.0  fix, docs                           case/app-0x-other           0.6.1
#   app-v1.2.3  a BREAKING CHANGE footer            case/app-1x-breaking        2.0.0
#   app-v2.0.0  fix, feat                           case/app-1x-feat            2.1.0
#   app-v2.1.0  fix, chore                          case/app-1x-other           2.1.1
#   app-v2.1.1  no app commit                       case/app-none               nothing to release
#   app-v2.1.1  one fix after the none case         HEAD                        2.1.2
# Usage: sh fixtures/repos/version.sh <new directory>
set -eu
. "$(dirname "$0")/lib.sh"
init "$1"

# release <tag>: a release tag on a commit of its own, so that the case tag before it does not see it.
# A release is never the version its case computes: the next tag must not exist (tag-exists).
release() {
  commit "chore: release $1"
  tag "$1"
}

# change <path> <message>: commit a new file whose content is the message, so every commit
# belongs to the component whose folder holds the path.
change() {
  write "$1" "$2"
  commit "$2"
}

# spec <features>: write api/openapi.yaml with the endpoints and parameters named in the list.
spec() {
  has() { case " $1 " in *" $2 "*) return 0 ;; *) return 1 ;; esac; }
  out='openapi: 3.0.3
info: {title: items, version: "1"}
paths:
  /v1/items:
    get:
      parameters:
        - {name: q, in: query, required: false, schema: {type: string}}'
  if has "$1" legacy; then out="$out
        - {name: legacy, in: query, required: false, schema: {type: string}}"; fi
  if has "$1" page; then out="$out
        - {name: page, in: query, required: false, schema: {type: integer}}"; fi
  out="$out
      responses:
        \"200\": {description: ok}"
  if has "$1" post; then out="$out
    post:
      responses:
        \"201\": {description: created}"; fi
  if has "$1" old; then out="$out
  /v1/old:
    get:
      responses:
        \"200\": {description: ok}"; fi
  if has "$1" ping; then out="$out
  /v1/ping:
    get:
      responses:
        \"200\": {description: ok}"; fi
  write api/openapi.yaml "$out"
}

write .arz.toml 'version = 1

[components.api]
path = "api"
tags = "api-v*"
openapi = "api/openapi.yaml"
version_rule = "contract"

[components.app]
path = "app"
tags = "app-v*"

[components.lib]
path = "lib"
tags = "lib-v*"

[components.tool]
path = "tool"
tags = "tool-v*"
initial_version = "1.0.0"'
write README.md '# a monorepo with two released components'
spec "old legacy"
write api/README.md '# api'
write app/README.md '# app'
write lib/README.md '# lib'
write tool/README.md '# tool'
commit "chore: start"
tag api-v0.3.0

spec "old legacy post"
commit "feat(api): add POST /v1/items"
spec "legacy post"
commit "feat(api)!: remove /v1/old"
tag case/api-0x-breaking
release api-v0.5.0

spec "legacy post ping"
commit "feat(api): add GET /v1/ping"
tag case/api-0x-compatible
release api-v0.6.0

change api/notes.md "feat(api): write the API notes"
change api/guide.md "docs(api): add a guide"
tag case/api-none
release api-v1.0.0

spec "post ping"
commit "refactor(api): drop the legacy parameter"
tag case/api-1x-warn
release api-v2.1.0

spec "post ping page"
commit "feat(api): page the items"
tag case/api-1x-compatible
release api-v2.2.0

git rm -q api/openapi.yaml
commit "chore(api): move the contract to its own repository"
tag case/api-spec-removed
release api-v3.1.0

change api/changes.md "fix(api): note the move"
tag case/api-no-openapi

change app/start.md "chore(app): start the app"
tag app-v0.4.1
change app/a.md "fix(app): a fix"
change app/b.md "feat(app): a feature"
change app/c.md "feat(app)!: a breaking feature"
tag case/app-0x-breaking
release app-v0.7.0

change app/d.md "feat(app): another feature"
change app/e.md "fix(app): another fix"
tag case/app-0x-feat
release app-v0.9.0

change app/f.md "fix(app): a third fix"
change app/g.md "docs(app): a guide"
tag case/app-0x-other
release app-v1.2.3

change app/h.md "fix(app): drop the old flag

BREAKING CHANGE: the flag is gone"
tag case/app-1x-breaking
release app-v3.0.0

change app/i.md "fix(app): a fourth fix"
change app/j.md "feat(app): a new screen"
tag case/app-1x-feat
release app-v3.4.0

change app/k.md "fix(app): a fifth fix"
change app/l.md "chore(app): tidy up"
tag case/app-1x-other
release app-v3.5.0

change lib/m.md "docs(lib): describe the library"
tag case/app-none

change app/n.md "fix(app): a fix after the last release"
