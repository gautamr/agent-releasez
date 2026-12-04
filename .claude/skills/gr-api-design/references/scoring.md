# Scoring model

Read this when turning review findings into a score and a verdict. The smells and their default
severities are in smells.md; the report layout is in assets/report-template.md; keys resolve in
sources.md.

The score is a **triage signal, not a quality certificate**. No public API scoring model has
outcome evidence behind its weights (vacuum, 42Crunch, Rate My OpenAPI, Inditex and Postman were
all checked; Rate My OpenAPI's code says its numbers were made up) [T-VACUUM-SRC][T-42C]
[T-RMOA-SRC][T-INDITEX][T-POSTMAN]. This model therefore takes the *ranking* of categories from
evidence and states plainly that every *number* is judgement, to be calibrated (§8).

## Contents
1. Principles
2. Severity levels and confidence
3. Categories and weights
4. Deductions
5. Caps
6. Grades and gate
7. Diff mode versus full review
8. What is evidence and what is judgement; calibration
9. Worked example

## 1. Principles

- Score = how far the reviewed surface is from a defensible design, per category, with
  BLOCKER caps. It is a **triage signal**, not a quality certificate.
- Weights are anchored on the ordinal evidence in sources.md §1; **no source supports exact
  numbers**. Each weight below states its evidence and how much is judgement.
- The skill must report the per-category breakdown and every finding; the single number is
  secondary.

## 2. Severity levels

| Severity | Meaning | Examples | Basis |
| --- | --- | --- | --- |
| **BLOCKER** | Causes a security breach, data loss or corruption, unsafe side effects, or breaks existing consumers; must be fixed before merge/release. | Missing authorisation on object access; state-changing GET; unversioned breaking change to a published contract; invalid contract. | OWASP risk ranking [S-OWASP23]; RFC 9110 safe methods [S-RFC9110]; breaking-change studies [P-SERBOUT-SEMVER][P-LERCHER24]; tool caps [T-VACUUM-SRC][T-42C]. |
| **MAJOR** | Wrong semantics or a design that will force a breaking change later, or a measured usability cost on a core path. | 200 for errors; unpaginated list; inconsistent error format; over-exposed read fields. | Delphi high-importance + multi-QA rules [P-KOTSTEIN21]; experiment [P-BOGNER23]. |
| **MINOR** | Deviates from a convention with modest, local cost. | Missing 201 Location; trailing slash; missing examples. | Delphi medium rules; guideline SHOULDs [S-ZALANDO]. |
| **INFO** | Suggestion or house style; reported, never deducted. | Booleans that may become states. | Inditex/vacuum practice of not (or barely) deducting info [T-INDITEX][T-VACUUM-SRC]. |

Each finding also carries **confidence**: high (deterministic evidence in the diff/spec, e.g.
a GET operation with a request body), medium (heuristic, e.g. verb detected in a path
segment), low (semantic judgement, e.g. contextless names). Basis: per-rule precision of 60-100%
for a mature rule tool [P-RESTRULER] and 34.5% false discovery for LLM inconsistency checks
[P-NYSUS].

## 3. Categories and weights

| ID | Category | Weight | Evidence for the weight | Evidence vs judgement |
| --- | --- | --- | --- | --- |
| HTTP | HTTP semantics, methods, status codes, conditional requests | **18** | 13 of 28 high-importance Delphi rules and 13 of the 17 "high + >=3 quality attributes" rules are HTTP interaction rules [P-KOTSTEIN21]; 6 of 12 experimentally tested rules are HTTP rules and 5 of those 6 show significant comprehension effects [P-BOGNER23]; normative RFC 9110 [S-RFC9110]. | Strongest evidence of any category for *relative* rank; the number 18 is judgement. |
| SEC | Security and authorisation visible at the interface | **18** | Delphi gives zero security rules because Massé had none [P-KOTSTEIN21]; priority comes from OWASP API Top 10 2023, where 3 of the top 5 risks are authorisation failures (API1, API3, API5) [S-OWASP23]; 42Crunch makes the whole score about security and data validation [T-42C]; Inditex gives security the largest module weight, 0.45 [T-INDITEX]. | Rank from E2 (OWASP); number is judgement. Most security harm is handled by **caps**, so the weight mainly scores MAJOR/MINOR hygiene. |
| EVO | Evolvability, compatibility, versioning, deprecation | **14** | Compatibility is the third most linked quality attribute (26 of 45 rules) [P-KOTSTEIN21]; breaking-change frequency and semver non-compliance [P-SERBOUT-SEMVER][P-SERBOUT-PHD]; interview evidence of lock-in [P-LERCHER24][P-ESPINHA14]. | Rank E1/E2; number judgement. In **diff mode** this category carries the BLOCKER for breaking changes. |
| RES | Resource modelling and naming | **12** | URI category has the highest share of high-importance rules (50%) [P-KOTSTEIN21]; PluralNoun, CRUDNames, VerbController, PathHierarchy1-2 show significant comprehension effects [P-BOGNER23]; prevalence 88-98% in student apps [P-DIMEGLIO25]. Lower than HTTP because experts linked URI rules mainly to maintainability, not to compatibility or functional suitability [P-KOTSTEIN21], and cosmetic URI rules (case, hyphens) have low consequence. | Rank E1/E2; number judgement. |
| ERR | Error model | **10** | Rule 73 (consistent error responses) and rule 27 (no 200 for errors) are high importance and multi-QA [P-KOTSTEIN21]; NoRC200Error significant in experiment [P-BOGNER23]; RFC 9457 [S-RFC9457]; Postman gives RFC 9457 errors the largest signal weight (28%) in Agent Understanding [T-POSTMAN]. | Mixed; number judgement. |
| CON | Cross-API consistency | **8** | Rules 71-73 (consistent forms) high importance [P-KOTSTEIN21]; "adherence to conventions" the most important usability factor [P-PELDSZUS26]; aliasitis smell [P-IRC-SMELLS]. | Rank E2; number judgement. Kept moderate because inconsistency detection is the least reliable for LLMs [P-NYSUS]. |
| PERF | Pagination, payload size, caching, performance | **8** | 304/caching rules high/medium [P-KOTSTEIN21]; unbounded resource consumption is OWASP API4 [S-OWASP23]; worst-case response size problem in most GraphQL schemas [P-WITTERN19]; overfetching/underfetching/spike load smells [P-IRC-SMELLS]; pagination signal 22% in Postman's usability category [T-POSTMAN]. | Weak quantitative evidence (performance had 3 Delphi rules only by construction); judgement. Unbounded lists escalate to MAJOR via SEC overlap. |
| DOC | Contract completeness and documentation | **8** | Invalid contract is capped by every tool [T-VACUUM-SRC][T-42C][T-RMOA-SRC]; Inditex documentation 0.15 [T-INDITEX]; schema coverage 25% and examples 10% of Postman API Design [T-POSTMAN]; RBCTest found 46 specification-vs-response mismatches across 19 real-world APIs [P-RBCTEST] (contract drift is common). | Judgement; validity is handled by a cap. |
| ASY | Async, long-running, idempotency, webhooks, streaming | **4** | Idempotency is the largest Agent Usability signal (27%) [T-POSTMAN]; IETF Idempotency-Key draft-09 (Nov 2026) [S-IDEMP]; 202 Accepted semantics [S-RFC9110]; LRO guidance [S-AIP-151]. | Judgement; applies only when the surface has such operations, otherwise renormalised. |
| | **Total** | **100** | | |

**Not-applicable categories** are removed and the remaining weights renormalised to 100
(the Inditex approach [T-INDITEX]). Example: a read-only internal API with no async
operations drops ASY.

**Sensitivity multiplier** (adapted from 42Crunch [T-42C]): for operations that touch personal
data, location, payments or credentials, SEC and ERR deductions are multiplied by 1.5.
Judgement.

## 4. Deductions

Within each category, start at 100 and deduct per **distinct smell** (one ID on one
operation group or one schema family):

| Severity | Base deduction | Repetition (same smell elsewhere) | Confidence factor |
| --- | --- | --- | --- |
| BLOCKER | 60 (and triggers a cap) | +15 per extra occurrence, max +30 | high 1.0 / medium 0.75 / low 0.5 |
| MAJOR | 30 | +7.5 per extra occurrence, max +15 | same |
| MINOR | 10 | +2.5 per extra occurrence, max +5 | same |
| INFO | 0 | 0 | - |

Category score = max(0, 100 - sum of deductions). Overall = sum(weight x category score) / 100.

Rationale and evidence status:
- MAJOR:MINOR = 3:1 sits at the low end of tool practice (Rate My OpenAPI 75:25 between error
  and warning is 3:1; Inditex 5:1; vacuum 50:1) [T-RMOA-SRC][T-INDITEX][T-VACUUM-SRC]. Chosen
  so that ten style issues cannot outweigh one semantic error *within* a category, while
  categories stay comparable. **Judgement.**
- Bounded repetition avoids penalising large APIs (per-occurrence counting is a size penalty). **Judgement.**
- Confidence factor reflects detector precision evidence [P-RESTRULER][P-NYSUS]. The factor
  values are **judgement**.

## 5. Caps

Applied after the weighted sum, lowest applicable cap wins:

| Condition | Overall cap | Basis |
| --- | --- | --- |
| Contract does not parse or fails OpenAPI schema validation (DOC-01) | 10 | vacuum -90 / floor 10 [T-VACUUM-SRC]; 42Crunch refuses to audit [T-42C] |
| Any BLOCKER with confidence high or medium | 49 (grade F, fails gate) | Caps across tools [T-APIMATIC][T-RMOA-SRC]; F/D boundary at 50 in Inditex grades [T-INDITEX] |
| Any BLOCKER with low confidence | 69 and flagged "needs human confirmation" | Detector precision [P-NYSUS]; judgement |
| Three or more MAJOR findings in SEC | 69 | OWASP prioritisation [S-OWASP23]; judgement |
| SEC or EVO category score below 40 | 74 | judgement: the two categories whose failures reach other teams or users |

## 6. Grades and gate

A 90-100, B 75-89, C 60-74, D 50-59, F < 50 (bands adapted from Inditex [T-INDITEX]). Default
merge gate: no BLOCKER and overall >= 75 (42Crunch's GitHub Action default threshold is 75
[T-42C-ACTION]; Microsoft's onboarding guidance uses 70 before conformance scanning
[T-42C-MS]). Threshold is policy, not evidence.

## 7. Diff mode versus full review

- **Diff mode** (pull request): score only operations and schemas touched by the diff, plus
  a compatibility comparison of the published contract before and after (EVO-01, EVO-02,
  EVO-07, EVO-12, EVO-13). Any unannounced breaking change of a *published* contract is a BLOCKER; on a
  contract that is explicitly unreleased or pre-release (e.g. an experimental preview
  [S-MAP]), downgrade to MINOR and require a changelog note.
- **Full review**: all operations; legacy smells whose fix would itself be breaking are
  reported with severity reduced one level and tagged "fix at next major version" (J:
  otherwise the reviewer would push consumers into the very breakage EVO penalises).

## 8. What is evidence and what is judgement; calibration

- **Evidence-based**: the *ranking* HTTP > RES on understandability and compatibility
  impact; that naming and HTTP-semantics violations hurt comprehension; that consistency and
  conventions are what practitioners value most; that breaking changes are common and costly;
  that authorisation flaws are the top API security risks; that rule detectors have
  imperfect precision.
- **Judgement**: every numeric weight, every deduction value, the 3:1 ratio, the confidence
  factors, every cap value and the grade bands. No study measures defect or incident outcomes
  as a function of API design scores.
- **Calibration plan** (recommended): log each finding with reviewer outcome (accepted,
  rejected as false positive, deferred) and track defects/incidents per API; after about 50
  reviews, re-rank categories by accepted-finding rate and incident correlation; measure
  run-to-run agreement of the agent reviewer on the same diff (target: same BLOCKER set on
  repeated runs).

**How the calibration runs in practice.** The report template records, per finding, the outcome
(accepted, rejected as a false positive, deferred). Keep those reports where the project keeps
review evidence. After about 50 reviews: compute the accepted rate per smell and per category;
retire or reword smells under 50% acceptance; move a category up or down when its accepted
findings, or the incidents traced back to it, are out of line with its weight; re-run the same
diff twice and require the same BLOCKER set. Record each change here with its date and evidence,
and bump the skill's version.

## 9. Worked example

A diff review of a new orders API (no async operations, so ASY is dropped and the other weights
are scaled by 100/96):

| Category | Findings | Deductions | Category score |
| --- | --- | --- | --- |
| HTTP (18) | HTTP-04 MINOR high; HTTP-10 MAJOR high | 10 + 30 | 60 |
| SEC (18) | SEC-05 MAJOR high, on 3 operations (+7.5, +7.5) | 30 + 15 | 55 |
| ERR (10) | ERR-05 MINOR medium | 10 x 0.75 = 7.5 | 92.5 |
| PERF (8) | PERF-01 MAJOR high | 30 | 70 |
| RES, EVO, CON, DOC | none | 0 | 100 |

Weighted sum = (18x60 + 18x55 + 14x100 + 12x100 + 10x92.5 + 8x100 + 8x70 + 8x100) / 96 =
7,755 / 96 = 80.8, so 81, grade B. No cap applies (no BLOCKER, SEC above 40, fewer than three
MAJOR findings in SEC). The gate (no BLOCKER, at least 75) passes, but the report still lists the
three MAJOR findings first: the number never replaces the findings.

Had SEC-02 (BOLA, BLOCKER, high confidence) been found, the overall score would be capped at 49
whatever the sum, and the gate fails.
