---
id: ARZ-29
title: >-
  arz version: the next release version of a component, from its contract
  changes and commits since its last release tag
status: To Do
assignee: []
created_date: '2026-12-22T15:42:00Z'
labels: []
dependencies:
  - ARZ-5
  - ARZ-28
priority: high
type: feature
ordinal: 28000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Today a repository picks its release version by hand. arz already knows a component's last release (its tags glob) and, with ARZ-5 and ARZ-28, which contract changes are breaking. arz version prints the next version so CI can tag the merge commit without a person choosing the number. Two rules, per component: semver (Conventional Commits: a breaking change moves the major, feat the minor, anything else the patch; in 0.x a breaking change moves the minor) and contract (contract changes decide: breaking or may-break moves the minor while 0.x and the major from 1.0; a compatible contract change moves the patch; commits without a contract change release nothing). Typical first use: an API whose OpenAPI is exported from code, released with tags contract-v<version>, rule contract. It never creates or pushes a tag (ARZ-7 or the workflow does).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 arz version --component <c> prints the next version, computed from the component's newest release tag (its tags glob) to HEAD or --to-ref (command test)
- [ ] #2 Rule contract: breaking or may-break moves the minor in 0.x and the major from 1.0; only compatible changes move the patch; no contract change prints nothing and exits with a distinct no-release code (fixtures for each case)
- [ ] #3 Rule semver: Conventional Commits decide (breaking, feat, other), with the 0.x shift; set per component in .arz.toml, default semver (fixtures)
- [ ] #4 No previous release tag: the configured initial version is printed, default 0.1.0 (fixture)
- [ ] #5 --result <file> writes JSON with the version, the from tag and commit, the rule, and the cited changes that decided the bump; --format github prints it as a notice (command test)
- [ ] #6 Same refs and configuration give the same output everywhere; it never creates, moves or pushes a tag (test, code review)
<!-- AC:END -->
