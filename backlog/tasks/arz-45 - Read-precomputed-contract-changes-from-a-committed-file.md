---
id: ARZ-45
title: Read precomputed contract changes from a committed file
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-23T20:50:00Z'
updated_date: '2026-12-23T21:39:00Z'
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
- [ ] #1 A component can name a committed JSON file of contract changes, each with id, impact (breaking or compatible), level, operation, text and spec; a file that breaks the shape is config-invalid or facts-invalid naming the item (unit and command tests)
- [ ] #2 Each item cites the commits of the range that changed the files it names, and arz check gates every line that mentions it as for oasdiff's changes (command test)
- [ ] #3 The facts record where contract changes came from (oasdiff or the file) (schema test)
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
<!-- SECTION:NOTES:END -->
