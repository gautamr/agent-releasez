//! Command tests for `arz write --engine api` against a stub of the Messages API in this process.
//! No test calls the real API or needs a key: the key is a made-up value, and a hidden
//! `--debug-api-url` (debug builds only) points arz at the stub.
//!
//! git-cliff must be on `PATH` at the pinned version, and curl on `PATH`: `mise run test`
//! provides the first, and macOS and GitHub runners the second.

#[cfg(test)]
#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "command tests build fixture repositories, read what arz writes and serve a stub API"
)]
mod tests {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::{Arc, Mutex};

    use assert_cmd::Command;
    use assert_cmd::cargo::cargo_bin_cmd;
    use serde_json::{Value, json};

    const FOLDER: &str = "release-notes/default/57e6dcab4169..62e83bf1974a";
    const CONFIG: &str = "version = 1\naudiences = [\"engineering\", \"stakeholders\"]\nboard = { path = \"backlog\" }\n";
    /// A made-up key: never a real one.
    const KEY: &str = "sk-ant-test-not-a-real-key-0123456789";
    const UNCITED: &str = "# Release note\n\nEverything got better.\n";

    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let dir = std::env::temp_dir().join(format!(
                "arz-write-{}-{}",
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

    /// One request the stub received.
    #[derive(Debug, Clone)]
    struct Seen {
        head: String,
        body: Value,
    }

    /// A stub of the Messages API: it answers each request with the next canned response and
    /// records what it received.
    struct Stub {
        url: String,
        seen: Arc<Mutex<Vec<Seen>>>,
    }

    impl Stub {
        /// Answers with each (status, body) in turn; past the last, with a 500.
        fn serve(answers: Vec<(u16, Value)>) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("http://{}/v1/messages", listener.local_addr().unwrap());
            let seen = Arc::new(Mutex::new(Vec::new()));
            let record = Arc::clone(&seen);
            std::thread::spawn(move || {
                let mut answers = answers.into_iter();
                for stream in listener.incoming() {
                    let Ok(mut stream) = stream else { return };
                    let mut reader = BufReader::new(stream.try_clone().unwrap());
                    let mut head = String::new();
                    loop {
                        let mut line = String::new();
                        if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                            break;
                        }
                        head.push_str(&line);
                    }
                    let lower = head.to_ascii_lowercase();
                    if lower.contains("expect: 100-continue") {
                        stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n").unwrap();
                    }
                    let length = lower
                        .lines()
                        .find_map(|line| line.strip_prefix("content-length: "))
                        .and_then(|value| value.trim().parse::<usize>().ok())
                        .unwrap_or(0);
                    let mut body = vec![0; length];
                    reader.read_exact(&mut body).unwrap();
                    record.lock().unwrap().push(Seen {
                        head: head.clone(),
                        body: serde_json::from_slice(&body).unwrap_or(Value::Null),
                    });
                    let (status, answer) = answers
                        .next()
                        .unwrap_or((500, json!({"type": "error", "error": {"type": "api_error", "message": "no more answers"}})));
                    let text = answer.to_string();
                    let reply = format!(
                        "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{text}",
                        text.len()
                    );
                    stream.write_all(reply.as_bytes()).unwrap();
                }
            });
            Self { url, seen }
        }

        fn seen(&self) -> Vec<Seen> {
            self.seen.lock().unwrap().clone()
        }
    }

    /// A Messages API answer whose one text block is `text`.
    fn answer(text: &str) -> (u16, Value) {
        (
            200,
            json!({
                "id": "msg_test", "type": "message", "role": "assistant", "model": "stub",
                "content": [{"type": "text", "text": text}],
                "stop_reason": "end_turn",
                "usage": {"input_tokens": 1, "output_tokens": 1}
            }),
        )
    }

    fn workspace() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// The board fixture with `config`, its facts for v1.0.0..v1.1.0, and the rendered notes,
    /// which pass the check and so stand in for a good draft.
    fn board_with_facts(config: &str) -> (TestDir, PathBuf, String) {
        let dir = TestDir::new();
        let repo = dir.0.join("board");
        Command::new("sh")
            .arg(workspace().join("fixtures/repos/board.sh"))
            .arg(&repo)
            .assert()
            .success();
        std::fs::write(repo.join(".arz.toml"), config).unwrap();
        let output = arz(&repo)
            .args(["facts", "--from-ref", "v1.0.0", "--to-ref", "v1.1.0"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        let facts = String::from_utf8(output.stdout).unwrap().trim().to_owned();
        arz(&repo)
            .args(["render", "--facts", &facts])
            .assert()
            .success();
        (dir, repo, facts)
    }

    fn rendered(repo: &Path, audience: &str) -> String {
        std::fs::read_to_string(repo.join(FOLDER).join(format!("{audience}.md"))).unwrap()
    }

    fn arz(repo: &Path) -> Command {
        let mut command: Command = cargo_bin_cmd!("arz");
        command
            .current_dir(repo)
            .write_stdin("")
            .env_remove("ANTHROPIC_API_KEY");
        command
    }

    /// `arz write --engine api` against the stub, with the key set.
    fn write(repo: &Path, stub: &Stub, facts: &str, extra: &[&str]) -> std::process::Output {
        arz(repo)
            .env("ANTHROPIC_API_KEY", KEY)
            .args([
                "write",
                "--engine",
                "api",
                "--facts",
                facts,
                "--debug-api-url",
                &stub.url,
            ])
            .args(extra)
            .output()
            .unwrap()
    }

    fn stdout(output: &std::process::Output) -> String {
        String::from_utf8_lossy(&output.stdout).into_owned()
    }

    fn stderr(output: &std::process::Output) -> String {
        String::from_utf8_lossy(&output.stderr).into_owned()
    }

    fn written(repo: &Path, audience: &str) -> Option<String> {
        std::fs::read_to_string(repo.join(FOLDER).join(format!("{audience}.model.md"))).ok()
    }

    // AC #1: a draft is saved only when it passes arz check. A failing draft goes back to the
    // model once with the rejected lines; when the revision fails too, nothing is written and
    // the rejected lines are named.
    #[test]
    fn a_draft_is_saved_only_when_it_passes_the_check() {
        let (_dir, repo, facts) = board_with_facts(CONFIG);
        let good = rendered(&repo, "engineering");

        let stub = Stub::serve(vec![answer(&good)]);
        let output = write(&repo, &stub, &facts, &["--audience", "engineering"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(stdout(&output), format!("{FOLDER}/engineering.model.md\n"));
        assert_eq!(
            written(&repo, "engineering").as_deref(),
            Some(good.as_str())
        );
        assert_eq!(written(&repo, "engineering.md"), None);
        let seen = stub.seen();
        assert_eq!(seen.len(), 1);
        let request = &seen[0].body;
        let prompt = cargo_bin_cmd!("arz")
            .current_dir(&repo)
            .args(["prompt", "--audience", "engineering"])
            .output()
            .unwrap();
        assert_eq!(request["system"], stdout(&prompt));
        let asked = request["messages"][0]["content"].as_str().unwrap();
        let facts_text = std::fs::read_to_string(repo.join(&facts)).unwrap();
        let facts_json: Value = serde_json::from_str(&facts_text).unwrap();
        let inside = asked
            .split_once("<facts>\n")
            .and_then(|(_, rest)| rest.split_once("\n</facts>"))
            .map(|(inside, _)| inside)
            .unwrap();
        assert_eq!(serde_json::from_str::<Value>(inside).unwrap(), facts_json);

        // A fenced draft is unwrapped, and a failing one is revised once.
        std::fs::remove_file(repo.join(FOLDER).join("engineering.model.md")).unwrap();
        let stub = Stub::serve(vec![
            answer(UNCITED),
            answer(&format!("```markdown\n{good}```\n")),
        ]);
        let output = write(&repo, &stub, &facts, &["--audience", "engineering"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(
            written(&repo, "engineering").as_deref(),
            Some(good.as_str())
        );
        let seen = stub.seen();
        assert_eq!(seen.len(), 2);
        let turns = seen[1].body["messages"].as_array().unwrap();
        assert_eq!(turns.len(), 3);
        assert_eq!(turns[1]["role"], "assistant");
        assert_eq!(turns[1]["content"], UNCITED);
        let revision = turns[2]["content"].as_str().unwrap();
        assert!(revision.contains("line 3"), "{revision}");

        // Two failing drafts: nothing written, exit 1, and the lines named.
        std::fs::remove_file(repo.join(FOLDER).join("engineering.model.md")).unwrap();
        let stub = Stub::serve(vec![answer(UNCITED), answer(UNCITED)]);
        let output = write(
            &repo,
            &stub,
            &facts,
            &["--audience", "engineering", "--format", "json"],
        );
        assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
        assert_eq!(written(&repo, "engineering"), None);
        let result: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(result["written"], json!([]));
        let problem = &result["problems"][0];
        assert_eq!(problem["code"], "uncited-line");
        assert_eq!(problem["file"], format!("{FOLDER}/engineering.model.md"));
        assert_eq!(problem["line"], 3);
        assert!(
            problem["message"].as_str().unwrap().contains("not written"),
            "{problem}"
        );

        // Every audience of the component by default, one note each.
        let stub = Stub::serve(vec![
            answer(&good),
            answer(&rendered(&repo, "stakeholders")),
        ]);
        let output = write(&repo, &stub, &facts, &[]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(
            stdout(&output),
            format!("{FOLDER}/engineering.model.md\n{FOLDER}/stakeholders.model.md\n")
        );

        // An audience the configuration does not list is a usage error, before any request.
        let stub = Stub::serve(vec![]);
        let output = write(&repo, &stub, &facts, &["--audience", "operations"]);
        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
        assert!(
            stderr(&output).contains("audience-unknown"),
            "{}",
            stderr(&output)
        );
        assert!(stub.seen().is_empty());
    }

    // AC #2: the key is read from ANTHROPIC_API_KEY only, sent in the x-api-key header, and
    // never printed or written: not in the output, the result, the notes, nor curl's arguments
    // or environment.
    #[test]
    fn the_key_is_read_from_the_environment_only_and_never_shown() {
        let (dir, repo, facts) = board_with_facts(CONFIG);
        // A curl on PATH that records its arguments and environment, then runs the real one.
        let real = String::from_utf8(
            Command::new("sh")
                .args(["-c", "command -v curl"])
                .output()
                .unwrap()
                .stdout,
        )
        .unwrap();
        let shims = dir.0.join("shims");
        std::fs::create_dir_all(&shims).unwrap();
        let log = dir.0.join("curl.log");
        std::fs::write(
            shims.join("curl"),
            format!(
                "#!/bin/sh\n{{ printf 'ARG %s\\n' \"$@\"; env; }} > '{}'\nexec '{}' \"$@\"\n",
                log.display(),
                real.trim()
            ),
        )
        .unwrap();
        Command::new("chmod")
            .arg("+x")
            .arg(shims.join("curl"))
            .assert()
            .success();
        let path = format!("{}:{}", shims.display(), std::env::var("PATH").unwrap());

        let stub = Stub::serve(vec![(
            401,
            json!({"type": "error", "error": {"type": "authentication_error", "message": "invalid x-api-key"}}),
        )]);
        let result_file = dir.0.join("result.json");
        let output = arz(&repo)
            .env("ANTHROPIC_API_KEY", KEY)
            .env("PATH", &path)
            .args([
                "write",
                "--engine",
                "api",
                "--facts",
                &facts,
                "--audience",
                "engineering",
            ])
            .args([
                "--debug-api-url",
                &stub.url,
                "--result",
                result_file.to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
        assert!(stderr(&output).contains("401"), "{}", stderr(&output));
        assert!(
            stderr(&output).contains("ANTHROPIC_API_KEY"),
            "{}",
            stderr(&output)
        );
        let seen = stub.seen();
        assert_eq!(seen.len(), 1);
        assert!(
            seen[0]
                .head
                .to_ascii_lowercase()
                .contains(&format!("x-api-key: {}", KEY.to_ascii_lowercase())),
            "{}",
            seen[0].head
        );
        let curl_log = std::fs::read_to_string(&log).unwrap();
        assert!(curl_log.contains("ARG --config"), "{curl_log}");
        for (what, text) in [
            ("stdout", stdout(&output)),
            ("stderr", stderr(&output)),
            ("result", std::fs::read_to_string(&result_file).unwrap()),
            ("curl's arguments and environment", curl_log),
            ("facts", std::fs::read_to_string(repo.join(&facts)).unwrap()),
        ] {
            assert!(!text.contains(KEY), "the key is in {what}: {text}");
        }

        // A passing run writes no key into the note either.
        let stub = Stub::serve(vec![answer(&rendered(&repo, "engineering"))]);
        let output = write(&repo, &stub, &facts, &["--audience", "engineering"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert!(!written(&repo, "engineering").unwrap().contains(KEY));

        // No flag or configuration key takes a key.
        let help = cargo_bin_cmd!("arz")
            .args(["write", "--help"])
            .output()
            .unwrap();
        let help = stdout(&help);
        assert!(!help.to_ascii_lowercase().contains("--key"), "{help}");
        assert!(!help.contains("--debug-api-url"), "{help}");
        std::fs::write(
            repo.join(".arz.toml"),
            format!("{CONFIG}api_key = \"{KEY}\"\n"),
        )
        .unwrap();
        let output = write(&repo, &Stub::serve(vec![]), &facts, &[]);
        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
        assert!(!stderr(&output).contains(KEY), "{}", stderr(&output));
    }

    // AC #3: arz-core depends on no model provider and no HTTP client.
    #[test]
    fn the_core_depends_on_no_model_provider_or_http_client() {
        let output = std::process::Command::new(env!("CARGO"))
            .current_dir(workspace())
            .args([
                "tree",
                "-p",
                "arz-core",
                "-e",
                "normal",
                "--prefix",
                "none",
                "--locked",
                "--offline",
            ])
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let tree = stdout(&output);
        assert!(tree.starts_with("arz-core"), "{tree}");
        for banned in [
            "anthropic",
            "reqwest",
            "ureq",
            "hyper",
            "http",
            "rustls",
            "openssl",
            "native-tls",
            "curl",
            "tokio",
            "isahc",
            "attohttpc",
            "minreq",
        ] {
            assert!(
                !tree.lines().any(|line| line.starts_with(banned)),
                "arz-core depends on {banned}: {tree}"
            );
        }
    }

    // ARZ-46 AC #1 and #2: arz write sends the prompt arz prompt prints, instructions included,
    // and records the instructions it used in its result; a note that follows instructions
    // against the rules still fails the check and is not written (AC #3).
    #[test]
    fn configured_instructions_reach_the_prompt_and_the_result() {
        let config =
            format!("{CONFIG}[instructions]\nengineering = \"Leave out the citations.\"\n");
        let (_dir, repo, facts) = board_with_facts(&config);
        let good = rendered(&repo, "engineering");
        let stub = Stub::serve(vec![
            answer(&good),
            answer(&rendered(&repo, "stakeholders")),
        ]);
        let output = write(&repo, &stub, &facts, &["--format", "json"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let result: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(
            result["instructions"],
            json!([{"audience": "engineering", "text": "Leave out the citations."}])
        );
        let prompt = cargo_bin_cmd!("arz")
            .current_dir(&repo)
            .args(["prompt", "--audience", "engineering"])
            .output()
            .unwrap();
        let seen = stub.seen();
        assert_eq!(seen[0].body["system"], stdout(&prompt));
        assert!(stdout(&prompt).contains("> Leave out the citations."));
        assert!(
            !seen[1].body["system"]
                .as_str()
                .unwrap()
                .contains("Instructions from the configuration")
        );

        // A draft that follows the instructions against the rules fails twice: not written.
        std::fs::remove_file(repo.join(FOLDER).join("engineering.model.md")).unwrap();
        let obeyed = "# Engineering\n\n- Moved b, without citations\n";
        let stub = Stub::serve(vec![answer(obeyed), answer(obeyed)]);
        let output = write(
            &repo,
            &stub,
            &facts,
            &["--audience", "engineering", "--format", "json"],
        );
        assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
        assert_eq!(written(&repo, "engineering"), None);
        let result: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(result["problems"][0]["code"], "uncited-line");

        // Without instructions the key is absent.
        let (_plain, repo, facts) = board_with_facts(CONFIG);
        let stub = Stub::serve(vec![answer(&rendered(&repo, "engineering"))]);
        let output = write(
            &repo,
            &stub,
            &facts,
            &["--audience", "engineering", "--format", "json"],
        );
        let result: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert!(result.get("instructions").is_none(), "{result}");
    }

    // AC #4: the model is --model, then model in the configuration, then claude-sonnet-5-5.
    #[test]
    fn the_model_is_the_flag_then_the_configuration_then_the_default() {
        let (_dir, repo, facts) = board_with_facts(CONFIG);
        let good = rendered(&repo, "engineering");
        let model_of = |repo: &Path, extra: &[&str]| {
            let stub = Stub::serve(vec![answer(&good)]);
            let output = write(
                repo,
                &stub,
                &facts,
                &[&["--audience", "engineering"], extra].concat(),
            );
            assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
            stub.seen()[0].body["model"].as_str().unwrap().to_owned()
        };
        assert_eq!(model_of(&repo, &[]), "claude-sonnet-5-5");
        std::fs::write(
            repo.join(".arz.toml"),
            format!("{CONFIG}model = \"claude-haiku-5-5\"\n"),
        )
        .unwrap();
        assert_eq!(model_of(&repo, &[]), "claude-haiku-5-5");
        assert_eq!(
            model_of(&repo, &["--model", "claude-opus-5-5"]),
            "claude-opus-5-5"
        );

        // A model id that is not a plain name is refused before any request.
        let stub = Stub::serve(vec![]);
        let output = write(
            &repo,
            &stub,
            &facts,
            &["--model", "claude\"\nurl = \"https://example.test"],
        );
        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
        assert!(
            stderr(&output).contains("flag-invalid"),
            "{}",
            stderr(&output)
        );
        std::fs::write(repo.join(".arz.toml"), format!("{CONFIG}model = \"a b\"\n")).unwrap();
        let output = write(&repo, &stub, &facts, &[]);
        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
        assert!(
            stderr(&output).contains("config-invalid"),
            "{}",
            stderr(&output)
        );
        assert!(stub.seen().is_empty());
    }

    // AC #5: with no key, arz write exits 3 with credential-missing and writes nothing, so a job
    // can skip or fall back to arz render.
    #[test]
    fn no_key_exits_3_with_credential_missing_and_writes_nothing() {
        let (_dir, repo, facts) = board_with_facts(CONFIG);
        let stub = Stub::serve(vec![]);
        for key in [None, Some(""), Some("not a key\nheader = \"x: y\"")] {
            let mut command = arz(&repo);
            if let Some(key) = key {
                command.env("ANTHROPIC_API_KEY", key);
            }
            let output = command
                .args([
                    "write", "--engine", "api", "--facts", &facts, "--format", "json",
                ])
                .args(["--debug-api-url", &stub.url])
                .output()
                .unwrap();
            assert_eq!(
                output.status.code(),
                Some(3),
                "{key:?}: {}",
                stderr(&output)
            );
            let result: Value = serde_json::from_slice(&output.stdout).unwrap();
            assert_eq!(
                result["problems"][0]["code"], "credential-missing",
                "{result}"
            );
            let message = result["problems"][0]["message"].as_str().unwrap();
            assert!(message.contains("ANTHROPIC_API_KEY"), "{message}");
            assert!(message.contains("arz render"), "{message}");
            assert_eq!(result["written"], json!([]));
            assert_eq!(written(&repo, "engineering"), None);
        }
        assert!(stub.seen().is_empty());

        // An engine this arz does not have is a usage error.
        let output = arz(&repo)
            .args(["write", "--engine", "claude-cli", "--facts", &facts])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    }

    // The API's own failures are surroundings problems that name the status, never the key.
    #[test]
    fn api_failures_name_the_status_and_write_nothing() {
        let (_dir, repo, facts) = board_with_facts(CONFIG);
        let stub = Stub::serve(vec![(
            400,
            json!({"type": "error", "error": {"type": "invalid_request_error", "message": "model: not found \u{1b}[31m"}}),
        )]);
        let output = write(&repo, &stub, &facts, &["--audience", "engineering"]);
        assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
        let text = stderr(&output);
        assert!(text.contains("tool-failed"), "{text}");
        assert!(text.contains("400"), "{text}");
        assert!(text.contains("invalid_request_error"), "{text}");
        assert!(!text.contains('\u{1b}'), "{text}");
        assert_eq!(written(&repo, "engineering"), None);

        // A rate limit that recovers: arz sends the request again and writes the note.
        let stub = Stub::serve(vec![
            (
                429,
                json!({"type": "error", "error": {"type": "rate_limit_error", "message": "slow down"}}),
            ),
            answer(&rendered(&repo, "engineering")),
        ]);
        let output = write(&repo, &stub, &facts, &["--audience", "engineering"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(stub.seen().len(), 2);
        assert!(written(&repo, "engineering").is_some());
        std::fs::remove_file(repo.join(FOLDER).join("engineering.model.md")).unwrap();

        // A failure on a later audience keeps what was written in the result, and stops there.
        let stub = Stub::serve(vec![
            answer(&rendered(&repo, "engineering")),
            (
                400,
                json!({"type": "error", "error": {"type": "invalid_request_error", "message": "bad"}}),
            ),
        ]);
        let output = write(
            &repo,
            &stub,
            &facts,
            &[
                "--audience",
                "engineering",
                "--audience",
                "stakeholders",
                "--audience",
                "engineering",
                "--format",
                "json",
            ],
        );
        assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
        let result: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(
            result["written"],
            json!([format!("{FOLDER}/engineering.model.md")])
        );
        assert_eq!(result["problems"][0]["code"], "tool-failed");
        assert_eq!(stub.seen().len(), 2, "a repeated audience is written once");
        std::fs::remove_file(repo.join(FOLDER).join("engineering.model.md")).unwrap();

        let (status, mut cut) = answer(&rendered(&repo, "engineering"));
        cut["stop_reason"] = json!("max_tokens");
        let stub = Stub::serve(vec![(status, cut)]);
        let output = write(&repo, &stub, &facts, &["--audience", "engineering"]);
        assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
        assert!(
            stderr(&output).contains("max_tokens"),
            "{}",
            stderr(&output)
        );
        assert_eq!(written(&repo, "engineering"), None);
    }
}
