---
id: ARZ-44
title: Add the commit body to commit items in the facts
status: To Do
assignee: []
created_date: '2026-12-23T20:50:00Z'
labels:
  - needs:owner-approval
dependencies: []
priority: high
type: feature
ordinal: 42000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Commit body. Commit items carry only the subject line (summary). Add an optional body field to commit items in the facts file, so a writer, model or person, can explain a change with its reasons.

Requested 2026-12-23 by a project that pins arz c666980 and drafts notes with arz write --engine api: its model drafts only repeated commit subjects, because arz gives the model too little input. A new facts field changes the schema (SPEC §4.2, schema version), so the plan needs the owner's yes. The body is repository text: untrusted, cleaned and escaped like the summary.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Commit items have an optional body field (the message after the subject, cleaned like the summary; null when empty), documented in SPEC §4.2 and the schema (schema and command tests)
- [ ] #2 The same refs still give byte-identical facts on a terminal and a runner (snapshot test)
- [ ] #3 A body is data: text in it that looks like a citation or a heading cannot make a note line pass arz check (unit test)
<!-- AC:END -->
