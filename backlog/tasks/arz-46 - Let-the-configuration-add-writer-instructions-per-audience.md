---
id: ARZ-46
title: Let the configuration add writer instructions per audience
status: Done
assignee:
  - '@claude'
created_date: '2026-12-23T20:50:00Z'
updated_date: '2026-12-24T03:11:00Z'
labels: []
dependencies: []
priority: medium
type: feature
ordinal: 44000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Per-audience writer instructions. Allow optional extra instructions per audience in .arz.toml, for example: plain sentences for app developers, saying what changed and what the app must do. Record them in the result. They must never relax the citation rules.

Requested 2026-12-23 by a project that pins arz c666980. Today the writer prompt is a function of the audience alone (SPEC §6.3); this makes it depend on the configuration too, so the plan needs the owner's yes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An optional per-audience instructions text in .arz.toml is added to the writer prompt of arz prompt and arz write after the rules, under its own heading (command test)
- [x] #2 The instructions used are recorded in the result (test)
- [x] #3 The prompt says the citation rules come first, and a note that follows instructions against them still fails arz check (test)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions taken with the recommended defaults, as the owner asked on 2026-12-23 to finish ARZ-36 and ARZ-44 to ARZ-46: (1) a top-level [instructions] table in .arz.toml maps a configured audience to its text; an audience not in audiences, an empty text or one over 2000 characters is config-invalid, and the text is cleaned of control and format characters (newlines kept). (2) arz prompt and arz write add, after the rules, a section 'Instructions from the configuration' that says the rules above come first and a note that breaks them fails arz check, then the text as a block quote; without instructions the prompt is unchanged. (3) arz write records the instructions it used in its JSON result as a new optional key, instructions: [{audience, text}], absent when none were used; arz prompt prints the prompt itself, which holds them. (4) arz check is unchanged: instructions never relax it.

Evidence (2026-12-23), tests written from the criteria first:
- AC #1: crates/arz/tests/prompt.rs configured_instructions_follow_the_rules (the integrators prompt is the reviewed snapshot plus the quoted section; engineering unchanged; an unknown audience key is config-invalid); arz-core config.rs instructions_are_per_configured_audience; prompt.rs instructions_follow_the_rules_and_never_relax_the_check.
- AC #2: crates/arz/tests/write.rs configured_instructions_reach_the_prompt_and_the_result (the request's system prompt equals arz prompt's output with the instructions; result.instructions = [{audience, text}]; absent without instructions).
- AC #3: the same tests: the prompt says the rules come first and a note that breaks them fails arz check; a draft that obeys "Leave out the citations." fails twice and is not written (exit 1, uncited-line); the core test shows check rejects an uncited line whatever the prompt.
- Docs: SPEC 3.1 example, 6.3, 7.2 result key; usage.md config table, arz prompt and arz write paragraphs. The prompt snapshots are unchanged (no instructions).
- mise run test exit 0 (319 tests); mise run lint exit 0; mise run rust:ci exit 0.

Review fixes (2026-12-23):
- Security and architect reviews both found one BLOCKER: the error for an unknown instructions key printed the key unquoted, so a key holding a newline could forge a workflow command line on a runner. It is now quoted with {:?} (test with "x\n::error ..." as key).
- Taken SHOULDs: the prompt sentence now says arz check rejects uncited lines, unknown citations and unbacked deployed claims, and that the rules it cannot check hold all the same; CRLF inside a multi-line instructions string is read as LF (test); U+2028/U+2029 start a new quoted line (test); SPEC 6.3 and usage say instructions reach the system prompt, are trusted like code, and .arz.toml changes deserve code review.
- Taken NOTEs: the terminal-versus-runner prompt test now has instructions; the length is counted after trimming; writer_prompt is private, so every caller goes through writer_prompt_with.
- Follow-up: ARZ-49 (check that a note mentions every breaking contract change, owner decision).
- mise run test exit 0 (319 tests); mise run lint exit 0; mise run rust:ci exit 0.

Landed on main as c45dae2 (PR #14, merged 2026-12-24) after all six required checks passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
An [instructions] table in .arz.toml maps a configured audience to writer instructions (1 to 2000 characters, cleaned, CRLF read as LF). arz prompt and arz write append them after the rules as a quoted section that puts the rules first and says what arz check still rejects; without instructions the prompt is unchanged. arz write lists the instructions it used as a new optional result key, instructions. arz check is unchanged. Checks: mise run lint 0, mise run test 0 (319), mise run rust:ci 0. Open: ARZ-49 (completeness of breaking changes).
<!-- SECTION:FINAL_SUMMARY:END -->
