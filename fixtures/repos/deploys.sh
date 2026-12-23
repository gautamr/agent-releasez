#!/bin/sh
# Deploys of two components (ARZ-7): api to production through deploy tags, mobile to beta through
# deploy tags written at upload with a build number. arz tag runs git with the repository's own
# configuration only, so the fixture sets its identity there.
#
#   deploy/api/production/20260101T030000Z   on "feat(api): a"        first deploy
#   deploy/api/production/20260101T060000Z   on "feat(api): c"        second deploy
#   deploy/mobile/beta/20260101T080000Z      on "feat(mobile): m"     build 41
#   deploy/mobile/beta/20260101T100000Z      on "fix(mobile): n"      build 42
#   HEAD "feat(api): e"                                               not deployed
#
# Usage: sh fixtures/repos/deploys.sh <new directory>
set -eu
. "$(dirname "$0")/lib.sh"
init "$1"
git config user.name Fixture
git config user.email fixture@example.invalid

# deploy <tag> <confirmation> [<build>]: an annotated deploy tag on HEAD, as arz tag writes it.
deploy() {
  next_time
  subject=$(printf '%s' "$1" | awk -F/ '{ print "Deploy of " $2 " to " $3 }')
  if [ $# -ge 3 ]; then
    git tag -a "$1" -m "$subject" -m "Confirmed-by: $2
Build: $3"
  else
    git tag -a "$1" -m "$subject" -m "Confirmed-by: $2"
  fi
}

cat >.arz.toml <<'EOF'
version = 1

[components.api]
path = "api"

[components.api.environments.production]
anchor = "deploy-tag"

[components.api.environments.staging]
anchor = "endpoint"
url = "https://staging.example.test/version"
field = "commit"

[components.mobile]
path = "mobile"

[components.mobile.environments.beta]
anchor = "build"
EOF
git add .arz.toml
commit "chore: start"

write api/a.txt "a"
commit "feat(api): a"
deploy deploy/api/production/20260101T030000Z https://ci.example.test/runs/1

write api/b.txt "b"
commit "fix(api): b"
write api/c.txt "c"
commit "feat(api): c"
deploy deploy/api/production/20260101T060000Z https://ci.example.test/runs/2

write mobile/m.txt "m"
commit "feat(mobile): m"
deploy deploy/mobile/beta/20260101T080000Z https://ci.example.test/runs/3 41

write mobile/n.txt "n"
commit "fix(mobile): n"
deploy deploy/mobile/beta/20260101T100000Z https://ci.example.test/runs/4 42

write api/d.txt "d"
commit "feat(api): d"
write api/e.txt "e"
commit "feat(api): e"
