---
id: ARZ-6
title: >-
  Render a plain note from templates and reject uncited lines: arz render and
  arz check
status: Done
assignee:
  - '@backend-engineer'
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-10T20:23:00Z'
labels: []
milestone: m-0
dependencies:
  - ARZ-3
priority: high
type: feature
ordinal: 6000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With no model available, one command still produces a note that passes the citation check. The check is the gate for every writer: templates, models and people alike. From both earlier plans: every line cites a task, decision or commit, and a note never says deployed for a change that is only committed or pushed.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 arz render writes a note per configured audience from the facts, with no model (command test)
- [x] #2 arz check rejects a note with a line that cites nothing in the facts, naming the line, and exits non-zero (command test)
- [x] #3 arz check rejects a note that calls a change deployed when its delivery state is not deployed (test)
- [x] #4 check(facts, render(facts)) is accepted for generated facts (property test)
- [x] #5 Rendering the same facts twice gives byte-identical notes (test)
- [x] #6 arz check --format github prints each uncited line as a workflow annotation (::error file=...,line=...::) and keeps the documented exit code (command test)
- [x] #7 Output has colour only on a terminal and none with NO_COLOR or when piped; no command ever prompts (command tests with no TTY)
- [x] #8 arz render writes one note per audience of the component, and a component's audiences override the top-level list (command test)
- [x] #9 Board text (task titles, statuses and final summaries, decision titles) is escaped in notes, so it cannot forge a citation, heading, link or HTML (property test with hostile text)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Core: markdown.rs (escape, quote, tokens, headings, claim words), citable.rs (citable set, texts a line may quote, delivery), check.rs, render.rs (four templates). Binary: notes.rs (render, check), Problem file/line, Outcome::Rejected, colour on a terminal only. Tests: property check(render) over hostile generated facts, unit tests per rule, command tests with snapshots under fixtures/expected/board-notes.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ARZ-1 plan (docs/SPEC.md, docs/research.md, decision-1 proposed): citations are SPEC §6.1: [ARZ-2], [decision-3], or a unique commit prefix of at least seven hex digits; blank lines and headings are exempt. --format github shape and escaping are SPEC §7.2; check rejects with exit 1 (SPEC §7.1). Default note sections follow Keep a Changelog 1.1.0 (Added, Changed, Deprecated, Removed, Fixed, Security), breaking changes and removals first; a diverged range is stated in the first content line, citing the from-commit (SPEC §2.2).

ARZ-1 review follow-up (supersedes the earlier ARZ-1 note where they differ): SPEC §6.1 now defines the citable set (commit items, range.from/to commits, merge_base, tasks, decisions), escaping of repository text in notes, and the deployed claim (word list on every line including headings; a task's delivery is the meet of its commits', docs/algebra.md 'Delivery of a task'). Open for this task (SPEC §10): how a renderer marks quoted repository text so a summary containing 'deployed' is not a claim, keeping check(render) accepted. Property test with hostile text ([deadbeef], leading #, HTML, newlines).

ARZ-1 re-review: a marked quoted span may count as quoted only if it equals the escaped text of an item cited on the same line, so the marking is not a way around the deployed-claim check (SPEC §10).

Decisions taken (SPEC §6.1, §6.2): quoted spans “…” are skipped for claims only when they equal the escaped text of an item the line cites; “ and ” are escaped too; citations are read only when the bracket content is id-shaped; a decision with commit null and a task with no commits back no deployed claim; titles name only the four known audiences.
Evidence (mise run rust:ci exit 0; 157 tests):
AC1 render_writes_the_expected_note_per_audience (snapshots fixtures/expected/board-notes/*.md).
AC2 check_rejects_uncited_lines_unknown_citations_and_unbacked_claims; check::tests::uncited_lines_and_unknown_citations_are_rejected.
AC3 check::tests::deployed_claims_need_deployed_citations and quoted_text_counts_only_for_what_the_line_cites; command test line 5.
AC4 render::tests::every_rendered_note_passes_the_check (3000 cases run once, PROPTEST_CASES=3000) and rendered_notes_pass_the_check.
AC5 render::tests::rendering_twice_gives_the_same_bytes; the command test renders twice against the snapshots.
AC6 check_prints_annotations_for_github.
AC7 no_command_prompts_or_colours_without_a_terminal and the piped check test (closed stdin, no ESC, NO_COLOR); colour only when stderr is a terminal and NO_COLOR unset (output.rs).
AC8 a_components_audiences_override_the_top_level_list.
AC9 render test asserts the board summary's [ARZ-9] is written \[ARZ-9\]; the property test includes forged citations in titles and summaries.

Review 2026-12-11 (architect-review): approve, no blockers. Fixed before merge: SHOULD 1 (partly) claim words are matched after dropping *, ~, backticks and format characters, and unescaped HTML comments and tags are removed first, so de*ploy*ed is a claim and a citation inside <!-- --> cites nothing; synonyms, entities and confusables go to ARZ-24 for the owner. SHOULD 2 a lone CR ends a line. SHOULD 3 an id-shaped citation inside a quoted span still cites. SHOULD 4 task_prefix must start with a letter. SHOULD 5 generators use real commit types and audiences, an escape round-trip property, and a pure NO_COLOR rule with a unit test. SHOULD 6 Delivery::meet with exhaustive laws; SPEC citable set names the commits of migration, contract and consumer items. SHOULD 7 arz check keeps going past an unreadable note. NITs: a non-UTF-8 note is path-access; duplicate commit items meet. Tests: check::tests::hidden_lines_quoted_ids_and_comments_are_checked, markdown html and claim tests, delivery meet laws, env::tests::no_color_turns_colour_off; property tests at 3000 cases pass. mise run rust:ci exit 0 (164 tests).
<!-- SECTION:NOTES:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: @architect
created: 2026-12-05T01:36:00Z

---

Owner requirement 2026-12-05: audiences are chosen per component from engineering, stakeholders (plain language for the people the team delivers to), operations (what to do around a deploy) and integrators (API consumers; a mobile app leaves it out) (SPEC §3.1). Proposed criterion to add (owner to approve): arz render writes one note per audience of the component, and a component's audiences override the top-level list (command test). Open with ARZ-9 (SPEC §10): one note for a release or sprint across several repositories sharing a hub board.

---

author: @architect
created: 2026-12-05T06:17:00Z

---

Owner approved the proposed criterion on 2026-12-05; added as #8.

---
<!-- COMMENTS:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
arz render writes a plain note per audience (engineering, stakeholders, operations, integrators; others get the engineering note) beside the facts, with repository text escaped and quoted; arz check rejects uncited lines, unknown citations and deployed claims the facts do not back, by file and line, exit 1, with GitHub annotations. check(facts, render(facts)) is a property test over hostile generated facts. Reviewed (approve), findings fixed; open for the owner: ARZ-24 (how far the claim check reaches, GitHub mentions, render overwriting notes).
<!-- SECTION:FINAL_SUMMARY:END -->
