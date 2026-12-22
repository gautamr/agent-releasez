---
id: ARZ-21
title: Lock tool checksums in mise.lock and run CI in locked mode
status: To Do
assignee: []
created_date: '2026-12-09T16:40:00Z'
updated_date: '2026-12-22T16:15:00Z'
labels: []
milestone: m-0
dependencies:
  - ARZ-19
priority: medium
type: chore
ordinal: 21000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ARZ-19's CI installs the versions pinned in mise.toml through a hash-pinned mise binary, but without mise.lock the tool downloads are not checked against recorded checksums, as agent-layerz's CI does (MISE_LOCKED=1). Generating the lock failed locally on 2026-12-09: mise 2026.11.15 could not load the Sigstore TUF trust root during lock-time provenance verification of actionlint 1.7.12 (gh attestation verify of the same archive passed, SHA-256 8aca8db9...). Generate it with the mise version CI pins (2026.9.1) or a fixed mise release. Related: ARZ-15 (git-cliff by its aqua backend).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 mise.lock holds a checksum for every tool in mise.toml for linux-x64 and macos-arm64 (mise lock --platform linux-x64,macos-arm64)
- [ ] #2 ci.yml sets MISE_LOCKED=1 and every job still passes (CI run)
<!-- AC:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: @backend-engineer
created: 2026-12-22T16:15:00Z

---

ARZ-5 (22 Dec) adds github:oasdiff/oasdiff to the install_args of the CI rust job, so the runner now downloads oasdiff 1.38.0 through mise as well; its checksum belongs in the same mise.lock. Raised by the ARZ-5 security review.

---
<!-- COMMENTS:END -->
