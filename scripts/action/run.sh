#!/usr/bin/env bash
# Usage: run.sh <command>
# Run arz <command> with the arguments in ARZ_ARGS (one per line, never split or expanded by a
# shell), then the paths of the JSON array ARZ_NOTES (the written output of a render step), then
# --format github and --result, then hand the result to the workflow (ARZ-14): step
# outputs, the job summary with every problem and each note written, and arz's own exit code.
set -euo pipefail
command=${1:?usage: run.sh <command>}
fail() { echo "::error title=arz action::$*" >&2; exit 2; }

case "$command" in
  facts | render | check | check-commits | prompt | version | tag | write | schema) ;;
  *) fail "command must be one of facts, render, check, check-commits, prompt, version, tag, write, schema" ;;
esac

args=()
while IFS= read -r line; do
  [ -n "$line" ] || continue
  case "$line" in
    --format | --format=* | --result | --result=*) fail "args must not set --format or --result: the Action sets them" ;;
  esac
  args+=("$line")
done <<< "${ARZ_ARGS:-}"
if [ -n "${ARZ_NOTES:-}" ]; then
  jq -e 'type == "array" and all(.[]; type == "string")' <<< "$ARZ_NOTES" > /dev/null 2>&1 \
    || fail "notes must be a JSON array of paths"
  while IFS= read -r line; do
    args+=("$line")
  done < <(jq -r '.[]' <<< "$ARZ_NOTES")
fi

# The install step's folder comes first, so arz finds the git-cliff and oasdiff it installed.
if [ -n "${ARZ_ACTION_BIN:-}" ]; then
  PATH="$ARZ_ACTION_BIN:$PATH"
fi

result=$(mktemp "${RUNNER_TEMP:-/tmp}/arz-result.XXXXXX")
set +e
arz "$command" "${args[@]}" --format github --result "$result"
code=$?
set -e

outcome=unknown
written='[]'
version=''
tag=''
if [ -s "$result" ]; then
  outcome=$(jq -r '.outcome' "$result")
  written=$(jq -c '.written' "$result")
  version=$(jq -r '.version.version // empty' "$result")
  tag=$(jq -r '.version.tag // empty' "$result")
fi
# Each value as a heredoc with a random delimiter, so no value can end its own or add another.
delimiter="arz-$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')"
put() { printf '%s<<%s\n%s\n%s\n' "$1" "$delimiter" "$2" "$delimiter"; }
{
  put exit-code "$code"
  put outcome "$outcome"
  put result "$result"
  put written "$written"
  put version "$version"
  put tag "$tag"
} >> "${GITHUB_OUTPUT:?}"

# The job summary: GitHub shows only ten annotations per severity per step, so every problem is
# listed here, as escaped text inside <pre>. Each Markdown note written follows, as arz wrote it
# (arz escapes the repository's text in notes). The summary is kept under GitHub's 1 MiB.
escape() { sed -e 's/&/\&amp;/g' -e 's/</\&lt;/g' -e 's/>/\&gt;/g'; }
summary=$(mktemp "${RUNNER_TEMP:-/tmp}/arz-summary.XXXXXX")
{
  echo "### arz $command: $outcome (exit $code)"
  echo
  if [ -s "$result" ] && [ "$(jq '.problems | length' "$result")" -gt 0 ]; then
    echo "<pre>"
    jq -r '.problems[] | "\(.severity)[\(.code)]: \(if .file then .file + (if .line then ":" + (.line | tostring) else "" end) + ": " else "" end)\(.message)"' "$result" | escape
    echo "</pre>"
    echo
  fi
  if [ -s "$result" ]; then
    jq -r '.written[]' "$result" | while IFS= read -r path; do
      case "$path" in
        *.md)
          if [ -f "$path" ]; then
            echo "#### $(printf '%s' "$path" | escape)"
            echo
            cat "$path"
            echo
          fi
          ;;
        *) echo "- wrote $(printf '%s' "$path" | escape)" ;;
      esac
    done
  fi
} > "$summary"
if [ "$(wc -c < "$summary")" -gt 900000 ]; then
  head -c 900000 "$summary"
  printf '\n\n(The summary was cut at 900 kB; the files are in the workspace.)\n'
else
  cat "$summary"
fi >> "${GITHUB_STEP_SUMMARY:?}"
rm -f "$summary"
exit "$code"
