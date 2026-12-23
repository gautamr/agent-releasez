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
            .stderr("");
        assert_eq!(
            std::fs::read(repo.join(&written)).unwrap(),
            std::fs::read(workspace().join("fixtures/expected/contract-v1.0.0..v1.1.0.json"))
                .unwrap()
        );
    }

    /// A repository whose component `api` reads its contract changes from a committed file
    /// (ARZ-45): v1.0.0 has no file, v1.1.0 adds it after a route change, v1.2.0 leaves it
    /// alone, v1.3.0 breaks its shape.
    fn changes_file_repo() -> (TestDir, PathBuf) {
        let dir = TestDir::new();
        let repo = dir.path().join("changes");
        std::fs::create_dir_all(repo.join("src")).unwrap();
        std::fs::create_dir_all(repo.join("api")).unwrap();
        git(&repo, &["init", "-q", "-b", "main"]);
        let write = |path: &str, text: &str| std::fs::write(repo.join(path), text).unwrap();
        let commit = |subject: &str| {
            git(&repo, &["add", "-A"]);
            git(&repo, &["commit", "-q", "-m", subject]);
        };
        write(
            ".arz.toml",
            "version = 1\naudiences = [\"engineering\", \"integrators\"]\n[components.api]\ncontract_changes = \"api/contract-changes.json\"\ntags = \"v*\"\nversion_rule = \"contract\"\n",
        );
        write("src/routes.ts", "old\n");
        commit("chore: start");
        write("README.md", "x\n");
        commit("docs: a readme");
        git(&repo, &["tag", "v1.0.0"]);
        write("src/routes.ts", "new\n");
        commit("feat(api): replace the old route");
        write(
            "api/contract-changes.json",
            r#"{"changes": [
  {"id": "api-path-removed-without-deprecation", "impact": "breaking", "level": "error", "operation": "GET /v1/old", "text": "the old route is rolled out of service", "spec": "public", "paths": ["src/routes.ts"]},
  {"id": "endpoint-added", "impact": "compatible", "level": "info", "operation": "GET /v2/items", "text": "endpoint added", "spec": "public"}
]}
"#,
        );
        commit("docs(api): record the contract changes");
        git(&repo, &["tag", "v1.1.0"]);
        write("README.md", "y\n");
        commit("docs: touch the readme");
        git(&repo, &["tag", "v1.2.0"]);
        write(
            "api/contract-changes.json",
            r#"{"changes": [{"id": "x", "impact": "breaking", "level": "info", "operation": null, "text": "t", "spec": "public"}]}"#,
        );
        commit("docs(api): a wrong contract change");
        git(&repo, &["tag", "v1.3.0"]);
        (dir, repo)
    }

    // ARZ-45 AC #1, #2 and #3: contract changes come from the committed file, each citing the
    // commits that changed the files it names, and the facts say where they came from.
    #[test]
    fn contract_changes_come_from_a_committed_file() {
        let (_dir, repo) = changes_file_repo();
        arz(&repo, "v1.0.0", "v1.1.0").assert().success().stderr("");
        let first = facts(&repo, "v1.0.0", "v1.1.0");
        let route = commit(&repo, "feat(api): replace the old route");
        let record = commit(&repo, "docs(api): record the contract changes");
        assert_eq!(
            first["kinds"]["contract"],
            json!({
                "status": "produced",
                "items": [
                    {
                        "id": "api-path-removed-without-deprecation",
                        "impact": "breaking",
                        "level": "error",
                        "operation": "GET /v1/old",
                        "text": "the old route is rolled out of service",
                        "commits": [route],
                        "spec": "public",
                    },
                    {
                        "id": "endpoint-added",
                        "impact": "compatible",
                        "level": "info",
                        "operation": "GET /v2/items",
                        "text": "endpoint added",
                        "commits": [record],
                        "spec": "public",
                    },
                ],
            })
        );
        let blob = git(&repo, &["rev-parse", "v1.1.0:api/contract-changes.json"]);
        assert_eq!(
            first["contract_changes"],
            json!({ "path": "api/contract-changes.json", "blob": blob })
        );
        assert!(
            first["tools"].get("oasdiff").is_none(),
            "{}",
            first["tools"]
        );
        let consumers = &first["kinds"]["consumers"]["items"];
        assert_eq!(consumers[0]["hint"], "contract");
        assert_eq!(consumers[0]["paths"], json!(["api/contract-changes.json"]));
        // A range that leaves the file alone has no contract change: the changes of v1.1.0 are
        // not repeated.
        arz(&repo, "v1.1.0", "v1.2.0").assert().success();
        let later = facts(&repo, "v1.1.0", "v1.2.0");
        assert_eq!(
            later["kinds"]["contract"],
            json!({ "status": "produced", "items": [] })
        );
        assert_eq!(
            later["contract_changes"]["path"],
            "api/contract-changes.json"
        );
    }

    // ARZ-45 AC #1: a file that breaks the shape, or no file at the second end, is
    // config-invalid (exit 2) and names the item or the file.
    #[test]
    fn a_wrong_or_missing_changes_file_is_config_invalid() {
        let (dir, repo) = changes_file_repo();
        let output = arz(&repo, "v1.2.0", "v1.3.0").output().unwrap();
        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
        let message = stderr(&output);
        assert!(message.contains("error[config-invalid]"), "{message}");
        assert!(
            message.contains("changes[0] (\"x\"): impact breaking does not agree with level info"),
            "{message}"
        );
        // A usage problem comes before a missing tool (SPEC §7.1): the file is checked with git
        // before git-cliff is looked for.
        let bin = bin_with(dir.path(), &["git"]);
        let output = arz(&repo, "v1.2.0", "v1.3.0")
            .env("PATH", &bin)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
        assert!(
            stderr(&output).contains("changes[0]"),
            "{}",
            stderr(&output)
        );
        let output = arz(&repo, "v1.0.0~1", "v1.0.0").output().unwrap();
        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
        assert!(
            stderr(&output).contains(
                "contract_changes names api/contract-changes.json, which is not a file at"
            ),
            "{}",
            stderr(&output)
        );
    }

    // ARZ-45 (its review): arz version's contract rule reads the changes file: a breaking change
    // since the last release is a major bump, and a range that leaves the file alone has nothing
    // to release, with a message that names the file.
    #[test]
    fn arz_version_reads_the_changes_file() {
        let (_dir, repo) = changes_file_repo();
        let version = |to: &str| {
            let mut command: Command = cargo_bin_cmd!("arz");
            command
                .current_dir(&repo)
                .args(["version", "--component", "api", "--to-ref", to])
                .output()
                .unwrap()
        };
        git(&repo, &["tag", "-d", "v1.1.0", "v1.2.0", "v1.3.0"]);
        let record = commit(&repo, "docs(api): record the contract changes");
        let output = version(&record);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(String::from_utf8_lossy(&output.stdout), "2.0.0\n");
        git(&repo, &["tag", "v1.1.0", &record]);
        let output = version(&commit(&repo, "docs: touch the readme"));
        assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
        assert!(
            stderr(&output).contains("the range did not change api/contract-changes.json"),
            "{}",
            stderr(&output)
        );
    }

    // ARZ-45 AC #2: arz check gates a line about a change from the file as for oasdiff's: the
    // rendered notes pass, and quoting the change's text while citing another commit is a claim.
    #[test]
    fn arz_check_gates_changes_from_a_committed_file() {
        let (_dir, repo) = changes_file_repo();
        arz(&repo, "v1.0.0", "v1.1.0").assert().success();
        let written = facts_path(&repo, "v1.0.0", "v1.1.0");
        let run = |args: &[&str]| {
            let mut command: Command = cargo_bin_cmd!("arz");
            command.current_dir(&repo).args(args).output().unwrap()
        };
        assert_eq!(run(&["render", "--facts", &written]).status.code(), Some(0));
        let folder = written.trim_end_matches("facts.json");
        let integrators = format!("{folder}integrators.md");
        let rendered = std::fs::read_to_string(repo.join(&integrators)).unwrap();
        assert!(rendered.contains("rolled out of service"), "{rendered}");
        let output = run(&["check", "--facts", &written, &integrators]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let short = |subject: &str| commit(&repo, subject).get(..7).unwrap().to_owned();
        let note = "notes.md";
        std::fs::write(
            repo.join(note),
            format!(
                "- “the old route is rolled out of service” [{}]\n- “the old route is rolled out of service” [{}]\n",
                short("feat(api): replace the old route"),
                short("docs(api): record the contract changes"),
            ),
        )
        .unwrap();
        let output = run(&["check", "--facts", &written, note]);
        assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
        let message = stderr(&output);
        assert!(
            message.contains("error[unsupported-deployed]: notes.md:2:"),
            "{message}"
        );
        assert!(!message.contains("notes.md:1:"), "{message}");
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
        arz(&repo, "v1.0.0", "v1.1.0").assert().success();
        let facts = facts(&repo, "v1.0.0", "v1.1.0");
        assert_eq!(
            facts["kinds"]["contract"],
            json!({ "status": "unavailable", "reason": "no-openapi-file", "items": [] })
        );
        // oasdiff is not needed, so it did not run.
        assert!(facts["tools"].get("oasdiff").is_none());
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
}
