---
id: ARZ-3
title: >-
  Write the facts file with a documented, versioned JSON schema: arz facts and
  arz schema
status: Done
assignee:
  - '@claude'
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-09T17:09:00Z'
labels: []
milestone: m-0
dependencies:
  - ARZ-2
priority: high
type: feature
ordinal: 3000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The facts file is the only input every writer sees, so it carries its own schema version and can move to its own repository with the core. Commits, delivery state per change (committed, pushed, deployed) and the kinds that could not be produced are recorded explicitly.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 arz facts writes the facts file for a range and component; arz schema prints its JSON schema with a version field (command tests)
- [x] #2 parse(print(f)) = f for generated facts (property test)
- [x] #3 Fact sets merge as a join-semilattice keyed by commit, task and decision id, with entries for one key merged by their own structure (law tests)
- [x] #4 The workspace has no dependency on a model provider (cargo tree check recorded in the notes)
- [x] #5 A delta kind that could not be produced appears in the facts with the reason, never omitted (test)
- [x] #6 The facts file holds no time read from the clock, no absolute path, no local time zone or locale (test); every time in it comes from git and is written in UTC
- [x] #7 --format json prints a machine-readable result of the run (paths written, counts, kinds not produced) that a workflow can read (command test)
- [x] #8 --result <path> writes the JSON result of SPEC §7.2 whatever --format is, and a panic is caught and exits 5 (command tests, SPEC §7.1)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Core (arz-core):
1. facts.rs: complete schema v1 (SPEC §4.2) with Serialize and Deserialize: range.pushed, board, End.source and Delivery as closed enums, Kind as status produced | unavailable{reason} flattened before items, every item type (commits gain tasks and delivery; tasks, decisions, migrations, contract, consumers typed now so the schema is whole). Facts::parse checks schema_version (another version: facts-invalid, exit 2, naming both) and that an unavailable kind has no items.
2. schema: JSON Schema draft 2020-12 derived from the types with schemars 1.2.3 (MIT), so it cannot drift; snapshot fixtures/expected/schema-v1.json, reviewed on change.
3. fact_set.rs: FactSet keyed by commit, task and decision id; merge = union, an entry for one key merged as a product of its parts (Delivery join, id lists union, on_board or, fixed fields by max); proptest laws (associative, commutative, idempotent, empty identity) and a fixture test facts(a..c) = facts(a..b) ⊕ facts(b..c); algebra.md row.
4. result.rs: the JSON result of §7.2 (result_version 1) and the github annotation encoding.
IO and binary:
5. range.pushed: the configured pushed ref resolved; part of the shallow check; unresolved: pushed-missing, exit 3 with the fetch; delivery pushed for range commits reachable from it, else committed.
6. Kinds: without board, tasks and decisions unavailable not-configured; without migrations or openapi, those not-configured; consumers produced. A configured board, openapi, migrations or hints is config-unsupported (exit 2) naming ARZ-4 or ARZ-5, so facts never claim a kind arz cannot yet build; SPEC §3.1 says so.
7. arz facts --format text|json|github and --result <path>; arz schema; a panic hook maps to exit 5; exit precedence 5,2,3,4,1,0.
Tests first: core unit and property tests, command tests per criterion, snapshots updated after review, two runs at different paths, TZ and LC_ALL give the same bytes and hold neither path.
AC4: cargo tree recorded in notes.
Risks: schemars output for flattened tagged enums; snapshot churn (all three expected files change).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ARZ-1 plan (docs/SPEC.md, docs/research.md, decision-1 proposed): the facts file's schema version 1 is SPEC §4.2 (fields, key order, canonical item order, UTC times, versioning rule); arz schema prints it as JSON Schema draft 2020-12. Exit codes are SPEC §7.1 and the result shapes SPEC §7.2. Added AC #8: --result <path> writes the JSON result whatever --format is, and a panic exits 5. A missing or wrong-version tool exits 3 rather than producing an unavailable kind (SPEC §4.1), so facts never differ between a terminal and a runner.

ARZ-1 review follow-up (supersedes the earlier ARZ-1 note where they differ): schema changes after review: range.pushed (explicit configured ref, never inferred from remote refs), cliff (path and blob), commit.group, object ids 40 or 64 hex, Cc and Cf characters replaced with U+FFFD before entering the facts, exit-code precedence 5,2,3,4,1,0 and facts-invalid as exit 2 (SPEC §4.2, §7.1).

Evidence 2026-12-09 (commit on arz-3-facts-file):
- AC1: command tests schema_prints_the_reviewed_json_schema, kinds_not_produced_appear_with_their_reason and the three snapshot tests; arz schema output is fixtures/expected/schema-v1.json.
- AC2: proptest facts_round_trip_through_their_json over generated facts files (arbitrary.rs, every kind and field); every_snapshot_reads_back_to_the_same_bytes.
- AC3: fact_set.rs proptests: associative, commutative, idempotent, empty identity, no commit moves back, canonical order; command test consecutive_ranges_merge_to_the_facts_of_the_whole_range (v1.0.0..v1.1.0~3 merged with v1.1.0~3..v1.1.0 equals v1.0.0..v1.1.0). algebra.md row added.
- AC4: cargo tree --workspace -e normal,build: anstream anstyle* arz arz-core arz-io clap* colorchoice dyn-clone heck is_terminal_polyfill itoa memchr proc-macro2 quote ref-cast* schemars* serde* serde_json serde_spanned strsim syn toml* unicode-ident utf8parse winnow zmij; grep for anthropic|openai|claude|llm|gemini|ollama|mistral|cohere|bedrock|vertex: 0 matches.
- AC5: kinds_not_produced_appear_with_their_reason; configuration for an unbuilt kind is config-unsupported (exit 2) naming ARZ-4 or ARZ-5 (SPEC §3.1).
- AC6: the_facts_hold_no_absolute_path_and_only_utc_git_times (TZ America/St_Johns, LC_ALL fr_FR) and the existing environment test; snapshots written at another path days earlier still match byte for byte.
- AC7: format_json_prints_the_result_of_the_run (8 keys in order, counts in kind order, unavailable list, empty stderr).
- AC8: result_writes_the_json_result_whatever_the_format (text and github, success and a usage failure); a_panic_becomes_an_internal_failure_that_exits_5 (unit test of the guard in main.rs: a command test would need a panic trigger in the shipped binary).
Also: pushed delivery and pushed-missing (exit 3, the fetch to run) command tests; --format github test.
mise run rust:ci: 109 tests passed, 0 failed; clippy -D warnings clean; cargo deny advisories/bans/licenses/sources ok; cargo audit clean. alz:check passed. Snapshot diffs reviewed: additive only (pushed, board, tasks, delivery, five kinds).

Review (architect-review, fresh context) of 8ca41db: no blocker; 6 SHOULD, 8 NIT. All acted on in 3d636ea:
- S1 range law narrowed to ids, commit fields and delivery; board-field ordering moved to ARZ-4 (note there).
- S2 schema requires every written field; unavailable kinds allow maxItems 0; no doctest code in descriptions.
- S3 whole dispatch guarded; AC #8 now has a command test a_panic_exits_5_with_an_internal_result via the debug-build-only hidden debug-panic command (absent from release builds).
- S4 --result accepts absolute paths (arz_io::write_file), no late usage error; SPEC §7.2.
- S5 SPEC §7.2 documents parser errors (exit 2, no result).
- S6 schemars intake: MIT; GREsau/schemars not archived, 1440 stars, last push 2026-10-12; crates.io 751M downloads (297M recent), 1.2.3 latest stable; licence passes cargo deny.
- NITs fixed: escaped refs in the shallow message, exhaustive outcome precedence, pushed validated in config, committed_at and version type checked on parse, Cargo.toml comment, hints case.
After fixes: mise run rust:ci 113 passed, 0 failed; clippy, deny, audit clean; alz:check passed.

Re-review of 3d636ea: approved, all eight criteria met, no blockers. Follow-ups done: the schema's required list skips fields with a default (room for later optional v1 fields; schema unchanged today); ARZ-4 notes the weaker-law case for tasks seen only in a..b. schemars intake: one maintainer in practice (633 commits, next has 4), OpenSSF Scorecard 4.5 (2026-12-07): fails the more-than-one-maintainer criterion, so ARZ-23 asks the owner to keep or replace it. The panic command test runs in debug builds only, which mise run test uses. SPEC §7.2 gained a paragraph on parser errors (exit 2, no result): a contract change for the owner to note.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
arz facts writes the complete facts file of schema version 1: every kind with status and reason, range.pushed and per-commit delivery from a configured pushed ref, board and commit tasks (empty until ARZ-4); closed sets are enums and Facts::parse reads files back, refusing other versions. arz schema prints the draft 2020-12 schema derived with schemars (snapshot fixtures/expected/schema-v1.json). FactSet merges as a join-semilattice with law tests and the fixture range law. --format text|json|github and --result (relative or absolute) report every run; a panic anywhere exits 5. Configuring board, openapi, migrations or hints is config-unsupported until ARZ-4/ARZ-5; pushed-missing exits 3 with the fetch. Checks: rust:ci 113 passed, clippy, deny, audit clean; alz:check passed; fresh-context review and re-review approved. Open: ARZ-23 (schemars intake, owner), board-field ordering in ARZ-4.
<!-- SECTION:FINAL_SUMMARY:END -->
