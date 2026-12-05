---
id: ARZ-9
title: 'Resolve a sprint to two refs: notes at sprint close'
status: To Do
assignee: []
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-05T06:17:00Z'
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
- [ ] #1 A commit made before midnight and deployed after lands in exactly one sprint's note (test)
- [ ] #2 arz facts --sprint <n> and --release <tag> resolve their ranges from tags and record source sprint or release (fixture tests)
- [ ] #3 The release ranges of a sprint follow one another and their commits equal the sprint range's (property test)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ARZ-1 plan (docs/SPEC.md, docs/research.md, decision-1 proposed): a sprint resolves to two refs recorded with source = sprint in range.from and range.to (SPEC §4.2); dates are never an input in schema version 1 (SPEC §2.1).
<!-- SECTION:NOTES:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: @architect
created: 2026-12-05T01:36:00Z

---

decision-3 (owner, 2026-12-05) settles the ranges (SPEC §2.3): --release <tag> runs from the nearest earlier tag matching the component's tags glob to <tag>; --sprint <n> runs from sprint/<component>/<n-1> to sprint/<component>/<n>, each on the commit of the sprint's last release; board sprint:N labels are information only. In the first version (decision-2). Proposed criteria (owner to approve): replace #1 with 'arz facts --sprint <n> and --release <tag> resolve their ranges from tags and record source sprint or release (fixture tests)'; add 'the release ranges of a sprint follow one another and their commits equal the sprint range's (property test)'; move #3 (the scheduled workflow through the Action) to a new task after ARZ-14, since the Action comes after the first version's check-in.

---

author: @architect
created: 2026-12-05T06:17:00Z

---

Owner approved the proposed criteria on 2026-12-05: old #1 replaced by #2, #3 added, and the scheduled workflow criterion moved to ARZ-17 (after ARZ-14).

---
<!-- COMMENTS:END -->
