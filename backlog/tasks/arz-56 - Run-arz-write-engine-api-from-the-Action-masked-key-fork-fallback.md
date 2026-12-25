---
id: ARZ-56
title: 'Run arz write --engine api from the Action: masked key, fork fallback'
status: To Do
assignee: []
created_date: '2026-12-24T18:00:00Z'
labels:
  - area:action
dependencies:
  - ARZ-14
priority: medium
type: feature
ordinal: 51000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Moved from ARZ-14 (criteria 8 and 9) by the owner's delivery plan, choice B (2026-12-24), so the Action ships with 0.1.0 without its model engine. Originally from ARZ-13.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 On a runner, the Action's engine: api input takes the key from a secret, masks it, and never echoes it in logs (workflow test with a dummy secret and a stub server)
- [ ] #2 With no key (a pull request from a fork), the Action falls back to arz render when asked and says so in the job summary (workflow test)
<!-- AC:END -->
