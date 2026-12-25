# The arz GitHub Action

`gautamr/agent-releasez` is also a GitHub Action (`action.yml` at the repository root). It installs
a verified arz release and the pinned git-cliff and oasdiff, makes sure the checkout has the
history and tags the range needs, runs one arz command, and hands the result to the workflow: step
outputs, one annotation per problem, and a job summary with every problem and each note written.
It adds no behaviour of its own: the facts and notes it writes are byte for byte those of arz on
a terminal for the same refs (docs/SPEC.md §7).

```yaml
- uses: actions/checkout@<sha> # fetch-depth: 0 saves the Action a fetch
  with:
    fetch-depth: 0
    persist-credentials: false
- uses: gautamr/agent-releasez@<commit of the release> # v0.1.0
  with:
    command: facts
    args: |
      --component
      api
      --since-release
```

Pin the Action to the full commit of a release you have reviewed, with the version in a comment.
Two complete workflows to copy:

- [docs/examples/pull-request.yml](examples/pull-request.yml): every commit and the title are
  Conventional Commits and a breaking OpenAPI change is marked breaking (`check-commits`), then
  the release delta of the pull request, its notes checked, shown in the job summary and uploaded.
- [docs/examples/deploy.yml](examples/deploy.yml): after a confirmed deploy, the deploy tag on the
  deployed commit (`tag --push`), then the notes of what reached production.

## Inputs

| Input | Default | Meaning |
| --- | --- | --- |
| `command` | required | `facts`, `render`, `check`, `check-commits`, `prompt`, `version`, `tag`, `write` or `schema` |
| `args` | empty | The command's arguments, **one per line**. Each line is one argument, never split or expanded by a shell, so a value with spaces or shell text is safe. The Action adds `--format github` and `--result`; setting either here is refused. |
| `notes` | empty | For `check`: the notes as a JSON array of paths, such as `${{ steps.render.outputs.written }}`; added after `args`. |
| `version` | the release of the Action's commit | The arz release to install, such as `0.1.0`. |
| `binary` | empty | An arz binary to use instead of a release, for a build of your own. It is not verified: you vouch for it. |
| `working-directory` | `.` | The checkout to run in. |
| `fetch-history` | `true` | Deepen a shallow checkout with its tags, or fetch the tags of a checkout that has none. |
| `token` | `github.token` | Used by `gh attestation verify`, and by git for the history fetch only (as a masked header, never stored in `.git/config`). |

## Outputs

| Output | Meaning |
| --- | --- |
| `exit-code` | arz's exit code: 0 done, 1 rejected, 2 usage, 3 surroundings, 4 refused, 5 internal |
| `outcome` | `success`, `rejected`, `usage`, `surroundings`, `refused` or `internal` |
| `result` | The path of the JSON result (docs/SPEC.md §7.2), for anything the outputs leave out |
| `written` | The files arz wrote, a JSON array of paths relative to the working directory: `fromJSON(steps.<id>.outputs.written)[0]` is the facts file of a `facts` step |
| `version` | For `version`: the next version; empty when there is nothing to release |
| `tag` | For `version`: the next release tag; empty when there is nothing to release |

The step fails with arz's exit code, so a rejected note or commit stops the job. GitHub shows at
most ten annotations of each kind per step; the job summary lists every problem.

## What it verifies

Nothing it downloads runs before it is verified, and a download that fails a check is deleted:

- **arz**: the archive for the runner must match the release's `SHA256SUMS`, and its build
  provenance attestation must verify with
  `gh attestation verify --repo gautamr/agent-releasez --signer-workflow gautamr/agent-releasez/.github/workflows/release.yml --source-ref refs/tags/v<version> --deny-self-hosted-runners`:
  it was built by this repository's release workflow from that tag on a GitHub-hosted runner.
  When you pin the Action to a commit and leave `version` empty, the build must also come from
  that very commit (`--source-digest`), so a tag put on another commit cannot hand you a build.
  The release repository and download location are fixed in the Action; no environment variable
  of your workflow can change them.
  The installed binary must then print `arz <version>`.
- **git-cliff 2.14.2 and oasdiff 1.38.0**: each archive must match the SHA-256 pinned in
  `scripts/action/versions.sh`, which records the digests GitHub lists for those release assets.
  A test checks the versions are those mise.toml and arz itself pin.

Runners: Linux x86_64 and arm64, and macOS arm64. Others fail with a message before downloading.

## Permissions

The Action asks for none of its own. Give the job `contents: read`. Only `tag --push` writes: give
that job `contents: write`, and set the tagger and the push credential in the repository's git
configuration in an earlier step, since arz runs git with the repository's own configuration only
(see the deploy example), then remove it again right after the tag step. A pull request from a
fork gets a read-only token, which is all the other commands need.

## History

arz needs the commits and tags of the range. With `fetch-history: true` (the default) a shallow
checkout is deepened with its tags; when that fails, the step fails with exit 3 and the fix:
check out with `actions/checkout` and `fetch-depth: 0`, which is also faster.
