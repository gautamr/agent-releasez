---
id: ARZ-4
title: >-
  Add tasks and decisions from the board: task ids in commit messages, final
  summaries, decisions in the range
status: To Do
assignee: []
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-09T17:08:00Z'
labels: []
milestone: m-0
dependencies:
  - ARZ-3
priority: medium
type: feature
ordinal: 4000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From TASK-162: notes cite tasks and decisions, not only commits. Task ids are found in commit messages of the range; the board adapter (Backlog.md files, read-only) adds each task's title, status and final summary, and the decisions recorded in the range. Task and decision text is untrusted input.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Tasks named in commit messages of the range appear in the facts with title, status and final summary (fixture board, command test)
- [ ] #2 Decisions recorded between the two refs appear in the facts (test)
- [ ] #3 A task id that is not on the board is reported, not invented (test)
- [ ] #4 Control and format characters in board text are escaped in the facts and notes (test)
- [ ] #5 The board is read from the checked-out repository only, so a runner needs no extra access (fixture test with no network)
- [ ] #6 A board in another repository is read through git from --board-checkout at --board-ref (default HEAD), and the facts record its repository label, path and commit (fixture test with a hub repository)
- [ ] #7 A configured hub board without --board-checkout exits 3 with board-missing and the flag to pass (command test)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ARZ-1 plan (docs/SPEC.md, docs/research.md, decision-1 proposed): the board is read from the to-commit with git show, never from the working tree (SPEC §4.1), so AC #5 holds on a runner and the facts depend only on the refs. Decisions are decision files the board gained between the two refs. Task ids not on the board appear with on_board = false (SPEC §4.2, AC #3). A board in another repository makes the tasks and decisions kinds unavailable with reason board-not-in-repository in schema version 1. Author names and emails are never recorded.

ARZ-1 review follow-up (supersedes the earlier ARZ-1 note where they differ): task ids use the board's task_prefix at the to-commit, matched case-insensitively as <prefix>-<number> on word boundaries; without a board the tasks and decisions kinds are not-configured. 'Added' decisions are files present at the to-commit and absent at the base (from, or merge base when diverged) (SPEC §4.1).

From the ARZ-3 review (S1): FactSet merges a task's title, status and final_summary and a decision's status by the greater value, which is lawful but not the latest board state ("In Progress" > "Done" in byte order). ARZ-4 reads the board at each range's to-commit, so it must order these fields by board commit (last writer wins on a chain of board commits) and extend the fixture law facts(a..c) = facts(a..b) ⊕ facts(b..c) to them (docs/algebra.md, crates/arz-core/src/fact_set.rs).

From the ARZ-3 re-review: last-writer-wins by board commit does not by itself make facts(a..c) = facts(a..b) ⊕ facts(b..c) hold for a task named only in a..b: facts(a..b) reads its status at b, facts(a..c) at c. ARZ-4 should either state the weaker law (ids and commit fields only for board items) or re-read board fields at the last board commit when merging.
<!-- SECTION:NOTES:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: @architect
created: 2026-12-05T01:36:00Z

---

Owner requirement 2026-12-05: the board may live in this repository or in a separate hub repository serving several code repositories (SPEC §3.1 board table, §4.1, §4.2 'board'). Proposed criteria to add (owner to approve): (a) a board in another repository is read through git from --board-checkout at --board-ref (default HEAD), and the facts record its repository label, path and commit (fixture test with a hub repository); (b) a configured hub board without --board-checkout exits 3 with board-missing and the flag to pass (command test). The reason board-not-in-repository is removed from the schema.

---

author: @architect
created: 2026-12-05T06:17:00Z

---

Owner approved the proposed criteria on 2026-12-05; added as #6 and #7. The reason board-not-in-repository is gone from the schema (SPEC §4.2).

---
<!-- COMMENTS:END -->
