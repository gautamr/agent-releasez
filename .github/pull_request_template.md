## What and why

<!-- What changes for someone running arz, and why. -->

Task: <!-- ARZ-<n>, or "none" for a small fix -->

## Checks run

- [ ] `mise run rust:ci` passes
- [ ] `mise run alz:check` passes, if `.layer/` changed
- [ ] docs/SPEC.md changed in this pull request if behaviour changed
- [ ] `fixtures/expected/` changed only with a reviewed difference
- [ ] CHANGELOG.md `Unreleased` has a line for anything a user of arz would notice
- [ ] No client or employer names, hostnames, emails, secrets or machine paths, in files or commit messages
