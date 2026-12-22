---
id: ARZ-28
title: >-
  Accept more than one OpenAPI file per component, each change naming the spec
  it came from
status: Done
assignee:
  - '@backend-engineer'
created_date: '2026-12-22T15:41:00Z'
updated_date: '2026-12-22T18:24:00Z'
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
- [x] #1 openapi accepts a string or a list of paths; a list of one behaves exactly like the string (config test)
- [x] #2 Each contract change in the facts carries spec, the file stem of the OpenAPI file it came from (fixture with two specs)
- [x] #3 A file present at one ref and absent at the other is reported per file (added or removed spec), never as a failure of the whole contract section (fixture test)
- [x] #4 A file that fails to load at one ref names that file and ref in the problem, and the other files are still compared (fixture test)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Approved by the owner 2026-12-22 ("yes"), with three decisions:
(1) a spec present at one end only is a produced item, spec-added (compatible, info) or spec-removed (breaking, error), citing the commits that added or removed it; no-openapi-file only when no configured file is at either end; the single-file case follows (AC #1).
(2) a spec that fails to load is named with its file and ref; every other spec is still compared and every failure reported; the run then exits 3 and writes no facts.
(3) spec is the file stem; two files with the same stem in one component are a usage error.
Plan: tests first (config: string vs list of one, duplicates, empty list; fixture contract.sh gains api/admin.json; command tests for spec on items, added and removed specs, one broken spec of two, a list of one gives the same bytes); ContractItem.spec as a new optional field (serde default), schema snapshot updated; contract::items takes the spec, spec_items for added and removed; order operation, id, text, spec, level, commits; Oasdiff::changelog tells load failures apart; delta.rs locates every file, compares those at both ends, adds spec items, reports all load failures together; the implicit contract hint lists the files with breaking changes; SPEC §3.1, §4.1, §4.2 and usage.md.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Tests first: the new config test and contract command tests failed (an openapi list did not parse) before the code changed.
Evidence, all from mise run rust:ci (exit 0): arz-core 126 unit tests, contract 16, facts 49, notes 7, laws; deny reports advisories, bans, licenses and sources ok; mise run workflows:lint has no findings; mise run lint exits 0.
AC #1: config::tests::openapi_takes_a_string_or_a_list (the string and a list of one give equal configs) and contract::a_list_of_one_spec_behaves_like_the_string (same kinds in the facts); rule_breaking_values_are_refused covers an empty list, a file named twice, two files sharing a stem, and a non-string.
AC #2: contract::contract_changes_are_marked_breaking_or_compatible_with_their_spec (YAML openapi and JSON admin in the fixture); the snapshot fixtures/expected/contract-v1.0.0..v1.1.0.json was regenerated and reviewed by hand (diff: the new admin commit, spec on every item, the admin endpoint-added item); core test the_same_change_in_two_specs_is_ordered_by_spec.
AC #3: contract::a_spec_at_one_end_only_is_added_or_removed (v1.1.0..v1.2.0: partner spec-added, openapi spec-removed, section produced, admin still compared); no_configured_spec_at_either_end_is_no_openapi_file.
AC #4: contract::a_spec_that_does_not_load_names_the_file_and_ref_and_the_others_are_compared (broken-1..broken-2: openapi.yaml at broken-1 and admin.json at broken-2 both reported, exit 3, no facts written); core test a_load_failure_names_its_end.
Decided alone: facts::run returns Failed(Vec<Problem>) so several problems reach the result; the schema snapshot gains the optional spec field (serde default, so facts written before still read).

Reviews (fresh context, 22 Dec): security-reviewer and architect-review, no blockers.
Fixed: spec names from items() are cleaned like one_end_item's; the no-openapi-file note text and Reason doc (schema snapshot regenerated) say no configured file is at either end; SPEC_EXAMPLE uses the list form and the test asserts it; the external-ref test configures only openapi.yaml; a file at both ends without a checked oasdiff is an internal error instead of no items; SPEC §4.1 and §4.2 state how a load failure is recognised and the full contract order; usage.md and research.md say oasdiff is needed only for a file at both ends.
Follow-ups: ARZ-31 (notes name the spec), ARZ-32 (a configured file at neither end, owner question). Left as is: Failed is built only with problems; the failed-end prefix must be rechecked when oasdiff is bumped (the AC #4 command test catches a rewording).
After the fixes: mise run rust:ci exit 0.

Merged to main by the owner on 2026-12-22: PR #2 into the ARZ-5 branch, then PR #1 into main; all six required checks passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A component can name several OpenAPI files; each contract change names its spec. openapi takes a path or a list (a list of one is the string); duplicate files, shared stems and an empty list are config-invalid. Each file at both ends is compared with oasdiff; a file at one end only is a spec-added (compatible) or spec-removed (breaking) item; no-openapi-file only when no file is at either end. A file that fails to load is named with its ref, the others are still compared, and the run exits 3 with every failure and no facts. The implicit contract hint lists the files with breaking changes. Checks: mise run rust:ci exit 0, workflows:lint no findings, architect and security reviews without blockers, their findings fixed. Left: ARZ-31, ARZ-32; ARZ-5 and ARZ-28 should ship together, as ARZ-28 changes what no-openapi-file means.
<!-- SECTION:FINAL_SUMMARY:END -->
