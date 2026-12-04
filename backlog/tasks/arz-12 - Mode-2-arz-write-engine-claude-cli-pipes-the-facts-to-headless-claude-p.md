---
id: ARZ-12
title: 'Mode 2: arz write --engine claude-cli pipes the facts to headless claude -p'
status: To Do
assignee: []
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-04T17:24:00Z'
labels: []
milestone: m-1
dependencies:
  - ARZ-10
  - ARZ-14
priority: medium
type: feature
ordinal: 12000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Starts after mode 1 (the personal layer's gr-release-notes skill, PL-11) works against arz 0.1.0. arz runs claude -p through arz-io with the facts file and the arz prompt text on standard input, reads the draft, and runs the citation check before saving. arz never reads Claude Code's stored login; it uses whatever Claude Code is signed in with.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 arz write --engine claude-cli --audience <a> saves a draft only when it passes arz check, and reports the failing lines otherwise (command test with a stub claude on PATH)
- [ ] #2 claude is run with an argument array and an explicit environment; arz reads no credential file (code review and test)
- [ ] #3 A missing claude binary gives a clear error naming the engine (command test)
- [ ] #4 On a runner, mode 2 runs through the Action's engine input when Claude Code is installed and a credential the terms allow is passed from a secret; which credentials qualify is recorded in docs/SPEC.md (workflow test or recorded manual run)
- [ ] #5 With no credential (a pull request from a fork), the Action falls back to arz render when asked and says so in the job summary (workflow test)
<!-- AC:END -->
