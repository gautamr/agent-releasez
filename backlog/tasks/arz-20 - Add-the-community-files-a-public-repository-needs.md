---
id: ARZ-20
title: Add the community files a public repository needs
status: Done
assignee:
  - '@claude'
created_date: '2026-12-09T05:00:00Z'
updated_date: '2026-12-09T05:09:00Z'
labels: []
milestone: m-0
dependencies: []
references:
  - README.md
priority: high
type: docs
ordinal: 20000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Before main is pushed (ARZ-11), contributors and security reporters need to know how to take part. arz reads untrusted repository content (commit messages, task files, OpenAPI files), so a private way to report a vulnerability matters. The files follow the personal layer's. The code of conduct is a short one that points to the Contributor Covenant 2.1, with reports through GitHub only and no postal or email address (owner's choice, 2026-12-09).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 SECURITY.md says how to report a vulnerability privately (GitHub private vulnerability reporting), which versions receive fixes, and that content of the repository being read is treated as untrusted (read)
- [x] #2 CONTRIBUTING.md covers setup with mise, the commands of the README table, Conventional Commits with a task ID, the board in backlog/ and how to propose work without a task, the generated agent configuration, and that only CI publishes releases (read)
- [x] #3 Issue templates for a bug and a feature request, and a pull request template that asks for the task ID and the checks run (.github/ISSUE_TEMPLATE, .github/pull_request_template.md)
- [x] #4 None of the files names a client, employer, email address or private host (grep and review)
- [x] #5 CODE_OF_CONDUCT.md is a short code that points to the Contributor Covenant 2.1, takes reports privately through GitHub, and gives no postal or email address (read)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. SECURITY.md: private reporting link, response times, latest release only, scope (untrusted repository content, the pinned tools, the citation check, tokens in mode 3).
2. CODE_OF_CONDUCT.md: the personal layer's short form.
3. CONTRIBUTING.md: setup with mise, the commands table, the spec-first flow, Conventional Commits with the task ID, the board, generated agent config, CI-only releases.
4. .github/ISSUE_TEMPLATE: bug_report.yml, feature_request.yml, config.yml with the private security link; .github/PULL_REQUEST_TEMPLATE.md.
5. README links to CONTRIBUTING and SECURITY; CHANGELOG line.
Checks: grep for identifiers; yaml parses; alz:check, lint.
Risk: links to github.com/gautamr/agent-releasez resolve only after ARZ-11.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Checks run 2026-12-09:
- grep -rniE '<owner identifiers>|@<domain>' over the new files: no matches; no postal or phone details in CODE_OF_CONDUCT.md or SECURITY.md.
- ruby YAML.load_file on .github/ISSUE_TEMPLATE/*.yml: all three parse.
- mise run alz:check: check passed, 91 generated files match. mise run lint: clean.
Fresh-context review (architect-review): all five criteria PASS, no blockers. Fixed from it: parsing happens in arz-core, not arz-io; the determinism rule covers facts and notes, not every printed line; releases come from a CI workflow the maintainer approves (ARZ-10), not a locally pushed tag; oasdiff and system git 2.34+ named; contributors propose work through issues; SECURITY.md covers sprint tags too and states that facts, not notes, are what models write from.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Added CODE_OF_CONDUCT.md (short; points to the Contributor Covenant 2.1; reports through a GitHub private advisory or report-content; no email or postal address, owner's choice), SECURITY.md, CONTRIBUTING.md, bug and feature issue forms with a private security link, and a pull request template; README links them and CHANGELOG records them. Checks: identifier grep clean, YAML parses, alz:check and lint pass, fresh-context review approved with its SHOULDs and NITs applied. Open: the github.com/gautamr/agent-releasez links work only after ARZ-11, which also enables private vulnerability reporting; alz is not pinned in mise.toml (noted on ARZ-19).
<!-- SECTION:FINAL_SUMMARY:END -->
