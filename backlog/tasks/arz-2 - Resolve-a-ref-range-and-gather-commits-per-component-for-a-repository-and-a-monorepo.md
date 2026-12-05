---
id: ARZ-2
title: >-
  Resolve a ref range and gather commits per component, for a repository and a
  monorepo
status: Done
assignee:
  - '@backend-engineer'
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-05T06:17:00Z'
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
- [x] #1 A fixture repository with one component and a fixture monorepo with two (one with a path prefix) both produce the commits of a ref range (command test on fixtures/)
- [x] #2 Two runs on the same refs give byte-identical output (test)
- [x] #3 Property test on generated commit graphs: for a ancestor of b ancestor of c, the commits of a..c equal the disjoint union of a..b and b..c (docs/algebra.md, facts over ref ranges)
- [x] #4 A range whose from-ref is not an ancestor of its to-ref is reported as such, never silently resolved (test)
- [x] #5 Filtering by path prefix distributes over the merge and the empty prefix changes nothing (property test)
- [x] #6 docs/algebra.md moves the range and component laws to the tested table
- [x] #7 On a shallow or tagless clone that lacks the history the range needs, arz fails with an exit code for the surroundings and names the fix (fetch-depth: 0 or fetching tags); it never reports a shorter range (fixture test with a shallow clone)
- [x] #8 Resolution works on a detached HEAD, as a runner checks out (fixture test)
- [x] #9 Commits come out identical with TZ and LC_ALL set differently and with the git config a runner has (test)
- [x] #10 No .arz.toml gives one component named default with an empty prefix, and an unknown key in .arz.toml is a usage error (exit 2) that names the key (command tests, SPEC §3.1)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. arz-core: parsers for git output (rev-list, cat-file --batch, diff-tree --raw -z first-parent), Conventional Commits 1.0.0, git-cliff context groups, .arz.toml (deny unknown keys), range shapes and the shallow-boundary check, component prefix filter, untrusted-text cleaning, UTC times, facts serialisation.
2. arz-io: EnvSnapshot (the one env read), process runner with a cleared env, Git and Cliff capabilities, Workspace files, range::resolve and commits::gather.
3. arz binary: arz facts with --from-ref, --to-ref, --component, --config; exit codes 2/3/5 by problem outcome.
4. Fixtures (fixtures/repos/*.sh, deterministic ids) and byte snapshots (fixtures/expected); command tests per AC; range law property tests through real git (fast-import).
Risks: git version differences (floor 2.34, env and flags pinned); git-cliff JSON has no compatibility promise (only id and group are read).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ARZ-1 plan (docs/SPEC.md, docs/research.md, decision-1 proposed): SPEC §2.2 defines range shapes: a non-ancestor from-ref is recorded as range.shape = diverged with merge_base and dropped (AC #4), and shallow history exits 3 with shallow-history and the fix (AC #7). Commits come from the pinned git-cliff binary run by arz-io as 'git-cliff <from>..<to> --context --offline --no-exec --include-path <prefix>' (decision-1); release-level fields of the context (version, timestamp) are ignored. git and git-cliff run with an argument array and LC_ALL=C, TZ=UTC, no user or system git config (SPEC §6 rule 9; AC #9). Commits belong to a component by the files they change under its prefix; non-conventional and merge commits are kept with type null (SPEC §4.2). This task also reads .arz.toml (SPEC §3.1): no file gives the component 'default'; unknown keys are a usage error (exit 2). Added AC #10 for that.

ARZ-1 review follow-up (supersedes the earlier ARZ-1 note where they differ): the commit set comes from git (rev-list over the range; a commit belongs to a component when its diff against its first parent changes a file under the prefix), never from git-cliff. git-cliff only classifies: run 'git-cliff <from>..<to> --context --offline --no-exec --config <file>' (no --include-path) in a cleared environment, with the .arz.toml cliff file or an embedded default with every filter off, and join by id; a skipped commit keeps type and group null (SPEC §3.1, §4.1, research.md#git-cliff). Test with a non-conventional commit, a chore(deps) commit, a user-level cliff.toml and a GIT_CLIFF_ variable. Range shapes are linear, rollback, diverged; merge_base is the smallest id of 'git merge-base --all'. Shallow check (AC #7): include a fixture where both ends are present but a walk crosses the shallow boundary (SPEC §2.2). Minimum git 2.34 (SPEC §7.1).

Built (2026-12-05):
- arz-core: object_id, text (Cc except \n and Cf -> U+FFFD), time (RFC 3339 UTC, no clock), git_output parsers, conventional (type/scope/!/BREAKING CHANGE parsed by arz: git-cliff 2.14.2 --context has no type field), component (PathPrefix, only, merge), range (Shape::of from the two walks, crosses_shallow_boundary), problem (codes and outcomes), config (.arz.toml, deny_unknown_fields, board table, per-component audiences), cliff (embedded default with every filter off; groups by id, first split entry wins), facts (ARZ-2 subset of schema v1, canonical order).
- arz-io: env (EnvSnapshot::capture reads cwd and PATH only; tools get LC_ALL=C, TZ=UTC, GIT_CONFIG_NOSYSTEM=1, GIT_CONFIG_GLOBAL=/dev/null, GIT_NO_REPLACE_OBJECTS=1, NO_COLOR=1, PATH), process (argument array, env_clear), git, cliff (config written to a private 0700 scratch folder, always --config, --offline --no-exec), files, range::resolve, commits::gather (first-parent diff via diff-tree --diff-merges=first-parent; whole repository takes every commit).
- arz: arz facts; writes <output>/<component>/<from12>..<to12>/facts.json, prints the path; warnings diverged-range / rollback-range on stderr; exit 2 usage, 3 surroundings, 5 internal.
- Dependencies: serde, serde_json, toml (parse only), proptest (dev, without fork). tempfile was tried and dropped: it pulled a second windows-sys that cargo-deny bans; replaced by a small private scratch folder rather than a deny.toml exception.
Evidence:
- mise run rust:ci: exit 0 (fmt, clippy -D warnings, tests: core 39 + doc 8, arz cli 2 + facts 15, arz-io range_law 2 x 32 cases; rustdoc; MSRV; cargo-deny 'advisories ok, bans ok, licenses ok, sources ok'; cargo-audit 74 crates, no findings).
- Mutation check for AC #9: removing GIT_NO_REPLACE_OBJECTS from env.rs makes the_facts_do_not_depend_on_the_environment_or_local_configuration fail; restored.
- mise run alz:check: passed (warnings only about the personal layer, unrelated).
- No arz-* folders left in TMPDIR after the test run.

Fresh-context review (architect-review, 2026-12-05), first pass: 1 BLOCKER, 4 SHOULD, 8 NOTE.
- BLOCKER, confirmed by reproduction: a mixed-depth clone (depth 1 at a mid commit, then a full fetch of main) walked 8 commits where the range has 5 and exited 0. Fixed: before any walk, a shallow commit reachable from either end exits 3 shallow-history (SPEC §2.2 rewritten); test a_mixed_depth_clone_is_refused_rather_than_giving_a_longer_range.
- Non-UTF-8 committer name exited 5: fixed, unit test.
- git-cliff's [changelog] output key wrote the context to a file in the working tree (confirmed on 2.14.2): arz passes --output -; test a_cliff_configuration_cannot_redirect_or_drop_commits.
- diff-tree gets --ignore-submodules=none; diff.ignoreSubmodules=all was checked to have no effect on diff-tree for a gitlink, so no fixture.
- Grafts: git-cliff (libgit2) follows .git/info/grafts and lost groups (confirmed); a grafts file now exits 3 grafts-present; test a_repository_with_grafts_is_refused.
- NOTEs applied: refs resolved before the git-cliff check (usage before surroundings); tools lists git-cliff only when it ran; @{...} refs refused (exit 2); config paths refuse control and format characters; symbolic links refused; doc on warning-only codes.
- Left for ARZ-3: panic -> exit 5 (its criterion #8).
Dependency intake: serde, serde_json, toml (features parse, serde, std), proptest (dev; default features off, no fork): MIT OR Apache-2.0, widely used and maintained; cargo-deny licences, bans, sources and advisories pass, cargo-audit clean. tempfile was dropped because it pulled a second windows-sys.
After fixes: mise run rust:ci exit 0 (core 40, doc 8, cli 2, facts 20, range_law 2 x 32 cases).

Second review pass: no BLOCKER; AC #7 and #9 now met. Its NOTEs: symbolic links are now refused on every part of a path, for reading and writing (test an_output_folder_through_a_symbolic_link_is_refused); the grafts check runs after both refs resolve (usage before surroundings); a separate code for @{...} refs is ARZ-16. Final: mise run rust:ci exit 0 (core 40, doc 8, cli 2, facts 21, range_law 2 x 32 cases; deny and audit clean); mise run alz:check passed.
AC evidence: #1 a_single_repository_writes_the_expected_facts, a_monorepo_writes_the_expected_facts_per_component (byte snapshots in fixtures/expected); #2 two_runs_give_byte_identical_facts (same clone and a second clone); #3 range_law.rs ranges_split_at_an_intermediate_commit and shapes_follow_ancestry (real git, generated graphs, checked against a model); #4 a_diverged_range_is_reported_with_its_merge_base, a_rollback_has_no_commits_and_counts_the_dropped_ones; #5 component.rs filtering_by_prefix_distributes_over_merge, the_empty_prefix_changes_nothing; #6 docs/algebra.md first table has Ranges and CommitSet; #7 a_shallow_clone_missing_the_from_ref_names_the_fix, a_walk_across_the_shallow_boundary_is_refused_even_when_both_ends_resolve, a_mixed_depth_clone_is_refused_rather_than_giving_a_longer_range, a_clone_without_tags_names_the_fetch; #8 a_detached_head_resolves_like_its_commit; #9 the_facts_do_not_depend_on_the_environment_or_local_configuration (TZ, LC_ALL, LANG, HOME and XDG git and git-cliff configs, repository git config, replace refs, GIT_DIR, GIT_CLIFF_* variables; mutation check: dropping GIT_NO_REPLACE_OBJECTS fails it), a_repository_with_grafts_is_refused; #10 a_single_repository_writes_the_expected_facts (no .arz.toml -> default, path ""), an_unknown_configuration_key_is_a_usage_error_naming_it.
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

author: @architect
created: 2026-12-05T01:36:00Z

---

SPEC changes on 2026-12-05 that touch this task: the type, scope, breaking flag and breaking note are parsed by arz-core (Conventional Commits 1.0.0), because git-cliff's --context JSON has no type field (checked on 2.14.2); git-cliff gives only the group. --config is relative to the repository root. board is a table ({ path } or { repository, path }) and components may set audiences; ARZ-2 parses and checks them. Fact producers also get GIT_NO_REPLACE_OBJECTS=1 and NO_COLOR=1.

---

author: @architect
created: 2026-12-05T06:17:00Z

---

Owner approved and moved to Done on 2026-12-05; committed as c92c92a on arz-2-range-and-commits, not pushed (no remote until ARZ-11).

---
<!-- COMMENTS:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
arz facts --from-ref --to-ref [--component] [--config] resolves a ref range and writes <output>/<component>/<from12>..<to12>/facts.json with the component, the range (shape linear, rollback or diverged, merge base, dropped count), the configuration and git-cliff configuration blobs, the tools that ran, and the commits kind. git decides the commit set (rev-list, then first-parent diff for components); arz parses Conventional Commits itself; git-cliff (pinned 2.14.2, --config always, --output -, cleared environment) only gives the group. Shallow clones whose history is cut off behind either end, tagless clones, grafts, wrong tool versions and @{...} refs fail with exit 2 or 3 and the fix. Checks: mise run rust:ci exit 0 (73 tests incl. property tests through real git), cargo-deny and cargo-audit clean, alz:check passed; two fresh-context review passes, the BLOCKER (mixed-depth shallow clone giving a longer range) fixed and tested. Left: ARZ-3 adds --format, --result, panic -> exit 5, the remaining schema fields and arz schema; ARZ-16 (ref-unstable code). Committed locally on arz-2-range-and-commits, not pushed (no remote until ARZ-11).
<!-- SECTION:FINAL_SUMMARY:END -->
