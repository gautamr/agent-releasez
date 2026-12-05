---
id: ARZ-16
title: Give @{...} refs their own problem code, ref-unstable
status: To Do
assignee: []
created_date: '2026-12-05T02:06:00Z'
labels:
  - discovered
dependencies:
  - ARZ-2
priority: low
type: task
ordinal: 16000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the ARZ-2 review: arz refuses refs with @{...} (reflog entries, dates, @{upstream}) because they resolve differently on each machine, but reports them as ref-not-found, so a workflow cannot tell the two apart from the code. Exit 2 stays correct. Out of scope: any other ref syntax.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A ref containing @{ fails with exit 2 and problem code ref-unstable (command test)
- [ ] #2 SPEC §7.1 lists ref-unstable
<!-- AC:END -->
