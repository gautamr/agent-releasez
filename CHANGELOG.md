# Changelog

All notable changes to this project are recorded here, in the format of
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). The project follows
[Semantic Versioning](https://semver.org/).

## Unreleased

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
