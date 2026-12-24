---
id: ARZ-44
title: Add the commit body to commit items in the facts
status: Done
assignee:
  - '@claude'
created_date: '2026-12-23T20:50:00Z'
updated_date: '2026-12-24T02:15:00Z'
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
- [x] #1 Commit items have an optional body field (the message after the subject, cleaned like the summary; null when empty), documented in SPEC §4.2 and the schema (schema and command tests)
- [x] #2 The same refs still give byte-identical facts on a terminal and a runner (snapshot test)
- [x] #3 A body is data: text in it that looks like a citation or a heading cannot make a note line pass arz check (unit test)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions taken with the recommended defaults, as the owner asked on 2026-12-23 to finish ARZ-36 and ARZ-44 to ARZ-46: (1) body is a new optional field within schema_version 1, as SPEC 4.2's versioning rule allows; it is always written, null when empty, and a facts file without it still reads. (2) body is the message after the subject line, with leading and trailing blank lines dropped, each line's trailing spaces dropped, and the trailing footer paragraph (Conventional Commits footers and git trailers such as Co-Authored-By or Signed-off-by, and a BREAKING CHANGE footer, which has its own field) left out, so no e-mail address from a trailer enters the facts; cleaned like the summary, newlines kept. (3) body is quotable like the other commit fields, so a writer may quote it exactly, escaped. (4) Templates do not show the body; render output is unchanged.

Evidence (2026-12-23):
- Tests first: conventional.rs the_body_is_the_text_between_subject_and_footers and identity_trailers_go_and_prose_stays; facts.rs a_commit_body_is_cleaned_and_keeps_its_lines and a_facts_file_without_commit_bodies_still_reads; check.rs a_commit_body_cannot_make_a_line_pass.
- AC1: body in CommitItem, SPEC 4.2 commits row, schema snapshot fixtures/expected/schema-v1.json (body: string or null, default null, not required); mise run test exit 0 (307 tests).
- AC2: the facts snapshot tests (single, monorepo, board, hub, contract, deploys) pass with body in every commit item, including a real body in the single fixture; CI runs them on ubuntu and macOS runners.
- AC3: a quoted body's citation-shaped text and heading marks are escaped and cite nothing; copied unescaped, its citations are checked (unit test).
- mise run lint exit 0; mise run rust:ci exit 0 (no new dependency).
- Reviews: architect (no blocker; two SHOULDs) and security (no blocker; trailer e-mails) both fixed: identity trailers and cherry-pick lines are removed wherever they stand, and a last paragraph is dropped only when it is real trailers, so indented code and prose such as "Why: ..." stay. Decision (2) is refined accordingly in SPEC 4.2.
- Not done here: a size cap on bodies (cost bounds are ARZ-42); @-mentions in quoted text are ARZ-47; URLs in a quoted body are escaped by ARZ-36, which merges first.

Landed on main as 79922b3 (PR #12, merged 2026-12-24) after all six required checks passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Commit items carry body: the message after the subject line, cleaned like the summary with newlines kept, without identity trailers, cherry-pick lines or a last paragraph of trailers, or null. A new optional field within schema version 1; older facts still read. Quotable like the other commit fields; templates unchanged. Checks: mise run lint 0, mise run test 0 (307), mise run rust:ci 0. Open: ARZ-42 (cost bounds, now including bodies), ARZ-47 (mentions in quotes).
<!-- SECTION:FINAL_SUMMARY:END -->
