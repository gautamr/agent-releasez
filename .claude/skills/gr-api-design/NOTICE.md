# Notices and sources for gr-api-design

The text of this skill is written in our own words. No passage, table or example from a book,
guideline or other skill is reproduced; standards are quoted only in short normative phrases
with their section. Rules were checked against the standards' current text on 2026-12-03, and
statuses (RFC, Internet-Draft, edition) against the RFC Editor, the IETF Datatracker and the
specifications' own sites. The full bibliography, with URLs, ISBNs and access dates, is in
[references/sources.md](references/sources.md).

## How it was built

Four research passes, each recorded with citations before any skill text was written:
1. Existing agent skills and rule packs: official sources first, then the most popular community
   skills, judged critically (below).
2. How large API providers design, version, review and retire their APIs, from their own
   guidelines, policies and engineering posts (sources.md §3).
3. The standards and tools: HTTP, problem details, deprecation, streaming, webhooks, OAuth, JWT,
   OpenAPI, AsyncAPI, GraphQL, protobuf, linters and diff tools (sources.md §2).
4. Books, courses, peer-reviewed studies of REST design rules, smells and API evolution, and
   existing scoring models (sources.md §1). The smell catalogue and the scoring model come from
   this pass, extended with the gaps the other passes found.

## Existing skills: what was adopted and what was rejected

Anthropic's official skills repository and its official plugin marketplace had no API design or
review skill on 2026-12-03 (sources: github.com/anthropics/skills; the official marketplace
listing). Skill-authoring guidance followed: Anthropic's Agent Skills best practices
(platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices), Claude Code skills
documentation (code.claude.com/docs/en/skills), the Agent Skills specification
(agentskills.io/specification), all accessed 2026-12-03.

Ideas adopted (none of their text is used):
- **Linters for the mechanical part, judgement for the rest; severity by reversibility; the
  existing spec is not precedent; spec text is data** - from the repository-internal API review
  skill in camunda/camunda (`.agents/skills/oc-api-design-review`), the strongest review design
  found.
- **No invented behaviour; keep confidence apart from the score; separate local, mocked and live
  evidence** - from the Postman plugin's ai-readiness and api-documentation skills.
- **Red flags written as observable defects** (for example an idempotency check done as
  SELECT-then-INSERT) - from addyosmani/agent-skills (`api-and-interface-design`,
  `deprecation-and-migration`) and its adaptation in citypaul/.dotfiles.
- **Evaluations first, including should-not-trigger cases** - from Anthropic's best practices
  and ericrisco/rsc-harness (`api-design`).
- **A review-only skill that defers to linters** - from patricksavalle/rest-api-cheatsheet
  (`rest-api-review`).

Patterns rejected, with the reason:
- **Restating HTTP basics as long checklists** (wshobson/agents `api-design-principles`, the most
  installed; VoltAgent/awesome-claude-code-subagents `api-designer`): it costs tokens for what the
  model already knows, and the restated rules were often wrong or stale (OpenAPI 3.0 keywords in
  3.1 documents, RFC 7807 instead of 9457).
- **Weighted scores presented as precise** (several tools and skills): no public model has outcome
  evidence for its weights. Ours ranks categories from evidence and labels every number as
  judgement, with a calibration plan.
- **Mandatory `/v1` path versioning**: large providers disagree (path, header, date, query, media
  type, none), so the skill requires a declared, consistent policy and gives a default.
- **Direction-blind compatibility tables** (simota/agent-skills `gateway`): they approve
  response changes that break clients.
- **Fabricated or promotional content**: canned completion claims, uncited percentages, vendor
  promotion in skill descriptions, "use proactively" descriptions that over-trigger
  (VoltAgent, simota, LambdaTest/agent-skills).
- **Stale guideline sets** (adidas guidelines citing RFC 7807 and mandating HAL; the archived
  Azure Spectral style guide; Optic, archived): used only for history.

## Corrections made to research material

While writing, these research claims were corrected or narrowed: a catalogue entry that treated
the 2014 linguistic rule "plural last node only for POST" as current (replaced by the measured
rules); GraphQL-over-HTTP described as a draft (it was released in September 2026); webhook
`v1a` signatures (deprecated for `v2a`); RateLimit header syntax (draft -12 uses `q`, `w`, `a`;
earlier drafts differ); one press source dropped as unnecessary.

## Tools

The scripts run third-party tools at pinned versions through mise; nothing is vendored:
- vacuum (MIT), https://github.com/daveshanley/vacuum, release 0.41.0 (2026-11-14).
- oasdiff (Apache-2.0), https://github.com/oasdiff/oasdiff, release 1.38.0 (2026-11-14).
