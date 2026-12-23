---
id: ARZ-47
title: Keep @-mentions and e-mail addresses in quoted repository text from linking
status: To Do
assignee: []
created_date: '2026-12-23T21:14:00Z'
labels:
  - discovered
  - area:check
  - needs:owner-approval
dependencies: []
priority: low
ordinal: 42000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A rendered note quotes commit summaries and task titles exactly. GitHub turns an @-mention or an e-mail address inside such a quote into a link, and a mention notifies that person; no Markdown escape prevents it (checked with GitHub's markdown API: \@name still mentions). Found by the ARZ-36 security review. Out of scope: rejecting them outside quotes, which ARZ-36 does.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A rendered note whose cited commit summary holds an @-mention or an e-mail address shows neither as a link on GitHub (render test plus a GitHub markdown API check recorded in the notes)
- [ ] #2 The chosen form is stated in SPEC 6.1 and arz check still accepts the quote (unit test)
<!-- AC:END -->
