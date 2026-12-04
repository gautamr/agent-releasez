#!/usr/bin/env bash
# PreToolUse hook for Edit and Write in a client hub: a hub session may read sibling
# repositories but never change them. Active only in a hub, recognised by the client layer it
# publishes at <repo>/layer/layer.yaml (agent-layerz hub layout). Everywhere else: allowed.
# Exception: a hub may change this personal layer's source repository, so the owner can improve
# the personal layer from whichever hub they are in. It is the first `- source: path:...` entry
# of the hub's layer.yaml, accepted only when that directory's layer.yaml says kind: personal. A
# hub that stacks the personal layer by git URL, or not first, gets no such allowance. Inside it,
# the guard never allows .git/, .claude/ (except .claude/agent-memory/), generated instruction
# files or secret-bearing files. Paths compare case-insensitively (macOS volumes are), and any
# failure other than an allow exits 2.
set -u
# shellcheck disable=SC2154 # rc is assigned inside the trap itself
trap 'rc=$?; [ "$rc" -eq 0 ] || exit 2' EXIT
shopt -s nocasematch

block() { echo "Blocked: $1" >&2; exit 2; }

is_secret() {
  local p="/$1/" name="${1##*/}"
  case "$p" in */.terraform/*|*/secrets/*|*/gcloud*/*|*/.ssh/*|*/.aws/*|*/.kube/*|*/.config/gh/*) return 0 ;; esac
  case "$name" in *.example|*.sample|*.template) return 1 ;; esac
  case "$name" in
    .git-credentials|credentials.db|access_tokens.db|\
    .env|.env.*|*.env|.envrc|.dev.vars|.npmrc|.netrc|*.tfvars|*.tfvars.json|*.tfstate|*.tfstate.*|*.tfplan|\
    *.pem|*.key|*.p12|*.p8|*.pfx|*.jks|*.keystore|keystore.properties|id_rsa*|id_ed25519*|id_ecdsa*|\
    *credentials*.json|*service-account*.json) return 0 ;;
  esac
  return 1
}

input=$(cat)
root="${CLAUDE_PROJECT_DIR:-$(pwd)}"
[ -f "$root/layer/layer.yaml" ] || exit 0
command -v jq >/dev/null 2>&1 || block "jq is not installed; the hub guard cannot check this edit."
path=$(printf '%s' "$input" | jq -r '.tool_input.file_path // .tool_input.notebook_path // empty')
[ -n "$path" ] || exit 0
case "$path" in /*) abs="$path" ;; *) abs="$root/$path" ;; esac
case "$abs" in *..*) block "$path contains '..'." ;; esac
case "$abs" in "$root"/*) exit 0 ;; esac

src=$(sed -n 's/^[[:space:]]*-[[:space:]]*source:[[:space:]]*path:\([^[:space:]#]*\).*/\1/p' "$root/layer.yaml" 2>/dev/null | head -n 1)
personal=""
if [ -n "$src" ]; then
  case "$src" in /*) candidate="$src" ;; *) candidate="$root/$src" ;; esac
  candidate=$(cd -P "$candidate" 2>/dev/null && pwd -P) || candidate=""
  if [ -n "$candidate" ] && grep -qiE '^kind:[[:space:]]*personal[[:space:]]*$' "$candidate/layer.yaml" 2>/dev/null; then
    personal="$candidate"
  fi
fi

if [ -n "$personal" ]; then
  # Resolve symlinks: the file itself when it exists, else its nearest existing parent.
  if [ -e "$abs" ] || [ -L "$abs" ]; then
    real=$(realpath "$abs" 2>/dev/null) || block "$path cannot be resolved."
  else
    dir="$abs" rest=""
    while [ ! -d "$dir" ]; do rest="/${dir##*/}$rest"; dir="${dir%/*}"; [ -n "$dir" ] || dir="/"; done
    real="$(cd -P "$dir" 2>/dev/null && pwd -P)$rest" || block "$path cannot be resolved."
  fi
  case "$real" in
    "$personal"/*)
      is_secret "$path" && block "$path is a secret-bearing file."
      is_secret "$real" && block "$path resolves to a secret-bearing file."
      rel="${real:$((${#personal} + 1))}"   # by length: ${var#prefix} ignores nocasematch
      case "/$rel/" in */.git/*) block "$path is inside the personal layer's .git/." ;; esac
      case "/$rel/" in /.claude/agent-memory/*) ;; */.claude/*) block "$path is generated Claude configuration." ;; esac
      case "${rel##*/}" in
        AGENTS.md|CLAUDE.md|CLAUDE.local.md|GEMINI.md|.mcp.json|layer.lock)
          block "$path is a generated file; change the layer source instead." ;;
      esac
      exit 0 ;;
  esac
fi
block "$path is outside the hub. Change a sibling repository in a session started inside it."
