#!/usr/bin/env bash
# Lint an OpenAPI (3.0, 3.1, 3.2) or AsyncAPI document with vacuum
# (https://github.com/daveshanley/vacuum), a pinned version run through mise, so nothing is
# installed globally.
#
#   api-lint.sh path/to/openapi.yaml
#
# Settings (environment):
#   GR_VACUUM_VERSION   vacuum release (default 0.41.0)
#   GR_API_LINT_MODE    all (default: every built-in rule, OWASP rules included) or recommended
#   GR_API_RULESET      a vacuum or Spectral ruleset file named by the project profile
#   GR_API_REFS         1 to lint the file in place and let vacuum resolve $ref to other local
#                       files. Default 0: a document with any $ref that does not start with "#"
#                       is refused (bundle it first), and a copy is linted in an empty folder.
#                       vacuum never fetches http(s) references here (--remote=false), but it does
#                       read local files a $ref names, so GR_API_REFS=1 is for documents you trust.
#
# Prints the detailed results and vacuum's quality score (0-100: 100 minus 0.1 per info, 0.3 per
# warning and 15 per error, floored at 25 with no errors; an invalid document loses 90). That
# score is a lint count, not the review score in references/scoring.md. vacuum checks structure,
# documentation completeness and OWASP hygiene rules; it cannot judge resource modelling, naming
# against a domain, semantics, authorisation logic or whether the code matches the contract.
#
# The tool runs from an empty temporary folder, so configuration files in the repository under
# review (mise.toml, .tool-versions, vacuum.conf.yaml) are never loaded.
set -euo pipefail
[ $# -eq 1 ] || { echo "usage: api-lint.sh FILE.(yaml|yml|json)" >&2; exit 2; }
f="$1"
case "$f" in -*) echo "api-lint: options are not accepted; give one description file." >&2; exit 2 ;; esac
case "$f" in *:*) echo "api-lint: give a local file path, not a URL." >&2; exit 2 ;; esac
case "$f" in *.yaml|*.yml|*.json|*.YAML|*.YML|*.JSON) ;; *) echo "api-lint: only .yaml, .yml or .json files are linted." >&2; exit 2 ;; esac
[ -f "$f" ] && [ -r "$f" ] || { echo "api-lint: cannot read the file given." >&2; exit 2; }
f_abs="$(cd -P "$(dirname "$f")" && pwd -P)/$(basename "$f")"

# The version goes into a tool spec, so only a plain release number is accepted.
version="${GR_VACUUM_VERSION:-0.41.0}"
printf '%s' "$version" | grep -Eq '^[0-9]+[.][0-9]+[.][0-9]+$' || { echo "api-lint: GR_VACUUM_VERSION must be a release number like 0.41.0." >&2; exit 2; }

args=(lint --details --all-results --no-banner --no-style --no-clip --fail-severity none --remote=false)
case "${GR_API_LINT_MODE:-all}" in
  all) args+=(--hard-mode) ;;
  recommended) ;;
  *) echo "api-lint: GR_API_LINT_MODE must be all or recommended." >&2; exit 2 ;;
esac
if [ -n "${GR_API_RULESET:-}" ]; then
  case "$GR_API_RULESET" in -*|*:*) echo "api-lint: GR_API_RULESET must be a local file path." >&2; exit 2 ;; esac
  [ -f "$GR_API_RULESET" ] || { echo "api-lint: GR_API_RULESET is not a readable file." >&2; exit 2; }
  args+=(--ruleset "$(cd -P "$(dirname "$GR_API_RULESET")" && pwd -P)/$(basename "$GR_API_RULESET")")
fi
refs="${GR_API_REFS:-0}"
case "$refs" in 0|1) ;; *) echo "api-lint: GR_API_REFS must be 0 or 1." >&2; exit 2 ;; esac
if [ "$refs" = 0 ]; then
  # Refuse external references (and escaped spellings of "$ref" that could hide one).
  # Run outside a command substitution: macOS bash 3.2 misparses quotes in a here-document there.
  python3 -I - "$f_abs" <<'PY' || exit 2
import re, sys
t = open(sys.argv[1], encoding="utf-8", errors="replace").read()
ext = [m for m in re.findall(r"""["']?\$ref["']?\s*:\s*["']?([^"'\s,}\]]*)""", t) if not m.startswith("#")]
esc = re.findall(r"\\u0024|\\x24|\\U00000024", t)
n = len(ext) + len(esc)
if n:
    sys.stderr.write("api-lint: the document has %d external $ref (or escaped $ref); bundle it into one file first, or set GR_API_REFS=1 for a document you trust.\n" % n)
    sys.exit(2)
PY
fi

command -v mise >/dev/null 2>&1 || { echo "api-lint: needs mise to run vacuum $version." >&2; exit 2; }
work=$(mktemp -d); work=$(cd -P "$work" && pwd -P)
trap 'rm -rf "$work"' EXIT
target="$f_abs"
if [ "$refs" = 0 ]; then
  target="$work/$(basename "$f_abs")"; cp "$f_abs" "$target"
fi
echo "api-lint: vacuum $version, mode ${GR_API_LINT_MODE:-all}${GR_API_RULESET:+, ruleset $GR_API_RULESET}, refs $refs, file $f"
cd "$work"
MISE_CEILING_PATHS="$work" mise exec "github:daveshanley/vacuum@$version" -- vacuum "${args[@]}" -- "$target"
