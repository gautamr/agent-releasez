---
id: ARZ-6
title: >-
  Render a plain note from templates and reject uncited lines: arz render and
  arz check
status: To Do
assignee: []
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-04T17:24:00Z'
labels: []
milestone: m-0
dependencies:
  - ARZ-3
priority: high
type: feature
ordinal: 6000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With no model available, one command still produces a note that passes the citation check. The check is the gate for every writer: templates, models and people alike. From both earlier plans: every line cites a task, decision or commit, and a note never says deployed for a change that is only committed or pushed.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 arz render writes a note per configured audience from the facts, with no model (command test)
- [ ] #2 arz check rejects a note with a line that cites nothing in the facts, naming the line, and exits non-zero (command test)
- [ ] #3 arz check rejects a note that calls a change deployed when its delivery state is not deployed (test)
- [ ] #4 check(facts, render(facts)) is accepted for generated facts (property test)
- [ ] #5 Rendering the same facts twice gives byte-identical notes (test)
- [ ] #6 arz check --format github prints each uncited line as a workflow annotation (::error file=...,line=...::) and keeps the documented exit code (command test)
- [ ] #7 Output has colour only on a terminal and none with NO_COLOR or when piped; no command ever prompts (command tests with no TTY)
<!-- AC:END -->
