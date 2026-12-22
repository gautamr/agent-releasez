---
id: ARZ-30
title: >-
  Stop a tool that runs too long or prints too much: oasdiff on a hostile
  contract
status: To Do
assignee: []
created_date: '2026-12-22T16:15:00Z'
labels:
  - discovered
milestone: m-0
dependencies: []
priority: low
type: task
ordinal: 29000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the ARZ-5 security review (22 Dec). arz runs oasdiff on a contract from the repository being read, which is untrusted. A contract with deep or circular schemas could keep oasdiff running, or make it print without limit, so a CI job stalls until the runner's timeout or runs out of memory. Today crates/arz-io/src/process.rs waits for any tool without a time limit and reads its whole output. The same holds for git-cliff and git, so the limit may belong in process.rs for every tool.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 oasdiff that runs past a fixed time limit is stopped and reported as tool-failed, exit 3 (command test with a fake oasdiff that sleeps)
- [ ] #2 Output past a fixed size limit is reported as tool-failed rather than read into memory (unit or command test)
- [ ] #3 The limits are stated in SPEC §6 rule 9 and are the same on a terminal and a runner (doc review)
<!-- AC:END -->
