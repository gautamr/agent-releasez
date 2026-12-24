---
id: ARZ-50
title: >-
  Remove contract_changes: contract changes come from committed OpenAPI files
  only
status: Done
assignee:
  - '@claude'
created_date: '2026-12-24T05:30:00Z'
updated_date: '2026-12-24T05:39:00Z'
labels:
  - area:contract
dependencies: []
priority: high
type: chore
ordinal: 47000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Owner decision 2026-12-24: commits and committed OpenAPI files are the sources of truth. contract_changes (ARZ-45) trusted a file of precomputed changes written by a project's own tool; it is no more truthful than a commit message, read only at the to-commit, and lost changes when rewritten twice in a range (ARZ-48). No release ever shipped it (no tags, no releases), so the facts key can go within schema version 1. A project that used it commits its generated OpenAPI file and sets openapi.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A configuration that sets components.<name>.contract_changes is config-invalid (exit 2) with a message saying to commit the OpenAPI file and set openapi (command test)
- [x] #2 The facts no longer have a contract_changes key; the schema snapshot and facts snapshots drop it (snapshot tests)
- [x] #3 SPEC and usage.md describe one source of contract changes, oasdiff over committed openapi files; the contract_changes text is gone (doc check)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Evidence (2026-12-24):
- Removed by reverting the ARZ-45 code (2b14a28, c53224d) on top of main; the ARZ-45 task file is left as the record.
- AC #1: config.rs contract_changes_is_refused_with_what_to_do_instead (unit) and tests/contract.rs contract_changes_is_refused_with_what_to_do_instead (command: exit 2, config-invalid, "commit the OpenAPI file").
- AC #2: the facts snapshots and fixtures/expected/schema-v1.json no longer have contract_changes; the snapshot tests pass. No tag or release ever shipped the key.
- AC #3: SPEC 2.4, 3.1, 4.1 and 4.2 and usage.md lost the contract_changes text; SPEC 4.1 and usage now say committed OpenAPI files are the only source of contract changes.
- ARZ-48 archived (won't do). Follow-ups filed for the owner's yes: ARZ-51 (require Conventional Commit messages), ARZ-52 (require committed, valid OpenAPI files).
- mise run test exit 0 (316 tests); mise run lint exit 0; mise run rust:ci exit 0.

Landed on main as f01ac9b (PR #16, merged 2026-12-24) after all six required checks passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
contract_changes is removed: contract changes come only from oasdiff over committed OpenAPI files. A configuration that still sets it is config-invalid and says to commit the OpenAPI file and set openapi. The facts and schema lose the key (never released). Checks: lint 0, test 0 (316), rust:ci 0. Next: ARZ-51 and ARZ-52 need the owner's yes.
<!-- SECTION:FINAL_SUMMARY:END -->
