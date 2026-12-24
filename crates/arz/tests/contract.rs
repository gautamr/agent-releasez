//! Command tests for migrations, API contract changes and path hints (ARZ-5) on
//! `fixtures/repos/contract.sh`.
//!
//! git-cliff and oasdiff must be on `PATH` at the pinned versions: `mise run test` provides them.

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
    use serde_json::{Value, json};

    /// A new folder under the system's temporary folder, removed when dropped.
    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let dir = std::env::temp_dir().join(format!(
                "arz-contract-test-{}-{}",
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
        let repo = dir.path().join("contract");
        Command::new("sh")
            .arg(workspace().join("fixtures/repos/contract.sh"))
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

    fn arz(repo: &Path, from: &str, to: &str) -> Command {
        let mut command: Command = cargo_bin_cmd!("arz");
        command
            .current_dir(repo)
            .args(["facts", "--from-ref", from, "--to-ref", to]);
        command
    }

    /// Where `arz facts` writes the facts of `from..to` for component `api`.
    fn facts_path(repo: &Path, from: &str, to: &str) -> String {
        let short = |reference: &str| {
            git(repo, &["rev-parse", &format!("{reference}^{{commit}}")])
                .get(..12)
                .unwrap()
                .to_owned()
        };
        format!(
            "release-notes/api/{}..{}/facts.json",
            short(from),
            short(to)
        )
    }

    fn facts(repo: &Path, from: &str, to: &str) -> Value {
        let path = repo.join(facts_path(repo, from, to));
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
    }

    fn commit(repo: &Path, subject: &str) -> String {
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

    fn stderr(output: &std::process::Output) -> String {
        String::from_utf8_lossy(&output.stderr).into_owned()
    }

    /// A folder whose only programs are links to the named ones on the current `PATH`.
    fn bin_with(dir: &Path, programs: &[&str]) -> PathBuf {
        let bin = dir.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let path = std::env::var_os("PATH").unwrap_or_default();
        for program in programs {
            let found = std::env::split_paths(&path)
                .map(|dir| dir.join(program))
                .find(|candidate| candidate.is_file())
                .unwrap_or_else(|| panic!("{program} is not on PATH"));
            std::os::unix::fs::symlink(found, bin.join(program)).unwrap();
        }
        bin
    }

    // AC #1, #2, #3: the facts of the fixture's release, byte for byte (fixtures/README.md).
    #[test]
    fn the_contract_fixture_writes_the_expected_facts() {
        let (_dir, repo) = fixture();
        let written = facts_path(&repo, "v1.0.0", "v1.1.0");
        arz(&repo, "v1.0.0", "v1.1.0")
            .assert()
            .success()
            .stdout(format!("{written}\n"))
            // ARZ-52 AC #1: api/partner.yaml comes only in v1.2.0, so it is said, not refused.
            .stderr(
                "warning[openapi-missing]: components.api.openapi names api/partner.yaml, which is at neither v1.0.0 nor v1.1.0; commit the OpenAPI file, or fix the path\n",
            );
        assert_eq!(
            std::fs::read(repo.join(&written)).unwrap(),
            std::fs::read(workspace().join("fixtures/expected/contract-v1.0.0..v1.1.0.json"))
                .unwrap()
        );
    }

    // AC #1: a migration added in the range appears with the commit that added it; a file
    // outside the migrations glob does not.
    #[test]
    fn migrations_added_in_the_range_appear_in_the_facts() {
        let (_dir, repo) = fixture();
        arz(&repo, "v1.0.0", "v1.1.0").assert().success();
        let facts = facts(&repo, "v1.0.0", "v1.1.0");
        assert_eq!(
            facts["kinds"]["migrations"],
            json!({
                "status": "produced",
                "items": [{
                    "path": "db/migrations/0002_items.sql",
                    "commit": commit(&repo, "feat(db): add the items table"),
                }],
            })
        );
    }

    // AC #2 (ARZ-5, ARZ-28): each contract change carries its impact, oasdiff's level and the
    // spec it came from, YAML and JSON alike; a change in a file the contract references cites
    // the commit that changed that file.
    #[test]
    fn contract_changes_are_marked_breaking_or_compatible_with_their_spec() {
        let (_dir, repo) = fixture();
        arz(&repo, "v1.0.0", "v1.1.0").assert().success();
        let facts = facts(&repo, "v1.0.0", "v1.1.0");
        let contract = &facts["kinds"]["contract"];
        assert_eq!(contract["status"], "produced");
        let summary: Vec<[String; 5]> = contract["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| {
                ["operation", "id", "impact", "level", "spec"]
                    .map(|key| item[key].as_str().unwrap().to_owned())
            })
            .collect();
        let row = |fields: [&str; 5]| fields.map(str::to_owned);
        assert_eq!(
            summary,
            [
                row([
                    "GET /v1/items",
                    "request-parameter-removed",
                    "breaking",
                    "warning",
                    "openapi"
                ]),
                row([
                    "GET /v1/items",
                    "response-optional-property-added",
                    "compatible",
                    "info",
                    "openapi"
                ]),
                row([
                    "GET /v1/old",
                    "api-path-removed-without-deprecation",
                    "breaking",
                    "error",
                    "openapi"
                ]),
                row([
                    "POST /admin/users",
                    "endpoint-added",
                    "compatible",
                    "info",
                    "admin"
                ]),
                row([
                    "POST /v1/items",
                    "endpoint-added",
                    "compatible",
                    "info",
                    "openapi"
                ]),
            ]
        );
        assert_eq!(
            contract["items"][1]["commits"],
            json!([commit(&repo, "feat(api): name each item")])
        );
        assert_eq!(
            contract["items"][3]["commits"],
            json!([commit(&repo, "feat(admin): add POST /admin/users")])
        );
        assert_eq!(facts["tools"]["oasdiff"], "1.38.0");
    }

    // ARZ-28 AC #3: a spec present at one end only is reported per file, as added or removed,
    // and the other specs are still compared.
    #[test]
    fn a_spec_at_one_end_only_is_added_or_removed() {
        let (_dir, repo) = fixture();
        arz(&repo, "v1.1.0", "v1.2.0").assert().success();
        let facts = facts(&repo, "v1.1.0", "v1.2.0");
        assert_eq!(
            facts["kinds"]["contract"],
            json!({
                "status": "produced",
                "items": [
                    {
                        "id": "spec-added",
                        "impact": "compatible",
                        "level": "info",
                        "operation": null,
                        "text": "the OpenAPI file api/partner.yaml was added",
                        "commits": [commit(&repo, "feat(partner): publish the partner API")],
                        "spec": "partner",
                    },
                    {
                        "id": "spec-removed",
                        "impact": "breaking",
                        "level": "error",
                        "operation": null,
                        "text": "the OpenAPI file api/openapi.yaml was removed",
                        "commits": [commit(&repo, "chore(api): move the contract to its own repository")],
                        "spec": "openapi",
                    },
                ],
            })
        );
        // admin.json is at both ends, so oasdiff compared it.
        assert_eq!(facts["tools"]["oasdiff"], "1.38.0");
        let consumers = &facts["kinds"]["consumers"]["items"];
        assert_eq!(consumers[0]["hint"], "contract");
        assert_eq!(consumers[0]["paths"], json!(["api/openapi.yaml"]));
    }

    // AC #2: the facts say plainly when no contract could be compared: no configured file is
    // at either end.
    #[test]
    fn no_configured_spec_at_either_end_is_no_openapi_file() {
        let (_dir, repo) = fixture();
        std::fs::write(
            repo.join(".arz.toml"),
            "version = 1\n[components.api]\nopenapi = [\"api/nowhere.yaml\", \"api/partner.yaml\"]\n",
        )
        .unwrap();
        let output = arz(&repo, "v1.0.0", "v1.1.0").output().unwrap();
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        // ARZ-52 AC #1: each file at neither end is named.
        assert_eq!(
            stderr(&output).matches("warning[openapi-missing]").count(),
            2
        );
        assert!(
            stderr(&output)
                .contains("names api/nowhere.yaml, which is at neither v1.0.0 nor v1.1.0")
        );
        let facts = facts(&repo, "v1.0.0", "v1.1.0");
        assert_eq!(
            facts["kinds"]["contract"],
            json!({ "status": "unavailable", "reason": "no-openapi-file", "items": [] })
        );
        // oasdiff is not needed, so it did not run.
        assert!(facts["tools"].get("oasdiff").is_none());
    }

    /// `arz check-commits` of `from..to` in `repo`, the pull-request gate.
    fn check_commits(repo: &Path, from: &str, to: &str) -> std::process::Output {
        check_commits_with(repo, from, to, &[])
    }

    /// `arz check-commits` of `from..to` in `repo` with more arguments.
    fn check_commits_with(
        repo: &Path,
        from: &str,
        to: &str,
        more: &[&str],
    ) -> std::process::Output {
        let mut command: Command = cargo_bin_cmd!("arz");
        command
            .current_dir(repo)
            .args(["check-commits", "--from-ref", from, "--to-ref", to])
            .args(more)
            .output()
            .unwrap()
    }

    // ARZ-52 AC #1: on a pull request a configured file at neither end is an error, since it can
    // still be committed or the path fixed.
    #[test]
    fn check_commits_refuses_a_configured_spec_that_is_not_committed() {
        let (_dir, repo) = fixture();
        std::fs::write(
            repo.join(".arz.toml"),
            "version = 1\n[components.api]\nopenapi = [\"api/openapi.yaml\", \"api/nowhere.yaml\"]\n",
        )
        .unwrap();
        let output = check_commits(&repo, "v1.0.0", "v1.1.0");
        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
        assert_eq!(
            stderr(&output).lines().next(),
            Some(
                "error[openapi-missing]: components.api.openapi names api/nowhere.yaml, which is at neither v1.0.0 nor v1.1.0; commit the OpenAPI file, or fix the path"
            )
        );
        // The fixture's own configuration passes: every file is at one end at least.
        std::fs::remove_file(repo.join(".arz.toml")).unwrap();
        git(&repo, &["checkout", "-q", "--", ".arz.toml"]);
        let output = check_commits(&repo, "v1.1.0", "v1.2.0");
        assert!(
            !stderr(&output).contains("openapi-missing"),
            "{}",
            stderr(&output)
        );
    }

    // The ARZ-52 reviews: a spec removed earlier and still configured is a warning, so later pull
    // requests pass; a missing oasdiff joins the other problems, so the usage error decides the
    // exit code (SPEC §7.1).
    #[test]
    fn a_spec_removed_earlier_is_a_warning_and_a_missing_oasdiff_does_not_hide_others() {
        let (dir, repo) = fixture();
        git(&repo, &["switch", "-q", "-c", "later", "v1.2.0"]);
        git(
            &repo,
            &[
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "docs: a later change",
            ],
        );
        let output = check_commits(&repo, "v1.2.0", "HEAD");
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert!(
            stderr(&output).contains(
                "warning[openapi-missing]: components.api.openapi names api/openapi.yaml"
            ),
            "{}",
            stderr(&output)
        );

        std::fs::write(
            repo.join("arz-52.toml"),
            "version = 1\n[components.api]\nopenapi = [\"api/partner.yaml\", \"api/nowhere.yaml\"]\n",
        )
        .unwrap();
        let bin = bin_with(dir.path(), &["git"]);
        let output = check_commits_with(&repo, "v1.2.0", "HEAD", &["--config", "arz-52.toml"]);
        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
        let mut command: Command = cargo_bin_cmd!("arz");
        let output = command
            .current_dir(&repo)
            .env("PATH", &bin)
            .args([
                "check-commits",
                "--from-ref",
                "v1.2.0",
                "--config",
                "arz-52.toml",
            ])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
        assert!(
            stderr(&output).contains("error[openapi-missing]"),
            "{}",
            stderr(&output)
        );
        assert!(
            stderr(&output).contains("error[tool-missing]"),
            "{}",
            stderr(&output)
        );
    }

    // ARZ-52 AC #2: a spec new in the range is loaded at the to-ref, so a broken one fails the
    // run naming the file and the ref, in arz facts and on a pull request alike.
    #[test]
    fn a_new_spec_that_does_not_load_fails_the_run() {
        let (_dir, repo) = fixture();
        let output = arz(&repo, "v1.2.0", "broken-1").output().unwrap();
        assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
        assert!(
            stderr(&output).contains("oasdiff cannot load api/openapi.yaml at broken-1"),
            "{}",
            stderr(&output)
        );
        assert!(!repo.join("release-notes").exists());
        let output = check_commits(&repo, "v1.2.0", "broken-1");
        assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
        assert!(stderr(&output).contains("api/openapi.yaml at broken-1"));
    }

    // ARZ-52 AC #3: a breaking contract change whose commits carry no breaking marker is a
    // warning in the facts and an error on a pull request; a marked one passes.
    #[test]
    fn a_breaking_change_needs_a_commit_marked_breaking() {
        let (_dir, repo) = fixture();
        let removed = commit(&repo, "chore(api): move the contract to its own repository");
        let expected = format!(
            "the breaking contract change \"spec-removed\" in \"openapi\" comes from commit(s) {}, none marked breaking; mark the commit that breaks the contract with ! or a BREAKING CHANGE footer",
            removed.get(..12).unwrap()
        );
        let output = arz(&repo, "v1.1.0", "v1.2.0").output().unwrap();
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(
            stderr(&output),
            format!("warning[unmarked-breaking-change]: {expected}\n")
        );

        let output = check_commits(&repo, "v1.1.0", "v1.2.0");
        assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
        assert_eq!(
            stderr(&output).lines().next(),
            Some(format!("error[unmarked-breaking-change]: {expected}").as_str())
        );
        // A breaking title marks the squash commit, and so the change.
        let output = check_commits_with(
            &repo,
            "v1.1.0",
            "v1.2.0",
            &[
                "--message",
                "chore(api)!: move the contract to its own repository",
            ],
        );
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));

        // A pull request cannot take the spec out of the check by editing the configuration it
        // is checked with: the from-commit's configuration still names it (security review).
        std::fs::write(
            repo.join(".arz.toml"),
            "version = 1\n[components.api]\nopenapi = [\"api/admin.json\", \"api/partner.yaml\"]\n",
        )
        .unwrap();
        let output = check_commits(&repo, "v1.1.0", "v1.2.0");
        assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
        assert!(stderr(&output).contains("\"spec-removed\" in \"openapi\""));

        // v1.0.0..v1.1.0 removes /v1/old in a commit marked with !, so nothing is said (with a
        // configuration of its own, without api/partner.yaml, which comes only in v1.2.0).
        std::fs::write(
            repo.join("arz-52.toml"),
            "version = 1\n[components.api]\nopenapi = [\"api/openapi.yaml\", \"api/admin.json\"]\n",
        )
        .unwrap();
        let own = ["--config", "arz-52.toml"];
        let output = check_commits_with(&repo, "v1.0.0", "v1.1.0", &own);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));

        // A squash merge commits with the title alone, so the title must be marked too.
        let unmarked_title = [
            own.as_slice(),
            &["--message", "feat(api): rework the items"],
        ]
        .concat();
        let output = check_commits_with(&repo, "v1.0.0", "v1.1.0", &unmarked_title);
        assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
        assert!(
            stderr(&output).starts_with(
                "error[unmarked-breaking-change]: the message \"feat(api): rework the items\" is not marked breaking"
            ),
            "{}",
            stderr(&output)
        );
        let marked_title = [
            own.as_slice(),
            &["--message", "feat(api)!: rework the items"],
        ]
        .concat();
        let output = check_commits_with(&repo, "v1.0.0", "v1.1.0", &marked_title);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    }

    // ARZ-28 AC #1: a list of one gives exactly the kinds the string gives.
    #[test]
    fn a_list_of_one_spec_behaves_like_the_string() {
        let kinds = |openapi: &str| {
            let (_dir, repo) = fixture();
            std::fs::write(
                repo.join(".arz.toml"),
                format!("version = 1\n[components.api]\nopenapi = {openapi}\n"),
            )
            .unwrap();
            arz(&repo, "v1.0.0", "v1.2.0").assert().success();
            facts(&repo, "v1.0.0", "v1.2.0")["kinds"].clone()
        };
        let string = kinds("\"api/openapi.yaml\"");
        assert_eq!(string, kinds("[\"api/openapi.yaml\"]"));
        assert_eq!(string["contract"]["items"][0]["id"], "spec-removed");
    }

    // AC #3: a path hint marks the commits that touch its paths as action required, and the
    // implicit hints do the same for a breaking contract change and an added migration.
    #[test]
    fn path_hints_mark_the_affected_items_as_action_required() {
        let (_dir, repo) = fixture();
        arz(&repo, "v1.0.0", "v1.1.0").assert().success();
        let facts = facts(&repo, "v1.0.0", "v1.1.0");
        let consumers = facts["kinds"]["consumers"]["items"].as_array().unwrap();
        let hints: Vec<&str> = consumers
            .iter()
            .map(|item| item["hint"].as_str().unwrap())
            .collect();
        assert_eq!(hints, ["config-keys", "contract", "migrations"]);
        assert_eq!(
            consumers[0],
            json!({
                "hint": "config-keys",
                "action": "Add the new configuration keys before deploying.",
                "audiences": ["operations"],
                "paths": ["config/app.toml"],
                "commits": [commit(&repo, "feat(config): add the page size")],
            })
        );
        let mut breaking = vec![
            commit(&repo, "feat(api)!: remove /v1/old"),
            commit(&repo, "refactor(api): drop the legacy parameter"),
            commit(&repo, "feat(api): add POST /v1/items"),
        ];
        breaking.sort();
        assert_eq!(consumers[1]["paths"], json!(["api/openapi.yaml"]));
        assert_eq!(consumers[1]["commits"], json!(breaking));
        assert_eq!(
            consumers[1]["audiences"],
            json!(["engineering", "operations", "integrators"])
        );
        assert_eq!(
            consumers[2]["paths"],
            json!(["db/migrations/0002_items.sql"])
        );
    }

    // AC #5: oasdiff at another version than the pin is a problem with the surroundings.
    #[test]
    fn an_oasdiff_at_another_version_exits_3() {
        let (dir, repo) = fixture();
        let bin = dir.path().join("fake");
        std::fs::create_dir_all(&bin).unwrap();
        let fake = bin.join("oasdiff");
        std::fs::write(&fake, "#!/bin/sh\necho 'oasdiff version 9.9.9'\n").unwrap();
        Command::new("chmod")
            .arg("+x")
            .arg(&fake)
            .assert()
            .success();
        let mut path = OsString::from(&bin);
        path.push(":");
        path.push(std::env::var_os("PATH").unwrap_or_default());
        let output = arz(&repo, "v1.0.0", "v1.1.0")
            .env("PATH", path)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(3));
        assert!(stderr(&output).contains("error[tool-version]"));
        assert!(stderr(&output).contains("1.38.0"));
        assert!(!repo.join("release-notes").exists());
    }

    // AC #5: a missing oasdiff is reported, never skipped.
    #[test]
    fn a_missing_oasdiff_exits_3() {
        let (dir, repo) = fixture();
        let bin = bin_with(dir.path(), &["git", "git-cliff"]);
        let output = arz(&repo, "v1.0.0", "v1.1.0")
            .env("PATH", &bin)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
        assert!(stderr(&output).contains("error[tool-missing]"));
        assert!(stderr(&output).contains("oasdiff"));
        assert!(!repo.join("release-notes").exists());
    }

    // ARZ-28 AC #4: a spec that does not load names that file and ref; every other spec is still
    // compared, so each failure is reported, and the run exits 3 without facts.
    #[test]
    fn a_spec_that_does_not_load_names_the_file_and_ref_and_the_others_are_compared() {
        let (_dir, repo) = fixture();
        let output = arz(&repo, "broken-1", "broken-2").output().unwrap();
        assert_eq!(output.status.code(), Some(3));
        let message = stderr(&output);
        assert!(message.contains("error[tool-failed]"), "{message}");
        assert!(
            message.contains("oasdiff cannot load api/openapi.yaml at broken-1"),
            "{message}"
        );
        assert!(
            message.contains("oasdiff cannot load api/admin.json at broken-2"),
            "{message}"
        );
        assert!(!message.contains("partner.yaml"), "{message}");
        assert!(!repo.join("release-notes").exists());
    }

    // AC #4, SPEC §4.1: a contract whose $ref leaves the repository's git tree (a URL, a file URL,
    // an absolute path) is refused: oasdiff fetches and reads nothing outside it, and the run
    // exits 3 with nothing from the outside file in its output.
    #[test]
    fn a_contract_with_an_external_ref_is_refused() {
        let (dir, repo) = fixture();
        // Only the file under test, so no other spec's failure is in the output.
        std::fs::write(
            repo.join(".arz.toml"),
            "version = 1\n[components.api]\nopenapi = \"api/openapi.yaml\"\n",
        )
        .unwrap();
        let outside = dir.path().join("outside.yaml");
        std::fs::write(
            &outside,
            "X:\n  type: object\n  properties:\n    outside-marker: {type: string}\n",
        )
        .unwrap();
        let outside = outside.to_str().unwrap().to_owned();
        for (n, reference) in [
            "http://127.0.0.1:9/x.yaml#/X".to_owned(),
            format!("file://{outside}#/X"),
            format!("{outside}#/X"),
        ]
        .iter()
        .enumerate()
        {
            let spec = format!(
                "openapi: 3.0.3\ninfo: {{title: t, version: \"1\"}}\npaths:\n  /x:\n    get:\n      responses:\n        \"200\":\n          description: ok\n          content:\n            application/json:\n              schema: {{$ref: \"{reference}\"}}\n"
            );
            std::fs::write(repo.join("api/openapi.yaml"), spec).unwrap();
            git(&repo, &["add", "api/openapi.yaml"]);
            git(&repo, &["commit", "-q", "-m", "chore: refer outside"]);
            git(&repo, &["tag", &format!("external-{n}-a")]);
            git(
                &repo,
                &["commit", "-q", "--allow-empty", "-m", "chore: nothing"],
            );
            git(&repo, &["tag", &format!("external-{n}-b")]);
            let output = arz(
                &repo,
                &format!("external-{n}-a"),
                &format!("external-{n}-b"),
            )
            .output()
            .unwrap();
            assert_eq!(output.status.code(), Some(3), "{reference}");
            let message = stderr(&output);
            assert!(message.contains("error[tool-failed]"), "{message}");
            assert!(message.contains("external $ref not allowed"), "{message}");
            assert!(!message.contains("outside-marker"), "{message}");
            // A spec new in the range is loaded with the same refusal (ARZ-52): v1.2.0 has no
            // api/openapi.yaml.
            let output = arz(&repo, "v1.2.0", &format!("external-{n}-a"))
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(3), "{reference}");
            let message = stderr(&output);
            assert!(message.contains("external $ref not allowed"), "{message}");
            assert!(!message.contains("outside-marker"), "{message}");
            assert_eq!(
                message
                    .lines()
                    .filter(|line| line.starts_with("error["))
                    .count(),
                1,
                "{message}"
            );
            assert!(!repo.join("release-notes").exists());
        }
    }

    // AC #2: a contract at both ends with no change is produced with no items, and oasdiff ran.
    #[test]
    fn an_unchanged_contract_is_produced_with_no_changes() {
        let (_dir, repo) = fixture();
        arz(&repo, "v1.1.0~1", "v1.1.0").assert().success();
        let facts = facts(&repo, "v1.1.0~1", "v1.1.0");
        assert_eq!(
            facts["kinds"]["contract"],
            json!({ "status": "produced", "items": [] })
        );
        assert_eq!(facts["tools"]["oasdiff"], "1.38.0");
        let hints: Vec<&str> = facts["kinds"]["consumers"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["hint"].as_str().unwrap())
            .collect();
        assert_eq!(hints, Vec::<&str>::new());
    }

    // SPEC §3.1, §7.1: an openapi path that is a folder is a usage error, found before oasdiff
    // is looked for.
    #[test]
    fn an_openapi_path_that_is_a_folder_is_a_usage_error_before_any_tool() {
        let (dir, repo) = fixture();
        std::fs::write(
            repo.join(".arz.toml"),
            "version = 1\n[components.api]\nopenapi = \"api\"\n",
        )
        .unwrap();
        let bin = bin_with(dir.path(), &["git"]);
        let output = arz(&repo, "v1.0.0", "v1.1.0")
            .env("PATH", &bin)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
        let message = stderr(&output);
        assert!(message.contains("error[config-invalid]"), "{message}");
        assert!(message.contains("components.api.openapi"), "{message}");
    }

    // AC #1, SPEC §3.1: a glob naming a folder takes what is inside it, and a glob that starts
    // with a wildcard is looked for from the repository root.
    #[test]
    fn migrations_globs_may_name_a_folder_or_start_with_a_wildcard() {
        let (_dir, repo) = fixture();
        std::fs::write(
            repo.join(".arz.toml"),
            "version = 1\n[components.api]\nmigrations = [\"db/migrations\", \"**/seed.sql\"]\n",
        )
        .unwrap();
        arz(&repo, "v1.0.0", "v1.1.0").assert().success();
        let facts = facts(&repo, "v1.0.0", "v1.1.0");
        let paths: Vec<&str> = facts["kinds"]["migrations"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["path"].as_str().unwrap())
            .collect();
        assert_eq!(paths, ["db/migrations/0002_items.sql", "db/seed.sql"]);
    }

    // SPEC §6.1: a note rendered from the contract facts passes arz check, for every audience.
    #[test]
    fn notes_rendered_from_the_contract_facts_pass_the_check() {
        let (_dir, repo) = fixture();
        arz(&repo, "v1.0.0", "v1.1.0").assert().success();
        let written = facts_path(&repo, "v1.0.0", "v1.1.0");
        let mut render: Command = cargo_bin_cmd!("arz");
        let output = render
            .current_dir(&repo)
            .args(["render", "--facts", &written])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let notes = String::from_utf8(output.stdout).unwrap();
        let notes: Vec<&str> = notes.lines().collect();
        assert_eq!(notes.len(), 3);
        for note in notes {
            let text = std::fs::read_to_string(repo.join(note)).unwrap();
            assert!(
                text.contains("remove") || text.contains("removed"),
                "{note}"
            );
            let mut check: Command = cargo_bin_cmd!("arz");
            let checked = check
                .current_dir(&repo)
                .args(["check", "--facts", &written, note])
                .output()
                .unwrap();
            assert_eq!(
                checked.status.code(),
                Some(0),
                "{note}: {}",
                stderr(&checked)
            );
        }
    }

    // SPEC §3.2: the implicit hints' names are reserved.
    #[test]
    fn a_hint_named_like_an_implicit_hint_is_a_usage_error() {
        let (_dir, repo) = fixture();
        std::fs::write(
            repo.join(".arz.toml"),
            "version = 1\n[components.api]\n[[components.api.hints]]\nname = \"contract\"\npaths = [\"a\"]\naction = \"b\"\n",
        )
        .unwrap();
        let output = arz(&repo, "v1.0.0", "v1.1.0").output().unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(stderr(&output).contains("error[config-invalid]"));
    }

    // ARZ-50 AC #1: contract_changes is refused, before any tool, with what to do instead.
    #[test]
    fn contract_changes_is_refused_with_what_to_do_instead() {
        let (_dir, repo) = fixture();
        std::fs::write(
            repo.join(".arz.toml"),
            "version = 1\n[components.api]\ncontract_changes = \"api/contract-changes.json\"\n",
        )
        .unwrap();
        let output = arz(&repo, "v1.0.0", "v1.1.0").output().unwrap();
        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
        assert!(
            stderr(&output).contains("error[config-invalid]")
                && stderr(&output).contains("commit the OpenAPI file"),
            "{}",
            stderr(&output)
        );
    }
}
