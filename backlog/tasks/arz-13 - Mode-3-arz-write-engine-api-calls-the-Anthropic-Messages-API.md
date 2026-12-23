---
id: ARZ-13
title: 'Mode 3: arz write --engine api calls the Anthropic Messages API'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-23T17:45:00Z'
labels: []
milestone: m-2
dependencies: []
priority: medium
type: feature
ordinal: 13000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
For CI and other machines. The engine sits behind the same writer trait as mode 2, takes the key from ANTHROPIC_API_KEY only, and its output meets the same check. The core still has no model dependency: the engine lives in arz-io or its own crate. The model id is configurable, with the default chosen in the plan.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 arz write --engine api saves a draft only when it passes arz check (test against a local stub server)
- [ ] #2 The key is read from ANTHROPIC_API_KEY only, never logged or written (test)
- [ ] #3 arz-core still has no dependency on a model provider or HTTP client (cargo tree check)
- [ ] #4 The model is --model, then model in .arz.toml, then claude-sonnet-5-5, and reaches the request (test against a local stub server)
- [ ] #5 With no ANTHROPIC_API_KEY, arz write --engine api exits 3 with credential-missing and writes nothing, so a job can skip or fall back to arz render (command test)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
# ARZ-13 plan: arz write --engine api writes checked notes through the Anthropic Messages API

You approved splitting ARZ-13 and putting it first. Branch feat/arz-13-api-engine, one PR.

Board, at start
- ARZ-13 keeps criteria 1–3. Its dependency on ARZ-12 goes: this task builds the shared writer trait, and ARZ-12 reuses it later.
- Criteria 4–5 (the Action's secret input, and falling back to render) move to ARZ-14 as new criteria.
- New criteria on ARZ-13: the model is pinned by --model or model in .arz.toml; with no key arz exits with credential-missing.
- New task, labelled discovered: a component made of several path prefixes. It is not done here.

Decisions for your yes. Each line is my recommendation.
- D1 HTTPS: run curl as a child process, as arz already runs git-cliff and oasdiff. This adds no TLS crate, no C build and no cargo-deny change, and keeps the Linux binary static. The key goes to curl as a config on stdin, never as an argument or an environment variable. The other choice is ureq with rustls, which builds C through ring and adds about 15 crates.
- D2 the endpoint: release builds call only https://api.anthropic.com. Tests use a hidden --debug-api-url, present in debug builds only, so a config file cannot send the key anywhere else.
- D3 the file name: each note is written as <audience>.model.md beside the facts. render's <audience>.md is never overwritten.
- D4 one revision: a draft that fails arz check goes back to the model once with the failing lines. If the second draft also fails, nothing is written and arz exits 1 with each line's problem.
- D5 no key: credential-missing, exit 3, with a message saying a job can skip or fall back to arz render. CI reads the code from --result.

Behaviour
- The command: arz write --engine api --facts <file> [--audience <a>]... [--model <id>]. It reads only the facts file. The system prompt is arz prompt's text for the audience, and the facts go in as data.
- The model is --model, then model in the config, then claude-sonnet-5-5. The model id is checked to be short and plain.
- The key is read once from ANTHROPIC_API_KEY into a type whose Debug and Display print [redacted]. git, git-cliff and oasdiff keep their cleared environment.
- An API error (401, 429, 5xx or a timeout) is tool-failed, exit 3, naming the HTTP status. The response body is escaped and shortened, and the key never appears in it.
- arz-core gains nothing. The engine lives in arz-io (src/write/), and the binary adds src/write.rs.

Tests first. A stub HTTP server runs in the test process; no test makes a real API call or costs anything.
- AC1: a passing draft is written. A failing draft is revised once. A draft that fails twice writes nothing, exits 1 and lists the lines.
- AC2: the stub sees the key in the x-api-key header. The key is absent from stdout, stderr, the result, the notes and curl's arguments.
- AC3: cargo tree -p arz-core shows no HTTP or provider crate.
- New criteria: --model and model in the config reach the request body, and with no key the exit is 3 with credential-missing.

Docs: SPEC §5 and §6.3 (mode 3 and the file name), §7.1; usage.md gets a section on writing with a model; .arz.toml model is no longer reserved.
After the merge: a note on ARZ-13 naming the commit, for the project that pins arz.
Risks: curl must be on PATH (it is on macOS and on GitHub runners); a missing curl is tool-missing. Model notes are not byte-identical between runs, but their facts and the check are.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ARZ-1 plan (docs/SPEC.md, docs/research.md, decision-1 proposed): the default model is claude-sonnet-5-5, changed with --model or model in .arz.toml (SPEC §5).

ARZ-1 review follow-up (supersedes the earlier ARZ-1 note where they differ): HTTPS to the Messages API: same TLS choice as ARZ-7 (ring and aws-lc-rs compile C); make it once for both.

22 Dec: the first user is a release workflow on a GitHub Actions runner that writes the notes after it tags a merge, with no person present. There mode 3 (the Anthropic API, key from a repository secret) is the one that works; mode 2 needs a signed-in claude CLI on the runner. Every written note must still pass arz check.

2026-12-23: the owner approved prioritising ARZ-13 (asked for by a project that pins arz) and splitting it. Criteria 4–5 (the Action's secret input and the fallback to render) moved to ARZ-14; the dependency on ARZ-12 is dropped, since this task builds the writer trait ARZ-12 reuses. Plan D1–D5 approved by the owner (start).
<!-- SECTION:NOTES:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: @architect
created: 2026-12-05T01:36:00Z

---

After the first version's check-in (decision-2, owner 2026-12-05): not built until the owner has used ARZ-2, 3, 4, 6 and 9 on real sprints.

---
<!-- COMMENTS:END -->
