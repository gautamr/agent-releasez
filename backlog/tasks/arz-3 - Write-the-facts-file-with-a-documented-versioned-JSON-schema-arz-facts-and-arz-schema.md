---
id: ARZ-3
title: >-
  Write the facts file with a documented, versioned JSON schema: arz facts and
  arz schema
status: To Do
assignee: []
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-04T17:24:00Z'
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
<!-- AC:END -->
