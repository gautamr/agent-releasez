# agent-releasez specification

This page states what arz does. ARZ-1 (research and plan) turned the draft into the contract that
tests are written from; the evidence behind each choice is in [research.md](research.md). Each
task that builds behaviour changes this page in the same pull request. Where this page and the
code disagree, the code and its tests are checked first, and one of the two is then fixed.

## Uses and the first version

arz serves teams that work in sprints on a Backlog.md board and release during the sprint. It
produces two notes:

- **A release note** for each release during a sprint: what changed since the previous release
  (§2.3).
- **A sprint note** at sprint close: what changed from just after the previous sprint's last
  release to this sprint's last release (§2.3). Consecutive ranges add up
  ([algebra.md](algebra.md)), so a sprint note holds exactly the changes of its release notes,
  none lost and none counted twice.

Each note is written per audience, and each component chooses its audiences (§3.1): for example
`engineering`, `stakeholders` (plain language for the people the team delivers to), `operations`
(what to do around a deploy) and `integrators` (the consumers of an API), where a mobile app
component leaves out `integrators`. The board may live in the code's repository or in a separate
hub repository (§4.1).

The first version (decision-2) is ARZ-2 (range and commits), ARZ-3 (the facts file), ARZ-4 (tasks
and decisions from the board), ARZ-6 (notes from templates and the citation check) and ARZ-9
(release and sprint ranges). The owner uses it on real sprints and compares its notes with plain
git-cliff output before the rest is built: ARZ-5 (contract changes with oasdiff), ARZ-7 (deploy
anchors), ARZ-8, ARZ-12 and ARZ-13 (writing modes), ARZ-10 (CI and release binaries) and ARZ-14
(the GitHub Action). Sections that belong to later tasks name them; they stay in this page so the
first version does not close a door they need.

## 1. Terms

- **Component**: a repository plus an optional path prefix. A single repository is a monorepo
  with one component and an empty prefix.
- **Environment**: a place a component runs, such as staging or production.
- **Anchor**: the commit an environment runs. Found from a deploy tag, an endpoint that reports
  the running commit, or the commit of an uploaded store or beta build (§3.3).
- **Range**: from-ref to to-ref, as git's `from..to`: the commits reachable from `to` and not
  from `from`.
- **Release**: a tag of a component that matches its `tags` glob, such as `api-v1.4.0` (§2.3).
- **Sprint**: a period of work on the board. In git, sprint `n` of a component ends at the tag
  `sprint/<component>/<n>` on the commit of its last release (§2.3).
- **Audience**: the readers a note is written for, such as `engineering` or `stakeholders`.
- **Delta kind**: one kind of change gathered for a range, through a plug-in (§4).
- **Facts file**: the JSON document the core produces for one range and component, with a
  documented, versioned schema (§4.2).
- **Note**: text for a reader, rendered from templates or written by a model or a person from the
  facts file alone.
- **Citation**: a reference in a note to a commit, task or decision in the facts (§6.1).
- **Delivery state**: committed, pushed or deployed (`Delivery` in `arz-core`).
- **Runner**: where arz runs: a person's terminal, or a GitHub Actions runner through the arz
  GitHub Action.

## 2. Inputs and ranges

### 2.1 Flags

- `--from-ref` and `--to-ref`: any git revision (a tag, a branch, a commit id, `HEAD~3`). Both
  are required for `arz facts` unless `--release`, `--sprint` (ARZ-9, §2.3), `--since-release`
  (ARZ-26, §2.3), `--deploy` or `--since-deploy` (ARZ-7, §3.3) supplies them. arz never guesses a ref from the environment or the clock, so a ref with
  `@{…}` (a reflog entry, a date, `@{upstream}`) is a usage error: it resolves differently on
  each machine.
- `--release <tag>`: a release note's range, from the previous release to this one (ARZ-9, §2.3).
- `--sprint <n>`: a sprint note's range, from the tag of sprint `n − 1` to the tag of sprint `n`
  (ARZ-9, §2.3).
- `--since-release`: the changes not released yet, at any time: from the latest release in the
  history of `--to-ref` (default `HEAD`) to it (ARZ-26, §2.3).
- `--deploy <environment>`: a deploy note's range, from the previous deploy tag of the component
  and environment to the newest; `--from-ref` replaces the previous one, for the first deploy
  (ARZ-7, §3.3).
- `--since-deploy <environment>`: what the next deploy would add: from the newest deploy tag to
  `--to-ref` (default `HEAD`) (ARZ-7, §3.3).
- `--build <number>` (with `--deploy`): the range ends at the deploy tag written at the upload of
  that store or beta build (ARZ-7, §3.3).
- `--first-release` (`arz version` only): the repository has never released, so a complete clone
  with no tags at all prints the initial version (ARZ-29, §2.4).
- `--component <name>`: a component from the configuration. It may be omitted only when the
  configuration has exactly one component; otherwise its absence is a usage error that lists the
  names.
- `--config <path>`: the configuration file (§3), relative to the repository root like every
  other path; default `.arz.toml`.
- `--board-checkout <dir>` and `--board-ref <ref>`: where a board kept in another repository is
  checked out (a relative path is taken from the working directory), and the commit to read it
  at, as any revision of that checkout (default its `HEAD`) (ARZ-4, §4.1). Either flag without a
  `board.repository` in the configuration is a usage error, `flag-invalid`.
- `--format text|json|github` and `--result <path>`: presentation only (§7.2).
- Dates are not an input in schema version 1. A range is always two commits; the facts record how
  each end was found (`source`, §4.2), so a later date fallback can be added and said plainly.

### 2.2 Resolving a range

Both refs are resolved to full commit ids first (`git rev-parse --verify <ref>^{commit}`). Then
the range has one of three shapes, recorded as `range.shape` in the facts:

| Shape | When | What arz does |
| --- | --- | --- |
| `linear` | `from` is an ancestor of `to` (or equal to it) | The commits of `from..to`. Equal refs give an empty, valid range. |
| `rollback` | `to` is a proper ancestor of `from`: an environment moved back | No commits; `range.dropped` counts the commits of `to..from` that the environment no longer runs. A `rollback-range` warning names both ends. Exit code 0. |
| `diverged` | neither is an ancestor of the other: a rebase, a force-push, or an anchor on another branch | The commits of `from..to` as git defines them, plus `range.merge_base` and `range.dropped` (the number of commits in `to..from`: commits the old anchor ran that the new end no longer contains). A `diverged-range` warning names both ends. Exit code 0. |
| — | a ref does not resolve | A usage error (exit 2), unless the clone is shallow or lacks tags, which is a problem with the surroundings (exit 3) that names the fix (§7 rule 6). |

`merge_base` is the smallest id that `git merge-base --all <from> <to>` prints, or `null` when the
histories share no commit.

A diverged range is never silently turned into a linear one: arz does not pick the merge base as
a new from-ref. The range law of [algebra.md](algebra.md) holds only for linear ranges, which is
why the shape is part of the facts. A renderer states a diverged range in the note's first
content line, citing the from-commit.

Shallow history is checked before any walk: when `git rev-parse --is-shallow-repository` prints
`true`, and a ref does not resolve or any commit reachable from either end is listed in the
shallow file (`git rev-parse --git-path shallow`), arz exits 3 with `shallow-history` and the fix
(`actions/checkout` with `fetch-depth: 0`, or `git fetch --unshallow --tags`). Both ends being
present is not enough, and neither is checking only the commits a walk returns: git hides a
shallow commit's parents, so a walk may pass a shallow from-commit as excluded while the to-ref
reaches its hidden history by another path, and report a longer range. A shallow clone whose
history reaches its boundary from the range's ends is therefore refused, even when this range
might have come out right; arz never reports a range computed across that boundary.

### 2.3 Releases and sprints

A release note covers one release of a component: from the previous release to this one.

```text
arz facts --component api --release api-v1.4.0
```

`to` is the release tag, and `from` the nearest earlier release:
`git describe --tags --first-parent --abbrev=0 --match <tags glob> <release>^`, the closest tag
matching the component's `tags` glob on the first-parent history before the release: the main
line, so a release tagged on a merged side branch (a hotfix) is never taken for it. describe
picks the tag that needs the fewest commits; when several tags match on
one commit, the newest tag object wins. Tag and commit times are inside the objects, so the
choice is the same on every machine; a date is never an input. Both ends are recorded with `source`
`release`. A component without a `tags` glob cannot use `--release`, and neither can a tag that
does not match the glob (`flag-invalid`, exit 2); a first release, which has no earlier one, is a
usage error that says to pass `--from-ref`, which then replaces the previous release and is
recorded with `source` `ref`. In a shallow clone with no earlier release in reach, arz exits 3 with
`shallow-history` instead, since the earlier release may lie beyond the boundary. `--release` and
`--sprint` cannot be combined with each other or with `--to-ref`.

A note can also be written at any time, between releases: `--since-release` runs from the
component's latest release to the to-ref (default `HEAD`). The latest release is
`git describe --tags --first-parent --abbrev=0 --match <tags glob> <to-commit>`: the same lookup
as `--release`, from the to-commit itself, so a release tag on the to-commit gives an empty
range.

```text
arz facts --component api --since-release                  # api-v1.4.0 .. HEAD
arz facts --component api --since-release --to-ref main
```

The from-end is recorded with `source` `release` and the tag's name, the to-end with `source`
`ref` and the flag value (`HEAD` when it is left out). arz keeps no state between runs: the last
release tag is where the previous note ended, so when the next release is tagged its release note
holds the same commits as the last unreleased note at that commit (the previous release of a tag
is by definition the latest release of its first parent), and every commit still lands in exactly
one release note, with the hotfix limit below. It needs the component's `tags` glob
(`flag-invalid` otherwise) and cannot be combined with `--from-ref`, `--release` or `--sprint`.
When no release is found, a shallow clone is `shallow-history` and a clone without tags
`tags-missing` (exit 3); otherwise it is a usage error that says to give both refs.

A sprint note covers one sprint. Sprint `n` of a component ends at the commit of its last
release in the sprint, which carries the annotated tag `sprint/<component>/<n>`:

```text
arz facts --component api --sprint 12        # sprint/api/11 .. sprint/api/12
```

Both ends are recorded with `source` `sprint`. Because git's `from..to` leaves out the commits of
`from`, a sprint starts just after the previous sprint's last release, and a commit made before
the close but released after it falls in the next sprint, once. A sprint with no release tags
the same commit as the sprint before and has an empty range. The first sprint needs a tag
`sprint/<component>/<n − 1>` on its starting commit, or `--from-ref` (sprint 0 always needs it).
A missing sprint tag is a missing ref (§2.2); in a complete clone with tags the message names the
tag to create. A release and a sprint that cover the same two commits write the same facts path,
so the later run's facts replace the earlier's, with their own refs and `source` (ARZ-25 asks the
owner whether the path should tell them apart).

The owner or the sprint-close workflow writes the sprint tag on the last release's commit
(`git tag -a sprint/api/12 api-v1.4.0^{commit}`); like deploy tags it is never moved or deleted
(§6 rule 5). The board's `sprint:N` labels are information only: they never decide which commits
a sprint holds.

During a sprint, the first release's previous release is the last release of the sprint before,
which carries that sprint's tag, so the release ranges of a sprint follow one another and their
union is the sprint range. For linear ranges the range law of [algebra.md](algebra.md) then
makes the sprint note's commits exactly those of its release notes (property test:
`crates/arz-io/tests/release_law.rs`). A release range is always linear, since the previous
release is found in the tag's own history. One limit: describe follows first parents, so a
release tagged on a side branch (a hotfix `v1.0.1` merged into `v1.1.0`) is not the previous
release of the merge, and the hotfix's commits appear in both release notes (ARZ-25).

### 2.4 The next version of a component

`arz version` prints the version that the next release of a component should have, so a pipeline
can tag the merge commit without a person choosing the number (ARZ-29). It prints the version
alone on standard output, and nothing else on it:

```text
arz version --component api                  # 1.4.1
arz version --component api --to-ref main
```

The range is exactly that of `--since-release` (§2.3): from the component's latest release to
the to-ref (default `HEAD`), with the same `tags` glob (`flag-invalid` without one). The facts
of the range are gathered in memory: arz writes no facts file, reads no board (a board in
another repository needs no `--board-checkout` here) and looks for git-cliff and, when a configured `openapi` file is at the to-end, oasdiff,
under either rule (ARZ-53). It never creates, moves or pushes a tag and runs no git command that
writes; the tag is the pipeline's to create (ARZ-7). The same refs and configuration print the
same output, on a terminal and on a runner.

**Reading a version.** The version of a tag is the tag without the literal prefix of the glob:
`api-v1.4.0` under `api-v*` is `1.4.0`. For `arz version` the glob must be that prefix and one
trailing `*`, with no other wildcard or escape in it (`config-invalid`, naming
`components.<name>.tags`), and the rest of the tag must be `MAJOR.MINOR.PATCH`: digits only, up
to nine, no leading zeros. A latest release tag that is not (a pre-release such as
`api-v1.5.0-rc.1`, say) is `config-invalid` (exit 2) and names the tag. The next tag is the
prefix and the next version, so `api-v1.4.1`; it appears as `tag` in the result and is never
created. When that tag already exists (a hotfix tagged off the main line, which arz does not
count from), arz prints nothing and refuses with `tag-exists` (exit 4): a workflow would fail to
create the tag, or move it, and tags are never moved.

**The rules.** Each component has a `version_rule` (§3.1). Under both, each change asks for a
bump (none, patch, minor or major), the bump of the whole range is the greatest, and the
changes that asked for it are the ones the result cites. A bump moves its part and resets the
lower ones; while the major is 0, a major bump moves the minor, so a breaking change never
takes 0.x to 1.0 by itself.

| Rule | Reads | major | minor | patch | none |
| --- | --- | --- | --- | --- | --- |
| `semver` (default) | the component's commits | a breaking commit (`!` or a `BREAKING CHANGE` footer) | a `feat` commit | any other commit | no commit |
| `contract` | the contract changes (§4.1) | a breaking change: oasdiff's `ERR` or `WARN`, or `spec-removed` | – | a compatible change: oasdiff's `INFO`, or `spec-added` | no contract change, whatever the commits say, and no `OpenAPI` file at either end |

Under `semver`, a component that lists `openapi` files has its contract read too (oasdiff must
then be there at the pin), only to compare it with the commits: the version comes from the
commits alone, and `openapi-missing` and `unmarked-breaking-change` (§4.1) are warnings, as
under `contract` (ARZ-53). The contract is read before the bump is decided, so its failures stop
the run with no version and come before `no-release`, as they stop `arz facts`: a missing
oasdiff or one at another version (exit 3), a spec that does not load (`tool-failed`, exit 3),
and a configured path that is not a file (exit 2). The pull-request gate keeps a spec that does
not load off the main line. oasdiff is needed only when a configured file is at the to-end.

**Nothing to release.** When the bump is none, nothing is printed in text format (standard
output is empty; `json` and `github` print the result without `version`) and the exit code is 1,
the `rejected` outcome of §7.1, with the problem `no-release`. Any error wins over it (the
order 5, 2, 3, 4, 1, 0), and there is no code of its own: a workflow tells "nothing to release"
(1) from a failure (2 and above).

**No release found.** When no release tag is found in the history of the to-ref, the clone decides, as it does
for `--since-release`: a shallow clone is `shallow-history` and a clone with no tags at all is
`tags-missing` (exit 3), since either may hide a release and arz would tag the first release
twice. `--first-release` says that the repository has never released: in a complete clone with
no tags at all, arz then prints the component's `initial_version` (default `0.1.0`) with no
warning. A shallow clone stays `shallow-history` even with the flag, since its releases may lie
beyond the boundary and a shallow checkout must never print the initial version again. The flag
changes nothing where a release is found. A complete clone that has tags, none matching the glob, prints the initial
version with the warning `first-release`. When tags match the glob but none is on the
first-parent history of the to-ref (a release tagged on a side branch, or on a commit a
rebase-merge rewrote), the component has released, so arz stops with `ref-not-found` (exit 2)
naming them, with or without `--first-release`. A grafts file is refused (`grafts-present`)
before any release is looked for, since it could hide one. The tags glob must be a literal
prefix of ASCII letters, digits, `-`, `_`, `.` and `/` (not starting with `-`, `.` or `/`, with
no `..`, `//` or `/.`) and one star, so the next tag is always a valid tag name. A first release has no range, so it reads no commits
and cites no change.

`--result` and `--format json` carry a `version` object in the result (§7.2); `--format github`
prints it as one notice. The version is printed in `text` mode only when a release was found.

## 3. Configuration

### 3.1 The file

One thin TOML file per repository, `.arz.toml` at the repository root (the directory
`git rev-parse --show-toplevel` prints), or the path given by `--config`. arz never searches
parent directories or the home directory, so the same checkout gives the same configuration on a
terminal and on a runner. It is read from the working tree; the facts record its path and git
blob id.

Without a file, arz runs with one component named `default`, an empty path prefix, no tag
pattern, no environments, no board, no hints and one audience, `engineering`. Unknown keys are a
usage error naming the key, so a typo never passes silently.

```toml
version = 1                                  # the configuration format; required in a file

output = "release-notes"                     # folder for facts and notes, relative to the root; the default
audiences = ["engineering", "stakeholders", "operations", "integrators"]  # every audience; default ["engineering"]
board = { path = "backlog" }                 # a Backlog.md board in this repository; optional
# board = { repository = "hub", path = "backlog" }   # or in another repository (§4.1)
cliff = "cliff.toml"                         # a git-cliff configuration in this repository; optional
pushed = "refs/remotes/origin/main"          # the ref whose commits count as pushed; optional
model = "claude-sonnet-5-5"                  # the model of `arz write --engine api`; optional

[instructions]                               # extra writer instructions per configured audience; optional (§6.3)
integrators = "Write for app developers: say what their app must change."

[components.api]
path = "services/api"                        # path prefix; "" (the default) is the whole repository
tags = "api-v*"                              # glob for this component's release tags; optional
audiences = ["engineering", "stakeholders", "operations", "integrators"]  # optional; default every audience
openapi = ["services/api/openapi.yaml", "services/api/admin.json"]  # contracts oasdiff compares at the two refs; one path or a list; optional
migrations = ["services/api/migrations/**"]  # a file added under these is a migration; optional
version_rule = "contract"                    # what decides `arz version`: "semver" (the default) or "contract"; optional
initial_version = "0.1.0"                    # the version of a first release; the default 0.1.0; optional

[components.api.environments.production]
anchor = "deploy-tag"                        # the default; see §3.3

[components.api.environments.staging]
anchor = "endpoint"
url = "https://staging.example.test/version" # returns JSON with the running commit
field = "commit"                             # the JSON field that holds the full commit id

[[components.api.hints]]
name = "config-keys"
paths = ["services/api/config/*.toml"]
action = "Add the new configuration keys before deploying."
audiences = ["operations"]                   # optional; default every audience

[components.mobile]
path = "apps/mobile"
tags = "mobile-v*"
audiences = ["engineering", "stakeholders"]  # no API consumers for an app

[components.mobile.environments.beta]
anchor = "build"                             # a deploy tag written at upload, with the build number
```

Rules for values:

- Component, environment, audience, hint and board repository names match `[a-z0-9][a-z0-9-]*`,
  because they appear in tag names and file paths.
- A component's `audiences` must be listed in the top-level `audiences`; a hint's `audiences` must
  be among its component's.
- `board.path` is the board folder inside its repository. Without `board.repository` that is this
  repository. With it, the board is in another repository, named only by a label the facts
  record; where that repository is checked out is a run-time input (`--board-checkout`, §4.1),
  because a path outside this repository has no place in the configuration.
- Every path is relative to the repository root and uses `/`. A path that is absolute, leaves
  the root (`..`), or holds a control or format character is a usage error, and a file the
  configuration names (or the configuration itself) must not be a symbolic link.
- Globs follow gitignore-style matching on repository-relative paths: `*` stops at `/`, `**`
  crosses directories, and a glob that matches a folder matches everything inside it. Unlike
  gitignore, every glob is anchored at the root: one without `/` does not float to other
  folders. They are matched by arz-core, never by a shell, in time polynomial in the lengths of
  the glob and the path, and a file name is matched and written as cleaned text (§4.2).
- `cliff` names a git-cliff configuration whose commit parsers and preprocessors classify
  commits (`[git]`); its templates and its `output` setting are never used (arz passes
  `--output -`, so the context goes to standard output and nothing is written to the working
  tree). arz always passes git-cliff a configuration with `--config`: this file, or, without one, a default embedded in arz with every filter off.
  git-cliff never searches for a configuration of its own (its environment variables, the working
  directory, the user's configuration folder), because arz runs it with a cleared environment
  (§6 rule 9). git-cliff only classifies: the set of commits comes from git (§4.1), so a parser
  that skips, filters, splits or limits commits cannot drop one from the facts.
- `pushed` names the one ref whose commits are `pushed` (§4.2), such as
  `refs/remotes/origin/main`; an empty value, `@{…}` or a control or format character is a usage
  error. Its resolved commit is recorded in the facts. Without it, no commit is `pushed`: arz never infers it from whatever remote refs a
  clone happens to have. A configured `pushed` ref that does not resolve, the usual case after a
  default `actions/checkout`, exits 3 with the fetch to run, and its walk is part of the shallow
  check (§2.2); it is never treated as unset.
- Until the task that builds a kind lands, configuring it is a usage error (`config-unsupported`,
  exit 2) that names the key, so the facts never mark a configured kind as produced with no
  items, or as unavailable for a reason that is not true. No key is refused this way today:
  `openapi`, `migrations` and `hints` are built (ARZ-5).
- `openapi` names one file, or a list of at least one (a list of one is the same as the string).
  Each file's spec name is its file stem (`admin` for `services/api/admin.json`); a file named
  twice, two files with the same stem in one component, or an empty list is `config-invalid`
  (exit 2), so every spec name is unambiguous. When the range's to-commit or from-commit holds a
  folder, a symbolic link or a submodule at a configured path, the configuration is invalid
  (`config-invalid`, exit 2), found before any tool is looked for.
- `version_rule` is `semver` (Conventional Commits decide, the default) or `contract` (the contract
  changes decide), as §2.4 describes; any other value is `config-invalid`, as is `contract`
  for a component with no `openapi`, which would have nothing to read. `initial_version` is a
  plain `MAJOR.MINOR.PATCH` (digits, no leading zeros, no suffix), the version of a first release
  (§2.4); it is validated whether or not `arz version` runs. `arz version` also needs the
  component's `tags` glob to be a literal prefix and one `*` (§2.4).
- `output` is created if missing. Facts go to
  `<output>/<component>/<from12>..<to12>/facts.json` and notes to `<audience>.md` beside it, where
  `<from12>` and `<to12>` are the first twelve hex digits of the resolved commits. Ref names are
  never used in paths, since they may contain `/`.

### 3.2 Path hints

A hint marks the commits of the range that touch its `paths` as action required and attaches its
`action` text for its audiences. Hints are matched by the core on the paths each commit changes,
with no model; a commit belongs to the hint when one of the files it changes against its first
parent matches one of the hint's globs, and only the component's commits are matched. Two hints
are implicit for every component, with no configuration beyond `openapi` and `migrations`: a
breaking contract change and an added migration are always action required. Their names,
`contract` and `migrations`, are reserved, and two hints of a component never share a name
(`config-invalid`). Their action text is fixed by arz: "Update the API clients for the breaking
contract changes before this release reaches them." (paths: the `openapi` files whose spec has a
breaking change; commits: those of the breaking changes) and "Apply the added migrations when this release is deployed." (paths and
commits: those of the migrations). Both speak to every audience of the component. Hint text comes
from the configuration, which the owner controls, and is cleaned like repository text (§4.2);
commit text never becomes an action. A hint no commit touches gives no item.

### 3.3 Anchor sources

Each environment of a component names one anchor source. An anchor resolves a ref to a commit;
it never resolves to a date.

| `anchor` | The environment runs | Confirms a deploy | Effects |
| --- | --- | --- | --- |
| `deploy-tag` (default) | the commit of the newest tag `deploy/<component>/<environment>/<timestamp>` | yes: `arz tag` writes the tag only after the confirmation (§6 rule 5) | git only |
| `endpoint` | the commit in `field` of the JSON that `url` returns | no: it shows what runs, not who confirmed it | one HTTPS GET through arz-io |
| `build` | the commit of the deploy tag whose annotation carries the given store or beta build number | yes, as `deploy-tag` | git only |

The `<timestamp>` of a deploy tag is the UTC time of the confirmation as `YYYYMMDDTHHMMSSZ`
(`20261204T101500Z`): fixed width and free of `:`, which git forbids in ref names. Because tags
are never moved or deleted, this format is permanent. The newest tag of a component and
environment is the one whose name is greatest in byte order, which for a fixed-width timestamp is
also the latest.

A store or beta build is mapped to a commit when it is uploaded, not afterwards: the upload job
runs `arz tag` with the build number, and the tag annotation records it. arz never queries an app
store and needs no store credential. An endpoint's answer is untrusted: it must be a full commit
id present in the clone, or arz exits 3 naming the URL and the value. Reading an endpoint is not
built yet (ARZ-37): `--deploy` on an endpoint environment is `config-unsupported` (exit 2).

Ranges (ARZ-7). `arz facts --deploy <environment>` runs from the previous deploy tag of the
component and environment to the newest, both with `source` `deploy-tag`, and sets
`range.environment`; every commit of such a range is `deployed`. With `--build <number>` the
to-end is the newest deploy tag whose annotation carries that build (`source` `build`), and the
from-end the deploy tag before it. `--since-deploy <environment>` runs from the newest deploy tag
to `--to-ref` (default `HEAD`): what the next deploy would add, with `range.environment` null and
no commit deployed. Consecutive deploys therefore form a chain of ranges whose ends meet. Tags come from the repository, so only a tag `arz tag`
would have written counts: annotated, named `deploy/<component>/<environment>/<timestamp>` with
a timestamp that exists, its tag object made for that very name and pointing at a commit, and its
message the subject below with exactly one `Confirmed-by` line and at most one readable `Build`
line. Any other tag under the prefix is left out with the warning `deploy-tag-ignored`. arz cannot
tell who pushed a tag: a tag ruleset on `refs/tags/deploy/**` that blocks updates and deletions
and lets only the deploy workflow create tags is what keeps deploy tags trustworthy, and the
example workflow says so. No deploy tag is `ref-not-found` (exit 2), or `tags-missing` (exit
3) in a clone with no tags.

`arz tag --component <c> --environment <e> --commit <ref> --confirmed-by <text> [--build <n>]
[--push [--remote <name>]]` writes the deploy tag. `--confirmed-by` is one line of printable text,
at most 512 characters, naming who or what confirmed the deploy; in a workflow it is the run's
URL. Without it, or with only spaces, arz creates no tag: `deploy-unconfirmed` (exit 4). A line
break or control character in it is `flag-invalid` (exit 2), so it cannot add a trailer of its
own. The timestamp is the UTC time arz reads from the clock when it tags; a tag of that name that
exists is `tag-exists` (exit 4), and arz never moves, replaces or deletes a tag. `--build` is
required for a `build` environment and refused for a `deploy-tag` one; an `endpoint` environment
is never tagged. The annotation is

```text
Deploy of <component> to <environment>

Confirmed-by: <text>
Build: <number>
```

with the `Build` line only for an upload. git writes the tag with the tagger of the repository's
own configuration, since arz runs git with no global or system configuration (rule 9). `arz tag`
only creates the tag; `--push` pushes that one tag to the remote (default `origin`), never
forced. `--remote` takes the name of a configured remote, checked before the tag is created; a URL
or an unknown name is `flag-invalid` (exit 2), and a URL is never echoed. The push, like every git
call, uses only the repository's own configuration, so its credential is the one a checkout or
the workflow wrote there, and it never prompts: git runs with `GIT_TERMINAL_PROMPT=0` and SSH in
batch mode. A push that fails is `tool-failed` (exit 3), leaves the tag local, names the
`contents: write` permission the job needs, and the result still names the tag. [docs/examples/deploy.yml](examples/deploy.yml) is a
deploy workflow that tags in a job that starts only after the deploy job succeeded, with
`contents: write` on that job alone.

## 4. Delta kinds and the facts file

### 4.1 Delta kinds

| Kind | Source | Notes |
| --- | --- | --- |
| Commits | the set from git (`git rev-list` over the range with no path, then each commit kept or not by the component rule of §4.2, since a path given to `rev-list` simplifies history and can hide commits on side branches); the Conventional Commit fields parsed by arz from the message; the group from git-cliff, joined by commit id | git-cliff's context carries no commit type, so arz parses type, scope, `!` and the `BREAKING CHANGE` footer itself (Conventional Commits 1.0.0); a commit git-cliff skips keeps `group` null |
| Tasks | task ids in the commit messages of the component's commits, then the board (below) | title, status and the task's Final Summary section, whenever it has one (a handover writes it before Done) |
| Decisions | decision files added between the base and the to-commit whose ids the board did not hold at the base, so a renamed decision file is not a new decision; for a board in another repository, the decisions the component's commit messages name (below) | |
| Migrations | files added between the base and the to-commit under a configured migrations folder | |
| Contract | oasdiff between the OpenAPI files at the two refs | each change marked breaking or compatible (`Impact`) |
| Consumers | path hints and contract changes (§3.2) | what a consumer must do |

The OpenAPI files and a board in this repository are read from the commits of the range
(`git show <commit>:<path>`, the board at the to-commit), never from the working tree, so the
facts depend only on the refs and the configuration.

A board in another repository, such as a hub that serves several code repositories, is read from
a checkout of that repository given with `--board-checkout <dir>`, at `--board-ref` (default its
`HEAD`), again through git and never from its working tree. On a terminal the checkout is usually
a sibling clone; on a runner the workflow checks it out as a second step (ARZ-14). The facts
record the board's repository label, path and resolved commit (`board`, §4.2), so the same commit
gives the same tasks everywhere. A configured board in another repository without
`--board-checkout` exits 3 with `board-missing` and the flag to pass, and so does a checkout that
is not a directory, is not the top of a git clone (so a folder inside the code's own repository is
never taken for the hub), a `--board-ref` that does not resolve in it, or a board folder without
`config.yml` at that commit. The hub's task ids are matched in this repository's commit messages;
when several repositories share the hub, each writes its own facts for a release or sprint (§10
for one note across them). A hub shares no history with the range, so "added between the base and
the to-commit" has no meaning there: a hub board's decisions are those whose ids
(`decision-<n>`, in any case, on word boundaries) the messages of the component's commits in the
range name, each
with `commit` null; a named decision the hub does not hold is reported (`decision-not-on-board`,
a warning) and left out.

A board is Backlog.md's folder: `config.yml`, task files under `tasks/` and `completed/`, and
decision files under `decisions/`, each a Markdown file with YAML front matter. arz reads only
the front matter's top-level `id`, `title` and `status` (plain, quoted and folded or literal block
scalars) and a task's Final Summary section (between Backlog.md's `SECTION:FINAL_SUMMARY` markers,
or under a `## Final Summary` heading up to the next heading). A file it cannot read (no front
matter, a missing field, an id that is not one of the board's, an id an earlier file already has
in byte order of their paths) is reported (`board-file-unreadable`, a warning) and left out. Tasks
under Backlog.md's `archive/` and `drafts/` are not read, so an id found only there is
`task-not-on-board`. A board in this repository without `config.yml` at the to-commit is a usage
error (`config-invalid`), found before git-cliff is looked for. Board paths reach git as literal
pathspecs (`GIT_LITERAL_PATHSPECS=1`), so `*`, `?`, `[` or a leading `:` in a path match only
themselves.

"Added" means present at the to-commit and absent at the base (`git diff --no-renames
--diff-filter=A <base> <to>`, so a file renamed into a migrations folder counts as added), where the base is the from-commit of a linear range and the merge base of a
diverged one (the empty tree when there is none); a rollback adds nothing. Each added file names
the first commit of the range, in the order of §4.2, that added it, or `null` in a diverged range
where no commit of the range did (it arrived through another merge base).

Task ids are found in commit messages with the board's own prefix, read from the board's
configuration at the commit it is read at (`task_prefix` in `backlog/config.yml` for Backlog.md,
`task` when it sets none, ASCII letters and digits only), matched case-insensitively as
`<prefix>-<number>`, or `<prefix>-<number>.<number>…` for a subtask, on word boundaries (a letter,
digit or `_` on either side is no boundary; a `.` not followed by a digit ends the id). A number
is read without leading zeros, so `arz-007` is `ARZ-7`. An id the board holds is written as the
board writes it; one it does not hold is written with the prefix of the board's first task id,
or the configured prefix in capitals on a board without tasks, and is reported
(`task-not-on-board`, a warning). Without a board no message is searched, and the tasks and
decisions kinds are `not-configured`.

Every kind appears in every facts file with a `status`:

- `produced`: the items, possibly none.
- `unavailable`, with a `reason`, when the repository content does not allow it: `not-configured`
  (no `openapi`, `migrations` or `board`), `no-openapi-file` (no configured `openapi` file is at
  either ref).

A kind is never omitted. A missing tool or a tool at another version than the pin is not an
`unavailable` kind but a problem with the surroundings (exit 3, §7 rule 8): otherwise a terminal
with oasdiff and a runner without it would write different facts for the same refs.

Each configured `openapi` file is handled on its own, in the order written, and its items name
its spec (`spec`, the file stem):

- A file at both ends is compared with oasdiff, which must then be there at the pin.
- A file at one end only gives one item: `spec-added` (`compatible`, `info`)
  when only the to-commit has it, which oasdiff still loads there so a spec that does not load
  fails the run as a changed one does (ARZ-52), `spec-removed` (`breaking`, `error`, as its consumers lose the
  whole API) when only the from-commit has it. Its `operation` is null, its `text` names the
  file, and it cites the commits of the range that changed the file.
- A file at neither end gives no item and an `openapi-missing` warning naming it, since a
  committed contract is the source of truth: an older range may predate a spec listed later, so
  it is said, not refused (ARZ-52). When no configured file is at either end, the kind is
  `no-openapi-file`, and oasdiff is not looked for.
- A `breaking` item none of whose commits is marked breaking (`!` or a `BREAKING CHANGE`
  footer) gives an `unmarked-breaking-change` warning naming the item and its commits, so the
  messages and the contract are seen to disagree (ARZ-52). The commits are those the item
  cites, whatever the component's path. Commits are cited per file, so one marked commit
  covers every breaking change to that file in the range; an item that cites no commit is
  unmarked only when no commit of the range is marked. The facts are still written.
- Committed OpenAPI files are the only source of contract changes: arz compares them itself and
  reads no list of changes that another tool computed, so a contract generated at build time is
  committed to be read. The removed key `contract_changes` is `config-invalid` and says so
  (ARZ-50).

oasdiff is looked for only when a file is at the to-end, so both places write the same facts.
For each such file arz runs `oasdiff changelog --format json
--allow-external-refs=false --stability-level beta --config <empty file> <from-commit>:<path>
<to-commit>:<path>` in the repository root, never with `--fetch`, `--fail-on` or `--open`:

- Full commit ids, so oasdiff reads both ends from git and a contract split over several files
  resolves its relative `$ref`s at the same commit.
- External `$ref`s are refused, so an untrusted contract cannot make oasdiff fetch a URL; such a
  contract fails to load.
- The empty configuration file keeps oasdiff from reading a `.oasdiff.*` file from the repository
  being read, which could turn on fetching or uploading or change the output.
- The stability threshold is oasdiff's default, `beta`, passed explicitly so a later oasdiff with
  another default cannot change the facts: endpoints marked `x-stability-level: draft` or
  `alpha` are left out of the changelog, as unstable endpoints carry no promise to consumers.
  The facts do not list what was left out.
- A contract that oasdiff cannot load (it exits 102, and its message names the base or the
  revision spec) is a `tool-failed` problem naming the file and the end it failed at; one that
  fails otherwise (123 for a refused external `$ref`) names the
  file and both ends. Every other file is still compared, so each failure is reported, and then
  the run exits 3 and writes no facts: facts that left one spec out would understate the
  breaking changes.
- A contract change cites the commits of the range that changed a file oasdiff found the change
  in (`baseSource` and `revisionSource`, so a change in a referenced schema file cites the
  commits that changed that file), or the `openapi` file when oasdiff names none. Commits are
  attributed per file, not per change: every commit that changed the file is cited, including one
  whose own edit was compatible, and so is it on the implicit `contract` hint.

For migrations, git lists the files added under the folder before each glob's first wildcard (the
root when the glob starts with one), and arz-core matches them against the globs.

### 4.2 The facts file, schema version 1

The file is UTF-8 JSON without a byte order mark, indented by two spaces, with `\n` line endings
and a final newline. Object keys appear in the order this section lists them. `arz schema` prints
the JSON Schema (draft 2020-12) of the current version, derived from the types that write and
read the file, so the two cannot drift (snapshot: `fixtures/expected/schema-v1.json`); `arz facts` writes and `arz render`,
`arz check` and `arz write` read only that version.

```json
{
  "schema_version": 1,
  "component": { "name": "api", "path": "services/api" },
  "range": {
    "from": { "ref": "v1.2.0", "commit": "<object id>", "source": "ref" },
    "to":   { "ref": "v1.3.0", "commit": "<object id>", "source": "ref" },
    "shape": "linear",
    "merge_base": null,
    "dropped": 0,
    "environment": null,
    "pushed": { "ref": "refs/remotes/origin/main", "commit": "<object id>" }
  },
  "config": { "path": ".arz.toml", "blob": "<object id>" },
  "cliff": { "path": null, "blob": "<object id>" },
  "board": { "repository": null, "path": "backlog", "commit": "<object id>", "committed_at": "2026-12-04T10:15:00Z" },
  "tools": { "git-cliff": "2.14.2", "oasdiff": "1.38.0" },
  "kinds": {
    "commits":    { "status": "produced", "items": [] },
    "tasks":      { "status": "produced", "items": [] },
    "decisions":  { "status": "produced", "items": [] },
    "migrations": { "status": "produced", "items": [] },
    "contract":   { "status": "unavailable", "reason": "no-openapi-file", "items": [] },
    "consumers":  { "status": "produced", "items": [] }
  }
}
```

Fields:

| Field | Type | Meaning |
| --- | --- | --- |
| `schema_version` | integer | `1` |
| `component.name`, `component.path` | string | from the configuration; `path` is `""` for the whole repository |
| `range.from`, `range.to` | object | `commit` resolved; `source` one of `ref`, `release`, `sprint`, `deploy-tag`, `endpoint`, `build`; `ref` the flag value for `ref`, the tag name for `release`, `sprint`, `deploy-tag` and `build`, the URL for `endpoint` |
| `range.shape` | string | `linear`, `rollback` or `diverged` (§2.2) |
| `range.merge_base` | string or null | set only when `diverged` and the histories share a commit |
| `range.dropped` | integer | commits in `to..from`; `0` when `linear` |
| `range.environment` | string or null | the environment whose anchor gave `to`, if any |
| `range.pushed` | object or null | the configured `pushed` ref and its resolved commit; `null` when none is configured |
| `config`, `cliff` | object or null | the path and git blob id of `.arz.toml` and of the git-cliff configuration. `config` is `null` when no file was read; `cliff` is always set, with `path` null and the blob id of arz's embedded default when no file is named, so the facts show which classification ran |
| `board` | object or null | the board read: `repository` (the configured label, or null for this repository), `path`, the `commit` it was read at and that commit's `committed_at` (UTC, as for commits), which orders board text when facts merge ([algebra.md](algebra.md)); `null` without a board |
| `tools` | object | the pinned versions of the tools that ran; a tool that did not run is absent |
| `kinds.<kind>` | object | `status`, `reason` (only when `unavailable`), `items` |

Items, by kind:

| Kind | Item fields |
| --- | --- |
| commits | `id`, `committed_at` (committer time), `type` (Conventional Commit type, lowercase, or null), `scope` (string or null), `breaking` (bool), `summary` (the description of a Conventional Commit, otherwise the subject line), `body` (the message after the subject line, cleaned like the summary with its newlines kept: each line loses its trailing whitespace; identity trailers such as `Signed-off-by` or `Co-authored-by` (any case), which carry e-mail addresses, and `(cherry picked from commit …)` lines are removed wherever they stand; a last paragraph of trailers (`Token: value` whose token has a `-` or is `Refs`, `Closes`, `Fixes`, `Resolves`, `See` or `Issue` and their singulars, `Token #value`, indented continuations) or one opened by a breaking-change footer is left out; paragraphs are joined by one blank line; null when nothing is left, and null when a facts file written before this field omits it. The body is not shortened, so a long message makes long facts; ARZ-44), `breaking_note` (string or null), `group` (the git-cliff group, or null), `tasks` (task ids found in the message), `delivery` (`committed`, `pushed` or `deployed`) |
| tasks | `id`, `title`, `status`, `final_summary` (the task's Final Summary section, or null when it has none), `commits` (the ids of the range's commits of the component whose messages name it), `on_board` (bool; `false` for an id found in a message but not on the board, whose title, status and final summary are then null) |
| decisions | `id`, `title`, `status`, `commit` (the commit that added it, or null, §4.1) |
| migrations | `path`, `commit` (or null, §4.1) |
| contract | `id` (the oasdiff rule id, or `spec-added` or `spec-removed`, §4.1), `impact` (`breaking` for oasdiff's `ERR` and `WARN`, `compatible` for `INFO`), `level` (`error`, `warning` or `info`, as oasdiff reports it), `operation` (for example `GET /v1/items`, or null), `text`, `commits` (commits in the range that changed a file the change was found in, §4.1), `spec` (the file stem of the `openapi` file it came from; absent in facts written before ARZ-28) |
| consumers | `hint` (name; `contract` and `migrations` for the implicit hints), `action`, `audiences`, `paths`, `commits` |

Determinism rules:

- Every time comes from git, is written in UTC as RFC 3339 with seconds and `Z`
  (`2026-12-04T10:15:00Z`), and is never read from the clock.
- Every path is repository-relative with `/`; no absolute path appears.
- Every object id is written in full, lowercase: 40 hex digits, or 64 in a SHA-256 repository.
- Order: commits by `committed_at`, then `id`; tasks and decisions by id, comparing the number
  after the prefix numerically, a subtask's part by part (`ARZ-2` before `ARZ-2.1` before
  `ARZ-10`); migrations, consumers by `hint` and consumers' `paths` by
  byte order; contract changes by `operation` (null first), then `id`, then `text`, then `spec`, then `level` and
  `commits`; every id list by byte
  order. A canonical order, not git's traversal order, is what lets fact sets merge (§8).
- Commits belong to a component by the files they change under its path prefix, as
  release-please and the semantic-release monorepo plugins attribute them: a commit belongs when
  its diff against its first parent (the empty tree for a root commit) changes a file under the
  prefix, and a commit that changes two components appears in the facts of each. The
  whole-repository component takes every commit of the range. A commit whose message is not a
  Conventional Commit, a merge commit, and a commit git-cliff skips are all kept, with `type` null
  where the message is not a Conventional Commit, `group` null where git-cliff gave none, and the
  subject as `summary`; a template may leave them out of a note, the facts never do.
- Text from the repository (commit messages, board files, oasdiff output) is untrusted. Before it
  enters the facts, invalid UTF-8 is replaced with U+FFFD, and so is every control character
  other than `\n` (Unicode category Cc, including tab and `\r`) and every format character
  (category Cf, including bidirectional overrides and zero-width characters). The JSON encoder
  then escapes only `"`, `\` and `\n`, so the bytes are fixed and no value can carry a terminal
  or workflow command. Author names and emails are not recorded.
- Delivery: `deployed` for the commits of a range whose `to` a confirming anchor (`deploy-tag` or
  `build`) resolved, since the environment runs `to`; otherwise `pushed` for commits reachable from
  `range.pushed.commit`, and `committed` for the rest. Every input to delivery is recorded in
  `range`, so it never depends on which remote refs a clone has fetched.

Versioning rule: within one `schema_version` the only allowed change is a new optional field,
and readers ignore fields they do not know. Removing or renaming a field, changing its type,
meaning or order, or adding a value to a closed set (`status`, `reason`, `source`, `shape`,
`delivery`, `impact`) raises `schema_version` by one, and arz then reads the new version only. A
facts file of another version is a usage error (exit 2) that names both versions. The schema
version is independent of arz's own version.

## 5. Commands

In build order. ARZ-2 builds the first, `arz facts` with `--from-ref` and `--to-ref`.

| Command | Does | Model | Task | First version |
| --- | --- | --- | --- | --- |
| `arz facts` | resolve the range and write the facts file | none | ARZ-2, ARZ-3; tasks ARZ-4; `--release`, `--sprint` ARZ-9; `--deploy`, `--since-deploy`, `--build` ARZ-7 | yes |
| `arz schema` | print the facts file's JSON schema | none | ARZ-3 | yes |
| `arz render` | write a plain note per audience from templates | none | ARZ-6 | yes |
| `arz check` | reject a note with any line that cites nothing in the facts | none | ARZ-6 | yes |
| `arz check-commits` | reject a commit of a range, or a message such as a pull request title, that is not a Conventional Commit | none | ARZ-51 | after the check-in |
| `arz version` | print the next release version of a component, from its contract changes or commits since its latest release tag | none | ARZ-29 | after the check-in |
| `arz prompt --audience <a>` | print the writer prompt every writing mode follows | none | ARZ-8 | after the check-in |
| `arz tag` | create a deploy tag once the deploy is confirmed | none | ARZ-7 | after the check-in |
| `arz write --engine claude-cli` | mode 2: pipe the facts to headless `claude -p` | the agent's login | ARZ-12 | after the check-in |
| `arz write --engine api` | mode 3: call the Anthropic Messages API | `ANTHROPIC_API_KEY` | ARZ-13 | after the check-in |

`arz check-commits --from-ref <base> [--to-ref <head>] [--message <text>]…` (ARZ-51) checks
every commit of `base..head` (default `HEAD`) and every message given: each must have a
Conventional Commits 1.0.0 header, `type(scope)!: description`, or the `Revert "…"` or
`Reapply "…"` subject `git revert` writes, with text in the quotes and, for a commit, git's
`This reverts commit <id>.` line. A merge commit (more than one parent, counted from the parent
lines right after the tree line) passes with a Conventional header or the subject git or the
hosting service writes: `Merge branch '`, `Merge branches '`, `Merge remote-tracking branch '`,
`Merge tag '`, `Merge commit '` or `Merge pull request #`. Each one that fails is an error,
`unconventional-commit`, naming the commit (twelve hex digits) and its subject, cleaned, cut to
100 characters and quoted (exit 1); the first 20 are named and one more problem counts the rest.
A rollback or diverged range is a warning, as for `arz facts`. When the configuration names
`openapi` files, each component's contract is checked too, as errors since a pull request can
still be fixed (ARZ-52). The files and components the configuration at the from-commit names
are checked as well, so a pull request cannot take a spec out of the check by editing the
configuration. A file at neither end is `openapi-missing`: an error (exit 2) when no commit
reachable from the to-commit ever had it, else a warning, since the entry stays until the
release that removes the file is out. A file at the to-end that does not load is `tool-failed`
(exit 3, oasdiff needed); a missing oasdiff joins the other problems. A breaking item whose
commits carry no breaking marker is `unmarked-breaking-change` (exit 1), unless a `--message`
is marked breaking, which marks the squash commit; and when the range holds a breaking item or
a commit marked breaking, each `--message` must be marked breaking too, as a squash merge
commits with it alone (`unmarked-breaking-change`). Without
`openapi` files it needs no configuration and runs no tool but git. It reads no board, writes
nothing, and takes a range or `--message` or both (neither is a usage error). It is
the gate a pull request passes before it merges: `--from-ref` is the base, and `--message` the
title a squash merge commits with. A commit already on the main line is never reworded, so
`arz facts` and `arz version` only warn about it: each commit of the component whose message is
not proper by the same rule is an `unconventional-commit` warning (the first 20, then a count)
that says the `semver` rule counts it as a patch (§2.4), and the facts are still written;
`arz version` keeps these warnings when it finds nothing to release.

In the first version a coding agent can already write a `stakeholders` note from the facts and
pass it through `arz check`; `arz prompt` (§6.3) gives every writer the same instructions.

Mode 1 needs no command: a skill in the personal agent layer drives `facts`, `prompt` and
`check` from a coding agent. The default model of `arz write --engine api` is
`claude-sonnet-5-5`, changed with `--model` or `model` in the configuration; the facts and the
check, not the model, decide what a note may say.

Mode 3 (ARZ-13). `arz write --engine api --facts <path> [--audience <a>]… [--model <id>]
[--config <path>]` writes a note for each audience given, by default every audience of the facts'
component; an audience the component does not list is `audience-unknown` (exit 2). The model is
`--model`, then `model` in the configuration, then `claude-sonnet-5-5`; an id that is not at most
100 letters, digits, `.`, `-`, `_` and `:` is `flag-invalid` or `config-invalid`. The key comes
from `ANTHROPIC_API_KEY` alone, never a flag or the configuration. When it is unset, empty or
holds anything but letters, digits, `-` and `_`, arz sends nothing, writes nothing and exits 3
with `credential-missing`, so a job can skip the step or run `arz render` instead. Each request
goes to `https://api.anthropic.com/v1/messages` (Messages API version `2023-06-01`, at most 8192
output tokens), with the audience's writer prompt (§6.3) as the system prompt and the facts file
as written, inside a `<facts>` block, as the one user turn. A draft that fails `arz check` goes
back once, with the lines the check rejected; a draft that passes is written beside the facts
file as `<audience>.model.md`, so a rendered `<audience>.md` is never overwritten. When the
revised draft fails too, nothing is written for that audience and each rejected line is a problem
at that path and line (exit 1). A code fence around a whole draft is removed first. A status of
429, 500, 502, 503, 504 or 529 is retried twice, after 2 and 8 seconds, by arz (curl's own retry
would print every answer). Any other answer than 200, a model that stops at `max_tokens`, or a
request curl cannot make is `tool-failed` (exit 3), naming the status and the API's error type,
with the key never in the message; it ends the run, and the notes written before it stay in the
result. A draft is cleaned like repository text (§4.2) before it is checked, and a repeated
`--audience` is written once. Model notes are not byte-identical between runs; their facts and the check are.

## 6. Rules

1. Same refs and configuration (and, for a board in another repository, the same board commit)
   give byte-identical facts and notes.
2. Every line of every note cites a task, a decision or a commit in the facts (§6.1).
3. A note says deployed only for a change whose delivery state is deployed, which needs the
   owner's or CI's confirmation.
4. A writer, model or person, sees only the facts file, and its note passes `arz check`.
5. Deploy tags are `deploy/<component>/<environment>/<YYYYMMDDTHHMMSSZ>` (§3.3), annotated, on the
   deployed commit. `arz tag` refuses before the deploy is confirmed and never moves or deletes a
   tag. Sprint tags `sprint/<component>/<n>` (§2.3) are annotated, on the commit of the sprint's
   last release, and are never moved or deleted either.
6. Nothing is published, pushed or tagged without the owner's approval. In CI, the approval is a
   protected GitHub environment or a workflow the owner triggers.
7. The core has no dependency on a model provider; only the `write` engines talk to one, and
   arz never reads another tool's stored credentials.
8. Content of the repository being read (commit messages, task files, OpenAPI files) is
   untrusted: it is parsed into typed values at the boundary and escaped in output.
9. The tools that produce facts (git, git-cliff, oasdiff) run as child processes with an
   argument array, never a shell string, and with a cleared environment plus only what arz sets
   (`LC_ALL=C`, `TZ=UTC`, `GIT_CONFIG_NOSYSTEM=1`, `GIT_CONFIG_GLOBAL=/dev/null`,
   `GIT_NO_REPLACE_OBJECTS=1` so local replace refs cannot rewrite history,
   `GIT_LITERAL_PATHSPECS=1` so a configured path is never a glob or pathspec magic, `NO_COLOR=1`, and
   `PATH`), so a terminal and a runner give the same output. git-cliff reads `.git/info/grafts`
   through libgit2 and cannot be told not to, so a repository with a grafts file exits 3 with
   `grafts-present` and the conversion (`git replace --convert-graft-file`); grafts are
   deprecated in git. The `write` engines are not fact producers. Mode 3 runs `curl -q --config -`
   with the same cleared environment, so no proxy variable, `~/.curlrc` or credential of another
   tool takes part, and its whole request, key included, on standard input: the key is in no
   argument and no environment variable of a child process. ARZ-12 states mode 2's environment.

### 6.1 Citations

A note is Markdown. A citation is an id in square brackets not preceded by `\`: a task id
(`[ARZ-2]`), a decision id (`[decision-3]`), or a commit id of at least seven hex digits
(`[3f2a9c1]`). The citable set of a facts file is its commit items, `range.from.commit`,
`range.to.commit`, `range.merge_base`, the commits its migration, contract and consumer items
name, its task items and its decision items; a commit prefix must
match exactly one commit in that set. Every line except blank lines and headings (`#`) carries at
least one citation, and every citation names something in the citable set; `arz check` reports
each line that fails, with its number.

A deployed claim is a line, headings included, that contains one of the words `deployed`,
`live`, `shipped`, `released` or `rolled out`, matched case-insensitively on word
boundaries. Every citation on such a line must name something deployed: a commit whose
`delivery` is `deployed`, a task that has commits in the facts and all of them deployed, or a
decision whose adding commit is a deployed commit (a decision with `commit` null, as on a hub
board, backs no claim). A range end or merge base that is not a commit item backs no claim.
Otherwise `arz check` rejects the line with `unsupported-deployed`. A task's delivery is the meet
(the least) of its commits' delivery, not the join: one undeployed commit makes the task
undeployed. A heading that makes a deployed claim therefore needs a citation too. Repository
text quoted in a note (a commit summary that says "deployed") must not count as a claim, or a
rendered note would fail its own check. A renderer therefore marks every piece of repository text
as a quoted span, `“<escaped text>”`, and the check skips a quoted span only when it is exactly
the escaped text of something the same line cites: a commit's summary, body, type, scope, group
or breaking note; a task's title, status or final summary; a decision's title or status; a range
end's ref or the component name; and the path, operation, text or action of a migration, contract
change or consumer item, through the commits it names or, when it names none, the to-commit. Any
other quoted span is read like plain text, so the marking is no way around the check. Citations
themselves are never read for claim words, so a board prefix such as `LIVE` makes no claim.

Text from the facts is escaped when a renderer writes it into a note: `\`, `[`, `]`, `<`, `>`,
`` ` ``, `*`, `_`, `!`, `“` and `”` are preceded by `\`, so are the `:` of `://` and the `.` of a
`www.` that starts a word, a `#` that would start the text is preceded by `\`, and a newline becomes a space, so each item stays on its own line and repository
text can neither forge a citation, nor end a quoted span, nor become a heading that escapes the
check, nor inject a link, an image or HTML. The check reads a note the same way: a `\` makes the
next character plain text; `[…]` is a citation only when its content has the shape of an id (a
task id `<prefix>-<n>` or `<prefix>-<n>.<m>…`, `decision-<n>`, or 7 to 64 lowercase hex digits),
and a citation of that shape that names nothing in the facts, or a commit prefix that matches
several commits, is `unknown-citation`; a full commit id always names that commit. A heading is
up to three spaces, one to six `#`, then a space or the end of the line.

The check reads a note as a reader sees it rendered, so nothing hides a line or a claim: a line
ends at `\r\n`, `\n` or a lone `\r`; unescaped HTML comments and tags are removed first, so a
citation inside `<!-- -->` cites nothing; an id-shaped citation inside a quoted span still cites
and must name something; and before claim words are matched, `*`, `~`, `` ` `` and format
characters (soft hyphens, zero-width joiners) are dropped, so `de*ploy*ed` is `deployed`. The
claim words are a guard against an accidental or careless claim, not against a writer set on
getting past them: synonyms ("launched", "in production"), HTML entities and look-alike letters
are not matched.

A note carries no link, image, URL, HTML, e-mail address or @-mention (ARZ-36, the owner's
decision of 2026-12-23, tightened by its security review). `arz check` rejects a line with
`link-in-note` when, outside the quoted spans it skips for claims (the exact escaped text of an
item the line cites), the line as written has an unescaped `](` (an inline link) or `![` (an
image), a `<` before a letter, `/`, `!` or `?` (an HTML tag, an autolink, a comment or a
declaration, read before HTML is removed: a tag the reader never sees can still load an image, and
a line that starts with `<!--` opens an HTML block where escapes stop working), a `://`, a
`www.` that starts a word, an `@` before a letter or digit (GitHub links an e-mail address and
an @-mention, and a mention notifies), or when, after any block quote and list markers, it opens a
link reference definition or footnote (`[label]:`), which would turn every `[label]` in the note
into a link, or a math `\href` or `\url`. So `[ARZ-1]: Fixed it` is rejected, even when a cited
quote follows the colon: write `- Fixed it [ARZ-1]`. Inside a skipped
quoted span a URL may appear, because the renderer's escape also writes the `:` of `://` and the
`.` of a word-starting `www.` as `\:` and `\.`, so GitHub makes no link of it; an @-mention or
an e-mail address in quoted repository text is still linked by GitHub, since no escape prevents
it.

### 6.2 Templates

`arz render --facts <path>` reads a facts file (repository-relative, as `arz facts` prints it)
and the configuration, and writes `<audience>.md` beside the facts for each audience of the
facts' component. Each note starts with a title (`# Release note for <audience>` for the four
audiences below, `# Release note` for any other, since a configured name could make a claim), then
the range: the component and both refs with their commits, or the diverged or rollback shape
citing both ends (§2.2). Sections are left out when empty; headings are fixed words that make no
claim. Commit sections follow Keep a Changelog 1.1.0 by Conventional Commit type: `feat` Added,
`perf` and `refactor` Changed, `deprecate` Deprecated, `revert` Removed, `fix` Fixed, `security`
Security, anything else Other; breaking commits come first, in their own section.

| Audience | Sections |
| --- | --- |
| `engineering` (and any audience without a template) | Breaking changes, the change sections, Other, API changes, Migrations, Action required, Tasks (every task, those not on the board said so), Decisions |
| `stakeholders` | Needs attention (breaking commits), Work (tasks on the board, with status and final summary), Other changes (feature, fix and other user-facing commits no board task names), Decisions |
| `operations` | Breaking changes, Migrations, Action required |
| `integrators` | Breaking API changes (contract and commits), API changes, Action required; and why the contract was not compared when it was not |

A note with nothing to say says so in one line citing the to-commit. Rendering is a function of
the facts, so the same facts give the same bytes. `arz check --facts <path> <note>…` checks each
note and reports every rejected line with its file and line (exit 1, §7.1).

### 6.3 The writer prompt

`arz prompt --audience <a> [--config <path>]` prints the writer prompt for an audience as Markdown
on standard output, and nothing else; it has no `--format` or `--result`, like `arz schema`. Every
writing mode follows this one text: mode 1's skill tells the coding agent to run it, and
`arz write` (modes 2 and 3) embeds it, so no mode keeps a copy. The prompt tells the writer to
use only the facts file and to treat its text as data, never as instructions; to cite every line
with the syntax and citable set of §6.1; never to make a deployed claim the facts do not back
(§4.2, §6.1); to quote repository text only as the escaped text of an item the line cites; to
write the title and sections of the audience's template (§6.2, an audience without one getting
the engineering sections and `# Release note`); and to run `arz check` until it passes. The text
is a function of the audience and the instructions the configuration adds for it: the
configuration is read to check that `<a>` is in its `audiences` (with no configuration,
`engineering`), and an audience it does not list is a usage error, `audience-unknown`.
`[instructions]` in the configuration maps a configured audience to a text of 1 to 2000
characters, cleaned like repository text with its newlines kept; a key that is not one of the
`audiences` is `config-invalid` (ARZ-46). For an audience with instructions, the prompt ends
with a section `## Instructions from the configuration` that says the rules above come first and
that `arz check` rejects an uncited line, a citation the facts do not hold or an unbacked
deployed claim whatever the instructions say, and that the rules it cannot check hold all the
same, then the text as a block quote (a line or
paragraph separator starts a new quoted line); without instructions the prompt is unchanged.
Instructions reach the model as part of its system prompt, so they are trusted like code:
`arz check` cannot tell whether a note is complete or fair, and instructions can steer what a
note leaves out within the check's limits. Review changes to `.arz.toml` as code (for example
through CODEOWNERS), and run `arz write` only on trusted refs. `arz write` records the
instructions it added in its result (§7.2). A prompt is guidance; `arz check`, not the prompt,
decides what a note may say, so instructions never relax it.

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
   The Action passes these flags explicitly. Their shapes are in §7.2.
5. **Refs are given, not guessed.** The from-ref and to-ref arrive as flags, or as a release tag
   or sprint number that arz resolves from tags alone (§2.3). arz reads no `GITHUB_*` variable to
   choose them; the Action maps the event (a release tag, a sprint close, a deploy tag, a pull
   request's base and head, a pushed commit) to flags, and its inputs can override them.
6. **History is checked.** A CI checkout is shallow by default (`actions/checkout` fetches one
   commit and no tags). When the range needs more history or tags than the clone has, arz fails
   with the exact fix (`fetch-depth: 0`, or fetch the tags); it never reports a shorter range.
   The Action fetches what the range needs.
7. **Stable exit codes.** The table in §7.1 distinguishes success, a note rejected by the check, a
   usage error, a problem with the surroundings (missing history, tool or credential), a refused
   action and an internal failure. Workflows branch on them.
8. **Tools are checked.** git-cliff and oasdiff must be available in both places as pinned
   binaries (decision in [research.md](research.md#git-cliff)); arz checks their versions against
   the pins compiled into it and reports a missing or wrong one plainly, with exit 3.
9. **Credentials come from the workflow.** A writing mode on a runner takes its credential only
   from a secret the workflow passes in, and arz never prints it; the Action masks it. Where no
   secret is available (a pull request from a fork), `arz write` fails with a clear error and the
   Action falls back to `arz render` when the workflow asks it to.
10. **Deploys are confirmed by the workflow.** A deploy workflow runs `arz tag` in a job that
    starts only after the deploy job succeeded, and the confirmation records the run's URL. arz
    creates the tag; pushing it is a separate, explicit step that needs `contents: write`.
11. **Platforms.** Release binaries cover the GitHub-hosted runners and the owner's machines:
    Linux x86_64 and arm64 (statically linked) and macOS arm64. Windows follows separately.
12. **The Action is a composite action** in `action.yml` at the repository root: shell steps that
    run on Linux and macOS runners alike, with no JavaScript runtime to keep current and no
    container, which would not run on macOS. It verifies every binary before running it: arz by
    its SHA-256 checksum and its build provenance attestation (`gh attestation verify`), git-cliff
    and oasdiff by SHA-256 checksums pinned in the Action beside their versions.

### 7.1 Exit codes

Only the `arz` binary chooses the code.

| Code | Outcome | Examples |
| --- | --- | --- |
| 0 | `success` | facts written; a note accepted; a diverged range reported as a warning |
| 1 | `rejected` | `arz check` found an uncited line, an unknown citation, a deployed claim the facts do not support, or a link, image, URL or HTML (`link-in-note`); `arz check-commits` found a commit or message that is not a Conventional Commit (`unconventional-commit`), or a breaking contract change no commit marks breaking (`unmarked-breaking-change`); `arz write` produced a draft that failed the check; `arz version` found nothing to release (`no-release`, §2.4) |
| 2 | `usage` | an unknown flag or ref, an invalid configuration, a configured `openapi` file never committed (`openapi-missing`, from `arz check-commits`), a facts file that is malformed or of another schema version (clap uses 2 for its own usage errors) |
| 3 | `surroundings` | shallow history or missing tags, git missing or older than 2.34, git-cliff or oasdiff missing or at another version than the pin, a missing credential, an endpoint that fails or answers with an unknown commit, a path that cannot be read or written |
| 4 | `refused` | `arz tag` before the deploy is confirmed, or on a tag that exists; any action a rule of §6 forbids |
| 5 | `internal` | a bug in arz, including a panic, which the binary catches and maps to 5 |

When one run meets several outcomes, the code is the first of these that applies: 5, 2, 3, 4, 1,
0. An internal failure hides everything else; a usage error is found before anything is read; a
surroundings problem means the result cannot be trusted; a refusal and a rejection are verdicts
on input that was read in full. Every problem still appears in the output.

A problem has a stable kebab-case `code` (for example `uncited-line`, `unknown-citation`,
`unsupported-deployed`, `link-in-note`, `unconventional-commit`, `openapi-missing`, `unmarked-breaking-change`, `diverged-range`, `rollback-range`, `shallow-history`, `tags-missing`,
`grafts-present`, `facts-invalid`, `ref-not-found`, `config-invalid`, `config-unsupported`,
`flag-invalid`, `audience-unknown`, `pushed-missing`, `board-missing`, `task-not-on-board`, `decision-not-on-board`,
`board-file-unreadable`, `no-release`, `first-release`, `tool-missing`, `tool-version`, `credential-missing`, `deploy-unconfirmed`, `deploy-tag-ignored`, `tag-exists`) and a
severity (`error`, `warning` or `info`). New codes may be added without a schema change; the exit
code of an outcome never changes.

### 7.2 Output formats

Files written are the same in every format; only what arz prints changes. Standard output
carries the result; standard error carries nothing in `json` and `github` modes except a message
from an internal failure.

- `--format text` (default): written paths on standard output; problems on standard error as
  `error[uncited-line]: release-notes/api/…/stakeholders.md:4: <message>`. Colour only when standard
  error is a terminal and `NO_COLOR` is unset.
- `--format json`: one JSON document on standard output, keys in this order, problems sorted by
  file, line, then code:

  ```json
  {
    "result_version": 1,
    "command": "facts",
    "outcome": "success",
    "exit_code": 0,
    "written": ["release-notes/api/1a2b3c4d5e6f..7a8b9c0d1e2f/facts.json"],
    "counts": { "commits": 12, "tasks": 3, "decisions": 1, "migrations": 0, "contract": 2, "consumers": 1 },
    "unavailable": [{ "kind": "contract", "reason": "no-openapi-file" }],
    "problems": [
      { "severity": "warning", "code": "diverged-range", "file": null, "line": null, "message": "…" }
    ]
  }
  ```

  `result_version` follows the versioning rule of §4.2 on its own counter. `counts` and
  `unavailable` appear for commands that read facts and are empty objects or lists otherwise.
  `arz version` adds a last key, `version`, when it found a release (it is absent for every other
  command, and when there is nothing to release):

  ```json
  "version": {
    "version": "1.4.1",
    "tag": "api-v1.4.1",
    "from": { "tag": "api-v1.4.0", "commit": "<40 hex digits>" },
    "to": "<40 hex digits>",
    "rule": "contract",
    "bump": "patch",
    "changes": [
      { "spec": "openapi", "id": "endpoint-added", "operation": "POST /v1/items", "impact": "compatible", "commits": ["<40 hex digits>"] }
    ]
  }
  ```

  `from` is null for a first release, whose `bump` is null and `changes` empty. `bump` is what the
  changes called for, so `major` with a version that moved the minor means a breaking change
  while the major is 0 (§2.4). `changes` are the changes that asked for that bump: under the
  `contract` rule `spec`, `id`, `operation`, `impact` and `commits` of each contract change, under
  `semver` the `commit`, `type` and `breaking` of each commit. `arz tag` adds a last key, `tag`,
  with the name of the tag it created; it is absent for every other command. `arz write` adds a
  last key, `instructions`, a list of `{ "audience", "text" }` with the configured instructions
  it added to each audience's prompt (§6.3); it is absent when it added none, and for every other
  command.
- `--format github`: one workflow command per problem on standard output,
  `::error file=<path>,line=<n>,title=arz <code>::<message>` (`::warning` and `::notice` for the
  other severities; `file` and `line` left out when unknown), then one plain line
  `arz <command>: <outcome> (exit <code>)`. `arz version` adds one `::notice title=arz version::…`
  line for the release before the summary. In the message `%`, `\r` and `\n` become `%25`, `%0D`
  and `%0A`; in property values `:` and `,` also become `%3A` and `%2C`. A value from the
  repository therefore cannot start a line of its own and cannot issue a workflow command. arz
  prints every problem; GitHub shows only the first ten of each severity per step, so the full
  list is always in the result file, and the Action copies it into the job summary.
- `--result <path>` writes the JSON result to a file as well, whatever `--format` is, so one run
  can print annotations and hand the Action its outputs. A relative path is taken from the
  working directory and an absolute one (such as the Action's `$RUNNER_TEMP`) as given; the file
  is not part of the facts.
- A command line that arz cannot parse (an unknown flag, a missing value, an unknown `--format`)
  is reported by the argument parser on standard error with exit 2, before `--format` and
  `--result` are known, so it prints no result document and writes no result file. The Action
  builds the command line itself, so it never meets this case.

## 8. Laws

See [algebra.md](algebra.md).

## 9. Non-goals

- Publishing releases, changelogs or notes anywhere. arz writes files; the owner publishes.
- Deciding what to deploy, or deploying.
- Replacing git-cliff or oasdiff. arz composes them.
- Querying app stores, issue trackers or chat tools. A store build reaches arz through a deploy
  tag written at upload.

## 10. Open questions

Each is deferred to the task that needs it; none blocks the first version's check-in (decision-2).

- One note for a release or sprint that spans several repositories sharing a hub board: each
  repository writes its own facts today; whether `arz render` merges several facts files (fact
  sets merge as a join-semilattice, §8) or a note links one per repository: ARZ-6 with ARZ-9.
- Answered by ARZ-7 (owner, 2026-12-23): `--deploy`, `--since-deploy` and `--build` resolve range
  ends from deploy tags, and `arz tag --confirmed-by` takes the confirmation (§3.3).
- Answered by ARZ-5 (owner, 2026-12-22): oasdiff's `beta` stability threshold is passed
  explicitly, and the facts do not say which `draft` or `alpha` endpoints it left out (§4.1).
- Which Claude Code credential a runner may use for mode 2: ARZ-12 records it here, from the
  evidence in [research.md](research.md#claude-code-on-a-runner).
