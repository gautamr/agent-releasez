#!/usr/bin/env bash
# Tests of the Action's scripts (ARZ-14), outside a runner: `mise run action:test`, and the rust
# job of ci.yml on Linux and macOS. ARZ_TEST_BINARY names the arz to test (default: a debug build
# at target/debug/arz). git-cliff and oasdiff must be on PATH at the pinned versions.
# shellcheck disable=SC2015 # "[ a ] && [ b ] || fail": fail must run when either test fails
set -euo pipefail
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH='' cd -- "$here/../.." && pwd)
arz=${ARZ_TEST_BINARY:-$root/target/debug/arz}
fail() { echo "action test: $*" >&2; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
[ -x "$arz" ] || fail "no arz at $arz; run cargo build first"
mkdir "$work/bin"
cp "$arz" "$work/bin/arz"
export PATH="$work/bin:$PATH" RUNNER_TEMP="$work"

# The pins: the tool versions equal mise.toml's and those compiled into arz; ARZ_PIN is a version.
# shellcheck source=scripts/action/versions.sh
. "$here/versions.sh"
grep -q "^\"git-cliff\" = \"$GIT_CLIFF_VERSION\"" "$root/mise.toml" || fail "git-cliff $GIT_CLIFF_VERSION is not mise.toml's"
grep -q "^\"github:oasdiff/oasdiff\" = \"$OASDIFF_VERSION\"" "$root/mise.toml" || fail "oasdiff $OASDIFF_VERSION is not mise.toml's"
grep -q "pub const VERSION: &str = \"$GIT_CLIFF_VERSION\";" "$root/crates/arz-core/src/cliff.rs" || fail "git-cliff $GIT_CLIFF_VERSION is not arz's pin"
grep -q "pub const OASDIFF_VERSION: &str = \"$OASDIFF_VERSION\";" "$root/crates/arz-core/src/contract.rs" || fail "oasdiff $OASDIFF_VERSION is not arz's pin"
crate=$(awk '/^\[package\]/{p=1;next} /^\[/{p=0} p && /^version/{gsub(/.*= *"|".*/,""); print; exit}' "$root/crates/arz/Cargo.toml")
[ "$ARZ_PIN" = "$crate" ] || fail "ARZ_PIN $ARZ_PIN is not crates/arz's version $crate"

# AC #3: a release whose archive does not match its SHA256SUMS installs nothing, and nothing
# from it runs; the check comes before the attestation, so it needs no network.
mkdir -p "$work/release/v9.9.9"
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) target=x86_64-unknown-linux-musl ;;
  Linux-aarch64 | Linux-arm64) target=aarch64-unknown-linux-musl ;;
  Darwin-arm64) target=aarch64-apple-darwin ;;
  *) fail "no release target for this machine" ;;
esac
mkdir "$work/fake/"
printf '#!/bin/sh\ntouch "%s/ran"\n' "$work" > "$work/fake/arz"
chmod 755 "$work/fake/arz"
tar -czf "$work/release/v9.9.9/arz-9.9.9-$target.tar.gz" -C "$work/fake" arz
printf '%064d  arz-9.9.9-%s.tar.gz\n' 0 "$target" > "$work/release/v9.9.9/SHA256SUMS"
if ARZ_VERSION=9.9.9 ARZ_RELEASE_BASE="file://$work/release" "$here/install.sh" "$work/installed" 2> "$work/install.err"; then
  fail "a tampered release was installed"
fi
grep -q "does not match" "$work/install.err" || fail "the tampered release failed for another reason: $(cat "$work/install.err")"
[ ! -e "$work/installed/arz" ] && [ ! -e "$work/ran" ] || fail "something from the tampered release was installed or run"
# A release that matches its sums reaches the attestation check, with the Action's commit as the
# source digest when the Action is pinned to a commit; a failed check installs nothing. A fake gh
# records its arguments and refuses.
good=$(sha256sum "$work/release/v9.9.9/arz-9.9.9-$target.tar.gz" 2> /dev/null || shasum -a 256 "$work/release/v9.9.9/arz-9.9.9-$target.tar.gz")
printf '%s  arz-9.9.9-%s.tar.gz\n' "${good%% *}" "$target" > "$work/release/v9.9.9/SHA256SUMS"
mkdir "$work/fakegh"
printf '#!/bin/sh\nprintf "%%s\\n" "$@" > "%s/gh-args"\nexit 1\n' "$work" > "$work/fakegh/gh"
chmod 755 "$work/fakegh/gh"
pin=0123456789abcdef0123456789abcdef01234567
if PATH="$work/fakegh:$PATH" ARZ_PIN_OVERRIDE='' ARZ_VERSION='' ARZ_ACTION_REF=$pin ARZ_RELEASE_BASE="file://$work/release" \
  bash -c '. "$1/versions.sh"; ARZ_PIN=9.9.9; export ARZ_PIN; sed "s/^\. \"\$here\/versions.sh\"$/:/" "$1/install.sh" > "$2/install-pinned.sh"; cp "$1/versions.sh" "$2/"; bash "$2/install-pinned.sh" "$2/installed"' _ "$here" "$work" 2> "$work/install.err"; then
  fail "an unattested release was installed"
fi
grep -qx -- '--source-digest' "$work/gh-args" && grep -qx "$pin" "$work/gh-args" || fail "the attestation was not bound to the Action's commit: $(cat "$work/gh-args" "$work/install.err")"
[ ! -e "$work/installed/arz" ] && [ ! -e "$work/ran" ] || fail "something from an unattested release was installed or run"

# A non-https base and a bad version are refused before any download.
if ARZ_RELEASE_BASE=http://example.invalid "$here/install.sh" "$work/x" 2> /dev/null; then fail "an http base was accepted"; fi
if ARZ_VERSION='1.0.0;x' "$here/install.sh" "$work/x" 2> /dev/null; then fail "a bad version was accepted"; fi

# A fixture repository, as the command tests build it.
sh "$root/fixtures/repos/contract.sh" "$work/repo" > /dev/null
cd "$work/repo"

# run <command> <args> [<notes>]
run() {
  : > "$work/output" ; : > "$work/summary"
  set +e
  GITHUB_OUTPUT="$work/output" GITHUB_STEP_SUMMARY="$work/summary" ARZ_ARGS="$2" ARZ_NOTES="${3:-}" "$here/run.sh" "$1" > "$work/stdout" 2> "$work/stderr"
  status=$?
  set -e
}
# output <name>: the value of a heredoc output (one line: every value arz gives is).
output() { awk -v name="$1" 'index($0, name "<<") == 1 { getline; print; exit }' "$work/output"; }

# AC #1, #2, #4: facts, render and check through run.sh; the facts equal the snapshot of a run on
# a terminal byte for byte; the outputs name the files; the summary shows the note.
run facts $'--from-ref\nv1.0.0\n--to-ref\nv1.1.0'
[ "$status" = 0 ] || fail "facts exited $status: $(cat "$work/stdout" "$work/stderr")"
[ "$(output exit-code)" = 0 ] && [ "$(output outcome)" = success ] || fail "facts outputs: $(cat "$work/output")"
facts=$(output written | jq -r '.[0]')
cmp "$facts" "$root/fixtures/expected/contract-v1.0.0..v1.1.0.json" || fail "the facts differ from the snapshot"
grep -q '^::warning title=arz openapi-missing::' "$work/stdout" || fail "the warning is not an annotation"
grep -q 'openapi-missing' "$work/summary" || fail "the summary lacks the warning"


run render $'--facts\n'"$facts"
[ "$status" = 0 ] || fail "render exited $status"
rendered=$(output written)
note=$(jq -r '.[] | select(endswith("/engineering.md"))' <<< "$rendered")
[ -f "$note" ] || fail "render wrote no engineering note: $rendered"
head -n 1 "$note" > "$work/first"
grep -qF -f "$work/first" "$work/summary" || fail "the summary does not show the note"

run check $'--facts\n'"$facts" "$rendered"
[ "$status" = 0 ] || fail "check of the rendered notes exited $status: $(cat "$work/stdout")"
run check $'--facts\n'"$facts" '{"a": 1}'
[ "$status" = 2 ] || fail "notes that are not an array of paths were accepted"

printf '\nShipped a new billing engine.\n' >> "$note"
run check $'--facts\n'"$facts"$'\n'"$note"
[ "$status" = 1 ] && [ "$(output outcome)" = rejected ] || fail "check of an uncited line exited $status"
grep -q '^::error file=.*title=arz uncited-line::' "$work/stdout" || fail "the uncited line is not an annotation: $(cat "$work/stdout")"
grep -q '<pre>' "$work/summary" && grep -q 'uncited-line' "$work/summary" || fail "the summary lacks the problem"

# Arguments are data: a line with shell text reaches arz as one argument, and --format or
# --result in args is refused.
run facts $'--from-ref\nv1.0.0; touch '"$work"$'/ran\n--to-ref\nv1.1.0'
[ "$status" = 2 ] && [ ! -e "$work/ran" ] || fail "shell text in args ran or was accepted ($status)"
run facts $'--format\njson'
[ "$status" = 2 ] || fail "--format in args was accepted"
run nonsense ''
[ "$status" = 2 ] || fail "an unknown command was accepted"

# AC #5: a shallow clone gets its history and tags; without a remote it fails with the fix.
cd "$work"
git clone -q --depth 1 --no-tags "file://$work/repo" shallow
cd shallow
"$here/history.sh" > /dev/null
[ "$(git rev-parse --is-shallow-repository)" = false ] || fail "the clone is still shallow"
git rev-parse -q --verify refs/tags/v1.0.0 > /dev/null || fail "the tags were not fetched"
cd "$work"
git clone -q --depth 1 "file://$work/repo" cut
git -C cut remote remove origin
set +e
(cd cut && "$here/history.sh") 2> "$work/history.err"
status=$?
set -e
[ "$status" = 3 ] && grep -q 'fetch-depth: 0' "$work/history.err" || fail "a shallow clone without a remote did not fail with the fix ($status)"

echo "action test: all cases pass"
