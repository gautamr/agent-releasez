---
id: ARZ-51
title: Require Conventional Commit messages in every release range
status: To Do
assignee: []
created_date: '2026-12-24T05:30:00Z'
labels:
  - area:facts
  - needs:owner-approval
dependencies: []
priority: high
type: feature
ordinal: 48000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Owner decision 2026-12-24: commits are a source of truth, so arz must check that their messages are proper. Today a commit that is not Conventional Commits 1.0.0 is kept with type null and asks for a patch under the semver rule, so a breaking change written as 'update stuff' is released as a patch. Proposal (needs the owner's yes on strictness): arz facts, arz version and arz render report each commit in the range whose message is not Conventional Commits as a new problem code, an error by default (exit 1), naming the commit and showing the expected form; a configuration key may lower it to a warning for repositories with older history. A pull-request check (arz lint-commits --from-ref --to-ref) lets CI refuse such commits before they merge.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A range with a commit whose message is not Conventional Commits gets the new problem code naming the commit (command test)
- [ ] #2 CI can check a pull request's commits before merge with one arz command (command test, usage.md example)
- [ ] #3 SPEC 4.2 and usage.md state the rule and how to lower it (doc check)
<!-- AC:END -->
