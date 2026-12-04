---
id: ARZ-15
title: >-
  Pin git-cliff in mise.toml by its aqua backend instead of the registry
  shorthand
status: To Do
assignee: []
created_date: '2026-12-04T17:49:00Z'
labels:
  - discovered
milestone: m-0
dependencies: []
priority: low
type: chore
ordinal: 15000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the ARZ-1 review: mise.toml pins git-cliff as "git-cliff" (registry shorthand), while the other tools name their backend (aqua:, github:). A shorthand can resolve to another backend when the mise registry changes, so the pinned binary could differ between a terminal and a runner. Out of scope: changing the version.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 mise.toml pins git-cliff 2.14.2 through an explicit backend, and mise exec -- git-cliff --version prints 2.14.2 (recorded in the notes)
<!-- AC:END -->
