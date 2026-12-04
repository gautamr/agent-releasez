---
id: ARZ-5
title: >-
  Add migrations and API contract changes: oasdiff between the two refs, each
  marked breaking or not
status: To Do
assignee: []
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-04T17:24:00Z'
labels: []
milestone: m-0
dependencies:
  - ARZ-3
priority: medium
type: feature
ordinal: 5000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Two delta kinds that matter most to consumers. Migrations added under a configured folder; API contract changes from the OpenAPI files at both refs through the pinned oasdiff (1.38.0, the gr-api-design pin), each marked with Impact (Compatible < Breaking). Path hints in the configuration flag the affected items as action required, with no model.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Migrations added in the range appear in the facts (fixture, command test)
- [ ] #2 Contract changes between the two refs appear with Impact breaking or compatible, and the facts say plainly when none could be produced (fixtures with and without an OpenAPI file)
- [ ] #3 A path hint in the configuration marks the affected items as action required without any model (test)
- [ ] #4 oasdiff runs through arz-io as a pinned binary with an argument array, never a shell string (code review)
- [ ] #5 A missing oasdiff or one at another version than the pin is reported with an exit code for the surroundings, never skipped silently (command test)
<!-- AC:END -->
