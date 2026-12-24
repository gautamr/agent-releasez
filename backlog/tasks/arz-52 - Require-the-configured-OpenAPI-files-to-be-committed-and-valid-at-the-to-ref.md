---
id: ARZ-52
title: Require the configured OpenAPI files to be committed and valid at the to-ref
status: To Do
assignee: []
created_date: '2026-12-24T05:30:00Z'
labels:
  - area:contract
  - needs:owner-approval
dependencies:
  - ARZ-50
priority: high
type: feature
ordinal: 49000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Owner decision 2026-12-24: committed OpenAPI files are the source of truth for contract changes, so arz must check they are there and proper. Today a configured openapi file missing at both ends only makes the contract kind unavailable (no-openapi-file) and arz version's contract rule finds nothing to release; a file oasdiff cannot load is already tool-failed (exit 3). Proposal (needs the owner's yes): a configured openapi file missing at the to-ref is an error naming the file, unless the range removed it on purpose (spec-removed stays); the file must load as OpenAPI 3.x at the to-ref; and a commit in the range that changes a configured OpenAPI file without a feat, fix or breaking marker gets a warning, so commit messages and the contract agree.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A configured openapi file missing at the to-ref is reported with a problem naming the file (command test)
- [ ] #2 An OpenAPI file that does not load at the to-ref fails the run naming the file (command test)
- [ ] #3 A breaking contract change in a range whose commits carry no breaking marker is reported (command test)
<!-- AC:END -->
