---
id: ARZ-27
title: Rewrite the README for GitHub readers and add a user guide
status: In Progress
assignee:
  - '@backend-engineer'
created_date: '2026-12-11T03:10:00Z'
updated_date: '2026-12-11T03:22:00Z'
labels: []
milestone: m-0
dependencies: []
priority: high
type: docs
ordinal: 26000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Owner, 2026-12-11: ready to publish. The README speaks to the maintainers (task ids, status by task) and shows only arz facts. Readers need install, a quick start (facts, render, check), a configuration example, release/sprint/any-time notes, a sample note, exit codes and CI use. docs/usage.md holds the how-to; SPEC stays the contract.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 README has install, quick start, configuration example, the three kinds of note, a sample note and links to the guide, with no task ids in its prose (read-through)
- [ ] #2 docs/usage.md covers configuration, boards in the repository and in a hub, releases, sprints, notes at any time, the check, output formats and exit codes, and CI (read-through, every command in it run against a fixture)
<!-- AC:END -->
