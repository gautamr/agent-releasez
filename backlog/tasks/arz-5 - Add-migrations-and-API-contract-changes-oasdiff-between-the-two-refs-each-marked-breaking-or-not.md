---
id: ARZ-5
title: >-
  Add migrations and API contract changes: oasdiff between the two refs, each
  marked breaking or not
status: In Progress
assignee:
  - '@backend-engineer'
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-22T15:47:00Z'
labels: []
milestone: m-0
dependencies:
  - ARZ-3
priority: medium
type: feature
ordinal: 5000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Two delta kinds that matter most to consumers. Migrations added under a configured folder; API contract changes from the OpenAPI files at both refs through the pinned oasdiff (1.38.0, the gr-api-design pin), each marked with Impact (Compatible < Breaking). Path hints in the configuration flag the affected items as action required, with no model.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Migrations added in the range appear in the facts (fixture, command test)
- [ ] #2 Contract changes between the two refs appear with Impact breaking or compatible, and the facts say plainly when none could be produced (fixtures with and without an OpenAPI file)
- [ ] #3 A path hint in the configuration marks the affected items as action required without any model (test)
- [ ] #4 oasdiff runs through arz-io as a pinned binary with an argument array, never a shell string (code review)
- [ ] #5 A missing oasdiff or one at another version than the pin is reported with an exit code for the surroundings, never skipped silently (command test)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Approved by the owner 2026-12-22 ("Start the plan"), with the recommendations: the decision-2 hold on ARZ-5 is lifted; oasdiff runs with --stability-level beta explicitly (SPEC §10 answered).
1. Tests first: fixtures/repos/contract.sh (openapi.yaml with ERR, WARN and INFO changes between v1.0.0 and v1.1.0, a migration under db/migrations/, a hinted file, a tag without openapi.yaml), snapshot fixtures/expected/contract-v1.0.0..v1.1.0.json, command tests (no-openapi-file, tool-missing, tool-version, unloadable spec exits 3), core unit tests (oasdiff JSON parse, path glob, hints and implicit consumers).
2. arz-core: contract.rs parses oasdiff JSON into ContractItems in canonical order and holds the pinned VERSION; path_glob.rs (gitignore-style); consumers from configured and implicit hints.
3. arz-io: oasdiff.rs, Oasdiff::pinned and changelog with an argument array: changelog --format json --allow-external-refs=false --stability-level beta --config <empty scratch file> <from>:<path> <to>:<path>; never --fetch, --fail-on or --open. Presence of the file at each ref checked with git first (absent: no-openapi-file).
4. Migrations from added_files filtered by the core glob; contract commits are the component's range commits that changed the file.
5. crates/arz/src/facts.rs: drop refuse_unbuilt_kinds, wire migrations, contract, consumers; tools.oasdiff only when it ran.
6. Docs: SPEC §3.1, §4.1/4.2, §10; research.md; usage.md; fixtures README.
7. Verify: mise run lint, mise run test, mise run rust:ci; fresh-context architect-review; PR.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ARZ-1 plan (docs/SPEC.md, docs/research.md, decision-1 proposed): run 'oasdiff changelog --format json <from-commit>:<path> <to-commit>:<path>' with full commit ids so relative $refs resolve; never --fetch, never --fail-on (docs/research.md#oasdiff). ERR and WARN map to Impact::Breaking, INFO to Compatible; the facts keep the level. A file absent at one ref is the unavailable reason no-openapi-file; another load failure (exit 102) exits 3. The pin stays 1.38.0 (gr-api-design) although 1.41.0 is newest. Open for this task: oasdiff's default beta stability threshold silently excludes draft and alpha endpoints; decide whether the facts say so. Migrations and the implicit contract and migrations hints are SPEC §3.2.

ARZ-1 review follow-up (supersedes the earlier ARZ-1 note where they differ): refuse external $refs (--allow-external-refs=false, documented in oasdiff v1.41.0; check it exists in the 1.38.0 pin) so an untrusted contract cannot make oasdiff fetch a URL. The stability-threshold question is listed in SPEC §10 for this task.

22 Dec: now on the critical path. ARZ-28 extends the openapi key to several files per component, and ARZ-29 (arz version) computes the next release version from these contract changes; both depend on this card. oasdiff's breaking, may-break (warning) and compatible levels are what ARZ-29's contract rule reads, so keep the level in the facts.
<!-- SECTION:NOTES:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: @architect
created: 2026-12-05T01:36:00Z

---

After the first version's check-in (decision-2, owner 2026-12-05): not built until the owner has used ARZ-2, 3, 4, 6 and 9 on real sprints.

---
<!-- COMMENTS:END -->
