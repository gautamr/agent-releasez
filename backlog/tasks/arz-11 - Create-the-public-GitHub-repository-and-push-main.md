---
id: ARZ-11
title: Create the public GitHub repository and push main
status: To Do
assignee: []
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-09T05:00:00Z'
labels:
  - owner:human
milestone: m-0
dependencies:
  - ARZ-19
  - ARZ-20
priority: high
type: chore
ordinal: 11000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Publishing is the owner's decision. Create the repository on GitHub (public, MIT), add it as origin, push main, and protect main with pull requests and passing CI as the personal layer does (PL-4). The CI workflow (ARZ-19) and the community files (ARZ-20) are in main before the first push, so the repository is protected and documented from its first day.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The repository exists on GitHub and main is pushed
- [ ] #2 main requires a pull request and passing CI
- [ ] #3 The first run of ARZ-19's CI workflow on main passes on GitHub (run link in notes)
- [ ] #4 Private vulnerability reporting is enabled, as SECURITY.md says (repository settings)
<!-- AC:END -->
