---
id: ARZ-52
title: Require the configured OpenAPI files to be committed and valid at the to-ref
status: Done
assignee:
  - '@claude'
created_date: '2026-12-24T05:30:00Z'
updated_date: '2026-12-24T15:44:00Z'
labels:
  - area:contract
dependencies:
  - ARZ-50
priority: high
type: feature
ordinal: 49000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Owner decision 2026-12-24: committed OpenAPI files are the source of truth for contract changes, so arz must check they are there and proper. Today a configured openapi file missing at both ends only makes the contract kind unavailable (no-openapi-file) and arz version's contract rule finds nothing to release; a file oasdiff cannot load is already tool-failed (exit 3). Proposal (needs the owner's yes): a configured openapi file missing at the to-ref is an error naming the file, unless the range removed it on purpose (spec-removed stays); the file must load as OpenAPI 3.x at the to-ref; and a commit in the range that changes a configured OpenAPI file without a feat, fix or breaking marker gets a warning, so commit messages and the contract agree.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A configured openapi file missing at the to-ref is reported with a problem naming the file (command test)
- [x] #2 An OpenAPI file that does not load at the to-ref fails the run naming the file (command test)
- [x] #3 A breaking contract change in a range whose commits carry no breaking marker is reported (command test)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Owner said on 2026-12-24 to build ARZ-51 and ARZ-52 now. Decisions, following ARZ-51 (errors where they can still be fixed, a pull request; warnings in history): (1) A configured openapi file at neither end of a range is reported as openapi-missing: a warning in arz facts and arz version, since an older range can predate a spec listed later (ARZ-28), and an error in arz check-commits, which reads the configuration when there is one. (2) A file at the to-ref is loaded by oasdiff even when it is new in the range (spec-added), so a broken spec fails the run (tool-failed, exit 3) naming the file. (3) A breaking contract change none of whose commits is marked breaking is unmarked-breaking-change: a warning in arz facts and arz version, an error in arz check-commits.

Built tests-first (2026-12-24):
- AC #1: crates/arz/tests/contract.rs check_commits_refuses_a_configured_spec_that_is_not_committed (error[openapi-missing], exit 2, naming api/nowhere.yaml) and no_configured_spec_at_either_end_is_no_openapi_file (two openapi-missing warnings from arz facts); the fixture's facts test now expects the warning for api/partner.yaml, which arrives only in v1.2.0.
- AC #2: a_new_spec_that_does_not_load_fails_the_run: v1.2.0..broken-1, where api/openapi.yaml comes back broken, exits 3 naming the file and broken-1, in arz facts and arz check-commits; before, it was a silent spec-added.
- AC #3: a_breaking_change_needs_a_commit_marked_breaking: v1.1.0..v1.2.0 removes api/openapi.yaml in an unmarked chore commit: warning in arz facts, error (exit 1) in arz check-commits; v1.0.0..v1.1.0, whose breaking change is marked with !, passes. version.rs: arz version warns for case/api-1x-warn and case/api-spec-removed and still prints 2.0.0 and 3.0.0. Core unit test unmarked_finds_breaking_items_whose_commits_are_not_marked.
- Docs: SPEC 4.1, 5 (check-commits), 7.1 codes and exit rows; usage contract section, pull-request job, problem table, warnings list, oasdiff requirement (now when a file is at the to-end).
- mise run test exit 0 (327 tests); mise run lint exit 0; mise run rust:ci exit 0.

Review fixes (2026-12-24), no blocker from either review:
- Security SHOULD: check-commits read only the pull request's .arz.toml. Now the files and components of the configuration at the from-commit are checked too (test: dropping api/openapi.yaml from the working-tree config still reports spec-removed unmarked).
- Security SHOULD / architect SHOULD: the title. When the range holds a breaking item or a marked commit, each --message must be marked breaking; a breaking --message marks the squash commit and so every change (tests).
- Architect SHOULD: openapi-missing in check-commits is an error only for a file never committed reachable from the to-ref (git rev-list -1); a spec removed earlier is a warning (test on a branch after v1.2.0).
- Architect SHOULD: arz facts takes marked commits from the commits each item cites, not the component-filtered list.
- Architect SHOULD: a missing oasdiff joins the other problems in check-commits, so a usage error still decides exit 2 (test).
- Architect SHOULD: arz version under the semver rule reads no contract, so it does not give these warnings; documented in usage rather than changed (would make oasdiff required for semver users). Follow-up candidate.
- NOTEs: items citing no commit are unmarked when no commit of the range is marked (unit test); per-file attribution documented in SPEC 4.1; component name escaped; oasdiff's stderr put on one line; external-ref refusal tested for a spec new in the range; SPEC 7.1 row 2 lists openapi-missing; the PR job says to install oasdiff.
- Owner note: decisions (1) and (3) differ from the description's proposal: missing files warn in facts and version, and the proposed warning for a commit touching an OpenAPI file without feat or fix was not built (unmarked-breaking-change covers the breaking case).
- mise run test exit 0 (328 tests); mise run lint exit 0; mise run rust:ci exit 0.

Landed on main through PR #19 (merged 2026-12-24 as e2cbecf and 78f2df3 after all six required checks passed); the owner asked to move it to Done.

Correction: on main the two commits are 6ca4f4e and 78f2df3 (the merge rebased the first one).

Owner confirmed decisions (1) and (3) on 2026-12-24: missing files warn in arz facts and arz version, and no separate warning for a commit touching an OpenAPI file without feat or fix.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
arz now checks that committed OpenAPI files are there, load, and agree with the commit messages. openapi-missing: a configured file at neither end (warning in facts and version; error in check-commits for a file never committed). A spec new in the range is loaded at the to-ref, so a broken one fails with tool-failed. unmarked-breaking-change: a breaking contract item whose commits carry no breaking marker (warning in facts and version under the contract rule; error in check-commits, which also needs a breaking title then). check-commits reads the base's configuration too. Checks: mise run test (328), lint, rust:ci exit 0. Open: semver-rule version gives no contract warnings; the owner to confirm decisions (1) and (3).
<!-- SECTION:FINAL_SUMMARY:END -->
