---
id: ARZ-48
title: Warn when a range rewrites the contract changes file more than once
status: To Do
assignee: []
created_date: '2026-12-23T21:53:00Z'
updated_date: '2026-12-24T05:30:00Z'
labels:
  - discovered
  - needs:owner-approval
dependencies:
  - ARZ-45
priority: low
ordinal: 45000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the ARZ-45 architect review. arz reads a component's contract_changes file only at the to-commit, so when one release's range rewrites it twice, a breaking change listed only in the earlier version is lost and arz version may bump too little. Options: warn (a new warning code) naming the commits that changed the file, or read every version in the range and combine them. The owner decides which.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A range that changes the contract changes file in more than one commit gives the chosen behaviour (warning or combined changes), stated in SPEC 4.1 (command test)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Won't do (owner, 2026-12-24): contract_changes is being removed by ARZ-50, so a range that rewrites the file can no longer lose changes. Contract changes come only from oasdiff over committed OpenAPI files, which compares the two ends and misses nothing in between.
<!-- SECTION:NOTES:END -->
