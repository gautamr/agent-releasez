# Security policy

arz reads repositories it does not control (commit messages, task and decision files, OpenAPI
files), runs pinned tools on them, and writes facts that people and models write from, and notes
that people read. A flaw in any of
those steps is a security problem.

## Reporting a problem

Report it privately through GitHub:
[Report a vulnerability](https://github.com/gautamr/agent-releasez/security/advisories/new).
Do not open a public issue or pull request for it.

Please include what you found, the release or commit it is in, and how to reproduce it, ideally
as a small repository or a script like those in `fixtures/repos/`. You can expect an
acknowledgement within 72 hours, and a fix or a plan within 14 days. Reporters are credited in
the advisory unless they prefer otherwise.

## Supported releases

Only the latest release gets fixes. Before 0.1.0 there are no releases, and fixes go to `main`.

## What is in scope

Everything in the repository being read is untrusted input: arz parses it into typed values at
the boundary and escapes it in every output. In scope, for example:

- Content of a repository (a commit message, a ref name, a task file, a configuration or an
  OpenAPI file) that makes arz run a command, read or write a file outside the repository or its
  `output` folder, or crash in a way that hides a problem.
- Text from the repository that reaches a note, a GitHub annotation or a job summary without
  being escaped, or that passes `arz check` without a citation.
- A note that says "deployed" without a confirmed deploy behind it.
- The pinned tools (git-cliff, oasdiff) being run in a way that a repository can redirect, or
  with more of the environment than they need.
- A credential read from somewhere other than where the documentation says. arz never reads
  another tool's stored login; `arz write --engine api` (later) takes its API key only from
  `ANTHROPIC_API_KEY`.
- A deploy or sprint tag moved or deleted (both are append-only).
- Personal data, credentials or private names committed anywhere in this repository's history.

Out of scope: problems in git, git-cliff or oasdiff themselves (report them to those projects),
and a repository owner choosing to publish a note arz wrote.
