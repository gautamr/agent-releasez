---
id: ARZ-7
title: >-
  Anchor ranges on deploys and tag them safely: deploy tags, endpoints and store
  build numbers
status: To Do
assignee: []
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-05T01:36:00Z'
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
- [ ] #1 arz tag refuses to tag before the deploy is confirmed (command test)
- [ ] #2 arz tag refuses to move or delete an existing tag (command test)
- [ ] #3 A component with no health endpoint anchors on a tag created from an uploaded build number (fixture test)
- [ ] #4 The previous deploy tag of a component and environment resolves the from-ref, so consecutive deploys form a chain of ranges (test)
- [ ] #5 In a deploy workflow, the confirmation passed to arz tag records the workflow run's URL, and the tag message includes it (test)
- [ ] #6 arz tag creates the tag only; pushing it is a separate, explicit --push that fails clearly without write access to the remote (command test)
- [ ] #7 An example deploy workflow in docs/ runs arz tag in a job that starts only after the deploy job succeeded, with contents: write on that job only (actionlint and zizmor clean)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ARZ-1 plan (docs/SPEC.md, docs/research.md, decision-1 proposed): anchor sources are SPEC §3.3: deploy-tag (default), endpoint, build. Only deploy-tag and build confirm a deploy; an endpoint shows what runs and never makes a change deployed. A store or beta build maps to a commit at upload: the upload job runs arz tag with the build number, recorded in the tag annotation; arz never queries a store. This task settles the flag names that resolve a range end from an anchor and the confirmation input of arz tag (SPEC §10). Refusals exit 4 (SPEC §7.1).

ARZ-1 review follow-up (supersedes the earlier ARZ-1 note where they differ): deploy tag timestamp is YYYYMMDDTHHMMSSZ (fixed width, no ':'), and the newest tag is the greatest name in byte order (SPEC §3.3). The endpoint anchor needs HTTPS: choose between a TLS crate (ring and aws-lc-rs compile C, which affects static musl builds, ARZ-10) and a child process, and record it.
<!-- SECTION:NOTES:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: @architect
created: 2026-12-05T01:36:00Z

---

After the first version's check-in (decision-2, owner 2026-12-05): not built until the owner has used ARZ-2, 3, 4, 6 and 9 on real sprints.

---
<!-- COMMENTS:END -->
