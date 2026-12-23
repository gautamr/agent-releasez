---
id: ARZ-49
title: Check that a note mentions every breaking contract change
status: To Do
assignee: []
created_date: '2026-12-23T22:11:00Z'
labels:
  - discovered
  - area:check
  - needs:owner-approval
dependencies:
  - ARZ-46
priority: medium
ordinal: 46000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by the ARZ-46 security review. arz check enforces citations, quoted spans, links and deployed claims, but not completeness: configured writer instructions (or a model) can leave a breaking contract change out of the integrators note, and an uncited-claim-free note such as 'No breaking changes' with a citation passes. Proposal: for the integrators audience (or any note when the facts hold breaking contract items), require each breaking item to be cited by at least one line, as a new rejected code. Needs an owner decision on which audiences and whether it is an error or a warning.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A note for the chosen audiences that cites no line for a breaking contract change in the facts gets the chosen problem code (unit and command tests); SPEC 6.1 states the rule
<!-- AC:END -->
