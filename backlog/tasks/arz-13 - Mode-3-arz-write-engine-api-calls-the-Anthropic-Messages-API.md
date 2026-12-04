---
id: ARZ-13
title: 'Mode 3: arz write --engine api calls the Anthropic Messages API'
status: To Do
assignee: []
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-04T17:24:00Z'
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
