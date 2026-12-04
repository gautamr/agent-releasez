---
id: ARZ-14
title: >-
  A GitHub Action that runs arz: install a verified release, fetch the history,
  pass results to the workflow
status: To Do
assignee: []
created_date: '2026-12-04T17:24:00Z'
labels: []
milestone: m-0
dependencies:
  - ARZ-10
  - ARZ-6
priority: high
type: feature
ordinal: 14000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Owner requirement (2026-12-04): arz runs the same on a terminal and in GitHub Actions (docs/SPEC.md section 7). The Action, at the repository root as action.yml, adds no behaviour of its own: it installs a pinned arz release (and the git-cliff and oasdiff it needs) after verifying checksums and attestations, makes sure the checkout has the history and tags the range needs, maps the event (deploy tag, pull request base and head, pushed commit) to --from-ref and --to-ref unless inputs override them, runs arz with explicit flags (--format github, --format json), and hands the results to the workflow. Its kind (composite or another) is settled in ARZ-1.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 uses: <owner>/agent-releasez@<ref> with a command input runs arz facts, render and check on a fixture repository in this repository's own CI (workflow test)
- [ ] #2 The facts and note made through the Action are byte-identical to those made by the CLI on a terminal for the same refs (CI compares them with the committed snapshots)
- [ ] #3 The Action verifies the checksum and attestation of every binary it downloads and fails before running an unverified one (workflow test with a tampered checksum)
- [ ] #4 Step outputs name the facts and note paths, the job summary shows the note, and uncited lines appear as annotations (workflow test)
- [ ] #5 With a shallow checkout the Action fetches the missing history and tags, or fails with the fix when it cannot (workflow test)
- [ ] #6 The Action's own steps pass actionlint and zizmor --pedantic, pin every action it uses by commit SHA, and ask for no permission beyond contents: read unless the tag step is used
- [ ] #7 README documents the inputs, outputs and two example workflows: a release delta on a pull request, and notes plus a deploy tag after a deploy
<!-- AC:END -->
