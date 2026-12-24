---
id: ARZ-54
title: Set up the release gates in the repository settings before the first v* tag
status: To Do
assignee: []
created_date: '2026-12-24T17:59:00Z'
labels:
  - owner:human
  - area:release
dependencies:
  - ARZ-10
priority: high
type: chore
ordinal: 51000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the ARZ-10 security review: the checks inside release.yml come from the tagged commit, so the gates that stop a wrong release must live in the repository settings (CONTRIBUTING.md, Releases). Only the owner can change them, or an agent with the owner's explicit yes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A tag ruleset on refs/tags/v* lets only the owner create such tags and blocks updates and deletions (GET repos/<owner>/agent-releasez/rulesets)
- [ ] #2 The release environment has the owner as required reviewer and deployment branches and tags limited to v* (scripts/release/check-environment.sh passes)
- [ ] #3 Immutable releases are on for the repository (repository settings)
<!-- AC:END -->
