# API smell catalogue

Read this when reviewing a contract, a route change or a design proposal, to name each problem
with a stable ID, a default severity and a fix. The review order is in review-checklist.md and
the arithmetic in scoring.md; every key in brackets resolves in sources.md.

## Contents
0. How to use the catalogue
1. HTTP - semantics, methods, status codes (HTTP-01 to HTTP-14)
2. RES - resource modelling and naming (RES-01 to RES-12)
3. ERR - error model (ERR-01 to ERR-06)
4. EVO - evolvability and compatibility (EVO-01 to EVO-13)
5. SEC - security and authorisation at the interface (SEC-01 to SEC-13)
6. PERF - pagination, payloads, caching (PERF-01 to PERF-07)
7. CON - consistency (CON-01 to CON-06)
8. DOC - contract and documentation (DOC-01 to DOC-07)
9. ASY - async, idempotency, events, streaming (ASY-01 to ASY-13)
10. Counts

## 0. How to use the catalogue

- **IDs are stable.** A smell is retired, never renumbered; a retired ID stays listed with the
  reason.
- **Entry shape**: Detect (OpenAPI = in the contract; Code = in route or handler code; Diff = in a
  change), Why, default Severity, Fix, Sources.
- **Severity levels** are defined once, in scoring.md §2: BLOCKER (harm now: breach, data loss,
  unsafe side effect, break for existing clients, invalid contract), MAJOR (wrong semantics, or a
  design that forces a breaking change later), MINOR (a convention broken at modest local cost),
  INFO (suggestion, never deducted). The defaults below follow it.
- **Adjusting severity**: use the escalation an entry names (for example ASY-01 for payments);
  for operations on personal data, location, payments or credentials, SEC and ERR deductions are
  also multiplied by 1.5 (scoring.md §3). Lower a severity one level, tagged "fix at the next major version",
  when the smell is on an already published surface and the fix would itself break clients.
  Never lower it because you are unsure: record the confidence instead (high: deterministic
  evidence such as a `requestBody` on GET; medium: a heuristic such as a verb in a path segment;
  low: a semantic judgement such as contextless names).
- **House style is the profile's.** Field case, envelopes, path or header versioning, and 400
  versus 422 are choices: flag inconsistency with the declared style, not the style itself.
- **A tool result** keeps the tool's rule name in the finding (for example
  `owasp-define-error-responses-401`, `response-property-became-optional`) next to the smell ID.

## 1. HTTP - HTTP semantics, methods, status codes

**HTTP-01 Tunnelling through GET (unsafe GET)**
- Detect: OpenAPI - GET operation whose path or operationId contains a mutating verb (create,
  add, delete, remove, update, set, cancel, approve, send); GET with `requestBody`. Code - GET
  handler that writes to a database, enqueues a job or calls a mutating upstream.
- Why: GET is defined as safe; crawlers, prefetchers, caches and retries will trigger the side
  effect; easy CSRF via links.
- Severity: **BLOCKER**.
- Fix: move to POST (action), PUT/PATCH (update) or DELETE.
- Sources: [S-RFC9110] §9.2.1 safe methods; Tunnelling Through GET [P-PALMA14][P-PALMA-THESIS];
  Delphi rules 17-18 high [P-KOTSTEIN21]; GETRetrieve and NoTunnel significant [P-BOGNER23].

**HTTP-02 Tunnelling through POST / method override**
- Detect: OpenAPI - single POST endpoint whose body has an `action`, `method`, `op` or
  `command` discriminator dispatching unrelated operations; `X-HTTP-Method-Override`
  parameters. Code - switch on a body field selecting read/update/delete behaviour.
- Why: hides semantics from intermediaries, caches and clients; defeats idempotency, auth
  scoping and documentation.
- Severity: MAJOR.
- Fix: one operation per semantic; keep POST controllers only for genuine actions
  (`POST /orders/{id}:cancel` or `/orders/{id}/cancellation`).
- Sources: Tunnelling Through POST [P-PALMA14]; Delphi rules 17 and 57 high [P-KOTSTEIN21];
  NoTunnel significant [P-BOGNER23]; AIP-136 custom methods [S-AIP-136].

**HTTP-03 Errors returned with 2xx**
- Detect: OpenAPI - 200 response schema with `success: boolean`, `error`, `errors` or
  `status: "error"` fields and no 4xx/5xx responses. Code - catch blocks that `return 200`
  with an error body.
- Why: clients, retries, monitoring and caches treat the response as success; failures go
  unnoticed.
- Severity: MAJOR.
- Fix: correct 4xx/5xx status with a problem-details body.
- Sources: Delphi rule 27 high [P-KOTSTEIN21]; NoRC200Error significant [P-BOGNER23];
  [S-RFC9457].
- Note: GraphQL-over-HTTP has its own rules; see contracts-and-other-styles.md.

**HTTP-04 Creation without 201 and Location**
- Detect: POST that creates a resource (collection path, response schema = resource) declares
  only 200; no `Location` header.
- Why: clients cannot distinguish creation from processing; extra lookups for the new URI.
- Severity: MINOR.
- Fix: 201 Created with `Location`; return the representation or 204 per house rule.
- Sources: Delphi rule 28 high, rule 51 medium [P-KOTSTEIN21]; POSTCreate significant
  [P-BOGNER23]; [S-RFC9110] §15.3.2; POST-PUT-PATCH Return [P-TRAN21].

**HTTP-05 PUT used for partial update (or non-idempotent PUT)**
- Detect: OpenAPI - PUT request schema with all fields optional, or a PUT whose description
  says "only provided fields are changed"; PUT that increments or appends. Code - PUT handler
  merging fields.
- Why: PUT means full replacement and must be idempotent; partial PUT silently nulls fields
  when clients send full objects, or retries change state.
- Severity: MAJOR.
- Fix: PATCH with JSON Merge Patch or JSON Patch (declare media type), or a field mask; keep PUT
  for full replacement.
- Sources: [S-RFC9110] §9.2.2, §9.3.4; [S-RFC5789]; [S-RFC7396]; field masks [B-GEEWAX]
  [S-AIP-134].

**HTTP-06 Status-code poverty (Ignoring Status Code)**
- Detect: every operation declares only 200/400/500 (or 200/500); 500 used for validation,
  not-found or conflict; 400 for authorisation or conflict.
- Why: clients cannot branch on cause; 5xx for client faults triggers wrong retries and false
  alerts.
- Severity: MINOR (MAJOR if 5xx is returned for client errors).
- Fix: 404, 409, 412, 422, 429 as applicable; 500 only for server malfunction.
- Sources: Ignoring Status Code [P-PALMA14]; Delphi rule 45 high [P-KOTSTEIN21]; [S-RFC9110]
  §15.

**HTTP-07 401/403 confusion**
- Detect: 403 for missing/invalid credentials; 401 for valid credentials lacking permission;
  401 without `WWW-Authenticate`.
- Why: clients re-authenticate when they should not, or fail to refresh tokens when they
  should.
- Severity: MINOR.
- Fix: 401 + `WWW-Authenticate` for authentication problems; 403 (or 404, see SEC-09) for
  authorisation.
- Sources: Delphi rules 37-38 high [P-KOTSTEIN21]; RC401 significant [P-BOGNER23];
  [S-RFC9110] §15.5.2-15.5.4.

**HTTP-08 Request body on GET, HEAD or DELETE**
- Detect: OpenAPI - `requestBody` on GET/HEAD/DELETE. Code - handler reads body on GET.
- Why: content on GET has no defined semantics; intermediaries may drop it; many clients cannot
  send it.
- Severity: MAJOR.
- Fix: query parameters; POST to a search resource; or the QUERY method (RFC 10008, June 2026)
  where tooling supports it (OpenAPI 3.2 can describe `query`).
- Sources: [S-RFC9110] §9.3.1, §9.3.5; [S-RFC10008]; [S-OAS32].

**HTTP-09 Media-type neglect**
- Detect: responses/requests without `content` media types; `*/*`; JSON served as
  `text/plain`; no 415 for unsupported request types, no 406 where negotiation exists.
- Why: clients and gateways cannot parse or validate reliably.
- Severity: MINOR.
- Fix: declare exact media types (`application/json`, `application/problem+json`, streaming
  types); return 415/406.
- Sources: Delphi rule 46 and 44 high, 41 medium [P-KOTSTEIN21]; RC415 significant for
  comprehension [P-BOGNER23]; Ignoring MIME Types [P-PALMA14].

**HTTP-10 Lost update: no concurrency control on contested writes**
- Detect: PUT/PATCH/DELETE on resources edited by several actors with no `If-Match`/ETag, no
  version field and no 412 response. Code - read-modify-write without a version check.
- Why: concurrent writers silently overwrite each other (data loss).
- Severity: MAJOR.
- Fix: ETag + `If-Match` with 412, or an `etag`/`version` field checked on write.
- Sources: [S-RFC9110] §13.1.1, §15.5.13; Delphi rule 43 medium [P-KOTSTEIN21]; AIP-154
  [S-AIP-154]; Conditional Request [S-MAP].

**HTTP-11 Empty-body status mismatch**
- Detect: 204 with a response schema; 200 with no content where nothing is returned.
- Why: generated clients and proxies mis-handle bodies.
- Severity: MINOR.
- Fix: 204 with no content, or 200 with a body.
- Sources: Delphi rule 30 high [P-KOTSTEIN21]; [S-RFC9110] §15.3.5.

**HTTP-12 Proprietary headers for standard concerns (Breaking Self-descriptiveness)**
- Detect: `X-Auth-Token` instead of `Authorization`; custom cache, retry or deprecation headers
  where standard fields exist (`Cache-Control`, `Retry-After`, `Deprecation`, `Sunset`).
- Why: tooling, gateways and SDKs understand standard fields only.
- Severity: MINOR.
- Fix: standard header fields; custom headers only for genuinely new concerns.
- Sources: Breaking Self-descriptiveness [P-PALMA14]; Delphi rule 57 high [P-KOTSTEIN21];
  [S-RFC9745][S-RFC8594].

**HTTP-13 Malformed Retry-After**
- Detect: `Retry-After` documented or sent in milliseconds, as a decimal, as an ISO 8601
  duration or as an epoch timestamp.
- Why: the field is an HTTP-date or a non-negative integer number of seconds; anything else is
  ignored or misread by clients and libraries.
- Severity: MINOR.
- Fix: whole seconds or an HTTP-date; if RateLimit fields are also sent, Retry-After wins.
- Sources: [C-1] §10.2.3; [C-11].

**HTTP-14 Bespoke flags where a standard preference exists**
- Detect: `?async=true`, `?return=full`, `?wait=30` style parameters for behaviour that the
  `Prefer` header expresses (`respond-async`, `return=minimal|representation`, `wait`).
- Why: every client learns a private convention; caches cannot vary on it.
- Severity: INFO.
- Fix: honour `Prefer`, report `Preference-Applied`, send `Vary: Prefer` when it changes a
  cacheable response; ignore unknown preferences rather than failing.
- Sources: [C-6]; [C-3] §4.

## 2. RES - resource modelling and naming

**RES-01 CRUDy URI / verb in path**
- Detect: path segments matching get, fetch, create, add, update, delete, remove, list, or
  synonyms (`/getUsers`, `/users/create`, `/deleteItem`).
- Why: duplicates the method; measured comprehension cost; inconsistent with the uniform
  interface.
- Severity: MAJOR in new design; MINOR on published legacy (fix is breaking).
- Fix: noun resources + methods; genuine actions as controllers (`:cancel`).
- Sources: Delphi rule 14 high [P-KOTSTEIN21]; CRUDNames significant [P-BOGNER23]; CRUDy
  URIs [P-PALMA15]; prevalence [P-DIMEGLIO25].

**RES-02 Collection/document number mismatch**
- Detect: singular collection names (`/user`, `/user/{id}`) or mixed (`/users` and `/order`).
- Why: measured comprehension cost; inconsistency.
- Severity: MINOR.
- Fix: plural collections, identifiers for documents (`/users/{userId}`).
- Sources: Delphi rules 9-10 high [P-KOTSTEIN21]; PluralNoun significant [P-BOGNER23];
  incorrect pluralisation in 88% of student apps [P-DIMEGLIO25].

**RES-03 Non-hierarchical nesting**
- Detect: child before parent (`/players/{id}/teams/{id}/leagues`); nesting that does not
  express ownership/containment.
- Why: misleads about ownership and lifecycle; comprehension cost.
- Severity: MINOR.
- Fix: general-to-specific hierarchy; top-level resources with filters for non-owning
  relations.
- Sources: Non-hierarchical Nodes [P-PALMA15]; Delphi rule 1 high [P-KOTSTEIN21];
  PathHierarchy1-2 significant, PathHierarchy3 not [P-BOGNER23].

**RES-04 Amorphous URI**
- Detect: uppercase, underscores, file extensions (`.json`), trailing slash in paths;
  camelCase segments.
- Why: case-sensitive URIs cause mismatches; extensions duplicate content negotiation; mostly
  cosmetic.
- Severity: MINOR (INFO for trailing slash alone).
- Fix: lowercase, hyphenated segments, no extensions, no trailing slash.
- Sources: Amorphous URI [P-PALMA15]; Delphi rules 3-5 high, 2 and 6 medium [P-KOTSTEIN21];
  RESTRuler precision for NoFileExtensions only 60% [P-RESTRULER].

**RES-05 Deep nesting**
- Detect: more than two parent/identifier pairs (`/a/{a}/b/{b}/c/{c}/d`).
- Why: clients must know every ancestor ID; brittle when ownership changes.
- Severity: MINOR.
- Fix: flatten to the owning parent or top-level with unique IDs.
- Sources: [B-GEEWAX] resource layout; J.

**RES-06 Database-shaped API (leaky encapsulation)**
- Detect: schemas mirror tables (join-table resources, `*_fk`, internal surrogate keys,
  audit columns, ORM names); one endpoint per table; enum values that are DB codes.
- Why: couples consumers to storage; every schema refactor becomes a breaking change; exposes
  internals.
- Severity: MAJOR.
- Fix: model from consumer goals; DTOs; hide join tables behind relationships.
- Sources: Leaky encapsulation, Tight coupling of data contract, Sell what is on the truck
  [P-IRC-SMELLS]; outside-in design [B-HIGG]; consumer-goal design [B-LAURET2].

**RES-07 God endpoint / low cohesion**
- Detect: one path with many unrelated operations or many query flags; a schema with very
  many fields serving several bounded contexts.
- Why: hard to secure, evolve and document; changes ripple.
- Severity: MAJOR.
- Fix: Extract Operation / Extract Information Holder / Move Operation.
- Sources: God endpoint, Low cohesion, Role and/or responsibility diffusion [P-IRC-SMELLS].

**RES-08 Confetti design / extreme decomposition**
- Detect: a single client view requires many sequential calls; many tiny resources that are
  always read together.
- Why: latency, partial-failure handling, consistency burden on clients.
- Severity: MINOR (MAJOR on mobile critical paths).
- Fix: Merge Endpoints, Introduce Data Transfer Object, embedding/expansion.
- Sources: Confetti design, Extreme decomposition [P-IRC-SMELLS]; chatty APIs [B-APIGEE].

**RES-09 Writable state field instead of state transition**
- Detect: PATCH/PUT allowing direct writes to `status`/`state` where transitions have rules;
  no operations for transitions.
- Why: invariants enforced by guesswork; illegal transitions reachable.
- Severity: MINOR (MAJOR when transitions carry money or permissions).
- Fix: output-only state field; transition operations (`POST /orders/{id}:cancel`).
- Sources: Delphi rule 23 (POST executes controllers) high [P-KOTSTEIN21]; AIP-136 [S-AIP-136];
  AIP-216 states [S-AIP-216].

**RES-10 Cryptic or misleading names**
- Detect: abbreviations not in the domain glossary, internal code names, names that contradict
  behaviour (`getX` that mutates), negated booleans (`notDisabled`).
- Why: comprehension cost; wrong usage.
- Severity: MINOR.
- Fix: Rename (at a version boundary if published).
- Sources: Cryptic, misleading or unethical name; Curse of knowledge; Sloppy naming
  [P-IRC-SMELLS]; AIP-140 naming [S-AIP-140].

**RES-11 Contextless resource names**
- Detect (low confidence): adjacent path nodes from unrelated domains (`/newspapers/players`).
- Why: unclear purpose.
- Severity: INFO.
- Fix: contextual nesting or top-level resource.
- Sources: Contextless Resource Names [P-PALMA15][P-PALMA-THESIS].

**RES-12 Combinatorial explosion of input options**
- Detect: one operation with many optional mode/flag parameters that change response shape or
  behaviour; `oneOf` request bodies keyed by a `type` that selects unrelated logic.
- Why: untestable combinations; unclear contract.
- Severity: MINOR.
- Fix: Split Operation.
- Sources: Combinatorial explosion of input options [P-IRC-SMELLS].

## 3. ERR - error model

**ERR-01 Inconsistent error format**
- Detect: different error schemas across operations (`{error}`, `{message}`, `{errors:[]}`,
  plain text).
- Why: every client needs per-endpoint error handling; Delphi high + multi-QA rule.
- Severity: MAJOR.
- Fix: one shared error schema, preferably `application/problem+json`.
- Sources: Delphi rule 73 high [P-KOTSTEIN21]; [S-RFC9457].

**ERR-02 No machine-readable error identity**
- Detect: errors with only a human message; no stable `type` URI or `code`.
- Why: clients parse message strings; messages cannot be localised or changed.
- Severity: MAJOR.
- Fix: RFC 9457 `type` (stable URI) plus documented codes; AIP-193-style reason/domain.
- Sources: [S-RFC9457] §3.1.1; AIP-193 [S-AIP-193]; 28% signal weight in [T-POSTMAN].

**ERR-03 Internals leaked in errors**
- Detect: Code - stack traces, SQL, ORM or upstream messages passed to responses; OpenAPI
  examples showing them.
- Why: information disclosure aiding attacks.
- Severity: MAJOR (BLOCKER if secrets or personal data of others).
- Fix: map to problem details; log internals server-side with a correlation ID.
- Sources: OWASP API8:2023 Security Misconfiguration [S-OWASP23]; [S-RFC9457] §5.

**ERR-04 Undocumented error responses**
- Detect: operations declaring only success responses; no 4xx.
- Why: clients cannot plan error handling; SDKs generate untyped errors.
- Severity: MINOR.
- Fix: declare expected 4xx/5xx with the shared schema.
- Sources: Spectral/vacuum `operation-4xx-response` used in Rate My OpenAPI docs category
  [T-RMOA-SRC]; [T-POSTMAN].

**ERR-05 Validation errors without field locations**
- Detect: 400/422 schema has no per-field list (pointer/path, reason).
- Why: clients cannot map errors to inputs; agents cannot self-correct.
- Severity: MINOR.
- Fix: problem-details extension member listing invalid parameters with JSON Pointer.
- Sources: [S-RFC9457] §3.2 (extension members, example with invalid params).

**ERR-06 Retryability not signalled**
- Detect: 429/503 without `Retry-After`; no documented distinction between transient and
  permanent errors; no rate-limit headers.
- Why: clients hammer the service or give up on recoverable errors.
- Severity: MINOR.
- Fix: `Retry-After`; RateLimit fields (IETF draft-12, Nov 2026, not yet an RFC).
- Sources: [S-RFC9110] §10.2.3; [S-RFC6585] §4; [S-RATELIMIT]; rate-limit signalling 22% in
  [T-POSTMAN].

## 4. EVO - evolvability and compatibility

**EVO-01 Unannounced breaking change**
- Detect: Diff of a published contract - removed/renamed path, operation, field or enum
  value; type change; new required request field or parameter; narrowed constraints
  (maxLength down, pattern added); changed status codes or auth; without a major version or
  deprecation period. Tools such as oasdiff automate this; the reviewer should still read
  semantics.
- Why: breaks consumers; most APIs fail to signal breaking changes.
- Severity: **BLOCKER** (diff mode; MINOR for explicitly unreleased contracts).
- Fix: additive change; expand-and-contract; new version alongside old (Two in Production);
  deprecation headers and timeline.
- Sources: [P-SERBOUT-SEMVER][P-SERBOUT-PHD][P-LI13][P-WANG14][P-LERCHER24]; AIP-180
  [S-AIP-180]; Two in Production, Version Identifier [S-MAP].

**EVO-02 Semantic change behind a stable schema**
- Detect: Diff - same field name/type with changed meaning, unit, default, timezone,
  rounding, sort order or nullability semantics; changed defaults of optional parameters.
- Why: invisible to schema diff tools; silent wrong behaviour.
- Severity: **BLOCKER**.
- Fix: new field or version; document in changelog.
- Sources: Tacit semantic changes up to incompatibilities creep in [P-IRC-SMELLS];
  AIP-180 (semantic changes) [S-AIP-180].

**EVO-03 Closed enums in responses**
- Detect: response enums with no documented handling of unknown values; generated clients
  with strict enum decoding.
- Why: adding a value later breaks clients, so the API cannot evolve.
- Severity: MINOR.
- Fix: document that new values may appear (Zalando extensible enums); clients default
  unknown values.
- Sources: [S-ZALANDO] (compatibility and extensible enum rules); Tolerant Reader
  [S-FOWLER-TR].

**EVO-04 Response models closed to extension**
- Detect: `additionalProperties: false` on response schemas used for client generation; docs
  telling clients to reject unknown fields.
- Why: every additive field becomes breaking.
- Severity: MINOR.
- Fix: open response models; clients ignore unknown fields (tolerant reader). Request models
  may stay strict.
- Sources: [S-ZALANDO] ("prepare clients to accept compatible API extensions"); [S-FOWLER-TR].

**EVO-05 No evolution policy or version identifier**
- Detect: no `info.version` meaning, no documented compatibility promise, no changelog,
  no deprecation channel.
- Why: consumers cannot plan; providers drift into breaking changes.
- Severity: MINOR.
- Fix: state the policy (semantic versioning, date versions or version-less evolution with
  additive-only rules) and a lifetime guarantee.
- Sources: Missing decisions/documentation about evolution policies [P-IRC-SMELLS]; Version
  Identifier, Semantic Versioning, Limited Lifetime Guarantee [S-MAP]. Note: path versioning is
  not required; version-less evolution is valid [T-AYWH-COMPARE].

**EVO-06 Deprecation not signalled**
- Detect: operations scheduled for removal without `deprecated: true`, `Deprecation` and
  `Sunset` headers, or a date.
- Why: consumers learn at removal time.
- Severity: MINOR.
- Fix: OpenAPI `deprecated`, RFC 9745 `Deprecation`, RFC 8594 `Sunset` (not earlier than
  deprecation), `deprecation` link relation.
- Sources: [S-RFC9745][S-RFC8594]; deprecated operations rarely removed [P-DILAURO22].

**EVO-07 Version sprawl**
- Detect: several live major versions with diverging behaviour; per-endpoint versions
  (`/v1/users`, `/v3/orders`).
- Why: maintenance cost; semantic diffusion; consumers stuck on old versions.
- Severity: MINOR.
- Fix: limit concurrent versions (Two in Production), migration guides, Aggressive
  Obsolescence where allowed.
- Sources: API version sprawl, API rot and semantic diffusion [P-IRC-SMELLS]; consumers on
  outdated versions [P-LERCHER24].

**EVO-08 Booleans likely to become states**
- Detect: several related booleans (`isActive`, `isDeleted`, `isSuspended`) or a boolean
  naming a lifecycle.
- Why: a third value later forces a breaking change.
- Severity: INFO.
- Fix: an extensible enum `state`.
- Sources: AIP-216 [S-AIP-216]; J.

**EVO-09 Unversioned requests served the latest version (or silently moved forward)**
- Detect: a versioned API that serves requests without a version from the newest contract, or
  serves requests for a retired version from another one; no response header echoing the
  version that was applied.
- Why: every release breaks clients that never pinned; silent fall-forward runs clients against
  a contract they were never tested on.
- Severity: MAJOR.
- Fix: require an explicit version (reject without one) or pin at first use; echo the effective
  version in a response header; answer a retired version with 410 and a link to the guide.
- Sources: [O-H1]; [O-SH1]; [O-M1]; [O-LI1]; [O-S1]; [O-G1].

**EVO-10 Malformed deprecation signal**
- Detect: `Deprecation: true` (an old draft syntax), a `Deprecation` value as an HTTP-date, a
  `Sunset` earlier than the `Deprecation` date, `deprecated: true` in the contract with no runtime
  signal, or "eventually" as the date.
- Why: clients and gateways that read the standard fields miss or misread the notice; consumers
  cannot plan against an undated notice.
- Severity: MINOR.
- Fix: `Deprecation: @<unix-seconds>` (a Structured Field Date), `Sunset: <HTTP-date>` not
  earlier, `Link: <guide>; rel="deprecation"`, the same dates in the changelog.
- Sources: [C-9]; [C-10]; [C-16]; [O-T8].

**EVO-11 Removal before parity or without usage evidence**
- Detect: a sunset date set while the replacement lacks equivalent operations or fields; a
  removal plan with no per-version or per-field usage numbers; a window shorter than the
  published support policy.
- Why: consumers are forced off a working integration onto an incomplete one; dates slip and
  trust erodes.
- Severity: MAJOR.
- Fix: a parity checklist for the replacement; measure usage per version and field; start the
  window only at parity; contact remaining heavy users before removal.
- Sources: [O-AT2]; [O-Z1]; [O-M5]; [O-G2]; [P-DILAURO22].

**EVO-12 Commercial, quota or rate-limit change shipped as non-breaking**
- Detect: a lower rate limit, a new quota, a price or access-tier change, or new terms that
  restrict existing integrations, applied immediately or with less notice than a breaking change.
- Why: integrations break exactly as they do for a removed field; terms are part of the contract.
- Severity: MAJOR.
- Fix: treat it as a breaking change: notice period, changelog, migration path, grandfathering
  where possible.
- Sources: [O-SL3]; [O-T5]; [O-M5].

**EVO-13 Pagination, limits or caps retrofitted onto a published operation**
- Detect: Diff - a list operation that returned everything now returns a page; a new maximum page
  size, array or string limit, or a silent cap on a parameter (fewer results without an error).
- Why: old clients read the first page as the whole collection or lose data without noticing;
  schema diffs often miss it.
- Severity: **BLOCKER** in diff mode on a published contract (MINOR for an unreleased one).
- Fix: paginate from the first release; otherwise add a new operation or version. A documented
  clamp to the maximum page size is fine when a next token is returned; the smell is cutting
  results short with no way to continue.
- Sources: [O-A6]; [O-M2]; [O-G6]; [S-AIP-180].

## 5. SEC - security and authorisation at the interface

**SEC-01 Missing authentication on a non-public operation**
- Detect: OpenAPI - no global `security` or operation-level `security: []` on non-public
  operations; no `securitySchemes`. Code - route registered without auth middleware.
- Why: open access to data or actions.
- Severity: **BLOCKER**.
- Fix: declare and enforce a scheme; explicitly mark the few public operations.
- Sources: OWASP API2:2023 [S-OWASP23]; critical rule in Rate My OpenAPI
  (`oas3-operation-security-defined`) [T-RMOA-SRC]; [T-42C].

**SEC-02 Broken object-level authorisation (BOLA)**
- Detect: Code - handler loads by path/body ID without an owner, tenant or policy check
  (`findById(id)` with no user predicate; row-level security bypassed by a privileged
  client). OpenAPI - IDs accepted in paths with no 403/404 documented (weak signal).
- Why: top API risk; one user reads or changes another's data.
- Severity: **BLOCKER**.
- Fix: authorise every object access against the caller; deny by default; test cross-user
  access.
- Sources: OWASP API1:2023 [S-OWASP23].

**SEC-03 Mass assignment / property-level authorisation**
- Detect: OpenAPI - request schema reuses the full entity schema including server-owned
  fields (`id`, `ownerId`, `role`, `createdAt`, `balance`) without `readOnly`; responses
  include properties the caller may not see. Code - spreading request body into ORM update.
- Why: privilege escalation or data exposure at property level.
- Severity: **BLOCKER** for writable privileged fields; MAJOR for over-exposed read fields.
- Fix: separate input and output schemas; allow-list writable fields; `readOnly`/`writeOnly`.
- Sources: OWASP API3:2023 Broken Object Property Level Authorization [S-OWASP23].

**SEC-04 Function-level authorisation gap**
- Detect: admin or bulk operations sharing paths/auth with user operations without role or
  scope requirements; OAuth scopes not declared per operation.
- Why: ordinary users invoke privileged functions.
- Severity: **BLOCKER**.
- Fix: per-operation scopes/roles, enforced server-side.
- Sources: OWASP API5:2023 [S-OWASP23].

**SEC-05 Unbounded inputs**
- Detect: strings without `maxLength`, arrays without `maxItems`, numbers without bounds,
  no upload size limit, regex without anchors, unbounded `limit` parameters.
- Why: resource exhaustion, cost amplification, injection surface.
- Severity: MAJOR.
- Fix: bounds on every input; server-side enforcement; rate limits.
- Sources: OWASP API4:2023 [S-OWASP23]; data validation is 70 of 100 points in 42Crunch
  [T-42C].

**SEC-06 Credentials in URLs**
- Detect: API keys, tokens, session IDs or signatures as query parameters (`?api_key=`,
  `?access_token=`), except purpose-built short-lived signed URLs.
- Why: logged by proxies, servers and browsers; leaked via Referer.
- Severity: MAJOR.
- Fix: `Authorization` header; short-lived signed URLs only for downloads.
- Sources: [S-RFC6750] §2.3 and §5.3 (bearer tokens in URIs discouraged); [S-RFC9700].

**SEC-07 Excessive data exposure**
- Detect: responses returning whole entities (emails, phone numbers, location, internal
  flags) where the client needs a subset; other users' personal data in list endpoints.
- Why: privacy breach; relies on clients to filter.
- Severity: MAJOR (BLOCKER for other users' personal data).
- Fix: purpose-specific response schemas; field-level policy.
- Sources: OWASP API3:2023 [S-OWASP23].

**SEC-08 Weak or deprecated authentication flows**
- Detect: OAuth implicit or resource-owner password grant; HTTP Basic for end-user access;
  API keys standing in for user identity; `http` servers.
- Why: known attack classes; no user-level authorisation.
- Severity: MAJOR.
- Fix: authorisation code + PKCE, client credentials for machines, TLS only.
- Sources: [S-RFC9700] (deprecates implicit and password grants); [B-MADDEN].

**SEC-09 Existence leak via 403/404**
- Detect: 403 for resources the caller may not know exist; different errors for "not found"
  and "not yours".
- Why: enumeration of resources and users.
- Severity: MINOR.
- Fix: 404 for resources outside the caller's visibility.
- Sources: [S-RFC9110] §15.5.4 (an origin server that wants to hide a forbidden resource MAY respond 404).

**SEC-10 SSRF-prone URL inputs**
- Detect: parameters/fields named url, callbackUrl, imageUrl, webhook, redirect that the
  server fetches.
- Why: internal network and metadata endpoint access.
- Severity: MAJOR.
- Fix: allow-lists, DNS/IP checks, egress controls; prefer uploads over fetch-by-URL.
- Sources: OWASP API7:2023 [S-OWASP23].

**SEC-11 Sensitive business flow without abuse controls**
- Detect: sign-up, invite, OTP, password reset, posting, purchase operations without rate
  limits, quotas or anti-automation documented.
- Why: automated abuse (spam, scalping, enumeration).
- Severity: MAJOR.
- Fix: per-flow limits, step-up checks, monitoring.
- Sources: OWASP API6:2023 [S-OWASP23].

**SEC-12 Permissive CORS with credentials**
- Detect: Code/config - reflecting arbitrary `Origin` with `Access-Control-Allow-Credentials:
  true`; wildcard origins on cookie-authenticated APIs.
- Why: cross-site data theft from logged-in users.
- Severity: MAJOR.
- Fix: explicit origin allow-list; no credentials for public APIs.
- Sources: Fetch Standard, CORS protocol and credentials [S-FETCH]; OWASP API8:2023
  [S-OWASP23].

**SEC-13 Token validation gaps**
- Detect: Code - JWTs verified with the algorithm taken from the token header, no `aud` or `iss`
  check, the same validation for ID and access tokens, long-lived bearer tokens, refresh tokens
  for public clients that neither rotate nor bind to the sender.
- Why: forged or replayed tokens are accepted; a token for one service works at another.
- Severity: MAJOR (BLOCKER when signature or audience is not checked at all).
- Fix: an algorithm allow-list, audience and issuer checks, explicit token typing, short access
  token lifetimes, rotation or sender-constraint for refresh tokens.
- Sources: [C-30] (and its pending update [C-31]); [C-28]; [C-32].

## 6. PERF - pagination, payloads, caching

**PERF-01 Unpaginated collection**
- Detect: GET on a collection returning a bare array or array field with no page token /
  cursor / limit parameters.
- Why: response size grows with data; timeouts; spike load; adding pagination later is
  breaking.
- Severity: MAJOR.
- Fix: cursor (opaque token) pagination from the first version.
- Sources: Pagination [S-MAP]; Introduce Pagination for Spike load, High latency, Overfetching
  [P-IRC-SMELLS]; AIP-158 [S-AIP-158]; OWASP API4 [S-OWASP23].

**PERF-02 Unbounded page size**
- Detect: `limit`/`pageSize` without `maximum`; server honours any value.
- Why: one request can exhaust memory/DB.
- Severity: MAJOR.
- Fix: documented default and maximum; clamp server-side.
- Sources: AIP-158 [S-AIP-158]; OWASP API4 [S-OWASP23].

**PERF-03 Offset pagination on large or changing collections**
- Detect: `offset`/`page` parameters on feeds, logs or append-heavy collections.
- Why: duplicates/skips under concurrent writes; deep offsets are slow.
- Severity: MINOR.
- Fix: opaque cursor tokens keyed on a stable sort.
- Sources: AIP-158 (opaque page tokens) [S-AIP-158]; [S-ZALANDO] (cursor-based pagination
  preferred); [B-GEEWAX].

**PERF-04 Ignoring caching**
- Detect: cacheable GETs without `ETag`/`Last-Modified`/`Cache-Control`; `no-store` on public
  reference data; no 304 support.
- Why: wasted bandwidth and load; polling cost.
- Severity: MINOR.
- Fix: validators, conditional GET, explicit cache directives (`private`/`no-store` for
  personal data).
- Sources: Ignoring Caching [P-PALMA14]; Delphi rule 34 high, 54 medium [P-KOTSTEIN21];
  [S-RFC9111]; Make Request Conditional [P-IRC-SMELLS].

**PERF-05 Overfetching**
- Detect: large fixed representations (embedded child collections, binary fields, history)
  with no field selection, projection or expansion; list items as heavy as detail views.
- Why: latency and data exposure.
- Severity: MINOR.
- Fix: summary vs detail representations; Wish List / field masks; opt-in expansion.
- Sources: Overfetching [P-IRC-SMELLS]; Wish List, Wish Template [S-MAP]; Delphi rule 79
  medium [P-KOTSTEIN21].

**PERF-06 Underfetching / N+1 chattiness**
- Detect: list responses return only IDs, forcing one call per item; no batch get.
- Why: latency multiplication on mobile networks.
- Severity: MINOR (MAJOR on critical paths).
- Fix: embed summaries, batch get, Request Bundle.
- Sources: Underfetching [P-IRC-SMELLS]; Request Bundle [S-MAP]; chatty APIs [B-APIGEE].

**PERF-07 Large binaries inline**
- Detect: `format: byte`/base64 fields for images, audio or files in JSON bodies.
- Why: about 33% size overhead (base64 encodes 3 bytes as 4 characters), memory pressure, no
  streaming or resumability.
- Severity: MINOR.
- Fix: separate upload (multipart or signed URL) and reference by ID/URL.
- Sources: [S-RFC4648] §4; J.

## 7. CON - consistency

**CON-01 Mixed field-name case**
- Detect: deterministic scan of all property names: mixture of camelCase, snake_case,
  PascalCase, kebab-case.
- Why: convention adherence is the top usability factor; SDK generators produce odd names.
- Severity: MINOR.
- Fix: one case style declared in the guideline and linted.
- Sources: Delphi rules 71-72 high [P-KOTSTEIN21]; [P-PELDSZUS26]; [S-ZALANDO]; [S-AIP-140];
  naming conventions in GraphQL schemas [P-WITTERN19].

**CON-02 Synonyms for one concept ("aliasitis")**
- Detect: the same entity or attribute under different names across operations (`user`,
  `account`, `member`; `createdAt`, `creationDate`).
- Why: clients assume different concepts; schemas fork.
- Severity: MINOR (MAJOR when the synonyms carry subtly different semantics).
- Fix: glossary-driven names; Merge Endpoints.
- Sources: Synonyms for single concept ("aliasitis") [P-IRC-SMELLS]; [P-PELDSZUS26].

**CON-03 Inconsistent collection protocol**
- Detect: different pagination, filter and sort parameter names/semantics across list
  operations (`page`/`offset`/`cursor`; `sort=-name` vs `orderBy=name desc`).
- Why: per-endpoint client code; agents mis-generalise.
- Severity: MINOR.
- Fix: one shared collection convention and shared parameter components.
- Sources: "pagination documented and consistent" 22% in [T-POSTMAN]; AIP-132, AIP-158
  [S-AIP-158]; Delphi rule 71 [P-KOTSTEIN21].

**CON-04 Inconsistent time, duration and unit representation**
- Detect: epoch numbers and ISO strings mixed; timestamps without offset; durations as
  ambiguous integers; mixed or non-SI units without unit in name or schema description.
- Why: off-by-timezone and unit-conversion defects.
- Severity: MAJOR.
- Fix: RFC 3339 timestamps with offset (UTC), explicit duration format, one canonical unit
  system with the unit in field name or description.
- Sources: [S-RFC3339]; AIP-140 units in names (e.g. `distance_km`) [S-AIP-140]; J.

**CON-05 Unsafe numeric representation**
- Detect: 64-bit integers (IDs, counters, cents) as JSON numbers; money as `number`
  (float); no `format`.
- Why: JavaScript and many JSON parsers lose precision above 2^53; floating-point rounding of
  money.
- Severity: MAJOR.
- Fix: int64 as strings; money as integer minor units or decimal string plus currency code.
- Sources: [S-RFC7493] §2.2 (I-JSON: integers beyond IEEE 754 double precision are not
  interoperable); [S-RFC8259] §6.

**CON-06 Inconsistent envelopes and identifiers**
- Detect: some responses wrapped (`{data: ...}`), others bare; ID fields named `id`, `uuid`,
  `userId` inconsistently, typed string here and integer there.
- Why: per-endpoint parsing; generated-type mismatches.
- Severity: MINOR.
- Fix: one envelope rule; one identifier convention.
- Sources: Delphi rules 71-72 high [P-KOTSTEIN21]; J.

## 8. DOC - contract and documentation

**DOC-01 Invalid contract**
- Detect: fails OpenAPI schema validation; unresolved `$ref`; does not parse.
- Why: no tool, SDK, mock or gateway can rely on it.
- Severity: **BLOCKER** (score cap 10).
- Fix: validate in CI.
- Sources: vacuum -90 for `oas3-schema` [T-VACUUM-SRC]; 42Crunch refuses to audit invalid
  definitions [T-42C]; critical rule in Rate My OpenAPI [T-RMOA-SRC].

**DOC-02 Contract drift**
- Detect: compare routes/handlers with the contract - undocumented routes or parameters,
  response fields not in schema, status codes returned but not declared; old versions still
  routed but undocumented.
- Why: consumers and security reviews miss real surface (shadow APIs).
- Severity: MAJOR.
- Fix: generate contract from code or code from contract; contract tests in CI.
- Sources: OWASP API9:2023 Improper Inventory Management [S-OWASP23]; 46 mismatches across 19
  APIs [P-RBCTEST].

**DOC-03 Weak schemas**
- Detect: `type: object` without properties; `additionalProperties: true` on request bodies;
  missing `format`, `required`, `enum`; untyped `any`.
- Why: no validation, poor SDKs, injection surface.
- Severity: MAJOR.
- Fix: complete JSON Schema for requests and responses.
- Sources: schema coverage 25% of Postman API Design [T-POSTMAN]; 42Crunch data validation
  [T-42C].

**DOC-04 Missing descriptions, summaries or operationIds**
- Detect: operations or parameters without description; missing/duplicate `operationId`.
- Why: understanding, SDK method names, agent tool selection.
- Severity: MINOR.
- Fix: describe purpose, constraints, side effects; unique verb-noun operationIds.
- Sources: description completeness and operation purpose clarity in [T-POSTMAN]; [P-MYERS16].

**DOC-05 No examples**
- Detect: no request/response examples, or examples that fail their schema.
- Why: slower onboarding; invalid examples mislead.
- Severity: MINOR (MAJOR if examples contradict schema).
- Fix: valid examples for main operations and errors.
- Sources: `oas3-valid-schema-example` in Rate My OpenAPI [T-RMOA-SRC]; examples 10% in
  [T-POSTMAN].

**DOC-06 Numbers without meaning**
- Detect: numeric fields with no unit, period, baseline or precision in name or description.
- Why: misinterpretation of metrics by clients and users.
- Severity: MINOR.
- Fix: unit in name or schema description, period and reference stated.
- Sources: AIP-140 [S-AIP-140]; J.

**DOC-07 Stale or overstated standards**
- Detect: a contract or guide citing RFC 7807 as current, `Deprecation: true`, OpenAPI 3.1
  documents using `nullable` or boolean `exclusiveMaximum`, Internet-Drafts (RateLimit,
  Idempotency-Key) described as RFCs, or reliance on retired tools.
- Why: implementers follow superseded rules; claims of compliance cannot be checked.
- Severity: MINOR.
- Fix: cite RFC 9457, RFC 9745 syntax, JSON Schema 2020-12 forms (`type: [string, "null"]`),
  and "draft-ietf-httpapi-…-NN, work in progress" for drafts.
- Sources: [C-8]; [C-9]; [C-46]; [C-11]; [C-12]; [C-71]; [C-75].

## 9. ASY - async, long-running, idempotency, events, streaming

**ASY-01 Retry-unsafe creation**
- Detect: POST that creates resources or charges money with no idempotency key and no
  natural unique key; client SDKs retrying POST.
- Why: duplicates on network retry.
- Severity: MAJOR (BLOCKER for payments).
- Fix: `Idempotency-Key` header (IETF draft-09, Nov 2026) with stored results, or
  client-generated IDs with PUT.
- Sources: [S-IDEMP]; idempotency 27% of Agent Usability [T-POSTMAN].

**ASY-02 Long-running work inside the request**
- Detect: operations documented to take seconds to minutes; synchronous processing of
  uploads/exports; client timeouts in code.
- Why: timeouts, retries that duplicate work, resource exhaustion.
- Severity: MAJOR.
- Fix: 202 Accepted + operation/status resource (or LRO pattern), callback/webhook on
  completion.
- Sources: [S-RFC9110] §15.3.3; AIP-151 [S-AIP-151]; [S-MSFT]; Server Timeout practice
  [P-TRAN21].

**ASY-03 Unsigned or replayable webhooks**
- Detect: webhook payloads without signature, timestamp or event ID; no verification guidance.
- Why: forged or replayed events.
- Severity: MAJOR.
- Fix: HMAC or asymmetric signatures over ID + timestamp + body; reject stale timestamps;
  Standard Webhooks conventions.
- Sources: [S-STDWEBHOOKS]; [B-JIN].

**ASY-04 Exactly-once or ordering assumed over at-least-once delivery**
- Detect: event consumers or webhook handlers without dedup by event ID; logic depending on
  arrival order with no sequence/version field.
- Why: duplicates and reordering are normal in at-least-once systems; double effects.
- Severity: MAJOR.
- Fix: idempotent receivers keyed on event ID; sequence numbers or versions; document delivery
  guarantees.
- Sources: Idempotent Receiver [S-EIP-IDEMP]; CloudEvents `id`/`source` uniqueness
  [S-CLOUDEVENTS].

**ASY-05 Polling proliferation**
- Detect: clients must poll frequently for state; no conditional GET, webhook, SSE or
  subscription.
- Why: load and latency.
- Severity: MINOR.
- Fix: conditional requests, push channels.
- Sources: Polling proliferation [P-IRC-SMELLS]; Conditional Request [S-MAP].

**ASY-06 Untyped streams and events**
- Detect: SSE/NDJSON endpoints described as `application/json` with an array; events without
  schema, type, ID or version; no AsyncAPI description.
- Why: consumers cannot validate or evolve.
- Severity: MINOR.
- Fix: OpenAPI 3.2 sequential media types with `itemSchema`; AsyncAPI for event channels;
  CloudEvents envelope.
- Sources: [S-OAS32]; [S-ASYNCAPI]; [S-CLOUDEVENTS].

**ASY-07 Stream not resumable**
- Detect: an SSE endpoint whose events carry no `id`, that ignores `Last-Event-ID` on
  reconnection, or that documents no replay window (how long and how many events can be
  resumed).
- Why: reconnection is automatic and frequent (mobile networks, proxies, deploys); without ids
  clients lose or duplicate events.
- Severity: MAJOR (MINOR for purely ephemeral streams that say so).
- Fix: a monotonic or unique event `id`, resume from `Last-Event-ID` within a documented window,
  a defined answer when the window has passed (start over, or 204 to stop), dedup by id on the
  client.
- Sources: [C-35]; [C-53].

**ASY-08 Stream without heartbeat or with buffering in the path**
- Detect: no comment heartbeat (`: ping`) on long-lived SSE; compression or proxy buffering
  enabled on the stream; no `X-Accel-Buffering: no` or equivalent where nginx-style proxies sit in
  front.
- Why: idle connections are dropped by proxies and load balancers; buffered events arrive late
  and in bursts.
- Severity: MINOR.
- Fix: a comment line every 15 seconds or so; disable buffering and compression for
  `text/event-stream`; document the reconnection delay with `retry`.
- Sources: [C-35]; [C-56].

**ASY-09 Stream without a documented end, error or unknown-event rule**
- Detect: no terminal event (or an undocumented sentinel such as `data: [DONE]`); errors after
  the 200 status sent with no documented `error` event type; no statement that clients must
  ignore unknown event types.
- Why: clients cannot tell completion from a dropped connection, cannot handle mid-stream
  failure, and break when a new event type is added.
- Severity: MAJOR.
- Fix: named event types listed in the contract (OpenAPI 3.2 `itemSchema` for
  `text/event-stream`), a terminal event, an error event in the problem-details shape, and a
  must-ignore rule for unknown types.
- Sources: [C-35]; [C-41]; [C-57]; [C-58].

**ASY-10 Disconnect treated as cancel (or cancel only by disconnect)**
- Detect: server work abandoned when the stream closes, with no explicit cancel operation; or
  long work that keeps running with no way to cancel it.
- Why: normal reconnects cancel work the client still wants; or clients cannot stop costly work.
- Severity: MINOR.
- Fix: keep work alive across reconnects within the replay window; offer an explicit cancel
  (DELETE on the operation or a cancel action).
- Sources: [C-53]; [C-54].

**ASY-11 Stream authentication a browser cannot send**
- Detect: a browser-facing SSE or WebSocket endpoint that requires an `Authorization` header
  (the browser `EventSource` and `WebSocket` constructors cannot set one), or a long-lived token in
  the URL as the workaround; WebSocket with cookie auth and no `Origin` check.
- Why: clients fall back to leaking tokens in URLs and logs; cookie-authenticated WebSockets
  allow cross-site hijacking.
- Severity: MINOR (MAJOR with a long-lived token in the URL or a missing Origin check).
- Fix: cookies with CSRF and Origin checks, a short-lived single-use stream ticket, or a fetch-based
  client that can send headers; scrub tokens from logs.
- Sources: [C-35]; [C-36]; [C-61]; [C-55]. Related: SEC-06.

**ASY-12 Asynchronous operation without a status monitor**
- Detect: 202 with no `Location` to a status resource and no `Retry-After`; clients told to poll
  the target until it stops returning 404; no result link on completion; no retention or cancel
  rule for the status resource.
- Why: 202 promises nothing by itself; polling for a 404 to disappear cannot tell "not ready" from
  "never existed".
- Severity: MAJOR.
- Fix: 202 with `Location` and `Retry-After`; a status resource with `status`, timestamps and a
  problem-details `error`; a result link, or 303 See Other (which says the result is another
  resource) on success; DELETE to cancel; a stated
  retention period; idempotency key on the initial request.
- Sources: [C-1] §15.3.3; [C-54]; [S-AIP-151]; [C-6].

**ASY-13 Unsafe webhook delivery**
- Detect: the sender follows redirects, has no timeout, retries without backoff (or not at all),
  shares one signing secret across customers, cannot rotate secrets, or fetches arbitrary
  subscriber URLs without SSRF protection.
- Why: lost or duplicated events, amplification, cross-tenant forgery and internal network access.
- Severity: MAJOR.
- Fix: 2xx-only success, no redirects, a 15 to 30 second timeout, exponential backoff with jitter
  over days, honour 410 (disable) and `Retry-After`, a secret per endpoint with overlapping
  rotation, egress controls for subscriber URLs.
- Sources: [C-34]; [S-OWASP23] API7 and API10.

## 10. Counts

| Category | Smells | BLOCKER defaults |
| --- | --- | --- |
| HTTP | 14 | 1 |
| RES | 12 | 0 |
| ERR | 6 | 0 (ERR-03 escalates) |
| EVO | 13 | 3 |
| SEC | 13 | 4 (SEC-13 escalates) |
| PERF | 7 | 0 |
| CON | 6 | 0 |
| DOC | 7 | 1 |
| ASY | 13 | 0 (ASY-01 escalates for payments) |
| **Total** | **91** | **9** |

Retired IDs: none yet.
