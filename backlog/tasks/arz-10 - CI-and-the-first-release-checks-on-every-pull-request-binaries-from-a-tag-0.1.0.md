---
id: ARZ-10
title: >-
  CI and the first release: checks on every pull request, binaries from a tag,
  0.1.0
status: To Do
assignee: []
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-04T17:24:00Z'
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
Mode 1 pins a released arz through mise (github:<owner>/agent-releasez@<version>), and the GitHub Action (ARZ-14) downloads the same binaries, so arz needs release binaries for the owner's machines and the GitHub-hosted runners. Follow agent-layerz's CI and release workflows: rust:ci on every pull request, actionlint and zizmor on the workflows, binaries built and published only by CI from a tag. The CI job also proves docs/SPEC.md section 7 rule 2: files made on a runner equal the snapshots made locally.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A CI workflow runs mise run rust:ci and alz:check on every pull request
- [ ] #2 A release workflow builds macOS and Linux binaries with checksums and publishes a GitHub release from a tag, in CI only
- [ ] #3 mise exec github:<owner>/agent-releasez@0.1.0 -- arz --version prints 0.1.0 on a clean machine
- [ ] #4 CHANGELOG.md has the 0.1.0 entry
- [ ] #5 Release binaries cover Linux x86_64 and arm64 (statically linked) and macOS arm64, each with a SHA-256 checksum and a build provenance attestation
- [ ] #6 CI runs the command tests on ubuntu and macos runners and compares the facts and notes made from the fixtures with the snapshots committed from a local run; any byte difference fails
<!-- AC:END -->
