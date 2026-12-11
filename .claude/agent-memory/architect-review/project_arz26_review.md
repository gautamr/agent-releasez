---
name: arz26-since-release-review
description: ARZ-26 (--since-release, commit 80c838d) review on 2026-12-11: no blocker, four SHOULDs (merge-commit AC #4 gap, nearest vs latest, tagless exit code, shallow test gap)
metadata:
  type: project
---

ARZ-26 review (2026-12-11, commit 80c838d on feat/arz-26-since-release): verdict approve with follow-ups, no BLOCKER.

Open SHOULDs at review time:
1. AC #4 breaks when the next release is tagged on a merge commit whose merged branch carries a release tag: latest_release describes from the to-ref (all parents), previous_release from `<tag>^` (first parent only). Docs (SPEC §2.3, usage.md, README) promise "exactly the same commits".
2. "Latest release" in docs is describe's nearest (fewest commits), which picks an older tag when a longer tagged maintenance branch is merged; the unreleased note then lists released commits.
3. A `--no-tags` clone gives exit 2 ref-not-found, while --release/--sprint give 3 tags-missing there.
4. The shallow branch of latest_release is untested: the depth-1 clone is cut at a release, so the error comes from resolve_with_pushed.

**Why:** a follow-up review should check these items rather than re-derive them; 1 and 2 share a root with ARZ-9 SHOULD #3 (side-branch releases).
**How to apply:** on re-review, verify each against current code; drop this memory once resolved. Related: [[arz9-release-sprint-review]], [[review-environment-no-shell]].
