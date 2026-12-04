# Evolution and lifecycle

Read this when deciding what counts as a breaking change, choosing a versioning scheme, setting
stability levels, planning a deprecation or removal, or reviewing a change against a published
contract. It summarises how large API providers do it and what their failures teach. Keys
resolve in sources.md. Smells: EVO-01 to EVO-13, DOC-07.

## Contents
1. What breaks clients
2. What clients must tolerate
3. Versioning: the choices and a default
4. Stability levels
5. Deprecation and removal
6. Providers compared
7. Failures to learn from
8. Review and CI practice

## 1. What breaks clients

Every provider surveyed draws the same line: additive change needs no new version; anything
else is breaking [O-S1]; [O-G1]; [O-A12]; [O-M4]; [O-Z1].

Breaking, structurally (a diff tool sees these):
- removing or renaming an operation, field, parameter, enum value or media type;
- changing a type or format;
- a new required request field, parameter or header, or an optional one becoming required;
- tightening validation (shorter maximum, new pattern, narrower enum);
- in responses: a field becoming optional or nullable, a new enum value in a closed enum.

Breaking, semantically (a diff tool does not see these; the review must) [O-A12]; [O-G4]:
- a changed default value, unit, timezone, rounding, ordering or meaning under the same name;
- a different status code or error code for the same condition;
- new or changed authentication, scopes or authorisation rules;
- pagination, a limit or a cap added to an existing operation (EVO-13);
- a lower rate limit, a new quota, a price, tier or terms change (EVO-12) [O-SL3]; [O-M5];
- undocumented behaviour clients rely on (Hyrum's law): AWS gave a year's notice before
  removing whitespace from XML responses [O-W2]; Google protects relied-on behaviour [O-A12].

Direction matters: a change that is safe in a request (a field becomes optional) is breaking in
a response, and the reverse. oasdiff checks direction; read its error and warning levels with
that in mind.

## 2. What clients must tolerate

Evolution is only additive if clients were told, up front, to:
- ignore unknown fields (do not close response schemas with `additionalProperties: false` for
  generated clients, EVO-04) [O-Z1]; [O-PP3]; [C-24];
- handle unknown enum values: declare output enums open ("extensible") from day one, and adding
  a value becomes additive (EVO-03) [O-Z1]; [O-M2];
- handle unknown status codes by class and unknown error codes generically [C-3] §4.6;
- follow links and treat IDs and URLs as opaque [O-G8]; [O-M6].

Providers disagree on whether an enum addition is breaking (GitHub REST and the Graph policy say
no; GitHub GraphQL calls it "dangerous"; Graph's own guidelines call some additions breaking)
[O-G1]; [O-G5]; [O-M5]; [O-M6]. The disagreement disappears if enums are declared open from the
start.

## 3. Versioning: the choices and a default

| Choice | Who | Trade-off |
| --- | --- | --- |
| Major version in the path (`/v1`) | Google, Microsoft Graph, PayPal, Twilio, Atlassian, Stripe `/v1` and `/v2` | Visible and easy to route; invites big-bang rewrites |
| Date version in a header | Stripe (`Stripe-Version`), GitHub (`X-GitHub-Api-Version`), LinkedIn | Fine-grained, needs a layer that serves old versions; invisible unless echoed |
| Date version as a query parameter | Azure (`api-version`, required), AWS | Explicit; clutters URLs |
| Version in the media type | Zalando, adidas, Heroku | Purist; weak tooling support |
| No versions, additive only | GraphQL providers, Zalando's preference | Needs per-field usage data and discipline |

Sources: [O-A14]; [O-M6]; [O-PP3]; [O-TW1]; [O-AT2]; [O-S1]; [O-S7]; [O-G1]; [O-LI1]; [O-M1];
[O-W2]; [O-Z1]; [O-AD1]; [O-H1]; [O-G5]. Only 517 of 3,075 OpenAPI APIs studied consistently
used a major version for their breaking changes [P-SERBOUT-SEMVER], so whatever the scheme,
the discipline is the hard part.

**Default for this skill** (a profile may choose differently):
- a path major that you expect never to change, plus strictly additive evolution;
- a dated version header only when there are external consumers and a layer that can serve old
  versions (Stripe's version change modules are the reference design [O-S1]);
- a request without a version is rejected or pinned at first use, never served the latest; the
  effective version is echoed in a response header (EVO-09) [O-H1]; [O-M1]; [O-LI1];
- breaking releases batched on a predictable calendar, at most twice a year (Stripe moved to
  named releases twice a year plus monthly additive ones in 2024 [O-S4]);
- a published support window: at least 12 months for public APIs, 24 when consumers are
  businesses, counted from the moment the replacement reaches parity. Windows in practice range
  from indefinite (Stripe, AWS) through 3 years (Azure GA, Salesforce), 24 months (GitHub, Graph)
  and 12 months (Shopify, LinkedIn) to 6 months (Atlassian) [O-S13]; [O-M3]; [O-SF1]; [O-G1];
  [O-M6]; [O-SH1]; [O-LI1]; [O-AT1].

GraphQL: versionless with `@deprecated(reason:)`, per-field usage tracking and CI breaking-change
checks; calendar versions (Shopify) only for very large partner ecosystems [O-GQ2]; [O-SH1].
Events and webhooks: thin events (ID, type, time) that clients follow up with a fetch, or an
explicitly versioned event schema echoed in a header [O-S3]; [O-S7].

## 4. Stability levels

- Label every operation or surface: alpha or experimental (may change without notice), beta or
  preview (time-boxed, short published expiry), stable or GA (the full compatibility promise)
  [O-A13]; [O-M2]; [O-M3].
- Azure requires previews before GA and expires previews 90 days after a newer one; Google
  time-boxes beta at about 90 days and removes betas after about 180 days of deprecation
  [O-M2]; [O-M3]; [O-A13]; [O-A14].
- In review, a breaking change on an explicitly unreleased or preview surface is MINOR with a
  changelog note; on a stable one it is a BLOCKER (scoring.md §7).

## 5. Deprecation and removal

Deprecation is a process, not a date [O-G2]; [O-M7]; [O-Z1]; [O-AT1]:
1. Announce with dates in the changelog, by direct notice to known consumers, and in the docs,
   with a migration guide.
2. Signal at runtime: `Deprecation: @<unix-seconds>` (RFC 9745; a Structured Field Date, not
   `true`, not an HTTP-date), `Sunset: <HTTP-date>` (RFC 8594, Informational) never earlier than
   the deprecation date, and `Link: <guide>; rel="deprecation"` [C-9]; [C-10]; [C-16]. Mark the
   contract `deprecated: true` too (EVO-06, EVO-10).
3. Measure use per version, operation and field; do not remove while material use remains
   without direct outreach; Graph shortens its window only on demonstrated non-use [O-Z1];
   [O-M5]; [O-S3].
4. Remove only after the published window, and only once the replacement has parity (EVO-11)
   [O-AT2]. A removed version answers 410 with a link to the guide [O-G1]; [O-SF1].

Deprecated is not removed: only about 5 to 8% of deprecated operations studied were ever
removed [P-DILAURO22]. Either remove on schedule or stop calling it deprecated.

Known consumers (internal APIs): agree removal with them (Zalando requires consent) [O-Z1].
Consumer-driven contract tests (Pact) fit known consumers; public APIs need provider-side schema
diffing instead [O-P1]; [O-P2].

## 6. Providers compared

| Provider | Scheme | Version sent in | Window | Deprecation signal | Idempotency |
| --- | --- | --- | --- | --- | --- |
| Stripe | Dated, named majors twice a year | `Stripe-Version` header; account pin | Old versions served via transformations | Changelog, version usage in its dashboard | `Idempotency-Key`, 24 h (v1) / 30 days (v2) |
| GitHub REST | Dated, only for breaking releases | `X-GitHub-Api-Version` | ≥ 24 months | Changelog, email, 410 when gone | none general |
| Google | Path major; dated interfaces | Path; header | Life of the major; beta ~180 days | Per stability level | `request_id` field |
| Azure | Dated `api-version` | Query, required | ≥ 3 years GA | Header, notices, email | `Repeatability-Request-ID` |
| Microsoft Graph | `/v1.0`, `/beta` | Path | ≥ 24 months | `Deprecation`, `Sunset`, `Link` | - |
| Shopify | Quarterly `YYYY-MM` | Path | ≥ 12 months | Dashboard alerts; silent fall-forward | - |
| Zalando | Avoid; media type if needed | `Accept` | Agreed with consumers | `Deprecation`, `Sunset`, usage monitoring | `Idempotency-Key` (MAY) |
| AWS | Dated per service | Query or body | De facto indefinite | Long notice | `ClientToken` |

Sources: [O-S1]; [O-S3]; [O-S4]; [O-S6]; [O-S7]; [O-G1]; [O-G2]; [O-A11]; [O-A13]; [O-A14];
[O-M1]; [O-M3]; [O-M6]; [O-M7]; [O-SH1]; [O-Z1]; [O-W2]; [O-W3]. Rows marked "-" were not
verified; see sources.md §3, "Gaps in the provider survey".

## 7. Failures to learn from

- **A week's notice.** Twitter ended free API access in February 2023 with about a week's notice
  and no prices at announcement, and cut off third-party clients under rules written down only
  afterwards [O-T5]; [O-T3]; [O-T4]. Reddit gave a major client about three weeks [O-T9].
  Commercial terms are part of the contract.
- **Policy through rate limits.** Slack's 2025 drop to one request per minute for
  non-Marketplace apps applied at once to new installs [O-SL3].
- **Sunset before parity.** Confluence v1 endpoints were scheduled for removal while v2 lacked
  equivalents, and the dates slipped [O-AT2].
- **Defaults that move.** Defaulting to the latest version breaks every unpinned client; Shopify's
  fall-forward runs retired-version clients against a contract they never tested [O-H1]; [O-SH1].
- **"Eventually"** as a deprecation date: consumers cannot plan [O-T8].
- **Version sprawl.** Monthly versions with a one-year life means up to twelve live versions;
  Stripe bounded its communication cost with twice-yearly majors [O-LI1]; [O-S4].
- **Retrofitted pagination, closed enums, clients parsing messages, URLs or IDs** [O-A6]; [O-A15];
  [O-G8]; [O-M6].

## 8. Review and CI practice

- Design review before code, against a written guideline, with recorded exceptions: Google's two
  reviewers with "not precedent" exceptions, Azure's Stewardship Board, Stripe's API review
  [O-A2]; [O-M1]; [O-S13].
- Machine-checked compatibility on every change: an OpenAPI diff (oasdiff, Azure's openapi-diff),
  GraphQL `findBreakingChanges`, `buf breaking` [O-M4]; [O-S14]; [O-GQ2]; [C-65].
- One contract drives the SDKs, docs and changelog [O-S14]; [O-M4].
- Tooling note: Optic is archived and Rate My OpenAPI has shut down; do not build a process on
  them [C-71]; [C-75].
