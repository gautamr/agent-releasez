#!/bin/sh
# A code repository whose board lives in a hub repository (SPEC §4.1): the hub is built in a
# sibling directory named board-hub, which the command tests pass as --board-checkout.
# Usage: sh fixtures/repos/hub.sh <new directory>
set -eu
. "$(dirname "$0")/lib.sh"
start=$(pwd)
init "$(dirname "$1")/board-hub"

write backlog/config.yml 'task_prefix: "web"'
write "backlog/tasks/web-1 - Shared.md" '---
id: WEB-1
title: A task the hub tracks
status: In Progress
---'
write "backlog/decisions/decision-1 - Hub.md" '---
id: decision-1
title: A decision the hub recorded
status: accepted
---'
commit "chore: the hub board"
git tag -a board-start -m board-start

cd "$start"
init "$1"
write .arz.toml 'version = 1
board = { repository = "hub", path = "backlog" }'
commit "chore: start"
tag v1.0.0
write src/a.txt "a"
commit "feat: a (WEB-1), per decision-1 and decision-7"
tag v1.1.0
