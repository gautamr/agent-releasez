---
name: arz1-plan-review
description: Blockers and key SHOULDs raised in the 2026-12-04 fresh-context review of ARZ-1 (research and plan); check them first on a re-review
metadata:
  type: project
---

First review of ARZ-1 (2026-12-04) returned two BLOCKERs, both about the determinism invariant:
1. git-cliff as the source of the commit list: its `[git]` section can drop, split or rewrite
   commits (filter_unconventional, filter_commits, skip parsers, split_commits, limit_commits,
   preprocessors), and without `--config` it finds config through GIT_CLIFF_* env, cwd cliff.toml,
   manifest metadata and the user config dir. Also cliff.toml was not recorded in the facts.
2. `pushed` delivery taken from any `refs/remotes/` ref, which depends on local fetch state.

Main SHOULDs: the deployed-claim check had no mechanical definition, Markdown escaping of untrusted text in notes was undefined (it breaks the render/check law), the citable set left out the from-commit, the deploy tag timestamp format was undefined (RFC 3339 has `:`, which git refs forbid), and exit-code precedence was missing.

Re-review (same day): both BLOCKERs resolved and no new BLOCKER. New SHOULDs raised:
- SPEC §4.1 says `git rev-list` over the prefix, but pathspec history simplification contradicts §4.2's per-commit first-parent rule.
- A configured `pushed` ref that does not resolve has no defined behaviour.
- The ARZ-6 marking for quoted text must not become a way around the deployed-claim check.

**Why:** a re-review should confirm these were fixed in SPEC.md, decision-1 consequences and the ARZ-2/ARZ-6 criteria.
**How to apply:** on a re-review of ARZ-1, check these items first; see [[review-environment-no-shell]].
