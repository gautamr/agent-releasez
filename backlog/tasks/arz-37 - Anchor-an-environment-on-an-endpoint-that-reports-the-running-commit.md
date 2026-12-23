---
id: ARZ-37
title: Anchor an environment on an endpoint that reports the running commit
status: To Do
assignee: []
created_date: '2026-12-23T03:25:00Z'
labels:
  - discovered
  - needs:owner-approval
milestone: m-0
dependencies:
  - ARZ-7
priority: low
type: feature
ordinal: 36000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Split from ARZ-7 by the owner's decision D1 (23 Dec): ARZ-7 built the deploy-tag and build anchors; an environment configured with anchor = "endpoint" is accepted but arz facts --deploy refuses it with config-unsupported. This task reads the JSON at url over HTTPS and takes the full commit id in field (SPEC §3.3). The answer is untrusted: it must be a full commit id present in the clone, or arz exits 3 naming the URL and the value. An endpoint shows what runs and confirms no deploy, so its commits are never marked deployed. First decide how HTTPS is reached and record it: a TLS crate (ring and aws-lc-rs compile C, which affects the static musl builds of ARZ-10) or a pinned child process such as curl; the same choice serves ARZ-13. Relies on ARZ-7.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 arz facts --deploy <env> with an endpoint anchor resolves the to-end from the JSON field, source endpoint, its commits not deployed (command test against a local stub server)
- [ ] #2 An answer that is not a full commit id in the clone, or a failed request, exits 3 naming the URL and the value (command test)
- [ ] #3 The HTTPS choice is recorded as a decision and docs/research.md (review)
<!-- AC:END -->
