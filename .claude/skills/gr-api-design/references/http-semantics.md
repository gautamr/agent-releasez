# HTTP semantics

Read this when choosing or reviewing methods, status codes, headers, conditional requests,
caching, content negotiation or data formats. It records the rules agents most often get wrong
and where each is settled; basics Claude already knows are not repeated. Keys resolve in
sources.md. Smells: HTTP-01 to HTTP-14, CON-04, CON-05, PERF-04.

## Contents
1. Methods
2. Status codes
3. Conditional requests and concurrency
4. Caching and negotiation
5. Data formats
6. Misconceptions, settled

## 1. Methods

- GET, HEAD, OPTIONS and TRACE are safe; PUT, DELETE and the safe methods are idempotent.
  Idempotency is about the intended effect, not about logs or revision history [C-1] §9.2.
- PATCH is neither safe nor idempotent unless made so (a conditional request, an idempotency
  key) [C-4]. Declare the patch format: JSON Merge Patch replaces arrays whole and uses null to
  mean "remove" [C-22], so it cannot set a field to null; JSON Patch is atomic and has a `test`
  operation for optimistic checks [C-21].
- PUT replaces the whole state. A "partial PUT" silently nulls omitted fields or makes adding a
  field breaking [C-1] §9.3.4; [O-A7].
- Content in a GET has no defined meaning and may be dropped [C-3] §4.5.1. For queries that
  outgrow the URL, offer POST alongside GET, or the QUERY method, now RFC 10008 (safe,
  idempotent, the query in the body, the body part of the cache key, `Accept-Query` to advertise
  formats) [C-13]. OpenAPI 3.2 describes it with a `query` operation [C-41]. Client, proxy and CDN
  support may lag: check before relying on it.
- Use only registered methods; do not invent methods or use OPTIONS for API metadata (use a
  well-known URI or a linked resource) [C-3] §4.5, §4.5.2.
- A custom action that does not fit a standard method is a POST to a sub-resource or a
  `:verb` suffix, per the profile's convention [S-AIP-136].

## 2. Status codes

- Use the most specific applicable code, falling back to the generic x00 code when in doubt;
  never map status codes one-to-one to application errors, and never redefine a code's meaning:
  intermediaries generate codes too [C-3] §4.6. The detail goes in the problem-details body.
- 401 means missing or invalid credentials and MUST carry `WWW-Authenticate`; 403 means
  understood and refused, and the client should not retry with the same credentials
  [C-1] §15.5.2, §15.5.4. For bearer tokens: `invalid_token` is 401, `insufficient_scope` is 403;
  with no credentials at all, send a bare `WWW-Authenticate: Bearer` without an error code [C-32].
- 404 instead of 403 to hide a forbidden resource is explicitly allowed [C-1] §15.5.4, and is the
  usual BOLA mitigation; apply it consistently so the difference never leaks existence.
- 422 is core HTTP since RFC 9110 (well-formed, understood content that cannot be processed);
  400 is malformed syntax or framing. Either is defensible for validation: pick one in the
  profile and use it everywhere [C-1] §15.5.1, §15.5.21.
- 405 MUST carry `Allow` [C-1] §10.2.1. 201 for creation carries `Location`. 204 has no body.
- 202 is deliberately noncommittal: its body should describe the status and point to a monitor;
  HTTP cannot resend a status later [C-1] §15.3.3. See async-and-streaming.md.
- 429 (too many requests) should explain the condition and may carry `Retry-After` [C-5].
  `Retry-After` is an HTTP-date or a non-negative integer number of seconds, nothing else
  [C-1] §10.2.3.
- 428 Precondition Required forces conditional writes to prevent lost updates [C-5].

## 3. Conditional requests and concurrency

- Contested writes need optimistic concurrency: an `ETag` on reads, `If-Match` on writes, 412 on
  mismatch, optionally 428 when the precondition is missing [C-1] §13; [C-5]; [S-AIP-154]. A
  `version` or `etag` field checked on write is the body-level equivalent.
- `If-None-Match` with 304 saves bandwidth and powers cheap polling.

## 4. Caching and negotiation

- A shared cache must not reuse a response to a request with `Authorization` unless the response
  explicitly allows it [C-2] §3.5. Personal data: `Cache-Control: private` or `no-store`.
  Reusable responses: even a short freshness lifetime helps [C-3] §4.9.1.
- A response that varies by a request header sends `Vary` [C-1] §12; [C-3] §4.9.4. A server that
  changes a cacheable response because of `Prefer` must send `Vary: Prefer` [C-6].
- `Prefer` (RFC 7240) already expresses `respond-async`, `wait`, `return=minimal` and
  `return=representation`; servers may ignore preferences, must ignore unknown ones, and report
  honoured ones in `Preference-Applied` [C-6]. Prefer it over private flags (HTTP-14).
- Integrity and signing: `Content-Digest` and `Repr-Digest` replace the obsolete `Digest` header
  [C-14]; HTTP Message Signatures sign chosen components (method, target, headers, digest), not
  just the body [C-15].

## 5. Data formats

- Timestamps: RFC 3339 with an offset. Since RFC 9557, `Z` means "UTC known, local offset
  unknown", which differs from `+00:00` ("UTC is the preferred reference") [C-18]. Seconds
  included, uppercase `T` and `Z` [C-24].
- Numbers: only integers within ±(2^53−1) are exact across JSON parsers; send larger integers
  (64-bit IDs, counters) as strings, and money as integer minor units or a decimal string with a
  currency code [C-24]; [S-RFC8259] §6.
- Binary in JSON is base64url [C-24] and costs about a third more bytes; large files go through
  a separate upload and are referenced by ID (PERF-07).
- Unknown members must be ignored by receivers (I-JSON's must-ignore rule) [C-24]; duplicate
  member names are not interoperable [C-23].
- UUIDs are identifiers, not secrets: "MUST NOT be used as security capabilities"; v7 encodes the
  creation time [C-19].
- Every number says what it is: unit, period, reference, precision (DOC-06).

## 6. Misconceptions, settled

| Claim | Settled by |
| --- | --- |
| "PUT and PATCH are both idempotent" | PATCH is not, unless made so [C-4] |
| "403 for a missing token" | 401 with `WWW-Authenticate` [C-1] §15.5.2 |
| "404 to hide authorisation failures is wrong" | Explicitly allowed [C-1] §15.5.4 |
| "200 with `success: false` is fine for errors" | Use the applicable status; detail in the body [C-3] §4.6 |
| "422 is WebDAV-only" | Core HTTP since RFC 9110 [C-1] §15.5.21 |
| "POST for every query" | Loses caching and safe retries; QUERY or GET plus POST [C-3] §4.5.1; [C-13] |
| "`Retry-After: 1500` means 1.5 s" | Seconds only, or an HTTP-date [C-1] §10.2.3 |
| "Merge Patch can set null" | Null means remove [C-22] |
| "`Z` equals `+00:00`" | Not since RFC 9557 [C-18] |
| "UUIDs are unguessable, so no auth check" | Not capabilities [C-19] |
| "OPTIONS for API metadata" | Use a well-known URI or link [C-3] §4.5.2 |
