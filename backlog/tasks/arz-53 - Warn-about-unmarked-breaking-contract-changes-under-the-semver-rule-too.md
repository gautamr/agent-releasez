---
id: ARZ-53
title: Warn about unmarked breaking contract changes under the semver rule too
status: Done
assignee:
  - '@claude'
created_date: '2026-12-24T15:44:00Z'
updated_date: '2026-12-24T17:48:00Z'
labels:
  - area:contract
dependencies:
  - ARZ-52
priority: high
type: feature
ordinal: 50000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Owner decision 2026-12-24 (option A of the plan): commits stay the only source of the version under version_rule = semver, but when a semver component lists openapi files, arz version also reads the contract with the pinned oasdiff, only to compare it with the commits: a breaking contract change whose commits carry no breaking marker is an unmarked-breaking-change warning, as under the contract rule, and openapi-missing warns the same way. The version is unchanged. A semver component without openapi files keeps today's behaviour and needs no oasdiff. Found in the ARZ-52 architect review. Out of scope: refusing the release (option B).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Under the semver rule, a range where an unmarked commit breaks a configured spec prints the version from the commits and an unmarked-breaking-change warning (command test)
- [x] #2 A semver component without openapi files runs arz version without oasdiff on the PATH, as today (command test)
- [x] #3 SPEC §2.4 and docs/usage.md say what the semver rule reads and warns about
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built tests-first (2026-12-24): crates/arz/src/version.rs keeps the component's openapi files under both rules; Release::next under semver still reads only the commits. Tests in crates/arz/tests/version.rs: the_semver_rule_warns_about_an_unmarked_breaking_contract_change (AC #1: 1.0.1 from the refactor commit, with the unmarked-breaking-change warning) and a_semver_component_without_openapi_files_needs_no_oasdiff (AC #2: PATH with git and git-cliff only, prints 0.8.0). AC #3: SPEC §2.4 paragraph after the rule table, usage.md version section and problem table. mise run test exit 0 (330 tests), mise run lint exit 0, mise run rust:ci exit 0.

Architect review (no blocker) acted on: the contract is read before the bump, so under semver with openapi a missing oasdiff or a spec that does not load stops arz version (exit 3) before no-release, as it stops arz facts; kept as an error (consistent with facts, and the pull-request gate keeps broken specs off main), documented in SPEC §2.4 and usage, with the command test under_semver_a_contract_that_cannot_be_read_stops_the_run. SPEC's oasdiff sentence and usage's exit-3 row updated. mise run test exit 0 (331 tests), lint exit 0, rust:ci exit 0.

Landed on main through PR #21 (2026-12-24, merge 8dbe146) after all six required checks passed; the macOS job was cancelled once without running a step (no runner) and passed on a rerun.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Under the semver rule a component that lists openapi files now has its contract compared with the commits: unmarked-breaking-change and openapi-missing are warnings, the version still comes from the commits. A missing oasdiff or a spec that does not load stops arz version (exit 3), as for arz facts. Components without openapi files need no oasdiff. Checks: mise run test, lint, rust:ci exit 0.
<!-- SECTION:FINAL_SUMMARY:END -->
