---
id: ARZ-38
title: Report a system clock before 1970 as a surroundings problem in arz tag
status: To Do
assignee: []
created_date: '2026-12-23T03:37:00Z'
labels:
  - discovered
  - severity:S3
dependencies:
  - ARZ-7
priority: low
type: bug
ordinal: 37000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
arz tag reads the clock for the deploy tag's timestamp. A clock before 1970 (or past year 9999) is reported as internal, exit 5, which says it is a bug in arz; it is a problem with the surroundings (exit 3). Found in the ARZ-7 architect review. Out of scope: any other clock use (there is none).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A clock before 1970 makes arz tag exit 3 with a message naming the clock (unit test of the mapping)
<!-- AC:END -->
