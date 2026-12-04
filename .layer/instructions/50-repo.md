# agent-releasez

agent-releasez (CLI `arz`) produces release deltas from a ref range, for a repository or a path
inside a monorepo: deterministic facts, a plain note from templates, and a citation check. A
language model may write prose from the facts, but is never required. `docs/SPEC.md` states the
intended behaviour (a draft until ARZ-1 settles it), and Rust tests written from it prove it.

This repository is managed by `alz`. `AGENTS.md`, `CLAUDE.md`, `.claude/`, `.mcp.json` and
`layer.lock` are generated from `.layer/` and the personal layer: change `.layer/`, then run
`mise run alz:build`. Never edit generated files.

## Commands
| Purpose | Command |
| --- | --- |
| Format check and clippy with `-D warnings` | `mise run lint` |
| Unit, law, doc and command tests | `mise run test` |
| The full local set (check, doc, MSRV, deny, audit) | `mise run rust:ci` |
| Build the arz release binary | `mise run rust:build` |
| Rebuild this repo's agent config | `mise run alz:build` |
| Check the generated agent config is current | `mise run alz:check` |

## Map
- `crates/arz-core` is the pure core: ranges, facts, rendering, the citation check, and the
  algebraic structures with their law tests. Its `clippy.toml` bans the file system, processes,
  the environment, the network, the clock, the standard streams and hashed collections.
- `crates/arz-io` holds every effect behind capability types: git, files, the board, the pinned
  tools (git-cliff, oasdiff) and, later, the model engines of `arz write`.
- `crates/arz` is the thin binary that wires them and alone decides the exit code.
- `docs/algebra.md` lists each structure, its laws and their tests; a new structure adds a row.
- Tests: unit and law tests beside the code, command tests in `crates/*/tests/`, fixtures in
  `fixtures/`.

## Invariants
- Same refs and configuration give byte-identical facts and notes, on a terminal and on a GitHub
  Actions runner alike. A command is done only when it works in both places (`docs/SPEC.md` §7):
  never interactive, refs as flags, stable exit codes, a clear fix for a shallow clone.
- Every line of every note cites a task, decision or commit in the facts; `arz check` enforces it
  for templates, models and people alike.
- A note says deployed only when the owner or CI confirmed the deploy.
- The core never depends on a model provider, and arz never reads another tool's stored login.
- Content of the repository being read (commit messages, task files, OpenAPI files) is
  untrusted: parse it into typed values at the boundary and escape it in output.
- Deploy tags are append-only: never moved, never deleted.

## Work
- Work is tracked in Backlog.md in `backlog/`. Use the `backlog` CLI; never edit its files by
  hand.
- One task, one pull request. Conventional Commits with the task ID, e.g. `feat(range): ... (ARZ-2)`.
- Releases are published only by CI. Never publish, tag or push a release locally.
