//! Notes from templates, with no model (SPEC §5, §6.1): one per audience, every line citing
//! the facts, repository text escaped and quoted, so `check(facts, render(facts))` accepts it.
//!
//! Sections follow Keep a Changelog 1.1.0, breaking changes first. A commit's section comes from
//! its Conventional Commit type: `feat` is Added, `fix` Fixed, `perf` and `refactor` Changed,
//! `revert` Removed, `deprecate` Deprecated, `security` Security, and everything else, a message
//! that is not a Conventional Commit included, Other. Headings are fixed words that make no
//! deployed claim.

use crate::Impact;
use crate::citable::Citable;
use crate::facts::{Availability, CommitItem, ConsumerItem, ContractItem, Facts, Reason, TaskItem};
use crate::markdown::quote;
use crate::range::Shape;

/// The audiences with a template of their own; any other audience gets the engineering note.
pub const AUDIENCES: [&str; 4] = ["engineering", "stakeholders", "operations", "integrators"];

/// The note for `audience`, ending with a newline.
#[must_use]
pub fn render(facts: &Facts, audience: &str) -> String {
    let note = Note::new(facts, audience);
    let lines = match audience {
        "stakeholders" => note.stakeholders(),
        "operations" => note.operations(),
        "integrators" => note.integrators(),
        _ => note.engineering(),
    };
    lines.join("\n") + "\n"
}

struct Note<'a> {
    facts: &'a Facts,
    audience: &'a str,
    citable: Citable,
}

/// A section: its heading and its lines; left out when it has none.
fn section(heading: &str, lines: Vec<String>) -> Vec<String> {
    if lines.is_empty() {
        Vec::new()
    } else {
        [String::new(), format!("## {heading}")]
            .into_iter()
            .chain(lines)
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Change {
    Added,
    Changed,
    Deprecated,
    Removed,
    Fixed,
    Security,
    Other,
}

fn change(commit: &CommitItem) -> Change {
    match commit.kind.as_deref() {
        Some("feat") => Change::Added,
        Some("perf" | "refactor") => Change::Changed,
        Some("deprecate") => Change::Deprecated,
        Some("revert") => Change::Removed,
        Some("fix") => Change::Fixed,
        Some("security") => Change::Security,
        _ => Change::Other,
    }
}

impl<'a> Note<'a> {
    fn new(facts: &'a Facts, audience: &'a str) -> Self {
        Self {
            facts,
            audience,
            citable: Citable::of(facts),
        }
    }

    fn cite(&self, id: &crate::ObjectId) -> String {
        format!("[{}]", self.citable.commit_citation(id))
    }

    fn cite_all(&self, ids: &[crate::ObjectId]) -> String {
        if ids.is_empty() {
            self.cite(&self.facts.range.to.commit)
        } else {
            ids.iter()
                .map(|id| self.cite(id))
                .collect::<Vec<_>>()
                .join(" ")
        }
    }

    /// The title names a known audience only: a configured name is free text and could make a
    /// claim (an audience called `live`), which a heading without citations cannot back.
    fn title(&self, name: Option<&str>) -> Vec<String> {
        let heading = name.map_or_else(
            || "# Release note".to_owned(),
            |name| format!("# Release note for {name}"),
        );
        vec![heading, String::new(), self.range_line()]
    }

    /// The first content line: the range, and its shape when it is not linear (SPEC §2.2).
    fn range_line(&self) -> String {
        let range = &self.facts.range;
        let (from, to) = (
            format!(
                "{} {}",
                quote(&range.from.reference),
                self.cite(&range.from.commit)
            ),
            format!(
                "{} {}",
                quote(&range.to.reference),
                self.cite(&range.to.commit)
            ),
        );
        match range.shape {
            Shape::Linear => format!(
                "Component {} from {from} to {to}.",
                quote(&self.facts.component.name)
            ),
            Shape::Diverged => format!(
                "This range is diverged: {from} is not an ancestor of {to}, and {} commit(s) of the from-ref are not in it{}.",
                range.dropped,
                range
                    .merge_base
                    .as_ref()
                    .map_or_else(String::new, |base| format!(
                        "; merge base {}",
                        self.cite(base)
                    ))
            ),
            Shape::Rollback => format!(
                "This range is a rollback: {to} is an ancestor of {from}, so it holds no commits and {} commit(s) are left behind.",
                range.dropped
            ),
        }
    }

    fn commits(&self) -> &[CommitItem] {
        &self.facts.kinds.commits.items
    }

    fn commit_line(&self, commit: &CommitItem) -> String {
        let scope = commit
            .scope
            .as_deref()
            .map_or_else(String::new, |scope| format!("{}: ", quote(scope)));
        let note = commit
            .breaking_note
            .as_deref()
            .map_or_else(String::new, |note| format!(": {}", quote(note)));
        format!(
            "- {scope}{}{note} {}",
            quote(&commit.summary),
            self.cite(&commit.id)
        )
    }

    fn breaking(&self) -> Vec<String> {
        self.commits()
            .iter()
            .filter(|commit| commit.breaking)
            .map(|commit| self.commit_line(commit))
            .collect()
    }

    fn of_change(&self, wanted: Change, keep: impl Fn(&CommitItem) -> bool) -> Vec<String> {
        self.commits()
            .iter()
            .filter(|commit| !commit.breaking && change(commit) == wanted && keep(commit))
            .map(|commit| self.commit_line(commit))
            .collect()
    }

    fn task_line(task: &TaskItem) -> String {
        match (&task.title, &task.status) {
            (Some(title), Some(status)) if task.on_board => {
                let summary = task
                    .final_summary
                    .as_deref()
                    .map_or_else(String::new, |summary| format!(": {}", quote(summary)));
                format!(
                    "- [{}] {}, {}{summary}",
                    task.id,
                    quote(title),
                    quote(status)
                )
            }
            _ => format!(
                "- [{}] is named in a commit message and is not on the board.",
                task.id
            ),
        }
    }

    fn tasks(&self) -> Vec<String> {
        self.facts
            .kinds
            .tasks
            .items
            .iter()
            .map(Self::task_line)
            .collect()
    }

    fn decisions(&self) -> Vec<String> {
        self.facts
            .kinds
            .decisions
            .items
            .iter()
            .map(|decision| {
                format!(
                    "- [{}] {}, {}",
                    decision.id,
                    quote(&decision.title),
                    quote(&decision.status)
                )
            })
            .collect()
    }

    fn migrations(&self) -> Vec<String> {
        self.facts
            .kinds
            .migrations
            .items
            .iter()
            .map(|migration| {
                format!(
                    "- {} {}",
                    quote(&migration.path),
                    self.cite_all(&migration.commit.iter().cloned().collect::<Vec<_>>())
                )
            })
            .collect()
    }

    fn contract_line(&self, change: &ContractItem) -> String {
        let operation = change
            .operation
            .as_deref()
            .map_or_else(String::new, |operation| format!("{}: ", quote(operation)));
        format!(
            "- {operation}{} {}",
            quote(&change.text),
            self.cite_all(&change.commits)
        )
    }

    fn contract(&self, impact: Impact) -> Vec<String> {
        self.facts
            .kinds
            .contract
            .items
            .iter()
            .filter(|change| change.impact == impact)
            .map(|change| self.contract_line(change))
            .collect()
    }

    fn actions(&self) -> Vec<String> {
        self.facts
            .kinds
            .consumers
            .items
            .iter()
            .filter(|item| item.audiences.iter().any(|a| a == self.audience))
            .map(|item: &ConsumerItem| {
                format!("- {} {}", quote(&item.action), self.cite_all(&item.commits))
            })
            .collect()
    }

    fn nothing(&self, what: &str) -> Vec<String> {
        vec![
            String::new(),
            format!("{what} {}.", self.cite(&self.facts.range.to.commit)),
        ]
    }

    fn engineering(&self) -> Vec<String> {
        let all = |_: &CommitItem| true;
        let body: Vec<String> = [
            section("Breaking changes", self.breaking()),
            section("Added", self.of_change(Change::Added, all)),
            section("Changed", self.of_change(Change::Changed, all)),
            section("Deprecated", self.of_change(Change::Deprecated, all)),
            section("Removed", self.of_change(Change::Removed, all)),
            section("Fixed", self.of_change(Change::Fixed, all)),
            section("Security", self.of_change(Change::Security, all)),
            section("Other", self.of_change(Change::Other, all)),
            section("API changes", self.contract_all()),
            section("Migrations", self.migrations()),
            section("Action required", self.actions()),
            section("Tasks", self.tasks()),
            section("Decisions", self.decisions()),
        ]
        .concat();
        let body = if self.commits().is_empty() {
            [
                self.nothing("No commit of this component is in the range"),
                body,
            ]
            .concat()
        } else {
            body
        };
        [
            self.title((self.audience == "engineering").then_some("engineering")),
            body,
        ]
        .concat()
    }

    fn contract_all(&self) -> Vec<String> {
        self.facts
            .kinds
            .contract
            .items
            .iter()
            .map(|change| match change.impact {
                Impact::Breaking => self.contract_line(change).replacen("- ", "- Breaking: ", 1),
                Impact::Compatible => self.contract_line(change),
            })
            .collect()
    }

    fn stakeholders(&self) -> Vec<String> {
        let on_board: Vec<&TaskItem> = self
            .facts
            .kinds
            .tasks
            .items
            .iter()
            .filter(|task| task.on_board)
            .collect();
        let untracked = |commit: &CommitItem| {
            !on_board
                .iter()
                .any(|task| task.commits.contains(&commit.id))
        };
        let labelled = |wanted: Change, label: &str| {
            self.of_change(wanted, untracked)
                .into_iter()
                .map(|line| line.replacen("- ", &format!("- {label}: "), 1))
                .collect::<Vec<_>>()
        };
        let other = [
            labelled(Change::Added, "New"),
            labelled(Change::Changed, "Improved"),
            labelled(Change::Deprecated, "Deprecated"),
            labelled(Change::Removed, "Removed"),
            labelled(Change::Fixed, "Fixed"),
            labelled(Change::Security, "Security"),
        ]
        .concat();
        let work: Vec<String> = on_board.iter().map(|task| Self::task_line(task)).collect();
        let body = [
            section("Needs attention", self.breaking()),
            section("Work", work),
            section("Other changes", other),
            section("Decisions", self.decisions()),
        ]
        .concat();
        let body = if body.is_empty() {
            self.nothing("No change for the people the team delivers to is recorded in this range")
        } else {
            body
        };
        [self.title(Some("stakeholders")), body].concat()
    }

    fn operations(&self) -> Vec<String> {
        let body = [
            section("Breaking changes", self.breaking()),
            section("Migrations", self.migrations()),
            section("Action required", self.actions()),
        ]
        .concat();
        let body = if body.is_empty() {
            self.nothing("No operational action is recorded for this range")
        } else {
            body
        };
        [self.title(Some("operations")), body].concat()
    }

    fn integrators(&self) -> Vec<String> {
        let contract_state = match &self.facts.kinds.contract.availability {
            Availability::Produced => Vec::new(),
            Availability::Unavailable {
                reason: Reason::NotConfigured,
            } => self.nothing("The API contract is not compared for this component"),
            Availability::Unavailable {
                reason: Reason::NoOpenapiFile,
            } => self.nothing(
                "The OpenAPI file is missing at one of the two ends, so the contract is not compared",
            ),
        };
        let body = [
            contract_state,
            section(
                "Breaking API changes",
                [self.contract(Impact::Breaking), self.breaking()].concat(),
            ),
            section("API changes", self.contract(Impact::Compatible)),
            section("Action required", self.actions()),
        ]
        .concat();
        let body = if body.is_empty() {
            self.nothing("No API change is recorded for this range")
        } else {
            body
        };
        [self.title(Some("integrators")), body].concat()
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::{AUDIENCES, render};
    use crate::arbitrary::facts;
    use crate::check::check;

    proptest! {
        // ARZ-6 AC #4: every note rendered from any facts passes the check, hostile text
        // included.
        #[test]
        fn every_rendered_note_passes_the_check(facts in facts()) {
            for audience in AUDIENCES.iter().copied().chain(["custom"]) {
                let note = render(&facts, audience);
                let findings = check(&facts, &note);
                prop_assert!(findings.is_empty(), "{audience}: {findings:?}\n{note}");
            }
        }

        // ARZ-6 AC #5: rendering is a function of the facts.
        #[test]
        fn rendering_twice_gives_the_same_bytes(facts in facts()) {
            for audience in AUDIENCES {
                prop_assert_eq!(render(&facts, audience), render(&facts, audience));
            }
        }
    }
}
