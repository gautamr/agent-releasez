#!/bin/sh
# Usage: release-notes.sh <version>
# Print the notes of the GitHub release for <version>: its CHANGELOG.md section, then how to
# install and verify the release. CHANGELOG.md stays the one place where changes are written. A
# pre-release (a version with `-`) without a section of its own takes the `[Unreleased]` section.
# Print nothing if no section applies; the workflow then lets GitHub generate the notes.
# <version> was validated as semver by check-tag.sh.
set -eu
version=${1:?usage: release-notes.sh <version>}
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
section=$("$here/changelog-section.sh" "$version")
case $version in
  *-*) [ -n "$section" ] || section=$("$here/changelog-section.sh" Unreleased) ;;
esac
[ -n "$section" ] || exit 0
root=$(CDPATH='' cd -- "$here/../.." && pwd)
# The Action is named only when the tagged commit has one.
action=''
if [ -f "$root/action.yml" ]; then
  action="
In GitHub Actions, \`uses: gautamr/agent-releasez@v$version\` installs and verifies it for you."
fi
printf '%s\n' "$section"
cat <<EOF

## Install

With [mise](https://mise.jdx.dev), together with the two tools arz runs:

\`\`\`sh
mise use github:gautamr/agent-releasez@$version git-cliff@2.14.2 github:oasdiff/oasdiff@1.38.0
\`\`\`

Or download the archive for your platform below, unpack it and put \`arz\` on your \`PATH\`.$action

## Verify

Each archive has a SHA-256 sum (\`SHA256SUMS\`) and a GitHub build provenance attestation. Check the
file you downloaded before you unpack it:

\`\`\`sh
sha256sum --check --ignore-missing SHA256SUMS      # on macOS: shasum -a 256 --check --ignore-missing SHA256SUMS
gh attestation verify arz-$version-x86_64-unknown-linux-musl.tar.gz --repo gautamr/agent-releasez \\
  --signer-workflow gautamr/agent-releasez/.github/workflows/release.yml \\
  --source-ref refs/tags/v$version --deny-self-hosted-runners
\`\`\`
EOF
