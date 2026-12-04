# Errors

Read this when designing or reviewing error responses, validation errors and retry signals.
Keys resolve in sources.md. Smells: ERR-01 to ERR-06, HTTP-03, HTTP-06, HTTP-13.

## Contents
1. The shape
2. What clients may rely on
3. Validation errors
4. Retry and rate-limit signals
5. Provider shapes, for comparison

## 1. The shape

- Default: Problem Details, RFC 9457 (it obsoletes RFC 7807), media type
  `application/problem+json`, with `type` (a stable URI; default `about:blank`), `title`,
  `status`, `detail`, `instance` and extension members [C-8].
- Add a stable machine-readable `code` extension member (or rely on `type` alone) and document
  every value; this is what clients branch on (ERR-02) [O-A15]; [O-S8].
- `status` in the body is advisory and must match the HTTP status; `title` does not change
  between occurrences; clients should not parse `detail` or dereference `type` automatically
  [C-8].
- Several problems at once: report the most relevant one; generic "batch of errors" types map
  poorly onto HTTP [C-8]. Field-level validation is the exception (§3).
- The status code still carries the class of outcome; never 200 with an error body (HTTP-03)
  [C-3] §4.6; [P-KOTSTEIN21] rule 27.
- One shape for every operation, including errors produced by the framework, the gateway and
  authentication middleware (ERR-01) [P-KOTSTEIN21] rule 73.
- Never leak internals: stack traces, SQL, upstream messages, other users' data. Log them with a
  correlation ID and return the ID (ERR-03) [S-OWASP23] API8.

## 2. What clients may rely on

- The status code and the machine-readable code are contract; changing either for the same
  condition is a breaking change. Message text is not contract, provided a code existed from the
  start; where it did not, clients parse text and the text freezes [O-A15]; [O-G4]; [O-M1].
- Clients must handle unknown status codes by class and unknown error codes generically
  [C-3] §4.6; document that rule.

## 3. Validation errors

- Return every invalid field at once, each with a JSON Pointer to the input and a reason code,
  as an extension member (for example `errors: [{pointer, code, detail}]`) (ERR-05) [C-8] §3;
  [C-20].
- 400 or 422, per the profile (http-semantics.md §2). Agents and form UIs self-correct from
  pointers; they cannot from prose.

## 4. Retry and rate-limit signals

- Say which errors are transient: 429 and 503 with `Retry-After` (seconds or HTTP-date), 409 for
  conflicts the client can resolve, 5xx only for server faults (ERR-06, HTTP-06) [C-1] §10.2.3;
  [C-5].
- RateLimit header fields are an Internet-Draft (-12, November 2026), not an RFC: `RateLimit-
  Policy` (`q` quota, `w` window) and `RateLimit` (`a` available, `w`). Earlier drafts used other
  names (`RateLimit-Limit`, `-Remaining`, `-Reset`), and widespread `X-RateLimit-*` headers
  predate both. If sent with `Retry-After`, `Retry-After` wins. Cite the draft as work in progress
  and say which syntax you implement [C-11].
- A lower limit or a new quota is a breaking change for existing clients (EVO-12).

## 5. Provider shapes, for comparison

| Provider | Error body | Note |
| --- | --- | --- |
| Zalando, adidas | RFC 9457 problem JSON | Guidelines make it a MUST [O-Z1]; [O-AD1] |
| Google | `google.rpc.Status` with mandatory `ErrorInfo {reason, domain, metadata}` | Reason is contract [O-A15] |
| Azure, Microsoft Graph | `error {code, message, target, details, innererror}`, `x-ms-error-code` header | [O-M1]; [O-M5] |
| Stripe | `error {type, code, decline_code, message, param, doc_url}` | `param` points at the input [O-S8] |
| PayPal | `{name, message, debug_id, details[{field, issue, …}]}` | [O-PP1] |
| Slack | 200 with `ok: false, error: "code"` | An anti-pattern for new HTTP APIs [O-SL1] |

The richer proprietary shapes carry what RFC 9457 extension members can carry too; choose RFC
9457 unless an ecosystem already standardised on another shape.
