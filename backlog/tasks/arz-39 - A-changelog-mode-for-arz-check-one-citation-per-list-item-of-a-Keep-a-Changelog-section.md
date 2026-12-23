---
id: ARZ-39
title: >-
  A changelog mode for arz check: one citation per list item of a Keep a
  Changelog section
status: To Do
assignee: []
created_date: '2026-12-23T11:10:00Z'
labels:
  - needs:owner-approval
dependencies: []
priority: medium
type: feature
ordinal: 38000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A consumer repository (agent-layerz, its TASK-182) keeps a hand-written Keep a Changelog CHANGELOG.md as the one home for user-facing changes and wants arz to check its release section against the facts of the range. arz check cannot do that today: it wants a citation on every line (§6.1), and a changelog entry is a list item that wraps over several lines with one citation at its end. Changelog prose also says 'release' in its own sense, which the deployed rule reads as a claim. Until this exists the consumer uses its own reconcile script over the facts file. A changed check rule is an owner decision.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 arz check has a mode (a flag or a note kind) where a list item, with its continuation lines, needs at least one citation, and every citation still names something in the facts (unit and command tests)
- [ ] #2 In that mode the version heading of a Keep a Changelog section and its date are not deployed claims, and the owner decision on the deployed rule for changelog prose is recorded in SPEC §6.1
- [ ] #3 Optionally, the mode reports a Done task of the range that no entry cites, unless the configuration marks it internal (test)
<!-- AC:END -->
