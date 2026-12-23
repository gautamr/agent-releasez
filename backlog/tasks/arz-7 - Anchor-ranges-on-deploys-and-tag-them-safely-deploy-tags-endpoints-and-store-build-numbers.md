---
id: ARZ-7
title: >-
  Anchor ranges on deploys and tag them safely: deploy tags, endpoints and store
  build numbers
status: Done
assignee:
  - '@claude'
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-23T11:10:00Z'
labels: []
milestone: m-0
dependencies:
  - ARZ-2
priority: medium
type: feature
ordinal: 7000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The anchor is the commit an environment runs. Tag convention: deploy/<component>/<environment>/<UTC timestamp>, annotated, on the deployed commit, never moved. Anchor sources per component: a deploy tag, an endpoint that reports the running commit, or the commit of an uploaded store or beta build (a mobile app has no health endpoint).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 arz tag refuses to tag before the deploy is confirmed (command test)
- [x] #2 arz tag refuses to move or delete an existing tag (command test)
- [x] #3 A component with no health endpoint anchors on a tag created from an uploaded build number (fixture test)
- [x] #4 The previous deploy tag of a component and environment resolves the from-ref, so consecutive deploys form a chain of ranges (test)
- [x] #5 In a deploy workflow, the confirmation passed to arz tag records the workflow run's URL, and the tag message includes it (test)
- [x] #6 arz tag creates the tag only; pushing it is a separate, explicit --push that fails clearly without write access to the remote (command test)
- [x] #7 An example deploy workflow in docs/ runs arz tag in a job that starts only after the deploy job succeeded, with contents: write on that job only (actionlint and zizmor clean)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
# ARZ-7 plan: deploy tags with arz tag, and ranges anchored on deploys

ARZ-7 is next by priority: it is the lowest-ordinal Medium task ready on the board (ARZ-11 is owner:human). I read "continue" as lifting its 5 Dec decision-2 hold. Branch feat/arz-7-deploy-tags; the PR also moves ARZ-8 to Done.

Decisions for your yes. Each line is my recommendation.
- D1 scope: the endpoint anchor goes to a new task. No acceptance criterion needs it, and it brings the HTTPS choice (a TLS crate that compiles C, or curl as a child process). Here: deploy-tag and build.
- D2 arz tag: `arz tag --component <c> --environment <e> --commit <ref> --confirmed-by <text> [--build <n>] [--push [--remote origin]]`. Without --confirmed-by, or with it empty, the tag is refused: deploy-unconfirmed, exit 4. In a workflow the value is the run's URL.
- D3 the timestamp: the UTC time of the run, read in arz-io. Tagging is an effect, not a fact, so the facts stay deterministic. A name that already exists (two runs in the same second) is refused with tag-exists, exit 4.
- D4 range flags on arz facts. These mirror --release and --since-release, with the environment named in the configuration.
  - --deploy <e>: from the previous deploy tag of that component and environment to the newest, source deploy-tag.
  - --since-deploy <e>: from the newest deploy tag to --to-ref (default HEAD): what the next deploy would add.
  - --build <n> with --deploy <e>: the deploy tag carrying build n as the to-end, source build.
- D5 the example workflow lives in docs/examples/deploy.yml. mise's workflows:lint will lint that folder too, which changes what CI lints.

Behaviour
- The tag is deploy/<component>/<environment>/<YYYYMMDDTHHMMSSZ>, annotated, on the resolved commit. Its message is a fixed subject plus trailers, Confirmed-by: <text> and Build: <n>, with the text cleaned the way facts text is.
- arz never moves or deletes a tag and has no flag that would. It creates no tag on a commit a ref cannot resolve.
- --push runs `git push <remote> refs/tags/<tag>`, that ref only and never forced. A failed push is tool-failed, exit 3: the tag stays local, and the message names "contents: write".
- A deploy tag's annotation comes from a repository and is untrusted. It is parsed strictly: a malformed trailer makes the tag carry no build, and a warning names it.
- Facts: range.environment is set, and the commits of a range whose to-end is a deploy-tag or build anchor are delivery deployed (SPEC §4.2). The schema does not change, because the sources and the field already exist.

Tests first (fixture fixtures/repos/deploys.sh: three deploys of api to production, plus a beta build of mobile)
- AC1: no or empty --confirmed-by exits 4 and creates no tag.
- AC2: an existing name exits 4 and leaves the tag untouched. The help lists no move or delete.
- AC3: a build tag resolves through --build, with source build and its commits deployed.
- AC4: three deploys give two chained ranges, whose ends meet, with commits deployed.
- AC5: the annotation holds the run URL from --confirmed-by.
- AC6: a tag stays local without --push. --push to a local bare remote succeeds, and to a read-only remote exits 3 with the message.
- AC7: actionlint and zizmor --pedantic on docs/examples/deploy.yml. The tag job runs after the deploy job and has contents: write on itself only.

Docs: SPEC §2.1 flags, §3.3, §5, §6 rule 5, §7.1 (deploy-unconfirmed), and §10 (the open question is answered). usage.md gets a "Deploys" section.
Risks: a deploy tag pushed by hand could be malformed; the fixed-width-name rule and the strict parsing contain that. Pushing tags from a user's laptop is allowed only with an explicit --push.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ARZ-1 plan (docs/SPEC.md, docs/research.md, decision-1 proposed): anchor sources are SPEC §3.3: deploy-tag (default), endpoint, build. Only deploy-tag and build confirm a deploy; an endpoint shows what runs and never makes a change deployed. A store or beta build maps to a commit at upload: the upload job runs arz tag with the build number, recorded in the tag annotation; arz never queries a store. This task settles the flag names that resolve a range end from an anchor and the confirmation input of arz tag (SPEC §10). Refusals exit 4 (SPEC §7.1).

ARZ-1 review follow-up (supersedes the earlier ARZ-1 note where they differ): deploy tag timestamp is YYYYMMDDTHHMMSSZ (fixed width, no ':'), and the newest tag is the greatest name in byte order (SPEC §3.3). The endpoint anchor needs HTTPS: choose between a TLS crate (ring and aws-lc-rs compile C, which affects static musl builds, ARZ-10) and a child process, and record it.

23 Dec: the owner approved this plan with D1-D5 as recommended ("yes complete all as per the plan"), which also lifts the 5 Dec decision-2 hold.

Evidence (2026-12-23, branch feat/arz-7-deploy-tags):
- mise run lint: exit 0. mise run test: exit 0 (arz-core 160 unit, deploy 10, facts 49, contract 16, notes 7, prompt 6, version 15, cli 2, doc tests 17). mise run rust:ci: exit 0 (check, doc, MSRV, deny, audit) before the review fixes; rerun after them below. mise run workflows:lint: exit 0, actionlint and zizmor --pedantic clean on .github/workflows and docs/examples.
- AC1: crates/arz/tests/deploy.rs no_tag_before_the_deploy_is_confirmed (exit 4, deploy-unconfirmed, no tag).
- AC2: an_existing_tag_is_never_moved_or_deleted (tag-exists, exit 4; help offers no --force, --delete or --move).
- AC3: a_build_number_anchors_a_component_without_an_endpoint (arz tag --build 43, then facts --deploy beta --build 43 and 42 end on source build).
- AC4: consecutive_deploys_form_a_chain_of_ranges; deploy_facts_match_the_snapshot (fixtures/expected/deploys-api-production.json).
- AC5: the_confirmation_is_recorded_in_the_tag (exact message with Confirmed-by: <run URL>; one line only).
- AC6: pushing_is_separate_and_explicit (no push without --push; --push pushes; a remote whose pre-receive refuses gives tool-failed, exit 3, naming contents: write, tag kept local and named in the result; an unknown remote or a URL is flag-invalid, exit 2, before tagging).
- AC7: the_example_workflow_tags_after_the_deploy_with_write_access_on_that_job_only, and workflows:lint on docs/examples/deploy.yml.
Reviews (fresh context): architect-review found one BLOCKER (git push could prompt on a terminal) and five SHOULDs; security-reviewer found two SHOULDs (tag objects not bound to their ref; deploy tags not protected on the remote). Fixed here: git runs with GIT_TERMINAL_PROMPT=0 and SSH in batch mode; --remote checked before tagging, never echoed when a URL; the tag is named in the result when the push fails; a deploy tag counts only when its tag object is made for its name and points at a commit, its timestamp exists, and its message has the subject, one Confirmed-by and a readable Build (only_tags_arz_tag_writes_count_as_deploys); --confirmed-by rejects format characters; the example keeps no credential before the tag step and installs arz from a reviewed commit; SPEC, usage and the example recommend a tag ruleset on refs/tags/deploy/**; algebra.md lists deploy tags as tested. Left open: a clock before 1970 is reported as internal (exit 5) rather than a surroundings problem (ARZ-38).

mise run rust:ci after the review fixes: exit 0.

2026-12-23: the owner merged PR #5 (99a7860), so ARZ-7 is Done. Two points where the result differs from the plan, both from the reviews: a tag whose Build line cannot be read is left out with deploy-tag-ignored rather than kept with no build, and --confirmed-by refuses control and format characters (flag-invalid) rather than cleaning them. The fixture holds two production deploys of api; the tests write the third with arz tag.
<!-- SECTION:NOTES:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: @architect
created: 2026-12-05T01:36:00Z

---

After the first version's check-in (decision-2, owner 2026-12-05): not built until the owner has used ARZ-2, 3, 4, 6 and 9 on real sprints.

---
<!-- COMMENTS:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
arz tag creates deploy/<component>/<environment>/<YYYYMMDDTHHMMSSZ>, annotated, on the deployed commit, only with --confirmed-by (deploy-unconfirmed, exit 4, without it), records the confirmation and, for an upload, the build number, never moves or deletes a tag (tag-exists, exit 4), and pushes that one tag only with --push, never prompting. arz facts --deploy <env> runs from the previous deploy tag to the newest (with --build, to the upload of that build) and marks its commits deployed; --since-deploy <env> shows what the next deploy would add. Only tags arz tag would write count; others are left out with deploy-tag-ignored. docs/examples/deploy.yml tags in a job after the deploy job with contents: write on that job alone; workflows:lint now covers docs/examples. Checks: lint, test, rust:ci and workflows:lint all exit 0. Reviews: architect and security, findings fixed. Left open: the endpoint anchor (ARZ-37, needs the owner), the clock exit code (ARZ-38).
<!-- SECTION:FINAL_SUMMARY:END -->
