---
id: ARZ-46
title: Let the configuration add writer instructions per audience
status: To Do
assignee: []
created_date: '2026-12-23T20:50:00Z'
labels:
  - needs:owner-approval
dependencies: []
priority: medium
type: feature
ordinal: 44000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Per-audience writer instructions. Allow optional extra instructions per audience in .arz.toml, for example: plain sentences for app developers, saying what changed and what the app must do. Record them in the result. They must never relax the citation rules.

Requested 2026-12-23 by a project that pins arz c666980. Today the writer prompt is a function of the audience alone (SPEC §6.3); this makes it depend on the configuration too, so the plan needs the owner's yes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An optional per-audience instructions text in .arz.toml is added to the writer prompt of arz prompt and arz write after the rules, under its own heading (command test)
- [ ] #2 The instructions used are recorded in the result (test)
- [ ] #3 The prompt says the citation rules come first, and a note that follows instructions against them still fails arz check (test)
<!-- AC:END -->
