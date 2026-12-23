---
id: ARZ-14
title: >-
  A GitHub Action that runs arz: install a verified release, fetch the history,
  pass results to the workflow
status: To Do
assignee: []
created_date: '2026-12-04T17:24:00Z'
updated_date: '2026-12-23T17:45:00Z'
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
- [ ] #8 On a runner, the Action's engine: api input takes the key from a secret, masks it, and never echoes it in logs (workflow test with a dummy secret and a stub server; moved from ARZ-13)
- [ ] #9 With no key (a pull request from a fork), the Action falls back to arz render when asked and says so in the job summary (workflow test; moved from ARZ-13)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ARZ-1 plan (docs/SPEC.md, docs/research.md, decision-1 proposed): the Action is composite (SPEC §7 rule 12): Docker actions run only on Linux, and a JavaScript action would only wrap a download. It verifies arz with its SHA-256 checksum and 'gh attestation verify --repo <owner>/agent-releasez --signer-workflow <release workflow>'; git-cliff (which publishes .sha512 and GPG signatures, no attestation) and oasdiff (unsigned checksums.txt, universal darwin_all archive on macOS) by SHA-256 checksums pinned in the Action beside their versions, checked by a test against the pins compiled into arz. It runs arz with --format github --result <file> (SPEC §7.2) and maps the result file to step outputs (paths and counts, random heredoc delimiter) and one job summary (1 MiB per step; GitHub shows only ten annotations per severity per step, so the summary lists every problem).

2026-12-23: criteria 7 and 8 moved here from ARZ-13 when the owner split it; they need ARZ-13's engine.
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

After the first version's check-in (decision-2, owner 2026-12-05): not built until the owner has used ARZ-2, 3, 4, 6 and 9 on real sprints.

---
<!-- COMMENTS:END -->
