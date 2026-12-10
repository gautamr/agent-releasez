# agent-releasez

agent-releasez (CLI `arz`) writes release notes that can be trusted, for a whole repository or
for one path inside a monorepo. It gathers the facts of a ref range deterministically (commits,
the board's tasks and decisions), renders a plain note per audience from templates, and checks
that every line of every note cites a commit, task or decision in those facts. A language model,
or a person, may write friendlier prose from the facts; the same check applies to it.

Status: in development, not yet released. `arz facts --from-ref <ref> --to-ref <ref>` writes the
facts file of schema version 1 for a component, with tasks and decisions from a Backlog.md board
in the repository or in a hub (ARZ-2, ARZ-3, ARZ-4); `arz render` writes a note per audience from
it and `arz check` rejects any line that cites nothing (ARZ-6); `arz schema` prints the facts'
JSON Schema. `--release <tag>` and `--sprint <n>` give a release's or a sprint's range from tags
(ARZ-9). That completes the first version (decision-2); the owner now uses it on real sprints
before the rest on the board in `backlog/` is built. [docs/SPEC.md](docs/SPEC.md) is the contract.

## What it is for

Teams that work in sprints and release during the sprint need two notes:

| Note | Range | Command (ARZ-9) |
| --- | --- | --- |
| Release note, during the sprint | from the previous release to this one | `arz facts --release api-v1.4.0` |
| Sprint note, at sprint close | from just after the previous sprint's last release to this sprint's last release | `arz facts --sprint 12` |

A sprint ends at the commit of its last release, marked by the tag `sprint/<component>/<n>`.
Consecutive ranges add up, so a sprint note holds exactly the changes of that sprint's release
notes: none lost, none counted twice, and a commit released after the close lands in the next
sprint once. Details: [SPEC §2.3](docs/SPEC.md#23-releases-and-sprints).

Each note is written per audience, chosen per component:

| Audience | Reads |
| --- | --- |
| `engineering` | commits, tasks, breaking changes and migrations, with ids |
| `stakeholders` | plain language, by outcome, for the people the team delivers to |
| `operations` | what to do before or after a deploy |
| `integrators` | API changes for the consumers of an API; a mobile app component leaves it out |

The Backlog.md board may live in the code's repository or in a separate hub repository that serves
several code repositories.

## Why not just git-cliff or oasdiff

arz runs both; it does not replace them. git-cliff turns commits into a changelog, and oasdiff
lists API changes. arz adds what neither does:

- **Ranges from releases and sprints**, and later from deploys, with rollbacks and rebased ranges
  reported instead of guessed.
- **One set of facts from several sources**: commits, the board's tasks with their final
  summaries, decisions, and later migrations, API changes and action hints.
- **A citation check**: `arz check` rejects any line that cites nothing in the facts, and any
  "deployed" claim that a confirmed deploy does not back. It limits what a writer can invent; it
  does not prove that a cited item is described correctly.
- **Committed, pushed and deployed kept apart**, so a merged change is never called shipped.

For a changelog from Conventional Commits alone, git-cliff is enough.

## How it works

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
  notes, on a terminal and on a GitHub Actions runner.
- **Ref ranges, not date windows.** A commit made before midnight and released after would land
  in the wrong note, or in two. arz anchors on commits: release tags, sprint tags, and later deploy
  tags, an endpoint that reports the running commit, or an uploaded store build.
- **A single repository is a monorepo with one component** and an empty path prefix.

## The first version

Built first (decision-2): ARZ-2 (range and commits), ARZ-3 (the facts file), ARZ-4 (tasks and
decisions from the board, in this repository or a hub), ARZ-6 (notes from templates and the
citation check) and ARZ-9 (release and sprint ranges). The owner then uses it on real sprints
and compares its notes with plain git-cliff output before the rest is built: API contract
changes (ARZ-5), deploy anchors (ARZ-7), the writer prompt and model engines (ARZ-8, ARZ-12,
ARZ-13), CI with release binaries (ARZ-10) and the GitHub Action (ARZ-14).

In the first version a coding agent can already write the `stakeholders` note from the facts and
pass it through `arz check`.

## Built on

| Tool | Used for |
| --- | --- |
| git | which commits are in a range, what each changed, the board's files at a commit |
| [git-cliff](https://git-cliff.org) | the group of each commit, from the repository's own commit parsers or arz's default |
| [oasdiff](https://github.com/oasdiff/oasdiff) | API contract changes between two refs, each marked breaking or not (ARZ-5) |

All run as separate programs with a cleared environment, pinned through mise (`mise.toml`), and
arz checks their versions. arz does not link git-cliff's library (decision-1, evidence in
[docs/research.md](docs/research.md#git-cliff)).

## On a terminal and in GitHub Actions

arz behaves the same in both places: one binary, the same commands and flags, byte-identical files
for the same refs. It never asks a question, its exit codes are stable, and it fails with the fix
when a CI checkout is too shallow for the range. The GitHub Action (ARZ-14, after the first
version) installs a pinned, verified arz, fetches the history the range needs, and passes the
results to the workflow. [SPEC §7](docs/SPEC.md#7-on-a-terminal-and-in-github-actions) holds the
rules.

## The writing step

| Mode | Who writes | Credentials |
| --- | --- | --- |
| 1. Skill-driven | A coding agent runs `arz facts`, writes, and runs `arz check` | The agent's own login; arz holds none |
| 2. `arz write --engine claude-cli` (ARZ-12) | arz pipes the facts to headless `claude -p` | Whatever Claude Code is signed in with |
| 3. `arz write --engine api` (ARZ-13) | arz calls the Anthropic Messages API | `ANTHROPIC_API_KEY`, from a secret on a runner |

arz never reads another tool's stored login. Every mode uses the same facts file and the same
check, so changing the engine changes cost and convenience, not trust. With no model at all,
`arz render` still produces a note.

## Development

Tools are pinned through mise. `mise install`, then:

| Purpose | Command |
| --- | --- |
| Format check and clippy with `-D warnings` | `mise run lint` |
| Unit, law, doc and command tests | `mise run test` |
| The full local set: check, doc, MSRV, deny, audit | `mise run rust:ci` |
| Release binary | `mise run rust:build` |

There are no release binaries before 0.1.0 (ARZ-10). To try arz from source, build it and run it
inside the repository you want to read, with the pinned git-cliff on the `PATH`
(`mise which git-cliff` shows where it is):

```sh
mise run rust:build
cd /path/to/your/repository
/path/to/agent-releasez/target/release/arz facts --from-ref v1.0.0 --to-ref v1.1.0
# writes release-notes/default/<from12>..<to12>/facts.json and prints its path
```

With no `.arz.toml` the whole repository is one component named `default`; SPEC §3 describes the
configuration for a monorepo.

`AGENTS.md`, `CLAUDE.md`, `.claude/`, `.mcp.json` and `layer.lock` are agent configuration
generated by `alz` (agent-layerz) from `.layer/` and a public personal
layer; some of its skills serve other kinds of project. Change `.layer/` and run
`mise run alz:build`, never the generated files.

The coding standard is agent-layerz's: a pure core with effects at the edges enforced by
`clippy.toml`, strict lints, typed errors, no `HashMap` in anything printed, and every structure
that combines values tested against its laws ([docs/algebra.md](docs/algebra.md)).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Report security problems privately as
[SECURITY.md](SECURITY.md) describes, never in a public issue. Everyone taking part follows the
[Code of Conduct](CODE_OF_CONDUCT.md).

## Licence

MIT. See [LICENSE](LICENSE).
