# Async, streaming, webhooks and idempotency

Read this when designing or reviewing Server-Sent Events or other streaming responses,
long-running operations, webhooks, event payloads, WebSocket endpoints, or retry safety with
idempotency keys. Keys resolve in sources.md. Smells: ASY-01 to ASY-13.

## Contents
1. Choosing the mechanism
2. Idempotency and retries
3. Long-running operations
4. Server-Sent Events
5. Webhooks
6. Events: envelopes and delivery
7. WebSocket

## 1. Choosing the mechanism

| Need | Use |
| --- | --- |
| A result that takes seconds or more | 202 with a status resource (§3); optionally a webhook or push message on completion |
| Server-to-client updates while a client is connected, one direction | SSE (§4) |
| Server-to-server notifications | Webhooks (§5) |
| Bidirectional, low-latency messages | WebSocket (§7), described with AsyncAPI |
| Clients that cannot hold a connection or receive callbacks | Polling with conditional GET and `Retry-After` |

Combine them: a mobile app often shows an optimistic state, polls a status resource with
`Retry-After`, and is woken by a push message when it is ready; the status resource stays the
source of truth.

## 2. Idempotency and retries

- POST creation and every payment must be safe to retry (ASY-01): an `Idempotency-Key` header,
  or a client-chosen ID with PUT [O-S6]; [O-A11]; [O-W4].
- The Idempotency-Key header is an Internet-Draft (-09, November 2026), not an RFC [C-12]. Its
  model, which matches Stripe and most providers:
  - the key is scoped to the authenticated client (a composite of client identity and key), so
    one client cannot replay another's;
  - the server stores a fingerprint of the request; the same key with a different payload is
    **422**; a request while the first is still in flight is **409**; a missing key where it is
    required is **400**;
  - the first outcome is replayed for retries within a published retention period (at least
    24 hours; Stripe v2 keeps 30 days) [C-12]; [O-S6]; [O-S7].
- Implementation trap: a SELECT-then-INSERT check races; use a unique constraint on the key and
  record the outcome in the same transaction as the effect (J; the race is the one addyosmani's
  skill lists as a red flag, NOTICE.md).
- Clients retry only idempotent requests automatically, with exponential backoff and jitter,
  honouring `Retry-After` [C-1] §9.2.2; [O-W4].

## 3. Long-running operations

The asynchronous request-reply pattern [C-54]; [S-AIP-151]; [C-1] §15.3.3:
1. Validate synchronously; reject invalid requests with 4xx at once.
2. Return **202** with `Location` (the status resource) and `Retry-After`. Accept
   `Prefer: respond-async` and `Prefer: wait=N` (answer synchronously if done within N seconds)
   [C-6].
3. The status resource returns 200 with `status` (pending, running, succeeded, failed,
   cancelled, as an open enum), created and updated times, optional progress, and a
   problem-details `error` on failure.
4. On success: a result link in the status body, or **303 See Other** to the result (303 says
   "the answer is another resource"; the Azure pattern uses 302, which also works for a GET
   poll) [C-54]; [C-1] §15.4.4.
5. DELETE on the status resource (or a cancel action) cancels; state the retention period.
6. Use an idempotency key on the initial request, so a retry returns the same status resource.
Never make clients poll the target until it stops returning 404: "not ready" and "never
existed" look the same (ASY-12).

## 4. Server-Sent Events

The format is defined in the WHATWG HTML Living Standard §9.2 [C-35]:
- `Content-Type: text/event-stream`, UTF-8 only. Fields: `event` (type; default `message`),
  `data` (multi-line joins with LF), `id` (the last event ID), `retry` (reconnection delay in
  milliseconds, digits only); lines starting with `:` are comments; a blank line dispatches.
- Clients reconnect automatically after the `retry` delay and send `Last-Event-ID`. A non-200
  status or a wrong content type fails the connection without retry; **204 tells the client to
  stop reconnecting**.

Contract rules for an SSE endpoint:
- **Resumable** (ASY-07): every event that matters has an `id`; the server resumes after
  `Last-Event-ID` within a documented replay window and says what happens beyond it. MCP's
  streamable HTTP transport additionally sends a first event with an ID and empty data to prime
  reconnection, and treats event IDs as per-stream cursors [C-53].
- **Kept alive** (ASY-08): a comment heartbeat every 15 seconds or so; no compression or proxy
  buffering on the stream (nginx buffers by default; `X-Accel-Buffering: no` turns it off per
  response) [C-35]; [C-56].
- **Typed and finite** (ASY-09, ASY-06): list the event types and their payload schemas (OpenAPI
  3.2 `itemSchema` on `text/event-stream`, with `contentMediaType`/`contentSchema` for JSON in
  `data`; `contentSchema` is not validated automatically) [C-41]; a terminal event; an `error`
  event carrying problem details for failures after the 200; and a rule that clients ignore
  unknown event types. Anthropic's Messages API streams named events with a matching `type` in
  the JSON, `ping` events, mid-stream `error` events and an explicit unknown-event rule; OpenAI's
  Responses API streams typed events with a sequence number, while its Chat Completions stream
  ends with a `data: [DONE]` sentinel [C-57]; [C-58]; [C-59].
- **Disconnect is not cancel** (ASY-10): keep work alive across reconnects; offer explicit
  cancellation [C-53].
- **Auth** (ASY-11): browser `EventSource` cannot set headers, only `withCredentials`; use cookies
  with Origin and CSRF checks, a short-lived stream ticket, or a fetch-based client. Validate
  `Origin` (MCP requires it against DNS rebinding) [C-35]; [C-53].
- **Connections**: over HTTP/1.1 browsers allow about six connections per domain across all tabs;
  over HTTP/2 streams are multiplexed (default limit 100) [C-55]. Many tabs over HTTP/1.1 need one
  shared connection.
- POST-initiated streams (LLM-style) are not `EventSource`; they still use the same event format,
  and their resume story must be stated explicitly.

## 5. Webhooks

Use the Standard Webhooks conventions [C-34] (a community spec):
- Headers `webhook-id` (stable across retries, the receiver's dedup key), `webhook-timestamp`
  (Unix seconds) and `webhook-signature` (space-separated list, for rotation without downtime).
- Sign `id.timestamp.payload`: symmetric HMAC-SHA256 (`v1`, a secret per endpoint) or asymmetric
  ed25519 (`v2a`; `v1a` is deprecated). Receivers compare in constant time, reject timestamps
  outside a tolerance, and deduplicate by ID (ASY-03, ASY-04).
- Payload `{type, timestamp, data}` with dot-separated types (`invoice.paid`).
- Delivery (ASY-13): success is 2xx only; redirects are failures; 410 disables the endpoint;
  honour 429, 502, 504 and `Retry-After`; timeout 15 to 30 seconds; exponential backoff with
  jitter over days; HTTPS only; protect the sender against SSRF to internal addresses.
- Thin events (ID, type, time) that receivers follow with a fetch avoid versioning payloads;
  otherwise version the event schema and say which version a subscription receives
  (evolution-and-lifecycle.md §3).

## 6. Events: envelopes and delivery

- CloudEvents 1.0.2 envelope: required `id`, `source`, `specversion` ("1.0"), `type`; optional
  `time`, `subject`, `datacontenttype`, `dataschema`; `source` plus `id` is unique per event, so
  consumers can deduplicate on it [C-39]; [C-40].
- Delivery is at least once; ordering is not guaranteed unless a sequence or version is carried.
  Consumers are idempotent receivers (ASY-04) [S-EIP-IDEMP].
- Describe channels and messages with AsyncAPI 3.x (3.1.0 is current) [C-37]; [C-38].

## 7. WebSocket

- Servers that serve particular sites check `Origin` and refuse others; WebSocket is outside CORS,
  so cookie-authenticated sockets are open to cross-site hijacking without that check [C-36].
- The protocol prescribes no authentication; browsers cannot set custom headers on the handshake
  [C-36]; [C-61]. Prefer a short-lived ticket obtained over an authenticated HTTP call.
- Define application-level heartbeats, backpressure, message schemas (AsyncAPI) and a close-code
  policy; scrub tokens from logs if they appear in URLs (J).
