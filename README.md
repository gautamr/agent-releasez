# agent-releasez

agent-releasez (CLI `arz`) produces release deltas: what changed between the commit an
environment runs now and the commit it is about to run, for a whole repository or for one path
inside a monorepo. It gathers the facts deterministically, renders a plain note from templates,
and checks that every line of every note cites a task, a decision or a commit. A language model
may write friendlier prose from the facts, but is never required.

Status: planned. No command works yet. [docs/SPEC.md](docs/SPEC.md) is the contract and the
board in `backlog/` holds the tasks, starting with ARZ-2.

## Why a ref range, not a date window

Release notes should cover what changed since the last deploy. A date window is the wrong
anchor: a commit made before midnight and deployed after lands in the wrong note, or in two. arz
anchors on the commit each environment actually runs, found from a deploy tag, an endpoint that
reports the running commit, or the build number of an uploaded store or beta build.

## Design rule

```text
          deterministic core, no model                      optional
 refs ──► range ──► facts.json ──► render ──► note ──► check ◄── write (model or person)
                    (versioned                                   reads facts.json only
                     schema)
```

- **The core decides, with no model.** Range resolution, fact assembly, rendering and the
  citation check are pure functions over plain values (`crates/arz-core`). Git, the board, the
  pinned tools and the file system are thin adapters (`crates/arz-io`). The binary wires them
  (`crates/arz`).
- **Same refs, same bytes.** Two runs on the same refs and configuration give identical facts and
  identical notes.
- **Every line cites its evidence.** `arz check` rejects a note with an uncited line, whoever
  wrote it.
- **Deployed means confirmed.** A change is committed, pushed or deployed, and a note says
  deployed only when the owner or CI has confirmed the deploy.
- **A single repository is a monorepo with one component** and an empty path prefix.

## Built on

| Tool | Used for |
| --- | --- |
| [git-cliff](https://git-cliff.org) | Classifying commits by Conventional Commit type, with the repository's own commit parsers; git decides which commits are in the range |
| [oasdiff](https://github.com/oasdiff/oasdiff) | API contract changes between two refs, each marked breaking or not |

Both run as pinned binaries through mise (`mise.toml`) on a terminal and through the Action on a
runner. arz does not link the git-cliff-core crate: ARZ-1 compared the two (decision-1, accepted,
evidence in [docs/research.md](docs/research.md#git-cliff)).

## On a terminal and in GitHub Actions

arz behaves the same in both places: one binary, the same commands and flags, and byte-identical
files for the same refs. It never asks a question, its exit codes are stable, and it fails with
the fix when a CI checkout is too shallow for the range. The GitHub Action (planned, ARZ-14) only
installs a pinned, verified arz, fetches the history the range needs, and passes the results to
the workflow. A sketch of the intended use:

```yaml
- uses: actions/checkout@<pinned sha>
  with:
    fetch-depth: 0
- uses: gautamr/agent-releasez@<pinned sha>   # the arz Action
  with:
    command: facts
    component: web
    from-ref: ${{ steps.previous-deploy.outputs.tag }}   # the last deploy/web/production/... tag
    to-ref: ${{ github.sha }}
```

[docs/SPEC.md §7](docs/SPEC.md#7-on-a-terminal-and-in-github-actions) holds the rules.

## The writing step: three ways, built in this order

| Mode | Who writes | Credentials |
| --- | --- | --- |
| 1. Skill-driven | A coding agent (Claude Code or the desktop app) runs `arz facts`, follows `arz prompt`, writes, and runs `arz check` | The agent's own login; arz holds none |
| 2. `arz write --engine claude-cli` | arz pipes the facts to headless `claude -p` | Whatever Claude Code is signed in with |
| 3. `arz write --engine api` | arz calls the Anthropic Messages API | `ANTHROPIC_API_KEY`, from a secret on a runner |

arz never reads another tool's stored login. All three modes use the same facts file, the same
writer prompt (`arz prompt`) and the same check, so changing the engine changes cost and
convenience, not trust. With no model at all, `arz render` still produces a note.

## Development

Tools are pinned through mise. `mise install`, then:

| Purpose | Command |
| --- | --- |
| Format check and clippy with `-D warnings` | `mise run lint` |
| Unit, law, doc and command tests | `mise run test` |
| The full local set: check, doc, MSRV, deny, audit | `mise run rust:ci` |
| Release binary | `mise run rust:build` |

The coding standard is agent-layerz's: a pure core with effects at the edges enforced by
`clippy.toml`, strict lints, typed errors, no `HashMap` in anything printed, and every structure
that combines values tested against its laws ([docs/algebra.md](docs/algebra.md)). The intended
behaviour is in [docs/SPEC.md](docs/SPEC.md).

## Licence

MIT. See [LICENSE](LICENSE).
