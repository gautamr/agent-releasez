---
id: ARZ-35
title: 'Clean problem messages before printing: a TOML error quotes the file'
status: To Do
assignee: []
created_date: '2026-12-22T19:54:00Z'
labels:
  - discovered
  - severity:S3
milestone: m-0
dependencies: []
priority: low
type: bug
ordinal: 34000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the ARZ-8 security review (22 Dec); it predates ARZ-8. A configuration that fails to parse is reported with the toml crate's message, which quotes the offending line of .arz.toml. That line comes from the repository being read, which is untrusted, so a raw ESC byte in it could reach a terminal on standard error. Not reproduced yet. Out of scope: messages built only from arz's own text.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A .arz.toml with an ESC byte on the failing line gives a config-invalid message with no control character (command test)
- [ ] #2 Every problem message passes through the same cleaning as facts text, or the SPEC says which messages may carry repository text and how they are cleaned (test)
<!-- AC:END -->
