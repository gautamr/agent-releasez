---
id: ARZ-14
title: >-
  A GitHub Action that runs arz: install a verified release, fetch the history,
  pass results to the workflow
status: Done
assignee:
  - '@claude'
created_date: '2026-12-04T17:24:00Z'
updated_date: '2026-12-25T15:38:00Z'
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
- [x] #1 uses: <owner>/agent-releasez@<ref> with a command input runs arz facts, render and check on a fixture repository in this repository's own CI (workflow test)
- [x] #2 The facts and note made through the Action are byte-identical to those made by the CLI on a terminal for the same refs (CI compares them with the committed snapshots)
- [x] #3 The Action verifies the checksum and attestation of every binary it downloads and fails before running an unverified one (workflow test with a tampered checksum)
- [x] #4 Step outputs name the facts and note paths, the job summary shows the note, and uncited lines appear as annotations (workflow test)
- [x] #5 With a shallow checkout the Action fetches the missing history and tags, or fails with the fix when it cannot (workflow test)
- [x] #6 The Action's own steps pass actionlint and zizmor --pedantic, pin every action it uses by commit SHA, and ask for no permission beyond contents: read unless the tag step is used
- [x] #7 README documents the inputs, outputs and two example workflows: a release delta on a pull request, and notes plus a deploy tag after a deploy
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ARZ-1 plan (docs/SPEC.md, docs/research.md, decision-1 proposed): the Action is composite (SPEC §7 rule 12): Docker actions run only on Linux, and a JavaScript action would only wrap a download. It verifies arz with its SHA-256 checksum and 'gh attestation verify --repo <owner>/agent-releasez --signer-workflow <release workflow>'; git-cliff (which publishes .sha512 and GPG signatures, no attestation) and oasdiff (unsigned checksums.txt, universal darwin_all archive on macOS) by SHA-256 checksums pinned in the Action beside their versions, checked by a test against the pins compiled into arz. It runs arz with --format github --result <file> (SPEC §7.2) and maps the result file to step outputs (paths and counts, random heredoc delimiter) and one job summary (1 MiB per step; GitHub shows only ten annotations per severity per step, so the summary lists every problem).

2026-12-23: criteria 7 and 8 moved here from ARZ-13 when the owner split it; they need ARZ-13's engine.

Plan (owner's 'continue' on the delivery plan, 2026-12-24, with the recommended choices): a composite action.yml at the root whose steps are three scripts in scripts/action (install.sh, history.sh, run.sh) so they are tested outside a runner too (scripts/action/test.sh). It installs arz from a release, verified by the release's SHA256SUMS and gh attestation verify (or uses a binary input for CI and for a self-built arz), and git-cliff 2.14.2 and oasdiff 1.38.0 by SHA-256 digests pinned in scripts/action/versions.sh (the digests GitHub records for the release assets); a test checks the versions equal mise.toml's and those compiled into arz. Criteria 8 and 9 (engine api in the Action) move to a follow-up task by the plan's choice B, so the Action ships with 0.1.0.

Criteria 8 and 9 moved to ARZ-56 (choice B of the owner's plan).

Built (2026-12-24): action.yml (composite; inputs command, args one per line, notes, version, binary, working-directory, fetch-history, token; outputs exit-code, outcome, result, written, version, tag) and scripts/action/{versions,install,history,run,test}.sh. The tools go to RUNNER_TEMP/arz-action-bin and only the run step puts them on its PATH, so nothing is written to GITHUB_PATH or GITHUB_ENV (zizmor github-env). git-cliff and oasdiff digests are those GitHub records for the release assets (gh api .../releases/tags/<tag> .assets[].digest). CI's rust job (Linux and macOS) runs mise run action:test and then uses: ./ with the debug build on the contract fixture: facts (compared with the snapshot), render, check of the rendered notes. Docs: docs/github-action.md, README section with inputs and outputs, docs/usage.md, docs/examples/pull-request.yml (new) and deploy.yml (now through the Action). Checks: mise run lint 0, mise run test 0, mise run action:test 'all cases pass', mise run workflows:lint 0 (3 self-repository findings ignored: uses: ./ is the form actionlint knows), mise run alz:check 0. Open for the owner: SPEC §7 rule 5 says the Action maps the event to flags; this Action takes the flags in args, and the example workflows do the mapping. Either the SPEC sentence changes, or a later task adds event mapping.

Security review (no blocker) acted on, all seven findings: (1) pinned to a commit with version empty, the attestation must carry that commit as --source-digest (github.action_ref), tested with a fake gh that records its arguments; (2) ARZ_REPOSITORY and ARZ_RELEASE_BASE are fixed in the install step's env, so an inherited env or GITHUB_ENV cannot redirect the attestation; (3) the deploy example removes the push credential right after the tag step (if: always()) and no longer claims a ruleset can single out one workflow; (4) the pull request example names 'Require review from Code Owners' or a required workflow; (5) history.sh passes the token header through GIT_CONFIG_COUNT/KEY/VALUE, not argv; (6) arz --version runs without GH_TOKEN; (7) every step output is a heredoc with a random delimiter. Checks: mise run action:test 'all cases pass', cargo test -p arz --test deploy 10 passed, mise run workflows:lint 0.

Landed through PR #24, squash-merged as 399737b (GitHub refused a rebase merge of a branch with a merge commit). Evidence per criterion, from the PR's last CI run (required checks green on ubuntu-latest and macos-latest): #1 the rust job runs uses: ./ with command facts, render and check on the contract fixture; #2 that job compares the facts with fixtures/expected/contract-v1.0.0..v1.1.0.json byte for byte (cmp), and action:test does the same through run.sh; #3 action:test (in the rust job) serves a release whose archive does not match SHA256SUMS and asserts install.sh fails with 'does not match' and that nothing was installed or run, and that a matching archive meets gh attestation verify with --source-digest of the Action's commit; #4 action:test asserts the outputs (exit-code, outcome, written), the note in the job summary and the uncited-line ::error annotation; #5 action:test deepens a --depth 1 --no-tags clone and fetches its tags, and a shallow clone without a remote exits 3 with the fetch-depth: 0 fix; #6 mise run workflows:lint runs actionlint, zizmor --pedantic (action.yml included) and shellcheck: no findings; the Action uses no other action and declares no permission; #7 README 'On GitHub Actions' has the input and output tables and links both example workflows. The release workflow's optional macOS build never got a macos-26 runner on PR #24 (four tries); it passed on PR #23. Waiting for the owner to move it to Done.

Moved to Done on the owner's word (2026-12-25).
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

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A composite GitHub Action (action.yml, scripts/action): installs a verified arz release (SHA256SUMS, then a build provenance attestation bound to the Action's commit when pinned to one) and git-cliff and oasdiff by pinned digests; deepens shallow checkouts; runs one arz command with arguments one per line, never through a shell; maps the result to heredoc step outputs, annotations and a job summary. Tested by scripts/action/test.sh and by uses: ./ in CI on Linux and macOS. Docs: docs/github-action.md, README, docs/usage.md, two example workflows. Moved out: ARZ-56 (engine api in the Action). Open for the owner: SPEC section 7 rule 5 says the Action maps the event to flags; it takes flags in args instead.
<!-- SECTION:FINAL_SUMMARY:END -->
