---
id: ARZ-32
title: Warn when a configured OpenAPI file is at neither end of the range
status: To Do
assignee: []
created_date: '2026-12-22T17:44:00Z'
updated_date: '2026-12-24T15:44:00Z'
labels:
  - discovered
  - needs:owner-approval
milestone: m-0
dependencies:
  - ARZ-28
priority: medium
type: feature
ordinal: 31000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the ARZ-28 architecture review (22 Dec). A configured openapi file that is at neither ref gives no contract items and no message, so a typo in .arz.toml silently drops a spec: the understatement ARZ-28 avoids for files that fail to load. Owner question: a warning (the facts stay as they are, exit 0) or a usage error, and which stable problem code (SPEC §7.2). Relies on ARZ-28.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A run whose configured openapi file is at neither ref reports a problem naming the file and both refs (command test)
- [ ] #2 The facts are byte-identical with and without the problem (command test)
- [ ] #3 SPEC §4.1 and §7.2 state the rule and the code
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Done by ARZ-52 (owner, 2026-12-24): a configured openapi file at neither end is openapi-missing, a warning in arz facts and arz version and, for a file never committed, an error in arz check-commits. Archived as covered there.
<!-- SECTION:NOTES:END -->
