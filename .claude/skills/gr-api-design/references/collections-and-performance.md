# Collections and performance

Read this when designing or reviewing list operations, pagination, filtering, sorting, field
selection, batch operations, payload size and caching for performance. Keys resolve in
sources.md. Smells: PERF-01 to PERF-07, CON-03, SEC-05, EVO-13.

## Contents
1. Pagination
2. Filtering, sorting, field selection
3. Batch and bulk
4. Payload size and chattiness

## 1. Pagination

- Every list that can grow is paginated **from the first release**; adding pagination later is
  a breaking change, because old clients read the first page as the whole list (PERF-01, EVO-13)
  [O-A6]; [O-M2].
- Opaque cursor tokens keyed on a stable sort order, not offsets, for anything large or changing:
  offsets skip or repeat items under concurrent writes and get slow at depth (PERF-03)
  [O-A6]; [S-ZALANDO].
- A documented default page size and a server-enforced maximum (PERF-02, SEC-05) [O-A6];
  [C-27] API4. Clamping a larger request to the maximum is fine (AIP-158 does) as long as a next
  token is returned; rejecting it with 400 is also fine. The smell is truncating with no way to
  continue [O-G6].
- Clients stop when the next token is absent, not when a page is short [O-A6]. Tokens expire and
  are bound to the query that made them; changing filters with an old token is a 400 (J).
- Where the link goes is a house choice: a `next` URL or token in the body (most providers), or
  `Link: <…>; rel="next"` headers [C-7]; [O-G6]. Body links are easier for most clients; header
  links keep bodies clean. Pick one across the API (CON-03).
- Total counts are expensive and often wrong on large or changing data; omit them, or label them
  as estimates [O-M1]; [S-ZALANDO].
- GraphQL: Relay connections (`edges`, `node`, `cursor`, `pageInfo`, `first`/`after`), ordering
  consistent between pages, negative arguments are errors [C-52].

## 2. Filtering, sorting, field selection

- Filters are query parameters on the collection with documented semantics (exact, prefix,
  range), types and bounds; a filter language (AIP-160 style) only when simple parameters stop
  working [S-AIP-121].
- Sorting: one documented syntax across the API, and a stable tie-breaker (the ID) so cursors are
  deterministic (CON-03; J for the tie-breaker).
- Field selection or expansion (`fields=`, field masks, `expand[]=`) for representations that
  are expensive or large; an explicit opt-in keeps the default small (PERF-05)
  [O-S10]; [B-GEEWAX]; [S-MAP].
- Summary representations in lists, detail on the member resource; list items should not be as
  heavy as detail views.

## 3. Batch and bulk

- Batch get (`GET /items?ids=` with a maximum, or a `:batchGet` action) removes N+1 call chains
  (PERF-06) [S-MAP] Request Bundle.
- Batch writes must define atomicity: all-or-nothing, or a per-item result with per-item
  problem details. Say which. Bound the batch size (J; [C-27] API4 for the bound).

## 4. Payload size and chattiness

- Large binaries go through a separate upload (multipart or a signed URL) and are referenced by
  ID; base64 inside JSON adds about a third and defeats streaming and resumption (PERF-07)
  [S-RFC4648].
- Compression for large JSON responses, except on streams where it causes buffering
  (async-and-streaming.md).
- Conditional GET (`ETag` and `If-None-Match`, 304) makes polling cheap; a push channel (webhook,
  SSE) removes it (ASY-05, PERF-04) [C-1] §13; [C-2].
- Mobile clients on high-latency networks suffer most from chatty designs; count the round trips
  for the main screens (RES-08, PERF-06) [P-IRC-SMELLS].
