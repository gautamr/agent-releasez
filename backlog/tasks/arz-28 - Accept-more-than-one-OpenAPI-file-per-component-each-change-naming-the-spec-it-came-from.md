---
id: ARZ-28
title: >-
  Accept more than one OpenAPI file per component, each change naming the spec
  it came from
status: To Do
assignee: []
created_date: '2026-12-22T15:41:00Z'
updated_date: '2026-12-22T15:42:00Z'
labels: []
dependencies: []
priority: high
type: feature
ordinal: 27000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A component's API can be described by several OpenAPI files, for example one for the mobile and web apps and one for an admin panel, or one per audience (customer, shop, operations). ARZ-5 plans one openapi path per component. Let the key take a list, run oasdiff per file between the two refs, and tag each contract change with its spec name (the file stem), so notes and the next-version calculation can say which audience a change affects. Needed by the next-version card. JSON and YAML specs both.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 openapi accepts a string or a list of paths; a list of one behaves exactly like the string (config test)
- [ ] #2 Each contract change in the facts carries spec, the file stem of the OpenAPI file it came from (fixture with two specs)
- [ ] #3 A file present at one ref and absent at the other is reported per file (added or removed spec), never as a failure of the whole contract section (fixture test)
- [ ] #4 A file that fails to load at one ref names that file and ref in the problem, and the other files are still compared (fixture test)
<!-- AC:END -->
