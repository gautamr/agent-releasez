---
name: arz3-facts-review
description: Findings of the 2026-12-09 fresh-context review of ARZ-3 (facts file, schema, JSON result); check these first on a re-review or when reviewing ARZ-4/ARZ-14
metadata:
  type: project
---

ARZ-3 review (2026-12-09, commit 8ca41db): no BLOCKER. SHOULDs raised:
- FactSet merges board-read fields (task title/status/final_summary, decision status) by byte-order max; the board is read at each range's to-commit, so the range law facts(a..c) = facts(a..b) ⊕ facts(b..c) cannot hold for them once ARZ-4 reads a board ("In Progress" > "Done"). Recommended: narrow the law to ids/commit fields/delivery; order board fields by board commit.
- Schema weaker than writer/reader: Option fields not `required`; unavailable-with-items allowed by schema but rejected by `Facts::parse`.
- Panic guard covers only `run()` in main.rs; `arz schema` unguarded; AC #8 evidence is a unit test though the AC says command tests (needs owner acceptance).
- `--result` validated after facts are written (exit 2 after writing) and absolute paths refused (Action will want $RUNNER_TEMP).
- clap usage errors bypass json/github output and `--result`.
- schemars intake evidence recorded only the licence.

**Why:** a re-review should confirm each was fixed or turned into a follow-up task.
**How to apply:** on ARZ-3 re-review check these first; when reviewing ARZ-4 check the board-field merge, and ARZ-14 the `--result` path rule and clap-error handling. See [[arz1-plan-review]], [[review-environment-no-shell]].
