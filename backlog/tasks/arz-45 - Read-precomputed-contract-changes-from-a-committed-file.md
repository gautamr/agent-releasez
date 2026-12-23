---
id: ARZ-45
title: Read precomputed contract changes from a committed file
status: To Do
assignee: []
created_date: '2026-12-23T20:50:00Z'
labels:
  - needs:owner-approval
dependencies: []
priority: medium
type: feature
ordinal: 43000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Precomputed contract changes. When the API description file is generated at build time and not committed, the contract kind cannot be used: oasdiff needs the file at both refs. Let a component name a committed JSON file of precomputed changes. Each item has id, impact (breaking or compatible), level, operation, text and spec, and cites the commits that changed named files, so arz check can still gate every line. The project's workaround writes such items into the facts file itself before arz write runs.

Requested 2026-12-23 by a project that pins arz c666980. The file is repository content, so it is untrusted and parsed strictly at the boundary; how it is read at the two refs and which commits it cites are decisions for the plan and the owner.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A component can name a committed JSON file of contract changes, each with id, impact (breaking or compatible), level, operation, text and spec; a file that breaks the shape is config-invalid or facts-invalid naming the item (unit and command tests)
- [ ] #2 Each item cites the commits of the range that changed the files it names, and arz check gates every line that mentions it as for oasdiff's changes (command test)
- [ ] #3 The facts record where contract changes came from (oasdiff or the file) (schema test)
<!-- AC:END -->
