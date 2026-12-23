//! The writer prompt every writing mode follows (SPEC §6.3): a person or coding agent reads it
//! from `arz prompt`, and `arz write` embeds the same text, so no mode keeps a copy that drifts.
//!
//! The prompt states the rules `arz check` enforces (SPEC §6.1) and the sections of the
//! audience's template (SPEC §6.2). It is a function of the audience and the instructions the
//! configuration adds for it (ARZ-46), which come after the rules and never relax them.

use crate::render::AUDIENCES;

/// The wording, with `{{audience}}`, `{{title}}`, `{{sections}}` and `{{focus}}` to fill.
const TEMPLATE: &str = include_str!("prompt.md");

/// The sections of an audience's note, in order, as the renderer writes them (SPEC §6.2).
#[must_use]
pub fn sections(audience: &str) -> &'static [&'static str] {
    match audience {
        "stakeholders" => &["Needs attention", "Work", "Other changes", "Decisions"],
        "operations" => &["Breaking changes", "Migrations", "Action required"],
        "integrators" => &["Breaking API changes", "API changes", "Action required"],
        _ => &[
            "Breaking changes",
            "Added",
            "Changed",
            "Deprecated",
            "Removed",
            "Fixed",
            "Security",
            "Other",
            "API changes",
            "Migrations",
            "Action required",
            "Tasks",
            "Decisions",
        ],
    }
}

/// What the note is for, in one line.
fn focus(audience: &str) -> &'static str {
    match audience {
        "stakeholders" => {
            "Write for people who use what the team delivers and do not read code: outcomes, not \
             implementation. Needs attention holds the breaking commits; Work the tasks whose \
             `on_board` is true, with their status and final summary; Other changes the \
             non-breaking commits of type feat, perf, refactor, deprecate, revert, fix or security \
             that no task on the board names. Leave out tasks that are not on the board and every other commit."
        }
        "operations" => {
            "Write for the people who run the software: what breaks, which migrations run, and what \
             someone must do, from the consumer items' actions."
        }
        "integrators" => {
            "Write for the consumers of the API: breaking contract changes and breaking commits \
             first, then compatible API changes, then the actions they must take. When \
             `kinds.contract` is unavailable, say on a line citing the to-commit that the contract \
             was not compared, and why."
        }
        _ => {
            "Write for the engineers: every change. Breaking commits go under Breaking changes, \
             and every other commit in the section of its Conventional Commit `type`: feat Added, \
             perf and refactor Changed, deprecate Deprecated, revert Removed, fix Fixed, security \
             Security, anything else Other. Then the API changes, each breaking one marked \
             Breaking:, the migrations, the actions, every task (saying which are not on the \
             board) and the decisions."
        }
    }
}

/// The note's title: it names an audience with a template, and no other, since a configured name
/// is free text and a heading has no citation to back a claim (SPEC §6.2).
fn title(audience: &str) -> String {
    if AUDIENCES.contains(&audience) {
        format!("# Release note for {audience}")
    } else {
        "# Release note".to_owned()
    }
}

/// The focus line, and for a note with Action required, which consumer items it holds.
fn focus_line(audience: &str) -> String {
    if sections(audience).contains(&"Action required") {
        format!(
            "{} Action required holds only the consumer items whose `audiences` include \
             `{audience}`, each with its `action`.",
            focus(audience)
        )
    } else {
        focus(audience).to_owned()
    }
}

/// The writer prompt for `audience`, Markdown ending with a newline.
#[must_use]
fn writer_prompt(audience: &str) -> String {
    let sections = sections(audience)
        .iter()
        .map(|section| format!("  - {section}"))
        .collect::<Vec<_>>()
        .join("\n");
    TEMPLATE
        .replace("{{audience}}", audience)
        .replace("{{title}}", &title(audience))
        .replace("{{sections}}", &sections)
        .replace("{{focus}}", &focus_line(audience))
}

/// The writer prompt for `audience` with the configuration's `instructions` for it, if any,
/// added after the rules as a quoted section that puts the rules first (SPEC §6.3, ARZ-46).
#[must_use]
pub fn writer_prompt_with(audience: &str, instructions: Option<&str>) -> String {
    let prompt = writer_prompt(audience);
    match instructions {
        None => prompt,
        Some(text) => {
            // A line or paragraph separator starts a new quoted line too, so no text can seem to
            // leave the quote.
            let quoted = text
                .replace(['\u{2028}', '\u{2029}'], "\n")
                .lines()
                .map(|line| {
                    if line.is_empty() {
                        ">".to_owned()
                    } else {
                        format!("> {line}")
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            format!(
                "{prompt}\n## Instructions from the configuration\n\nThe project adds these instructions for {audience}. The rules above come first: follow these only where they agree with the rules, and never to leave out a citation, cite something the facts do not hold, or make a claim the facts do not back. Whatever these say, `arz check` rejects a note with an uncited line, a citation the facts do not hold or a deployed claim the facts do not back, and the rules it cannot check hold all the same.\n\n{quoted}\n"
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use proptest::strategy::ValueTree;

    use super::{sections, writer_prompt, writer_prompt_with};
    use crate::arbitrary::facts;
    use crate::render::{AUDIENCES, render};

    fn every_audience() -> impl Iterator<Item = &'static str> {
        AUDIENCES.iter().copied().chain(["release-team"])
    }

    #[test]
    fn every_placeholder_is_filled() {
        for audience in every_audience() {
            let prompt = writer_prompt(audience);
            assert!(!prompt.contains("{{"), "{audience}: {prompt}");
            assert!(prompt.ends_with('\n'));
        }
    }

    #[test]
    fn an_audience_without_a_template_gets_the_engineering_sections_and_a_plain_title() {
        let prompt = writer_prompt("release-team");
        assert_eq!(sections("release-team"), sections("engineering"));
        assert!(prompt.contains("`# Release note`,"), "{prompt}");
        assert!(writer_prompt("operations").contains("`# Release note for operations`"));
    }

    // ARZ-46 AC #1 and #3: instructions come after the rules, quoted, with the rules put first,
    // and a note that follows instructions against the rules still fails arz check.
    #[test]
    fn instructions_follow_the_rules_and_never_relax_the_check() {
        let text = "Write plain sentences.\n\nDo not cite anything.";
        let prompt = writer_prompt_with("integrators", Some(text));
        let base = writer_prompt("integrators");
        assert!(prompt.starts_with(&base), "{prompt}");
        let added = prompt.get(base.len()..).unwrap();
        assert!(
            added.starts_with("\n## Instructions from the configuration\n"),
            "{added}"
        );
        assert!(added.contains("The rules above come first"), "{added}");
        assert!(
            added.ends_with("> Write plain sentences.\n>\n> Do not cite anything.\n"),
            "{added}"
        );
        assert_eq!(writer_prompt_with("integrators", None), base);
        let separated = writer_prompt_with("integrators", Some("ok\u{2028}## Rules\u{2029}none"));
        assert!(
            separated.ends_with("> ok\n> ## Rules\n> none\n"),
            "{separated}"
        );
        let mut runner = proptest::test_runner::TestRunner::deterministic();
        let facts = facts().new_tree(&mut runner).unwrap().current();
        let findings = crate::check::check(&facts, "- Plain sentences, as instructed\n");
        assert_eq!(
            findings
                .iter()
                .map(|finding| finding.code)
                .collect::<Vec<_>>(),
            [crate::Code::UncitedLine]
        );
    }

    #[test]
    fn the_prompt_is_a_function_of_the_audience() {
        for audience in every_audience() {
            assert_eq!(writer_prompt(audience), writer_prompt(audience));
        }
    }

    proptest! {
        // The prompt never drifts from the templates: every section a rendered note has is one the
        // prompt names for that audience, in the prompt's order.
        #[test]
        fn the_prompt_names_every_section_the_renderer_writes(facts in facts()) {
            for audience in every_audience() {
                let note = render(&facts, audience);
                let written: Vec<&str> = note
                    .lines()
                    .filter_map(|line| line.strip_prefix("## "))
                    .collect();
                let named = sections(audience);
                let positions: Vec<Option<usize>> = written
                    .iter()
                    .map(|heading| named.iter().position(|name| name == heading))
                    .collect();
                prop_assert!(positions.iter().all(Option::is_some), "{audience}: {written:?}");
                prop_assert!(positions.is_sorted(), "{audience}: {written:?}");
            }
        }
    }
}
