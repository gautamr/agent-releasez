---
id: ARZ-7
title: >-
  Anchor ranges on deploys and tag them safely: deploy tags, endpoints and store
  build numbers
status: To Do
assignee: []
created_date: '2026-12-04T17:13:00Z'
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
<!-- AC:END -->
