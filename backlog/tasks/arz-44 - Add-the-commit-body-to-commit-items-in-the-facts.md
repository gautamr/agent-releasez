---
id: ARZ-44
title: Add the commit body to commit items in the facts
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-23T20:50:00Z'
updated_date: '2026-12-23T21:16:00Z'
labels: []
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions taken with the recommended defaults, as the owner asked on 2026-12-23 to finish ARZ-36 and ARZ-44 to ARZ-46: (1) body is a new optional field within schema_version 1, as SPEC 4.2's versioning rule allows; it is always written, null when empty, and a facts file without it still reads. (2) body is the message after the subject line, with leading and trailing blank lines dropped, each line's trailing spaces dropped, and the trailing footer paragraph (Conventional Commits footers and git trailers such as Co-Authored-By or Signed-off-by, and a BREAKING CHANGE footer, which has its own field) left out, so no e-mail address from a trailer enters the facts; cleaned like the summary, newlines kept. (3) body is quotable like the other commit fields, so a writer may quote it exactly, escaped. (4) Templates do not show the body; render output is unchanged.
<!-- SECTION:NOTES:END -->
