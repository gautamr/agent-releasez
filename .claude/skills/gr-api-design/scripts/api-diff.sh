#!/usr/bin/env bash
# Compare two versions of an OpenAPI description and report breaking changes with oasdiff
# (https://github.com/oasdiff/oasdiff), a pinned version run through mise.
#
#   api-diff.sh base.yaml revision.yaml
#
# Settings (environment):
#   GR_OASDIFF_VERSION  oasdiff release (default 1.38.0)
#   GR_API_DIFF_MODE    breaking (default: breaking changes and warnings) or changelog (every change)
#
# External $refs are refused (oasdiff stops with "disallowed external reference": bundle first),
# results are never uploaded, and no git objects are fetched. The tool runs from an empty
# temporary folder, so configuration files in the repository under review are never loaded.
# Exit code 0 when the comparison ran; read the counts in the output. oasdiff finds structural
# changes and knows request versus response direction (a response property that became optional
# is an error; a request one is not). It cannot see semantic changes behind a stable schema: a
# changed default, unit, ordering, error meaning or rate limit. The review covers those.
set -euo pipefail
[ $# -eq 2 ] || { echo "usage: api-diff.sh BASE.(yaml|yml|json) REVISION.(yaml|yml|json)" >&2; exit 2; }
abs=()
for f in "$@"; do
  case "$f" in -*) echo "api-diff: options are not accepted; give two description files." >&2; exit 2 ;; esac
  case "$f" in *:*) echo "api-diff: give local file paths, not URLs." >&2; exit 2 ;; esac
  case "$f" in *.yaml|*.yml|*.json|*.YAML|*.YML|*.JSON) ;; *) echo "api-diff: only .yaml, .yml or .json files are compared." >&2; exit 2 ;; esac
  [ -f "$f" ] && [ -r "$f" ] || { echo "api-diff: cannot read a file given." >&2; exit 2; }
  abs+=("$(cd -P "$(dirname "$f")" && pwd -P)/$(basename "$f")")
done
version="${GR_OASDIFF_VERSION:-1.38.0}"
printf '%s' "$version" | grep -Eq '^[0-9]+[.][0-9]+[.][0-9]+$' || { echo "api-diff: GR_OASDIFF_VERSION must be a release number like 1.38.0." >&2; exit 2; }
case "${GR_API_DIFF_MODE:-breaking}" in
  breaking|changelog) mode="${GR_API_DIFF_MODE:-breaking}" ;;
  *) echo "api-diff: GR_API_DIFF_MODE must be breaking or changelog." >&2; exit 2 ;;
esac
command -v mise >/dev/null 2>&1 || { echo "api-diff: needs mise to run oasdiff $version." >&2; exit 2; }
work=$(mktemp -d); work=$(cd -P "$work" && pwd -P)
trap 'rm -rf "$work"' EXIT
echo "api-diff: oasdiff $version, $mode, base $1, revision $2"
cd "$work"
MISE_CEILING_PATHS="$work" mise exec "github:oasdiff/oasdiff@$version" -- oasdiff "$mode" \
  --allow-external-refs=false --color never --format text -- "${abs[0]}" "${abs[1]}"
