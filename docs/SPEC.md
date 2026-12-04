# agent-releasez specification (draft)

This page states what arz is meant to do. It is a draft: ARZ-1 (research and plan) settles the
open questions in §10 and turns this page into the contract that tests are written from. Each
task that builds behaviour changes this page in the same pull request.

## 1. Terms

- **Component**: a repository plus an optional path prefix. A single repository is a monorepo
  with one component and an empty prefix.
- **Environment**: a place a component runs, such as staging or production.
- **Anchor**: the commit an environment runs. Found from a deploy tag, an endpoint that reports
  the running commit, or the commit of an uploaded store or beta build.
- **Range**: from-ref to to-ref, as git's `from..to`: the commits reachable from `to` and not
  from `from`.
- **Delta kind**: one kind of change gathered for a range, through a plug-in (§4).
- **Facts file**: the JSON document the core produces for one range and component, with a
  documented, versioned schema.
- **Note**: text for a reader, rendered from templates or written by a model or a person from the
  facts file alone.
- **Delivery state**: committed, pushed or deployed (`Delivery` in `arz-core`).
- **Runner**: where arz runs: a person's terminal, or a GitHub Actions runner through the arz
  GitHub Action.

## 2. Inputs

- `--from-ref` and `--to-ref`, any git revision. Dates only as a fallback, and the facts say so.
- `--component` names a component from the configuration; it defaults to the only one.
- A sprint mode resolves a sprint on the Backlog.md board to two refs, never to dates.

## 3. Configuration

One thin file per repository (name settled in ARZ-1, for example `.arz.toml`): the components
with their path prefixes and tag patterns, the anchor source per component and environment, the
audiences, the output folder, and path hints (a contract file, a migrations folder) that mark
the affected items as action required.

## 4. Delta kinds

| Kind | Source | Notes |
| --- | --- | --- |
| Commits | git-cliff, by Conventional Commit type | per path prefix and tag pattern |
| Tasks | task ids in commit messages, then the board | the final summary of a task that reached Done |
| Decisions | the board's decisions recorded in the range | |
| Migrations | files added under a configured migrations folder | |
| API contract | oasdiff between the OpenAPI files at the two refs | each change marked breaking or compatible (`Impact`) |
| Consumers | path hints and contract changes | what a consumer must do |

When a kind cannot be produced (no OpenAPI file, a tool missing), the facts say so plainly; they
never omit the kind silently.

## 5. Commands

Planned, in build order. None exists yet.

| Command | Does | Model |
| --- | --- | --- |
| `arz facts` | resolve the range and write the facts file | none |
| `arz render` | write a plain note per audience from templates | none |
| `arz check` | reject a note with any line that cites nothing in the facts | none |
| `arz schema` | print the facts file's JSON schema | none |
| `arz prompt --audience <a>` | print the writer prompt every writing mode follows | none |
| `arz tag` | create a deploy tag once the deploy is confirmed | none |
| `arz write --engine claude-cli` | mode 2: pipe the facts to headless `claude -p` | the agent's login |
| `arz write --engine api` | mode 3: call the Anthropic Messages API | `ANTHROPIC_API_KEY` |

Mode 1 needs no command: a skill in the personal agent layer drives `facts`, `prompt` and
`check` from a coding agent.

## 6. Rules

1. Same refs and configuration give byte-identical facts and notes.
2. Every line of every note cites a task, a decision or a commit in the facts.
3. A note says deployed only for a change whose delivery state is deployed, which needs the
   owner's or CI's confirmation.
4. A writer, model or person, sees only the facts file, and its note passes `arz check`.
5. Deploy tags are `deploy/<component>/<environment>/<UTC timestamp>`, annotated, on the
   deployed commit. `arz tag` refuses before the deploy is confirmed and never moves or deletes a
   tag.
6. Nothing is published, pushed or tagged without the owner's approval. In CI, the approval is a
   protected GitHub environment or a workflow the owner triggers.
7. The core has no dependency on a model provider; only the `write` engines talk to one, and
   arz never reads another tool's stored credentials.
8. Content of the repository being read (commit messages, task files, OpenAPI files) is
   untrusted: it is parsed into typed values at the boundary and escaped in output.

## 7. On a terminal and in GitHub Actions

arz must run the same way on a terminal and in a GitHub Actions workflow (owner requirement,
2026-12-04). Every task meets these rules; a command is not done until it works in both places.

1. **One binary, one behaviour.** The GitHub Action installs a pinned arz release and runs it with
   the same commands and flags a person types. The Action adds nothing of its own beyond
   installing the tools, fetching the history the range needs, and handing results to the
   workflow (step outputs, job summary, annotations).
2. **Files never depend on the runner.** For the same refs and configuration, facts and notes are
   byte-identical on a terminal and on a runner: no time read from the clock, no local time zone
   or locale, no absolute paths, no colour codes in files. A CI job compares its output on the
   fixtures with snapshots made locally.
3. **Never interactive.** No prompt, pager or terminal is needed. Missing input is an error that
   says how to supply it, never a question.
4. **Only presentation adapts.** Colour appears only on a terminal and never with `NO_COLOR`.
   `--format github` prints problems as workflow annotations (`::error file=…,line=…::`);
   `--format json` prints a machine-readable result (paths written, counts, kinds not produced).
   The Action passes these flags explicitly.
5. **Refs are given, not guessed.** The from-ref and to-ref arrive as flags. arz reads no
   `GITHUB_*` variable to choose them; the Action maps the event (a deploy tag, a pull request's
   base and head, a pushed commit) to flags, and its inputs can override them.
6. **History is checked.** A CI checkout is shallow by default (`actions/checkout` fetches one
   commit and no tags). When the range needs more history or tags than the clone has, arz fails
   with the exact fix (`fetch-depth: 0`, or fetch the tags); it never reports a shorter range.
   The Action fetches what the range needs.
7. **Stable exit codes.** A documented table distinguishes at least: success, a note rejected by
   the check, a usage error, a problem with the surroundings (missing history, tool or
   credential), and an internal failure. Workflows branch on them.
8. **Tools are checked.** git-cliff and oasdiff must be available in both places; arz checks
   their versions against its pins and reports a missing or wrong one plainly. ARZ-1 weighs
   linking git-cliff-core so a runner needs fewer binaries.
9. **Credentials come from the workflow.** A writing mode on a runner takes its credential only
   from a secret the workflow passes in, and arz never prints it; the Action masks it. Where no
   secret is available (a pull request from a fork), `arz write` fails with a clear error and the
   Action falls back to `arz render` when the workflow asks it to.
10. **Deploys are confirmed by the workflow.** A deploy workflow runs `arz tag` in a job that
    starts only after the deploy job succeeded, and the confirmation records the run's URL. arz
    creates the tag; pushing it is a separate, explicit step that needs `contents: write`.
11. **Platforms.** Release binaries cover the GitHub-hosted runners and the owner's machines:
    Linux x86_64 and arm64 (statically linked) and macOS arm64. Windows follows separately.

## 8. Laws

See [algebra.md](algebra.md).

## 9. Non-goals

- Publishing releases, changelogs or notes anywhere. arz writes files; the owner publishes.
- Deciding what to deploy, or deploying.
- Replacing git-cliff or oasdiff. arz composes them.

## 10. Open questions for ARZ-1

- git-cliff-core crate or the pinned git-cliff binary, and the licence of the chosen version.
- The configuration file's name and shape, and how path hints are written.
- The facts schema: its first version and how it evolves.
- How a rebased or force-pushed range is detected and reported.
- How a store or beta build number maps to a commit for a component with no health endpoint.
- The Action's shape (composite or another kind), its inputs and outputs, and how it verifies
  the binaries it downloads (checksums, build attestations).
- Whether mode 2 can run on a runner, and with which Claude Code credential the terms allow.
- Lessons from release-please, Changesets, semantic-release monorepo plugins, GitHub's generated
  release notes, Conventional Commits and Keep a Changelog, each cited with link and access date.
