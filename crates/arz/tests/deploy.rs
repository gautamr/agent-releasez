//! Command tests for deploys (ARZ-7): `arz tag` and the `arz facts` ranges anchored on deploy
//! tags, on `fixtures/repos/deploys.sh`, whose header lists its tags.
//!
//! git-cliff must be on `PATH` at the pinned version: `mise run test` provides it.

#[cfg(test)]
#[expect(
    clippy::disallowed_methods,
    reason = "command tests build fixture repositories and read the files arz writes"
)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::process::Output;
    use std::sync::atomic::{AtomicU32, Ordering};

    use assert_cmd::Command;
    use assert_cmd::cargo::cargo_bin_cmd;
    use serde_json::Value;

    const FIRST: &str = "deploy/api/production/20260101T030000Z";
    const SECOND: &str = "deploy/api/production/20260101T060000Z";
    const BUILD_41: &str = "deploy/mobile/beta/20260101T080000Z";
    const BUILD_42: &str = "deploy/mobile/beta/20260101T100000Z";
    const RUN_URL: &str = "https://github.com/example/app/actions/runs/123";

    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let dir = std::env::temp_dir().join(format!(
                "arz-deploy-test-{}-{}",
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

    fn workspace() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn fixture() -> (TestDir, PathBuf) {
        let dir = TestDir::new();
        let repo = dir.0.join("deploys");
        Command::new("sh")
            .arg(workspace().join("fixtures/repos/deploys.sh"))
            .arg(&repo)
            .assert()
            .success();
        (dir, repo)
    }

    fn git_output(dir: &Path, args: &[&str]) -> Output {
        Command::new("git")
            .current_dir(dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "Fixture")
            .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
            .env("GIT_COMMITTER_NAME", "Fixture")
            .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
            .args(args)
            .output()
            .unwrap()
    }

    fn git(dir: &Path, args: &[&str]) -> String {
        let output = git_output(dir, args);
        assert!(output.status.success(), "git {args:?}: {output:?}");
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    fn arz(repo: &Path, args: &[&str]) -> Output {
        let mut command: Command = cargo_bin_cmd!("arz");
        command.current_dir(repo).write_stdin("").args(args);
        command.output().unwrap()
    }

    fn stdout(output: &Output) -> String {
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    fn stderr(output: &Output) -> String {
        String::from_utf8_lossy(&output.stderr).into_owned()
    }

    fn deploy_tags(repo: &Path) -> String {
        git(repo, &["tag", "--list", "deploy/*"])
    }

    fn commit_of(repo: &Path, reference: &str) -> String {
        git(repo, &["rev-parse", &format!("{reference}^{{commit}}")])
    }

    /// `arz tag` for api in production at `commit`, at the fixed time `at`.
    fn tag_api(repo: &Path, commit: &str, at: &str, extra: &[&str]) -> Output {
        let args = [
            &[
                "tag",
                "--component",
                "api",
                "--environment",
                "production",
                "--commit",
                commit,
                "--debug-at",
                at,
            ][..],
            extra,
        ]
        .concat();
        arz(repo, &args)
    }

    /// The facts `arz facts <args>` writes, parsed.
    fn facts(repo: &Path, args: &[&str]) -> Value {
        let output = arz(repo, &[&["facts"][..], args].concat());
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let path = stdout(&output).trim().to_owned();
        serde_json::from_str(&std::fs::read_to_string(repo.join(path)).unwrap()).unwrap()
    }

    fn deliveries(facts: &Value) -> Vec<String> {
        facts["kinds"]["commits"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["delivery"].as_str().unwrap().to_owned())
            .collect()
    }

    // AC #1: without a confirmation, or with an empty one, arz tag refuses (exit 4) and creates
    // no tag.
    #[test]
    fn no_tag_before_the_deploy_is_confirmed() {
        let (_dir, repo) = fixture();
        let before = deploy_tags(&repo);
        for extra in [&[][..], &["--confirmed-by", "  "][..]] {
            let output = tag_api(&repo, "HEAD", "20260102T000000Z", extra);
            assert_eq!(output.status.code(), Some(4), "{}", stderr(&output));
            assert!(
                stderr(&output).contains("error[deploy-unconfirmed]"),
                "{}",
                stderr(&output)
            );
            assert_eq!(stdout(&output), "");
        }
        assert_eq!(deploy_tags(&repo), before);
    }

    // AC #2: a tag that exists is never moved: the second run on another commit is refused and
    // the tag stays where it was; arz tag has no way to move or delete a tag.
    #[test]
    fn an_existing_tag_is_never_moved_or_deleted() {
        let (_dir, repo) = fixture();
        let created = tag_api(
            &repo,
            "HEAD",
            "20260102T000000Z",
            &["--confirmed-by", RUN_URL],
        );
        assert_eq!(created.status.code(), Some(0), "{}", stderr(&created));
        let name = "deploy/api/production/20260102T000000Z";
        assert_eq!(stdout(&created), format!("{name}\n"));
        let head = commit_of(&repo, "HEAD");
        assert_eq!(commit_of(&repo, name), head);

        let again = tag_api(
            &repo,
            "HEAD~1",
            "20260102T000000Z",
            &["--confirmed-by", RUN_URL],
        );
        assert_eq!(again.status.code(), Some(4), "{}", stderr(&again));
        assert!(
            stderr(&again).contains("error[tag-exists]"),
            "{}",
            stderr(&again)
        );
        assert_eq!(commit_of(&repo, name), head);

        let help = stdout(&arz(&repo, &["tag", "--help"]));
        for flag in ["--force", "--delete", "--move", "--debug-at"] {
            assert!(!help.contains(flag), "{flag} in {help}");
        }
    }

    // AC #3: a component with no endpoint anchors on the deploy tag written at upload with its
    // build number: the tag carries it, and --build finds the range ending at that upload.
    #[test]
    fn a_build_number_anchors_a_component_without_an_endpoint() {
        let (_dir, repo) = fixture();
        let output = arz(
            &repo,
            &[
                "tag",
                "--component",
                "mobile",
                "--environment",
                "beta",
                "--commit",
                "HEAD",
                "--build",
                "43",
                "--confirmed-by",
                RUN_URL,
                "--debug-at",
                "20260102T000000Z",
            ],
        );
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let message = git(
            &repo,
            &[
                "tag",
                "--list",
                "--format=%(contents)",
                "deploy/mobile/beta/20260102T000000Z",
            ],
        );
        assert!(message.contains("\nBuild: 43"), "{message}");

        let uploaded = facts(
            &repo,
            &["--component", "mobile", "--deploy", "beta", "--build", "43"],
        );
        assert_eq!(uploaded["range"]["to"]["source"], "build");
        assert_eq!(
            uploaded["range"]["to"]["ref"],
            "deploy/mobile/beta/20260102T000000Z"
        );
        assert_eq!(uploaded["range"]["from"]["ref"], BUILD_42);

        let found = facts(
            &repo,
            &["--component", "mobile", "--deploy", "beta", "--build", "42"],
        );
        assert_eq!(found["range"]["to"]["source"], "build");
        assert_eq!(found["range"]["to"]["ref"], BUILD_42);
        assert_eq!(found["range"]["from"]["source"], "deploy-tag");
        assert_eq!(found["range"]["from"]["ref"], BUILD_41);
        assert_eq!(found["range"]["environment"], "beta");
        assert_eq!(deliveries(&found), ["deployed"]);

        // A build anchor needs the build number, and a deploy-tag anchor takes none.
        let missing = arz(
            &repo,
            &[
                "tag",
                "--component",
                "mobile",
                "--environment",
                "beta",
                "--commit",
                "HEAD",
                "--confirmed-by",
                RUN_URL,
            ],
        );
        assert_eq!(missing.status.code(), Some(2), "{}", stderr(&missing));
        let extra = tag_api(
            &repo,
            "HEAD",
            "20260103T000000Z",
            &["--confirmed-by", RUN_URL, "--build", "7"],
        );
        assert_eq!(extra.status.code(), Some(2), "{}", stderr(&extra));
        let unknown = facts_output(
            &repo,
            &["--component", "mobile", "--deploy", "beta", "--build", "99"],
        );
        assert_eq!(unknown.status.code(), Some(2), "{}", stderr(&unknown));
        assert!(stderr(&unknown).contains("99"), "{}", stderr(&unknown));
    }

    fn facts_output(repo: &Path, args: &[&str]) -> Output {
        arz(repo, &[&["facts"][..], args].concat())
    }

    // AC #4: the previous deploy tag starts the range, so consecutive deploys form a chain whose
    // links meet; every commit of a deploy range is deployed; --since-deploy shows what the next
    // deploy would add, not deployed.
    #[test]
    fn consecutive_deploys_form_a_chain_of_ranges() {
        let (_dir, repo) = fixture();
        let first = facts(&repo, &["--component", "api", "--deploy", "production"]);
        assert_eq!(first["range"]["from"]["ref"], FIRST);
        assert_eq!(first["range"]["to"]["ref"], SECOND);
        assert_eq!(first["range"]["from"]["source"], "deploy-tag");
        assert_eq!(first["range"]["to"]["source"], "deploy-tag");
        assert_eq!(first["range"]["environment"], "production");
        assert_eq!(deliveries(&first), ["deployed", "deployed"]);

        let pending = facts(
            &repo,
            &["--component", "api", "--since-deploy", "production"],
        );
        assert_eq!(pending["range"]["from"]["ref"], SECOND);
        assert_eq!(pending["range"]["to"]["ref"], "HEAD");
        assert_eq!(pending["range"]["environment"], Value::Null);
        assert_eq!(deliveries(&pending), ["committed", "committed"]);

        let output = tag_api(
            &repo,
            "HEAD",
            "20260102T000000Z",
            &["--confirmed-by", RUN_URL],
        );
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let second = facts(&repo, &["--component", "api", "--deploy", "production"]);
        assert_eq!(second["range"]["from"]["ref"], first["range"]["to"]["ref"]);
        assert_eq!(
            second["range"]["from"]["commit"],
            first["range"]["to"]["commit"]
        );
        assert_eq!(
            second["range"]["to"]["ref"],
            "deploy/api/production/20260102T000000Z"
        );
        assert_eq!(
            second["range"]["to"]["commit"],
            pending["range"]["to"]["commit"]
        );
        assert_eq!(
            second["kinds"]["commits"]["items"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        assert_eq!(deliveries(&second), ["deployed", "deployed"]);
    }

    // AC #4 edge cases: an environment the component does not have, an endpoint anchor (not
    // built), no deploy tag yet, and a tag that is not one arz would write, which is left out
    // with a warning.
    #[test]
    fn deploy_ranges_refuse_what_they_cannot_anchor() {
        let (_dir, repo) = fixture();
        let unknown = facts_output(&repo, &["--component", "api", "--deploy", "qa"]);
        assert_eq!(unknown.status.code(), Some(2), "{}", stderr(&unknown));
        assert!(
            stderr(&unknown).contains("production, staging"),
            "{}",
            stderr(&unknown)
        );

        let endpoint = facts_output(&repo, &["--component", "api", "--deploy", "staging"]);
        assert_eq!(endpoint.status.code(), Some(2), "{}", stderr(&endpoint));
        assert!(
            stderr(&endpoint).contains("config-unsupported"),
            "{}",
            stderr(&endpoint)
        );

        git(&repo, &["tag", "deploy/api/production/20991231T235959Z"]);
        git(
            &repo,
            &[
                "tag",
                "-a",
                "deploy/api/production/latest",
                "-m",
                "not a stamp",
            ],
        );
        let output = facts_output(&repo, &["--component", "api", "--deploy", "production"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let warnings = stderr(&output);
        assert!(
            warnings.contains("warning[deploy-tag-ignored]"),
            "{warnings}"
        );
        assert!(warnings.contains("20991231T235959Z"), "{warnings}");
        let path = stdout(&output).trim().to_owned();
        let found: Value =
            serde_json::from_str(&std::fs::read_to_string(repo.join(path)).unwrap()).unwrap();
        assert_eq!(found["range"]["to"]["ref"], SECOND);

        let (_other, fresh) = fixture();
        git(&fresh, &["tag", "-d", FIRST, SECOND]);
        let none = facts_output(&fresh, &["--component", "api", "--deploy", "production"]);
        assert_eq!(none.status.code(), Some(2), "{}", stderr(&none));
        assert!(
            stderr(&none).contains("deploy/api/production/"),
            "{}",
            stderr(&none)
        );
    }

    // AC #5: the confirmation a deploy workflow passes, its run's URL, is in the tag message;
    // a confirmation that is not one line is a usage error.
    #[test]
    fn the_confirmation_is_recorded_in_the_tag() {
        let (_dir, repo) = fixture();
        let output = tag_api(
            &repo,
            "HEAD",
            "20260102T000000Z",
            &["--confirmed-by", RUN_URL, "--format", "json"],
        );
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let result: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(result["tag"], "deploy/api/production/20260102T000000Z");
        let message = git(
            &repo,
            &[
                "tag",
                "--list",
                "--format=%(contents)",
                "deploy/api/production/20260102T000000Z",
            ],
        );
        assert_eq!(
            message,
            format!("Deploy of api to production\n\nConfirmed-by: {RUN_URL}")
        );
        assert_eq!(
            git(
                &repo,
                &["cat-file", "-t", "deploy/api/production/20260102T000000Z"]
            ),
            "tag"
        );

        let forged = tag_api(
            &repo,
            "HEAD",
            "20260103T000000Z",
            &["--confirmed-by", "run 1\nBuild: 9"],
        );
        assert_eq!(forged.status.code(), Some(2), "{}", stderr(&forged));
        assert_eq!(deploy_tags(&repo).lines().count(), 5);
    }

    // AC #6: arz tag creates the tag only; --push pushes that one tag, and a remote it cannot
    // write to fails clearly (exit 3) with the tag left local.
    #[test]
    fn pushing_is_separate_and_explicit() {
        let (dir, repo) = fixture();
        let remote = dir.0.join("remote.git");
        git(&dir.0, &["init", "-q", "--bare", remote.to_str().unwrap()]);
        git(
            &repo,
            &["remote", "add", "origin", remote.to_str().unwrap()],
        );

        let local = tag_api(
            &repo,
            "HEAD",
            "20260102T000000Z",
            &["--confirmed-by", RUN_URL],
        );
        assert_eq!(local.status.code(), Some(0), "{}", stderr(&local));
        assert_eq!(git(&remote, &["tag", "--list"]), "");

        let pushed = tag_api(
            &repo,
            "HEAD",
            "20260103T000000Z",
            &["--confirmed-by", RUN_URL, "--push"],
        );
        assert_eq!(pushed.status.code(), Some(0), "{}", stderr(&pushed));
        assert_eq!(
            git(&remote, &["tag", "--list"]),
            "deploy/api/production/20260103T000000Z"
        );

        // A remote that refuses every push, as one without write access does: the tag stays local,
        // its name is still the result, and the message says what the job needs.
        let read_only = dir.0.join("read-only.git");
        git(
            &dir.0,
            &["init", "-q", "--bare", read_only.to_str().unwrap()],
        );
        let hook = read_only.join("hooks/pre-receive");
        std::fs::write(&hook, "#!/bin/sh\necho 'permission denied' >&2\nexit 1\n").unwrap();
        Command::new("chmod")
            .arg("+x")
            .arg(&hook)
            .assert()
            .success();
        git(
            &repo,
            &["remote", "add", "readonly", read_only.to_str().unwrap()],
        );
        let refused = tag_api(
            &repo,
            "HEAD",
            "20260104T000000Z",
            &[
                "--confirmed-by",
                RUN_URL,
                "--push",
                "--remote",
                "readonly",
                "--format",
                "json",
            ],
        );
        assert_eq!(refused.status.code(), Some(3), "{}", stderr(&refused));
        let result: Value = serde_json::from_slice(&refused.stdout).unwrap();
        assert_eq!(result["tag"], "deploy/api/production/20260104T000000Z");
        let message = result["problems"][0]["message"].as_str().unwrap();
        assert_eq!(result["problems"][0]["code"], "tool-failed");
        assert!(message.contains("contents: write"), "{message}");
        assert!(message.contains("not pushed"), "{message}");
        assert!(deploy_tags(&repo).contains("deploy/api/production/20260104T000000Z"));
        assert_eq!(git(&read_only, &["tag", "--list"]), "");

        // A remote that is not configured, or not a name, is a usage error found before tagging.
        for remote in ["upstream", "https://token@example.test/repo.git", "--all"] {
            let wrong = tag_api(
                &repo,
                "HEAD",
                "20260105T000000Z",
                &["--confirmed-by", RUN_URL, "--push", "--remote", remote],
            );
            assert_eq!(wrong.status.code(), Some(2), "{remote}: {}", stderr(&wrong));
            assert!(!stderr(&wrong).contains("token@"), "{}", stderr(&wrong));
        }
        assert!(!deploy_tags(&repo).contains("20260105T000000Z"));
    }

    // Tags come from the repository, so only what arz tag writes counts as a deploy: a ref to
    // another environment's tag object, a tag of a tag, a timestamp that does not exist, a
    // message without one confirmation, for another environment or with an unreadable build
    // are all left out.
    #[test]
    fn only_tags_arz_tag_writes_count_as_deploys() {
        let (_dir, repo) = fixture();
        let staging_object = git(&repo, &["rev-parse", BUILD_42]);
        git(
            &repo,
            &[
                "update-ref",
                "refs/tags/deploy/api/production/20991231T000000Z",
                &staging_object,
            ],
        );
        git(
            &repo,
            &[
                "tag",
                "-a",
                "deploy/api/production/20991231T010000Z",
                "-m",
                "Deploy of api to production\n\nConfirmed-by: nested",
                SECOND,
            ],
        );
        let forged = [
            (
                "20261340T000000Z",
                "Deploy of api to production\n\nConfirmed-by: x",
            ),
            ("20991231T020000Z", "Deploy of api to production"),
            (
                "20991231T030000Z",
                "Deploy of mobile to beta\n\nConfirmed-by: x",
            ),
            (
                "20991231T040000Z",
                "Deploy of api to production\n\nConfirmed-by: x\nBuild: a b",
            ),
        ];
        for (stamp, message) in forged {
            git(
                &repo,
                &[
                    "tag",
                    "-a",
                    &format!("deploy/api/production/{stamp}"),
                    "-m",
                    message,
                    "HEAD",
                ],
            );
        }
        let output = facts_output(&repo, &["--component", "api", "--deploy", "production"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let warnings = stderr(&output);
        assert_eq!(
            warnings.matches("warning[deploy-tag-ignored]").count(),
            6,
            "{warnings}"
        );
        let path = stdout(&output).trim().to_owned();
        let found: Value =
            serde_json::from_str(&std::fs::read_to_string(repo.join(path)).unwrap()).unwrap();
        assert_eq!(found["range"]["from"]["ref"], FIRST);
        assert_eq!(found["range"]["to"]["ref"], SECOND);
    }

    // The facts of a deploy are byte for byte the reviewed snapshot.
    #[test]
    fn deploy_facts_match_the_snapshot() {
        let (_dir, repo) = fixture();
        let output = facts_output(&repo, &["--component", "api", "--deploy", "production"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let path = stdout(&output).trim().to_owned();
        assert_eq!(
            std::fs::read_to_string(repo.join(path)).unwrap(),
            std::fs::read_to_string(
                workspace().join("fixtures/expected/deploys-api-production.json")
            )
            .unwrap()
        );
    }

    // AC #7 (with actionlint and zizmor in `mise run workflows:lint`): the example tags only
    // after the deploy job succeeded, with contents: write on the tag job alone. Since ARZ-14 the
    // job runs `arz tag` through the arz Action.
    #[test]
    fn the_example_workflow_tags_after_the_deploy_with_write_access_on_that_job_only() {
        let workflow =
            std::fs::read_to_string(workspace().join("docs/examples/deploy.yml")).unwrap();
        assert!(
            workflow.contains("permissions:\n  contents: read"),
            "{workflow}"
        );
        assert_eq!(workflow.matches("contents: write").count(), 1, "{workflow}");
        let tag_job = workflow.split("\n  tag:\n").nth(1).expect("a tag job");
        assert!(tag_job.contains("needs: deploy"), "{tag_job}");
        assert!(tag_job.contains("contents: write"), "{tag_job}");
        assert!(tag_job.contains("command: tag"), "{tag_job}");
        assert!(tag_job.contains("--confirmed-by"), "{tag_job}");
    }
}
