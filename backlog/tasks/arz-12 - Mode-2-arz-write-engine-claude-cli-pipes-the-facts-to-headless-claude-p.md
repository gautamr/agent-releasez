---
id: ARZ-12
title: 'Mode 2: arz write --engine claude-cli pipes the facts to headless claude -p'
status: To Do
assignee: []
created_date: '2026-12-04T17:13:00Z'
updated_date: '2026-12-23T18:10:00Z'
labels: []
milestone: m-1
dependencies:
  - ARZ-10
  - ARZ-14
  - ARZ-13
priority: medium
type: feature
ordinal: 12000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Starts after mode 1 (the personal layer's gr-release-notes skill, PL-11) works against arz 0.1.0. arz runs claude -p through arz-io with the facts file and the arz prompt text on standard input, reads the draft, and runs the citation check before saving. arz never reads Claude Code's stored login; it uses whatever Claude Code is signed in with.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 arz write --engine claude-cli --audience <a> saves a draft only when it passes arz check, and reports the failing lines otherwise (command test with a stub claude on PATH)
- [ ] #2 claude is run with an argument array and an explicit environment; arz reads no credential file (code review and test)
- [ ] #3 A missing claude binary gives a clear error naming the engine (command test)
- [ ] #4 On a runner, mode 2 runs through the Action's engine input when Claude Code is installed and a credential the terms allow is passed from a secret; which credentials qualify is recorded in docs/SPEC.md (workflow test or recorded manual run)
- [ ] #5 With no credential (a pull request from a fork), the Action falls back to arz render when asked and says so in the job summary (workflow test)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
ARZ-1 plan (docs/SPEC.md, docs/research.md, decision-1 proposed): evidence in docs/research.md#claude-code-on-a-runner. Two points for this task: (1) 'claude -p' without --bare loads the project's hooks and .mcp.json even in an untrusted folder, and the repository arz reads is untrusted (SPEC §6 rule 8), so run claude outside the repository or with --bare; but --bare never reads OAuth or the keychain, so it works only with ANTHROPIC_API_KEY or a cloud provider. (2) On a runner an API key or cloud-provider credential is plainly allowed; a subscription token (CLAUDE_CODE_OAUTH_TOKEN) is ambiguous under Consumer Terms section 3. AC #4 records the answer in SPEC §10; it needs the owner's decision.

ARZ-1 review follow-up (supersedes the earlier ARZ-1 note where they differ): SPEC §6 rule 9 (cleared environment) covers fact producers only; this task states the environment of the claude-cli engine.

2026-12-23: ARZ-13 now comes first and builds the writer trait; this task reuses it.

2026-12-23 (ARZ-13 review): the first turn's closing sentence ('You cannot run commands here') fits mode 3 only; make it part of the Writer trait when mode 2 lands.
<!-- SECTION:NOTES:END -->

## Comments

<!-- COMMENTS:BEGIN -->
author: @architect
created: 2026-12-05T01:36:00Z

---

After the first version's check-in (decision-2, owner 2026-12-05): not built until the owner has used ARZ-2, 3, 4, 6 and 9 on real sprints.

---
<!-- COMMENTS:END -->
