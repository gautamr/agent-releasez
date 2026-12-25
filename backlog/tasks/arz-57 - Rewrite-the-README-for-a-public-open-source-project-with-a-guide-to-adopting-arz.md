---
id: ARZ-57
title: >-
  Rewrite the README for a public open-source project, with a guide to adopting
  arz
status: Done
assignee:
  - '@claude'
created_date: '2026-12-25T12:10:00Z'
updated_date: '2026-12-25T15:38:00Z'
labels:
  - area:docs
dependencies:
  - ARZ-14
priority: high
type: docs
ordinal: 53000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The owner asked (2026-12-24) for a README that reflects everything built so far, as a real open-source project on GitHub: what arz is and why, how it works with git, git-cliff, oasdiff and an optional model, install by mise, the Action, a release download or cargo, a quick start, the commit and OpenAPI gate, versioning, deploys, configuration, docs, contributing, security and licence. A separate guide walks a team through adopting arz in an existing repository. Out of scope: changes to behaviour.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 README.md states what arz does, how it works, how to install it (mise, the Action, a verified download, cargo) and covers notes, the commit and OpenAPI gate, versions, deploys and the optional model, each linking to its section of docs/usage.md (read and link check)
- [x] #2 docs/adopting.md takes a repository from nothing to notes on every pull request, a gated commit history, versions and deploy tags, step by step (read)
- [x] #3 Every relative link in README.md and docs/adopting.md resolves to a file and heading that exist (a link check run in the task notes)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Written (2026-12-25): README.md rewritten (badges, what and why, how it works with git, git-cliff, oasdiff and the optional model, install by mise, the Action, a verified download or cargo, quick start, ranges, the commit and OpenAPI gate, versions, deploys, model, configuration, a sample note, the Action's inputs and outputs, adopting, a documentation table, contributing, security, licence); docs/adopting.md (eight steps from install to deploy tags and the optional model); docs/usage.md install section now names mise, the releases and the Action, and its deploy ruleset sentence no longer claims a ruleset can single out one workflow (the ARZ-14 security review). Link check: a script that resolves every relative link and #heading (GitHub slugs) of README.md, docs/adopting.md, docs/usage.md and docs/github-action.md: 68 links, none broken; it reports a missing file and a missing heading on a test file. mise run test 0, mise run lint 0. Install commands name 0.1.0, which the release PR publishes next.

Landed through PR #25 (c03bb2a). Moved to Done on the owner's word (2026-12-25).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
README.md rewritten for a public project (what, why, how it works, four installs, ranges, the commit and OpenAPI gate, versions, deploys, the optional model, configuration, a sample note, the Action, docs, contributing, security, licence) and docs/adopting.md, an eight-step guide from install to deploy tags. 68 relative links checked; mise run test and lint pass. The install lines name 0.1.0, published by the release PR that follows.
<!-- SECTION:FINAL_SUMMARY:END -->
