# agent-releasez

**Release notes you can trust, from a git range, at any time.**

agent-releasez (command `arz`) collects what changed between two points in a repository (the
commits, and the tasks and decisions from a [Backlog.md](https://github.com/MrLesk/Backlog.md)
board), writes a plain note for each audience, and checks that every line of every note cites a
commit, task or decision it came from. A language model or a person may rewrite the note in
friendlier words; the same check applies to them, so nothing gets invented along the way.

It works on a whole repository or on one path inside a monorepo, the same way on your terminal and
on a GitHub Actions runner.

> Status: early, not yet released (version 0.0.0). The commands below work today when built from
> source; release binaries and a GitHub Action come with 0.1.0. See [CHANGELOG.md](CHANGELOG.md).

## Why

- **Notes at any time.** Write a note for a release, for a sprint, or for whatever has not been
  released yet. arz keeps no state: each note covers a git range, and consecutive notes on the
  main line add up, so no change is lost or counted twice (a hotfix released from a side branch
  and merged back is the one exception; see the guide).
- **Every line is cited.** `arz check` rejects a line that cites nothing, a citation that names
  nothing in the facts, and a "deployed" or "live" claim that the facts do not back. A merged
  change is never called shipped.
- **Ranges, not dates.** A commit made before midnight and released after lands in exactly one
  note, because ranges come from tags, not from a calendar.
- **Same input, same bytes.** The same refs and configuration give byte-identical facts and notes
  everywhere; no clock, locale or environment leaks in.
- **One note per audience.** Engineers, stakeholders, operations and API integrators each get a
  note written for them.

arz runs [git-cliff](https://git-cliff.org) to classify commits; it does not replace it. If a
changelog from Conventional Commits is all you need, git-cliff alone is enough.

## Install

arz needs git 2.34 or newer and [git-cliff](https://git-cliff.org) **2.14.2** on the `PATH` (arz
checks the version). Until 0.1.0 ships binaries, build it with Rust 1.100 or newer:

```sh
cargo install --git https://github.com/gautamr/agent-releasez --locked arz
```

With [mise](https://mise.jdx.dev), `mise x git-cliff@2.14.2 -- arz …` runs arz with the pinned
git-cliff without installing it globally.

## Quick start

Run these inside the repository you want notes for.

```sh
# 1. Gather the facts of a range: commits, tasks and decisions. arz prints the path it wrote,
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
| Any two points | `arz facts --component api --from-ref <ref> --to-ref <ref>` |

`--component` can be left out when the configuration has one component (or none). Releases and
notes at any time need the component's `tags` glob.

Releases are your tags (`tags = "api-v*"` in the configuration). A sprint ends at its last
release, marked with an annotated tag `sprint/<component>/<n>`. Because `--since-release` and
`--release` find the previous release the same way, the note of unreleased work at a commit and
the release note you write after tagging that commit hold the same commits. [docs/usage.md](docs/usage.md#which-changes-a-note-covers) has
the details.

## Configuration

An optional `.arz.toml` at the repository root:

```toml
version = 1
audiences = ["engineering", "stakeholders", "operations"]
board = { path = "backlog" }          # a Backlog.md board in this repository
# board = { repository = "hub", path = "backlog" }   # or in a separate hub repository
pushed = "refs/remotes/origin/main"   # commits reachable from here count as pushed

[components.api]
path = "services/api"                 # "" for the whole repository
tags = "api-v*"                       # this component's release tags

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

Text taken from the repository is quoted and escaped, so a commit message cannot add a heading, a
link or a citation of its own. Every line cites a commit `[5c7e2a0]`, a task `[SHOP-12]` or a
decision `[decision-3]` from the facts.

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

## Documentation

- [docs/usage.md](docs/usage.md): the user guide (configuration, boards, ranges, the check,
  output and exit codes, CI).
- [docs/SPEC.md](docs/SPEC.md): the specification, the contract the tests are written from.
- [docs/algebra.md](docs/algebra.md): why consecutive notes add up, and the laws that are tested.
- [docs/research.md](docs/research.md): the evidence behind the design choices.

## Contributing

Contributions are welcome; [CONTRIBUTING.md](CONTRIBUTING.md) explains the setup (tools are pinned
through mise), the checks and how work is tracked. Report security problems privately, as
[SECURITY.md](SECURITY.md) describes. Everyone taking part follows the
[Code of Conduct](CODE_OF_CONDUCT.md).

## Licence

MIT. See [LICENSE](LICENSE).
