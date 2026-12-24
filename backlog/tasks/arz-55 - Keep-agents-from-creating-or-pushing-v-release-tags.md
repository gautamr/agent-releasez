---
id: ARZ-55
title: Keep agents from creating or pushing v* release tags
status: To Do
assignee: []
created_date: '2026-12-24T17:59:00Z'
labels:
  - area:agents
  - needs:owner-approval
dependencies: []
priority: high
type: chore
ordinal: 52000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From the ARZ-10 security review: agents push with the owner's credentials, so a tag ruleset that lets the owner create v* tags lets an agent do it too, and a v* tag on a side-branch commit could carry a release.yml without the environment gate. AGENTS.md forbids it in text only. Add deny rules for git tag v* and git push of refs/tags/v* or --tags, and a pre-push hook that refuses refs/tags/v*, through .layer/ (a change to the agent layers: the owner approves the plan).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An agent's git push of a refs/tags/v* ref, or of --tags, is refused by the generated settings and by a pre-push hook (test of the hook with a scratch remote)
- [ ] #2 mise run alz:check passes after mise run alz:build
<!-- AC:END -->
