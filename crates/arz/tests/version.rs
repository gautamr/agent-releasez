//! Command tests for `arz version` (ARZ-29) on `fixtures/repos/version.sh`: each `case/<name>` tag
//! ends one stretch of history that starts at a release tag, so the expected versions are
//! listed in the fixture's header.
//!
//! git-cliff and oasdiff must be on `PATH` at the pinned versions: `mise run test` provides them.

#[cfg(test)]
#[expect(
    clippy::disallowed_methods,
    reason = "command tests build fixture repositories, read the files arz writes and set PATH"
)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::process::Output;
    use std::sync::atomic::{AtomicU32, Ordering};

    use assert_cmd::Command;
    use assert_cmd::cargo::cargo_bin_cmd;
    use serde_json::{Value, json};

    /// A new folder under the system's temporary folder, removed when dropped.
    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let dir = std::env::temp_dir().join(format!(
                "arz-version-test-{}-{}",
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

    fn fixture() -> (TestDir, PathBuf) {
        let dir = TestDir::new();
        let repo = dir.path().join("version");
        Command::new("sh")
            .arg(workspace().join("fixtures/repos/version.sh"))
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
            // The identity of fixtures/repos/lib.sh: a runner has none of its own.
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

    /// `arz version <args>` in `repo`.
    fn version(repo: &Path, args: &[&str]) -> Output {
        let mut command: Command = cargo_bin_cmd!("arz");
        command.current_dir(repo).arg("version").args(args);
        command.output().unwrap()
    }

    fn stdout(output: &Output) -> String {
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    fn stderr(output: &Output) -> String {
        String::from_utf8_lossy(&output.stderr).into_owned()
    }

    fn commit_of(repo: &Path, reference: &str) -> String {
        git(repo, &["rev-parse", &format!("{reference}^{{commit}}")])
    }

    /// The commit whose subject is `subject`.
    fn commit_named(repo: &Path, subject: &str) -> String {
        git(
            repo,
            &[
                "log",
                "--format=%H",
                "--fixed-strings",
                "--grep",
                subject,
                "-1",
                "--all",
            ],
        )
    }

    fn with_config(repo: &Path, text: &str) {
        std::fs::write(repo.join(".arz.toml"), text).unwrap();
    }

    /// Asserts that `arz version` printed `expected` and nothing else, with exit 0.
    fn assert_prints(repo: &Path, component: &str, to_ref: &str, expected: &str) {
        let output = version(repo, &["--component", component, "--to-ref", to_ref]);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{to_ref}: {}",
            stderr(&output)
        );
        assert_eq!(stdout(&output), format!("{expected}\n"), "{to_ref}");
        assert_eq!(stderr(&output), "", "{to_ref}");
    }

    /// Asserts that there was nothing to release: exit 1, nothing on standard output.
    fn assert_nothing_to_release(repo: &Path, component: &str, to_ref: &str) {
        let output = version(repo, &["--component", component, "--to-ref", to_ref]);
        assert_eq!(
            output.status.code(),
            Some(1),
            "{to_ref}: {}",
            stderr(&output)
        );
        assert_eq!(stdout(&output), "", "{to_ref}");
        assert!(
            stderr(&output).contains("error[no-release]"),
            "{to_ref}: {}",
            stderr(&output)
        );
    }

    // AC #1, #2: the contract rule, from the newest release tag to --to-ref: a breaking or
    // may-break change (or a removed spec) moves the minor in 0.x and the major from 1.0; a
    // compatible change moves the patch.
    #[test]
    fn the_contract_rule_moves_the_version_by_the_impact_of_the_contract_changes() {
        let (_dir, repo) = fixture();
        for (to_ref, expected) in [
            ("case/api-0x-breaking", "0.4.0"),
            ("case/api-0x-compatible", "0.5.1"),
            ("case/api-1x-compatible", "2.1.1"),
        ] {
            assert_prints(&repo, "api", to_ref, expected);
        }
        // ARZ-52 AC #3: the commit that removed the spec is not marked breaking either.
        let output = version(
            &repo,
            &["--component", "api", "--to-ref", "case/api-spec-removed"],
        );
        assert_eq!(stdout(&output), "3.0.0\n");
        assert!(
            stderr(&output).starts_with(
                "warning[unmarked-breaking-change]: the breaking contract change \"spec-removed\" in \"openapi\""
            ),
            "{}",
            stderr(&output)
        );
        // ARZ-52 AC #3: the change that makes 2.0.0 came from a commit not marked breaking, so
        // arz says so, and still releases what the contract shows.
        let output = version(
            &repo,
            &["--component", "api", "--to-ref", "case/api-1x-warn"],
        );
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(stdout(&output), "2.0.0\n");
        assert_eq!(
            stderr(&output),
            format!(
                "warning[unmarked-breaking-change]: the breaking contract change \"request-parameter-removed\" (\"GET /v1/items\") in \"openapi\" comes from commit(s) {}, none marked breaking; mark the commit that breaks the contract with ! or a BREAKING CHANGE footer\n",
                commit_named(&repo, "refactor(api): drop the legacy parameter")
                    .get(..12)
                    .unwrap()
            )
        );
    }

    // ARZ-53 AC #1: under the semver rule the commits decide, and the contract is only compared
    // with them: a refactor that breaks the spec is a patch (from api-v1.0.0), with the warning.
    #[test]
    fn the_semver_rule_warns_about_an_unmarked_breaking_contract_change() {
        let (_dir, repo) = fixture();
        with_config(
            &repo,
            "version = 1\n[components.api]\npath = \"api\"\ntags = \"api-v*\"\nopenapi = \"api/openapi.yaml\"\nversion_rule = \"semver\"\n",
        );
        let output = version(
            &repo,
            &["--component", "api", "--to-ref", "case/api-1x-warn"],
        );
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(stdout(&output), "1.0.1\n");
        assert_eq!(
            stderr(&output),
            format!(
                "warning[unmarked-breaking-change]: the breaking contract change \"request-parameter-removed\" (\"GET /v1/items\") in \"openapi\" comes from commit(s) {}, none marked breaking; mark the commit that breaks the contract with ! or a BREAKING CHANGE footer\n",
                commit_named(&repo, "refactor(api): drop the legacy parameter")
                    .get(..12)
                    .unwrap()
            )
        );
    }

    // The ARZ-53 review: under semver the contract is read before the bump is decided, so a
    // missing oasdiff or a spec that does not load stops the run with no version (exit 3), as it
    // stops arz facts, and before no-release.
    #[test]
    fn under_semver_a_contract_that_cannot_be_read_stops_the_run() {
        let (dir, repo) = fixture();
        with_config(
            &repo,
            "version = 1\n[components.api]\npath = \"api\"\ntags = \"api-v*\"\nopenapi = \"api/openapi.yaml\"\nversion_rule = \"semver\"\n",
        );
        let bin = dir.path().join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let path = std::env::var_os("PATH").unwrap_or_default();
        for program in ["git", "git-cliff"] {
            let found = std::env::split_paths(&path)
                .map(|dir| dir.join(program))
                .find(|candidate| candidate.is_file())
                .unwrap();
            std::os::unix::fs::symlink(found, bin.join(program)).unwrap();
        }
        let mut command: Command = cargo_bin_cmd!("arz");
        let output = command
            .current_dir(&repo)
            .env("PATH", &bin)
            .args([
                "version",
                "--component",
                "api",
                "--to-ref",
                "case/api-1x-warn",
            ])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
        assert_eq!(stdout(&output), "");
        assert!(
            stderr(&output).contains("error[tool-missing]"),
            "{}",
            stderr(&output)
        );

        git(&repo, &["switch", "-q", "-c", "broken", "case/api-1x-warn"]);
        std::fs::write(repo.join("api/openapi.yaml"), "openapi: [this is not").unwrap();
        git(&repo, &["commit", "-q", "-am", "fix(api): break the spec"]);
        let output = version(&repo, &["--component", "api", "--to-ref", "HEAD"]);
        assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
        assert_eq!(stdout(&output), "");
        assert!(
            stderr(&output).contains("error[tool-failed]"),
            "{}",
            stderr(&output)
        );
    }

    // ARZ-53 AC #2: a semver component without openapi files needs no oasdiff, as before.
    #[test]
    fn a_semver_component_without_openapi_files_needs_no_oasdiff() {
        let (dir, repo) = fixture();
        let bin = dir.path().join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let path = std::env::var_os("PATH").unwrap_or_default();
        for program in ["git", "git-cliff"] {
            let found = std::env::split_paths(&path)
                .map(|dir| dir.join(program))
                .find(|candidate| candidate.is_file())
                .unwrap();
            std::os::unix::fs::symlink(found, bin.join(program)).unwrap();
        }
        let mut command: Command = cargo_bin_cmd!("arz");
        let output = command
            .current_dir(&repo)
            .env("PATH", &bin)
            .args([
                "version",
                "--component",
                "app",
                "--to-ref",
                "case/app-0x-feat",
            ])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(stdout(&output), "0.8.0\n");
    }

    // AC #2: commits without a contract change release nothing, whatever they say: the exit
    // code is 1 and standard output is empty. The same holds without any OpenAPI file.
    #[test]
    fn a_contract_with_no_change_releases_nothing() {
        let (_dir, repo) = fixture();
        for to_ref in ["case/api-none", "case/api-no-openapi"] {
            assert_nothing_to_release(&repo, "api", to_ref);
        }
        // A missing OpenAPI file is said plainly, so a wrong path is not read as "no change".
        let output = version(
            &repo,
            &["--component", "api", "--to-ref", "case/api-no-openapi"],
        );
        assert!(
            stderr(&output).contains("no configured OpenAPI file is at either end"),
            "{}",
            stderr(&output)
        );
        let output = version(
            &repo,
            &[
                "--component",
                "api",
                "--to-ref",
                "case/api-none",
                "--format",
                "json",
            ],
        );
        let result: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(result["outcome"], "rejected");
        assert_eq!(result["exit_code"], 1);
        assert_eq!(result["problems"][0]["code"], "no-release");
        assert!(result.get("version").is_none(), "{result}");
    }

    // AC #3: the semver rule reads Conventional Commits, with the 0.x shift, and is the default
    // (the app component sets no version_rule).
    #[test]
    fn the_semver_rule_moves_the_version_by_the_commit_types() {
        let (_dir, repo) = fixture();
        for (to_ref, expected) in [
            ("case/app-0x-breaking", "0.5.0"),
            ("case/app-0x-feat", "0.8.0"),
            ("case/app-0x-other", "0.9.1"),
            ("case/app-1x-breaking", "2.0.0"),
            ("case/app-1x-feat", "3.1.0"),
            ("case/app-1x-other", "3.4.1"),
        ] {
            assert_prints(&repo, "app", to_ref, expected);
        }
        assert_nothing_to_release(&repo, "app", "case/app-none");
        // An explicit rule is the same as the default.
        let config = std::fs::read_to_string(repo.join(".arz.toml")).unwrap();
        with_config(
            &repo,
            &config.replace(
                "tags = \"app-v*\"",
                "tags = \"app-v*\"\nversion_rule = \"semver\"",
            ),
        );
        assert_prints(&repo, "app", "case/app-0x-feat", "0.8.0");
    }

    // AC #1: --to-ref is HEAD when left out; a ref that does not resolve is a usage error.
    #[test]
    fn the_to_ref_is_head_unless_given() {
        let (_dir, repo) = fixture();
        let output = version(&repo, &["--component", "app"]);
        assert_eq!(stdout(&output), "3.5.1\n", "{}", stderr(&output));
        assert_eq!(output.status.code(), Some(0));
        let output = version(&repo, &["--component", "app", "--to-ref", "nope"]);
        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
        assert_eq!(stdout(&output), "");
        assert!(
            stderr(&output).contains("error[ref-not-found]"),
            "{}",
            stderr(&output)
        );
    }

    // AC #4: no matching release tag in a complete clone with tags gives the initial version,
    // default 0.1.0, with a warning; the component's initial_version replaces it.
    #[test]
    fn without_a_release_tag_the_initial_version_is_printed_with_a_warning() {
        let (_dir, repo) = fixture();
        for (component, expected) in [("lib", "0.1.0"), ("tool", "1.0.0")] {
            let output = version(&repo, &["--component", component]);
            assert_eq!(
                output.status.code(),
                Some(0),
                "{component}: {}",
                stderr(&output)
            );
            assert_eq!(stdout(&output), format!("{expected}\n"), "{component}");
            assert!(
                stderr(&output).contains("warning[first-release]"),
                "{component}: {}",
                stderr(&output)
            );
        }
    }

    // AC #4: release tags that match the glob but are off the main line of the to-ref are not a
    // first release: arz stops rather than print the initial version for a component that has
    // released, with or without --first-release.
    #[test]
    fn a_release_tag_off_the_main_line_is_not_a_first_release() {
        let (_dir, repo) = fixture();
        git(&repo, &["switch", "-q", "-c", "side"]);
        git(
            &repo,
            &[
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "chore: off the main line",
            ],
        );
        git(&repo, &["tag", "lib-v0.4.0"]);
        git(&repo, &["switch", "-q", "-"]);
        for flags in [&[][..], &["--first-release"][..]] {
            let args: Vec<&str> = ["--component", "lib"]
                .iter()
                .chain(flags)
                .copied()
                .collect();
            let output = version(&repo, &args);
            assert_eq!(
                output.status.code(),
                Some(2),
                "{flags:?}: {}",
                stderr(&output)
            );
            assert_eq!(stdout(&output), "", "{flags:?}");
            let message = stderr(&output);
            assert!(message.contains("error[ref-not-found]"), "{message}");
            assert!(message.contains("lib-v0.4.0"), "{message}");
        }
    }

    // The next tag already exists (a hotfix tagged off the main line): arz refuses rather than
    // print a version whose tag a workflow would fail to create, or move (deploy tags are
    // append-only). Nothing is printed.
    #[test]
    fn a_next_tag_that_exists_is_refused() {
        let (_dir, repo) = fixture();
        let expected = stdout(&version(&repo, &["--component", "app"]));
        let tag = format!("app-v{}", expected.trim());
        git(&repo, &["switch", "-q", "-c", "hotfix"]);
        git(
            &repo,
            &[
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "fix: a hotfix off the main line",
            ],
        );
        git(&repo, &["tag", &tag]);
        git(&repo, &["switch", "-q", "-"]);
        let output = version(&repo, &["--component", "app"]);
        assert_eq!(output.status.code(), Some(4), "{}", stderr(&output));
        assert_eq!(stdout(&output), "");
        assert!(
            stderr(&output).contains("error[tag-exists]"),
            "{}",
            stderr(&output)
        );
        assert!(stderr(&output).contains(&tag), "{}", stderr(&output));
    }

    // A grafts file could hide a release from describe, so it is refused before any release
    // is looked for.
    #[test]
    fn a_grafts_file_is_refused_before_a_release_is_looked_for() {
        let (_dir, repo) = fixture();
        std::fs::write(repo.join(".git/info/grafts"), "").unwrap();
        let output = version(&repo, &["--component", "lib"]);
        assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
        assert!(
            stderr(&output).contains("error[grafts-present]"),
            "{}",
            stderr(&output)
        );
    }

    // AC #4: a clone with no tags at all, or a shallow one, cannot tell whether a release
    // exists, so it exits 3. --first-release says the repository has never released, which a
    // complete clone without tags can take; a shallow clone must fetch its history first, so a
    // shallow CI checkout of a repository that has released never prints the initial version.
    #[test]
    fn a_clone_without_tags_or_history_needs_first_release() {
        let (dir, repo) = fixture();
        let url = format!("file://{}", repo.display());
        let tagless = dir.path().join("tagless");
        let shallow = dir.path().join("shallow");
        git(
            dir.path(),
            &["clone", "-q", "--no-tags", &url, tagless.to_str().unwrap()],
        );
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
        for (clone, code) in [(&tagless, "tags-missing"), (&shallow, "shallow-history")] {
            let output = version(clone, &["--component", "app"]);
            assert_eq!(output.status.code(), Some(3), "{code}: {}", stderr(&output));
            assert_eq!(stdout(&output), "", "{code}");
            assert!(
                stderr(&output).contains(&format!("error[{code}]")),
                "{code}: {}",
                stderr(&output)
            );

            let output = version(clone, &["--component", "app", "--first-release"]);
            if code == "tags-missing" {
                assert_eq!(output.status.code(), Some(0), "{code}: {}", stderr(&output));
                assert_eq!(stdout(&output), "0.1.0\n", "{code}");
                assert_eq!(stderr(&output), "", "{code}");
            } else {
                assert_eq!(output.status.code(), Some(3), "{code}: {}", stderr(&output));
                assert_eq!(stdout(&output), "", "{code}");
            }
        }
        // The flag changes nothing where a release is found.
        let output = version(&repo, &["--component", "app", "--first-release"]);
        assert_eq!(stdout(&output), "3.5.1\n", "{}", stderr(&output));
    }

    // AC #5: --result writes the JSON result with the version object; --format json prints
    // the same document. Contract rule: the changes carry spec, id, operation, impact, commits.
    #[test]
    fn the_result_file_carries_the_version_and_the_contract_changes_that_decided_it() {
        let (dir, repo) = fixture();
        let file = dir.path().join("result.json");
        let args = ["--component", "api", "--to-ref", "case/api-0x-breaking"];
        let output = version(
            &repo,
            &[&args[..], &["--result", file.to_str().unwrap()]].concat(),
        );
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let written = std::fs::read(&file).unwrap();
        let result: Value = serde_json::from_slice(&written).unwrap();
        assert_eq!(result["command"], "version");
        assert_eq!(result["outcome"], "success");
        assert_eq!(result["written"], json!([]));
        let mut cited = [
            commit_named(&repo, "feat(api): add POST /v1/items"),
            commit_named(&repo, "feat(api)!: remove /v1/old"),
        ];
        cited.sort();
        assert_eq!(
            result["version"],
            json!({
                "version": "0.4.0",
                "tag": "api-v0.4.0",
                "from": { "tag": "api-v0.3.0", "commit": commit_of(&repo, "api-v0.3.0") },
                "to": commit_of(&repo, "case/api-0x-breaking"),
                "rule": "contract",
                "bump": "major",
                "changes": [{
                    "spec": "openapi",
                    "id": "api-path-removed-without-deprecation",
                    "operation": "GET /v1/old",
                    "impact": "breaking",
                    "commits": cited,
                }],
            })
        );
        let printed = version(&repo, &[&args[..], &["--format", "json"]].concat());
        assert_eq!(
            printed.stdout, written,
            "--format json prints the result file"
        );
    }

    // AC #5: semver rule: the changes carry commit, type and breaking; a first release has no
    // from and no changes.
    #[test]
    fn the_result_file_carries_the_commits_that_decided_a_semver_version() {
        let (dir, repo) = fixture();
        let file = dir.path().join("semver.json");
        let output = version(
            &repo,
            &[
                "--component",
                "app",
                "--to-ref",
                "case/app-0x-feat",
                "--result",
                file.to_str().unwrap(),
            ],
        );
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let result: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        assert_eq!(
            result["version"],
            json!({
                "version": "0.8.0",
                "tag": "app-v0.8.0",
                "from": { "tag": "app-v0.7.0", "commit": commit_of(&repo, "app-v0.7.0") },
                "to": commit_of(&repo, "case/app-0x-feat"),
                "rule": "semver",
                "bump": "minor",
                "changes": [{
                    "commit": commit_named(&repo, "feat(app): another feature"),
                    "type": "feat",
                    "breaking": false,
                }],
            })
        );

        let first = dir.path().join("first.json");
        let output = version(
            &repo,
            &["--component", "tool", "--result", first.to_str().unwrap()],
        );
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let result: Value = serde_json::from_slice(&std::fs::read(&first).unwrap()).unwrap();
        assert_eq!(
            result["version"],
            json!({
                "version": "1.0.0",
                "tag": "tool-v1.0.0",
                "from": null,
                "to": commit_of(&repo, "HEAD"),
                "rule": "semver",
                "bump": null,
                "changes": [],
            })
        );
        assert_eq!(result["problems"][0]["code"], "first-release");
    }

    // AC #5: --format github prints the release as one notice, then the summary line; the
    // notice cannot start a workflow command of its own.
    #[test]
    fn the_github_format_prints_the_release_as_a_notice() {
        let (_dir, repo) = fixture();
        let output = version(
            &repo,
            &[
                "--component",
                "app",
                "--to-ref",
                "case/app-0x-feat",
                "--format",
                "github",
            ],
        );
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(
            stdout(&output),
            "::notice title=arz version::next release app-v0.8.0 (version 0.8.0; minor bump by the semver rule; after app-v0.7.0)\narz version: success (exit 0)\n"
        );
        assert_eq!(stderr(&output), "");

        let output = version(
            &repo,
            &[
                "--component",
                "app",
                "--to-ref",
                "case/app-none",
                "--format",
                "github",
            ],
        );
        assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
        let printed = stdout(&output);
        let lines: Vec<&str> = printed.lines().collect();
        assert_eq!(lines.len(), 2, "{printed}");
        assert!(
            lines[0].starts_with("::error title=arz no-release::"),
            "{printed}"
        );
        assert_eq!(lines[1], "arz version: rejected (exit 1)");
    }

    // AC #6: the same refs and configuration give the same output, whatever the time zone and
    // locale, and arz never creates, moves or deletes a tag or writes into the repository.
    #[test]
    fn the_output_is_the_same_every_time_and_no_tag_is_touched() {
        let (_dir, repo) = fixture();
        let refs = |repo: &Path| git(repo, &["for-each-ref", "--format=%(objectname) %(refname)"]);
        let tags = git(&repo, &["tag", "--list"]);
        let before = refs(&repo);
        let run = |zone: &str, locale: &str, format: &str| {
            let mut command: Command = cargo_bin_cmd!("arz");
            command
                .current_dir(&repo)
                .env("TZ", zone)
                .env("LC_ALL", locale)
                .args([
                    "version",
                    "--component",
                    "api",
                    "--to-ref",
                    "case/api-1x-warn",
                    "--format",
                    format,
                ]);
            command.output().unwrap()
        };
        for format in ["text", "json", "github"] {
            let first = run("UTC", "C", format);
            let second = run("Pacific/Auckland", "tr_TR.UTF-8", format);
            assert_eq!(first.status.code(), Some(0), "{format}: {}", stderr(&first));
            assert_eq!(first.stdout, second.stdout, "{format}");
            assert_eq!(first.stderr, second.stderr, "{format}");
        }
        assert_eq!(git(&repo, &["tag", "--list"]), tags);
        assert_eq!(refs(&repo), before);
        assert_eq!(
            git(&repo, &["status", "--porcelain"]),
            "",
            "nothing was written"
        );
        assert!(!repo.join("release-notes").exists(), "no facts file");
    }

    // The board is not read: a board in another repository needs no checkout here.
    #[test]
    fn a_board_in_another_repository_is_not_needed() {
        let (_dir, repo) = fixture();
        let config = std::fs::read_to_string(repo.join(".arz.toml")).unwrap();
        with_config(
            &repo,
            &format!(
                "version = 1\nboard = {{ repository = \"hub\", path = \"backlog\" }}\n{}",
                config.trim_start_matches("version = 1\n")
            ),
        );
        assert_prints(&repo, "app", "case/app-0x-feat", "0.8.0");
    }

    // The mistakes arz version can meet, each with its fix.
    #[test]
    fn configuration_and_tag_mistakes_say_what_to_do() {
        let (_dir, repo) = fixture();
        let original = std::fs::read_to_string(repo.join(".arz.toml")).unwrap();
        let fails = |text: &str, code: &str, expected: &str, component: &str| {
            with_config(&repo, text);
            let output = version(&repo, &["--component", component]);
            assert_eq!(
                output.status.code(),
                Some(2),
                "{expected}: {}",
                stderr(&output)
            );
            assert_eq!(stdout(&output), "", "{expected}");
            assert!(
                stderr(&output).contains(&format!("error[{code}]")),
                "{expected}: {}",
                stderr(&output)
            );
            assert!(
                stderr(&output).contains(expected),
                "{expected}: {}",
                stderr(&output)
            );
        };
        // The glob must be a literal prefix and one star.
        for glob in ["app-v[0-9]*", "app-*-v*", "app-v", "a?p-v*"] {
            fails(
                &format!("version = 1\n[components.app]\npath = \"app\"\ntags = \"{glob}\"\n"),
                "config-invalid",
                "components.app.tags",
                "app",
            );
        }
        // No tags glob: no release to count from.
        fails(
            "version = 1\n[components.app]\npath = \"app\"\n",
            "flag-invalid",
            "arz version needs the component's release tags",
            "app",
        );
        // A rule that needs an OpenAPI file, and a version that is not plain.
        fails(
            "version = 1\n[components.app]\npath = \"app\"\ntags = \"app-v*\"\nversion_rule = \"contract\"\n",
            "config-invalid",
            "version_rule",
            "app",
        );
        fails(
            "version = 1\n[components.app]\npath = \"app\"\ntags = \"app-v*\"\ninitial_version = \"1.0\"\n",
            "config-invalid",
            "initial_version",
            "app",
        );
        // The latest release tag is not MAJOR.MINOR.PATCH: it is named.
        with_config(&repo, &original);
        git(&repo, &["tag", "app-v2.2.0-rc.1", "HEAD"]);
        fails(&original, "config-invalid", "app-v2.2.0-rc.1", "app");
    }
}
