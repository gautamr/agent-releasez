# Changelog

All notable changes to this project are recorded here, in the format of
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). The project follows
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.0] - 2026-12-25

The first release: binaries for Linux x86_64 and arm64 (statically linked) and macOS arm64, each
with a SHA-256 sum and a build provenance attestation, and a GitHub Action.

### Added

- **Ranges.** `arz facts --from-ref <ref> --to-ref <ref>` resolves a range for a repository or a
  component of a monorepo; a shallow clone, missing tags or an unknown ref fail with the fix
  (ARZ-2). `--release <tag>` runs from the release before the tag, `--sprint <n>` between sprint
  tags (ARZ-9), and `--since-release` gives what is not released yet, at any time (ARZ-26). Dates
  never decide a range.
- **Facts.** The complete facts file, schema version 1, with every kind, its status and, when a
  kind cannot be produced, its reason; `arz schema` prints its JSON Schema (ARZ-3). Each commit
  carries its body (ARZ-44).
- **Board.** Tasks named in commit messages and decisions recorded in the range, from a
  Backlog.md board in the repository or in a hub repository (ARZ-4).
- **Contract, migrations and hints.** oasdiff compares each committed OpenAPI file of a component
  at both ends of the range, each change naming its spec; added migrations and configured path
  hints mark actions a reader must take (ARZ-5, ARZ-28). Contract changes come from committed
  OpenAPI files only (ARZ-50).
- **Notes and the check.** `arz render` writes a plain note per audience with no model; `arz check`
  rejects an uncited line, an unknown citation, a deployed claim the facts do not back (ARZ-6),
  and links, images, URLs or HTML outside a cited quote (ARZ-36). Repository text is quoted and
  escaped.
- **Writers.** `arz prompt` prints the one writer prompt every writing mode follows (ARZ-8), with
  writer instructions per audience from the configuration (ARZ-46). `arz write --engine api`
  drafts notes with a model and keeps only those that pass the check (ARZ-13).
- **Deploys.** `arz tag` writes a deploy tag only with a confirmation and never moves or deletes
  one; `arz facts --deploy` and `--since-deploy` anchor ranges on those tags (ARZ-7).
- **Versions.** `arz version` prints a component's next release version under the `semver` or
  `contract` rule, and never creates a tag (ARZ-29); under `semver` it still compares the
  contract and warns about an unmarked breaking change (ARZ-53).
- **Gates.** `arz check-commits` rejects commits, and a pull request title, that are not
  Conventional Commits (ARZ-51); configured OpenAPI files must be committed and load, and a
  breaking change must come from a commit marked breaking (ARZ-52).
- **GitHub Action.** `uses: gautamr/agent-releasez@<commit>` installs a verified arz release and
  the pinned git-cliff and oasdiff, fetches the history the range needs, runs one command and
  gives its result as step outputs, annotations and the job summary (ARZ-14).
- **Releases.** A release workflow builds, attests and publishes the binaries from a `v*` tag, in
  CI only, after the maintainer approves (ARZ-10).
- **Output.** `--format text|json|github` and `--result <path>` on every command; stable exit
  codes; colour only on a terminal and never with `NO_COLOR`.
- **Documentation.** A README, a user guide (ARZ-27), a guide to adopting arz (ARZ-57), the
  Action's reference, CONTRIBUTING.md, SECURITY.md, a code of conduct and issue and pull request
  templates (ARZ-20). The specification is the contract the tests are written from (ARZ-1).
