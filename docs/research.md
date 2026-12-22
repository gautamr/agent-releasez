# Research for agent-releasez

ARZ-1 read the sources below before any behaviour was built. Each entry gives the link, the date
it was read, what arz takes from it, and the problems it leaves open. Quotes are verbatim from
the page or from the source file named. [SPEC.md](SPEC.md) states the resulting contract; this
page is the evidence behind it.

## git-cliff

### Sources

All accessed 2026-12-04.

- [crates.io: git-cliff-core](https://crates.io/crates/git-cliff-core) and its
  [versions](https://crates.io/api/v1/crates/git-cliff-core/versions): 2.14.2 (2026-09-18) is the
  newest of 73 versions and the one `mise.toml` pins.
- [`git-cliff-core/Cargo.toml` at v2.14.2](https://raw.githubusercontent.com/orhun/git-cliff/v2.14.2/git-cliff-core/Cargo.toml):
  `license = "MIT OR Apache-2.0"`, `rust-version = "1.88.0"`, and the features
  `default = ["repo"]`, `repo = ["dep:git2"]`, `remote` (reqwest, tokio) behind `github`,
  `gitlab`, `bitbucket`, `gitea` and `azure_devops`.
- [`LICENSE-MIT` at v2.14.2](https://raw.githubusercontent.com/orhun/git-cliff/v2.14.2/LICENSE-MIT):
  "The MIT License (MIT) / Copyright (c) 2021-2025 Orhun Parmaksız / Copyright (c) 2021-2025
  git-cliff contributors / Permission is hereby granted, free of charge, to any person obtaining a
  copy of this software ...". [`LICENSE-APACHE`](https://raw.githubusercontent.com/orhun/git-cliff/v2.14.2/LICENSE-APACHE):
  "Apache License / Version 2.0, January 2004". The
  [README at v2.14.2](https://raw.githubusercontent.com/orhun/git-cliff/v2.14.2/README.md): "Licensed
  under either of Apache License Version 2.0 or The MIT License at your option."
- The relicensing, [commit cd56344](https://github.com/orhun/git-cliff/commit/cd563444dec852bacc2586dea55a7b0d5dcdc844)
  (PR #303, 2023-09-30): "docs(license): re-license under the MIT + Apache 2.0 license". It
  shipped in 1.3.1. At v1.3.0 `git-cliff-core/Cargo.toml` says `license = "GPL-3.0"`, and
  crates.io lists GPL-3.0 for every release from 0.1.0-rc.19 to 1.3.0. arz must never depend on
  1.3.0 or older.
- [docs.rs, git-cliff-core 2.14.2](https://docs.rs/git-cliff-core/2.14.2/git_cliff_core/): a
  documented library (`Changelog`, `Config`, `Release`, `Commit`), with no statement of a stable or
  semver-guaranteed API anywhere in the README, `lib.rs` or the docs. The MSRV rose in most minor
  releases (1.85.0 in 2.9, 1.87.0 in 2.13, 1.88.0 in 2.14).
- [Release v2.14.2](https://github.com/orhun/git-cliff/releases/tag/v2.14.2): archives for
  `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`, `aarch64-apple-darwin` and others,
  each with a `.sha512` file and a detached GPG `.sig`; no build provenance attestation was found.
- [Command-line arguments](https://raw.githubusercontent.com/orhun/git-cliff/v2.14.2/website/docs/usage/args.md):
  "`-x, --context` Prints changelog context as JSON", "`[RANGE]` Sets the commit range to
  process", "`--include-path <PATTERN>` Sets the path to include related commits",
  "`--tag-pattern <PATTERN>` Sets the regex for matching git tags", "`--offline` Disable network
  access for remote repositories", "`--no-exec` Disables the external command execution". The
  [context](https://raw.githubusercontent.com/orhun/git-cliff/v2.14.2/website/docs/templating/context.md)
  is an array of releases whose commits carry `id`, `group`, `scope`, `message`, `footers`,
  `breaking`, `breaking_description`, `conventional`, `merge_commit` and `author` and `committer`
  with timestamps. [Monorepos](https://raw.githubusercontent.com/orhun/git-cliff/v2.14.2/website/docs/usage/monorepos.md):
  include paths "must be relative to the repository's root and should be a valid glob pattern".

### Local evidence

Checked on 2026-12-04 with the pinned toolchain (Rust 1.100.0) and cargo-deny 0.22.0, in a
scratch crate outside this repository that depends on `git-cliff-core = "=2.14.2"` with
`default-features = false, features = ["repo"]` (the least that reads a repository), checked
against a copy of this repository's `deny.toml`:

- 258 crates in the normal dependency graph; this workspace has 23 today (`cargo tree --workspace -e normal`).
- C code: `git2 0.21.0` → `libgit2-sys 0.18.8+1.9.7`, which bundles libgit2 1.9.7, and
  `libz-sys`; `zstd-sys` through `rust-embed` → `include-flate`. A statically linked musl build
  for two architectures then needs a C cross-compiler for each.
- The bundled libgit2 is GPL-2.0 with a linking exception (`libgit2/COPYING` in the crate):
  "the authors give you unlimited permission to link the compiled version of this library into
  combinations with other programs, and to distribute those combinations without any restriction
  coming from the use of this file." `libgit2-sys` itself declares `MIT OR Apache-2.0`, so
  cargo-deny cannot see the C licence; it would have to be tracked by hand.
- `cargo deny check licenses`: nine rejections, all permissive licences the allow-list does not
  have yet: Zlib (`adler32`, `foldhash`), BSD-3-Clause (`deunicode`, `encoding_rs`, `zstd`,
  `zstd-safe`), BSD-2-Clause (`zstd-sys`), BSL-1.0 (`xxhash-rust`), Apache-2.0 WITH LLVM-exception
  (`ar_archive_writer`).
- `cargo deny check bans`: 14 duplicate-version errors (`toml`, `toml_datetime`, `winnow`, `syn`,
  `thiserror`, `thiserror-impl`, `sha2`, `digest`, `getrandom`, `hashbrown`, `git-conventional` and
  others), which this repository cannot fix because they come from git-cliff-core's own graph.
- `tokio` and `cacache`, an on-disk cache, are unconditional dependencies.
- The published `.crate` holds no licence file (`Cargo.toml`, `README.md`, `src`, `tests`,
  `config`, `examples` only), so a binary linking it would have to carry the MIT notice itself.

### Decision (accepted): run the pinned git-cliff binary; do not link git-cliff-core

Recorded on the board as decision-1; the owner accepted it on 2026-12-05.

| | Link git-cliff-core 2.14.2 | Run the pinned git-cliff 2.14.2 binary |
| --- | --- | --- |
| Licence | MIT OR Apache-2.0, plus libgit2 under GPL-2.0 with a linking exception inside arz's binary, and nine more permissive licences to allow | MIT OR Apache-2.0, in a separate program; arz's binary stays MIT with its current allow-list |
| Supply chain | 258 crates, 14 duplicate versions that `deny.toml` forbids and arz cannot remove, an on-disk cache and an async runtime arz does not use | no new crate; the binary is checked by version and SHA-256 checksum |
| Builds | C toolchains for libgit2, zlib and zstd on every release target, including static musl on two architectures | no C code for git-cliff; whether arz stays free of C later depends on how ARZ-7 (endpoint anchors) and ARZ-13 (mode 3) make HTTPS calls, since the usual rustls crypto providers (ring, aws-lc-rs) compile C |
| API | an unversioned library whose MSRV rises with minor releases; arz's `rust-version` would follow git-cliff's | a documented command line and JSON context; arz parses the JSON into its own typed values at the boundary, as it must for any untrusted content |
| On a terminal | nothing to install | `mise` already pins git-cliff 2.14.2 |
| On a runner | one binary to download and verify | one more pinned download: about one archive per platform, verified by a SHA-256 checksum the Action pins beside the version, since git-cliff publishes no attestation |
| Determinism | the same code in both places | the same pinned binary in both places, run with an argument array, `--offline`, `--no-exec`, `LC_ALL=C`, `TZ=UTC` and no user git configuration (SPEC §6 rule 9) |

The binary wins on every row but the download, and the download is one more verified archive in
a composite Action that already downloads and verifies arz and oasdiff. Rejected as well:
parsing Conventional Commits inside arz with no git-cliff at all, because SPEC §9 makes arz a
composer of git-cliff, and reading a repository's own `cliff.toml` lets teams keep the commit
parsers they already have.

Consequences:

- The set of commits comes from git, never from git-cliff: a repository's `[git]` section can
  filter unconventional commits, skip them through parsers, split or limit them, and git-cliff's
  embedded default filters unconventional commits. git-cliff only classifies.
- arz-io runs `git-cliff <from>..<to> --context --offline --no-exec --output - --config <file>`
  (`--output -` because a configuration's `[changelog] output` key otherwise sends the context
  to a file, checked on 2.14.2 in ARZ-2), where the
  file is the configuration `.arz.toml` names or a default embedded in arz with every filter off,
  in a cleared environment, so git-cliff never finds a configuration through `GIT_CLIFF_*`
  variables, the working directory or the user's configuration folder. arz joins the context to
  git's commits by id; a commit git-cliff skipped keeps `type` and `group` null, and a split
  commit takes the first entry. Release-level fields (`version`, `timestamp`) are ignored. The
  facts record the git-cliff configuration's path and blob id (SPEC §4.2). ARZ-2 tests this with
  a non-conventional commit, a `chore(deps)` commit, a user-level `cliff.toml` and a `GIT_CLIFF_`
  variable.
- `tags` in `.arz.toml` is a glob, like every other pattern there, matched by git
  (`git tag --list`); git-cliff's `--tag-pattern` regex is not used, since git-cliff's release
  splitting plays no part.
- arz compiles in the pins and checks `git-cliff --version` before use; a missing or other
  version exits 3 (SPEC §7 rule 8).
- Revisit when a git-cliff-core release passes this repository's `deny.toml` unchanged and builds
  without C code; a new decision then supersedes this one.
- Open: the JSON context has no documented compatibility promise, so a git-cliff upgrade is a
  pin change that reruns the fixture snapshots (ARZ-10).

## oasdiff

All accessed 2026-12-04.

- [Repository](https://github.com/oasdiff/oasdiff) and [`LICENSE` at v1.41.0](https://raw.githubusercontent.com/oasdiff/oasdiff/v1.41.0/LICENSE):
  "Apache License / Version 2.0, January 2004". The newest release is
  [v1.41.0](https://github.com/oasdiff/oasdiff/releases/tag/v1.41.0) (2026-11-25); arz keeps
  1.38.0, the version the gr-api-design skill pins, until both rise together. Archives for linux
  amd64 and arm64 and a universal `darwin_all`, built with `CGO_ENABLED=0`, with an unsigned
  SHA-256 `checksums.txt`; no signature or attestation.
- [Breaking changes](https://raw.githubusercontent.com/oasdiff/oasdiff/v1.41.0/docs/BREAKING-CHANGES.md):
  "The `oasdiff changelog` command displays the changes that can affect API consumers, both
  breaking and non-breaking." "Every change has a level: `ERR` for a definite breaking change,
  `WARN` for one that cannot be confirmed from the spec, and `INFO` for a non-breaking change."
  "`--fail-on ERR` exits with return code 1 when there is an error".
  [Output formats](https://raw.githubusercontent.com/oasdiff/oasdiff/v1.41.0/docs/OUTPUT-FORMATS.md):
  `json`, `yaml`, `githubactions` and others. [Errors](https://raw.githubusercontent.com/oasdiff/oasdiff/v1.41.0/docs/ERRORS.md):
  "When a spec fails to load, oasdiff exits with code `102` (`101` for invalid flags, `103` when a
  glob matches no specs)."
- [Git revisions](https://raw.githubusercontent.com/oasdiff/oasdiff/v1.41.0/docs/GIT-REVISION.md):
  "oasdiff can load OpenAPI specs directly from any git revision using the standard
  `<ref>:<path>` syntax"; "Relative `$ref`s in the spec are resolved against the spec's path";
  `--fetch` "mutates the repository, it is opt-in".
- [Stability](https://raw.githubusercontent.com/oasdiff/oasdiff/v1.41.0/docs/STABILITY.md): "By
  default, oasdiff uses a **beta** threshold: endpoints marked `draft` or `alpha` are excluded
  from breaking-change detection".
- arz takes (ARZ-5): `oasdiff changelog --format json <from-commit>:<path> <to-commit>:<path>`,
  with full commit ids so a multi-file contract resolves its relative `$ref`s, never `--fetch`,
  never `--fail-on`, and with external `$ref`s refused (`--allow-external-refs=false`, which
  v1.41.0 documents and `oasdiff changelog --help` lists on 1.38.0, checked 2026-12-22: a URL
  `$ref` then fails with exit 123 while a relative `$ref` to another file at the same git
  revision still resolves), so an untrusted contract cannot make oasdiff fetch a URL; `ERR` and `WARN` map to `Impact::Breaking` (a change that may break is
  reported as breaking) and `INFO` to `Compatible`, and the facts keep oasdiff's `level`. Since
  ARZ-28 a file absent at one ref is a `spec-added` or `spec-removed` item, the kind is
  `no-openapi-file` only when no configured file is at either ref, and a file present but not
  loadable is exit 3, naming the ref.
- Checked on 1.38.0 (ARZ-5, 2026-12-22): without `--config`, oasdiff reads a `.oasdiff.yaml` from
  the working directory (a repository's file asking for `format: text` changed the output), so
  arz passes `--config` with an empty file. The JSON levels are numbers: `3` for `ERR`, `2` for
  `WARN`, `1` for `INFO`; `baseSource.file` and `revisionSource.file` are repository-relative
  for a `<commit>:<path>` input.
- Decided (ARZ-5, owner 2026-12-22): the stability threshold stays oasdiff's `beta`, passed
  explicitly, and the facts do not list the `draft` and `alpha` endpoints it leaves out
  (SPEC §4.1).

## Release tools and conventions

### release-please

- Links, accessed 2026-12-04:
  [README](https://github.com/googleapis/release-please),
  [manifest releaser](https://github.com/googleapis/release-please/blob/main/docs/manifest-releaser.md),
  [config schema](https://github.com/googleapis/release-please/blob/main/schemas/config.json),
  [`src/util/commit-split.ts`](https://github.com/googleapis/release-please/blob/main/src/util/commit-split.ts).
- How it works: one standing release pull request per package accumulates Conventional Commits
  since the last release; the last release is "the last merged release PR", with a
  `last-release-sha` override for a broken state. Packages are keyed by path in
  `release-please-config.json`, versions in `.release-please-manifest.json`. The splitter gives a
  commit to every package whose path prefix contains one of its files; "Commits that only touch
  files under paths not specified here are ignored."
- arz takes: attribution by the files a commit changes under a path prefix, with a commit that
  spans components counted in each (SPEC §4.2); the tag pattern as an explicit value per
  component (SPEC §3.1).
- arz avoids: a bounded search for the previous release (`release-search-depth`, default 400) that
  silently fails to find it; about 45 interacting configuration keys; a tag convention that needs
  a flag (`include-component-in-tag`) to avoid "Expected 1 releases, only found 0".
- Open: behaviour after a force-push is not documented.

### Changesets

- Links, accessed 2026-12-04:
  [why](https://github.com/changesets/changesets/blob/main/docs/guide/why.md),
  [technical decisions](https://github.com/changesets/changesets/blob/main/docs/guide/technical-decisions.md),
  [config](https://github.com/changesets/changesets/blob/main/docs/guide/config.md),
  [writing changesets](https://github.com/changesets/changesets/blob/main/docs/guide/writing-changesets.md).
- How it works: people record intent in `.changeset/*.md` files with the packages and bump level
  in front matter, because "Git is a bad place to store this information". Intent files make
  "squashing and modifying commits ... completely safe". Changed packages are found by a diff
  against a moving `baseBranch`.
- arz takes: tasks and decisions are arz's intent records; they survive a squash or rewrite, so
  notes cite them on equal footing with commits (SPEC §6.1). The "what, why, how to update"
  shape fits the consumers kind (SPEC §3.2).
- arz avoids: a moving base branch (arz takes two explicit refs) and a required file per change
  (arz works from commits alone).
- Open: none for arz; tasks and decisions already play the part of intent files.

### semantic-release and its monorepo plugins

- Links, accessed 2026-12-04:
  [semantic-release](https://github.com/semantic-release/semantic-release) (docs read from the
  [packaged 24.2.3 copy](https://unpkg.com/semantic-release@24.2.3/docs/)),
  [issue #193, multi-package repositories](https://github.com/semantic-release/semantic-release/issues/193),
  [semantic-release-monorepo](https://github.com/pmowrer/semantic-release-monorepo),
  [multi-semantic-release](https://github.com/dhoulb/multi-semantic-release),
  [@anolilab/multi-semantic-release](https://github.com/anolilab/semantic-release/tree/main/packages/multi-semantic-release).
- How it works: the last release is found from git tags and git notes. After a force-push "the
  git tags and notes referencing the commits that were rewritten are lost", and repair is manual.
  There is no official monorepo support (issue #193, open since 2017); the plugins filter
  commits by the files they touch, and the maintained fork fails on a shallow clone "instead of
  silently skipping releases: fetch the full history, e.g. with `fetch-depth: 0`".
- arz takes: the shallow-clone rule, with a stable exit code and the fix (SPEC §2.2, §7.1); a
  rewrite is detected and reported as a `diverged` range rather than repaired (SPEC §2.2).
- arz avoids: tags or notes as the record of what was released; plug-ins that rewrite another
  tool's context, which their own authors call "hacky" and a "proof of concept".
- Open: none for arz. Whether semantic-release ever adopts monorepos (issue #193) does not change
  arz, which takes both refs from the caller.

### GitHub's generated release notes

- Links, accessed 2026-12-04:
  [automatically generated release notes](https://docs.github.com/en/repositories/releasing-projects-on-github/automatically-generated-release-notes),
  [REST: generate release notes content](https://docs.github.com/en/rest/releases/releases#generate-release-notes-content-for-a-release),
  [changelog, 2022-06-07](https://github.blog/changelog/2022-06-07-you-can-now-manually-select-a-previous-release-when-generating-release-notes/).
- How it works: merged pull requests grouped by label through `.github/release.yml`
  (`changelog.categories`, `exclude.labels`, `exclude.authors`, `*` as a catch-all). The endpoint
  takes `previous_tag_name` "to manually specify the range"; "The generated release notes are
  not saved anywhere."
- arz takes: generating without publishing; a catch-all so nothing is dropped; excluding bot
  authors in templates (the facts keep every commit).
- arz avoids: the automatic previous tag, whose rule is not documented; attribution by pull
  request only, which misses direct pushes and has no path scope.
- Open: a pull request number in a message (`(#123)`) could become a citation; not in schema
  version 1, which cites commits, tasks and decisions only.

### Conventional Commits 1.0.0

- Link, accessed 2026-12-04: [specification](https://www.conventionalcommits.org/en/v1.0.0/).
- What it says: "Commits MUST be prefixed with a type ... followed by the OPTIONAL scope,
  OPTIONAL `!`, and REQUIRED terminal colon and space." A breaking change is marked by `!` or a
  `BREAKING CHANGE:` footer, and "BREAKING-CHANGE MUST be synonymous with BREAKING CHANGE".
  Units are case-insensitive "with the exception of BREAKING CHANGE which MUST be uppercase".
  Reverts are undefined.
- arz takes: commits parsed into typed values (`type`, `scope`, `breaking`, `breaking_note`);
  unknown types are valid; a non-conforming message is kept with `type` null (SPEC §4.2); the
  scope is display text, never the component selector, which is the path prefix.
- Open: revert semantics; arz reports a revert as a commit and does not cancel the reverted one.

### Keep a Changelog 1.1.0

- Link, accessed 2026-12-04: [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/).
- What it says: the change types `Added`, `Changed`, `Deprecated`, `Removed`, `Fixed`,
  `Security`; "Using commit log diffs as changelogs is a bad idea: they're full of noise"; "If you
  do nothing else, list deprecations, removals, and any breaking changes".
- arz takes: the six types as the default sections of a rendered note, breaking changes and
  removals first (ARZ-6); the facts keep the noise, templates leave it out.
- Open: Conventional Commits has no type for a deprecation or a security fix, so mapping commits
  to `Deprecated` and `Security` needs a git-cliff parser or a footer; ARZ-6 decides the default.

## GitHub Actions

All accessed 2026-12-04.

- **Workflow commands**,
  [docs](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-commands):
  `::error file={name},line={line},endLine={endLine},title={title}::{message}`, the same for
  `warning` and `notice`; `::add-mask::{value}`, "once per value per job". The page does not state
  the escaping; the reference implementation,
  [`actions/toolkit` `command.ts`](https://raw.githubusercontent.com/actions/toolkit/main/packages/core/src/command.ts),
  replaces `%`, `\r`, `\n` in messages and also `:` and `,` in property values. The only stated
  limit is in [`problem-matchers.md`](https://raw.githubusercontent.com/actions/toolkit/HEAD/docs/problem-matchers.md):
  "10 warning annotations, 10 error annotations, and 10 notice annotations per step" and "50
  annotations per job". arz takes: the `--format github` shape and escaping (SPEC §7.2), and a
  full problem list in the result file because annotations are capped.
- **Step outputs**, same page and
  [workflow syntax](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax):
  `{name}={value}` lines appended to `$GITHUB_OUTPUT`, multiline values with a delimiter that
  "won't occur on a line of its own within the value". "Outputs can be a maximum of 1 MB per
  job." arz takes: step outputs carry paths and counts, never a note's text; the Action uses a
  random delimiter (ARZ-14).
- **Job summaries**, same page: `$GITHUB_STEP_SUMMARY`, "each step is restricted to a maximum
  size of 1MiB", and "A maximum of 20 job summaries from steps are displayed per job." arz takes:
  the Action writes one summary per run, truncating a long note with a pointer to the file.
- **actions/checkout**, [README](https://github.com/actions/checkout) and
  [action.yml](https://raw.githubusercontent.com/actions/checkout/main/action.yml): `fetch-depth`
  "Number of commits to fetch. 0 indicates all history for all branches and tags", default `1`;
  `fetch-tags` default `false`. [git fetch](https://git-scm.com/docs/git-fetch): with `--depth`,
  "Tags for the deepened commits are not fetched"; `--unshallow` converts a shallow clone.
  [git rev-parse](https://git-scm.com/docs/git-rev-parse): `--is-shallow-repository` prints
  `true` or `false`. arz takes: the shallow-history check and its fix text (SPEC §2.2).
- **Kinds of actions**,
  [custom actions](https://docs.github.com/en/actions/concepts/workflows-and-actions/custom-actions),
  [metadata syntax](https://docs.github.com/en/actions/reference/workflows-and-actions/metadata-syntax),
  [composite action tutorial](https://docs.github.com/en/actions/tutorials/create-actions/create-a-composite-action):
  "Docker container actions can only execute on runners with a Linux operating system";
  JavaScript and composite actions run on Linux, macOS and Windows; a composite `run` step needs
  `shell`, and outputs map through `outputs.<id>.value`. arz takes: a composite action (SPEC §7
  rule 12), since arz must run on macOS runners and the Action only downloads, verifies and runs
  binaries.
- **Artifact attestations**,
  [using attestations](https://docs.github.com/en/actions/how-tos/secure-your-work/use-artifact-attestations/use-artifact-attestations),
  [actions/attest](https://github.com/actions/attest),
  [actions/attest-build-provenance](https://github.com/actions/attest-build-provenance),
  [`gh attestation verify`](https://cli.github.com/manual/gh_attestation_verify): "As of version
  4, `actions/attest-build-provenance` is simply a wrapper on top of" `actions/attest`; the job
  needs `id-token: write` and `attestations: write`; "Artifact attestations are available in
  public repositories for all current GitHub plans." Verification takes a file and `--repo` or
  `--owner`, and `--signer-workflow` pins the workflow that signed it. arz takes: release
  binaries attested by the release workflow (ARZ-10) and verified by the Action with
  `--signer-workflow` before they run (ARZ-14).
- **Pull requests from forks**,
  [events that trigger workflows](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows),
  [secure use](https://docs.github.com/en/actions/reference/security/secure-use): "With the
  exception of `GITHUB_TOKEN`, secrets are not passed to the runner" for a fork, and "The
  `GITHUB_TOKEN` has read-only permissions in pull requests from forked repositories." Workflows
  on `pull_request_target` "must not explicitly check out untrusted code". arz takes: facts,
  render and check need no secret and no write token; the examples never use
  `pull_request_target` (ARZ-14).
- Open: whether the annotation limits in `problem-matchers.md` are current; no docs.github.com
  page states a limit. GitHub documents no recipe for verifying a release asset from another
  repository inside a workflow, though `gh attestation verify` takes any file and a token.

## Claude Code on a runner

All accessed 2026-12-04. This bears on mode 2 (ARZ-12); it is recorded here, and ARZ-12 settles
the credential in SPEC §10.

- [Headless mode](https://code.claude.com/docs/en/headless): `claude -p` runs non-interactively
  with `--output-format text|json|stream-json`. `--bare` is "recommended mode for scripted and SDK
  calls"; in it "Claude Code never reads OAuth credentials or the system keychain". Without it,
  `-p` loads the project's hooks and `.mcp.json` "even in a folder you've never trusted", which
  matters because the repository arz reads is untrusted (SPEC §6 rule 8).
- [Authentication](https://code.claude.com/docs/en/authentication): in `-p` mode
  `ANTHROPIC_API_KEY` "is always used when present"; `CLAUDE_CODE_OAUTH_TOKEN` is "A long-lived
  OAuth token generated by `claude setup-token`. Use this for CI pipelines and scripts", and it
  "authenticates with your Claude subscription". Bedrock, Vertex and Foundry are supported.
- [GitHub Actions](https://code.claude.com/docs/en/github-actions) and
  [anthropics/claude-code-action](https://github.com/anthropics/claude-code-action): inputs
  `anthropic_api_key` and `claude_code_oauth_token`; "For a secret shared across repositories,
  authenticate with an API key from the Claude Console rather than an OAuth token, since an OAuth
  token is tied to the subscription of the person who ran `claude setup-token`."
- [Legal and compliance](https://code.claude.com/docs/en/legal-and-compliance): Consumer Terms
  cover Free, Pro, Max and Ultra; "Developers building products or services that interact with
  Claude's capabilities ... should use API key authentication through Claude Console or a
  supported cloud provider"; "Nor does it prevent an end user from signing in to the unmodified
  Claude Code binary with their own Claude subscription".
- [Consumer Terms](https://www.anthropic.com/legal/consumer-terms), section 3: users may not,
  "except when you are accessing our Services via an Anthropic API Key or where we otherwise
  explicitly permit it, ... access the Services through automated or non-human means, whether
  through a bot, script, or otherwise".
- Reading (not a legal conclusion): an API key or a cloud-provider credential is plainly allowed
  on a runner. A subscription OAuth token in a repository secret is ambiguous: the docs offer it
  "for CI pipelines and scripts", while the Consumer Terms restrict automated access to an API key
  or what is "explicitly" permitted. Recommendation for ARZ-12: the Action documents an API key
  or a cloud-provider credential as the supported way for mode 2 on a runner, and offers a
  subscription token only if the owner accepts that reading; arz itself reads no stored login
  either way.
