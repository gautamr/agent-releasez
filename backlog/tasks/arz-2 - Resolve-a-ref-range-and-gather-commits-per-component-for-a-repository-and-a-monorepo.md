---
id: ARZ-2
title: >-
  Resolve a ref range and gather commits per component, for a repository and a
  monorepo
status: To Do
assignee: []
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-04T17:24:00Z'
labels: []
milestone: m-0
dependencies:
  - ARZ-1
priority: high
type: feature
ordinal: 2000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The core of arz: from --from-ref and --to-ref, the commits in the range for one component (a repository plus an optional path prefix), grouped by Conventional Commit type through git-cliff. A single repository is a monorepo with one component and an empty prefix. Range resolution and grouping are pure functions in arz-core; git and git-cliff are reached only through arz-io capabilities.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A fixture repository with one component and a fixture monorepo with two (one with a path prefix) both produce the commits of a ref range (command test on fixtures/)
- [ ] #2 Two runs on the same refs give byte-identical output (test)
- [ ] #3 Property test on generated commit graphs: for a ancestor of b ancestor of c, the commits of a..c equal the disjoint union of a..b and b..c (docs/algebra.md, facts over ref ranges)
- [ ] #4 A range whose from-ref is not an ancestor of its to-ref is reported as such, never silently resolved (test)
- [ ] #5 Filtering by path prefix distributes over the merge and the empty prefix changes nothing (property test)
- [ ] #6 docs/algebra.md moves the range and component laws to the tested table
- [ ] #7 On a shallow or tagless clone that lacks the history the range needs, arz fails with an exit code for the surroundings and names the fix (fetch-depth: 0 or fetching tags); it never reports a shorter range (fixture test with a shallow clone)
- [ ] #8 Resolution works on a detached HEAD, as a runner checks out (fixture test)
- [ ] #9 Commits come out identical with TZ and LC_ALL set differently and with the git config a runner has (test)
<!-- AC:END -->
