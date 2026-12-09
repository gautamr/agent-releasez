---
name: review-environment-no-shell
description: The architect-review agent in this repo may run without a shell; read backlog task files and docs directly instead of `backlog task view` / `git diff`
metadata:
  type: project
---

In the 2026-12-04 and 2026-12-09 (ARZ-20, ARZ-3) reviews the agent had only Read/Grep/Glob, so it could not run `backlog task view`, `git diff main`, YAML parsers or `mise run` tasks.
Task content was read from `backlog/tasks/*.md` and decisions from `backlog/decisions/*.md`. The diff against main could not be reconstructed; new untracked files were read whole.

**Why:** briefs often ask for CLI commands that this agent may be unable to run.
**How to apply:** if no shell tool is listed, read the files directly and say in the report which commands could not be run and that external links and claimed command outputs were not re-checked.
