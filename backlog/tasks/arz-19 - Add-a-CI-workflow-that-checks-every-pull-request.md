---
id: ARZ-19
title: Add a CI workflow that checks every pull request
status: Done
assignee:
  - '@claude'
created_date: '2026-12-09T05:00:00Z'
updated_date: '2026-12-09T16:44:00Z'
labels: []
milestone: m-0
dependencies: []
references:
  - docs/SPEC.md
priority: high
type: chore
ordinal: 19000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Split from ARZ-10 so main is protected by a working CI from its first push (ARZ-11), instead of waiting for ARZ-6 and ARZ-8. The workflow file is written and checked locally before the repository exists; its first run on GitHub is recorded in ARZ-11. Follow agent-layerz's CI workflow. Out of scope: release binaries, checksums and attestations (ARZ-10), and the snapshots of notes (ARZ-6, ARZ-10).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The command tests that compare the fixtures' facts with fixtures/expected byte for byte run on both runners (workflow file; CI log in ARZ-11)
- [x] #2 Every action is pinned by full commit SHA, the workflow grants only contents: read, and checkout sets persist-credentials: false (zizmor)
- [x] #3 actionlint and zizmor are pinned through mise and a mise task runs both on .github/workflows; it passes locally (command output in notes)
- [x] #4 CI installs the tools from mise.toml through a pinned mise action, so a runner uses the same versions as a terminal (SPEC §7; workflow file)
- [x] #5 ci.yml runs on every pull request and push to main: lint and tests (mise run lint, mise run test) on ubuntu-latest and macos-latest; rust:doc, rust:msrv, rust:deny, rust:audit, workflows:lint and alz check on Linux (workflow file). rust:ci is split into jobs because cargo-audit has no macOS arm64 build.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. mise.toml: pin actionlint 1.7.12 and zizmor 1.32.0 (the pins agent-layerz uses) and add a workflows:lint task.
2. mise.lock for linux-x64 and macos-arm64, so CI installs in locked mode with checksums.
3. .github/workflows/ci.yml, adapted from agent-layerz rust.yml: rust (lint and tests on ubuntu-latest and macos-latest, git-cliff installed), docs and MSRV (Linux), supply chain (deny and audit, Linux, weekly too), workflows (actionlint, zizmor), agent config (alz pinned by SHA-256 and build attestation, alz check --skip-identity). Pinned mise binary by SHA-256, actions by commit SHA, contents: read, persist-credentials: false.
4. CONTRIBUTING: workflows:lint row.
Checks: mise run workflows:lint; mise install --locked; rust:ci; alz:check.
Risks: rust:ci as one task cannot run on macOS (cargo-audit is Intel-only), so CI runs its parts in jobs; AC #1 is reworded to say so. The first run on GitHub is only provable in ARZ-11.

Update 2026-12-09: mise.lock and mise install --locked moved to ARZ-21 (local mise 2026.11.15 failed lock-time provenance verification).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Found during ARZ-20: alz is not pinned in mise.toml, so mise install does not provide it and CI cannot run mise run alz:check without installing a pinned, verified alz release (as agent-layerz-personal's CI does).

Checks run 2026-12-09:
- mise run workflows:lint (actionlint 1.7.12 with shellcheck 0.11.0, now pinned in mise.toml; zizmor 1.32.0 --pedantic --offline): no findings.
- mise run rust:ci on top of ARZ-22: 73 tests passed, 0 failed; cargo deny and cargo audit clean.
- alz check --skip-identity: check passed, 91 generated files match.
- With an empty HOME and GIT_TERMINAL_PROMPT=0, git ls-remote https://github.com/gautamr/agent-layerz-personal v0.7.0 resolves (cde0abb8...) and the alz 0.6.0 linux-musl asset answers 200, so the agent-config job needs no login.
Fresh-context security review: approve, no blockers; acted on: evidence recorded here, cold fetch checked, shellcheck pinned. Open: the first run on GitHub (ARZ-11) and checksum locking (ARZ-21, with ARZ-15).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added .github/workflows/ci.yml: lint and tests on ubuntu-latest and macos-latest; docs, MSRV, supply chain (also weekly), workflow lint and alz check on Linux. The mise binary, alz (with build attestation) and every action are pinned by hash; contents: read; no persisted credentials. mise.toml pins actionlint, shellcheck and zizmor with a workflows:lint task. Checks: workflows:lint, rust:ci, alz check all pass; security review approved. Open: first GitHub run in ARZ-11; mise.lock in ARZ-21.
<!-- SECTION:FINAL_SUMMARY:END -->
