---
id: ARZ-24
title: >-
  Decide how far the deployed-claim check reaches: synonyms, HTML entities,
  look-alike letters and GitHub mentions in notes
status: To Do
assignee: []
created_date: '2026-12-10T20:23:00Z'
labels:
  - discovered
  - owner:human
  - needs:owner-approval
milestone: m-0
dependencies: []
priority: low
type: task
ordinal: 23000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the ARZ-6 review. SPEC §6.1 matches five claim words after dropping emphasis marks, HTML and format characters; synonyms ('launched', 'in production', 'available to all users'), HTML entities (&#121;), confusable letters and GitHub autolinks (@org/team mentions, #123) in repository text are not handled. The owner decides whether the check stays a guard against careless claims or widens, and whether notes neutralise @mentions before they are pasted into a GitHub release. Also open: arz render overwrites <audience>.md beside the facts, where a mode-1 note might live (ARZ-8, ARZ-12).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The owner records the scope of the claim check and of mention handling as a decision, linked from this task
<!-- AC:END -->
