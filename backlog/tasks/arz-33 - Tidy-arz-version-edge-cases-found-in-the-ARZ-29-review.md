---
id: ARZ-33
title: Tidy arz version edge cases found in the ARZ-29 review
status: To Do
assignee: []
created_date: '2026-12-22T18:23:00Z'
labels:
  - discovered
milestone: m-0
dependencies:
  - ARZ-29
priority: low
type: task
ordinal: 32000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the ARZ-29 architecture review (22 Dec). Three small gaps: --first-release prints the initial version with no warning, so a flag left in a workflow hides tags that were not fetched; the 1.x WARN case asserts only the version, not that the change was a WARN; Version::next can produce a ten-digit part, which of_tag refuses on the next run. Relies on ARZ-29.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 arz version --first-release in a clone without tags warns that it took the run for a first release (command test)
- [ ] #2 The 1.x WARN fixture case asserts the change id and level that decided the bump (command test)
- [ ] #3 A bump that would give a part of ten digits is a clear error, not a version arz cannot read back (unit test)
<!-- AC:END -->
