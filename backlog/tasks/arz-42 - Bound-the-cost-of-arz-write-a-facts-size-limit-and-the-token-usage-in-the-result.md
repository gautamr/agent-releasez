---
id: ARZ-42
title: >-
  Bound the cost of arz write: a facts size limit and the token usage in the
  result
status: To Do
assignee: []
created_date: '2026-12-23T18:10:00Z'
labels:
  - discovered
dependencies:
  - ARZ-13
priority: medium
type: feature
ordinal: 40000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
arz write sends the whole facts file, twice when a draft is revised, for each audience, with no size cap; a first release over a long history could cost much and hold a job for a long time. Found in the ARZ-13 security review. Out of scope: streaming.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A facts file above a configured size (default chosen in the plan) is refused before any request, with the size and the limit (command test)
- [ ] #2 The JSON result reports input and output tokens per audience from the API's usage (test against the stub)
<!-- AC:END -->
