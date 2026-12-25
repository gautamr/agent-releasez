#!/bin/sh
# Usage: history.sh
# Make sure the checkout in the working directory has the history and the tags arz needs
# (ARZ-14, SPEC §7): a shallow clone is deepened with its tags, and a clone without tags fetches
# them. When the history cannot be fetched, the step fails with the fix. GH_TOKEN, when set, is
# given to this one fetch as an HTTP header, masked, and never written to .git/config.
set -eu
fail() { echo "::error title=arz action::$*" >&2; exit 3; }
git rev-parse --git-dir > /dev/null 2>&1 || fail "the working directory is not a git checkout; run actions/checkout first"

auth() {
  if [ -n "${GH_TOKEN:-}" ]; then
    basic=$(printf 'x-access-token:%s' "$GH_TOKEN" | base64 | tr -d '\n')
    echo "::add-mask::$basic"
    # Through the environment of this one git, not its arguments, which the process list shows.
    GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=http.https://github.com/.extraheader \
      GIT_CONFIG_VALUE_0="AUTHORIZATION: basic $basic" git "$@"
  else
    git "$@"
  fi
}

if [ "$(git rev-parse --is-shallow-repository)" = true ]; then
  echo "arz action: the checkout is shallow; fetching its history and tags"
  auth fetch --quiet --unshallow --tags --no-recurse-submodules origin \
    || fail "the checkout is shallow and its history could not be fetched; check out with actions/checkout and fetch-depth: 0"
elif [ -z "$(git tag --list | head -n 1)" ]; then
  echo "arz action: the checkout has no tags; fetching them"
  auth fetch --quiet --tags --no-recurse-submodules origin \
    || echo "::warning title=arz action::the tags could not be fetched; arz reports what it misses"
fi
