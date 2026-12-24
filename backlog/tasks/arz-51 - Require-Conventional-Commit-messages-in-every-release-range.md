---
id: ARZ-51
title: Require Conventional Commit messages in every release range
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-24T05:30:00Z'
updated_date: '2026-12-24T06:34:00Z'
labels:
  - area:facts
dependencies: []
priority: high
type: feature
ordinal: 48000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Owner decision 2026-12-24: commits are a source of truth, so arz must check that their messages are proper. Today a commit that is not Conventional Commits 1.0.0 is kept with type null and asks for a patch under the semver rule, so a breaking change written as 'update stuff' is released as a patch. Proposal (needs the owner's yes on strictness): arz facts, arz version and arz render report each commit in the range whose message is not Conventional Commits as a new problem code, an error by default (exit 1), naming the commit and showing the expected form; a configuration key may lower it to a warning for repositories with older history. A pull-request check (arz lint-commits --from-ref --to-ref) lets CI refuse such commits before they merge.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A range with a commit whose message is not Conventional Commits gets the new problem code naming the commit (command test)
- [ ] #2 CI can check a pull request's commits before merge with one arz command (command test, usage.md example)
- [ ] #3 SPEC 4.2 and usage.md state the rule and how to lower it (doc check)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Owner said on 2026-12-24 to build ARZ-51 and ARZ-52 now (arz will be used in other projects). Decisions: (1) The gate is a new command, arz check-commits --from-ref <base> [--to-ref <head>] [--message <text>]...: every commit in the range except merge commits (more than one parent) and git's own Revert "..." subjects must be a Conventional Commit, else error unconventional-commit (exit 1) naming the commit and showing the form; --message checks a text such as a pull request title, for squash merges. It needs no configuration and writes nothing. (2) A commit already on the main line cannot be reworded (history is never rewritten), so arz facts and arz version report each unconventional commit of the component as a warning, not an error: a release is never blocked forever by an old commit, and the pull-request gate keeps new ones out. This replaces the proposed error-with-a-config-switch, which would block every release after one bad commit. (3) usage.md shows the pull-request job, with the title passed through an environment variable so it cannot inject shell.

Evidence (2026-12-24), tests first:
- AC #1: crates/arz/tests/commits.rs check_commits_rejects_each_unconventional_commit (exit 1, one error naming the commit by 12 hex digits, subject cleaned of an escape sequence, merges and git's Revert pass, nothing written) and facts_warn_about_an_unconventional_commit_and_are_still_written (warning, exit 0); arz-core conventional improper_messages_are_found_and_merges_are_left_out and git_output counts_the_parents_of_a_commit. The single fixture's facts tests now expect its warning.
- AC #2: a_message_is_checked_on_its_own (--message for a pull request title; neither flag is exit 2); usage.md has the pull-request job, with the title passed through an environment variable.
- AC #3: SPEC 5 (command row and paragraph), 7.1 (exit table and code list); usage.md section and problem table.
- mise run test exit 0 (322 tests); mise run lint exit 0; mise run rust:ci exit 0.
<!-- SECTION:NOTES:END -->
