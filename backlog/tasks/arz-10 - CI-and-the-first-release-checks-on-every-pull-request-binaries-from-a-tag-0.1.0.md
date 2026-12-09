---
id: ARZ-10
title: >-
  CI and the first release: checks on every pull request, binaries from a tag,
  0.1.0
status: To Do
assignee: []
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-09T05:00:00Z'
labels: []
milestone: m-0
dependencies:
  - ARZ-6
  - ARZ-8
  - ARZ-11
  - ARZ-19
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
- [ ] #1 A release workflow builds macOS and Linux binaries with checksums and publishes a GitHub release from a tag, in CI only
- [ ] #2 mise exec github:<owner>/agent-releasez@0.1.0 -- arz --version prints 0.1.0 on a clean machine
- [ ] #3 CHANGELOG.md has the 0.1.0 entry
- [ ] #4 Release binaries cover Linux x86_64 and arm64 (statically linked) and macOS arm64, each with a SHA-256 checksum and a build provenance attestation
- [ ] #5 CI runs the command tests on ubuntu and macos runners and compares the facts and notes made from the fixtures with the snapshots committed from a local run; any byte difference fails
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ARZ-1 plan (docs/SPEC.md, docs/research.md, decision-1 proposed): arz stays pure Rust (decision-1 keeps libgit2, zlib and zstd C code out), so static musl builds for Linux x86_64 and arm64 need no C cross-compiler. Attest with actions/attest v4 (actions/attest-build-provenance is now a wrapper) with id-token: write and attestations: write on the release job only (docs/research.md, GitHub Actions).

ARZ-1 review follow-up: 'no C cross-compiler' holds for git-cliff only; the HTTPS choice in ARZ-7 and ARZ-13 (ring and aws-lc-rs compile C) may add C code to the musl builds.

2026-12-09: the pull-request CI (former AC #1) moved to ARZ-19 so main is protected from its first push; this task keeps the release workflow, binaries and the snapshot comparison of notes.
<!-- SECTION:NOTES:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: @architect
created: 2026-12-04T17:51:00Z

---

Affected by decision-1 (proposed): arz runs the pinned git-cliff 2.14.2 binary and does not link git-cliff-core; rationale in docs/research.md#git-cliff.

---

author: @architect
created: 2026-12-05T00:57:00Z

---

decision-1 is now accepted (owner, 2026-12-05).

---

author: @architect
created: 2026-12-05T01:36:00Z

---

After the first version's check-in (decision-2, owner 2026-12-05): not built until the owner has used ARZ-2, 3, 4, 6 and 9 on real sprints.

---
<!-- COMMENTS:END -->
