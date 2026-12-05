---
id: ARZ-1
title: >-
  Research and plan: sources, the git-cliff licence decision, config and facts
  schema
status: Done
assignee:
  - '@architect'
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-05T06:17:00Z'
labels: []
milestone: m-0
dependencies: []
references:
  - docs/SPEC.md
  - docs/algebra.md
priority: high
type: spike
ordinal: 1000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
agent-releasez merges two earlier plans: PL-11 on the personal layer's board (release deltas from a ref range, a Rust core with an optional writer step) and TASK-162 on the agent-layerz board (sprint release notes from board, decision and commit evidence). This task settles the open questions in docs/SPEC.md section 9 before any behaviour is built. Consult git-cliff and git-cliff-core, oasdiff, release-please, Changesets, semantic-release monorepo plugins, GitHub generated release notes, Conventional Commits and Keep a Changelog. An earlier prototype script exists elsewhere; it is a reference for behaviour only, and nothing from it is copied here. Out of scope: production code.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 docs/research.md cites each source above with link and access date and records what arz takes from it and the open problems
- [x] #2 A decision records git-cliff-core crate versus the pinned git-cliff binary, with the licence of the chosen version read and quoted (an old crate release was GPL-3.0; newer ones list MIT OR Apache-2.0)
- [x] #3 The facts file's first schema version is written down (fields, ordering, versioning rule) in docs/SPEC.md
- [x] #4 The remaining tasks on this board are updated to match the plan, and the plan is reviewed in a fresh context
- [x] #5 docs/SPEC.md settles the configuration file's name and shape, path hints, anchor sources per component, and how a rebased range is reported; section 10 is empty or lists only questions deferred to a named task
- [x] #6 docs/research.md also cites, with access dates, the GitHub Actions documentation on workflow commands (annotations, masking), step outputs and job summaries, actions/checkout fetch-depth and fetch-tags, the kinds of actions, and artifact attestations
- [x] #7 The exit code table of docs/SPEC.md section 7 rule 7 and the shapes of --format json and --format github are written in docs/SPEC.md
- [x] #8 The git-cliff decision weighs what each option means on a runner (one static binary versus one more pinned download)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research in parallel (subagents, findings with link, access date and quotes into the scratchpad): (a) git-cliff / git-cliff-core licence history, current crate licence, dependency graph against deny.toml, release binaries; oasdiff outputs, licence, binaries; (b) release-please, Changesets, semantic-release monorepo plugins, GitHub generated release notes, Conventional Commits 1.0.0, Keep a Changelog 1.1.0; (c) GitHub Actions docs: workflow commands (annotations, masking), step outputs, job summaries, actions/checkout fetch-depth and fetch-tags, kinds of actions, artifact attestations; Claude Code headless on a runner and its credential terms.
2. Local evidence: cargo tree of git-cliff-core 2.14.x in a scratch crate against deny.toml (licences, duplicate versions, C dependencies) for AC #2 and #8.
3. Write docs/research.md (AC #1, #6).
4. Record the git-cliff decision as a proposed board decision (AC #2, #8); the owner accepts it.
5. Update docs/SPEC.md: config file name and shape, path hints, anchor sources, rebased-range reporting, facts schema v1 with ordering and versioning rule, exit-code table, --format json and --format github shapes; empty §10 or defer each question to a named task (AC #3, #5, #7).
6. Update ARZ-2..ARZ-14 to match the plan (AC #4), noting each change in the task.
7. Fresh-context review by architect-review; fix blockers; record evidence; commit docs(plan): ... (ARZ-1).
Note: the board has no In Review status (config: To Do, In Progress, Done); hand over stays In Progress with a final summary for the owner.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-04 work log:
- Research by three subagents (sonnet), findings checked against primary sources and condensed into docs/research.md: git-cliff/git-cliff-core and oasdiff; release-please, Changesets, semantic-release monorepo plugins, GitHub generated release notes, Conventional Commits 1.0.0, Keep a Changelog 1.1.0; GitHub Actions (workflow commands, outputs, summaries, checkout, action kinds, attestations, forks) and Claude Code on a runner.
- Local evidence for the git-cliff decision: scratch crate with git-cliff-core =2.14.2 (default-features = false, features = [repo]) under Rust 1.100.0; cargo info shows license MIT OR Apache-2.0, rust-version 1.88.0; cargo tree: 258 entries, git2 0.21.0 -> libgit2-sys 0.18.8+1.9.7 (bundled libgit2, libgit2/COPYING GPL-2.0 with linking exception), libz-sys, zstd-sys; cargo-deny 0.22.0 with this repo's deny.toml: 9 licence rejections (Zlib, BSD-3-Clause, BSD-2-Clause, BSL-1.0, Apache-2.0 WITH LLVM-exception), 14 duplicate-version errors. This workspace: 23 entries (cargo tree --workspace -e normal).
- decision-1 created with status proposed (backlog decision create); its body sections stay empty because the CLI writes only a title and board files are never edited by hand; the rationale is docs/research.md#git-cliff.
- docs/SPEC.md rewritten: §2.2 range shapes (linear, diverged) and shallow history; §3 .arz.toml name and shape, path hints, anchor sources; §4.2 facts schema v1 with ordering and versioning rule; §6.1 citations; §7 rule 12 composite Action; §7.1 exit codes; §7.2 --format text/json/github and --result; §10 lists only questions deferred to ARZ-6, ARZ-7, ARZ-12.
- ARZ-2..ARZ-14 updated with notes; criteria added: ARZ-2 #10 (.arz.toml defaults and unknown keys), ARZ-3 #8 (--result and panic exit 5). Titles, goals and existing criteria unchanged.
- README status and tool note, mise.toml comment updated.
- Checks: mise run lint (pass), mise run test (pass, 8 tests), mise run alz:check (pass; one warning about a file in the personal layer, unrelated to this task).

Review: architect-review in a fresh context. First pass: 2 BLOCKERs (git-cliff as the source of the commit set and its config discovery; pushed inferred from refs/remotes) and 13 SHOULDs. All fixed or deferred to a named task (SPEC §10: ARZ-5, ARZ-6, ARZ-7, ARZ-12; TLS choice in ARZ-7/ARZ-13 notes). Second pass: both BLOCKERs resolved, no new BLOCKER; its three new SHOULDs (rev-list without a path, unresolved pushed ref exits 3, quoted-span rule) and NOTEs (--no-renames, null commit for files added via another merge base, cliff default recorded in the facts) applied. Correction to the work log above: range shapes are now linear, rollback, diverged, and SPEC §10 also defers a question to ARZ-5. Discovered: ARZ-15 (pin git-cliff by backend in mise.toml).
<!-- SECTION:NOTES:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: @architect
created: 2026-12-04T17:51:00Z

---

Owner: please accept or change decision-1 (git-cliff binary, not git-cliff-core; docs/research.md#git-cliff). Options: (a) accept as proposed (recommended: no new crates, pure-Rust static builds, clean licence boundary; cost is one more verified download on a runner); (b) link git-cliff-core 2.14.2, which needs 5 more licences in deny.toml, 14 duplicate-version skips and C toolchains for libgit2, zlib and zstd. The decision file's body is empty because the backlog CLI writes only the title and board files are not edited by hand; say if you want the body filled. Blocked until then: nothing hard, but ARZ-2 builds on this decision.

---

author: @architect
created: 2026-12-05T00:57:00Z

---

The owner accepted decision-1 on 2026-12-05: arz runs the pinned git-cliff 2.14.2 binary and does not link git-cliff-core.

---

author: @architect
created: 2026-12-05T06:17:00Z

---

Owner moved to Done on 2026-12-05.

---
<!-- COMMENTS:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
What changed: docs/research.md (new) cites every source in the criteria with link, access date, what arz takes and open problems, plus local cargo/cargo-deny evidence on git-cliff-core 2.14.2. decision-1 (proposed): run the pinned git-cliff 2.14.2 binary (MIT OR Apache-2.0; GPL-3.0 ended at 1.3.0) and do not link git-cliff-core, weighed on a terminal and a runner. docs/SPEC.md is now the contract: range shapes (linear, rollback, diverged) and shallow-history rule; .arz.toml name and shape, path hints, anchor sources (deploy-tag, endpoint, build) and deploy-tag timestamp format; facts schema version 1 with fields, ordering, escaping, delivery and versioning rule; citations and the deployed-claim rule; composite Action; exit-code table with precedence; --format text/json/github and --result. §10 lists only questions deferred to ARZ-5, ARZ-6, ARZ-7, ARZ-12. docs/algebra.md gains the task-delivery meet; README and mise.toml comment updated. ARZ-2..ARZ-14 have notes matching the plan; new criteria ARZ-2 #10 and ARZ-3 #8; discovered ARZ-15.
Checks: mise run lint pass; mise run test pass; mise run alz:check pass (one warning about a personal-layer file, unrelated). Fresh-context architect-review: two passes, both BLOCKERs resolved, no blocker left.
Left open: the owner accepts or changes decision-1 (label needs:owner-approval); which Claude Code credential a runner may use for mode 2 is the owner's call in ARZ-12; the board has no In Review status, so the task stays In Progress for the owner to move to Done. Branch arz-1-research-and-plan is committed locally, not pushed (no remote until ARZ-11).
<!-- SECTION:FINAL_SUMMARY:END -->
