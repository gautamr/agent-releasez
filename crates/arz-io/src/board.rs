//! Reading a Backlog.md board through git at one commit, never from a working tree (SPEC §4.1).

use std::collections::BTreeSet;
use std::path::Path;

use arz_core::board::{self, BoardSnapshot};
use arz_core::facts::BoardFacts;
use arz_core::{Code, ObjectId, Problem};

use crate::env::EnvSnapshot;
use crate::git::{Git, internal};

/// Opens `--board-checkout`: it must be a directory and the top level of a git repository, so a
/// typo or a missing checkout step is `board-missing`, and a plain folder inside the code's own
/// repository is never taken for the hub.
///
/// # Errors
///
/// `board-missing` when `dir` is not a directory or not the top of a clone; git missing or too
/// old.
pub fn open_checkout(env: &EnvSnapshot, dir: &Path, label: &str) -> Result<Git, Problem> {
    let shown = arz_core::untrusted_text(dir.as_os_str().as_encoded_bytes());
    let missing = |why: &str| {
        Problem::error(
            Code::BoardMissing,
            format!(
                "--board-checkout {shown:?} {why}; pass a clone of the {label} repository (in a workflow, check it out in an earlier step)"
            ),
        )
    };
    let canonical = std::fs::canonicalize(dir)
        .ok()
        .filter(|path| path.is_dir())
        .ok_or_else(|| missing("is not a directory"))?;
    let git = Git::open(env, &canonical).map_err(|problem| {
        if problem.code == Code::NotARepository {
            missing("is not a git repository")
        } else {
            problem
        }
    })?;
    let top = std::fs::canonicalize(git.root()).ok();
    if top.as_deref() == Some(canonical.as_path()) {
        Ok(git)
    } else {
        Err(missing("is not the top of a clone"))
    }
}

/// The numbers of the decision files the board folder `path` holds at `commit` (unreadable files
/// left out), so a decision present at the base is not counted as added in the range.
///
/// # Errors
///
/// git fails or prints what arz cannot read.
pub fn decision_numbers_at(
    git: &Git,
    commit: &ObjectId,
    path: &str,
) -> Result<BTreeSet<u64>, Problem> {
    let files = git.files_at(commit, &[under(path, "decisions")])?;
    let contents = git.files_content_at(commit, &files)?;
    Ok(files
        .iter()
        .zip(contents)
        .filter_map(|(file, content)| {
            board::parse_decision(&String::from_utf8_lossy(&content?), file)
                .ok()
                .map(|decision| decision.number)
        })
        .collect())
}

/// A board read at one commit, with the problems its files gave.
#[derive(Debug)]
pub struct BoardRead {
    /// The tasks and decisions it holds.
    pub snapshot: BoardSnapshot,
    /// What the facts record about it.
    pub facts: BoardFacts,
    /// A warning for each file that could not be read, and was left out.
    pub warnings: Vec<Problem>,
}

/// `dir` inside the board folder `path`.
#[must_use]
pub fn under(path: &str, dir: &str) -> String {
    if path.is_empty() {
        dir.to_owned()
    } else {
        format!("{}/{dir}", path.trim_end_matches('/'))
    }
}

/// Reads the board in folder `path` of `git`'s repository at `commit`: its `config.yml`, the
/// task files under `tasks/` and `completed/`, and the decision files under `decisions/`.
/// `repository` is the configured label of a board in another repository, or `None`.
///
/// # Errors
///
/// No `config.yml` at that commit (`config-invalid` for a board in this repository,
/// `board-missing` for one in another), a task prefix no id can use (`config-invalid`), or git
/// failing.
pub fn read(
    git: &Git,
    commit: &ObjectId,
    path: &str,
    repository: Option<&str>,
) -> Result<BoardRead, Problem> {
    let config_path = under(path, "config.yml");
    let config = git
        .files_content_at(commit, std::slice::from_ref(&config_path))?
        .into_iter()
        .next()
        .flatten()
        .ok_or_else(|| {
            let (code, place) = repository.map_or_else(
                || (Code::ConfigInvalid, "this repository".to_owned()),
                |label| (Code::BoardMissing, format!("the {label} board checkout")),
            );
            Problem::error(
                code,
                format!(
                    "board.path {path:?} holds no Backlog.md board ({config_path} is missing) at commit {commit} of {place}"
                ),
            )
        })?;
    let prefix = board::task_prefix(&String::from_utf8_lossy(&config)).map_err(|unreadable| {
        Problem::error(
            Code::ConfigInvalid,
            format!("{config_path}: {}", unreadable.0),
        )
    })?;
    let decision_dir = under(path, "decisions");
    let dirs = [
        under(path, "tasks"),
        under(path, "completed"),
        decision_dir.clone(),
    ];
    let files: Vec<String> = git
        .files_at(commit, &dirs)?
        .into_iter()
        .filter(|file| {
            std::path::Path::new(file)
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
        })
        .collect();
    let contents = git.files_content_at(commit, &files)?;
    let (tasks, decisions, warnings) = parse_files(&files, contents, &decision_dir, &prefix);
    let committed_at = git
        .commit_objects(&std::collections::BTreeSet::from([commit.clone()]))?
        .into_iter()
        .next()
        .and_then(|object| arz_core::rfc3339_utc(object.committed_at))
        .ok_or_else(|| {
            internal(arz_core::git_output::Unreadable(format!(
                "board commit {commit} has no committer time arz can write"
            )))
        })?;
    Ok(BoardRead {
        snapshot: BoardSnapshot::new(&prefix, tasks, decisions),
        facts: BoardFacts {
            repository: repository.map(str::to_owned),
            path: path.to_owned(),
            commit: commit.clone(),
            committed_at,
        },
        warnings,
    })
}

/// Parses the board's files: tasks, decisions, and a warning for each file left out.
fn parse_files(
    files: &[String],
    contents: Vec<Option<Vec<u8>>>,
    decision_dir: &str,
    prefix: &str,
) -> (
    Vec<board::BoardTask>,
    Vec<board::BoardDecision>,
    Vec<Problem>,
) {
    let mut tasks = Vec::new();
    let mut decisions = Vec::new();
    let mut warnings = Vec::new();
    let mut task_numbers = BTreeSet::new();
    let mut decision_numbers = BTreeSet::new();
    for (file, content) in files.iter().zip(contents) {
        let text = content.map(|content| String::from_utf8_lossy(&content).into_owned());
        let is_decision = file.starts_with(&format!("{decision_dir}/"));
        let parsed = match (text, is_decision) {
            (None, _) => Err(board::Unreadable("it is not a file".to_owned())),
            (Some(text), true) => board::parse_decision(&text, file).and_then(|decision| {
                if decision_numbers.insert(decision.number) {
                    decisions.push(decision);
                    Ok(())
                } else {
                    Err(board::Unreadable(format!(
                        "{} is also in an earlier file",
                        decision.id
                    )))
                }
            }),
            (Some(text), false) => board::parse_task(&text, prefix).and_then(|task| {
                if task_numbers.insert(task.number.clone()) {
                    tasks.push(task);
                    Ok(())
                } else {
                    Err(board::Unreadable(format!(
                        "{} is also in an earlier file",
                        task.id
                    )))
                }
            }),
        };
        if let Err(unreadable) = parsed {
            warnings.push(Problem::warning(
                Code::BoardFileUnreadable,
                format!(
                    "{}: {}; it is left out of the facts",
                    arz_core::untrusted_text(file.as_bytes()),
                    unreadable.0
                ),
            ));
        }
    }
    (tasks, decisions, warnings)
}
