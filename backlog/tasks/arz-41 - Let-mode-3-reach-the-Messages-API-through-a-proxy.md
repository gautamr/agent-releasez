---
id: ARZ-41
title: Let mode 3 reach the Messages API through a proxy
status: To Do
assignee: []
created_date: '2026-12-23T18:10:00Z'
labels:
  - discovered
  - needs:owner-approval
dependencies:
  - ARZ-13
priority: low
type: feature
ordinal: 39000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
arz write --engine api runs curl with the cleared tool environment, so HTTPS_PROXY, NO_PROXY and CA-bundle variables are dropped and a runner behind a proxy cannot use mode 3; curl's error gives no hint. Found in the ARZ-13 architect review. Owner decision: pass those variables to curl only (not to git, git-cliff or oasdiff), or keep them out and name the cause in the error.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The chosen behaviour is in SPEC §6 rule 9 and a command test proves it with a local proxy or the error text
<!-- AC:END -->
