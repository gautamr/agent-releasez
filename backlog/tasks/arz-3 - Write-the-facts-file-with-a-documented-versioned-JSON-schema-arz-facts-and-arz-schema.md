---
id: ARZ-3
title: >-
  Write the facts file with a documented, versioned JSON schema: arz facts and
  arz schema
status: To Do
assignee: []
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-04T17:49:00Z'
labels: []
milestone: m-0
dependencies:
  - ARZ-2
priority: high
type: feature
ordinal: 3000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The facts file is the only input every writer sees, so it carries its own schema version and can move to its own repository with the core. Commits, delivery state per change (committed, pushed, deployed) and the kinds that could not be produced are recorded explicitly.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 arz facts writes the facts file for a range and component; arz schema prints its JSON schema with a version field (command tests)
- [ ] #2 parse(print(f)) = f for generated facts (property test)
- [ ] #3 Fact sets merge as a join-semilattice keyed by commit, task and decision id, with entries for one key merged by their own structure (law tests)
- [ ] #4 The workspace has no dependency on a model provider (cargo tree check recorded in the notes)
- [ ] #5 A delta kind that could not be produced appears in the facts with the reason, never omitted (test)
- [ ] #6 The facts file holds no time read from the clock, no absolute path, no local time zone or locale (test); every time in it comes from git and is written in UTC
- [ ] #7 --format json prints a machine-readable result of the run (paths written, counts, kinds not produced) that a workflow can read (command test)
- [ ] #8 --result <path> writes the JSON result of SPEC §7.2 whatever --format is, and a panic is caught and exits 5 (command tests, SPEC §7.1)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ARZ-1 plan (docs/SPEC.md, docs/research.md, decision-1 proposed): the facts file's schema version 1 is SPEC §4.2 (fields, key order, canonical item order, UTC times, versioning rule); arz schema prints it as JSON Schema draft 2020-12. Exit codes are SPEC §7.1 and the result shapes SPEC §7.2. Added AC #8: --result <path> writes the JSON result whatever --format is, and a panic exits 5. A missing or wrong-version tool exits 3 rather than producing an unavailable kind (SPEC §4.1), so facts never differ between a terminal and a runner.

ARZ-1 review follow-up (supersedes the earlier ARZ-1 note where they differ): schema changes after review: range.pushed (explicit configured ref, never inferred from remote refs), cliff (path and blob), commit.group, object ids 40 or 64 hex, Cc and Cf characters replaced with U+FFFD before entering the facts, exit-code precedence 5,2,3,4,1,0 and facts-invalid as exit 2 (SPEC §4.2, §7.1).
<!-- SECTION:NOTES:END -->
