---
id: ARZ-25
title: >-
  Decide how release notes treat hotfix releases merged back, and whether a
  release and a sprint over the same commits share a facts path
status: To Do
assignee: []
created_date: '2026-12-10T20:37:00Z'
labels:
  - discovered
  - owner:human
  - needs:owner-approval
milestone: m-0
dependencies: []
priority: low
type: task
ordinal: 24000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the ARZ-9 review. (1) --release finds the previous release with git describe from the tag's first parent, so a hotfix tagged on a side branch (v1.0.1 from v1.0.0, merged into v1.1.0) is not the previous release of the merge and its commits appear in both release notes; a sprint note is unaffected. Options: document the limit (current SPEC §2.3), or detect several maximal earlier releases and exclude them all (range from several refs), or report it as a warning. (2) A release and a sprint covering the same two commits write the same <output>/<component>/<from12>..<to12>/facts.json, so the later run replaces the earlier's refs and source, which the note's range line prints. Options: keep, or include the source in the path.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The owner records both choices as decisions, linked from this task
<!-- AC:END -->
