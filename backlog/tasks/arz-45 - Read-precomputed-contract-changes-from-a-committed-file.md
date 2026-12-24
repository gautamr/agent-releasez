---
id: ARZ-45
title: Read precomputed contract changes from a committed file
status: Done
assignee:
  - '@claude'
created_date: '2026-12-23T20:50:00Z'
updated_date: '2026-12-24T02:19:00Z'
labels: []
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
- [x] #1 A component can name a committed JSON file of contract changes, each with id, impact (breaking or compatible), level, operation, text and spec; a file that breaks the shape is config-invalid or facts-invalid naming the item (unit and command tests)
- [x] #2 Each item cites the commits of the range that changed the files it names, and arz check gates every line that mentions it as for oasdiff's changes (command test)
- [x] #3 The facts record where contract changes came from (oasdiff or the file) (schema test)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Decisions taken with the recommended defaults, as the owner asked on 2026-12-23 to finish ARZ-36 and ARZ-44 to ARZ-46: (1) a component names the file with contract_changes, a repository-relative path; it cannot be combined with openapi (config-invalid), and version_rule = contract accepts either. (2) The file is read from git at the range's to commit, never from the working tree; a path that is not a file there is config-invalid. (3) Its changes count only when a commit of the range changed the file; otherwise the release has no contract changes, so the changes of an earlier release are never repeated. (4) Shape: {"changes": [{id, impact, level, operation (string or null), text, spec, paths (optional list of repository-relative files)}]}, unknown keys refused, impact must agree with level as for oasdiff (breaking for error and warning, compatible for info), text cleaned; a file that breaks it is config-invalid naming the item by index and id. (5) Each item cites the range's commits that changed a file it names, or that changed the changes file when it names none. (6) The facts record the source in a new optional top-level field contract_changes ({path, blob} or null), within schema_version 1; oasdiff does not run and is absent from tools. (7) The implicit contract hint lists the changes file when an item is breaking.

Evidence (2026-12-23):
- Tests first: contract.rs a_changes_file_gives_items_citing_the_commits_of_their_files and a_changes_file_that_breaks_the_shape_names_the_item; config.rs contract_changes_names_one_committed_file; command tests in crates/arz/tests/contract.rs: contract_changes_come_from_a_committed_file, a_wrong_or_missing_changes_file_is_config_invalid, arz_check_gates_changes_from_a_committed_file.
- AC1: config key, shape and errors (config-invalid, exit 2, naming changes[i] and the id, never other values): unit and command tests pass.
- AC2: items cite the commits that changed their paths or the changes file; the rendered integrators note passes arz check, and quoting a change's text while citing another commit is unsupported-deployed (command test).
- AC3: facts.contract_changes {path, blob} recorded, oasdiff absent from tools; schema snapshot fixtures/expected/schema-v1.json updated (contract_changes object or null, default null).
- mise run test exit 0 (313 tests); mise run lint exit 0; mise run rust:ci exit 0 (no new dependency).

Review fixes (2026-12-23):
- Architect and security reviews both found one BLOCKER: errors built from serde's text could repeat crafted values (terminal escapes, fake annotations). The file is now checked by arz's own rules with fixed messages that never repeat a value (unit test with an escape-laden key, value, id, text and operation).
- Security SHOULDs taken: id and spec are 1-100 of [A-Za-z0-9._-]; operation is null or one line up to 200; text one line up to 1000; paths must lie inside the component's path; at most 1 MiB and 1000 changes.
- Architect SHOULDs taken: the file is read and checked in locate, with git only, so a wrong file is exit 2 before git-cliff is looked for (command test with a PATH holding only git); arz version's contract rule reads the file (major bump; no-release names the file; command test); SPEC 4.1 and usage say the file must list every change since the last release and that a range ending before the file existed is config-invalid; SPEC 2.4, 3.2 and 4.2 tables mention the file; a facts file without contract_changes still reads (unit test).
- Left for the owner: warning or combining when a range rewrites the file more than once (ARZ-48); repeated JSON keys keep the last (documented).
- mise run test exit 0 (315 tests); mise run lint exit 0; mise run rust:ci exit 0.

Landed on main as f6cfc44 (PR #13, merged 2026-12-24) after all six required checks passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A component may name contract_changes, a committed JSON file of precomputed contract changes, instead of openapi. arz reads it from git at the to-commit with the usage checks, before any tool; checks it with fixed messages that never repeat its values (shape, names, one-line text, paths inside the component, 1 MiB and 1000 changes); counts it only when the range changed it; and cites each change's commits by its paths or the file. Facts record contract_changes {path, blob}; arz version's contract rule reads it. Checks: mise run lint 0, mise run test 0 (315), mise run rust:ci 0. Open: ARZ-48 (a range that rewrites the file twice).
<!-- SECTION:FINAL_SUMMARY:END -->
