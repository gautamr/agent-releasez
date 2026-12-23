---
id: ARZ-43
title: Widen the deployed-claim words arz check recognises
status: To Do
assignee: []
created_date: '2026-12-23T18:10:00Z'
labels:
  - discovered
dependencies: []
priority: medium
type: feature
ordinal: 41000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
arz check treats deployed, live, shipped, released and rolled out as deployed claims. A model note (mode 3) could say 'now in production for every customer' and pass. Found in the ARZ-13 security review.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Lines claiming a change is in production or available to users (word list chosen in the plan, in SPEC §6.1) need deployed citations (unit and property tests)
<!-- AC:END -->
