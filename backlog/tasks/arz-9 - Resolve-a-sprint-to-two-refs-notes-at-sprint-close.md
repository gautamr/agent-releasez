---
id: ARZ-9
title: 'Resolve a sprint to two refs: notes at sprint close'
status: To Do
assignee: []
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-04T17:39:00Z'
labels: []
milestone: m-0
dependencies:
  - ARZ-4
priority: low
type: feature
ordinal: 9000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From TASK-162: the owner runs two-week sprints on a Backlog.md board and wants notes at each sprint close. A sprint resolves to two refs (for example the deploy tags or commits at its start and end), never to a date window; the sprint:N label is extra information only.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 arz facts --sprint <n> resolves the sprint to two refs and records them in the facts (fixture test)
- [ ] #2 A commit made before midnight and deployed after lands in exactly one sprint's note (test)
- [ ] #3 A scheduled workflow example produces the sprint note at sprint close through the Action (docs/, actionlint and zizmor clean)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ARZ-1 plan (docs/SPEC.md, docs/research.md, decision-1 proposed): a sprint resolves to two refs recorded with source = sprint in range.from and range.to (SPEC §4.2); dates are never an input in schema version 1 (SPEC §2.1).
<!-- SECTION:NOTES:END -->
