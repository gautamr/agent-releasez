---
name: arz4-board-review
description: Findings of the 2026-12-11 fresh-context review of ARZ-4 (Backlog.md board, hub board, FactSet board-commit order, commit 52adfb6); what to re-check in later reviews
metadata:
  type: project
---

ARZ-4 review (2026-12-11, commit 52adfb6): no BLOCKER, four SHOULDs, verdict approve. Run without a shell again (see [[review-environment-no-shell]]), so tests were not run and the diff was not reconstructed.

Open SHOULDs to re-check:
- A `--board-checkout` directory that does not exist gives `tool-missing` ("git is not on PATH"), not `board-missing`, because `process::run` maps the spawn error from a missing working directory to NotFound.
- `final_summary` is written for every status (an implementer decision), but SPEC §4.1's table, the `TaskItem` doc comment and `schema-v1.json` still say "a task that reached Done".
- Decisions count as "added" by path (`--no-renames`), so a renamed or retitled decision file shows up as recorded in the range. This also breaks the "ids unaffected" claim in algebra.md.
- AC #4 ("escaped in the facts and notes") was ticked, but the notes half is deferred to ARZ-6, which has no criterion for it.

**Why:** these are the residual risks after ARZ-4.
**How to apply:** in ARZ-5 reviews, check that `added_between` is reused with literal pathspecs. In ARZ-6, check board-text escaping in notes. In ARZ-14, check the hub checkout step and the board-missing message. See [[arz3-facts-review]].
