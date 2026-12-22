---
id: ARZ-34
title: Derive the prompt's sections and the renderer's from one table
status: To Do
assignee: []
created_date: '2026-12-22T19:54:00Z'
labels:
  - discovered
milestone: m-0
dependencies:
  - ARZ-8
priority: low
type: chore
ordinal: 33000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the ARZ-8 architecture review (22 Dec). crates/arz-core/src/prompt.rs copies each audience's section list and the type-to-section mapping from render.rs by hand. Its property test checks one direction only: a section the renderer writes must be in the prompt, but a section the renderer stops writing still passes. One table both read removes the drift. Out of scope: changing any section.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 render.rs and prompt.rs read each audience's sections from one definition (code review; the snapshots of notes and prompts are unchanged)
<!-- AC:END -->
