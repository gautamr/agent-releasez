---
id: ARZ-19
title: Add a CI workflow that checks every pull request
status: To Do
assignee: []
created_date: '2026-12-09T05:00:00Z'
updated_date: '2026-12-09T05:04:00Z'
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
- [ ] #1 .github/workflows/ci.yml runs mise run rust:ci and mise run alz:check on every pull request and on pushes to main, on ubuntu and macos runners (workflow file)
- [ ] #2 The command tests that compare the fixtures' facts with fixtures/expected byte for byte run on both runners (workflow file; CI log in ARZ-11)
- [ ] #3 Every action is pinned by full commit SHA, the workflow grants only contents: read, and checkout sets persist-credentials: false (zizmor)
- [ ] #4 actionlint and zizmor are pinned through mise and a mise task runs both on .github/workflows; it passes locally (command output in notes)
- [ ] #5 CI installs the tools from mise.toml through a pinned mise action, so a runner uses the same versions as a terminal (SPEC §7; workflow file)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Found during ARZ-20: alz is not pinned in mise.toml, so mise install does not provide it and CI cannot run mise run alz:check without installing a pinned, verified alz release (as agent-layerz-personal's CI does).
<!-- SECTION:NOTES:END -->
