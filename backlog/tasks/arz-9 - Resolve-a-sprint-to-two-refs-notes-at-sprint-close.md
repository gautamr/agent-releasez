---
id: ARZ-9
title: 'Resolve a sprint to two refs: notes at sprint close'
status: Done
assignee:
  - '@backend-engineer'
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-10T20:39:00Z'
labels: []
milestone: m-0
dependencies:
  - ARZ-4
priority: low
type: feature
ordinal: 9000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From TASK-162: the owner runs two-week sprints on a Backlog.md board and wants notes at each sprint close. A sprint resolves to two refs (for example the deploy tags or commits at its start and end), never to a date window; the sprint:N label is extra information only.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A commit made before midnight and deployed after lands in exactly one sprint's note (test)
- [x] #2 arz facts --sprint <n> and --release <tag> resolve their ranges from tags and record source sprint or release (fixture tests)
- [x] #3 The release ranges of a sprint follow one another and their commits equal the sprint range's (property test)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
arz-io: Git::nearest_tag (describe --tags --abbrev=0 --match), Git::tags_matching, range::previous_release (shallow-aware). Binary: --release and --sprint flags (clap conflicts), range_ends recording source release or sprint, actionable errors. Fixture sprints.sh with commits just before midnight released after; command tests; property test over generated histories with side merges (crates/arz-io/tests/release_law.rs).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ARZ-1 plan (docs/SPEC.md, docs/research.md, decision-1 proposed): a sprint resolves to two refs recorded with source = sprint in range.from and range.to (SPEC §4.2); dates are never an input in schema version 1 (SPEC §2.1).

Evidence (mise run rust:ci exit 0, 168 tests):
AC1 every_commit_lands_in_exactly_one_sprint: the commit at 23:59 released at 00:01 appears in exactly one sprint; the sprints' commits count equals sprint/app/1..sprint/app/3.
AC2 release_and_sprint_ranges_come_from_tags (source release, sprint, and ref for an explicit --from-ref); release_and_sprint_mistakes_say_what_to_do.
AC3 release_law::the_releases_of_a_sprint_add_up_to_the_sprint (24 generated histories with side-branch merges: each release starts at the one before, releases are disjoint, their union is the sprint).
Decisions: --from-ref with --release/--sprint replaces the previous end (source ref); sprint 0 needs --from-ref; a tag not matching the glob is flag-invalid; a release and a sprint over the same commits share the facts path (SPEC §2.3).

Review 2026-12-11 (architect-review): no blocker. Fixed: (1) the fixture now has a commit made at 23:59 before the sprint 2 close was tagged (23:59:30) and released after it; the test asserts it is in sprint 3 and not sprint 2, which a date window would get wrong. (2, 3) SPEC corrected: refs and source differ when a release and a sprint share a path, and a release range is always linear with the hotfix-merge limit stated; both go to the owner as ARZ-25. (4) the release glob is matched in the core (tag_glob.rs, wildmatch without the path flag) before git runs, so a wrong tag is exit 2 even in a shallow clone; release_globs_match_as_git_does compares it with git tag --list. (5) release_and_sprint_in_shallow_and_tagless_clones covers exit 3 (shallow-history, tags-missing). (6) git tag --list is no longer used. (7) messages mention git fetch --tags and git tag -a ... -m. (8) a root release resolves its parent before describe. (11) stale SPEC open question removed, algebra links release_law.rs. (12) the remaining clap conflicts are tested. mise run rust:ci exit 0 (172 tests).
<!-- SECTION:NOTES:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: @architect
created: 2026-12-05T01:36:00Z

---

decision-3 (owner, 2026-12-05) settles the ranges (SPEC §2.3): --release <tag> runs from the nearest earlier tag matching the component's tags glob to <tag>; --sprint <n> runs from sprint/<component>/<n-1> to sprint/<component>/<n>, each on the commit of the sprint's last release; board sprint:N labels are information only. In the first version (decision-2). Proposed criteria (owner to approve): replace #1 with 'arz facts --sprint <n> and --release <tag> resolve their ranges from tags and record source sprint or release (fixture tests)'; add 'the release ranges of a sprint follow one another and their commits equal the sprint range's (property test)'; move #3 (the scheduled workflow through the Action) to a new task after ARZ-14, since the Action comes after the first version's check-in.

---

author: @architect
created: 2026-12-05T06:17:00Z

---

Owner approved the proposed criteria on 2026-12-05: old #1 replaced by #2, #3 added, and the scheduled workflow criterion moved to ARZ-17 (after ARZ-14).

---
<!-- COMMENTS:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
arz facts --release <tag> runs from the nearest earlier release matching the component's tags glob, --sprint <n> from sprint/<c>/<n-1> to sprint/<c>/<n>; both record source release or sprint, and --from-ref replaces the previous end for a first release or sprint. Dates never decide a range: a commit made before midnight and released after lands in one sprint (fixture test), and the releases of a sprint add up to the sprint (property test on generated histories). Reviewed; findings fixed; ARZ-25 holds two owner questions (hotfix releases merged back, shared facts path).
<!-- SECTION:FINAL_SUMMARY:END -->
