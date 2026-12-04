---
id: ARZ-1
title: >-
  Research and plan: sources, the git-cliff licence decision, config and facts
  schema
status: To Do
assignee: []
created_date: '2026-12-04T17:13:00Z'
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
- [ ] #1 docs/research.md cites each source above with link and access date and records what arz takes from it and the open problems
- [ ] #2 A decision records git-cliff-core crate versus the pinned git-cliff binary, with the licence of the chosen version read and quoted (an old crate release was GPL-3.0; newer ones list MIT OR Apache-2.0)
- [ ] #3 docs/SPEC.md settles the configuration file's name and shape, path hints, anchor sources per component, and how a rebased range is reported; section 9 is empty or lists only questions deferred to a named task
- [ ] #4 The facts file's first schema version is written down (fields, ordering, versioning rule) in docs/SPEC.md
- [ ] #5 The remaining tasks on this board are updated to match the plan, and the plan is reviewed in a fresh context
<!-- AC:END -->
