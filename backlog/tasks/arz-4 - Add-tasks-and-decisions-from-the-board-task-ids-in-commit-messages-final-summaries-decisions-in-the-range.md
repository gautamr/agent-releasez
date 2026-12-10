---
id: ARZ-4
title: >-
  Add tasks and decisions from the board: task ids in commit messages, final
  summaries, decisions in the range
status: Done
assignee:
  - '@backend-engineer'
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-10T20:06:00Z'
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
- [x] #1 Tasks named in commit messages of the range appear in the facts with title, status and final summary (fixture board, command test)
- [x] #2 Decisions recorded between the two refs appear in the facts (test)
- [x] #3 A task id that is not on the board is reported, not invented (test)
- [x] #4 Control and format characters in board text are escaped in the facts and notes (test)
- [x] #5 The board is read from the checked-out repository only, so a runner needs no extra access (fixture test with no network)
- [x] #6 A board in another repository is read through git from --board-checkout at --board-ref (default HEAD), and the facts record its repository label, path and commit (fixture test with a hub repository)
- [x] #7 A configured hub board without --board-checkout exits 3 with board-missing and the flag to pass (command test)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Pure parsing in arz-core (board.rs: front matter, ids, snapshot; yaml.rs: the scalar forms Backlog.md writes); git reads in arz-io (files_at, files_content_at, added_between, added_by_commit; board.rs, added.rs); wiring and flags in arz/src/facts.rs. Fact sets order board text by board commit (board.committed_at added to schema v1, unreleased). Fixtures board.sh and hub.sh with snapshots; command tests per AC.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ARZ-1 plan (docs/SPEC.md, docs/research.md, decision-1 proposed): the board is read from the to-commit with git show, never from the working tree (SPEC §4.1), so AC #5 holds on a runner and the facts depend only on the refs. Decisions are decision files the board gained between the two refs. Task ids not on the board appear with on_board = false (SPEC §4.2, AC #3). A board in another repository makes the tasks and decisions kinds unavailable with reason board-not-in-repository in schema version 1. Author names and emails are never recorded.

ARZ-1 review follow-up (supersedes the earlier ARZ-1 note where they differ): task ids use the board's task_prefix at the to-commit, matched case-insensitively as <prefix>-<number> on word boundaries; without a board the tasks and decisions kinds are not-configured. 'Added' decisions are files present at the to-commit and absent at the base (from, or merge base when diverged) (SPEC §4.1).

From the ARZ-3 review (S1): FactSet merges a task's title, status and final_summary and a decision's status by the greater value, which is lawful but not the latest board state ("In Progress" > "Done" in byte order). ARZ-4 reads the board at each range's to-commit, so it must order these fields by board commit (last writer wins on a chain of board commits) and extend the fixture law facts(a..c) = facts(a..b) ⊕ facts(b..c) to them (docs/algebra.md, crates/arz-core/src/fact_set.rs).

From the ARZ-3 re-review: last-writer-wins by board commit does not by itself make facts(a..c) = facts(a..b) ⊕ facts(b..c) hold for a task named only in a..b: facts(a..b) reads its status at b, facts(a..c) at c. ARZ-4 should either state the weaker law (ids and commit fields only for board items) or re-read board fields at the last board commit when merging.

Owner, 2026-12-11: go with the recommendations and build the first version for local use.
Decisions taken in this task (SPEC §4.1, §4.2): task files from tasks/ and completed/; subtask ids <prefix>-<n>.<m>; final_summary is the task's Final Summary section whenever present (not only for Done), since handover writes it at In Review; a hub board's decisions are those the range's messages name (commit null), as a hub shares no history with the range; board.committed_at added so merges keep the latest board text; unreadable board files and ids not on the board are warnings; --board-checkout/--board-ref without board.repository is flag-invalid (exit 2).
Evidence (mise run rust:ci, exit 0: fmt, clippy -D warnings, 139 tests, doc, MSRV, cargo deny, cargo audit):
AC1 a_board_in_the_repository_gives_tasks_and_decisions (snapshot fixtures/expected/board-v1.0.0..v1.1.0.json).
AC2 same test: decision-2 added in the range with its commit; decision-1, added before, absent.
AC3 same test and board::tests::task_items_mark_ids_not_on_the_board: ARZ-99 and ARZ-3.1 kept with on_board false and reported as task-not-on-board.
AC4 board::tests::cleans_control_and_format_characters and the fixture title with ESC and U+202E. Notes escaping is ARZ-6.
AC5 the_board_is_read_at_the_to_commit_not_from_the_working_tree (fixture has no remote; working-tree edits change nothing).
AC6 a_hub_board_is_read_from_its_checkout_at_the_board_ref (snapshot hub-v1.0.0..v1.1.0.json; relative and absolute checkout, --board-ref).
AC7 a_hub_board_without_a_usable_checkout_is_board_missing (exit 3, names --board-checkout).
Law: consecutive_ranges_with_a_board_merge_to_the_whole_range and fact_set::tests::the_later_board_commit_gives_the_status.

Review 2026-12-11 (architect-review): approve, no blockers. Fixed before merge: S1/N6 --board-checkout must be a directory at the top of a clone (open_checkout; missing dir, file and in-repo folder tested as board-missing); S2 final_summary documented as the Final Summary section whenever present (SPEC §4.1 table, doc comment, schema snapshot); S3 a decision counts as added only when its id is absent from the board at the base (renamed files are not new); S4 the notes half of AC #4 moved to a new ARZ-6 criterion (#9); N1 GIT_LITERAL_PATHSPECS=1 in the tool environment; N2 duplicates and non-file entries warn board-file-unreadable; N3 law premises in docs/algebra.md; N4 SPEC example, docs and changelog; N5 Final Summary heading ends at any heading, decisions in id_order. Also: the board is read before git-cliff is looked for, so a missing board in this repository is exit 2 before a missing tool (a_board_path_without_a_board_is_a_usage_error). mise run rust:ci exit 0 after the fixes.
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

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
arz facts reads a Backlog.md board through git, in this repository at the to-commit or in a hub from --board-checkout at --board-ref: tasks named in the component's commit messages with title, status and final summary (ids not on the board kept with on_board false and warned), decisions recorded in the range (added files with new ids, or named in messages for a hub), board text cleaned. board.committed_at lets fact sets keep the latest board text; the range law is extended and its limits stated. Reviewed (approve), all findings fixed; rust:ci passes. Open: the hub decisions rule and final_summary-whenever-present are owner-visible decisions recorded in SPEC §4.1.
<!-- SECTION:FINAL_SUMMARY:END -->
