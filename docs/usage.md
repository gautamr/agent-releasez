# Using arz

This guide shows how to use arz on your repository. [SPEC.md](SPEC.md) is the precise contract;
where the two seem to differ, the specification wins.

- [Install](#install)
- [How arz works](#how-arz-works)
- [Configuration](#configuration)
- [Which changes a note covers](#which-changes-a-note-covers)
- [Tasks and decisions from a board](#tasks-and-decisions-from-a-board)
- [Notes and the check](#notes-and-the-check)
- [The next version of a component](#the-next-version-of-a-component)
- [Output and exit codes](#output-and-exit-codes)
- [In GitHub Actions](#in-github-actions)
- [When something goes wrong](#when-something-goes-wrong)

## Install

You need:

- git 2.34 or newer;
- [git-cliff](https://git-cliff.org) at exactly the version arz pins, **2.14.2**, on the `PATH`.
  arz checks it and stops with `tool-version` otherwise, so two machines never classify commits
  differently;
- [oasdiff](https://github.com/oasdiff/oasdiff) at exactly **1.38.0** on the `PATH`, only when one
  of a component's `openapi` files is at the to-end of the range.

With [mise](https://mise.jdx.dev), one line pins all three for the project:

```sh
mise use github:gautamr/agent-releasez@0.1.0 git-cliff@2.14.2 github:oasdiff/oasdiff@1.38.0
arz --version
```

Release archives for Linux x86_64 and arm64 and macOS arm64 are on the
[releases page](https://github.com/gautamr/agent-releasez/releases), each with a SHA-256 sum and a
build provenance attestation (`gh attestation verify`; the README shows the command). In GitHub
Actions, the [arz Action](github-action.md) installs and verifies them for you. To build from
source, with Rust 1.100 or newer:

```sh
cargo install --git https://github.com/gautamr/agent-releasez --tag v0.1.0 --locked arz
```

From a clone of this repository, `cargo install --path crates/arz --locked` does the same.

## How arz works

```text
refs ──► range ──► facts.json ──► render ──► note.md ──► check
```

1. **`arz facts`** resolves a range of commits, `from..to` as git defines it, and writes a
   *facts file*: the commits that touch the component, the tasks they name, the decisions
   recorded in the range, and how each end of the range was found. It is JSON with a versioned
   schema (`arz schema` prints it).
2. **`arz render`** writes one Markdown note per audience from the facts file, with no model.
3. **`arz check`** reads any note (rendered, edited by a person, or written by a model) and
   rejects every line that does not cite the facts.

arz keeps no state between runs. Everything a note depends on is in git (commits, tags, the board
files at a commit) and in the configuration, so the same refs give the same bytes on every
machine.

A **component** is a repository plus a path prefix. A single repository is one component, named
`default` when there is no configuration. A commit belongs to a component when it changes a file
under its path; a commit that touches two components appears in the facts of both.

## Configuration

arz reads `.arz.toml` at the repository root, or the file `--config <path>` names (relative to the
root). It never looks anywhere else. Without a file, arz uses one component `default` for the
whole repository, the audience `engineering`, and no board. An unknown key is an error that names
it, so a typo never passes silently.

```toml
version = 1                                   # required

output = "release-notes"                      # where facts and notes go (the default)
audiences = ["engineering", "stakeholders", "operations", "integrators"]
board = { path = "backlog" }                  # a Backlog.md board in this repository
# board = { repository = "hub", path = "backlog" }  # a board in another repository
cliff = "cliff.toml"                          # your git-cliff configuration, to classify commits
pushed = "refs/remotes/origin/main"           # commits reachable from here count as pushed

[components.api]
path = "services/api"                         # path prefix; "" is the whole repository
tags = "api-v*"                               # glob of this component's release tags
audiences = ["engineering", "integrators"]    # overrides the top-level list
```

| Key | Meaning |
| --- | --- |
| `version` | the configuration format, `1` |
| `output` | folder for facts and notes, relative to the root; created when missing |
| `audiences` | every audience a note may be written for; default `["engineering"]` |
| `board` | where the Backlog.md board is: `path` in this repository, or `repository` (a label) and `path` in another |
| `cliff` | a git-cliff configuration whose commit parsers give each commit its group; its templates are not used |
| `pushed` | the one ref whose commits are marked `pushed` rather than `committed` |
| `instructions.<audience>` | extra writer instructions for a configured audience, at most 2000 characters, added to its writer prompt after the rules (see Writing or editing a note yourself) |
| `components.<name>.path` | the component's path prefix |
| `components.<name>.tags` | the glob of its release tags, needed for `--release`, `--since-release` and `arz version` (there a literal prefix and one star) |
| `components.<name>.audiences` | its audiences, a subset of the top-level list |
| `components.<name>.version_rule` | what decides `arz version`: `semver` (Conventional Commits, the default) or `contract` (the API contract changes; needs `openapi`) |
| `components.<name>.initial_version` | the version of a first release, `MAJOR.MINOR.PATCH`; default `0.1.0` |

`model` names the model of `arz write --engine api` (see
[Writing with a model](#writing-with-a-model)); `--model` overrides it. `components.<name>.environments` name where a component is deployed and how arz finds
what runs there (see [Deploys](#deploys)); an `endpoint` anchor is accepted but not read yet.

Names of components, audiences and the board repository use lowercase letters, digits and `-`.
Paths are relative to the repository root and use `/`.

### API contract, migrations and path hints

A component can name its OpenAPI file, the folders its migrations live in, and paths whose
change asks something of a reader of the notes. Commit the OpenAPI file, even one generated at
build time: arz compares it at the two ends of the range, and it is the only source of contract
changes.

```toml
[components.api]
openapi = ["services/api/openapi.yaml", "services/api/admin.json"]  # or one path as a string
migrations = ["services/api/migrations/**"]   # a file added under these is a migration

[[components.api.hints]]
name = "config-keys"
paths = ["services/api/config/*.toml"]        # * stays in one folder, ** crosses folders
action = "Add the new configuration keys before deploying."
audiences = ["operations"]                    # default: every audience of the component
```

- **Contract.** arz runs oasdiff (the version `mise.toml` pins) on each file at both commits,
  read from git. Each change is `breaking` (oasdiff's error or warning level) or `compatible`
  (info), keeps oasdiff's `level`, and names its `spec`: the file stem, so two files of a
  component need different stems. A file at one end only is a `spec-added` (compatible) or
  `spec-removed` (breaking) change; a new file is still loaded, so a broken one fails the run.
  A configured file at neither end is an `openapi-missing` warning, and a breaking change whose
  commits are not marked breaking (`!` or a `BREAKING CHANGE` footer) an
  `unmarked-breaking-change` warning. When no file is at either end, the facts say
  `no-openapi-file` and oasdiff is not needed; otherwise a missing oasdiff stops arz with exit
  3. A file that does not load is named with the ref it failed at; arz still compares the
  others, then exits 3 without writing facts. Endpoints marked `draft` or `alpha` are left
  out, as oasdiff does by default.
- **Migrations** are the files the range adds that match a glob.
- **Hints** mark the commits that change a matching file as action required, with your action
  text. Two hints need no configuration: `contract` for a breaking contract change and
  `migrations` for an added migration, so those names are taken.

## Which changes a note covers

Every note covers a range from one commit to another. You choose it in one of four ways; each end
is recorded in the facts with how it was found (`source`).

### Any two points

```sh
arz facts --from-ref v1.2.0 --to-ref main
```

Any git revision works: a tag, a branch, a commit id, `HEAD~3`. Refs that depend on the local
machine (`@{upstream}`, `main@{yesterday}`) are refused.

### A release

```sh
arz facts --component api --release api-v1.4.0
```

The range runs from the previous release, the nearest earlier tag on the main line (first
parents) that matches the component's `tags` glob, to this one. For the very first release there is no previous one: pass `--from-ref`
with the commit it starts after.

### What is not released yet, at any time

```sh
arz facts --component api --since-release              # latest release .. HEAD
arz facts --component api --since-release --to-ref main
```

The range runs from the latest release on the main line behind the to-ref (default `HEAD`) to
it. "Main line" means first parents: a release tagged on a hotfix branch and merged back does not
count, so the hotfix's commits show up again here and in the next release note. Use it for a
note in the middle of a sprint, for a pull request preview, or simply to see what is waiting. On
a commit that is itself a release, the range is empty.

Because the next release starts from the same latest release, the release note you write once
`api-v1.5.0` is tagged holds exactly the commits of the last `--since-release` note at that
commit, so an early note and the release note never disagree about what is in the release.

### A sprint

```sh
arz facts --component api --sprint 12        # sprint/api/11 .. sprint/api/12
```

A sprint ends at the commit of its last release. Mark it with an annotated tag when the sprint
closes, and never move it:

```sh
git tag -a sprint/api/12 -m "sprint 12" api-v1.4.0^{commit}
git push origin sprint/api/12
```

A commit made before the close but released after it lands in the next sprint, once. The release
notes of a sprint follow one another, so together they hold exactly the sprint note's commits. The
first sprint needs a tag `sprint/<component>/<n-1>` on its starting commit, or `--from-ref`.

### Ranges that are not a straight line

- **Rollback**: the to-ref is an ancestor of the from-ref (an environment moved back). The range
  holds no commits, and a `rollback-range` warning says how many were left behind.
- **Diverged**: neither end is an ancestor of the other (a rebase or a force-push). arz keeps
  git's range, records the merge base, warns with `diverged-range`, and the note says so in its
  first line. It never quietly picks another starting point.

### Pushed commits

With `pushed` configured, each commit reachable from that ref is marked `pushed`, the others
`committed`. Fetch the ref first; when it does not resolve, arz stops with `pushed-missing` and
the fetch command, rather than calling everything merely committed.

## Deploys

Each environment of a component names an anchor: `deploy-tag` (the default) or `build` for an
app whose store or beta upload is the deploy. After a deploy succeeds, tag the commit it deployed:

```sh
arz tag --component api --environment production --commit <deployed commit> \
  --confirmed-by "https://github.com/<owner>/<repo>/actions/runs/<id>"
```

The tag is `deploy/api/production/<YYYYMMDDTHHMMSSZ>`, annotated, and records the confirmation.
Without `--confirmed-by` arz refuses (`deploy-unconfirmed`, exit 4): a tag says the commit runs
there, so only the step that knows the deploy succeeded should write it. For an upload, add
`--build <number>`. arz never moves or deletes a tag; a second tag in the same second is
`tag-exists` (exit 4). git takes the tagger from the repository's own configuration, so set
`user.name` and `user.email` there (a workflow sets the bot's).

`arz tag` creates the tag only. `--push` pushes that one tag to `origin` (or the remote `--remote`
names); without write access it fails with `tool-failed` (exit 3), the tag stays local, and arz
still prints its name. The push uses only the repository's own git configuration, never your
global credential helper, and never asks for a password: on a laptop, leave out `--push` and push
the tag yourself with `git push origin refs/tags/<tag>`.
[examples/deploy.yml](examples/deploy.yml) is a deploy workflow that tags in a job that runs only
after the deploy job succeeded, with `contents: write` on that job alone.

Then the facts of a deploy:

```sh
arz facts --component api --deploy production            # previous deploy to the newest
arz facts --component api --since-deploy production      # what the next deploy would add
arz facts --component mobile --deploy beta --build 42    # the upload of build 42
```

The commits of a `--deploy` range are `deployed`, so a note may say they are live; those of
`--since-deploy` are not. Run each deploy's facts and the ranges form a chain: each starts where
the one before ended. Only tags `arz tag` would write count (annotated, a timestamp that exists, the
confirmation in the message); any other tag under the prefix is left out with the warning
`deploy-tag-ignored`. arz cannot tell who pushed a tag, so protect `refs/tags/deploy/**` with a
tag ruleset that blocks updates and deletions and lets only the actors you choose create tags. A
ruleset decides by actor, not by workflow: every workflow that may write contents acts as the same
`github-actions` identity, so give that permission to the deploy tag job alone.

## Tasks and decisions from a board

With a `board` configured, arz reads a [Backlog.md](https://github.com/MrLesk/Backlog.md) board
through git, at the commit the range ends on, never from your working tree.

- **Tasks** are the ids that the component's commit messages name, using the board's
  `task_prefix` (from `backlog/config.yml`) in any case on word boundaries: `SHOP-12`, `shop-12`,
  and subtasks like `SHOP-12.1`. Each task carries its title, status and Final Summary section. An
  id the board does not have is kept with `on_board: false` and a `task-not-on-board` warning; it
  is never invented.
- **Decisions** are the decision files the range adds whose ids are new on the board.
- A board file arz cannot read is left out with a `board-file-unreadable` warning.

### A board in a hub repository

Teams that keep one board for several repositories configure
`board = { repository = "hub", path = "backlog" }` and pass a clone of the hub:

```sh
arz facts --release api-v1.4.0 --board-checkout ../hub [--board-ref main]
```

The board is read at `--board-ref` (default the clone's `HEAD`), and the facts record the label,
path and commit, so the same hub commit gives the same tasks everywhere. A hub shares no history
with your repository, so its decisions are the ones your commit messages name (`decision-7`).
Without `--board-checkout`, arz stops with `board-missing` and the flag to pass.

## Notes and the check

### Rendering

```sh
arz render --facts release-notes/api/<from12>..<to12>/facts.json
```

writes `<audience>.md` beside the facts for each audience of the component:

| Audience | The note holds |
| --- | --- |
| `engineering` (and any audience without a template of its own) | breaking changes, then commits by kind (Added, Changed, Deprecated, Removed, Fixed, Security, Other), every task with its status, and decisions |
| `stakeholders` | breaking changes, the tasks worked on with their summaries, other user-facing changes no task names, and decisions |
| `operations` | breaking changes and what to do around a deploy |
| `integrators` | API changes for the consumers of an API |

A commit's kind comes from its Conventional Commit type: `feat` Added, `fix` Fixed, `perf` and
`refactor` Changed, `revert` Removed, `deprecate` Deprecated, `security` Security, anything else
Other. Rendering again overwrites the notes, so edit a copy if you want to keep your changes.

### Writing or editing a note yourself

A note may be rewritten by a person or a model, as long as it passes `arz check`. Give the
writer the facts file and the writer prompt for the note's audience:

```sh
arz prompt --audience stakeholders > prompt.md
```

`arz prompt` prints the same rules for every writer, so a coding agent, `arz write` and a person
work from one text: use only the facts file, cite every line, and never say deployed unless the
facts do. It also lists the audience's sections. The audience must be one of the configuration's
`audiences` (with no `.arz.toml`, only `engineering`); any other is a usage error
(`audience-unknown`, exit 2). The prompt depends on the audience and the configuration's
`[instructions]` for it alone, so it is the same on a terminal and on a runner. Instructions
add a last section that puts the rules first: a note that follows them against the rules still
fails `arz check`. Instructions are part of the model's system prompt and can steer what a note
leaves out, which the check cannot see, so review changes to `.arz.toml` like code. In short,
the check wants:


- every line except blank lines and headings cites at least one thing from the facts, in square
  brackets: a task `[SHOP-12]`, a decision `[decision-3]`, or a commit by at least seven hex
  digits `[3f2a9c1]`;
- every citation names something in the facts;
- a line that says *deployed*, *live*, *shipped*, *released* or *rolled out* (headings included)
  may cite only things the facts mark as deployed, which only the facts of a deploy
  (`--deploy`, see [Deploys](#deploys)) do; otherwise say "committed" or "pushed", as each
  commit's `delivery` shows;
- no line has a link, an image, a web address, HTML (comments included), an e-mail address or
  an @-mention, and no line starts a link definition such as `[ARZ-1]: …` (`link-in-note`): name
  the thing in words and cite it. A web address inside a commit summary the line quotes and
  cites is fine: `arz render` escapes it as `https\://` and `www\.` so it is no link, and a
  writer quoting it must escape it the same way.

Text in `“…”` that is exactly the escaped text of something the same line cites (a commit
summary, a task title) is a quotation, not a claim: a rendered note quotes a commit message that
says "deployed" without making the claim itself. `\[` writes a bracket that is not a citation.

```sh
arz check --facts release-notes/api/<from12>..<to12>/facts.json notes/api-1.4.0.md
```

Each rejected line is reported with its file and line, and the check exits 1:

```text
error[uncited-line]: notes/api-1.4.0.md:7: the line cites no task, decision or commit of the facts
error[unsupported-deployed]: notes/api-1.4.0.md:9: the line says deployed (…), but not everything it cites is deployed; …
```

The check limits what a writer can invent; it does not prove that a cited item is described
correctly. Read the note.


### Writing with a model

`arz write --engine api` asks the Anthropic Messages API to write each note from the facts file,
and saves a note only when it passes `arz check`:

```sh
export ANTHROPIC_API_KEY=…            # from a secret in a workflow; never a flag or a file
arz write --engine api --facts release-notes/api/3f2a9c1d0b7e..9c41e2f07a3b/facts.json
arz write --engine api --facts … --audience stakeholders --model claude-opus-5-5
```

Each note goes beside the facts as `<audience>.model.md`, so the rendered `<audience>.md` stays as
it was. The model sees the audience's writer prompt (`arz prompt`, with any configured instructions)
and the facts file, nothing else; the JSON result lists the instructions it used as
`instructions`. A draft the check rejects goes back to the model once with the rejected lines; if the
revision fails too, that note is not written (a file from an earlier run stays as it was, and
the message says so), each rejected line is reported at its line, and arz exits 1. A repeated
`--audience` is written once. The model is `--model`, then `model` in `.arz.toml`, then `claude-sonnet-5-5`; pin it in
the configuration so a run does not change when the default does.

The key is read from `ANTHROPIC_API_KEY` only and is never printed or written. Without it arz
writes nothing and exits 3 with `credential-missing`: in a workflow, skip the step (for example on
a pull request from a fork, which gets no secrets) or run `arz render` instead. arz sends the
request through `curl`, which macOS and GitHub runners have; it runs curl with arz's cleared
environment, so proxy variables and `~/.curlrc` are not used, and a runner that reaches the internet
only through a proxy cannot use mode 3 yet. A rate limit or an overloaded server is retried twice,
after 2 and 8 seconds. Any other API error (a bad key, a model that does not exist) exits 3 with
`tool-failed` and the status; the notes written before it stay listed in the result.
Each run costs the tokens of the facts file and the note, twice when a draft is revised.
## The next version of a component

`arz version` prints the version the next release of a component should have, so a pipeline can
tag the merge commit without a person choosing the number. It counts from the component's latest
release tag, the same one `--since-release` starts from, to `HEAD` or `--to-ref`:

```sh
arz version --component api              # prints 1.4.1, and nothing else
arz version --component api --to-ref main
```

```toml
[components.api]
tags = "api-v*"            # a literal prefix and one star: the version is what follows it
openapi = "services/api/openapi.yaml"
version_rule = "contract"  # or "semver", the default
initial_version = "0.1.0"  # the default
```

The version of `api-v1.4.0` is `1.4.0`: the tag without the prefix of the glob, which must be plain
`MAJOR.MINOR.PATCH`. If the latest release tag is anything else, such as `api-v1.5.0-rc.1`, arz
exits 2 and names the tag. The tag the version would carry (`api-v1.4.1`) is in the result;
**arz never creates, moves or pushes it**: your workflow tags the commit.

Two rules decide, and both pick the greatest bump among the changes. A bump resets the lower
parts, and while the major is 0 a major bump moves the minor.

| Rule | Major | Minor | Patch |
| --- | --- | --- | --- |
| `semver` | a breaking commit (`!` after any type, as in `feat!:` or `fix!:`, or a `BREAKING CHANGE` footer) | a `feat` commit | any other commit of the component |
| `contract` | a breaking contract change, including a removed OpenAPI file | – | a compatible contract change, including an added OpenAPI file |

Under `contract`, commits that change no contract release nothing, whatever their type: a
service with a release per API change tags only when the API changed. Under `semver` a range with
no commit of the component releases nothing either. A `semver` component that lists `openapi`
files still has its contract compared with the commits (oasdiff needed): the version comes from
the commits, and a breaking API change no commit marks is an `unmarked-breaking-change` warning.
A missing oasdiff or a spec that does not load stops it (exit 3), as it stops `arz facts`.

When there is nothing to release, arz prints nothing and **exits 1** (problem `no-release`), so a
workflow can skip the tag; every real failure is 2 or above. For example:

```sh
version=$(arz version --component api) || { [ $? -eq 1 ] && exit 0; exit 1; }
git tag -a "api-v$version" -m "api $version"
```

When no release tag exists:

- in a complete clone that has tags, none matching the glob, arz prints `initial_version` and
  warns (`first-release`);
- when tags match the glob but none is on the main line behind the to-ref (tagged on a side
  branch, or on a commit a rebase-merge rewrote), arz stops with `ref-not-found` (exit 2) and
  names them: the component has released, so this is never a first release;
- in a shallow clone, or one with no tags at all, arz stops with `shallow-history` or
  `tags-missing` (exit 3), because the release may simply not be fetched, and tagging a first
  release twice is worse than stopping. Fetch the history and tags. For a repository that has
  never released, pass `--first-release` in a complete clone (`fetch-depth: 0`) to print the
  initial version; a shallow clone still stops.

`arz version` reads the facts of its range in memory: it writes no facts file and does not read a
board. `--result <file>` and `--format json` add a `version` object to the result with the
version, the tag, the release it follows (tag and commit), the commit, the rule, the bump and the
changes that decided it, each citing its commit or contract change; `--format github` prints
it as one notice. `bump` is what the changes called for: `major` next to a version whose minor
moved is a breaking change while the major is 0.

## Output and exit codes

Files are the same whatever you print. `--format` changes only what arz prints:

| `--format` | Prints |
| --- | --- |
| `text` (default) | written paths on standard output, problems on standard error, coloured on a terminal unless `NO_COLOR` is set |
| `json` | one JSON result on standard output: command, outcome, exit code, files written, item counts, kinds not produced, problems |
| `github` | one GitHub workflow annotation per problem (`::error file=…,line=…,title=arz <code>::…`), then a summary line |

`--result <path>` also writes the JSON result to a file, whatever the format, so one run can print
annotations and hand its outputs to the next step.

| Exit code | Meaning |
| --- | --- |
| 0 | done; warnings may have been printed |
| 1 | `arz check` rejected a note, `arz check-commits` found a commit or message that is not a Conventional Commit or an unmarked breaking change, or `arz version` found nothing to release |
| 2 | a usage problem: an unknown flag or ref, an invalid configuration or facts file |
| 3 | a problem with the surroundings: shallow history, missing tags, git, git-cliff or oasdiff missing, failing or at another version, a spec that does not load, not inside a git repository, a grafts file, a file that cannot be read or written |
| 4 | an action a rule forbids: `arz tag` without a confirmation, or a tag that exists |
| 5 | a bug in arz; please report it |

When several apply, the code is the first of 5, 2, 3, 4, 1, 0.

## In GitHub Actions

Use the arz Action, `uses: gautamr/agent-releasez@<commit>`: it installs a verified arz release
with the pinned git-cliff and oasdiff, fetches the history the range needs, runs one command and
shows the notes and problems in the job summary. [docs/github-action.md](github-action.md) lists
its inputs and outputs, and [docs/examples/](examples/) holds a pull request workflow and a deploy
workflow to copy.

Without the Action, arz runs in any workflow as on a terminal: check out with `fetch-depth: 0`,
put arz, git-cliff 2.14.2 and (for `openapi` files) oasdiff 1.38.0 on the `PATH`, for example
with `mise use github:gautamr/agent-releasez@<version> git-cliff@2.14.2 github:oasdiff/oasdiff@1.38.0`,
and pass `--format github`. A workflow that writes and checks the release note whenever a release
tag is pushed:

```yaml
name: release-note
on:
  push:
    tags: ["api-v*"]
permissions:
  contents: read
jobs:
  note:
    runs-on: ubuntu-latest
    steps:
      # Pin every action to a full commit SHA in your own workflow.
      - uses: actions/checkout@v5
        with:
          fetch-depth: 0
          persist-credentials: false
      - id: facts
        uses: gautamr/agent-releasez@<commit> # the release you reviewed
        with:
          command: facts
          args: |
            --component
            api
            --release
            ${{ github.ref_name }}
      - id: render
        uses: gautamr/agent-releasez@<commit>
        with:
          command: render
          args: |
            --facts
            ${{ fromJSON(steps.facts.outputs.written)[0] }}
      - uses: gautamr/agent-releasez@<commit>
        with:
          command: check
          args: |
            --facts
            ${{ fromJSON(steps.facts.outputs.written)[0] }}
          notes: ${{ steps.render.outputs.written }}
```

The tag reaches arz as one argument line, never pasted into a shell line. For a note at any time,
run the same steps on `workflow_dispatch` with `--since-release`. With a hub board, check the hub
out in an earlier step and pass `--board-checkout`. The job's own token reads only this
repository, so a private hub needs a token of its own for that checkout (a secret, with
`persist-credentials: false`).

### Checking commit messages on every pull request

arz reads what each commit says it is, so commits must be Conventional Commits:
`type(scope)!: description`, such as `feat(api): add POST /v1/items` or
`fix!: drop the old field`. A commit on the main line is never reworded, so stop a bad message
before it merges, with a job on every pull request:

```yaml
name: commits
on:
  pull_request:
    # edited too, so a title changed after a green run is checked again before a squash merge.
    types: [opened, edited, synchronize, reopened]
permissions:
  contents: read
jobs:
  conventional:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v5
        with:
          fetch-depth: 0
          persist-credentials: false
      - name: Every commit and the title are Conventional Commits
        uses: gautamr/agent-releasez@<commit> # the release you reviewed
        with:
          command: check-commits
          args: |
            --from-ref
            ${{ github.event.pull_request.base.sha }}
            --to-ref
            HEAD
            --message=${{ github.event.pull_request.title }}
```

Make the job a required check on the main branch, and protect `.github/workflows/` (CODEOWNERS
review, or a workflow your ruleset requires): a pull request runs its own copy of the workflow
and could change the step. `--message` checks the title too, which a squash merge uses as the
commit message; the title, like the tag above, reaches arz as one argument line and never a
shell, and `--message=` keeps a title that starts with `-` from reading as a flag. A merge
passes only with the subject git or the hosting service writes (`Merge branch '…'`,
`Merge pull request #…`), and a revert only with git's `Revert "…"` or `Reapply "…"` subject and
its `This reverts commit …` line. At most 20 commits are named, then the rest are counted. When the configuration names `openapi` files, the job also checks the contract (install
oasdiff too): each file must be committed (`openapi-missing`), must load at the head, and a
breaking change must come from a commit marked breaking (`unmarked-breaking-change`); the
title must then be marked breaking too, since a squash merge commits with it, and a breaking
title marks the whole change. The base's configuration is read too, so removing a spec's entry
in the same pull request does not hide the removal. Keep an entry for a removed spec until the
release that removes it is out: until then it is only a warning. Locally,
`arz check-commits --from-ref origin/main` checks a branch before you push it. For commits that
are already history, `arz facts` and `arz version` only warn (`unconventional-commit`): such a
commit counts as a patch.

## When something goes wrong

Every problem has a stable code and says what to do. The common ones:

| Code | What happened | What to do |
| --- | --- | --- |
| `shallow-history` | the clone lacks history the range needs | `git fetch --unshallow --tags`, or `fetch-depth: 0` in `actions/checkout` |
| `tags-missing` | a ref does not resolve and the clone has no tags | `git fetch --tags`, or `fetch-tags: true` |
| `ref-not-found` | a ref does not resolve, or there is no earlier release or sprint tag | check the ref; for a first release or sprint, pass `--from-ref`; instead of `--since-release` with no release yet, give `--from-ref` and `--to-ref` |
| `audience-unknown` | `arz prompt --audience` names an audience the configuration does not list | pass one of the `audiences` the message lists, or add it to the configuration |
| `component-unknown` | the configuration has several components and `--component` is missing or names none of them | pass `--component` with one of the names the message lists |
| `not-a-repository` | arz was not run inside a git repository | run it from the repository you want notes for |
| `grafts-present` | the repository has a grafts file, which would change how history is read | `git replace --convert-graft-file` |
| `path-access` | a file arz must read or write cannot be | check the path, from the repository root, and its permissions |
| `tool-missing`, `tool-version` | git, git-cliff or oasdiff is missing or at another version | install the pinned version: git-cliff 2.14.2 (`mise x git-cliff@2.14.2 -- arz …`), oasdiff 1.38.0 when an `openapi` file is at the to-ref (`mise x github:oasdiff/oasdiff@1.38.0 -- arz …`) |
| `flag-invalid` | a flag that does not fit, such as `--release` without a `tags` glob | follow the message |
| `config-invalid`, `config-unsupported` | the configuration has a mistake, or a key for a feature not built yet | fix or remove the key the message names |
| `tool-failed` | a tool failed, for example oasdiff could not load an OpenAPI file at one end, or the Messages API answered with an error | fix each file the messages name, or compare other refs; for `arz write`, act on the status and error type the message names |
| `credential-missing` | `arz write --engine api` found no usable `ANTHROPIC_API_KEY` (exit 3) | set it from a secret, or skip the step or run `arz render` instead |
| `board-missing` | a hub board without a usable `--board-checkout` | pass a clone of the hub, at the right `--board-ref` |
| `pushed-missing` | the configured `pushed` ref is not in this clone | run the fetch command the message shows |
| `facts-invalid` | a facts file that is damaged or from another schema version | write it again with this arz |
| `no-release` | `arz version` found nothing to release since the latest release tag (exit 1) | nothing: skip the tag |
| `unconventional-commit` | a commit, or the pull request title, is not a Conventional Commit: an error from `arz check-commits` (exit 1), a warning from `arz facts` and `arz version` | reword it before it merges (`git commit --amend`, or rebase the branch), as `type(scope): description` |
| `openapi-missing` | a configured `openapi` file is at neither end of the range: an error from `arz check-commits` (exit 2) when the file was never committed, otherwise a warning, as from `arz facts` and `arz version` | commit the OpenAPI file, or fix the path in `components.<name>.openapi`; drop the entry of a removed spec after the release that removes it |
| `unmarked-breaking-change` | the contract has a breaking change, but none of the commits that made it is marked breaking: an error from `arz check-commits` (exit 1), a warning from `arz facts` and `arz version` | mark the commit with `!` (`feat(api)!: …`) or a `BREAKING CHANGE:` footer, or make the change compatible |
| `tag-exists` | the next tag `arz version` would name already exists, off the main line, or `arz tag` met a deploy tag of the same second (exit 4) | tag releases on the main line, or decide this version by hand; for a deploy, tag again |
| `deploy-unconfirmed` | `arz tag` was given no `--confirmed-by` (exit 4) | run it from the step that knows the deploy succeeded, with the run's URL |

Warnings (`diverged-range`, `rollback-range`, `task-not-on-board`, `decision-not-on-board`,
`board-file-unreadable`, `first-release`, `deploy-tag-ignored`, and `unconventional-commit`,
`openapi-missing` and `unmarked-breaking-change` from `arz facts` and `arz version`) do not change the exit code.
