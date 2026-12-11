---
id: ARZ-26
title: 'Note unreleased changes at any time: arz facts --since-release'
status: Done
assignee:
  - '@backend-engineer'
created_date: '2026-12-11T03:10:00Z'
updated_date: '2026-12-11T03:22:00Z'
labels: []
milestone: m-0
dependencies: []
priority: high
type: feature
ordinal: 25000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Owner requirement 2026-12-11: an incremental release note any time, not only at a release or sprint close. --since-release runs from the component's latest release tag in the to-ref's history (default HEAD) to the to-ref, stateless and deterministic like every other range, so a note of unreleased work can be written at any moment and the next release note covers the same commits. Notes that continue from the previous note (note tags) are out of scope.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 arz facts --since-release writes the facts from the latest release tag matching the component's tags glob to HEAD, recording from with source release (fixture test)
- [x] #2 --since-release --to-ref <ref> ends at that ref; with the to-ref itself a release the range is empty (fixture test)
- [x] #3 Without a tags glob or with no release in the history it is a usage error that says what to pass; in a shallow clone it is shallow-history (command tests)
- [x] #4 The unreleased range and the next release range hold the same commits (fixture test)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
arz-io range::latest_release (describe from the to-ref, shallow-aware); binary flag --since-release (conflicts with --from-ref, --release, --sprint; --to-ref defaults to HEAD) and fn since_release; SPEC §2.1 and §2.3; command tests on the sprints fixture.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Evidence (mise run rust:ci exit 0, 174 tests):
AC1, AC2, AC4 since_release_gives_the_unreleased_changes_at_any_time: on a release HEAD the range is empty from app-v1.3.0; after two commits it holds both; tagging app-v1.4.0, --release app-v1.4.0 holds the same commits; --to-ref side runs from app-v1.2.0.
AC3 since_release_mistakes_say_what_to_do: --from-ref conflict (2), shallow clone (3, shallow-history), no release in history (2, says to fetch tags or give both refs), no tags glob (2, flag-invalid).

Review 2026-12-11 (architect-review): no blocker. Fixed: SHOULD 1 and 2, both lookups now use git describe --first-parent, so the previous release of a tag is by definition the latest release of its first parent and a hotfix release merged back is never the main line's latest (a_merged_hotfix_release_does_not_split_the_next_release). SHOULD 3 a tagless clone is tags-missing (3). SHOULD 4 a shallow clone cut after the release is tested (since_release_in_shallow_and_tagless_clones). NIT 1 tests for a release to-ref and an unresolvable to-ref; NIT 2 stale comments and SPEC §2.1; NIT 3 message; NIT 4 the latest release is described from the resolved to-commit, which is also the range end. mise run rust:ci exit 0 (176 tests).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
arz facts --since-release [--to-ref <ref>] writes the facts of the changes not released yet, at any time: from the component's latest release on the main line (first parents) to HEAD or the to-ref. Stateless: the next release note holds the same commits as the unreleased note at that commit, also with merged hotfix branches (test). Reviewed; findings fixed. The hotfix double-listing limit stays with ARZ-25.
<!-- SECTION:FINAL_SUMMARY:END -->
