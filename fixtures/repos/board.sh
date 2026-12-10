#!/bin/sh
# A repository with its Backlog.md board in backlog/ (SPEC §4.1): task ids in commit messages,
# decisions added in the range, a task file arz cannot read and hostile text in a title.
# Usage: sh fixtures/repos/board.sh <new directory>
set -eu
. "$(dirname "$0")/lib.sh"
init "$1"

write .arz.toml 'version = 1
board = { path = "backlog" }'
write backlog/config.yml 'project_name: "fixture"
default_status: "To Do"
statuses: ["To Do", "In Progress", "Done"]
task_prefix: "arz"'
write "backlog/tasks/arz-1 - First.md" '---
id: ARZ-1
title: Add the first thing
status: Done
labels: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The first thing.
<!-- SECTION:DESCRIPTION:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added the first thing; [ARZ-9] in a summary is only text.
<!-- SECTION:FINAL_SUMMARY:END -->'
write "backlog/decisions/decision-1 - Old.md" '---
id: decision-1
title: An older decision
date: '"'"'2026-01-01T00:00:00Z'"'"'
status: accepted
---
## Context'
commit "chore: start the board"
tag v1.0.0

write "backlog/tasks/arz-2 - Second.md" '---
id: ARZ-2
title: >-
  Add the second thing, a title
  folded over two lines
status: In Progress
---'
write "backlog/completed/arz-3 - Third.md" '---
id: ARZ-3
title: "Third \e[31mred\e[0m and ‮reversed"
status: Done
---

## Final Summary

Done without section markers.'
commit "chore(board): add two tasks"
write src/a.txt "a"
commit "feat(core): add a (ARZ-1)"
write src/b.txt "b"
commit "fix: b for arz-2, and ARZ-99 that the board never had"
write "backlog/decisions/decision-2 - New.md" '---
id: decision-2
title: Keep things simple
date: '"'"'2026-01-02T00:00:00Z'"'"'
status: accepted
---
## Context'
commit "docs: record decision-2"
write backlog/tasks/broken.md "no front matter here"
commit "chore: a task file arz cannot read"
write src/c.txt "c"
commit "feat: c for ARZ-3.1 and ARZ-3, not XARZ-2"
tag v1.1.0

write "backlog/tasks/arz-2 - Second.md" '---
id: ARZ-2
title: >-
  Add the second thing, a title
  folded over two lines
status: Done
---

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Finished the second thing.
<!-- SECTION:FINAL_SUMMARY:END -->'
commit "chore(board): ARZ-2 is done"
write src/d.txt "d"
commit "feat: d (ARZ-2)"
tag v1.2.0
