# Helpers for the fixture repositories. Every commit gets a fixed identity and a fixed time one
# hour after the previous one, and git ignores the user's and the system's configuration, so a
# fixture has the same commit ids on every machine and in CI.

export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null LC_ALL=C TZ=UTC
export GIT_AUTHOR_NAME=Fixture GIT_AUTHOR_EMAIL=fixture@example.invalid
export GIT_COMMITTER_NAME=Fixture GIT_COMMITTER_EMAIL=fixture@example.invalid
tick=1767225600 # 2026-01-01T00:00:00Z

init() {
  git init -q -b main "$1"
  cd "$1"
}

next_time() {
  tick=$((tick + 3600))
  export GIT_AUTHOR_DATE="@$tick +0000" GIT_COMMITTER_DATE="@$tick +0000"
}

# write <path> <content>: write a file and stage it.
write() {
  mkdir -p "$(dirname "$1")"
  printf '%s\n' "$2" >"$1"
  git add "$1"
}

# commit <message>: commit what is staged, or an empty commit.
commit() {
  next_time
  git commit -q --allow-empty -m "$1"
}

# merge <branch> <message>: a merge commit, never a fast-forward.
merge() {
  next_time
  git merge -q --no-ff -m "$2" "$1"
}

# tag <name>: an annotated tag on HEAD.
tag() {
  next_time
  git tag -a "$1" -m "$1"
}
