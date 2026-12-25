# Changelog

All notable changes to this project are recorded here, in the format of
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). The project follows
[Semantic Versioning](https://semver.org/).

## [Unreleased]

- A GitHub Action, `uses: gautamr/agent-releasez@<commit>`: it installs a verified arz release
  and the pinned git-cliff and oasdiff, fetches the history the range needs, runs one command
  and gives its result as step outputs, annotations and the job summary
  ([docs/github-action.md](docs/github-action.md); ARZ-14).
- A user guide, [docs/usage.md](docs/usage.md), and a README for people arriving from GitHub:
  install, quick start, configuration, which changes a note covers, a sample note (ARZ-27).
- `arz facts --since-release [--to-ref <ref>]` gives the changes not released yet, at any time:
  from the component's latest release tag to `HEAD` or the to-ref (ARZ-26).
- `arz facts --release <tag>` runs from the release before the tag (the nearest earlier tag
  matching the component's `tags` glob), and `arz facts --sprint <n>` from tag
  `sprint/<component>/<n-1>` to `sprint/<component>/<n>`; both record `source` `release` or
  `sprint` (ARZ-9). Dates never decide a range.
- `arz render --facts <path>` writes a plain note per audience of the component from the facts,
  with no model, and `arz check --facts <path> <note>…` rejects a note with an uncited line, an
  unknown citation or a deployed claim the facts do not back, naming file and line (exit 1;
  workflow annotations with `--format github`). Repository text in a note is escaped and quoted,
  and every rendered note passes the check (ARZ-6). Problems on a terminal are coloured unless
  `NO_COLOR` is set.
- `arz facts` reads a Backlog.md board (ARZ-4): task ids in the range's commit messages, with
  each task's title, status and final summary, and the decisions the range records. The board is
  read through git at the to-commit, or, for a board in a hub repository, from
  `--board-checkout <dir>` at `--board-ref <ref>`. An id the board lacks is kept with
  `on_board: false` and reported; `board.committed_at` orders board text when facts merge.
- `arz facts` writes the complete facts file of schema version 1 (ARZ-3): every kind, with
  `status` and, when a kind cannot be produced, its `reason`; `range.pushed` and each commit's
  `delivery` from a configured `pushed` ref; `board` and each commit's `tasks`, empty until
  ARZ-4. `--format text|json|github` and `--result <path>` report the run; a panic exits 5.
- `arz schema` prints the facts file's JSON Schema (draft 2020-12), derived from its types.
- Configuring `openapi`, `migrations` or `hints` is a usage error, `config-unsupported`, until
  ARZ-5 builds those kinds.
- `arz facts --from-ref <ref> --to-ref <ref> [--component <name>] [--config <path>]` resolves a
  ref range for a repository or a component of a monorepo and writes its commits, each with its
  git-cliff group, to `<output>/<component>/<from12>..<to12>/facts.json`. A shallow clone, missing
  tags or an unknown ref fail with the fix (ARZ-2).
- CONTRIBUTING.md, SECURITY.md, a short code of conduct, and issue and pull request templates
  (ARZ-20).
- The specification is the contract, settled by ARZ-1 with its research and decision-1 (git-cliff
  runs as a pinned binary).
- Scaffold: the Rust workspace (arz-core, arz-io, arz), pinned tools, lints, supply-chain checks,
  the draft specification and the algebra page.
- Requirement: arz runs the same on a terminal and in GitHub Actions (docs/SPEC.md §7); the
  board carries it into every task, and ARZ-14 adds the GitHub Action.
