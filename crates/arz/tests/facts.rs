//! Command tests for `arz facts` on the fixture repositories (fixtures/README.md).
//!
//! git-cliff must be on `PATH` at the pinned version: `mise run test` provides it.

#[cfg(test)]
#[expect(
    clippy::disallowed_methods,
    reason = "command tests build fixture repositories, read the files arz writes and set PATH"
)]
mod tests {
    use std::ffi::OsString;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU32, Ordering};

    use assert_cmd::Command;
    use assert_cmd::cargo::cargo_bin_cmd;
    use serde_json::Value;

    const SINGLE_FACTS: &str = "release-notes/default/c155d56a77b0..3af1708333ef/facts.json";

    /// A new folder under the system's temporary folder, removed when dropped.
    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let dir = std::env::temp_dir().join(format!(
                "arz-test-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            let _stale = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ignored = std::fs::remove_dir_all(&self.0);
        }
    }
    fn workspace() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// Builds a fixture repository in a new temporary directory.
    fn fixture(name: &str) -> (TestDir, PathBuf) {
        let dir = TestDir::new();
        let repo = dir.path().join(name);
        Command::new("sh")
            .arg(workspace().join(format!("fixtures/repos/{name}.sh")))
            .arg(&repo)
            .assert()
            .success();
        (dir, repo)
    }

    fn git(repo: &Path, args: &[&str]) -> String {
        let output = Command::new("git")
            .current_dir(repo)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "git {args:?}: {output:?}");
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    fn arz(repo: &Path) -> Command {
        let mut command: Command = cargo_bin_cmd!("arz");
        command.current_dir(repo).arg("facts");
        command
    }

    fn expected(name: &str) -> Vec<u8> {
        std::fs::read(workspace().join("fixtures/expected").join(name)).unwrap()
    }

    fn json(path: &Path) -> Value {
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
    }

    fn stderr(output: &std::process::Output) -> String {
        String::from_utf8_lossy(&output.stderr).into_owned()
    }

    // AC #1 and #10: a repository without .arz.toml is one component, `default`.
    #[test]
    fn a_single_repository_writes_the_expected_facts() {
        let (_dir, repo) = fixture("single");
        arz(&repo)
            .args(["--from-ref", "v1.0.0", "--to-ref", "v1.1.0"])
            .assert()
            .success()
            .stdout(format!("{SINGLE_FACTS}\n"))
            .stderr("");
        assert_eq!(
            std::fs::read(repo.join(SINGLE_FACTS)).unwrap(),
            expected("single-v1.0.0..v1.1.0.json")
        );
    }

    // AC #1: each component takes the commits that change a file under its prefix.
    #[test]
    fn a_monorepo_writes_the_expected_facts_per_component() {
        let (_dir, repo) = fixture("monorepo");
        for component in ["api", "web"] {
            let written =
                format!("release-notes/{component}/c3dfd7324edc..59999c31695d/facts.json");
            arz(&repo)
                .args([
                    "--component",
                    component,
                    "--from-ref",
                    "start",
                    "--to-ref",
                    "end",
                ])
                .assert()
                .success()
                .stdout(format!("{written}\n"));
            assert_eq!(
                std::fs::read(repo.join(&written)).unwrap(),
                expected(&format!("monorepo-{component}-start..end.json")),
                "{component}"
            );
        }
    }

    #[test]
    fn several_components_need_a_component_flag() {
        let (_dir, repo) = fixture("monorepo");
        let output = arz(&repo)
            .args(["--from-ref", "start", "--to-ref", "end"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(stderr(&output).contains("error[component-unknown]"));
        assert!(stderr(&output).contains("(api, web)"));
    }

    // AC #2: the same refs give the same bytes, in the same clone and in another one.
    #[test]
    fn two_runs_give_byte_identical_facts() {
        let (dir, repo) = fixture("single");
        let args = ["--from-ref", "v1.0.0", "--to-ref", "v1.1.0"];
        arz(&repo).args(args).assert().success();
        let first = std::fs::read(repo.join(SINGLE_FACTS)).unwrap();
        std::fs::remove_file(repo.join(SINGLE_FACTS)).unwrap();
        arz(&repo).args(args).assert().success();
        assert_eq!(std::fs::read(repo.join(SINGLE_FACTS)).unwrap(), first);

        let clone = dir.path().join("elsewhere");
        git(
            dir.path(),
            &["clone", "-q", repo.to_str().unwrap(), "elsewhere"],
        );
        arz(&clone).args(args).assert().success();
        assert_eq!(std::fs::read(clone.join(SINGLE_FACTS)).unwrap(), first);
    }

    // AC #4: a from-ref that is not an ancestor of the to-ref is reported, never resolved away.
    #[test]
    fn a_diverged_range_is_reported_with_its_merge_base() {
        let (_dir, repo) = fixture("single");
        let output = arz(&repo)
            .args(["--from-ref", "rebased", "--to-ref", "v1.1.0"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0));
        assert!(stderr(&output).contains("warning[diverged-range]"));
        let written = String::from_utf8(output.stdout).unwrap();
        let facts = json(&repo.join(written.trim()));
        assert_eq!(facts["range"]["shape"], "diverged");
        assert_eq!(
            facts["range"]["merge_base"],
            git(&repo, &["rev-parse", "v1.0.0^{commit}"])
        );
        assert_eq!(facts["range"]["dropped"], 1);
        assert_eq!(
            facts["kinds"]["commits"]["items"].as_array().unwrap().len(),
            8
        );
    }

    #[test]
    fn a_rollback_has_no_commits_and_counts_the_dropped_ones() {
        let (_dir, repo) = fixture("single");
        let output = arz(&repo)
            .args(["--from-ref", "v1.1.0", "--to-ref", "v1.0.0"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0));
        assert!(stderr(&output).contains("warning[rollback-range]"));
        let written = String::from_utf8(output.stdout).unwrap();
        let facts = json(&repo.join(written.trim()));
        assert_eq!(facts["range"]["shape"], "rollback");
        assert_eq!(facts["range"]["merge_base"], Value::Null);
        assert_eq!(facts["range"]["dropped"], 8);
        assert_eq!(facts["kinds"]["commits"]["items"], Value::Array(Vec::new()));
        // git-cliff did not run, so the facts do not name it.
        assert_eq!(facts["tools"], serde_json::json!({}));
    }

    // AC #7: a shallow or tagless clone fails with exit 3 and the fix, never a shorter range.
    #[test]
    fn a_shallow_clone_missing_the_from_ref_names_the_fix() {
        let (dir, repo) = fixture("single");
        let url = format!("file://{}", repo.display());
        git(
            dir.path(),
            &["clone", "-q", "--depth", "1", &url, "shallow"],
        );
        let output = arz(&dir.path().join("shallow"))
            .args(["--from-ref", "v1.0.0", "--to-ref", "HEAD"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(3));
        assert!(stderr(&output).contains("error[shallow-history]"));
        assert!(stderr(&output).contains("fetch-depth: 0"));
    }

    #[test]
    fn a_walk_across_the_shallow_boundary_is_refused_even_when_both_ends_resolve() {
        let (dir, repo) = fixture("single");
        let url = format!("file://{}", repo.display());
        git(
            dir.path(),
            &["clone", "-q", "--depth", "2", &url, "shallow"],
        );
        let shallow = dir.path().join("shallow");
        git(
            &shallow,
            &[
                "fetch",
                "-q",
                "--depth",
                "1",
                "origin",
                "refs/tags/v1.0.0:refs/tags/v1.0.0",
            ],
        );
        git(&shallow, &["rev-parse", "--verify", "v1.0.0^{commit}"]);
        let output = arz(&shallow)
            .args(["--from-ref", "v1.0.0", "--to-ref", "HEAD"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
        assert!(stderr(&output).contains("error[shallow-history]"));
    }

    #[test]
    fn a_clone_without_tags_names_the_fetch() {
        let (dir, repo) = fixture("single");
        git(
            dir.path(),
            &[
                "clone",
                "-q",
                "--no-tags",
                repo.to_str().unwrap(),
                "tagless",
            ],
        );
        let output = arz(&dir.path().join("tagless"))
            .args(["--from-ref", "v1.0.0", "--to-ref", "HEAD"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(3));
        assert!(stderr(&output).contains("error[tags-missing]"));
        assert!(stderr(&output).contains("git fetch --tags"));
    }

    #[test]
    fn an_unknown_ref_in_a_complete_clone_is_a_usage_error() {
        let (_dir, repo) = fixture("single");
        let output = arz(&repo)
            .args(["--from-ref", "v0.9.0", "--to-ref", "HEAD"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(stderr(&output).contains("error[ref-not-found]"));
    }

    // AC #8: a runner checks out a detached HEAD.
    #[test]
    fn a_detached_head_resolves_like_its_commit() {
        let (_dir, repo) = fixture("single");
        git(&repo, &["checkout", "-q", "--detach", "v1.1.0"]);
        let output = arz(&repo)
            .args(["--from-ref", "v1.0.0", "--to-ref", "HEAD"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0));
        let facts = json(&repo.join(SINGLE_FACTS));
        let snapshot: Value =
            serde_json::from_slice(&expected("single-v1.0.0..v1.1.0.json")).unwrap();
        assert_eq!(facts["range"]["to"]["ref"], "HEAD");
        assert_eq!(
            facts["range"]["to"]["commit"],
            snapshot["range"]["to"]["commit"]
        );
        assert_eq!(facts["kinds"], snapshot["kinds"]);
    }

    // AC #9: neither the time zone, the locale, the user's or the repository's git
    // configuration, replace refs, nor git-cliff configuration found by git-cliff itself change
    // the facts.
    #[test]
    fn the_facts_do_not_depend_on_the_environment_or_local_configuration() {
        let (dir, repo) = fixture("single");
        let args = ["--from-ref", "v1.0.0", "--to-ref", "v1.1.0"];

        let home = dir.path().join("home");
        let hostile_cliff = "[git]\nfilter_unconventional = true\nfilter_commits = true\ncommit_parsers = [{ message = \"^feat\", group = \"Hostile\" }, { message = \".*\", skip = true }]\n";
        for config_dir in [".config/git-cliff", "Library/Application Support/git-cliff"] {
            std::fs::create_dir_all(home.join(config_dir)).unwrap();
            std::fs::write(home.join(config_dir).join("cliff.toml"), hostile_cliff).unwrap();
        }
        std::fs::write(
            home.join(".gitconfig"),
            "[core]\n\tquotepath = false\n\tabbrev = 7\n[diff]\n\trenames = copies\n\tnoprefix = true\n[log]\n\tshowSignature = true\n[i18n]\n\tlogOutputEncoding = ISO-8859-1\n",
        )
        .unwrap();
        std::fs::write(repo.join("cliff.toml"), hostile_cliff).unwrap();
        for (key, value) in [
            ("core.quotepath", "false"),
            ("diff.renames", "copies"),
            ("diff.noprefix", "true"),
            ("i18n.logOutputEncoding", "ISO-8859-1"),
            ("log.showSignature", "true"),
            ("safe.directory", "*"),
        ] {
            git(&repo, &["config", key, value]);
        }
        // With replace refs honoured, the merge inside the range would become the rebased
        // branch's commit and the range would change completely.
        let merge = git(&repo, &["rev-parse", "v1.1.0~1"]);
        let rewritten = git(&repo, &["rev-parse", "rebased"]);
        git(&repo, &["replace", &merge, &rewritten]);
        assert_eq!(
            git(&repo, &["rev-parse", "v1.1.0~1^{tree}"]),
            git(&repo, &["rev-parse", "rebased^{tree}"])
        );

        let path = std::env::var_os("PATH").unwrap_or_default();
        arz(&repo)
            .args(args)
            .env_clear()
            .env("PATH", &path)
            .env("HOME", &home)
            .env("XDG_CONFIG_HOME", home.join(".config"))
            .env("TZ", "Pacific/Chatham")
            .env("LC_ALL", "de_DE.UTF-8")
            .env("LANG", "ja_JP.UTF-8")
            .env("GIT_DIR", "/nonexistent")
            .env("GIT_CLIFF_CONFIG", repo.join("cliff.toml"))
            .env("GIT_CLIFF__GIT__FILTER_UNCONVENTIONAL", "true")
            .env("NO_COLOR", OsString::new())
            .assert()
            .success();
        assert_eq!(
            std::fs::read(repo.join(SINGLE_FACTS)).unwrap(),
            expected("single-v1.0.0..v1.1.0.json")
        );
    }

    // AC #10: an unknown key is a usage error that names it.
    #[test]
    fn an_unknown_configuration_key_is_a_usage_error_naming_it() {
        let (_dir, repo) = fixture("single");
        std::fs::write(repo.join(".arz.toml"), "version = 1\nouptut = \"notes\"\n").unwrap();
        let output = arz(&repo)
            .args(["--from-ref", "v1.0.0", "--to-ref", "v1.1.0"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(stderr(&output).contains("error[config-invalid]"));
        assert!(stderr(&output).contains("ouptut"));
    }

    #[test]
    fn a_configuration_outside_the_repository_or_missing_is_a_usage_error() {
        let (_dir, repo) = fixture("single");
        for config in ["../elsewhere.toml", "/etc/arz.toml", "missing.toml"] {
            let output = arz(&repo)
                .args([
                    "--from-ref",
                    "v1.0.0",
                    "--to-ref",
                    "v1.1.0",
                    "--config",
                    config,
                ])
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(2), "{config}");
            assert!(
                stderr(&output).contains("error[config-invalid]"),
                "{config}"
            );
        }
    }

    #[test]
    fn a_git_cliff_at_another_version_is_a_problem_with_the_surroundings() {
        let (dir, repo) = fixture("single");
        let bin = dir.path().join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let fake = bin.join("git-cliff");
        std::fs::write(&fake, "#!/bin/sh\necho 'git-cliff 9.9.9'\n").unwrap();
        Command::new("chmod")
            .arg("+x")
            .arg(&fake)
            .assert()
            .success();
        let mut path = OsString::from(&bin);
        path.push(":");
        path.push(std::env::var_os("PATH").unwrap_or_default());
        let output = arz(&repo)
            .args(["--from-ref", "v1.0.0", "--to-ref", "v1.1.0"])
            .env("PATH", path)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(3));
        assert!(stderr(&output).contains("error[tool-version]"));
        assert!(stderr(&output).contains("2.14.2"));
    }
    // AC #7: a clone whose from-ref is shallow but whose to-ref reaches the hidden history by
    // another path would give a longer range; arz refuses it.
    #[test]
    fn a_mixed_depth_clone_is_refused_rather_than_giving_a_longer_range() {
        let (dir, repo) = fixture("single");
        git(&repo, &["tag", "mid", "v1.1.0~3"]);
        let url = format!("file://{}", repo.display());
        git(
            dir.path(),
            &[
                "clone", "-q", "--depth", "1", "--branch", "mid", &url, "mixed",
            ],
        );
        let mixed = dir.path().join("mixed");
        git(
            &mixed,
            &["fetch", "-q", "origin", "main:refs/remotes/origin/main"],
        );
        // The clone's own walk is longer than the true range: the case to refuse.
        let walked = git(&mixed, &["rev-list", "--count", "mid..origin/main"]);
        let truth = git(&repo, &["rev-list", "--count", "mid..main"]);
        assert_ne!(walked, truth);
        let output = arz(&mixed)
            .args(["--from-ref", "mid", "--to-ref", "origin/main"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
        assert!(stderr(&output).contains("error[shallow-history]"));
    }

    // A repository's git-cliff configuration only classifies: an `output` file in it is ignored.
    #[test]
    fn a_cliff_configuration_cannot_redirect_or_drop_commits() {
        let (_dir, repo) = fixture("single");
        std::fs::write(
            repo.join(".arz.toml"),
            "version = 1\ncliff = \"cliff.toml\"\n",
        )
        .unwrap();
        std::fs::write(
            repo.join("cliff.toml"),
            "[changelog]\nbody = \"\"\noutput = \"leak.md\"\n[git]\nfilter_unconventional = true\nfilter_commits = true\ncommit_parsers = [{ message = \"^feat\", group = \"New\" }]\n",
        )
        .unwrap();
        arz(&repo)
            .args(["--from-ref", "v1.0.0", "--to-ref", "v1.1.0"])
            .assert()
            .success();
        assert!(!repo.join("leak.md").exists());
        let facts = json(&repo.join(SINGLE_FACTS));
        let items = facts["kinds"]["commits"]["items"].as_array().unwrap();
        assert_eq!(items.len(), 8);
        let groups: Vec<_> = items.iter().map(|item| item["group"].clone()).collect();
        assert!(groups.contains(&Value::from("New")));
        assert!(groups.contains(&Value::Null));
        assert_eq!(facts["cliff"]["path"], "cliff.toml");
    }

    // Refs that depend on local reflogs or the clock would differ between machines.
    #[test]
    fn reflog_and_time_based_refs_are_refused() {
        let (_dir, repo) = fixture("single");
        for reference in ["main@{1}", "@{yesterday}", "@{upstream}"] {
            let output = arz(&repo)
                .args(["--from-ref", reference, "--to-ref", "v1.1.0"])
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(2), "{reference}");
            assert!(
                stderr(&output).contains("error[ref-not-found]"),
                "{reference}"
            );
        }
    }

    #[test]
    fn a_configuration_that_is_a_symbolic_link_is_refused() {
        let (dir, repo) = fixture("single");
        std::fs::write(dir.path().join("outside.toml"), "version = 1\n").unwrap();
        std::os::unix::fs::symlink(dir.path().join("outside.toml"), repo.join(".arz.toml"))
            .unwrap();
        let output = arz(&repo)
            .args(["--from-ref", "v1.0.0", "--to-ref", "v1.1.0"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(stderr(&output).contains("symbolic link"));
    }
    // git-cliff follows grafts through libgit2, so a repository with them is refused.
    #[test]
    fn a_repository_with_grafts_is_refused() {
        let (_dir, repo) = fixture("single");
        let last = git(&repo, &["rev-parse", "v1.1.0^{commit}"]);
        std::fs::write(repo.join(".git/info/grafts"), format!("{last}\n")).unwrap();
        let output = arz(&repo)
            .args(["--from-ref", "v1.0.0", "--to-ref", "v1.1.0"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(3));
        assert!(stderr(&output).contains("error[grafts-present]"));
        assert!(stderr(&output).contains("git replace --convert-graft-file"));
    }
    #[test]
    fn an_output_folder_through_a_symbolic_link_is_refused() {
        let (dir, repo) = fixture("single");
        std::fs::create_dir_all(dir.path().join("outside")).unwrap();
        std::os::unix::fs::symlink(dir.path().join("outside"), repo.join("notes")).unwrap();
        std::fs::write(
            repo.join(".arz.toml"),
            "version = 1\noutput = \"notes/arz\"\n",
        )
        .unwrap();
        let output = arz(&repo)
            .args(["--from-ref", "v1.0.0", "--to-ref", "v1.1.0"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(stderr(&output).contains("symbolic link"));
        assert!(
            std::fs::read_dir(dir.path().join("outside"))
                .unwrap()
                .next()
                .is_none()
        );
    }
}
