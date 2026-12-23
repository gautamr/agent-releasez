//! A Backlog.md board as read at one commit, and the task ids commit messages name (SPEC §4.1).
//!
//! Board files are repository content and so untrusted: each is parsed into a typed value here,
//! its text cleaned of control and format characters, and a file that cannot be read is
//! reported and left out rather than guessed at.

use std::collections::{BTreeMap, BTreeSet};

use crate::ObjectId;
use crate::facts::{CommitItem, DecisionItem, TaskItem, id_order};
use crate::text::clean;
use crate::yaml;

/// The task prefix Backlog.md uses when its configuration sets none.
pub const DEFAULT_TASK_PREFIX: &str = "task";

/// The prefix of every decision id.
pub const DECISION_PREFIX: &str = "decision";

/// A board file arz cannot read, with the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unreadable(pub String);

/// The number part of a task id: `ARZ-4` is `[4]` and the subtask `ARZ-4.1` is `[4, 1]`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct TaskNumber(Vec<u64>);

impl TaskNumber {
    fn written(&self) -> String {
        self.0
            .iter()
            .map(u64::to_string)
            .collect::<Vec<_>>()
            .join(".")
    }
}

/// A task file of the board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardTask {
    /// Its number.
    pub number: TaskNumber,
    /// Its id as the board writes it.
    pub id: String,
    /// Its title.
    pub title: String,
    /// Its status.
    pub status: String,
    /// Its final summary, or `None` when it has none.
    pub final_summary: Option<String>,
}

/// A decision file of the board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardDecision {
    /// Its number: `decision-3` is 3.
    pub number: u64,
    /// Its id as the board writes it.
    pub id: String,
    /// Its title.
    pub title: String,
    /// Its status.
    pub status: String,
    /// The file it was read from, repository-relative.
    pub path: String,
}

/// The board's task prefix from its `config.yml`: `task_prefix`, or Backlog.md's default.
///
/// # Errors
///
/// A prefix that is not ASCII letters and digits, which no task id could be matched against.
pub fn task_prefix(config_yml: &str) -> Result<String, Unreadable> {
    let prefix = yaml::scalar(config_yml, "task_prefix")
        .filter(|prefix| !prefix.is_empty())
        .unwrap_or_else(|| DEFAULT_TASK_PREFIX.to_owned());
    if prefix.starts_with(|c: char| c.is_ascii_alphabetic())
        && prefix.chars().all(|c| c.is_ascii_alphanumeric())
    {
        Ok(prefix)
    } else {
        Err(Unreadable(format!(
            "task_prefix {:?} is not an ASCII letter followed by letters and digits, which a note could cite",
            clean(&prefix)
        )))
    }
}

/// Parses a task file whose ids use `prefix`.
///
/// # Errors
///
/// No front matter, or an `id`, `title` or `status` that is missing or not a task id.
pub fn parse_task(text: &str, prefix: &str) -> Result<BoardTask, Unreadable> {
    let text = text.replace("\r\n", "\n");
    let (front, body) = front_matter(&text)?;
    let id = field(front, "id")?;
    let number = whole_id(&id, prefix)
        .ok_or_else(|| Unreadable(format!("id {:?} is not a {prefix} task id", clean(&id))))?;
    Ok(BoardTask {
        number,
        id,
        title: clean(&field(front, "title")?),
        status: clean(&field(front, "status")?),
        final_summary: final_summary(body).map(|summary| clean(&summary)),
    })
}

/// Parses a decision file read from `path`.
///
/// # Errors
///
/// No front matter, or an `id`, `title` or `status` that is missing or not a decision id.
pub fn parse_decision(text: &str, path: &str) -> Result<BoardDecision, Unreadable> {
    let text = text.replace("\r\n", "\n");
    let (front, _) = front_matter(&text)?;
    let id = field(front, "id")?;
    let number = whole_id(&id, DECISION_PREFIX)
        .and_then(|number| match number.0.as_slice() {
            [single] => Some(*single),
            _ => None,
        })
        .ok_or_else(|| Unreadable(format!("id {:?} is not a decision id", clean(&id))))?;
    Ok(BoardDecision {
        number,
        id,
        title: clean(&field(front, "title")?),
        status: clean(&field(front, "status")?),
        path: path.to_owned(),
    })
}

fn front_matter(text: &str) -> Result<(&str, &str), Unreadable> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let after_open = text
        .strip_prefix("---\n")
        .ok_or_else(|| Unreadable("no front matter".to_owned()))?;
    if let Some(body) = after_open.strip_prefix("---\n") {
        return Ok(("", body));
    }
    after_open
        .split_once("\n---\n")
        .or_else(|| after_open.strip_suffix("\n---").map(|front| (front, "")))
        .ok_or_else(|| Unreadable("front matter is not closed".to_owned()))
}

fn field(front: &str, key: &str) -> Result<String, Unreadable> {
    yaml::scalar(front, key)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| Unreadable(format!("no readable {key}")))
}

/// The text of the Final Summary section: between Backlog.md's section markers, or, in a file
/// written without them, under the `## Final Summary` heading up to the next heading.
fn final_summary(body: &str) -> Option<String> {
    const BEGIN: &str = "<!-- SECTION:FINAL_SUMMARY:BEGIN -->";
    const END: &str = "<!-- SECTION:FINAL_SUMMARY:END -->";
    let marked = body
        .split_once(BEGIN)
        .and_then(|(_, rest)| rest.split_once(END))
        .map(|(summary, _)| summary.to_owned());
    let headed = || {
        let mut lines = body.lines();
        lines.find(|line| line.trim_end() == "## Final Summary")?;
        Some(
            lines
                .take_while(|line| !line.starts_with('#'))
                .collect::<Vec<_>>()
                .join("\n"),
        )
    };
    marked
        .or_else(headed)
        .map(|summary| summary.trim().to_owned())
        .filter(|summary| !summary.is_empty())
}

/// The number of `id` when the whole of it is `<prefix>-<n>` or a subtask `<prefix>-<n>.<m>`,
/// the prefix in any case.
fn whole_id(id: &str, prefix: &str) -> Option<TaskNumber> {
    match ids_in(id, prefix).as_slice() {
        [(0, end, number)] if *end == id.len() => Some(number.clone()),
        _ => None,
    }
}

/// Every `<prefix>-<n>` or `<prefix>-<n>.<m>…` in `text` on word boundaries, the prefix matched
/// in any case: its start and end byte offsets and its number. A number too large for 64 bits
/// is not an id.
fn ids_in(text: &str, prefix: &str) -> Vec<(usize, usize, TaskNumber)> {
    let lower = text.to_ascii_lowercase();
    let needle = format!("{}-", prefix.to_ascii_lowercase());
    lower
        .match_indices(&needle)
        .filter(|(start, _)| {
            text.get(..*start)
                .and_then(|before| before.chars().next_back())
                .is_none_or(|c| !is_word(c))
        })
        .filter_map(|(start, _)| {
            let after = text.get(start + needle.len()..)?;
            let (numbers, length) = numbers(after)?;
            let end = start + needle.len() + length;
            let next = text.get(end..).and_then(|rest| rest.chars().next());
            next.is_none_or(|c| !is_word(c))
                .then_some((start, end, TaskNumber(numbers)))
        })
        .collect()
}

/// The dot-separated numbers at the start of `text` and their length in bytes; a `.` not
/// followed by a digit ends the id.
fn numbers(text: &str) -> Option<(Vec<u64>, usize)> {
    let mut numbers = Vec::new();
    let mut length = 0;
    let mut rest = text;
    loop {
        let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let number = rest.get(..digits).filter(|d| !d.is_empty())?.parse().ok()?;
        numbers.push(number);
        length += digits;
        rest = rest.get(digits..)?;
        match rest.strip_prefix('.') {
            Some(after) if after.starts_with(|c: char| c.is_ascii_digit()) => {
                length += 1;
                rest = after;
            }
            _ => return Some((numbers, length)),
        }
    }
}

fn is_word(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

/// The numbers of the decision ids (`decision-<n>`, in any case) `message` names.
#[must_use]
pub fn decision_numbers_in(message: &str) -> BTreeSet<u64> {
    ids_in(message, DECISION_PREFIX)
        .into_iter()
        .filter_map(|(_, _, number)| match number.0.as_slice() {
            [single] => Some(*single),
            _ => None,
        })
        .collect()
}

/// The board at one commit: its task prefix, its tasks and its decisions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardSnapshot {
    prefix: String,
    tasks: BTreeMap<TaskNumber, BoardTask>,
    decisions: BTreeMap<u64, BoardDecision>,
}

impl BoardSnapshot {
    /// A snapshot from parsed files. Two files with one id keep the first given, so a caller
    /// passes them in path order.
    #[must_use]
    pub fn new(
        prefix: &str,
        tasks: impl IntoIterator<Item = BoardTask>,
        decisions: impl IntoIterator<Item = BoardDecision>,
    ) -> Self {
        let mut task_map = BTreeMap::new();
        for task in tasks {
            task_map.entry(task.number.clone()).or_insert(task);
        }
        let mut decision_map = BTreeMap::new();
        for decision in decisions {
            decision_map.entry(decision.number).or_insert(decision);
        }
        Self {
            prefix: prefix.to_owned(),
            tasks: task_map,
            decisions: decision_map,
        }
    }

    /// The prefix as the board writes it in its ids: that of its first task, or the configured
    /// prefix in capitals, as Backlog.md writes new ids.
    fn written_prefix(&self) -> String {
        self.tasks
            .values()
            .next()
            .and_then(|task| {
                task.id
                    .rsplit_once('-')
                    .map(|(prefix, _)| prefix.to_owned())
            })
            .unwrap_or_else(|| self.prefix.to_ascii_uppercase())
    }

    fn written_id(&self, number: &TaskNumber) -> String {
        self.tasks.get(number).map_or_else(
            || format!("{}-{}", self.written_prefix(), number.written()),
            |task| task.id.clone(),
        )
    }

    /// The task ids `message` names, written in the board's case, in byte order.
    #[must_use]
    pub fn task_ids_in(&self, message: &str) -> Vec<String> {
        ids_in(message, &self.prefix)
            .into_iter()
            .map(|(_, _, number)| self.written_id(&number))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    /// A task item for each task id the commits name, in canonical id order, with the commits
    /// that name it. An id the board does not hold is kept with `on_board` false and no text.
    #[must_use]
    pub fn task_items(&self, commits: &[CommitItem]) -> Vec<TaskItem> {
        let mut named: BTreeMap<&str, BTreeSet<ObjectId>> = BTreeMap::new();
        for commit in commits {
            for id in &commit.tasks {
                named
                    .entry(id.as_str())
                    .or_default()
                    .insert(commit.id.clone());
            }
        }
        let by_id: BTreeMap<&str, &BoardTask> = self
            .tasks
            .values()
            .map(|task| (task.id.as_str(), task))
            .collect();
        let mut items: Vec<TaskItem> = named
            .into_iter()
            .map(|(id, commits)| {
                let task = by_id.get(id);
                TaskItem {
                    id: id.to_owned(),
                    title: task.map(|task| task.title.clone()),
                    status: task.map(|task| task.status.clone()),
                    final_summary: task.and_then(|task| task.final_summary.clone()),
                    commits: commits.into_iter().collect(),
                    on_board: task.is_some(),
                }
            })
            .collect();
        items.sort_by(|a, b| id_order(&a.id, &b.id));
        items
    }

    /// The decision items for the decision files in `added` whose ids the board did not hold
    /// at the base (`at_base`), so a decision file renamed or moved in the range is not a new
    /// decision; each with the commit that added its file (SPEC §4.1), in canonical id order.
    #[must_use]
    pub fn decisions_added(
        &self,
        added: &BTreeMap<String, Option<ObjectId>>,
        at_base: &BTreeSet<u64>,
    ) -> Vec<DecisionItem> {
        let mut items: Vec<DecisionItem> = self
            .decisions
            .values()
            .filter(|decision| !at_base.contains(&decision.number))
            .filter_map(|decision| {
                added
                    .get(&decision.path)
                    .map(|commit| decision_item(decision, commit.clone()))
            })
            .collect();
        items.sort_by(|a, b| id_order(&a.id, &b.id));
        items
    }

    /// The decision items for `numbers`, with no adding commit, in canonical id order; and the
    /// numbers the board does not hold.
    #[must_use]
    pub fn decisions_named(&self, numbers: &BTreeSet<u64>) -> (Vec<DecisionItem>, Vec<u64>) {
        let (held, missing): (Vec<u64>, Vec<u64>) = numbers
            .iter()
            .partition(|number| self.decisions.contains_key(number));
        let mut items: Vec<DecisionItem> = held
            .iter()
            .filter_map(|number| self.decisions.get(number))
            .map(|decision| decision_item(decision, None))
            .collect();
        items.sort_by(|a, b| id_order(&a.id, &b.id));
        (items, missing)
    }
}

fn decision_item(decision: &BoardDecision, commit: Option<ObjectId>) -> DecisionItem {
    DecisionItem {
        id: decision.id.clone(),
        title: decision.title.clone(),
        status: decision.status.clone(),
        commit,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use proptest::prelude::*;

    use super::{BoardSnapshot, BoardTask, TaskNumber, parse_decision, parse_task, task_prefix};
    use crate::facts::CommitItem;
    use crate::{Delivery, ObjectId};

    fn commit(id: char, tasks: &[&str]) -> CommitItem {
        CommitItem {
            id: ObjectId::parse(&id.to_string().repeat(40)).unwrap(),
            committed_at: "2026-01-01T00:00:00Z".to_owned(),
            kind: None,
            scope: None,
            breaking: false,
            summary: "x".to_owned(),
            body: None,
            breaking_note: None,
            group: None,
            tasks: tasks.iter().map(|&t| t.to_owned()).collect(),
            delivery: Delivery::Committed,
        }
    }

    fn task(number: &[u64], id: &str) -> BoardTask {
        BoardTask {
            number: TaskNumber(number.to_vec()),
            id: id.to_owned(),
            title: format!("title of {id}"),
            status: "Done".to_owned(),
            final_summary: None,
        }
    }

    const TASK: &str = "---\nid: ARZ-23\ntitle: >-\n  Decide whether schemars\n  meets the bar\nstatus: Done\nlabels:\n  - owner:human\n---\n\n## Description\n\nx\n\n## Final Summary\n\n<!-- SECTION:FINAL_SUMMARY:BEGIN -->\nKept schemars.\n\nSecond line.\n<!-- SECTION:FINAL_SUMMARY:END -->\n";

    #[test]
    fn reads_a_backlog_task_file() {
        let task = parse_task(TASK, "arz").unwrap();
        assert_eq!(task.id, "ARZ-23");
        assert_eq!(task.number, TaskNumber(vec![23]));
        assert_eq!(task.title, "Decide whether schemars meets the bar");
        assert_eq!(task.status, "Done");
        assert_eq!(
            task.final_summary.as_deref(),
            Some("Kept schemars.\n\nSecond line.")
        );
    }

    #[test]
    fn reads_a_final_summary_without_markers_and_crlf_files() {
        let text = "---\r\nid: task-7\r\ntitle: t\r\nstatus: To Do\r\n---\r\n\r\n## Final Summary\r\n\r\nDone it.\r\n\r\n## Other\r\n";
        let task = parse_task(text, "task").unwrap();
        assert_eq!(task.final_summary.as_deref(), Some("Done it."));
        assert_eq!(task.status, "To Do");
        let empty = "---\nid: task-8\ntitle: t\nstatus: Done\n---\n<!-- SECTION:FINAL_SUMMARY:BEGIN -->\n\n<!-- SECTION:FINAL_SUMMARY:END -->\n";
        assert_eq!(parse_task(empty, "task").unwrap().final_summary, None);
    }

    // AC #4: control and format characters in board text never reach the facts.
    #[test]
    fn cleans_control_and_format_characters() {
        let text = "---\nid: ARZ-1\ntitle: \"a\\e[31m red \\u202E title\"\nstatus: Done\n---\n## Final Summary\nbell\u{7} here\n";
        let task = parse_task(text, "arz").unwrap();
        assert_eq!(task.title, "a\u{FFFD}[31m red \u{FFFD} title");
        assert_eq!(task.final_summary.as_deref(), Some("bell\u{FFFD} here"));
    }

    #[test]
    fn refuses_files_it_cannot_read() {
        assert!(parse_task("no front matter", "arz").is_err());
        assert!(parse_task("---\nid: ARZ-1\ntitle: t\n", "arz").is_err());
        assert!(parse_task("---\nid: OTHER-1\ntitle: t\nstatus: s\n---\n", "arz").is_err());
        assert!(parse_task("---\nid: ARZ-1\nstatus: s\n---\n", "arz").is_err());
        assert!(parse_task("---\nid: ARZ-1 x\ntitle: t\nstatus: s\n---\n", "arz").is_err());
    }

    #[test]
    fn reads_a_decision_file() {
        let text = "---\nid: decision-4\ntitle: >-\n  Keep schemars\ndate: '2026-12-10T19:41:00Z'\nstatus: accepted\n---\n## Context\n";
        let decision = parse_decision(text, "backlog/decisions/decision-4 - Keep.md").unwrap();
        assert_eq!(decision.number, 4);
        assert_eq!(decision.title, "Keep schemars");
        assert_eq!(decision.status, "accepted");
        assert!(parse_decision("---\nid: decision-4.1\ntitle: t\nstatus: s\n---\n", "p").is_err());
    }

    #[test]
    fn reads_the_task_prefix() {
        assert_eq!(task_prefix("task_prefix: \"arz\"\n").unwrap(), "arz");
        assert_eq!(task_prefix("project_name: x\n").unwrap(), "task");
        assert!(task_prefix("task_prefix: \"a-b\"\n").is_err());
        assert!(task_prefix("task_prefix: \"2024\"\n").is_err());
    }

    #[test]
    fn finds_task_ids_on_word_boundaries_in_any_case() {
        let board = BoardSnapshot::new("arz", [task(&[2], "ARZ-2"), task(&[4, 1], "ARZ-4.1")], []);
        assert_eq!(
            board.task_ids_in(
                "feat: x (ARZ-2), arz-4.1, ARZ-07. XARZ-3 ARZ-5a ARZ-6_ ARZ-8.x [ARZ-9]"
            ),
            vec!["ARZ-2", "ARZ-4.1", "ARZ-7", "ARZ-8", "ARZ-9"]
        );
        assert_eq!(board.task_ids_in("ARZ-99999999999999999999").len(), 0);
        assert_eq!(board.task_ids_in("ARZ-2 and ARZ-2"), vec!["ARZ-2"]);
    }

    #[test]
    fn an_empty_board_writes_ids_with_the_prefix_in_capitals() {
        let board = BoardSnapshot::new("arz", [], []);
        assert_eq!(board.task_ids_in("arz-3"), vec!["ARZ-3"]);
    }

    // AC #3: an id the board does not hold is kept with on_board false, not invented.
    #[test]
    fn task_items_mark_ids_not_on_the_board() {
        let board = BoardSnapshot::new("arz", [task(&[2], "ARZ-2")], []);
        let commits = [commit('a', &["ARZ-10", "ARZ-2"]), commit('b', &["ARZ-2"])];
        let items = board.task_items(&commits);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].id, "ARZ-2");
        assert_eq!(items[0].commits.len(), 2);
        assert!(items[0].on_board);
        assert_eq!(items[0].title.as_deref(), Some("title of ARZ-2"));
        assert_eq!(items[1].id, "ARZ-10");
        assert!(!items[1].on_board);
        assert_eq!(items[1].title, None);
        assert_eq!(items[1].status, None);
    }

    #[test]
    fn decisions_are_found_by_file_or_by_name() {
        let decision = parse_decision(
            "---\nid: decision-3\ntitle: t\nstatus: accepted\n---\n",
            "backlog/decisions/d3.md",
        )
        .unwrap();
        let board = BoardSnapshot::new("arz", [], [decision]);
        let commit = ObjectId::parse(&"c".repeat(40)).unwrap();
        let added = BTreeMap::from([("backlog/decisions/d3.md".to_owned(), Some(commit.clone()))]);
        let items = board.decisions_added(&added, &BTreeSet::new());
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].commit, Some(commit));
        assert_eq!(
            board
                .decisions_added(&BTreeMap::new(), &BTreeSet::new())
                .len(),
            0
        );
        // A decision the board already held at the base was renamed, not recorded.
        assert_eq!(board.decisions_added(&added, &BTreeSet::from([3])).len(), 0);
        let numbers = super::decision_numbers_in("per decision-3 and Decision-9, not decision-3.1");
        assert_eq!(numbers, BTreeSet::from([3, 9]));
        let (named, missing) = board.decisions_named(&numbers);
        assert_eq!(named.len(), 1);
        assert_eq!(named[0].commit, None);
        assert_eq!(missing, vec![9]);
    }

    proptest! {
        // No message, however hostile, makes the finder panic, and every id it finds is
        // written with the board's prefix and a number.
        #[test]
        fn every_id_found_is_well_formed(message in "(.|arz-[0-9.]{1,4}){0,20}") {
            let board = BoardSnapshot::new("arz", [], []);
            for id in board.task_ids_in(&message) {
                let number = id.strip_prefix("ARZ-").unwrap();
                let well_formed = number.split('.').all(|part| part.parse::<u64>().is_ok());
                prop_assert!(well_formed, "{}", id);
            }
        }
    }
}
