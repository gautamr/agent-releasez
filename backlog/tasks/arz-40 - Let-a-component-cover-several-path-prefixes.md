---
id: ARZ-40
title: Let a component cover several path prefixes
status: To Do
assignee: []
created_date: '2026-12-23T17:45:00Z'
labels:
  - discovered
  - needs:owner-approval
dependencies: []
priority: medium
type: feature
ordinal: 38000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A component takes one path prefix today, so a project whose component spans several directories filters git log itself. Asked for by a project that uses arz (2026-12-23). Out of scope: globs. Decide the config shape (paths = [...] beside path) in the plan; the facts and CommitSet law must hold for a union of prefixes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A component with paths = ["a", "b"] gathers the commits that touch either prefix, once each (command test on a fixture)
- [ ] #2 only(p ∪ q, x) = only(p, x) ⊕ only(q, x) holds (property test beside CommitSet)
<!-- AC:END -->
