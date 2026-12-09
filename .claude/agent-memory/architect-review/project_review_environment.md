---
name: review-environment-no-shell
description: The architect-review agent in this repo may run without a shell; read backlog task files and docs directly instead of `backlog task view` / `git diff`
metadata:
  type: project
---

In the 2026-12-04 review the agent had only Read/Grep/Glob, so it could not run `backlog task view` or `git diff main`.
Task content was read from `backlog/tasks/*.md` and decisions from `backlog/decisions/*.md`. The diff against main could not be reconstructed.

**Why:** briefs often ask for CLI commands that this agent may be unable to run.
**How to apply:** if no shell tool is listed, read the files directly and say in the report which commands could not be run and that external links and claimed command outputs were not re-checked.
