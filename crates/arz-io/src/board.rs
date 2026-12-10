//! Reading a Backlog.md board through git at one commit, never from a working tree (SPEC §4.1).

use arz_core::board::{self, BoardSnapshot};
use arz_core::facts::BoardFacts;
use arz_core::{Code, ObjectId, Problem};

use crate::git::{Git, internal};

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
    let mut tasks = Vec::new();
    let mut decisions = Vec::new();
    let mut warnings = Vec::new();
    for (file, content) in files.iter().zip(contents) {
        let Some(content) = content else { continue };
        let text = String::from_utf8_lossy(&content);
        let is_decision = file.starts_with(&format!("{decision_dir}/"));
        let parsed = if is_decision {
            board::parse_decision(&text, file).map(|decision| decisions.push(decision))
        } else {
            board::parse_task(&text, &prefix).map(|task| tasks.push(task))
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
