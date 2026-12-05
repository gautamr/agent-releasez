---
id: ARZ-2
title: >-
  Resolve a ref range and gather commits per component, for a repository and a
  monorepo
status: To Do
assignee: []
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-05T00:57:00Z'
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
- [ ] #10 No .arz.toml gives one component named default with an empty prefix, and an unknown key in .arz.toml is a usage error (exit 2) that names the key (command tests, SPEC §3.1)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ARZ-1 plan (docs/SPEC.md, docs/research.md, decision-1 proposed): SPEC §2.2 defines range shapes: a non-ancestor from-ref is recorded as range.shape = diverged with merge_base and dropped (AC #4), and shallow history exits 3 with shallow-history and the fix (AC #7). Commits come from the pinned git-cliff binary run by arz-io as 'git-cliff <from>..<to> --context --offline --no-exec --include-path <prefix>' (decision-1); release-level fields of the context (version, timestamp) are ignored. git and git-cliff run with an argument array and LC_ALL=C, TZ=UTC, no user or system git config (SPEC §6 rule 9; AC #9). Commits belong to a component by the files they change under its prefix; non-conventional and merge commits are kept with type null (SPEC §4.2). This task also reads .arz.toml (SPEC §3.1): no file gives the component 'default'; unknown keys are a usage error (exit 2). Added AC #10 for that.

ARZ-1 review follow-up (supersedes the earlier ARZ-1 note where they differ): the commit set comes from git (rev-list over the range; a commit belongs to a component when its diff against its first parent changes a file under the prefix), never from git-cliff. git-cliff only classifies: run 'git-cliff <from>..<to> --context --offline --no-exec --config <file>' (no --include-path) in a cleared environment, with the .arz.toml cliff file or an embedded default with every filter off, and join by id; a skipped commit keeps type and group null (SPEC §3.1, §4.1, research.md#git-cliff). Test with a non-conventional commit, a chore(deps) commit, a user-level cliff.toml and a GIT_CLIFF_ variable. Range shapes are linear, rollback, diverged; merge_base is the smallest id of 'git merge-base --all'. Shallow check (AC #7): include a fixture where both ends are present but a walk crosses the shallow boundary (SPEC §2.2). Minimum git 2.34 (SPEC §7.1).
<!-- SECTION:NOTES:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: @architect
created: 2026-12-04T17:51:00Z

---

Affected by decision-1 (proposed): arz runs the pinned git-cliff 2.14.2 binary and does not link git-cliff-core; rationale in docs/research.md#git-cliff.

---

author: @architect
created: 2026-12-05T00:57:00Z

---

decision-1 is now accepted (owner, 2026-12-05).

---
<!-- COMMENTS:END -->
