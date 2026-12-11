//! Command tests for `arz facts` on the fixture repositories (fixtures/README.md).
//!
//! git-cliff must be on `PATH` at the pinned version: `mise run test` provides it.

#[cfg(test)]
#[expect(
    clippy::disallowed_methods,
    reason = "command tests build fixture repositories, read the files arz writes and set PATH"
)]
mod tests {
    use std::collections::BTreeSet;
    use std::ffi::OsString;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU32, Ordering};

    use assert_cmd::Command;
    use assert_cmd::cargo::cargo_bin_cmd;
    use serde_json::Value;

    const SINGLE_FACTS: &str = "release-notes/default/c155d56a77b0..3af1708333ef/facts.json";
    const BOARD_FACTS: &str = "release-notes/default/57e6dcab4169..62e83bf1974a/facts.json";
    const HUB_FACTS: &str = "release-notes/default/636ede67d113..860b786e3b3b/facts.json";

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

    fn with_config(repo: &Path, config: &str) {
        std::fs::write(repo.join(".arz.toml"), config).unwrap();
    }

    fn single_args() -> [&'static str; 4] {
        ["--from-ref", "v1.0.0", "--to-ref", "v1.1.0"]
    }

    // ARZ-3 AC #1: arz schema prints the JSON Schema of the facts file, with its version.
    #[test]
    fn schema_prints_the_reviewed_json_schema() {
        let mut command: Command = cargo_bin_cmd!("arz");
        let output = command.arg("schema").output().unwrap();
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(output.stdout, expected("schema-v1.json"));
        let schema: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(
            schema["$schema"],
            "https://json-schema.org/draft/2020-12/schema"
        );
        assert_eq!(schema["properties"]["schema_version"]["maximum"], 1);
    }

    // ARZ-3 AC #1 and #2: every snapshot is a valid facts file that reads back to itself.
    #[test]
    fn every_snapshot_reads_back_to_the_same_bytes() {
        for name in [
            "single-v1.0.0..v1.1.0.json",
            "monorepo-api-start..end.json",
            "monorepo-web-start..end.json",
        ] {
            let bytes = expected(name);
            let facts =
                arz_core::facts::Facts::parse(std::str::from_utf8(&bytes).unwrap()).unwrap();
            assert_eq!(facts.to_json().unwrap().into_bytes(), bytes, "{name}");
        }
    }

    // ARZ-3 AC #5: a kind that could not be produced appears with its reason, never omitted.
    #[test]
    fn kinds_not_produced_appear_with_their_reason() {
        let (_dir, repo) = fixture("single");
        arz(&repo).args(single_args()).assert().success();
        let facts = json(&repo.join(SINGLE_FACTS));
        let kinds = facts["kinds"].as_object().unwrap();
        let names: Vec<&String> = kinds.keys().collect();
        assert_eq!(
            names,
            [
                "commits",
                "consumers",
                "contract",
                "decisions",
                "migrations",
                "tasks"
            ]
        );
        for kind in ["tasks", "decisions", "migrations", "contract"] {
            assert_eq!(kinds[kind]["status"], "unavailable", "{kind}");
            assert_eq!(kinds[kind]["reason"], "not-configured", "{kind}");
            assert_eq!(kinds[kind]["items"], Value::Array(Vec::new()), "{kind}");
        }
        assert_eq!(kinds["consumers"]["status"], "produced");
        assert!(kinds["consumers"].get("reason").is_none());
    }

    // ARZ-3 AC #5: configuration for a kind this arz cannot build yet is refused, so the
    // facts never say a configured kind was produced or why it was not when that is untrue.
    #[test]
    fn configuration_for_a_kind_not_built_yet_is_a_usage_error() {
        for (config, key, task) in [
            (
                "version = 1\n[components.app]\nopenapi = \"openapi.yaml\"\n",
                "components.app.openapi",
                "ARZ-5",
            ),
            (
                "version = 1\n[components.app]\nmigrations = [\"db/**\"]\n",
                "components.app.migrations",
                "ARZ-5",
            ),
            (
                "version = 1\n[components.app]\n[[components.app.hints]]\nname = \"keys\"\npaths = [\"src/*\"]\naction = \"Add the keys.\"\n",
                "components.app.hints",
                "ARZ-5",
            ),
        ] {
            let (_dir, repo) = fixture("single");
            with_config(&repo, config);
            let output = arz(&repo).args(single_args()).output().unwrap();
            assert_eq!(output.status.code(), Some(2), "{config}");
            let message = stderr(&output);
            assert!(message.contains("error[config-unsupported]"), "{message}");
            assert!(message.contains(key) && message.contains(task), "{message}");
            assert!(!repo.join("release-notes").exists());
        }
    }

    // ARZ-3 AC #6: no absolute path, and every time is a git time written in UTC.
    #[test]
    fn the_facts_hold_no_absolute_path_and_only_utc_git_times() {
        let (dir, repo) = fixture("single");
        arz(&repo)
            .args(single_args())
            .env("TZ", "America/St_Johns")
            .env("LC_ALL", "fr_FR.UTF-8")
            .assert()
            .success();
        let text = std::fs::read_to_string(repo.join(SINGLE_FACTS)).unwrap();
        assert!(!text.contains(dir.path().to_str().unwrap()));
        assert!(!text.contains(&std::env::temp_dir().display().to_string()));
        let facts: Value = serde_json::from_str(&text).unwrap();
        let times: Vec<&str> = facts["kinds"]["commits"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["committed_at"].as_str().unwrap())
            .collect();
        assert_eq!(times.len(), 8);
        for time in &times {
            assert_eq!(time.len(), 20, "{time}");
            assert!(time.ends_with('Z') && time.as_bytes()[10] == b'T', "{time}");
        }
        // The fixture's commit times, not the clock: the snapshot was written days earlier.
        assert_eq!(text.into_bytes(), expected("single-v1.0.0..v1.1.0.json"));
    }

    // ARZ-3 AC #7: --format json prints one machine-readable result and nothing on stderr.
    #[test]
    fn format_json_prints_the_result_of_the_run() {
        let (_dir, repo) = fixture("single");
        let output = arz(&repo)
            .args(single_args())
            .args(["--format", "json"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0));
        assert!(output.stderr.is_empty(), "{}", stderr(&output));
        let result: Value = serde_json::from_slice(&output.stdout).unwrap();
        let keys: Vec<&String> = result.as_object().unwrap().keys().collect();
        assert_eq!(keys.len(), 8);
        assert_eq!(result["result_version"], 1);
        assert_eq!(result["command"], "facts");
        assert_eq!(result["outcome"], "success");
        assert_eq!(result["exit_code"], 0);
        assert_eq!(result["written"], serde_json::json!([SINGLE_FACTS]));
        assert_eq!(result["counts"]["commits"], 8);
        assert_eq!(result["counts"]["tasks"], 0);
        assert_eq!(
            result["unavailable"],
            serde_json::json!([
                { "kind": "tasks", "reason": "not-configured" },
                { "kind": "decisions", "reason": "not-configured" },
                { "kind": "migrations", "reason": "not-configured" },
                { "kind": "contract", "reason": "not-configured" }
            ])
        );
        assert_eq!(result["problems"], serde_json::json!([]));
        // The counts keep the kind order of SPEC §4.2.
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(text.find("\"commits\": 8").unwrap() < text.find("\"tasks\": 0").unwrap());
    }

    // ARZ-3 AC #8: --result writes the JSON result whatever --format is, failures included.
    #[test]
    fn result_writes_the_json_result_whatever_the_format() {
        let (_dir, repo) = fixture("single");
        let output = arz(&repo)
            .args(single_args())
            .args(["--result", "out/arz-result.json"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            format!("{SINGLE_FACTS}\n")
        );
        let result = json(&repo.join("out/arz-result.json"));
        assert_eq!(result["outcome"], "success");
        assert_eq!(result["counts"]["commits"], 8);

        let output = arz(&repo)
            .args(["--from-ref", "nope", "--to-ref", "v1.1.0"])
            .args(["--format", "github", "--result", "failed.json"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        let result = json(&repo.join("failed.json"));
        assert_eq!(result["outcome"], "usage");
        assert_eq!(result["exit_code"], 2);
        assert_eq!(result["written"], serde_json::json!([]));
        assert_eq!(result["counts"], serde_json::json!({}));
        assert_eq!(result["problems"][0]["code"], "ref-not-found");
    }

    // SPEC §7.2: the result file is the caller's to place, so an absolute path (the Action's
    // $RUNNER_TEMP) is written as given.
    #[test]
    fn an_absolute_result_path_is_written_as_given() {
        let (dir, repo) = fixture("single");
        let target = dir.path().join("runner-temp/result.json");
        arz(&repo)
            .args(single_args())
            .arg("--result")
            .arg(&target)
            .assert()
            .success();
        assert_eq!(json(&target)["outcome"], "success");
    }

    // ARZ-3 AC #8: a panic is caught, exits 5, and still reports and writes a result. The
    // `debug-panic` command exists only in debug builds, which is what tests run.
    #[cfg(debug_assertions)]
    #[test]
    fn a_panic_exits_5_with_an_internal_result() {
        let dir = TestDir::new();
        let mut command: Command = cargo_bin_cmd!("arz");
        let output = command
            .current_dir(dir.path())
            .args(["debug-panic", "--format", "json", "--result", "result.json"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(5));
        let printed: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(printed["outcome"], "internal");
        assert_eq!(printed["exit_code"], 5);
        assert_eq!(printed["problems"][0]["code"], "internal");
        assert_eq!(json(&dir.path().join("result.json")), printed);
    }

    // SPEC §7.2: --format github prints workflow commands, then the summary line.
    #[test]
    fn format_github_prints_annotations_then_the_summary() {
        let (_dir, repo) = fixture("single");
        arz(&repo)
            .args(single_args())
            .args(["--format", "github"])
            .assert()
            .success()
            .stdout("arz facts: success (exit 0)\n")
            .stderr("");
        let output = arz(&repo)
            .args([
                "--from-ref",
                "rebased",
                "--to-ref",
                "v1.1.0",
                "--format",
                "github",
            ])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0));
        let stdout = String::from_utf8(output.stdout).unwrap();
        let lines: Vec<&str> = stdout.lines().collect();
        assert!(
            lines[0].starts_with("::warning title=arz diverged-range::"),
            "{stdout}"
        );
        assert_eq!(lines[1], "arz facts: success (exit 0)");
    }

    // ARZ-3: commits the configured pushed ref reaches are `pushed`, the others `committed`.
    #[test]
    fn the_pushed_ref_decides_which_commits_are_pushed() {
        let (_dir, repo) = fixture("single");
        let reached = git(&repo, &["rev-parse", "v1.1.0~3"]);
        git(&repo, &["update-ref", "refs/remotes/origin/main", &reached]);
        with_config(
            &repo,
            "version = 1\npushed = \"refs/remotes/origin/main\"\n",
        );
        arz(&repo).args(single_args()).assert().success();
        let written = std::fs::read_dir(repo.join("release-notes/default"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path()
            .join("facts.json");
        let facts = json(&written);
        assert_eq!(facts["range"]["pushed"]["ref"], "refs/remotes/origin/main");
        assert_eq!(facts["range"]["pushed"]["commit"], reached.as_str());
        let pushed: BTreeSet<String> = git(&repo, &["rev-list", &reached, "^v1.0.0"])
            .lines()
            .map(str::to_owned)
            .collect();
        assert_eq!(pushed.len(), 4);
        for item in facts["kinds"]["commits"]["items"].as_array().unwrap() {
            let id = item["id"].as_str().unwrap();
            let expected = if pushed.contains(id) {
                "pushed"
            } else {
                "committed"
            };
            assert_eq!(item["delivery"], expected, "{id}");
        }
    }

    #[test]
    fn a_pushed_ref_that_does_not_resolve_is_a_problem_with_the_surroundings() {
        let (_dir, repo) = fixture("single");
        with_config(
            &repo,
            "version = 1\npushed = \"refs/remotes/origin/main\"\n",
        );
        let output = arz(&repo).args(single_args()).output().unwrap();
        assert_eq!(output.status.code(), Some(3));
        let message = stderr(&output);
        assert!(message.contains("error[pushed-missing]"), "{message}");
        assert!(
            message.contains("git fetch origin +refs/heads/main:refs/remotes/origin/main"),
            "{message}"
        );
    }

    // ARZ-3 AC #3 on real history: facts(a..c) = facts(a..b) ⊕ facts(b..c) for linear ranges.
    #[test]
    fn consecutive_ranges_merge_to_the_facts_of_the_whole_range() {
        use arz_core::fact_set::FactSet;
        use arz_core::facts::Facts;

        let (_dir, repo) = fixture("single");
        let facts_of = |from: &str, to: &str| {
            let output = arz(&repo)
                .args(["--from-ref", from, "--to-ref", to, "--format", "json"])
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(0), "{from}..{to}");
            let result: Value = serde_json::from_slice(&output.stdout).unwrap();
            let path = repo.join(result["written"][0].as_str().unwrap());
            FactSet::of(&Facts::parse(&std::fs::read_to_string(path).unwrap()).unwrap())
        };
        let whole = facts_of("v1.0.0", "v1.1.0");
        let first = facts_of("v1.0.0", "v1.1.0~3");
        let second = facts_of("v1.1.0~3", "v1.1.0");
        assert!(!first.commits().is_empty() && !second.commits().is_empty());
        assert_eq!(first.merge(second), whole);
    }

    fn board_args() -> [&'static str; 4] {
        ["--from-ref", "v1.0.0", "--to-ref", "v1.1.0"]
    }

    // ARZ-4 AC #1, #2, #3 and #4: tasks named in the range's messages with their board text,
    // the decisions the range adds, ids the board lacks kept with on_board false and reported,
    // and board text cleaned of control and format characters.
    #[test]
    fn a_board_in_the_repository_gives_tasks_and_decisions() {
        let (_dir, repo) = fixture("board");
        let output = arz(&repo).args(board_args()).output().unwrap();
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            format!("{BOARD_FACTS}\n")
        );
        let message = stderr(&output);
        for expected in [
            "warning[task-not-on-board]: ARZ-3.1 ",
            "warning[task-not-on-board]: ARZ-99 ",
            "warning[board-file-unreadable]: backlog/tasks/broken.md: no front matter",
        ] {
            assert!(message.contains(expected), "{expected} in {message}");
        }
        assert_eq!(
            std::fs::read(repo.join(BOARD_FACTS)).unwrap(),
            expected("board-v1.0.0..v1.1.0.json")
        );
        let facts = json(&repo.join(BOARD_FACTS));
        let tasks = &facts["kinds"]["tasks"]["items"];
        let ids: Vec<&str> = tasks
            .as_array()
            .unwrap()
            .iter()
            .map(|task| task["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, ["ARZ-1", "ARZ-2", "ARZ-3", "ARZ-3.1", "ARZ-99"]);
        assert_eq!(
            tasks[2]["title"],
            "Third \u{FFFD}[31mred\u{FFFD}[0m and \u{FFFD}reversed"
        );
        assert_eq!(tasks[4]["on_board"], false);
        assert_eq!(tasks[4]["title"], Value::Null);
        let decisions = facts["kinds"]["decisions"]["items"].as_array().unwrap();
        assert_eq!(decisions.len(), 1, "decision-1 was added before the range");
        assert_eq!(decisions[0]["id"], "decision-2");
        assert_eq!(
            decisions[0]["commit"],
            git(&repo, &["rev-parse", "v1.1.0~2"]).as_str()
        );
    }

    // ARZ-4 AC #5: the board is read through git at the to-commit, never from the working tree,
    // so a runner needs nothing beyond the clone; the fixture has no remote at all.
    #[test]
    fn the_board_is_read_at_the_to_commit_not_from_the_working_tree() {
        let (_dir, repo) = fixture("board");
        assert_eq!(git(&repo, &["remote"]), "");
        std::fs::remove_dir_all(repo.join("backlog/completed")).unwrap();
        std::fs::write(
            repo.join("backlog/tasks/arz-1 - First.md"),
            "---\nid: ARZ-1\ntitle: Changed in the working tree\nstatus: To Do\n---\n",
        )
        .unwrap();
        arz(&repo).args(board_args()).assert().success();
        assert_eq!(
            std::fs::read(repo.join(BOARD_FACTS)).unwrap(),
            expected("board-v1.0.0..v1.1.0.json")
        );
    }

    // ARZ-4 AC #6: a board in another repository is read through git from --board-checkout at
    // --board-ref, and the facts record its label, path and commit.
    #[test]
    fn a_hub_board_is_read_from_its_checkout_at_the_board_ref() {
        let (dir, repo) = fixture("hub");
        let hub = dir.path().join("board-hub");
        let output = arz(&repo)
            .args(board_args())
            .args(["--board-checkout", "../board-hub"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert!(
            stderr(&output).contains("warning[decision-not-on-board]: decision-7 "),
            "{}",
            stderr(&output)
        );
        assert_eq!(
            std::fs::read(repo.join(HUB_FACTS)).unwrap(),
            expected("hub-v1.0.0..v1.1.0.json")
        );
        let facts = json(&repo.join(HUB_FACTS));
        assert_eq!(facts["board"]["repository"], "hub");
        assert_eq!(facts["board"]["path"], "backlog");
        assert_eq!(
            facts["board"]["commit"],
            git(&hub, &["rev-parse", "HEAD"]).as_str()
        );
        assert_eq!(facts["kinds"]["tasks"]["items"][0]["id"], "WEB-1");
        assert_eq!(facts["kinds"]["decisions"]["items"][0]["id"], "decision-1");
        assert_eq!(
            facts["kinds"]["decisions"]["items"][0]["commit"],
            Value::Null
        );
        // The same board commit named by a ref, with an absolute checkout path, gives the same
        // bytes.
        arz(&repo)
            .args(board_args())
            .args(["--board-checkout", hub.to_str().unwrap()])
            .args(["--board-ref", "board-start"])
            .assert()
            .success();
        assert_eq!(
            std::fs::read(repo.join(HUB_FACTS)).unwrap(),
            expected("hub-v1.0.0..v1.1.0.json")
        );
    }

    // ARZ-4 AC #7: a hub board without a checkout, or with one that cannot give the board,
    // exits 3 with board-missing and says what to pass.
    #[test]
    fn a_hub_board_without_a_usable_checkout_is_board_missing() {
        let (dir, repo) = fixture("hub");
        let not_a_repository = dir.path().join("empty");
        std::fs::create_dir_all(&not_a_repository).unwrap();
        for (extra, expected) in [
            (vec![], "pass --board-checkout <dir>"),
            (
                vec!["--board-checkout", "../board-hub", "--board-ref", "nope"],
                "--board-ref \"nope\" does not resolve",
            ),
            (
                vec!["--board-checkout", not_a_repository.to_str().unwrap()],
                "is not a git repository",
            ),
            (
                vec!["--board-checkout", "../no-such-hub"],
                "is not a directory",
            ),
            (vec!["--board-checkout", ".arz.toml"], "is not a directory"),
            // A plain folder inside the code's own repository is not taken for the hub.
            (vec!["--board-checkout", "src"], "is not the top of a clone"),
        ] {
            let output = arz(&repo).args(board_args()).args(&extra).output().unwrap();
            assert_eq!(output.status.code(), Some(3), "{extra:?}");
            let message = stderr(&output);
            assert!(message.contains("error[board-missing]"), "{message}");
            assert!(message.contains(expected), "{message}");
            assert!(!repo.join("release-notes").exists());
        }
    }

    // SPEC §4.1: a board path in this repository with no Backlog.md board at the to-commit is a
    // usage error, found before git-cliff is looked for.
    #[test]
    fn a_board_path_without_a_board_is_a_usage_error() {
        let (_dir, repo) = fixture("single");
        with_config(&repo, "version = 1\nboard = { path = \"backlog\" }\n");
        let output = arz(&repo)
            .args(single_args())
            .env("PATH", "/usr/bin:/bin")
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
        let message = stderr(&output);
        assert!(message.contains("error[config-invalid]"), "{message}");
        assert!(
            message.contains("backlog/config.yml is missing"),
            "{message}"
        );
    }

    #[test]
    fn board_flags_without_a_board_in_another_repository_are_a_usage_error() {
        let (_dir, repo) = fixture("board");
        for flag in ["--board-checkout", "--board-ref"] {
            let output = arz(&repo)
                .args(board_args())
                .args([flag, "x"])
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(2), "{flag}");
            let message = stderr(&output);
            assert!(message.contains("error[flag-invalid]"), "{message}");
            assert!(message.contains(flag), "{message}");
        }
    }

    // ARZ-4 and docs/algebra.md: with a board, consecutive ranges still merge to the whole
    // range, and the merged board text is the latest read: ARZ-2 is In Progress at v1.1.0 and
    // Done at v1.2.0, where the second range names it again.
    #[test]
    fn consecutive_ranges_with_a_board_merge_to_the_whole_range() {
        use arz_core::fact_set::FactSet;
        use arz_core::facts::Facts;

        let (_dir, repo) = fixture("board");
        let facts_of = |from: &str, to: &str| {
            let output = arz(&repo)
                .args(["--from-ref", from, "--to-ref", to, "--format", "json"])
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(0), "{from}..{to}");
            let result: Value = serde_json::from_slice(&output.stdout).unwrap();
            let path = repo.join(result["written"][0].as_str().unwrap());
            FactSet::of(&Facts::parse(&std::fs::read_to_string(path).unwrap()).unwrap())
        };
        let whole = facts_of("v1.0.0", "v1.2.0");
        let first = facts_of("v1.0.0", "v1.1.0");
        let second = facts_of("v1.1.0", "v1.2.0");
        let in_progress = first.tasks().into_iter().find(|t| t.id == "ARZ-2").unwrap();
        assert_eq!(in_progress.status.as_deref(), Some("In Progress"));
        // Merged in either order.
        for merged in [first.clone().merge(second.clone()), second.merge(first)] {
            assert_eq!(merged.commits(), whole.commits());
            assert_eq!(merged.tasks(), whole.tasks());
            assert_eq!(merged.decisions(), whole.decisions());
            let done = merged
                .tasks()
                .into_iter()
                .find(|t| t.id == "ARZ-2")
                .unwrap();
            assert_eq!(done.status.as_deref(), Some("Done"));
        }
    }

    fn app_facts(repo: &Path, args: &[&str]) -> (std::process::Output, Option<Value>) {
        let output = arz(repo)
            .args(["--component", "app"])
            .args(args)
            .output()
            .unwrap();
        let written = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        let facts = (!written.is_empty()).then(|| json(&repo.join(written)));
        (output, facts)
    }

    fn summaries(facts: &Value) -> Vec<String> {
        facts["kinds"]["commits"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|commit| commit["summary"].as_str().unwrap().to_owned())
            .collect()
    }

    // ARZ-9 AC #2: --release runs from the previous release, --sprint from the previous sprint's
    // tag, and the facts record each end's tag with source release or sprint.
    #[test]
    fn release_and_sprint_ranges_come_from_tags() {
        let (_dir, repo) = fixture("sprints");
        let (output, facts) = app_facts(&repo, &["--release", "app-v1.1.0"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let facts = facts.unwrap();
        for (end, reference) in [("from", "app-v1.0.0"), ("to", "app-v1.1.0")] {
            assert_eq!(facts["range"][end]["ref"], reference);
            assert_eq!(facts["range"][end]["source"], "release");
        }
        assert_eq!(summaries(&facts), ["add a", "b before midnight"]);
        let (output, facts) = app_facts(&repo, &["--sprint", "2"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let facts = facts.unwrap();
        for (end, reference) in [("from", "sprint/app/1"), ("to", "sprint/app/2")] {
            assert_eq!(facts["range"][end]["ref"], reference);
            assert_eq!(facts["range"][end]["source"], "sprint");
        }
        // A first release takes --from-ref, recorded as a ref.
        let root = git(&repo, &["rev-list", "--max-parents=0", "HEAD"]);
        let (output, facts) = app_facts(&repo, &["--release", "app-v1.0.0", "--from-ref", &root]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(facts.unwrap()["range"]["from"]["source"], "ref");
    }

    // ARZ-9 AC #1: a commit made just before midnight and released just after lands in exactly
    // one sprint's facts, and the sprints' commits are those of their releases.
    #[test]
    fn every_commit_lands_in_exactly_one_sprint() {
        let (_dir, repo) = fixture("sprints");
        let commits_of = |args: &[&str]| {
            let (output, facts) = app_facts(&repo, args);
            assert_eq!(
                output.status.code(),
                Some(0),
                "{args:?}: {}",
                stderr(&output)
            );
            summaries(&facts.unwrap())
        };
        let sprints = [
            commits_of(&["--sprint", "2"]),
            commits_of(&["--sprint", "3"]),
        ];
        // Made before the sprint 2 close was tagged and before midnight, released after the
        // close: sprint 3 holds it, which no date window would give.
        assert!(sprints[1].iter().any(|s| s == "d on a side branch"));
        assert!(!sprints[0].iter().any(|s| s == "d on a side branch"));
        let all: Vec<&String> = sprints.iter().flatten().collect();
        let after_sprint_1 = git(
            &repo,
            &["rev-list", "--count", "sprint/app/1..sprint/app/3"],
        );
        assert_eq!(all.len().to_string(), after_sprint_1);
        assert_eq!(
            all.iter()
                .filter(|summary| summary.as_str() == "b before midnight")
                .count(),
            1
        );
        let releases: Vec<String> = ["app-v1.1.0", "app-v1.2.0"]
            .iter()
            .flat_map(|tag| commits_of(&["--release", tag]))
            .collect();
        assert_eq!(releases, sprints[0]);
        assert_eq!(commits_of(&["--release", "app-v1.3.0"]), sprints[1]);
    }

    #[test]
    fn release_and_sprint_mistakes_say_what_to_do() {
        let (_dir, repo) = fixture("sprints");
        for (args, code, expected) in [
            (
                vec!["--release", "app-v1.0.0"],
                2,
                "is the first release matching \"app-v*\" in this clone",
            ),
            (
                vec!["--release", "other-v1.0.0"],
                2,
                "does not match the release tags of component app",
            ),
            (
                vec!["--sprint", "1"],
                2,
                "git tag -a sprint/app/0 -m sprint/app/0 <commit>",
            ),
            (vec!["--sprint", "0"], 2, "sprint 0 has no sprint before it"),
            (vec!["--release", "app-v9"], 2, "refs/tags/app-v9"),
            (vec!["--sprint", "9"], 2, "refs/tags/sprint/app/8"),
        ] {
            let (output, _) = app_facts(&repo, &args);
            assert_eq!(output.status.code(), Some(code), "{args:?}");
            assert!(
                stderr(&output).contains(expected),
                "{args:?}: {}",
                stderr(&output)
            );
        }
        let (_dir, single) = fixture("single");
        let output = arz(&single).args(["--release", "v1.1.0"]).output().unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(
            stderr(&output).contains("components.default.tags"),
            "{}",
            stderr(&output)
        );
        let output = arz(&single)
            .args(["--release", "v1.1.0", "--to-ref", "v1.1.0"])
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(2),
            "clap refuses --to-ref with --release"
        );
        for conflict in [
            ["--release", "v1.1.0", "--sprint", "2"],
            ["--sprint", "2", "--to-ref", "v1.1.0"],
        ] {
            let output = arz(&single).args(conflict).output().unwrap();
            assert_eq!(output.status.code(), Some(2), "{conflict:?}");
        }
    }

    // SPEC §7.1 on clones a workflow often has: a shallow clone exits 3 with shallow-history,
    // a clone without tags with tags-missing, and a tag outside the glob is a usage error (2)
    // before any of that.
    #[test]
    fn release_and_sprint_in_shallow_and_tagless_clones() {
        let (dir, repo) = fixture("sprints");
        let url = format!("file://{}", repo.display());
        let shallow = dir.path().join("shallow");
        let tagless = dir.path().join("tagless");
        git(
            dir.path(),
            &[
                "clone",
                "-q",
                "--depth",
                "1",
                "--no-single-branch",
                &url,
                shallow.to_str().unwrap(),
            ],
        );
        git(
            dir.path(),
            &["clone", "-q", "--no-tags", &url, tagless.to_str().unwrap()],
        );
        std::fs::copy(repo.join(".arz.toml"), shallow.join(".arz.toml")).unwrap();
        for (clone, args, code, expected) in [
            (
                &shallow,
                vec!["--release", "app-v1.3.0"],
                3,
                "error[shallow-history]",
            ),
            (&shallow, vec!["--sprint", "3"], 3, "error[shallow-history]"),
            (
                &shallow,
                vec!["--release", "other-v1.0.0"],
                2,
                "error[flag-invalid]",
            ),
            (&tagless, vec!["--sprint", "3"], 3, "error[tags-missing]"),
            (
                &tagless,
                vec!["--release", "app-v1.3.0"],
                3,
                "error[tags-missing]",
            ),
        ] {
            let (output, _) = app_facts(clone, &args);
            assert_eq!(
                output.status.code(),
                Some(code),
                "{args:?}: {}",
                stderr(&output)
            );
            assert!(
                stderr(&output).contains(expected),
                "{args:?}: {}",
                stderr(&output)
            );
        }
    }

    // The core's glob matching agrees with git's on the fixture's tags.
    #[test]
    fn release_globs_match_as_git_does() {
        let (_dir, repo) = fixture("sprints");
        let all = git(&repo, &["tag", "--list", "--no-column"]);
        for glob in [
            "app-v*",
            "*",
            "sprint/*",
            "app-v1.[12].0",
            "?pp-v1.?.0",
            "*/app/[!2]",
        ] {
            let listed = git(&repo, &["tag", "--list", "--no-column", glob]);
            let by_git: BTreeSet<&str> = listed
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .collect();
            let by_core: BTreeSet<&str> = all
                .lines()
                .filter(|tag| arz_core::tag_glob::matches(glob, tag))
                .collect();
            assert_eq!(by_core, by_git, "{glob}");
        }
    }

    fn commit_empty(repo: &Path, message: &str) {
        git(
            repo,
            &[
                "-c",
                "user.name=T",
                "-c",
                "user.email=t@t.invalid",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                message,
            ],
        );
    }

    // ARZ-26 AC #1, #2 and #4: --since-release runs from the latest release to HEAD (or the
    // to-ref) at any time; on a release it is empty, and the next release covers the same
    // commits.
    #[test]
    fn since_release_gives_the_unreleased_changes_at_any_time() {
        let (_dir, repo) = fixture("sprints");
        let (output, facts) = app_facts(&repo, &["--since-release"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let facts = facts.unwrap();
        assert_eq!(facts["range"]["from"]["ref"], "app-v1.3.0");
        assert_eq!(facts["range"]["from"]["source"], "release");
        assert_eq!(facts["range"]["to"]["ref"], "HEAD");
        assert_eq!(facts["range"]["to"]["source"], "ref");
        assert_eq!(summaries(&facts), Vec::<String>::new(), "HEAD is a release");

        commit_empty(&repo, "feat: e after the release");
        commit_empty(&repo, "fix: f after the release");
        let (output, facts) = app_facts(&repo, &["--since-release"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        // Both commits may share a second, and then their order follows the commit id.
        let unreleased: BTreeSet<String> = summaries(&facts.unwrap()).into_iter().collect();
        assert_eq!(
            unreleased,
            BTreeSet::from([
                "e after the release".to_owned(),
                "f after the release".to_owned()
            ])
        );

        git(&repo, &["tag", "app-v1.4.0"]);
        let (output, facts) = app_facts(&repo, &["--release", "app-v1.4.0"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(
            summaries(&facts.unwrap())
                .into_iter()
                .collect::<BTreeSet<_>>(),
            unreleased
        );

        let (output, facts) = app_facts(&repo, &["--since-release", "--to-ref", "app-v1.2.0"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(
            summaries(&facts.unwrap()),
            Vec::<String>::new(),
            "a release to-ref"
        );

        let (output, facts) = app_facts(&repo, &["--since-release", "--to-ref", "side"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let facts = facts.unwrap();
        assert_eq!(facts["range"]["from"]["ref"], "app-v1.2.0");
        assert_eq!(facts["range"]["to"]["ref"], "side");
        assert_eq!(summaries(&facts), ["d on a side branch"]);
    }

    // ARZ-26 AC #3.
    #[test]
    fn since_release_mistakes_say_what_to_do() {
        let (dir, repo) = fixture("sprints");
        let (output, _) = app_facts(&repo, &["--since-release", "--from-ref", "app-v1.0.0"]);
        assert_eq!(
            output.status.code(),
            Some(2),
            "clap refuses --from-ref with it"
        );

        let url = format!("file://{}", repo.display());
        let shallow = dir.path().join("shallow");
        git(
            dir.path(),
            &[
                "clone",
                "-q",
                "--depth",
                "1",
                &url,
                shallow.to_str().unwrap(),
            ],
        );
        let (output, _) = app_facts(&shallow, &["--since-release"]);
        assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
        assert!(
            stderr(&output).contains("error[shallow-history]"),
            "{}",
            stderr(&output)
        );

        with_config(&repo, "version = 1\n[components.app]\ntags = \"none-v*\"\n");
        let (output, _) = app_facts(&repo, &["--since-release"]);
        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
        assert!(
            stderr(&output).contains("no release matching \"none-v*\""),
            "{}",
            stderr(&output)
        );

        let (_single_dir, single) = fixture("single");
        let output = arz(&single).arg("--since-release").output().unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(
            stderr(&output).contains("--since-release needs the component's release tags"),
            "{}",
            stderr(&output)
        );
    }

    // The ARZ-26 review: a release tagged on a hotfix branch that is merged back is not the
    // main line's latest release, so the unreleased note and the next release note still hold
    // the same commits.
    #[test]
    fn a_merged_hotfix_release_does_not_split_the_next_release() {
        let (_dir, repo) = fixture("sprints");
        let as_t = ["-c", "user.name=T", "-c", "user.email=t@t.invalid"];
        git(&repo, &["switch", "-q", "-c", "hotfix", "app-v1.3.0"]);
        commit_empty(&repo, "fix: h on the hotfix branch");
        git(&repo, &["tag", "app-v1.3.1"]);
        git(&repo, &["switch", "-q", "main"]);
        commit_empty(&repo, "feat: e on main");
        let merge: Vec<&str> = as_t
            .iter()
            .copied()
            .chain(["merge", "-q", "--no-ff", "-m", "Merge hotfix", "hotfix"])
            .collect();
        git(&repo, &merge);
        let (output, facts) = app_facts(&repo, &["--since-release"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let facts = facts.unwrap();
        assert_eq!(facts["range"]["from"]["ref"], "app-v1.3.0");
        let unreleased: BTreeSet<String> = summaries(&facts).into_iter().collect();
        git(&repo, &["tag", "app-v1.4.0"]);
        let (output, facts) = app_facts(&repo, &["--release", "app-v1.4.0"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let facts = facts.unwrap();
        assert_eq!(facts["range"]["from"]["ref"], "app-v1.3.0");
        assert_eq!(
            summaries(&facts).into_iter().collect::<BTreeSet<_>>(),
            unreleased
        );
    }

    // The ARZ-26 review: a shallow clone cut after the release, and a clone without tags, are
    // problems with the surroundings (exit 3); a to-ref that does not resolve is a usage error.
    #[test]
    fn since_release_in_shallow_and_tagless_clones() {
        let (dir, repo) = fixture("sprints");
        commit_empty(&repo, "feat: e after the release");
        let url = format!("file://{}", repo.display());
        let shallow = dir.path().join("shallow");
        let tagless = dir.path().join("tagless");
        git(
            dir.path(),
            &[
                "clone",
                "-q",
                "--depth",
                "1",
                &url,
                shallow.to_str().unwrap(),
            ],
        );
        git(
            dir.path(),
            &["clone", "-q", "--no-tags", &url, tagless.to_str().unwrap()],
        );
        for (clone, args, code, expected) in [
            (
                &shallow,
                vec!["--since-release"],
                3,
                "error[shallow-history]",
            ),
            (&tagless, vec!["--since-release"], 3, "error[tags-missing]"),
            (
                &repo,
                vec!["--since-release", "--to-ref", "nope"],
                2,
                "error[ref-not-found]",
            ),
        ] {
            let (output, _) = app_facts(clone, &args);
            assert_eq!(
                output.status.code(),
                Some(code),
                "{args:?}: {}",
                stderr(&output)
            );
            assert!(
                stderr(&output).contains(expected),
                "{args:?}: {}",
                stderr(&output)
            );
        }
    }
}
