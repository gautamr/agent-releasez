# Adopting arz in an existing repository

This guide takes a repository that has never used arz to notes on every pull request, a commit
history arz can trust, computed versions and confirmed deploy tags. Each step stands on its own:
stop after any of them and what you have keeps working. Commands are run at the repository root.

Pin the Action to the full commit of a release you have reviewed, written below as
`gautamr/agent-releasez@<commit>` with the version in a comment.

## 1. Install arz and try it on your history

```sh
mise use github:gautamr/agent-releasez@0.1.0 git-cliff@2.14.2 github:oasdiff/oasdiff@1.38.0
facts=$(arz facts --from-ref <an older tag or commit> --to-ref HEAD)
arz render --facts "$facts"
```

mise writes the versions to `mise.toml`, so everyone on the project, and CI, runs the same tools.
Read `$(dirname "$facts")/engineering.md`. Commits that are not Conventional Commits land under
"Other changes"; that is what step 3 fixes for the future. arz writes under `release-notes/`:
commit the notes you want to keep, or add the folder to `.gitignore`.

## 2. Describe your components

Create `.arz.toml`. A single service:

```toml
version = 1
audiences = ["engineering", "stakeholders", "operations"]

[components.app]
path = ""                 # the whole repository
tags = "v*"               # your release tags; the version is what follows the prefix
```

A monorepo has one component per deployable thing, each with its own `path` and tag prefix
(`api-v*`, `web-v*`). A commit belongs to every component whose path it touches.

If you track work on a [Backlog.md](https://github.com/MrLesk/Backlog.md) board, add
`board = { path = "backlog" }`, and name task IDs in commit messages (`feat(api): add export
(SHOP-12)`): the notes then list the tasks with their titles and status.
[docs/usage.md](usage.md#tasks-and-decisions-from-a-board) covers a board in a separate hub
repository.

## 3. Gate commit messages on every pull request

From now on every commit must say what it is. Copy
[examples/pull-request.yml](examples/pull-request.yml) to `.github/workflows/`, keep its
`commits` job, and make that job a required status check of your main branch (Settings, Rules).
Give `.github/workflows/` a code owner and require code owner review, since a pull request runs
its own copy of the workflow.

If you squash-merge, the pull request title becomes the commit, which is why the job checks the
title too. Older commits are never rewritten; only ranges that start after this point are clean.

## 4. Commit your API contract

For a service with an HTTP API, commit its OpenAPI file, even one generated at build time, and
name it:

```toml
[components.api]
openapi = "services/api/openapi.yaml"
```

The pull request gate now also fails when the file is missing or does not load, and when oasdiff
finds a breaking change that no commit of the pull request marks breaking (`feat(api)!: …` or a
`BREAKING CHANGE:` footer). Integrators get their own note of API changes.

## 5. A release delta on every pull request

The `delta` job of the same example writes the facts and notes of the pull request, checks them,
shows them in the job summary and uploads them. Reviewers see what the change will say to each
audience before it merges.

## 6. Versions and release notes

```sh
arz version --component api       # the next version, or exit 1: nothing to release
```

Choose a rule per component: `version_rule = "semver"` (the default, from commit types) or
`"contract"` (from OpenAPI changes only). A release workflow on the main branch can run
`arz version` through the Action, read its `tag` output, create that tag, then write the release
note with `arz facts --release <tag>`. arz never creates release tags itself.
[docs/usage.md](usage.md#the-next-version-of-a-component) covers first releases and shallow clones.

## 7. Deploy tags

Add the environments to the component and tag each confirmed deploy from your deploy workflow, as
[examples/deploy.yml](examples/deploy.yml) does: a tag job that runs only after the deploy job
succeeded, the only job with write access. Then protect `refs/tags/deploy/**` with a tag
ruleset that blocks updates and deletions. Notes of `arz facts --deploy production` may then
say a change is live, and `--since-deploy production` shows what the next deploy brings.

## 8. Optional: prose from a model

`arz write --engine api` drafts each note with a model from the same facts and keeps it only when
it passes `arz check`. It needs `ANTHROPIC_API_KEY` from a secret; everything above works
without it. [docs/usage.md](usage.md#writing-with-a-model) has the details.

## When something goes wrong

Every problem has a code and a fix in
[docs/usage.md](usage.md#when-something-goes-wrong). The most common on CI is
`shallow-history`: check out with `fetch-depth: 0`, or let the Action deepen the clone.
