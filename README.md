# agent-releasez

[![CI](https://github.com/gautamr/agent-releasez/actions/workflows/ci.yml/badge.svg)](https://github.com/gautamr/agent-releasez/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/gautamr/agent-releasez?sort=semver)](https://github.com/gautamr/agent-releasez/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**Release notes you can trust, from a git range, at any time.**

agent-releasez (command `arz`) reads what changed between two points of a repository, or of one
path inside a monorepo, and turns it into:

- **facts**: a JSON file of the commits, the tasks and decisions from a
  [Backlog.md](https://github.com/MrLesk/Backlog.md) board, the OpenAPI contract changes, the new
  migrations and the actions a reader must take, the same bytes on every machine;
- **notes**: a plain Markdown note per audience (engineering, stakeholders, operations, API
  integrators), written from the facts by templates, by you, or by a language model;
- **a check**: every line of every note must cite a commit, task or decision in the facts, so
  nothing is invented on the way, whoever wrote it.

Around that core, arz keeps the history honest enough to write notes from: it rejects commits that
are not [Conventional Commits](https://www.conventionalcommits.org) and breaking API changes that
no commit admits to, computes the next version, and records deploys as tags only once a deploy is
confirmed. It runs the same way on your terminal and on a GitHub Actions runner, and it is also a
GitHub Action.

> **Status: 0.x.** arz is young. Commands, the facts schema (versioned on its own) and the
> configuration may still change between minor versions; every change is in
> [CHANGELOG.md](CHANGELOG.md).

## Contents

- [Why](#why)
- [How it works](#how-it-works)
- [Install](#install)
- [Quick start](#quick-start)
- [Which changes a note covers](#which-changes-a-note-covers)
- [Commit messages and the API contract](#commit-messages-and-the-api-contract)
- [The next version](#the-next-version)
- [Deploys](#deploys)
- [Writing with a model](#writing-with-a-model)
- [Configuration](#configuration)
- [What a note looks like](#what-a-note-looks-like)
- [On GitHub Actions](#on-github-actions)
- [Adopting arz](#adopting-arz)
- [Documentation](#documentation)
- [Contributing, security and licence](#contributing-security-and-licence)

## Why

- **Notes at any time.** Write a note for a release, a sprint, a deploy, or whatever has not been
  released yet. arz keeps no state: each note covers a git range, and consecutive notes on the
  main line add up, so no change is lost or counted twice.
- **Every line is cited.** `arz check` rejects a line that cites nothing, a citation that names
  nothing in the facts, and a "deployed" or "live" claim the facts do not back. A merged change
  is never called shipped.
- **Ranges, not dates.** A commit made before midnight and released after lands in exactly one
  note, because ranges come from tags, not from a calendar.
- **Same input, same bytes.** The same refs and configuration give byte-identical facts and notes
  everywhere; no clock, locale or environment leaks in.
- **Models are optional.** Templates write every note without a model. A model may write
  friendlier prose from the same facts, and the same check applies to it.
- **Repository text is untrusted.** Commit messages, task files and OpenAPI files are parsed into
  typed values and escaped in the notes, so a commit message cannot add a heading, a link or a
  citation of its own.

## How it works

```text
                 git (commits, tags)          git-cliff (groups)
                 Backlog.md board files       oasdiff (contract changes)
                          │                          │
refs ──► range ──────────►└──────► facts.json ◄──────┘
                                       │
                     ┌─────────────────┼──────────────────┐
                arz render         you edit          arz write (a model)
                     └─────────────────┼──────────────────┘
                                       ▼
                                   note.md ──► arz check ──► accepted, or every uncited line named
```

1. **`arz facts`** resolves a range of commits, `from..to` as git defines it, and writes the
   facts file. It runs [git-cliff](https://git-cliff.org) to group commits and
   [oasdiff](https://github.com/oasdiff/oasdiff) to compare the committed OpenAPI files at both
   ends; both are pinned, and arz checks their versions.
2. **`arz render`** writes one note per audience from the facts, with no model.
3. **`arz check`** reads any note and rejects every line that does not cite the facts.

A **component** is a repository plus a path prefix, so one monorepo can have a note per service.
[docs/usage.md](docs/usage.md#how-arz-works) explains each step.

## Install

arz needs git 2.34 or newer, [git-cliff](https://git-cliff.org) **2.14.2**, and
[oasdiff](https://github.com/oasdiff/oasdiff) **1.38.0** when a component names OpenAPI files.
Release binaries cover Linux x86_64 and arm64 (statically linked) and macOS arm64.

**With [mise](https://mise.jdx.dev)** (recommended: the tools stay pinned per project):

```sh
mise use github:gautamr/agent-releasez@0.1.0 git-cliff@2.14.2 github:oasdiff/oasdiff@1.38.0
```

**In GitHub Actions**, use the Action: it installs a verified release and the pinned tools for you
(see [On GitHub Actions](#on-github-actions)).

**From a release**, download the archive for your platform from the
[releases page](https://github.com/gautamr/agent-releasez/releases), check it, and put `arz` on
your `PATH`:

```sh
sha256sum --check --ignore-missing SHA256SUMS
gh attestation verify arz-0.1.0-x86_64-unknown-linux-musl.tar.gz \
  --repo gautamr/agent-releasez \
  --signer-workflow gautamr/agent-releasez/.github/workflows/release.yml \
  --source-ref refs/tags/v0.1.0 --deny-self-hosted-runners
```

The attestation proves the archive was built by this repository's release workflow, from that tag,
on a GitHub-hosted runner.

**From source**, with Rust 1.100 or newer:

```sh
cargo install --git https://github.com/gautamr/agent-releasez --tag v0.1.0 --locked arz
```

## Quick start

Run these inside the repository you want notes for.

```sh
# 1. Gather the facts of a range. arz prints the path it wrote,
#    release-notes/default/<from12>..<to12>/facts.json (the first 12 digits of each commit).
facts=$(arz facts --from-ref v1.2.0 --to-ref v1.3.0)

# 2. Write a note per audience beside the facts, with no model.
arz render --facts "$facts"

# 3. Check a note, after you, a teammate or a model edited it.
arz check --facts "$facts" "$(dirname "$facts")/engineering.md"
```

Without a configuration file the whole repository is one component, `default`, with one audience,
`engineering`.

## Which changes a note covers

| You want | Command |
| --- | --- |
| A release note: what changed since the previous release | `arz facts --component api --release api-v1.4.0` |
| A note right now: what is not released yet | `arz facts --component api --since-release` |
| A sprint note at sprint close | `arz facts --component api --sprint 12` |
| What the last deploy to production brought | `arz facts --component api --deploy production` |
| What the next deploy would bring | `arz facts --component api --since-deploy production` |
| Any two points | `arz facts --component api --from-ref <ref> --to-ref <ref>` |

Releases are your tags (`tags = "api-v*"` in the configuration). Because `--since-release` and
`--release` find the previous release the same way, the note of unreleased work at a commit and the
release note you write after tagging that commit hold the same commits.
[docs/usage.md](docs/usage.md#which-changes-a-note-covers) has the details.

## Commit messages and the API contract

A note is only as good as the history it reads, so arz checks the history before it merges:

```sh
arz check-commits --from-ref origin/main --message="$PR_TITLE"
```

- Every commit of the range, and the pull request title a squash merge commits with, must be a
  Conventional Commit: `feat(api): add POST /v1/items`, `fix!: drop the old field`.
- When the configuration names OpenAPI files, each must be committed and load at the head, and a
  breaking change oasdiff finds must come from a commit marked breaking (`!` or a
  `BREAKING CHANGE` footer).

Run it as a required check on every pull request; the
[pull request example](docs/examples/pull-request.yml) does.
[docs/usage.md](docs/usage.md#checking-commit-messages-on-every-pull-request) lists every rule.

## The next version

```sh
arz version --component api      # prints 1.4.1, or exits 1 when there is nothing to release
```

Two rules: `semver` counts commits (`feat` is minor, a breaking commit is major, anything else a
patch); `contract` counts OpenAPI changes only, for a service released per API change. arz prints
the version and the tag it would carry; your workflow creates the tag.
[docs/usage.md](docs/usage.md#the-next-version-of-a-component) explains both.

## Deploys

```sh
arz tag --component api --environment production --commit "$DEPLOYED" \
  --confirmed-by "$RUN_URL" --push
```

A deploy tag says a commit runs somewhere, so arz writes it only with a confirmation (the deploy
run's URL), never moves or deletes one, and a note may call a change deployed only when a deploy
tag backs it. [The deploy example](docs/examples/deploy.yml) tags in a job that runs only after the
deploy succeeded. [docs/usage.md](docs/usage.md#deploys) has the details.

## Writing with a model

```sh
export ANTHROPIC_API_KEY=…    # from a secret; never a flag or a file
arz write --engine api --facts "$facts"
```

`arz write` asks a model to write each note from the facts file and the audience's writer prompt
(`arz prompt`), and saves a note only when it passes `arz check`, after one revision at most. The
core of arz depends on no model provider, never reads another tool's stored login, and every other
command works without a key. [docs/usage.md](docs/usage.md#writing-with-a-model) has the details.

## Configuration

An optional `.arz.toml` at the repository root:

```toml
version = 1
audiences = ["engineering", "stakeholders", "operations", "integrators"]
board = { path = "backlog" }            # a Backlog.md board in this repository
pushed = "refs/remotes/origin/main"     # commits reachable from here count as pushed

[components.api]
path = "services/api"                   # "" for the whole repository
tags = "api-v*"                         # this component's release tags
openapi = "services/api/openapi.yaml"   # compared at both ends of every range
migrations = ["services/api/migrations/**"]
version_rule = "contract"               # or "semver", the default

[components.web]
path = "apps/web"
tags = "web-v*"
audiences = ["engineering", "stakeholders"]
```

[docs/usage.md](docs/usage.md#configuration) describes each key.

## What a note looks like

A stakeholders note, as `arz render` writes it (ids shortened here):

```markdown
# Release note for stakeholders

Component “api” from “api-v1.3.0” [3f2a9c1] to “api-v1.4.0” [8b1d0e7].

## Work
- [SHOP-12] “Let customers export invoices as CSV”, “Done”: “Export is on the invoices page.”
- [SHOP-15] “Faster search”, “In Progress”

## Other changes
- Fixed: “rounding of totals in the summary” [5c7e2a0]
```

Text taken from the repository is quoted and escaped. Every line cites a commit `[5c7e2a0]`, a
task `[SHOP-12]` or a decision `[decision-3]` from the facts.

## On GitHub Actions

arz behaves the same on a runner as on a terminal: never interactive, stable exit codes, and a
clear fix when a checkout is too shallow for the range. This repository is also an Action that
installs a verified arz release (checksum and build provenance attestation) with the pinned
git-cliff and oasdiff, fetches the history the range needs, runs one command, and shows the notes
and every problem in the job summary:

```yaml
- uses: gautamr/agent-releasez@<commit of the release> # v0.1.0
  with:
    command: check-commits
    args: |
      --from-ref
      ${{ github.event.pull_request.base.sha }}
      --message=${{ github.event.pull_request.title }}
```

| Input | Meaning |
| --- | --- |
| `command` | the arz command to run (required) |
| `args` | its arguments, one per line, never passed through a shell |
| `notes` | for `check`: a JSON array of note paths, such as a render step's `written` |
| `version` | the arz release to install (default: the Action's own) |
| `binary` | an arz binary of your own instead of a release |
| `working-directory`, `fetch-history`, `token` | where to run, whether to deepen a shallow checkout, the token for verification and fetching |

| Output | Meaning |
| --- | --- |
| `exit-code`, `outcome` | arz's exit code and its name (`success`, `rejected`, …) |
| `written` | the files written, as a JSON array (`fromJSON(…)[0]` is a facts file) |
| `result` | the path of the JSON result |
| `version`, `tag` | for `version`: the next version and tag |

Two workflows to copy: [a release delta on every pull request](docs/examples/pull-request.yml)
and [the deploy tag and notes after a deploy](docs/examples/deploy.yml). The full reference is
[docs/github-action.md](docs/github-action.md).

## Adopting arz

[docs/adopting.md](docs/adopting.md) takes an existing repository from nothing to a gated commit
history, a release delta on every pull request, computed versions and confirmed deploy tags, one
step at a time. Each step is useful on its own.

## Documentation

| Document | What is in it |
| --- | --- |
| [docs/usage.md](docs/usage.md) | The user guide: configuration, boards, ranges, the check, versions, deploys, output and exit codes, CI, troubleshooting |
| [docs/adopting.md](docs/adopting.md) | Adopting arz in an existing repository, step by step |
| [docs/github-action.md](docs/github-action.md) | The Action's inputs, outputs, verification and permissions |
| [docs/SPEC.md](docs/SPEC.md) | The specification: the contract the tests are written from |
| [docs/algebra.md](docs/algebra.md) | Why consecutive notes add up, and the laws that are tested |
| [docs/research.md](docs/research.md) | The evidence behind the design choices |
| [CHANGELOG.md](CHANGELOG.md) | Every change, by release |

## Contributing, security and licence

Contributions are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) explains the setup (every tool is
pinned through mise), the checks, how work is tracked, and how releases are made, by CI only.
Report security problems privately, as [SECURITY.md](SECURITY.md) describes. Everyone taking part
follows the [Code of Conduct](CODE_OF_CONDUCT.md).

arz is released under the MIT licence. See [LICENSE](LICENSE).
