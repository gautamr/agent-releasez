---
name: arz3-facts-review
description: Findings of the 2026-12-09 fresh-context review and re-review of ARZ-3 (facts file, schema, JSON result); what is still open for ARZ-4 and ARZ-14
metadata:
  type: project
---

ARZ-3 review (2026-12-09, commit 8ca41db): no BLOCKER, six SHOULDs. Re-review of fix commit 3d636ea the same day: all resolved (S5 by a documented SPEC §7.2 exception for clap parse errors; S6 intake partly: maintainer count and Scorecard not recorded). Verdict: approve.

Still open, to check in later reviews:
- Board fields (task title/status/final_summary, decision status) merge by byte-order max; ARZ-4 notes promise last-writer-wins by board commit. LWW alone cannot make facts(a..c) = facts(a..b) ⊕ facts(b..c) hold for a task seen only in a..b (read at b, not c).
- facts.rs `as_written` schema transform marks every property required; after v1 is published, a new optional field (the only change the versioning rule allows) would be required too. It should skip fields that have a default.
- The AC #8 panic command test and the `debug-panic` command exist only under cfg(debug_assertions); a `cargo test --release` would drop the test without any warning.

**Why:** these are the residual risks after ARZ-3 merged.
**How to apply:** when reviewing ARZ-4, check the board-field merge and any new facts field against the transform; when reviewing ARZ-14, check `--result` (absolute paths are now allowed) and the clap-error exception. See [[arz1-plan-review]], [[review-environment-no-shell]].
