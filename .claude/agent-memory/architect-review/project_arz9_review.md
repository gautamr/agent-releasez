---
name: arz9-release-sprint-review
description: ARZ-9 (--release/--sprint, commit 96cf86b) review on 2026-12-11 — no blocker, six SHOULDs; what to re-check on a follow-up review
metadata:
  type: project
---

ARZ-9 review (2026-12-11, commit 96cf86b on feat/arz-9-release-sprint): verdict was approve with follow-ups, no BLOCKER.

Open SHOULDs at review time:
1. AC #1 fixture (fixtures/repos/sprints.sh) puts the midnight commit and its release in the same sprint, so a date-window resolver would also pass; needs a sprint close between commit and release.
2. Release and sprint over the same commits share the facts path; SPEC §2.3 says "only source differs" but range.from/to.ref differ too and are rendered and citable.
3. SPEC §2.3 says a side-branch release gives a diverged range; describe from `<tag>^` always yields an ancestor (linear), and a merged hotfix release's commits repeat in the next release. release_law.rs never tags side commits.
4. Glob mismatch is checked only after the tag resolves (git tag --list), so a shallow clone gives exit 3 before the usage error (SPEC §7.1 wants 2).
5. No command test for shallow-history / tags-missing with --release or --sprint.
6. `git tag --list` honours repo-local `column.ui=always`; needs `--no-column`.

**Why:** a later review of the ARZ-9 follow-ups should check these specific items rather than re-derive them.
**How to apply:** on a re-review, verify each item against current code; drop this memory once they are resolved. Related: [[review-environment-no-shell]].
