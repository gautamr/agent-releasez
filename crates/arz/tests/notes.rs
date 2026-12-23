//! Command tests for `arz render` and `arz check` on the fixture repositories.
//!
//! git-cliff must be on `PATH` at the pinned version: `mise run test` provides it.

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

    const FOLDER: &str = "release-notes/default/57e6dcab4169..62e83bf1974a";
    const AUDIENCES: [&str; 4] = ["engineering", "stakeholders", "operations", "integrators"];
    const CONFIG: &str = "version = 1\naudiences = [\"engineering\", \"stakeholders\", \"operations\", \"integrators\"]\nboard = { path = \"backlog\" }\n";

    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let dir = std::env::temp_dir().join(format!(
                "arz-notes-{}-{}",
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

    /// The board fixture with `config` in its working tree, and its facts for v1.0.0..v1.1.0.
    fn board_with_facts(config: &str, component: Option<&str>) -> (TestDir, PathBuf, String) {
        let dir = TestDir::new();
        let repo = dir.0.join("board");
        Command::new("sh")
            .arg(workspace().join("fixtures/repos/board.sh"))
            .arg(&repo)
            .assert()
            .success();
        std::fs::write(repo.join(".arz.toml"), config).unwrap();
        let mut facts = arz(&repo);
        facts.args(["facts", "--from-ref", "v1.0.0", "--to-ref", "v1.1.0"]);
        if let Some(component) = component {
            facts.args(["--component", component]);
        }
        let output = facts.output().unwrap();
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        let written = String::from_utf8(output.stdout).unwrap().trim().to_owned();
        (dir, repo, written)
    }

    fn arz(repo: &Path) -> Command {
        let mut command: Command = cargo_bin_cmd!("arz");
        // Standard input is empty and closed: a prompt would read end-of-file, never wait.
        command.current_dir(repo).write_stdin("");
        command
    }

    fn stderr(output: &std::process::Output) -> String {
        String::from_utf8_lossy(&output.stderr).into_owned()
    }

    // AC #1, #5 and #9: one note per audience, with no model, byte for byte the reviewed
    // snapshots on two runs, board text escaped so a summary's [ARZ-9] is no citation.
    #[test]
    fn render_writes_the_expected_note_per_audience() {
        let (_dir, repo, facts) = board_with_facts(CONFIG, None);
        for _ in 0..2 {
            let output = arz(&repo)
                .args(["render", "--facts", &facts])
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
            let printed: Vec<String> = AUDIENCES
                .iter()
                .map(|audience| format!("{FOLDER}/{audience}.md\n"))
                .collect();
            assert_eq!(String::from_utf8_lossy(&output.stdout), printed.concat());
            for audience in AUDIENCES {
                assert_eq!(
                    std::fs::read_to_string(repo.join(FOLDER).join(format!("{audience}.md")))
                        .unwrap(),
                    std::fs::read_to_string(
                        workspace().join(format!("fixtures/expected/board-notes/{audience}.md"))
                    )
                    .unwrap(),
                    "{audience}"
                );
            }
        }
        let engineering =
            std::fs::read_to_string(repo.join(FOLDER).join("engineering.md")).unwrap();
        assert!(
            engineering.contains(r"\[ARZ-9\] in a summary"),
            "{engineering}"
        );
        assert!(!engineering.contains('\u{1b}'));
    }

    // AC #4 on real facts: every rendered note passes the check.
    #[test]
    fn rendered_notes_pass_the_check() {
        let (_dir, repo, facts) = board_with_facts(CONFIG, None);
        arz(&repo)
            .args(["render", "--facts", &facts])
            .assert()
            .success();
        let notes: Vec<String> = AUDIENCES
            .iter()
            .map(|audience| format!("{FOLDER}/{audience}.md"))
            .collect();
        arz(&repo)
            .args(["check", "--facts", &facts])
            .args(&notes)
            .assert()
            .success()
            .stdout("")
            .stderr("");
    }

    // AC #8: a component's audiences override the top-level list.
    #[test]
    fn a_components_audiences_override_the_top_level_list() {
        let config = format!(
            "{CONFIG}[components.app]\naudiences = [\"engineering\", \"stakeholders\"]\n[components.all]\n"
        );
        for (component, expected) in [("app", 2), ("all", 4)] {
            let (_dir, repo, facts) = board_with_facts(&config, Some(component));
            let output = arz(&repo)
                .args(["render", "--facts", &facts])
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
            let written = String::from_utf8(output.stdout).unwrap();
            assert_eq!(written.lines().count(), expected, "{component}: {written}");
        }
    }

    fn rejected_note(repo: &Path) -> &'static str {
        let note = "notes/bad.md";
        std::fs::create_dir_all(repo.join("notes")).unwrap();
        std::fs::write(
            repo.join(note),
            "# Release note\n\n- Added the first thing [ARZ-1]\n- a line that cites nothing\n- [ARZ-2] is deployed\n- [ARZ-404] is not in the facts\n- Read the docs at https://example.test [ARZ-1]\n- ![logo](https://example.test/x.png) [ARZ-1]\n- See [the docs](https://example.test) [ARZ-1]\n- See <https://example.test> [ARZ-1]\n",
        )
        .unwrap();
        note
    }

    // AC #2 and #3: each failing line is named by file and line, and the check exits 1.
    #[test]
    fn check_rejects_uncited_lines_unknown_citations_and_unbacked_claims() {
        let (_dir, repo, facts) = board_with_facts(CONFIG, None);
        let note = rejected_note(&repo);
        let output = arz(&repo)
            .args(["check", "--facts", &facts, note])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
        let message = stderr(&output);
        for expected in [
            "error[uncited-line]: notes/bad.md:4: ",
            "error[unsupported-deployed]: notes/bad.md:5: ",
            "error[unknown-citation]: notes/bad.md:6: [ARZ-404] names nothing in the facts",
            // ARZ-36 AC #1 and #2.
            "error[link-in-note]: notes/bad.md:7: the line has a URL",
            "error[link-in-note]: notes/bad.md:8: the line has an image",
            "error[link-in-note]: notes/bad.md:9: the line has a Markdown link",
            "error[link-in-note]: notes/bad.md:10: the line has HTML or an autolink",
        ] {
            assert!(message.contains(expected), "{expected} in {message}");
        }
        assert!(!message.contains(":3:"), "{message}");
        // AC #7: piped, so no colour, and no prompt with standard input closed.
        assert!(!message.contains('\u{1b}'), "{message}");
    }

    // AC #6: --format github prints each rejected line as an annotation and keeps exit 1.
    #[test]
    fn check_prints_annotations_for_github() {
        let (_dir, repo, facts) = board_with_facts(CONFIG, None);
        let note = rejected_note(&repo);
        let output = arz(&repo)
            .args(["check", "--facts", &facts, note, "--format", "github"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1));
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        assert!(
            stdout.contains("::error file=notes/bad.md,line=4,title=arz uncited-line::"),
            "{stdout}"
        );
        assert!(
            stdout.contains("::error file=notes/bad.md,line=5,title=arz unsupported-deployed::"),
            "{stdout}"
        );
        assert!(
            stdout.ends_with("arz check: rejected (exit 1)\n"),
            "{stdout}"
        );
        assert_eq!(stderr(&output), "");
    }

    // AC #7: with standard error piped there is no colour, NO_COLOR set or not (the NO_COLOR
    // rule itself is env::tests::no_color_turns_colour_off), and nothing waits for input.
    #[test]
    fn no_command_prompts_or_colours_without_a_terminal() {
        let (_dir, repo, facts) = board_with_facts(CONFIG, None);
        let note = rejected_note(&repo);
        for args in [
            vec!["check", "--facts", facts.as_str(), note],
            vec!["render", "--facts", facts.as_str()],
            vec!["facts", "--from-ref", "nope", "--to-ref", "v1.1.0"],
        ] {
            let output = arz(&repo)
                .args(&args)
                .env("NO_COLOR", "1")
                .timeout(std::time::Duration::from_secs(60))
                .output()
                .unwrap();
            assert!(output.status.code().is_some(), "{args:?}");
            assert!(!stderr(&output).contains('\u{1b}'), "{args:?}");
            assert!(!String::from_utf8_lossy(&output.stdout).contains('\u{1b}'));
        }
    }

    #[test]
    fn a_missing_or_invalid_facts_file_is_named() {
        let (_dir, repo, _facts) = board_with_facts(CONFIG, None);
        std::fs::write(repo.join("bad.json"), "{\"schema_version\": 2}").unwrap();
        for (facts, code, expected) in [
            ("missing.json", 3, "error[path-access]"),
            ("bad.json", 2, "error[facts-invalid]"),
        ] {
            let output = arz(&repo)
                .args(["render", "--facts", facts])
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(code), "{facts}");
            assert!(stderr(&output).contains(expected), "{}", stderr(&output));
        }
    }
}
