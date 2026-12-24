//! git, reached only through [`Git`]: a capability for one repository.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use arz_core::component::ChangedPaths;
use arz_core::git_output::{self, CommitObject, MINIMUM_GIT, TreeEntry, Unreadable};
use arz_core::{Code, ObjectId, Problem};

use crate::env::EnvSnapshot;
use crate::process::{self, Finished};

/// A tag with whether it is annotated and its message, as git prints them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagRecord {
    /// The name under `refs/tags/`.
    pub name: String,
    /// Whether it is an annotated tag object, not a lightweight tag.
    pub annotated: bool,
    /// The name written inside the tag object; empty for a lightweight tag. A ref can point at
    /// a tag object made for another name.
    pub own_name: String,
    /// Whether the tag object points at a commit directly, not at another tag.
    pub points_at_commit: bool,
    /// The annotation's message; for a lightweight tag, the message of the commit it names.
    pub message: String,
}

/// The right to run git in one repository, found from the working directory. Every command runs
/// at the repository root with the fixed tool environment.
#[derive(Debug, Clone)]
pub struct Git {
    env: EnvSnapshot,
    root: PathBuf,
}

impl Git {
    /// Finds the repository that holds the working directory, after checking git's version.
    ///
    /// # Errors
    ///
    /// git missing or older than 2.34, or a working directory outside a repository.
    pub fn discover(env: &EnvSnapshot) -> Result<Self, Problem> {
        Self::open(env, &env.working_dir)
    }

    /// Finds the repository that holds `dir`, after checking git's version; for a repository
    /// other than the working directory's, such as a board's checkout.
    ///
    /// # Errors
    ///
    /// git missing or older than 2.34, or `dir` outside a repository (`not-a-repository`).
    pub fn open(env: &EnvSnapshot, dir: &Path) -> Result<Self, Problem> {
        let version = process::run(env, "git", &["version"], dir, None)?;
        match git_output::git_version(&version.stdout) {
            Some(found) if found >= MINIMUM_GIT => {}
            _ => {
                return Err(Problem::error(
                    Code::ToolVersion,
                    format!(
                        "arz needs git {}.{} or newer; found {:?}",
                        MINIMUM_GIT.0,
                        MINIMUM_GIT.1,
                        arz_core::untrusted_text(version.stdout.trim_ascii())
                    ),
                ));
            }
        }
        let top = process::run(env, "git", &["rev-parse", "--show-toplevel"], dir, None)?;
        if !top.success {
            return Err(Problem::error(
                Code::NotARepository,
                format!("{} is not inside a git repository", dir.display()),
            ));
        }
        let root = String::from_utf8(top.stdout.trim_ascii_end().to_vec()).map_err(|error| {
            Problem::error(
                Code::PathAccess,
                format!("repository path is not UTF-8: {error}"),
            )
        })?;
        Ok(Self {
            env: env.clone(),
            root: PathBuf::from(root),
        })
    }

    /// The repository root.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    fn run(&self, args: &[&str], stdin: Option<&[u8]>) -> Result<Finished, Problem> {
        process::run(&self.env, "git", args, &self.root, stdin)
    }

    fn output(&self, args: &[&str], stdin: Option<&[u8]>) -> Result<Vec<u8>, Problem> {
        let finished = self.run(args, stdin)?;
        if finished.success {
            Ok(finished.stdout)
        } else {
            Err(process::failed("git", args, &finished))
        }
    }

    /// The commit a revision names, or `None` when it names none.
    ///
    /// # Errors
    ///
    /// git cannot run.
    pub fn resolve_commit(&self, revision: &str) -> Result<Option<ObjectId>, Problem> {
        if revision.contains("@{") {
            return Err(Problem::error(
                Code::RefNotFound,
                format!(
                    "{:?} uses @{{…}}, which resolves from local reflogs or the clock and would differ between machines; give a tag, branch or commit id",
                    arz_core::untrusted_text(revision.as_bytes())
                ),
            ));
        }
        let peeled = format!("{revision}^{{commit}}");
        let finished = self.run(
            &[
                "rev-parse",
                "--verify",
                "--quiet",
                "--end-of-options",
                &peeled,
            ],
            None,
        )?;
        Ok(finished
            .success
            .then(|| ObjectId::parse_bytes(finished.stdout.trim_ascii()))
            .flatten())
    }

    /// The commits reachable from `include` and not from `exclude`: git's `exclude..include`.
    ///
    /// # Errors
    ///
    /// git fails or prints what arz cannot read.
    pub fn rev_list(
        &self,
        include: &ObjectId,
        exclude: &ObjectId,
    ) -> Result<BTreeSet<ObjectId>, Problem> {
        let excluded = format!("^{exclude}");
        let output = self.output(
            &["rev-list", "--end-of-options", include.as_str(), &excluded],
            None,
        )?;
        git_output::object_ids(&output).map_err(internal)
    }

    /// Whether any commit reachable from `commit` touched `path`: the file was committed once,
    /// even if it is gone at `commit` (ARZ-52).
    ///
    /// # Errors
    ///
    /// git fails.
    pub fn ever_had(&self, commit: &ObjectId, path: &str) -> Result<bool, Problem> {
        let output = self.output(
            &[
                "rev-list",
                "-1",
                "--end-of-options",
                commit.as_str(),
                "--",
                path,
            ],
            None,
        )?;
        Ok(!output.trim_ascii().is_empty())
    }

    /// Every commit reachable from any of `tips`.
    ///
    /// # Errors
    ///
    /// git fails or prints what arz cannot read.
    pub fn reachable(&self, tips: &[&ObjectId]) -> Result<BTreeSet<ObjectId>, Problem> {
        let args: Vec<&str> = ["rev-list", "--end-of-options"]
            .into_iter()
            .chain(tips.iter().map(|tip| tip.as_str()))
            .collect();
        let output = self.output(&args, None)?;
        git_output::object_ids(&output).map_err(internal)
    }

    /// The best common ancestors of two commits; empty when the histories share none.
    ///
    /// # Errors
    ///
    /// git fails for another reason or prints what arz cannot read.
    pub fn merge_bases(&self, a: &ObjectId, b: &ObjectId) -> Result<BTreeSet<ObjectId>, Problem> {
        let args = ["merge-base", "--all", a.as_str(), b.as_str()];
        let finished = self.run(&args, None)?;
        // merge-base exits 1 with no output when there is no common ancestor; errors exit 128.
        match (finished.success, finished.code, finished.stdout.is_empty()) {
            (true, _, _) => git_output::object_ids(&finished.stdout).map_err(internal),
            (false, Some(1), true) => Ok(BTreeSet::new()),
            (false, _, _) => Err(process::failed("git", &args, &finished)),
        }
    }

    /// Refuses a repository with a grafts file. git-cliff reads grafts through libgit2 and has no
    /// way to ignore them, so its groups would depend on a local file; grafts are deprecated in
    /// git, and `git replace --convert-graft-file` turns them into replace refs, which arz ignores.
    ///
    /// # Errors
    ///
    /// `grafts-present`, or git failing.
    pub fn refuse_grafts(&self) -> Result<(), Problem> {
        let file = self.output(&["rev-parse", "--git-path", "info/grafts"], None)?;
        let file = self
            .root
            .join(String::from_utf8_lossy(file.trim_ascii_end()).as_ref());
        if std::fs::symlink_metadata(&file).is_ok() {
            return Err(Problem::error(
                Code::GraftsPresent,
                "the repository has a grafts file (.git/info/grafts), which would change how git-cliff sees history; convert it with `git replace --convert-graft-file`",
            ));
        }
        Ok(())
    }

    /// The commits at the shallow boundary; empty for a complete clone.
    ///
    /// # Errors
    ///
    /// git fails, or the shallow file cannot be read.
    pub fn shallow_commits(&self) -> Result<BTreeSet<ObjectId>, Problem> {
        let shallow = self.output(&["rev-parse", "--is-shallow-repository"], None)?;
        if !git_output::is_true(&shallow) {
            return Ok(BTreeSet::new());
        }
        let file = self.output(&["rev-parse", "--git-path", "shallow"], None)?;
        let file = self
            .root
            .join(String::from_utf8_lossy(file.trim_ascii_end()).as_ref());
        let contents = std::fs::read(&file).map_err(|error| {
            Problem::error(
                Code::PathAccess,
                format!("cannot read {}: {error}", file.display()),
            )
        })?;
        git_output::object_ids(&contents).map_err(internal)
    }

    /// The names of the clone's tags that match `glob`, wherever they point, in byte order.
    ///
    /// # Errors
    ///
    /// git fails.
    pub fn tags_matching(&self, glob: &str) -> Result<Vec<String>, Problem> {
        let pattern = format!("refs/tags/{glob}");
        let output = self.output(
            &[
                "for-each-ref",
                "--format=%(refname:strip=2)",
                "--",
                &pattern,
            ],
            None,
        )?;
        Ok(String::from_utf8_lossy(&output)
            .lines()
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect())
    }

    /// The tags under `refs/tags/<prefix>`, each with whether it is annotated and its message.
    ///
    /// # Errors
    ///
    /// git fails.
    pub fn tags_with_messages(&self, prefix: &str) -> Result<Vec<TagRecord>, Problem> {
        let pattern = format!("refs/tags/{prefix}");
        let output = self.output(
            &[
                "for-each-ref",
                "--format=%(refname:strip=2)%00%(objecttype)%00%(tag)%00%(type)%00%(contents)%00",
                "--",
                &pattern,
            ],
            None,
        )?;
        // Each record is five NUL-terminated fields followed by the newline for-each-ref adds;
        // git forbids NUL in ref names and tag messages.
        let text = String::from_utf8_lossy(&output);
        let fields: Vec<&str> = text.split('\0').collect();
        Ok(fields
            .as_chunks::<5>()
            .0
            .iter()
            .map(|[name, kind, own_name, target, message]| TagRecord {
                name: name.trim_start_matches('\n').to_owned(),
                annotated: *kind == "tag",
                own_name: (*own_name).to_owned(),
                points_at_commit: *target == "commit",
                message: (*message).to_owned(),
            })
            .collect())
    }

    /// Whether the remote `name` is configured in this repository.
    ///
    /// # Errors
    ///
    /// git cannot run.
    pub fn remote_exists(&self, name: &str) -> Result<bool, Problem> {
        Ok(self.run(&["remote", "get-url", "--", name], None)?.success)
    }

    /// Whether `refs/tags/<name>` exists.
    ///
    /// # Errors
    ///
    /// git cannot run.
    pub fn tag_exists(&self, name: &str) -> Result<bool, Problem> {
        let reference = format!("refs/tags/{name}");
        Ok(self
            .run(
                &[
                    "rev-parse",
                    "--verify",
                    "--quiet",
                    "--end-of-options",
                    &reference,
                ],
                None,
            )?
            .success)
    }

    /// Creates the annotated tag `name` on `commit` with `message`; never with `--force`, so an
    /// existing tag is never moved. git takes the tagger from the repository's own configuration.
    ///
    /// # Errors
    ///
    /// git fails, for example with no identity configured in the repository (`tool-failed`).
    pub fn create_tag(&self, name: &str, commit: &ObjectId, message: &str) -> Result<(), Problem> {
        let commit = commit.to_string();
        let args = [
            "tag",
            "--annotate",
            "--file=-",
            "--cleanup=verbatim",
            "--",
            name,
            &commit,
        ];
        let finished = self.run(&args, Some(message.as_bytes()))?;
        if finished.success {
            Ok(())
        } else {
            Err(Problem::error(
                Code::ToolFailed,
                format!(
                    "git tag failed: {}. arz runs git with the repository's own configuration only, so set the tagger there (git config user.name …; git config user.email …)",
                    arz_core::untrusted_text(finished.stderr.trim_ascii())
                ),
            ))
        }
    }

    /// Pushes the one tag `name` to `remote`, never forced, so a tag that exists there is never
    /// replaced.
    ///
    /// # Errors
    ///
    /// The push fails; the message says the tag stays local and what write access it needs.
    pub fn push_tag(&self, remote: &str, name: &str) -> Result<(), Problem> {
        let refspec = format!("refs/tags/{name}:refs/tags/{name}");
        let finished = self.run(&["push", "--no-verify", "--", remote, &refspec], None)?;
        if finished.success {
            Ok(())
        } else {
            Err(Problem::error(
                Code::ToolFailed,
                format!(
                    "the tag {name} was created here but not pushed to {remote}: {}. The job that runs arz tag --push needs `contents: write` and the checkout's credentials; or push it yourself with `git push {remote} refs/tags/{name}`",
                    arz_core::untrusted_text(finished.stderr.trim_ascii())
                ),
            ))
        }
    }

    /// Whether the clone has any tag.
    ///
    /// # Errors
    ///
    /// git fails.
    pub fn has_tags(&self) -> Result<bool, Problem> {
        let output = self.output(&["tag", "--list"], None)?;
        Ok(!output.trim_ascii().is_empty())
    }

    /// The committer time and message of each commit.
    ///
    /// # Errors
    ///
    /// git fails or prints what arz cannot read.
    pub fn commit_objects(&self, ids: &BTreeSet<ObjectId>) -> Result<Vec<CommitObject>, Problem> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let output = self.output(&["cat-file", "--batch"], Some(&lines(ids)))?;
        git_output::commit_objects(&output).map_err(internal)
    }

    /// The files each commit changes against its first parent; the empty tree for a root
    /// commit, renames as a deletion and an addition.
    ///
    /// # Errors
    ///
    /// git fails or prints what arz cannot read.
    pub fn changed_paths(
        &self,
        ids: &BTreeSet<ObjectId>,
    ) -> Result<BTreeMap<ObjectId, ChangedPaths>, Problem> {
        if ids.is_empty() {
            return Ok(BTreeMap::new());
        }
        let output = self.output(
            &[
                "diff-tree",
                "--stdin",
                "-r",
                "-z",
                "--raw",
                "--no-renames",
                "--root",
                "--diff-merges=first-parent",
                "--ignore-submodules=none",
            ],
            Some(&lines(ids)),
        )?;
        git_output::changed_paths(&output).map_err(internal)
    }

    /// The files under `dirs` at `commit`, repository-relative, in byte order; names that are
    /// not UTF-8 or hold a line break are left out (`git_output::utf8_paths`).
    ///
    /// # Errors
    ///
    /// git fails.
    pub fn files_at(&self, commit: &ObjectId, dirs: &[String]) -> Result<Vec<String>, Problem> {
        let args: Vec<&str> = [
            "ls-tree",
            "-r",
            "-z",
            "--name-only",
            "--full-tree",
            "--end-of-options",
            commit.as_str(),
            "--",
        ]
        .into_iter()
        .chain(dirs.iter().map(String::as_str))
        .collect();
        let mut files = git_output::utf8_paths(&self.output(&args, None)?);
        files.sort();
        Ok(files)
    }

    /// What `commit` holds at `path`: nothing, a file, or something else (a folder, a symbolic
    /// link, a submodule).
    ///
    /// # Errors
    ///
    /// git fails.
    pub fn entry_at(&self, commit: &ObjectId, path: &str) -> Result<TreeEntry, Problem> {
        let output = self.output(
            &[
                "ls-tree",
                "-z",
                "--full-tree",
                "--end-of-options",
                commit.as_str(),
                "--",
                path,
            ],
            None,
        )?;
        Ok(git_output::tree_entry(&output))
    }

    /// The bytes of each of `paths` at `commit`, in order; `None` for a path that is missing
    /// there or is not a file.
    ///
    /// # Errors
    ///
    /// git fails or prints what arz cannot read.
    pub fn files_content_at(
        &self,
        commit: &ObjectId,
        paths: &[String],
    ) -> Result<Vec<Option<Vec<u8>>>, Problem> {
        if paths.is_empty() {
            return Ok(Vec::new());
        }
        let requests: Vec<u8> = paths
            .iter()
            .flat_map(|path| format!("{commit}:{path}\n").into_bytes())
            .collect();
        let output = self.output(&["cat-file", "--batch"], Some(&requests))?;
        let blobs = git_output::blobs(&output).map_err(internal)?;
        if blobs.len() == paths.len() {
            Ok(blobs)
        } else {
            Err(internal(Unreadable(format!(
                "cat-file answered {} of {} requests",
                blobs.len(),
                paths.len()
            ))))
        }
    }

    /// The files under `dir` present at `to` and absent at `base` (the empty tree when `None`),
    /// renames counted as additions (SPEC §4.1).
    ///
    /// # Errors
    ///
    /// git fails.
    pub fn added_between(
        &self,
        base: Option<&ObjectId>,
        to: &ObjectId,
        dir: &str,
    ) -> Result<BTreeSet<String>, Problem> {
        let base = match base {
            Some(base) => base.clone(),
            None => self.empty_tree()?,
        };
        let output = self.output(
            &[
                "diff-tree",
                "-r",
                "-z",
                "--name-only",
                "--no-renames",
                "--diff-filter=A",
                "--end-of-options",
                base.as_str(),
                to.as_str(),
                "--",
                dir,
            ],
            None,
        )?;
        Ok(git_output::utf8_paths(&output).into_iter().collect())
    }

    /// The files under `dir` each commit adds against its first parent (the empty tree for a
    /// root commit); a commit that adds none is absent.
    ///
    /// # Errors
    ///
    /// git fails or prints what arz cannot read.
    pub fn added_by_commit(
        &self,
        ids: &BTreeSet<ObjectId>,
        dir: &str,
    ) -> Result<BTreeMap<ObjectId, ChangedPaths>, Problem> {
        if ids.is_empty() {
            return Ok(BTreeMap::new());
        }
        let output = self.output(
            &[
                "diff-tree",
                "--stdin",
                "-r",
                "-z",
                "--raw",
                "--no-renames",
                "--root",
                "--diff-merges=first-parent",
                "--diff-filter=A",
                "--",
                dir,
            ],
            Some(&lines(ids)),
        )?;
        git_output::changed_paths(&output).map_err(internal)
    }

    /// The nearest tag matching `glob` on the first-parent history of `revision`, the revision
    /// included (git's `describe --tags --first-parent --abbrev=0 --match`), or `None` when there
    /// is none. Following first parents only keeps a release tagged on a merged side branch (a
    /// hotfix) from being taken for the main line's latest release.
    ///
    /// # Errors
    ///
    /// git fails for another reason.
    pub fn nearest_tag(&self, revision: &str, glob: &str) -> Result<Option<String>, Problem> {
        let args = [
            "describe",
            "--tags",
            "--first-parent",
            "--abbrev=0",
            "--match",
            glob,
            "--end-of-options",
            revision,
        ];
        let finished = self.run(&args, None)?;
        if finished.success {
            let name = String::from_utf8(finished.stdout.trim_ascii_end().to_vec())
                .map_err(|error| internal(Unreadable(format!("describe printed {error}"))))?;
            Ok(Some(name))
        } else if finished.code == Some(128) {
            // No tag matches, or the revision does not resolve (a root commit's parent).
            Ok(None)
        } else {
            Err(process::failed("git", &args, &finished))
        }
    }

    /// The id of the empty tree in this repository's object format.
    fn empty_tree(&self) -> Result<ObjectId, Problem> {
        let output = self.output(&["hash-object", "-t", "tree", "--stdin"], Some(b""))?;
        ObjectId::parse_bytes(output.trim_ascii())
            .ok_or_else(|| internal(Unreadable("hash-object printed no object id".to_owned())))
    }

    /// The git blob id of `bytes`, in this repository's object format.
    ///
    /// # Errors
    ///
    /// git fails or prints what arz cannot read.
    pub fn hash_blob(&self, bytes: &[u8]) -> Result<ObjectId, Problem> {
        let output = self.output(&["hash-object", "--stdin"], Some(bytes))?;
        ObjectId::parse_bytes(output.trim_ascii())
            .ok_or_else(|| internal(Unreadable("hash-object printed no object id".to_owned())))
    }
}

fn lines(ids: &BTreeSet<ObjectId>) -> Vec<u8> {
    ids.iter()
        .flat_map(|id| id.as_str().bytes().chain(std::iter::once(b'\n')))
        .collect()
}

pub(crate) fn internal(unreadable: Unreadable) -> Problem {
    Problem::error(Code::Internal, unreadable.0)
}
