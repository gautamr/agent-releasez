# API review: <surface or change reviewed>

| Field | Value |
| --- | --- |
| Mode | design proposal / diff / full review |
| Scope | <contract files, operations, base and revision commits or versions> |
| Profiles applied | <client and repository API profiles, or "none found"> |
| Reviewer | <agent or person>, <date> |
| Score | **<0-100>** (grade <A-F>), caps applied: <none, or which> |
| Verdict | **<pass / pass with follow-ups / fail>**: <one line> |

## Summary

<Under 300 words: what was reviewed, the most important findings, what must change before merge,
and what could not be checked.>

## Score card

| Category | Weight (after dropping n/a) | Score | Findings (B/M/m/i) |
| --- | --- | --- | --- |
| HTTP semantics | | | |
| Security | | | |
| Evolvability | | | |
| Resources and naming | | | |
| Errors | | | |
| Consistency | | | |
| Pagination and performance | | | |
| Contract and docs | | | |
| Async and streaming | | | |
| **Overall** | 100 | | |

Weighted sum <x>; caps <none or which>; final <y>. Weights and deductions are judgement anchored
on ordinal evidence (see the scoring model's evidence statement); read the findings, not just the
number.

## Findings

Ordered by severity, then category. Severity maps to the delivery format: BLOCKER; SHOULD
(MAJOR, MINOR); NOTE (INFO).

### <BLOCKER | SHOULD | NOTE> <SMELL-ID> <short title>
- **Where**: <file:line, JSON Pointer or operationId>
- **What and why**: <one or two sentences>
- **Fix**: <concrete change, with a snippet when it helps>
- **Rule**: <standard, guideline or study, with link>
- **Severity / confidence / evidence**: <MAJOR / high / tool-verified (tool rule name) or reading>
- **Outcome**: <left empty: accepted / false positive / deferred>

## Evidence

| Check | Command (as run) | Result | Saved output |
| --- | --- | --- | --- |
| Lint | <linter, version, mode, file> | <errors, warnings, infos; tool score> | <path> |
| Breaking changes | <diff tool, version, base, revision> | <counts> | <path> |
| Other | <tests, contract tests, scans> | | |

## Not checked

- <check>: <why: no running service, no base version, no code access, tool failure>

## Legacy notes (outside scope)

- <problems seen in unchanged parts that matter; not scored>
