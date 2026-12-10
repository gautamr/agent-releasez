---
id: ARZ-6
title: >-
  Render a plain note from templates and reject uncited lines: arz render and
  arz check
status: To Do
assignee: []
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-10T20:06:00Z'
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
- [ ] #8 arz render writes one note per audience of the component, and a component's audiences override the top-level list (command test)
- [ ] #9 Board text (task titles, statuses and final summaries, decision titles) is escaped in notes, so it cannot forge a citation, heading, link or HTML (property test with hostile text)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ARZ-1 plan (docs/SPEC.md, docs/research.md, decision-1 proposed): citations are SPEC §6.1: [ARZ-2], [decision-3], or a unique commit prefix of at least seven hex digits; blank lines and headings are exempt. --format github shape and escaping are SPEC §7.2; check rejects with exit 1 (SPEC §7.1). Default note sections follow Keep a Changelog 1.1.0 (Added, Changed, Deprecated, Removed, Fixed, Security), breaking changes and removals first; a diverged range is stated in the first content line, citing the from-commit (SPEC §2.2).

ARZ-1 review follow-up (supersedes the earlier ARZ-1 note where they differ): SPEC §6.1 now defines the citable set (commit items, range.from/to commits, merge_base, tasks, decisions), escaping of repository text in notes, and the deployed claim (word list on every line including headings; a task's delivery is the meet of its commits', docs/algebra.md 'Delivery of a task'). Open for this task (SPEC §10): how a renderer marks quoted repository text so a summary containing 'deployed' is not a claim, keeping check(render) accepted. Property test with hostile text ([deadbeef], leading #, HTML, newlines).

ARZ-1 re-review: a marked quoted span may count as quoted only if it equals the escaped text of an item cited on the same line, so the marking is not a way around the deployed-claim check (SPEC §10).
<!-- SECTION:NOTES:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: @architect
created: 2026-12-05T01:36:00Z

---

Owner requirement 2026-12-05: audiences are chosen per component from engineering, stakeholders (plain language for the people the team delivers to), operations (what to do around a deploy) and integrators (API consumers; a mobile app leaves it out) (SPEC §3.1). Proposed criterion to add (owner to approve): arz render writes one note per audience of the component, and a component's audiences override the top-level list (command test). Open with ARZ-9 (SPEC §10): one note for a release or sprint across several repositories sharing a hub board.

---

author: @architect
created: 2026-12-05T06:17:00Z

---

Owner approved the proposed criterion on 2026-12-05; added as #8.

---
<!-- COMMENTS:END -->
