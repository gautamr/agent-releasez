#!/bin/sh
# Usage: check-environment.sh <owner/repo> <environment>
# Succeeds only if the GitHub environment exists and has a protection rule that names at least one
# reviewer. Needs `gh` and GH_TOKEN; the workflow token is enough, because reading an environment
# needs only read access to the repository.
#
# Why: a job that names an environment that does not exist creates it, with no protection rules
# (GitHub documentation, "Managing environments for deployment"). Without this check, a release
# tag pushed before the owner set up the `release` environment would publish without anyone's
# approval. The release workflow runs this check first, before it builds anything (ARZ-10).
set -eu
repo=${1:?usage: check-environment.sh <owner/repo> <environment>}
environment=${2:?missing environment name}

if ! answer=$(gh api "repos/$repo/environments/$environment" \
  --jq '([.protection_rules[]? | (.reviewers // []) | length] | add // 0 | tostring) + " " + (.deployment_branch_policy.custom_branch_policies // false | tostring)' 2>&1); then
  echo "check-environment: cannot read the environment '$environment' of $repo: $reviewers" >&2
  echo "check-environment: create it with a required reviewer before releasing (CONTRIBUTING.md, Releases)" >&2
  exit 1
fi
reviewers=${answer%% *}
custom=${answer#* }
case "$reviewers" in
  '' | *[!0-9]*)
    echo "check-environment: unexpected answer from the GitHub API" >&2
    exit 1
    ;;
esac
if [ "$reviewers" -lt 1 ]; then
  echo "check-environment: the environment '$environment' has no required reviewers; add one" >&2
  exit 1
fi
# Only refs the owner chose (the v* tags) may deploy to it, so a workflow on another branch cannot
# even ask for the approval (the ARZ-10 security review).
if [ "$custom" != true ]; then
  echo "check-environment: the environment '$environment' lets every branch deploy; limit it to the v* tags (Deployment branches and tags)" >&2
  exit 1
fi
echo "check-environment: '$environment' has $reviewers required reviewer(s) and is limited to chosen tags"
