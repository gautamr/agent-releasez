---
id: ARZ-20
title: Add the community files a public repository needs
status: To Do
assignee: []
created_date: '2026-12-09T05:00:00Z'
labels: []
milestone: m-0
dependencies: []
references:
  - README.md
priority: high
type: docs
ordinal: 20000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Before main is pushed (ARZ-11), contributors and security reporters need to know how to take part. arz reads untrusted repository content (commit messages, task files, OpenAPI files), so a private way to report a vulnerability matters. Out of scope: a code of conduct, unless the owner chooses one and its contact.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 SECURITY.md says how to report a vulnerability privately (GitHub private vulnerability reporting), which versions receive fixes, and that content of the repository being read is treated as untrusted (read)
- [ ] #2 CONTRIBUTING.md covers setup with mise, the commands of the README table, Conventional Commits with a task ID, the board in backlog/ and how to propose work without a task, the generated agent configuration, and that only CI publishes releases (read)
- [ ] #3 Issue templates for a bug and a feature request, and a pull request template that asks for the task ID and the checks run (.github/ISSUE_TEMPLATE, .github/pull_request_template.md)
- [ ] #4 None of the files names a client, employer, email address or private host (grep and review)
<!-- AC:END -->
