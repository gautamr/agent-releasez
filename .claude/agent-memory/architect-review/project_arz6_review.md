---
name: arz6-review
description: ARZ-6 (arz render / arz check) review 2026-12-11 on 21b1d56: no blocker, seven SHOULDs on the citation check's source-vs-rendered gaps, tests and docs
metadata:
  type: project
---

ARZ-6 review on 2026-12-11, commit 21b1d56, branch feat/arz-6-render-check. Verdict: approve, no blocker. Seven SHOULDs:
1. has_claim reads Markdown source: `de*ploy*ed`, `deplo&#121;ed`, `de<!---->ployed`, soft hyphen and homoglyphs pass; HTML comments can hide a citation.
2. A lone `\r` is a CommonMark line ending, but check uses `str::lines`, so one cited line can hide an uncited rendered line.
3. Quoted spans `“…”` are opaque, so `“[ARZ-404]”` is no citation. SPEC §6.1's definition says it is one.
4. board.rs accepts a task_prefix that starts with a digit, but is_id_shaped needs a leading letter, so render emits lines its own check rejects.
5. Test gaps: the generator never makes Conventional types or real audiences for consumers, NO_COLOR is untested, and no escape property exists.
6. algebra.md promised a `Delivery` meet with lattice-law tests in ARZ-6. None exists. SPEC §6.1's citable set also omits the migration, contract and consumer commits that the code adds.
7. One unreadable note drops the other notes' findings, against §7.1's "every problem appears".

**Why:** these become follow-up tasks. The claim word list (synonyms such as "launched" or "in production" pass) and render overwriting `<audience>.md` were raised as owner decisions.

**How to apply:** on a re-review of ARZ-6 or on ARZ-8/12/13 (prompt, write engines), check whether these were fixed or turned into tasks. Related: [[arz4-review]], [[arz3-review]], [[review-environment]].
