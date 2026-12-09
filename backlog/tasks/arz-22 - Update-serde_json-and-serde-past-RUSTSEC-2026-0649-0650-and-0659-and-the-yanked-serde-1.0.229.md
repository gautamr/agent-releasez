---
id: ARZ-22
title: >-
  Update serde_json and serde past RUSTSEC-2026-0649, -0650 and -0659 and the
  yanked serde 1.0.229
status: Done
assignee:
  - '@claude'
created_date: '2026-12-09T16:40:00Z'
updated_date: '2026-12-09T16:44:00Z'
labels:
  - severity:S3
  - discovered
milestone: m-0
dependencies: []
priority: high
type: bug
ordinal: 21000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found by ARZ-19 running mise run rust:ci on 2026-12-09: cargo deny fails on three advisories against serde_json 1.0.154 (RawValue from a map skips validation; parsing untrusted input can overflow the stack; a bool map key can produce a non-UTF-8 error) and on serde, serde_core and serde_derive 1.0.229 being yanked. S3: arz only writes JSON today, but ARZ-3 parses facts files and later tasks read JSON from tools. Fix: serde_json 1.0.157 and serde 1.0.230, raised as the workspace minimums so no resolution goes back.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Cargo.lock has serde_json 1.0.157 or later and serde, serde_core and serde_derive 1.0.230 or later, and the workspace minimums match (Cargo.toml)
- [x] #2 mise run rust:ci passes, including rust:deny and rust:audit (command output in notes)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
cargo update -p serde_json -p serde: serde, serde_core, serde_derive 1.0.229 -> 1.0.230; serde_json 1.0.154 -> 1.0.157. Workspace minimums raised to match. mise run rust:ci: 73 tests passed, 0 failed; rust:deny 'advisories ok, bans ok, licenses ok, sources ok'; rust:audit clean (1630 advisories, 74 crates). Fixture snapshots unchanged (command tests pass).

Fresh-context security review (with ARZ-19): approve; both criteria met.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
serde_json 1.0.154 -> 1.0.157 and serde/serde_core/serde_derive 1.0.229 -> 1.0.230, with workspace minimums raised. Clears RUSTSEC-2026-0649, -0650, -0659 and the yanked crates; rust:ci passes, 73 tests.
<!-- SECTION:FINAL_SUMMARY:END -->
