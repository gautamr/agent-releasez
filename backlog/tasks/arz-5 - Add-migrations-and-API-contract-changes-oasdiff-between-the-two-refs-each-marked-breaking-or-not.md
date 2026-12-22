---
id: ARZ-5
title: >-
  Add migrations and API contract changes: oasdiff between the two refs, each
  marked breaking or not
status: Done
assignee:
  - '@backend-engineer'
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-22T18:24:00Z'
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
- [x] #1 Migrations added in the range appear in the facts (fixture, command test)
- [x] #2 Contract changes between the two refs appear with Impact breaking or compatible, and the facts say plainly when none could be produced (fixtures with and without an OpenAPI file)
- [x] #3 A path hint in the configuration marks the affected items as action required without any model (test)
- [x] #4 oasdiff runs through arz-io as a pinned binary with an argument array, never a shell string (code review)
- [x] #5 A missing oasdiff or one at another version than the pin is reported with an exit code for the surroundings, never skipped silently (command test)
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

22 Dec, implementation (branch feat/arz-5-contract-migrations, commit 6bf9e58):
- arz-core: path_glob.rs (gitignore-style, anchored; segments matched with tag_glob), contract.rs (oasdiff JSON levels 3/2/1 to error/warning/info, impact, operation "METHOD /path", repository-relative sources, cleaned text; items cite the range commits that changed the source files), consumers.rs (migration_items; configured hints matched on component commits' changed files; implicit contract and migrations hints with fixed action text; ordered by hint), git_output::tree_entry, config reserves the hint names contract and migrations and refuses duplicate hint names, facts::tools(cliff_ran, oasdiff_ran).
- arz-io: oasdiff.rs (Oasdiff::pinned, changelog as an argument array: changelog --format json --allow-external-refs=false --stability-level beta --config <empty scratch file> <from>:<path> <to>:<path>), Git::entry_at.
- arz: delta.rs prepares the contract from git before git-cliff is looked for (a non-file path is config-invalid), checks oasdiff only when the file is at both ends, and gathers the three kinds; refuse_unbuilt_kinds removed.
- Checked on oasdiff 1.38.0: --allow-external-refs exists; a URL $ref exits 123; a relative $ref to another file at the same git revision resolves; without --config a repository .oasdiff.yaml is read (format: text changed the output), hence the empty --config.
- Fixture fixtures/repos/contract.sh with a hostile .oasdiff.yaml; snapshot fixtures/expected/contract-v1.0.0..v1.1.0.json reviewed by hand.
- CI: the rust job's mise install_args gain github:oasdiff/oasdiff (needs owner approval: CI change).
Evidence:
- Tests first: cargo test -p arz --test contract failed 9/9 before the code (config-unsupported).
- mise run lint: exit 0. mise run test: all pass (arz-core 116 unit and 12 doc tests, arz contract 9, facts 49, notes 7, laws). mise run rust:ci: exit 0 (deny: advisories, bans, licenses, sources ok; audit clean). mise run workflows:lint: actionlint and zizmor, no findings.
- AC #1: migrations_added_in_the_range_appear_in_the_facts and the snapshot. AC #2: contract_changes_are_marked_breaking_or_compatible, an_openapi_file_missing_at_one_ref_is_no_openapi_file. AC #3: path_hints_mark_the_affected_items_as_action_required plus consumers unit tests. AC #4: crates/arz-io/src/oasdiff.rs uses process::run with an argument array (fresh-context reviews running). AC #5: an_oasdiff_at_another_version_exits_3, a_missing_oasdiff_exits_3; also a_contract_that_does_not_load_exits_3_naming_the_file.

22 Dec, reviews (fresh context: architect-review and security-reviewer, both no blockers) and what was done:
- Fixed: file names from the repository are cleaned before they enter migrations and consumers (unit test file_names_from_the_repository_are_cleaned); path and tag globs memoised, polynomial time (tests many_stars_take_polynomial_time, many_double_stars_take_polynomial_time); a glob that matches a folder matches what is inside it, anchored at the root (SPEC §3.1; command test migrations_globs_may_name_a_folder_or_start_with_a_wildcard); external $refs (URL, file URL, absolute path) refused with exit 3 and nothing from the outside file in the output (command test a_contract_with_an_external_ref_is_refused; a ../ ref resolves inside the git tree); unchanged contract is produced with [] (test an_unchanged_contract_is_produced_with_no_changes; oasdiff prints []); the openapi path check runs before the board and the tools, oasdiff is checked beside git-cliff (test an_openapi_path_that_is_a_folder_is_a_usage_error_before_any_tool); contract order made total (level, then commits); non-UTF-8 changed paths matched as cleaned text; render then check round trip on the contract facts for every audience (test notes_rendered_from_the_contract_facts_pass_the_check); SPEC states that commits are attributed per file.
- Follow-ups: ARZ-30 (time and output limits for tools, discovered); checksum pinning of the oasdiff download added as a comment to ARZ-21.
- Evidence after the fixes: mise run rust:ci exit 0 (arz-core 120 unit and 12 doc tests, contract 14, facts 49, notes 7, laws 2+1+1, deny ok, audit clean); mise run workflows:lint no findings. The schema snapshot is unchanged.
- Open: the CI change (.github/workflows/ci.yml installs github:oasdiff/oasdiff) needs the owner's approval, and a green run on ubuntu and macos.

22 Dec: the owner approved the CI change (oasdiff in the rust job install_args) and the push and pull request.

Merged to main by the owner on 2026-12-22 (PR #1, rebase merge, with ARZ-28 merged into it as PR #2); all six required checks passed, macOS included.
<!-- SECTION:NOTES:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: @architect
created: 2026-12-05T01:36:00Z

---

After the first version's check-in (decision-2, owner 2026-12-05): not built until the owner has used ARZ-2, 3, 4, 6 and 9 on real sprints.

---
<!-- COMMENTS:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Migrations, API contract changes and path hints now appear in the facts (PR https://github.com/gautamr/agent-releasez/pull/1, branch feat/arz-5-contract-migrations).
- arz-core: path_glob (gitignore-style, anchored, folder matches its contents, polynomial), contract (oasdiff JSON to ContractItems, impact from level, commits from source files), consumers (configured and implicit hints, migration filter), reserved hint names.
- arz-io: Oasdiff capability with the pinned 1.38.0, an argument array, external refs refused, explicit beta stability, empty --config; Git::entry_at.
- arz: delta.rs locates the contract before the board and tools, checks oasdiff only when the file is at both ends.
- Fixture contract.sh and snapshot; 14 command tests; CI installs oasdiff (owner approved).
Checks: mise run rust:ci exit 0; mise run workflows:lint no findings; architect and security reviews, no blockers, findings fixed.
Left: CI on GitHub for both OSes; ARZ-30 (tool limits); ARZ-21 comment (oasdiff checksum). ARZ-28 extends openapi to several files on top of this.
<!-- SECTION:FINAL_SUMMARY:END -->
