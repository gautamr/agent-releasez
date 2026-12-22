---
id: ARZ-13
title: 'Mode 3: arz write --engine api calls the Anthropic Messages API'
status: To Do
assignee: []
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-22T15:42:00Z'
labels: []
milestone: m-2
dependencies:
  - ARZ-12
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
- [ ] #4 On a runner, the Action's engine: api input takes the key from a secret, masks it, and never echoes it in logs (workflow test with a dummy secret and a stub server)
- [ ] #5 With no key (a pull request from a fork), the Action falls back to arz render when asked and says so in the job summary (workflow test)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ARZ-1 plan (docs/SPEC.md, docs/research.md, decision-1 proposed): the default model is claude-sonnet-5-5, changed with --model or model in .arz.toml (SPEC §5).

ARZ-1 review follow-up (supersedes the earlier ARZ-1 note where they differ): HTTPS to the Messages API: same TLS choice as ARZ-7 (ring and aws-lc-rs compile C); make it once for both.

22 Dec: the first user is a release workflow on a GitHub Actions runner that writes the notes after it tags a merge, with no person present. There mode 3 (the Anthropic API, key from a repository secret) is the one that works; mode 2 needs a signed-in claude CLI on the runner. Every written note must still pass arz check.
<!-- SECTION:NOTES:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: @architect
created: 2026-12-05T01:36:00Z

---

After the first version's check-in (decision-2, owner 2026-12-05): not built until the owner has used ARZ-2, 3, 4, 6 and 9 on real sprints.

---
<!-- COMMENTS:END -->
