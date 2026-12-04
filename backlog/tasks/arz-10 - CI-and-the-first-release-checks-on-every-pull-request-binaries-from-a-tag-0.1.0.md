---
id: ARZ-10
title: >-
  CI and the first release: checks on every pull request, binaries from a tag,
  0.1.0
status: To Do
assignee: []
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-04T17:13:00Z'
labels: []
milestone: m-0
dependencies:
  - ARZ-6
  - ARZ-8
  - ARZ-11
priority: high
type: chore
ordinal: 10000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Mode 1 pins a released arz through mise (github:<owner>/agent-releasez@<version>), so arz needs release binaries. Follow agent-layerz's CI and release workflows: rust:ci on every pull request, actionlint and zizmor on the workflows, binaries built and published only by CI from a tag.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A CI workflow runs mise run rust:ci and alz:check on every pull request
- [ ] #2 A release workflow builds macOS and Linux binaries with checksums and publishes a GitHub release from a tag, in CI only
- [ ] #3 mise exec github:<owner>/agent-releasez@0.1.0 -- arz --version prints 0.1.0 on a clean machine
- [ ] #4 CHANGELOG.md has the 0.1.0 entry
<!-- AC:END -->
