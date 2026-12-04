# Resources and naming

Read this when shaping resources, URLs, names, identifiers, relationships, custom actions and
state transitions. Keys resolve in sources.md. Smells: RES-01 to RES-12, CON-01, CON-02, CON-06,
EVO-08.

## Contents
1. Design from consumer goals
2. Resources and URLs
3. Names
4. Identifiers
5. Actions and state
6. What the evidence says about naming rules

## 1. Design from consumer goals

- Start with who calls the API and what they are trying to do, then derive resources; do not
  start from tables. A database-shaped API couples every client to the storage model and turns
  each schema refactor into a breaking change (RES-06) [B-HIGG]; [B-LAURET2]; [P-IRC-SMELLS].
- Size resources by what clients read and change together: a "god" resource with many unrelated
  operations (RES-07) and confetti designs that need a chain of calls per screen (RES-08) are
  both smells; the second matters most on mobile networks [P-IRC-SMELLS]; [B-APIGEE].
- One concept, one name, across the whole API ("aliasitis", CON-02) [P-IRC-SMELLS].

## 2. Resources and URLs

- Plural nouns for collections, an identifier for each member (`/orders/{orderId}`); singular
  for singletons (`/users/{userId}/settings`) [P-KOTSTEIN21] rules 9-10.
- Nesting expresses ownership or containment, general to specific, at most two levels; for
  relationships that are not ownership, use a top-level collection with a filter
  (`/orders?customerId=`) [P-PALMA15]; [B-GEEWAX].
- Paths are lowercase with hyphens, no file extensions, no trailing slash; the profile may
  choose otherwise, and consistency matters more than the choice (RES-04) [P-KOTSTEIN21].
- URLs are opaque to clients: they follow links rather than build URLs from templates, and do
  not parse IDs out of them [O-G8]; [C-7].
- A reusable protocol (one deployed by many parties) does not fix its paths; it discovers the
  entry point through a well-known URI or configuration [C-3] §4.4; [C-26].

## 3. Names

- Names come from the domain glossary; no internal code names, unexplained abbreviations or
  negated booleans (`notDisabled`) (RES-10) [P-IRC-SMELLS]; [S-AIP-140].
- One case style for properties and parameters across the API, declared in the profile and
  checked by a deterministic scan (CON-01) [P-KOTSTEIN21] rules 71-72; [S-ZALANDO].
- Units in names or descriptions where a number has a unit (`distanceMeters`, `durationSeconds`)
  [S-AIP-140].
- Several booleans describing one lifecycle (`isActive`, `isSuspended`, `isDeleted`) should be one
  open enum `state` before the third value arrives (EVO-08) [S-AIP-216].

## 4. Identifiers

- Opaque strings. Clients store and compare them; they never parse or construct them, and
  providers may change their format [O-M6]; [O-G8].
- Prefixed IDs (`ord_…`) make logs and support tickets readable and catch mix-ups between types
  [O-S11]. A house choice, not a rule.
- Sequential integers on externally visible resources make enumeration easy and are the OWASP
  heuristic for BOLA exposure, though authorisation, not ID shape, is the control [C-27];
  [C-60]. 64-bit integers travel as strings (CON-05).
- Client-chosen IDs (with PUT to create) are an alternative to idempotency keys for creation
  [O-A11]; [O-W4].

## 5. Actions and state

- A state change governed by rules (cancel, approve, publish, refund) is an explicit action
  (`POST /orders/{orderId}:cancel` or `/orders/{orderId}/cancellation`), and the state field is
  output-only (RES-09) [S-AIP-136]; [S-AIP-216].
- Actions are not an escape hatch for CRUD: `POST /orders/{id}:update` is tunnelling (HTTP-02).
- An operation with many mode flags that change its behaviour or response shape should be split
  (RES-12) [P-IRC-SMELLS].

## 6. What the evidence says about naming rules

- In a Delphi study, eight industry experts rated 28 of 82 classic REST rules high importance,
  17 medium and 37 low. URI rules had the highest share of high ratings, hypermedia (Richardson
  level 3) rules mostly low [P-KOTSTEIN21].
- In a controlled experiment with 105 participants, violating 11 of 12 tested rules
  significantly hurt comprehension; the rules included plural nouns, verbs only for
  controllers, no CRUD names, path hierarchy, no tunnelling, GET for retrieval, POST for
  creation, no 200 for errors, and 401 and 415 usage [P-BOGNER23].
- A 2026 interview study found adherence to conventions the most important usability factor,
  and that developers resist large, strict rule sets [P-PELDSZUS26]. So: few rules, applied
  consistently, each with its reason.
- Rule detectors have imperfect precision (91% overall, 60% for some URI rules), so a naming
  finding carries a confidence [P-RESTRULER].
- Do not score Richardson maturity levels: the model is a teaching device, and experts treat level
  2 as sufficient [S-FOWLER-RMM]; [P-KOTSTEIN21].
