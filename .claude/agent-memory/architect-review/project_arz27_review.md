---
name: arz27-readme-guide-review
description: ARZ-27 (README rewrite + docs/usage.md) review on 2026-12-11 at 8e09b04 — no blocker, six SHOULDs, what to re-check on re-review
metadata:
  type: project
---

ARZ-27 review, 2026-12-11, commit 8e09b04 on docs/arz-27-readme-guide: no BLOCKER, approve after SHOULDs.

SHOULDs raised:
1. README "Which changes a note covers" table omits `--component` while its own config has two components (component-unknown, exit 2).
2. `<from>..<to>` placeholders in facts paths are 12-hex commit prefixes, not ref names (README quick start, usage.md render/check).
3. README "no change is lost or counted twice" contradicts the SPEC §2.3 hotfix limit.
4. CI workflow installs arz from git main unpinned (no `--rev`).
5. CI workflow relies on the runner image's Rust being at least the MSRV 1.100.0.
6. AC #2 ("every command run against a fixture") has no evidence in the task notes.

**Why:** These were checked against the code (config.rs, facts.rs, notes.rs, render.rs, check.rs, result.rs) and SPEC §2.3, §3.1 and §7. The README sample note matches the stakeholders template, and the workflow has no injection risk (env indirection, contents: read, persist-credentials false).

**How to apply:** On re-review, check these six first. Out-of-scope items found: the `arz --help` about text says "commands arrive with the tasks", and config-unsupported messages name ARZ-5. Related: [[arz26-since-release-review]], [[review-environment]].
