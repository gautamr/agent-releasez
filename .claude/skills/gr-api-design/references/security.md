# Security at the interface

Read this when designing or reviewing authentication, authorisation, tokens, CORS, rate limits,
input bounds or URL inputs. It covers what is visible in a contract and its handlers; a full
security review of a change touching login, tokens or personal data also goes to a security
reviewer. Keys resolve in sources.md. Smells: SEC-01 to SEC-13, ERR-03, ASY-03, ASY-11, ASY-13.

## Contents
1. OWASP API Security Top 10 (2023), mapped to smells
2. Authentication and tokens
3. Authorisation: object, property, function
4. Resource consumption and abuse
5. CORS and browsers
6. What a contract review cannot prove

## 1. OWASP API Security Top 10 (2023), mapped to smells

The 2023 edition is current [C-27]. What static linting catches is limited: the Spectral and
vacuum OWASP rules cover API2, API4, API7, API8 and API9 reasonably; API1, API3, API5 and API6
need design and code review [C-60].

| Risk | What a reviewer can see | Smells |
| --- | --- | --- |
| API1 Broken object level authorisation | Handlers that load by a caller-supplied ID with no owner or tenant check; 403 vs 404 behaviour unspecified | SEC-02, SEC-09 |
| API2 Broken authentication | Operations without `security`; keys or tokens in URLs; Basic auth for users; JWT validation gaps | SEC-01, SEC-06, SEC-08, SEC-13 |
| API3 Broken object property level authorisation | One schema for create, update and read; writable server-owned fields; other users' personal data in responses | SEC-03, SEC-07 |
| API4 Unrestricted resource consumption | No bounds on strings, arrays, numbers, pages or uploads; no 429 | SEC-05, PERF-02 |
| API5 Broken function level authorisation | Admin operations sharing paths and scopes with user operations | SEC-04 |
| API6 Unrestricted access to sensitive business flows | Sign-up, OTP, invite, purchase with no limits or anti-automation | SEC-11 |
| API7 Server-side request forgery | `url`, `callbackUrl`, `imageUrl`, webhook targets fetched by the server | SEC-10, ASY-13 |
| API8 Security misconfiguration | `http` servers, permissive CORS, verbose errors, missing 401 and 500 responses | SEC-12, ERR-03 |
| API9 Improper inventory management | Undocumented routes, old versions still routed, no environment labels | DOC-02, EVO-07 |
| API10 Unsafe consumption of APIs | Upstream and webhook data trusted without signatures, schema checks, timeouts or redirect limits | ASY-03, ASY-13 |

## 2. Authentication and tokens

- OAuth 2.0 per the Security BCP (RFC 9700): authorisation code with PKCE for public clients;
  no implicit grant; no resource owner password grant; exact redirect URI matching;
  audience-restricted access tokens that resource servers refuse when not meant for them;
  sender-constrained or rotating refresh tokens for public clients; never an access token in a
  URL query [C-28]. OAuth 2.1 consolidates this but is still a draft [C-29].
- JWT validation per RFC 8725 (an update is in the RFC Editor queue; re-check before citing):
  an algorithm allow-list, never the algorithm from the token header; `iss` and `aud` checks;
  explicit typing; separate validation rules for different kinds of token (SEC-13)
  [C-30]; [C-31].
- Bearer tokens over TLS only, short-lived (an hour or less) and audience-restricted [C-32].
- Machine-to-machine: client credentials, or asymmetric client authentication (mTLS,
  `private_key_jwt`) [C-28]. API keys identify an application, not a user.
- Publish authorisation server metadata (RFC 8414); OpenAPI 3.2 can point to it with
  `oauth2MetadataUrl` [C-28]; [C-41].
- Cookies for browser sessions are legitimate, but then every state change needs CSRF
  protection (a request-specific token, SameSite, Origin checks) [C-3] §4.10.

## 3. Authorisation: object, property, function

- **Object level** (SEC-02): every ID the caller supplies, in the path, query or body, is checked
  against the caller in the data access, deny by default; database row-level security is a
  strong second line. Test it with two identities [C-27] API1; [C-62].
- **Property level** (SEC-03, SEC-07): separate input and output schemas; server-owned fields
  (`id`, `ownerId`, `role`, `createdAt`, balances) are `readOnly` or absent from inputs; request
  bodies reject unknown properties; responses carry only what this caller may see [C-27] API3.
- **Function level** (SEC-04): privileged operations need their own scope or role, enforced
  server-side, declared per operation in the contract [C-27] API5.
- Return 404 for resources outside the caller's visibility, consistently (SEC-09) [C-1] §15.5.4.
- UUIDs and other unguessable IDs are not authorisation [C-19].

## 4. Resource consumption and abuse

- Bounds on every input: `maxLength`, `maxItems`, `minimum`/`maximum`, anchored patterns, upload
  size, page size; enforced by the server, not just declared (SEC-05) [C-27] API4; [C-60].
- Rate limits per identity (and per client address before authentication), signalled with 429,
  `Retry-After` and, optionally, the draft RateLimit fields (errors.md §4) [C-5]; [C-11].
- Sensitive flows (sign-up, login, OTP, password reset, invitations, purchases, posting) get
  per-flow limits, step-up checks and monitoring (SEC-11) [C-27] API6.
- GraphQL needs depth and cost limits; most public schemas allow very large worst-case responses
  [P-WITTERN19].

## 5. CORS and browsers

- CORS relaxes the browser's read restriction; it is not access control. Reflecting any `Origin`
  together with `Access-Control-Allow-Credentials: true` lets other sites read logged-in users'
  data; a wildcard origin is never shared with credentialed requests; a dynamic
  `Access-Control-Allow-Origin` needs `Vary: Origin` (SEC-12) [C-33].
- `Access-Control-Allow-Origin: *` is safe only for content anyone could fetch with curl; never
  for content protected by network location [C-33].
- Browser `EventSource` and `WebSocket` cannot send an `Authorization` header; WebSocket is not
  covered by CORS and must check `Origin` (ASY-11) [C-35]; [C-36]; [C-61].

## 6. What a contract review cannot prove

A contract can show that authentication is declared and inputs are bounded; it cannot show that
the handler checks ownership, that bounds are enforced, or that errors do not leak. Read the
handlers when they are available, and when they are not, say the security findings are
contract-only. For runtime evidence, Schemathesis can test a running instance (including
missing-auth and, with two identities, object-level authorisation checks), but only against a
local or test environment the request allows [C-62].
