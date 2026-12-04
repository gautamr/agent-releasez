---
id: ARZ-8
title: 'Print the writer prompt every writing mode follows: arz prompt'
status: To Do
assignee: []
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-04T17:39:00Z'
labels: []
milestone: m-0
dependencies:
  - ARZ-6
priority: high
type: feature
ordinal: 8000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
One writer prompt, owned by arz, so modes 1, 2 and 3 never keep copies that drift. The personal layer's gr-release-notes skill (mode 1) tells the agent to run arz prompt and follow it; arz write (modes 2 and 3) embeds the same text.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 arz prompt --audience <a> prints the writer prompt for each configured audience (command test)
- [ ] #2 The prompt says to use only the facts file, to cite every line, and never to say deployed unless the facts do (snapshot test)
- [ ] #3 A note written by following the prompt on a fixture passes arz check (recorded in the notes)
- [ ] #4 arz prompt reads nothing from the environment, so the prompt is the same on a terminal and on a runner (test)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ARZ-1 plan (docs/SPEC.md, docs/research.md, decision-1 proposed): the prompt must state the citation syntax of SPEC §6.1 and the delivery rule of SPEC §4.2 (deployed only from a confirming anchor).
<!-- SECTION:NOTES:END -->
