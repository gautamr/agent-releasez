---
id: ARZ-27
title: Rewrite the README for GitHub readers and add a user guide
status: Done
assignee:
  - '@backend-engineer'
created_date: '2026-12-11T03:10:00Z'
updated_date: '2026-12-11T03:31:00Z'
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
- [x] #1 README has install, quick start, configuration example, the three kinds of note, a sample note and links to the guide, with no task ids in its prose (read-through)
- [x] #2 docs/usage.md covers configuration, boards in the repository and in a hub, releases, sprints, notes at any time, the check, output formats and exit codes, and CI (read-through, every command in it run against a fixture)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Evidence (2026-12-11): every command in README.md and docs/usage.md was run against the fixtures with the built arz: the README quick start (facts, render, check) on single.sh; --release, --since-release, --since-release --to-ref main, --sprint 3 and --from-ref/--to-ref with --component app on sprints.sh; the guide's workflow lines (--format github --result, jq .written[0], render, check *.md) on sprints.sh; --format json; the in-repo board on board.sh and --board-checkout ../board-hub --board-ref HEAD on hub.sh. All exit 0. mise run rust:ci exit 0 (176 tests).
Review (architect-review): no blocker. Fixed: --component in the README's range table; <from12>..<to12> and a captured facts path; the hotfix exception stated; arz pinned by --rev and Rust 1.100 installed in the workflow; precise any-time wording; reserved keys (model, environments) listed; neutral SHOP- task ids; plain wording for deploys; annotation title; missing codes in the tables; --since-release fix; result file in RUNNER_TEMP; private hub token. Also user-visible wording: arz --help (Cargo description and doc) and config-unsupported no longer name internal tasks (SPEC §3.1 follows).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
README rewritten for GitHub readers (what and why, install, quick start, which changes a note covers, configuration, a sample note, CI, links) with no task ids in its prose; docs/usage.md is the user guide (install, how it works, every configuration key, ranges including notes at any time, boards here and in a hub, notes and the check, output formats and exit codes, a pinned GitHub Actions workflow, troubleshooting by problem code). Every documented command was run against the fixtures. Reviewed; findings fixed.
<!-- SECTION:FINAL_SUMMARY:END -->
