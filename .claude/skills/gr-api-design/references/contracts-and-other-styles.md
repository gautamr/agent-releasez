# Contracts and other API styles

Read this when writing or reviewing the OpenAPI or AsyncAPI document itself, choosing between
OpenAPI 3.1 and 3.2, or reviewing a GraphQL or gRPC contract. Keys resolve in sources.md. Smells:
DOC-01 to DOC-07, ASY-06.

## Contents
1. OpenAPI 3.1 and 3.2
2. Schemas
3. Documentation quality
4. Companion specifications
5. GraphQL
6. gRPC and protobuf
7. Evidence tools beyond the bundled scripts

## 1. OpenAPI 3.1 and 3.2

- OpenAPI 3.2.1 (September 2026) is current; 3.2.0 was released in September 2025, 3.1.2 the
  same day [C-41]; [C-42]; [C-43]. 3.1 aligned the Schema Object with JSON Schema 2020-12
  (`jsonSchemaDialect` sets the default dialect) [C-41].
- 3.2 adds, among others: the `query` operation (QUERY method) and `additionalOperations` for
  other methods; `in: querystring` for the whole query string; **sequential and streaming media
  types** with `itemSchema` (`text/event-stream`, `application/jsonl`, `application/x-ndjson`,
  `application/json-seq`); positional multipart encoding; nested tags with `summary`, `parent`
  and `kind`; `$self`; reusable `mediaTypes` in components; response `summary`; example
  `dataValue` and `serializedValue`; the OAuth device flow and `oauth2MetadataUrl`; a
  `deprecated` flag on security schemes; guidance for `Link` and `Set-Cookie` headers [C-41].
- A `requestBody` on GET or DELETE "SHOULD be avoided" [C-41].
- Choose 3.2 when you stream (SSE, JSON Lines) or use QUERY and your tools support it (Spectral
  from 6.17.0, vacuum and oasdiff support 3.2) [C-68]; [C-69]; [C-70]; otherwise 3.1.

## 2. Schemas

- 3.1 and later use JSON Schema 2020-12 forms: `type: [string, "null"]`, not `nullable`;
  numeric `exclusiveMaximum`, not a boolean; `examples` arrays (DOC-07) [C-46].
- Separate request and response schemas where server-owned fields exist (`readOnly`/`writeOnly`
  or distinct schemas) (SEC-03).
- Request bodies: `additionalProperties: false` is reasonable and blocks mass assignment.
  Response bodies used for client generation stay open, so adding a field is not breaking
  (EVO-04) [O-PP3].
- Every input bounded; formats declared (`date-time`, `uuid`, `int64` as a string where
  needed); enums documented as open when they are outputs (EVO-03).
- Polymorphism with `oneOf` and a `discriminator` is hard for generated clients; prefer it only
  when the variants really differ [C-63] (Redocly's polymorphism subscore exists for this
  reason).

## 3. Documentation quality

- Every operation: a unique verb-noun `operationId`, a summary, a description of purpose, side
  effects and constraints; every parameter described (DOC-04).
- Valid examples for the main success and error cases; examples that fail their schema are worse
  than none (DOC-05).
- No invented behaviour: if a limit, retry rule or error is unknown, say it is unknown rather
  than filling the gap with a plausible guess. Invented certainty misleads people and agents
  more than a visible gap does.
- The contract matches the code: generate one from the other, or test it (contract tests,
  Schemathesis) (DOC-02) [P-RBCTEST].

## 4. Companion specifications

- **Arazzo 1.1** describes multi-step workflows over one or more OpenAPI or AsyncAPI
  descriptions; Redocly `respect` runs them as tests; vacuum lints them [C-44]; [C-63]; [C-64].
- **Overlay 1.2** patches a generated description (update, remove, copy by JSONPath) without
  editing it [C-45].
- **AsyncAPI 3.x** for event channels and WebSocket messages; it has no dedicated SSE binding,
  so describe SSE in OpenAPI 3.2 [C-37].
- **api-catalog** (RFC 9727) at `/.well-known/api-catalog` publishes the inventory of APIs, a
  direct answer to OWASP API9 [C-26].
- **JSON:API 1.1** if a project adopts it: its media type rules (415, 406) and "`data` and
  `errors` never together" apply [C-47].

## 5. GraphQL

- The latest spec edition is September 2026; September 2025 added OneOf input objects, schema
  coordinates and descriptions on documents. The GraphQL over HTTP spec was released alongside
  September 2026 [C-48]; [C-49]; [C-50]; [C-51].
- Over HTTP: mutations never over GET (405 with `Allow`); with the
  `application/graphql-response+json` media type, a response with non-null `data` is 2xx and
  request failures use 4xx or 5xx; only the legacy `application/json` mode answers 200 with
  `errors`. So HTTP-03 applies to GraphQL in the new media type, not the legacy one [C-51].
- Evolution: versionless, `@deprecated(reason:)`, per-field usage tracking, schema diff in CI;
  enum additions are "dangerous" for clients with exhaustive switches [O-GQ2]; [O-G5].
- Lists use Relay connections; depth and cost limits are required (OWASP API4) [C-52];
  [P-WITTERN19].

## 6. gRPC and protobuf

- Use Google's AIPs directly [S-AIP-121]: resource-oriented design, standard methods, AIP-180
  compatibility (no new required fields, no type changes even when wire-compatible, no moving
  fields in or out of `oneof`, no default changes, no resource renames) [C-66].
- `buf breaking` categories, strictest first: FILE (default), PACKAGE, WIRE_JSON (the recommended
  minimum when JSON transcoding, Connect or gRPC-Gateway is used), WIRE [C-65]. Google's
  `api-linter` checks protos against the AIPs [C-67].
- HTTP smells apply only to the HTTP/JSON transcoding surface.

## 7. Evidence tools beyond the bundled scripts

| Tool | Use it for | Limits |
| --- | --- | --- |
| Spectral (+ OWASP ruleset v2) | A project already on Spectral rulesets; vacuum reads the same rulesets | No score; no runtime [C-68]; [C-60] |
| Redocly CLI `lint`, `score` | Configurable lint; an experimental 0-100 agent-readiness score with ten subscores | Score is experimental [C-63] |
| Schemathesis | Property-based tests against a running local or test instance; missing-auth and two-identity object-level checks | Randomised: record seed and version; never against production [C-62] |
| Prism | Mock server and validation proxy for contract drift | 3.2 support not stated [C-73] |
| buf, api-linter | Protobuf lint and breaking changes | Semantics [C-65]; [C-67] |
| 42Crunch audit | Commercial security score (30 security + 70 data validation) | Proprietary weights [C-74] |
| Avoid | Optic (archived), Rate My OpenAPI (shut down), Zally (last release 2022, 3.1+ unclear) | [C-71]; [C-75]; [C-72] |
