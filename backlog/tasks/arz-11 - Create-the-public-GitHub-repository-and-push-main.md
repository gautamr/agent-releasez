---
id: ARZ-11
title: Create the public GitHub repository and push main
status: Done
assignee: []
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-24T17:48:00Z'
labels:
  - owner:human
milestone: m-0
dependencies:
  - ARZ-19
  - ARZ-20
priority: high
type: chore
ordinal: 11000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Publishing is the owner's decision. Create the repository on GitHub (public, MIT), add it as origin, push main, and protect main with pull requests and passing CI as the personal layer does (PL-4). The CI workflow (ARZ-19) and the community files (ARZ-20) are in main before the first push, so the repository is protected and documented from its first day.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The repository exists on GitHub and main is pushed
- [x] #2 main requires a pull request and passing CI
- [x] #3 The first run of ARZ-19's CI workflow on main passes on GitHub (run link in notes)
- [x] #4 Private vulnerability reporting is enabled, as SECURITY.md says (repository settings)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-11: repository created by the owner (public). origin added locally with main tracking origin/main. Settings: description and topics, wiki and projects off, delete branch on merge, update-branch button on. Private vulnerability reporting enabled (GET repos/<owner>/agent-releasez/private-vulnerability-reporting returns enabled: true) - AC #4. Dependabot alerts on. Branch ruleset for main (deletion, non-fast-forward, pull request with 0 approvals and resolved threads, the five CI checks from GitHub Actions, strict) is prepared and applied after the owner's first push, so it cannot block that push.

Verified 2026-12-24 (work done by the owner): the repository is public with main pushed (AC #1); the active branch ruleset 'main' has deletion, non_fast_forward, pull_request and required_status_checks (strict) with the six CI checks rust (ubuntu-latest), rust (macos-latest), docs and MSRV, supply chain, workflows and agent config is current (AC #2); the first push run of ci.yml on main passed: https://github.com/gautamr/agent-releasez/actions/runs/48775140396 (AC #3).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The owner created the public repository and pushed main; main is protected by a ruleset requiring a pull request and the six CI checks, branches up to date; the first CI run on main passed; private vulnerability reporting is on. Closed after verification through the GitHub API.
<!-- SECTION:FINAL_SUMMARY:END -->
