---
id: ARZ-29
title: >-
  arz version: the next release version of a component, from its contract
  changes and commits since its last release tag
status: Done
assignee:
  - '@backend-engineer'
created_date: '2026-12-22T15:42:00Z'
updated_date: '2026-12-22T19:40:00Z'
labels: []
dependencies:
  - ARZ-5
  - ARZ-28
priority: high
type: feature
ordinal: 28000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Today a repository picks its release version by hand. arz already knows a component's last release (its tags glob) and, with ARZ-5 and ARZ-28, which contract changes are breaking. arz version prints the next version so CI can tag the merge commit without a person choosing the number. Two rules, per component: semver (Conventional Commits: a breaking change moves the major, feat the minor, anything else the patch; in 0.x a breaking change moves the minor) and contract (contract changes decide: breaking or may-break moves the minor while 0.x and the major from 1.0; a compatible contract change moves the patch; commits without a contract change release nothing). Typical first use: an API whose OpenAPI is exported from code, released with tags contract-v<version>, rule contract. It never creates or pushes a tag (ARZ-7 or the workflow does).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 arz version --component <c> prints the next version, computed from the component's newest release tag (its tags glob) to HEAD or --to-ref (command test)
- [x] #2 Rule contract: breaking or may-break moves the minor in 0.x and the major from 1.0; only compatible changes move the patch; no contract change prints nothing and exits with a distinct no-release code (fixtures for each case)
- [x] #3 Rule semver: Conventional Commits decide (breaking, feat, other), with the 0.x shift; set per component in .arz.toml, default semver (fixtures)
- [x] #4 No previous release tag: the configured initial version is printed, default 0.1.0 (fixture)
- [x] #5 --result <file> writes JSON with the version, the from tag and commit, the rule, and the cited changes that decided the bump; --format github prints it as a notice (command test)
- [x] #6 Same refs and configuration give the same output everywhere; it never creates, moves or pushes a tag (test, code review)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Approved by the owner 2026-12-22 ("start new work", answering the plan with four decisions):
(1) nothing to release prints nothing and exits 1 (rejected, the lowest outcome, so any error wins); SPEC §7.1 gains the example, no new code.
(2) a clone with no tags at all exits 3 tags-missing; --first-release accepts the initial version; a complete clone with tags but none matching the glob prints the initial version with a warning.
(3) the version is the tag minus the glob's literal prefix, plain MAJOR.MINOR.PATCH; a latest tag that does not parse is a usage error naming it.
(4) per component: version_rule = "semver" | "contract" (default semver), initial_version (default 0.1.0); contract needs openapi.
Range as --since-release (latest release on the first-parent history of the to-ref); facts gathered in memory, none written. Tests first: arz-core version module (parse, bump per rule, 0.x shift, Bump join-semilattice law, algebra.md row); fixture version.sh; command tests per AC. Code: arz-core version.rs, config keys, RunResult version; arz facts::run split into gather and write, new version command; SPEC, usage.md.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built test first by @backend-engineer from a brief; the lead reviewed the diff, brought it into the checkout and ran every check.
Lead change: --first-release lifts only tags-missing, never shallow-history (test a_clone_without_tags_or_history_needs_first_release turned red first).
Reviews (fresh context, 22 Dec): security-reviewer and architect-review, no blockers. Fixed, test first:
- release tags matching the glob but off the main line are never a first release: ref-not-found, exit 2, naming them, with or without --first-release (a_release_tag_off_the_main_line_is_not_a_first_release);
- a next tag that already exists is refused: tag-exists, exit 4 (new Outcome::Refused), nothing printed (a_next_tag_that_exists_is_refused); the fixture's release tags were renumbered so no release equals its case's computed version;
- a grafts file is refused before a release is looked for (a_grafts_file_is_refused_before_a_release_is_looked_for);
- the tags glob prefix must start a valid tag name (ASCII letters, digits, - _ . /; no leading - . /; no .. // /.), unit test the_tags_glob_must_be_a_literal_prefix_and_one_star;
- under the contract rule, no OpenAPI file at either end says so in the no-release message;
- the version is printed only on exit 0; doc examples use 1.4.1 and patch, which the contract rule can produce; SPEC 2.1 lists --first-release; usage notes tags for arz version and ! after any type.
Evidence: mise run rust:ci exit 0 (arz-core 148 unit tests, version 15, facts 49, contract 16, notes 7, laws, doc tests; deny ok; audit clean); mise run workflows:lint no findings.
AC #1: the_contract_rule_moves_the_version_by_the_impact_of_the_contract_changes, the_to_ref_is_head_unless_given. AC #2: the contract test (0.x breaking, 0.x compatible, 1.x WARN, 1.x compatible, spec-removed) and a_contract_with_no_change_releases_nothing (exit 1, empty stdout). AC #3: the_semver_rule_moves_the_version_by_the_commit_types (default rule, 0.x shift). AC #4: without_a_release_tag_the_initial_version_is_printed_with_a_warning, a_clone_without_tags_or_history_needs_first_release. AC #5: the_result_file_carries_the_version_and_the_contract_changes_that_decided_it, the_result_file_carries_the_commits_that_decided_a_semver_version, the_github_format_prints_the_release_as_a_notice. AC #6: the_output_is_the_same_every_time_and_no_tag_is_touched (two time zones and locales; refs and status unchanged; no facts file).

22 Dec: the owner merged PR #3 (rebase, d3a6223) after all six checks passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
arz version prints the next release version of a component: from the latest release tag on the first-parent history of the to-ref (as --since-release), by version_rule semver (Conventional Commits) or contract (contract change impact), with the 0.x shift; nothing to release exits 1 (no-release); no release tag gives initial_version (warning first-release), a tagless clone needs --first-release, a shallow clone stays shallow-history, tags off the main line are ref-not-found, an existing next tag is tag-exists (exit 4). --result/--format json carry a version object with the cited changes; --format github prints a notice. Facts gathered in memory (facts::run split into Setup, gather, write); no file written, no tag touched. Checks: mise run rust:ci exit 0, workflows:lint clean, architect and security reviews without blockers, findings fixed. Left: the follow-up task for three small edge cases; the PR waits for PR #1 to merge.
<!-- SECTION:FINAL_SUMMARY:END -->
