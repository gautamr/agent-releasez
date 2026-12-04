#!/usr/bin/env bash
# Lint PostgreSQL migration files with squawk (https://github.com/sbdchd/squawk), a pinned
# version run through mise, so nothing is installed globally.
#
#   lint-migration.sh path/to/0042_add_index.sql [more.sql ...]
#
# Settings:
#   GR_SQUAWK_VERSION         squawk-cli version (default 2.74.0)
#   GR_PG_VERSION             server major version the rules assume (default 17)
#   GR_SQUAWK_IN_TRANSACTION  1 when the migration runner wraps each file in a transaction
#                             (most ORM runners do); squawk then flags statements that cannot
#                             run inside one, such as CREATE INDEX CONCURRENTLY.
# squawk catches the mechanical hazards: table rewrites, ACCESS EXCLUSIVE locks without a
# lock_timeout, non-concurrent index builds, constraints added without NOT VALID, and more.
# It does not judge row-level security, grants or data correctness: the review checklist does.
#
# The repository under review cannot pick the tool that lints it or switch rules off quietly:
# - squawk runs from an empty temporary folder with MISE_CEILING_PATHS set to it and an empty
#   config file, so mise.toml, .tool-versions, .npmrc and .squawk.toml there are never loaded;
# - it lints a copy of each file in which every squawk-ignore comment is made inert (same length,
#   so line numbers stay), and the script names the lines that had one: the review judges those
#   findings and the reasons given;
# - each copy sits in its own numbered folder, so squawk, which reads a path as a glob pattern,
#   lints exactly that file. A symbolic link, or a file name with * ? [ ] { } or a backslash, is
#   refused.
set -euo pipefail
[ $# -ge 1 ] || { echo "usage: lint-migration.sh FILE.sql [FILE.sql ...]" >&2; exit 2; }
files=()
for f in "$@"; do
  case "$f" in -*) echo "lint-migration: options are not accepted; give .sql files." >&2; exit 2 ;; esac
  case "$f" in *.sql|*.SQL) ;; *) echo "lint-migration: only .sql files are linted." >&2; exit 2 ;; esac
  [ -L "$f" ] && { echo "lint-migration: a .sql file given is a symbolic link; give the file itself." >&2; exit 2; }
  [ -f "$f" ] && [ -r "$f" ] || { echo "lint-migration: cannot read a .sql file given." >&2; exit 2; }
  case "${f##*/}" in *[][*?{}\\]*) echo "lint-migration: a .sql file name holds * ? [ ] { } or a backslash, which squawk would read as a pattern; rename the file." >&2; exit 2 ;; esac
  files+=("$f")
done

# The version goes into a package spec, so only a plain release number is accepted: anything
# else (a URL, git or file: spec) would install and run a different package.
version="${GR_SQUAWK_VERSION:-2.74.0}"
case "$version" in *[!0-9.]*|'') echo "lint-migration: GR_SQUAWK_VERSION must be a release number like 2.74.0." >&2; exit 2 ;; esac
printf '%s' "$version" | grep -Eq '^[0-9]+[.][0-9]+[.][0-9]+$' || { echo "lint-migration: GR_SQUAWK_VERSION must be a release number like 2.74.0." >&2; exit 2; }
pgv="${GR_PG_VERSION:-17}"
printf '%s' "$pgv" | grep -Eq '^[0-9]{2}$' || { echo "lint-migration: GR_PG_VERSION must be a major version like 17." >&2; exit 2; }
args=(--pg-version "$pgv")
[ "${GR_SQUAWK_IN_TRANSACTION:-0}" = 1 ] && args+=(--assume-in-transaction)

if command -v mise >/dev/null 2>&1; then runner=mise
elif command -v npx >/dev/null 2>&1; then runner=npx
else
  echo "lint-migration: needs mise (preferred) or npx to run squawk-cli@$version." >&2
  exit 2
fi
tmpdir="${TMPDIR:-/tmp}"; work=$(mktemp -d "${tmpdir%/}/lint-migration.XXXXXX"); work=$(cd -P "$work" && pwd -P)
trap 'rm -rf "$work"' EXIT
case "$work" in *[][*?{}\\]*) echo "lint-migration: the temporary folder's path holds * ? [ ] { } or a backslash; set TMPDIR to a plain folder." >&2; exit 2 ;; esac
mkdir "$work/run" "$work/in"; : > "$work/squawk.toml"
args+=(--config "$work/squawk.toml")
copies=(); n=0
for f in "${files[@]}"; do
  n=$((n + 1)); mkdir "$work/in/$n"; copy="$work/in/$n/${f##*/}"
  LC_ALL=C sed 's/[Ss][Qq][Uu][Aa][Ww][Kk]-[Ii][Gg][Nn][Oo][Rr][Ee]/squawk-ignorX/g' < "$f" > "$copy"
  lines=$(LC_ALL=C grep -n -i -e 'squawk-ignore' < "$f" | cut -d: -f1 | tr '\n' ' ') || true
  printf 'lint-migration: %s is %s\n' "$copy" "$f"
  [ -z "$lines" ] || printf 'lint-migration: %s has squawk-ignore comments on lines %s; squawk reports those rules anyway. Judge each finding they would hide and the reason given.\n' "$f" "${lines% }"
  copies+=("$copy")
done
cd "$work/run"
if [ "$runner" = mise ]; then
  MISE_CEILING_PATHS="$work/run" mise exec "npm:squawk-cli@$version" -- squawk "${args[@]}" "${copies[@]}"
else
  npx --yes "squawk-cli@$version" "${args[@]}" "${copies[@]}"
fi
