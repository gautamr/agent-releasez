//! Command tests for `arz check-commits` and the unconventional-commit warning (ARZ-51).
//!
//! git-cliff must be on `PATH` at the pinned version for the facts test: `mise run test`
//! provides it.

#[cfg(test)]
#[expect(
    clippy::disallowed_methods,
    reason = "command tests build fixture repositories and read the files arz writes"
)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU32, Ordering};

    use assert_cmd::Command;
    use assert_cmd::cargo::cargo_bin_cmd;

    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let dir = std::env::temp_dir().join(format!(
                "arz-commits-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            let _stale = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ignored = std::fs::remove_dir_all(&self.0);
        }
    }

    fn git(repo: &Path, args: &[&str]) -> String {
        let output = Command::new("git")
            .current_dir(repo)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "Fixture")
            .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
            .env("GIT_COMMITTER_NAME", "Fixture")
            .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "git {args:?}: {output:?}");
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    fn commit(repo: &Path, file: &str, message: &str) -> String {
        std::fs::write(repo.join(file), message).unwrap();
        git(repo, &["add", "-A"]);
        git(repo, &["commit", "-q", "-m", message]);
        git(repo, &["rev-parse", "HEAD"])
    }

    /// base: v1.0.0; then a proper commit, an improper one with an escape sequence, a side
    /// branch merged with git's message, and git's revert of the proper commit.
    fn repo() -> (TestDir, PathBuf, String, String) {
        let dir = TestDir::new();
        let repo = dir.0.join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        git(&repo, &["init", "-q", "-b", "main"]);
        std::fs::write(repo.join(".arz.toml"), "version = 1\n").unwrap();
        commit(&repo, "a.txt", "feat: first");
        git(&repo, &["tag", "v1.0.0"]);
        let good = commit(&repo, "b.txt", "fix(api): handle an empty list");
        let bad = commit(&repo, "c.txt", "update stuff \u{1b}[31mred");
        git(&repo, &["switch", "-q", "-c", "side", "v1.0.0"]);
        commit(&repo, "d.txt", "docs: side note");
        git(&repo, &["switch", "-q", "main"]);
        git(&repo, &["merge", "-q", "--no-ff", "--no-edit", "side"]);
        git(&repo, &["switch", "-q", "-c", "other", "v1.0.0"]);
        commit(&repo, "e.txt", "docs: other note");
        git(&repo, &["switch", "-q", "main"]);
        git(
            &repo,
            &["merge", "-q", "--no-ff", "-m", "update the merge", "other"],
        );
        let merge = git(&repo, &["rev-parse", "HEAD"]);
        git(&repo, &["revert", "--no-edit", &good]);
        (dir, repo, bad, merge)
    }

    fn arz(repo: &Path, args: &[&str]) -> std::process::Output {
        let mut command: Command = cargo_bin_cmd!("arz");
        command.current_dir(repo).write_stdin("").args(args);
        command.output().unwrap()
    }

    fn stderr(output: &std::process::Output) -> String {
        String::from_utf8_lossy(&output.stderr).into_owned()
    }

    // AC #1 and #2: arz check-commits rejects each commit of the range that is not a
    // Conventional Commit, naming it, and passes merges and git's revert subject; it needs no
    // configuration and writes nothing.
    #[test]
    fn check_commits_rejects_each_unconventional_commit() {
        let (_dir, repo, bad, merge) = repo();
        std::fs::remove_file(repo.join(".arz.toml")).unwrap();
        let before = git(&repo, &["status", "--porcelain", "--untracked-files=all"]);
        let output = arz(&repo, &["check-commits", "--from-ref", "v1.0.0"]);
        assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
        let text = stderr(&output);
        assert_eq!(
            text.matches("error[unconventional-commit]").count(),
            2,
            "{text}"
        );
        assert!(text.contains(bad.get(..12).unwrap()), "{text}");
        assert!(text.contains("update stuff"), "{text}");
        // A merge passes only with the message git writes (the ARZ-51 security review).
        assert!(text.contains(merge.get(..12).unwrap()), "{text}");
        assert!(!text.contains('\u{1b}'), "{text}");
        assert!(text.contains("reword it before it merges"), "{text}");
        assert_eq!(String::from_utf8_lossy(&output.stdout), "");
        assert_eq!(
            git(&repo, &["status", "--porcelain", "--untracked-files=all"]),
            before
        );

        let output = arz(
            &repo,
            &["check-commits", "--from-ref", "HEAD~1", "--format", "json"],
        );
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(result["command"], "check-commits");
        assert_eq!(result["outcome"], "success");
    }

    // AC #2: a pull request title, which a squash merge commits with, is checked with --message;
    // with neither a range nor a message it is a usage error.
    #[test]
    fn a_message_is_checked_on_its_own() {
        let (_dir, repo, _, _) = repo();
        let output = arz(
            &repo,
            &["check-commits", "--message", "feat(api): add items"],
        );
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let output = arz(
            &repo,
            &[
                "check-commits",
                "--message",
                "Feature/items",
                "--message",
                "fix: b",
            ],
        );
        assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
        assert!(stderr(&output).contains("\"Feature/items\" is not a Conventional Commit"));
        assert_eq!(stderr(&output).matches("error[").count(), 1);
        let output = arz(&repo, &["check-commits"]);
        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    }

    // AC #1: once history, an unconventional commit is a warning in the facts, which are still
    // written (exit 0), since a commit on the main line is never reworded.
    #[test]
    fn facts_warn_about_an_unconventional_commit_and_are_still_written() {
        let (_dir, repo, bad, _) = repo();
        let output = arz(
            &repo,
            &["facts", "--from-ref", "v1.0.0", "--to-ref", "HEAD"],
        );
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let text = stderr(&output);
        assert_eq!(
            text.matches("warning[unconventional-commit]").count(),
            2,
            "{text}"
        );
        assert!(text.contains(bad.get(..12).unwrap()), "{text}");
        assert!(text.contains("counts it as a patch"), "{text}");

        // arz version warns too.
        std::fs::write(
            repo.join(".arz.toml"),
            "version = 1\n[components.app]\ntags = \"v*\"\n",
        )
        .unwrap();
        let output = arz(&repo, &["version", "--component", "app"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(
            stderr(&output)
                .matches("warning[unconventional-commit]")
                .count(),
            2
        );
    }

    // The ARZ-51 reviews: a subject or message cannot forge a workflow command, a rollback range
    // is said, and a long history names 20 commits and counts the rest.
    #[test]
    fn hostile_text_stays_on_its_line_and_long_histories_are_counted() {
        let (_dir, repo, _, _) = repo();
        commit(&repo, "f.txt", "x\u{202e}y\u{2028}::error::forged");
        let output = arz(
            &repo,
            &[
                "check-commits",
                "--from-ref",
                "HEAD~1",
                "--message=x\n::error::forged%0A",
                "--format",
                "github",
            ],
        );
        assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        assert_eq!(
            stdout.lines().filter(|line| line.starts_with("::")).count(),
            2,
            "{stdout}"
        );
        // Workflow commands start a line; the forged one stays inside a quoted subject.
        assert!(
            stdout
                .lines()
                .all(|line| !line.starts_with("::error::forged")),
            "{stdout}"
        );
        assert_eq!(stdout.lines().count(), 3, "{stdout}");
        assert!(!stdout.contains(['\u{202e}', '\u{2028}']), "{stdout}");

        let output = arz(
            &repo,
            &["check-commits", "--from-ref", "HEAD", "--to-ref", "HEAD~1"],
        );
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert!(
            stderr(&output).contains("warning[rollback-range]"),
            "{}",
            stderr(&output)
        );

        let base = git(&repo, &["rev-parse", "HEAD"]);
        for n in 0..25 {
            commit(&repo, "g.txt", &format!("wip {n}"));
        }
        let output = arz(&repo, &["check-commits", "--from-ref", &base]);
        assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
        let text = stderr(&output);
        assert_eq!(
            text.matches("error[unconventional-commit]").count(),
            21,
            "{text}"
        );
        assert!(text.contains("5 more commit(s)"), "{text}");
    }
}
