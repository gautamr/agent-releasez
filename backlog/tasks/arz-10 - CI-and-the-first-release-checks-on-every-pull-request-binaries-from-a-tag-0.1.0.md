---
id: ARZ-10
title: >-
  CI and the first release: checks on every pull request, binaries from a tag,
  0.1.0
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-25T12:16:00Z'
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
- [x] #3 CHANGELOG.md has the 0.1.0 entry
- [ ] #4 Release binaries cover Linux x86_64 and arm64 (statically linked) and macOS arm64, each with a SHA-256 checksum and a build provenance attestation
- [x] #5 CI runs the command tests on ubuntu and macos runners and compares the facts and notes made from the fixtures with the snapshots committed from a local run; any byte difference fails
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ARZ-1 plan (docs/SPEC.md, docs/research.md, decision-1 proposed): arz stays pure Rust (decision-1 keeps libgit2, zlib and zstd C code out), so static musl builds for Linux x86_64 and arm64 need no C cross-compiler. Attest with actions/attest v4 (actions/attest-build-provenance is now a wrapper) with id-token: write and attestations: write on the release job only (docs/research.md, GitHub Actions).

ARZ-1 review follow-up: 'no C cross-compiler' holds for git-cliff only; the HTTPS choice in ARZ-7 and ARZ-13 (ring and aws-lc-rs compile C) may add C code to the musl builds.

2026-12-09: the pull-request CI (former AC #1) moved to ARZ-19 so main is protected from its first push; this task keeps the release workflow, binaries and the snapshot comparison of notes.

Owner 2026-12-24: end-to-end delivery is wanted now so arz can be used in other projects, which replaces decision-2's wait for real sprints (the plan in the session, item E). Scope by the plan: release.yml adapted from agent-layerz (no crates.io, no .deb/.rpm), targets Linux x86_64 and arm64 static musl and macOS arm64 (AC #4), SHA-256 sums, build provenance attestations, publishing gated by the release environment. AC #5: the rust job of ci.yml already runs the command tests on ubuntu-latest and macos-latest against fixtures/expected byte for byte. The 0.1.0 version bump and CHANGELOG entry (AC #3) come in the release pull request after ARZ-14 and the README; AC #2 is checked after the owner publishes v0.1.0.

Built (2026-12-24): .github/workflows/release.yml (validate, build per target, release gated by the release environment), scripts/release/ (crate-version, check-tag, check-environment, release-targets, release-files, package, collect-release-files, changelog-section, release-notes) with scripts/release/test.sh, mise tasks dist:build and release:test, [profile.dist] in Cargo.toml, CHANGELOG heading [Unreleased], CONTRIBUTING.md Releases. Local: release:test passes; workflows:lint (actionlint, zizmor --pedantic) no findings; TARGET=aarch64-apple-darwin mise run dist:build builds a 2.2 MB arz that prints arz 0.0.0; mise run test, lint, rust:ci exit 0. The pull request's release run proves the three builds and the static check on GitHub.

Security review (no blocker) acted on: check-environment.sh also requires the release environment to limit deployments to chosen refs (custom branch and tag policies); each .sha256 must name exactly its archive before SHA256SUMS is written; the release notes name the Action only when the tagged commit has action.yml, and the verify command adds --deny-self-hosted-runners; CONTRIBUTING lists the three gates (tag ruleset with v* tags made only in the web interface, the release environment, immutable releases). The two SHOULDs that need the owner became tasks: ARZ-54 (owner:human, set up the gates before the first tag) and ARZ-55 (agent deny rules and a pre-push hook for v* tags, needs:owner-approval). shellcheck now runs on scripts/*/*.sh in mise run workflows:lint (exit 0).

Merged through PR #23 (90d6286, b23f7cd). AC #5: the rust job of ci.yml runs every command test on ubuntu-latest and macos-latest and compares the fixture facts and notes byte for byte with fixtures/expected (green on PR #23's last run). The PR run of release.yml also passed: validate, and the three builds (x86_64 and aarch64 linux musl static, aarch64 apple darwin), each printing 'arz 0.0.0'. ACs #1 and #4 (publish, checksums and attestations on the release) are proven only by the first tag; #2 after the owner publishes 0.1.0; #3 in the 0.1.0 release PR. Stays In Progress until then.

Release pull request for 0.1.0 (chore/release-0.1.0): crates at 0.1.0, ARZ_PIN=0.1.0, CHANGELOG.md has '## [0.1.0] - 2026-12-25' with every task since ARZ-1 grouped under Added (the Unreleased list had missed ARZ-5 onwards). scripts/release/test.sh now tests changelog-section and release-notes on a changelog of its own (ARZ_CHANGELOG) and requires the real CHANGELOG to have a section for the crate's version once it is not 0.0.0; before, it required a non-empty Unreleased section, which every release empties. Checks: release:test, action:test, lint, test, workflows:lint all pass; release-notes.sh 0.1.0 prints the section and the install lines.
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
