---
id: ARZ-31
title: Name the spec in notes when a component compares several OpenAPI files
status: To Do
assignee: []
created_date: '2026-12-22T17:44:00Z'
labels:
  - discovered
milestone: m-0
dependencies:
  - ARZ-28
priority: medium
type: feature
ordinal: 30000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the ARZ-28 architecture review (22 Dec). Since ARZ-28 every contract change in the facts carries spec, but crates/arz-core/src/render.rs never shows it, so the same change in two specs renders as two identical lines and a reader cannot tell which API changed. Out of scope: changing the facts. Relies on ARZ-28.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A note rendered from facts with the same change in two specs shows each line with its spec name (render unit test)
- [ ] #2 A component with one spec renders as before, with no spec name (render unit test and the existing snapshots unchanged)
- [ ] #3 Notes rendered from facts with spec pass arz check (command test)
<!-- AC:END -->
