//! The result of a run and how it is printed (SPEC §7.1, §7.2): the outcome and its precedence,
//! the JSON result document, and GitHub workflow annotations.

use serde::Serialize;
use serde::ser::SerializeMap;

use crate::facts::{Availability, Kinds, Reason};
use crate::problem::{Outcome, Problem, Severity};
use crate::version::Release;

/// The JSON result's version, on its own counter (SPEC §7.2).
pub const RESULT_VERSION: u32 = 1;

/// The outcome of a whole run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RunOutcome {
    /// Everything asked was done.
    Success,
    /// A note was rejected by the check, or `arz version` found nothing to release.
    Rejected,
    /// An unknown flag or ref, an invalid configuration or facts file.
    Usage,
    /// History, tags, tools, credentials or files are missing or wrong.
    Surroundings,
    /// An action a rule forbids.
    Refused,
    /// A bug in arz.
    Internal,
}

impl RunOutcome {
    /// The outcome of a run that met `problems`: the first of internal, usage, surroundings,
    /// refused, rejected that an error leads to, else success. Warnings never change it.
    #[must_use]
    pub fn of(problems: &[Problem]) -> Self {
        problems
            .iter()
            .filter(|problem| problem.severity == Severity::Error)
            .map(|problem| match problem.code.outcome() {
                Outcome::Rejected => Self::Rejected,
                Outcome::Usage => Self::Usage,
                Outcome::Surroundings => Self::Surroundings,
                Outcome::Refused => Self::Refused,
                Outcome::Internal => Self::Internal,
            })
            .max_by_key(|outcome| outcome.precedence())
            .unwrap_or(Self::Success)
    }

    /// The rank of SPEC §7.1: when a run meets several outcomes, the highest rank wins, in the
    /// order internal, usage, surroundings, refused, rejected, success.
    const fn precedence(self) -> u8 {
        match self {
            Self::Success => 0,
            Self::Rejected => 1,
            Self::Refused => 2,
            Self::Surroundings => 3,
            Self::Usage => 4,
            Self::Internal => 5,
        }
    }

    /// The outcome as written.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Rejected => "rejected",
            Self::Usage => "usage",
            Self::Surroundings => "surroundings",
            Self::Refused => "refused",
            Self::Internal => "internal",
        }
    }
}

/// The JSON result of one run, keys in the order of SPEC §7.2.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RunResult {
    /// Always [`RESULT_VERSION`].
    pub result_version: u32,
    /// The command that ran.
    pub command: &'static str,
    /// The outcome.
    pub outcome: RunOutcome,
    /// The exit code the binary chose for the outcome.
    pub exit_code: u8,
    /// The files written, relative to the repository root.
    pub written: Vec<String>,
    /// Item counts per kind; empty when no facts were made.
    pub counts: Counts,
    /// The kinds not produced, with why.
    pub unavailable: Vec<UnavailableKind>,
    /// Every problem, sorted by file, line, then code.
    pub problems: Vec<ProblemEntry>,
    /// The next release, for `arz version` when there is one; absent for every other run.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<Release>,
    /// The deploy tag `arz tag` created; absent for every other run.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// The configured writer instructions `arz write` added to the prompt, per audience it
    /// drafted for; absent when it used none and for every other command (ARZ-46).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub instructions: Vec<UsedInstructions>,
}

/// The writer instructions from the configuration that a run added to an audience's prompt
/// (ARZ-46).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UsedInstructions {
    /// The audience.
    pub audience: String,
    /// The instructions, as cleaned from the configuration.
    pub text: String,
}

/// Item counts per kind, in the kind order of SPEC §4.2.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Counts(Vec<(&'static str, usize)>);

impl Serialize for Counts {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        self.0
            .iter()
            .try_for_each(|(kind, count)| map.serialize_entry(kind, count))?;
        map.end()
    }
}

/// A kind that was not produced.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UnavailableKind {
    /// The kind.
    pub kind: &'static str,
    /// Why.
    pub reason: Reason,
}

/// One problem in the result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProblemEntry {
    /// `error`, `warning` or `info`.
    pub severity: &'static str,
    /// The stable code.
    pub code: &'static str,
    /// The file it is about, relative to the repository root, if any.
    pub file: Option<String>,
    /// The line in that file, if any.
    pub line: Option<u32>,
    /// What happened and the fix.
    pub message: String,
}

impl RunResult {
    /// The result of a run of `command` that wrote `written`, made `kinds` (if it got that far)
    /// and met `problems`; `exit_code` is the binary's code for the outcome.
    #[must_use]
    pub fn new(
        command: &'static str,
        exit_code: u8,
        written: Vec<String>,
        kinds: Option<&Kinds>,
        problems: &[Problem],
    ) -> Self {
        let summary = kinds.map(Kinds::summary);
        let counts = Counts(
            summary
                .iter()
                .flatten()
                .map(|(kind, _, count)| (*kind, *count))
                .collect(),
        );
        let unavailable = summary
            .iter()
            .flatten()
            .filter_map(|(kind, availability, _)| match availability {
                Availability::Unavailable { reason } => Some(UnavailableKind {
                    kind,
                    reason: *reason,
                }),
                Availability::Produced => None,
            })
            .collect();
        let mut entries: Vec<ProblemEntry> = problems.iter().map(ProblemEntry::from).collect();
        entries.sort_by(|a, b| (&a.file, a.line, a.code).cmp(&(&b.file, b.line, b.code)));
        Self {
            result_version: RESULT_VERSION,
            command,
            outcome: RunOutcome::of(problems),
            exit_code,
            written,
            counts,
            unavailable,
            problems: entries,
            version: None,
            tag: None,
            instructions: Vec::new(),
        }
    }

    /// The same result, with the release `arz version` found.
    #[must_use]
    pub fn with_release(self, release: Release) -> Self {
        Self {
            version: Some(release),
            ..self
        }
    }

    /// The same result, with the deploy tag `arz tag` created.
    #[must_use]
    pub fn with_tag(self, tag: String) -> Self {
        Self {
            tag: Some(tag),
            ..self
        }
    }

    /// The same result, with the writer instructions `arz write` used (ARZ-46).
    #[must_use]
    pub fn with_instructions(self, instructions: Vec<UsedInstructions>) -> Self {
        Self {
            instructions,
            ..self
        }
    }

    /// The document: JSON, two spaces, `\n` and a final newline.
    ///
    /// # Errors
    ///
    /// Never for these types; the error is serde's.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self).map(|json| json + "\n")
    }

    /// The lines `--format github` prints: one workflow command per problem, one notice for the
    /// release when there is one, then the summary line `arz <command>: <outcome> (exit <code>)`.
    #[must_use]
    pub fn github_lines(&self) -> Vec<String> {
        let notice = self.version.as_ref().map(|release| {
            annotation(&ProblemEntry {
                severity: "info",
                code: "version",
                file: None,
                line: None,
                message: release.notice(),
            })
        });
        let tagged = self.tag.as_ref().map(|tag| {
            annotation(&ProblemEntry {
                severity: "info",
                code: "tag",
                file: None,
                line: None,
                message: format!("created {tag}"),
            })
        });
        self.problems
            .iter()
            .map(annotation)
            .chain(notice)
            .chain(tagged)
            .chain(std::iter::once(format!(
                "arz {}: {} (exit {})",
                self.command,
                self.outcome.as_str(),
                self.exit_code
            )))
            .collect()
    }
}

impl From<&Problem> for ProblemEntry {
    fn from(problem: &Problem) -> Self {
        Self {
            severity: problem.severity.as_str(),
            code: problem.code.as_str(),
            file: problem.file.clone(),
            line: problem.line,
            message: problem.message.clone(),
        }
    }
}

/// One problem as a GitHub workflow command. In the message `%`, `\r` and `\n` are escaped; in
/// property values `:` and `,` as well, so text from the repository can neither start a line of
/// its own nor issue a workflow command.
#[must_use]
pub fn annotation(problem: &ProblemEntry) -> String {
    let command = match problem.severity {
        "error" => "error",
        "warning" => "warning",
        _ => "notice",
    };
    let properties: Vec<String> = [
        problem
            .file
            .as_ref()
            .map(|file| format!("file={}", escape_property(file))),
        problem.line.map(|line| format!("line={line}")),
        Some(format!(
            "title={}",
            escape_property(&format!("arz {}", problem.code))
        )),
    ]
    .into_iter()
    .flatten()
    .collect();
    format!(
        "::{command} {}::{}",
        properties.join(","),
        escape_data(&problem.message)
    )
}

fn escape_data(text: &str) -> String {
    text.replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
}

fn escape_property(text: &str) -> String {
    escape_data(text).replace(':', "%3A").replace(',', "%2C")
}

#[cfg(test)]
mod tests {
    use super::{ProblemEntry, RunOutcome, RunResult, annotation};
    use crate::ObjectId;
    use crate::facts::{Kind, Kinds, Reason};
    use crate::problem::{Code, Problem};
    use crate::version::{Release, Version, VersionRule};

    fn kinds() -> Kinds {
        Kinds {
            commits: Kind::produced(Vec::new()),
            tasks: Kind::unavailable(Reason::NotConfigured),
            decisions: Kind::unavailable(Reason::NotConfigured),
            migrations: Kind::unavailable(Reason::NotConfigured),
            contract: Kind::unavailable(Reason::NotConfigured),
            consumers: Kind::produced(Vec::new()),
        }
    }

    #[test]
    fn outcome_precedence_is_internal_usage_surroundings() {
        let usage = Problem::error(Code::ConfigInvalid, "x");
        let surroundings = Problem::error(Code::ToolMissing, "x");
        let internal = Problem::error(Code::Internal, "x");
        let warning = Problem::warning(Code::DivergedRange, "x");
        assert_eq!(RunOutcome::of(&[]), RunOutcome::Success);
        assert_eq!(
            RunOutcome::of(std::slice::from_ref(&warning)),
            RunOutcome::Success
        );
        assert_eq!(
            RunOutcome::of(&[surroundings.clone(), usage.clone()]),
            RunOutcome::Usage
        );
        assert_eq!(
            RunOutcome::of(&[usage, surroundings, internal]),
            RunOutcome::Internal
        );
    }

    #[test]
    fn the_result_lists_counts_in_kind_order_and_the_kinds_not_produced() {
        let result = RunResult::new(
            "facts",
            0,
            vec!["a/facts.json".to_owned()],
            Some(&kinds()),
            &[],
        );
        let json = result.to_json().unwrap();
        let counts = json.find("\"commits\": 0").unwrap();
        let consumers = json.find("\"consumers\": 0").unwrap();
        assert!(counts < consumers, "{json}");
        assert!(json.starts_with("{\n  \"result_version\": 1,\n  \"command\": \"facts\",\n  \"outcome\": \"success\",\n  \"exit_code\": 0,"), "{json}");
        assert_eq!(result.unavailable.len(), 4);
        assert_eq!(result.unavailable[0].kind, "tasks");
    }

    #[test]
    fn a_run_without_facts_has_empty_counts() {
        let problem = Problem::error(Code::RefNotFound, "nope");
        let result = RunResult::new("facts", 2, Vec::new(), None, &[problem]);
        let json = result.to_json().unwrap();
        assert!(json.contains("\"counts\": {}"), "{json}");
        assert!(json.contains("\"unavailable\": []"), "{json}");
        assert_eq!(result.outcome, RunOutcome::Usage);
    }

    #[test]
    fn annotations_cannot_break_out_of_their_line() {
        let entry = ProblemEntry {
            severity: "error",
            code: "ref-not-found",
            file: Some("a:b,c".to_owned()),
            line: Some(4),
            message: "100%\r\n::error::injected".to_owned(),
        };
        assert_eq!(
            annotation(&entry),
            "::error file=a%3Ab%2Cc,line=4,title=arz ref-not-found::100%25%0D%0A::error::injected"
        );
    }

    #[test]
    fn github_lines_end_with_the_summary() {
        let problem = Problem::warning(Code::DivergedRange, "diverged");
        let result = RunResult::new("facts", 0, Vec::new(), None, &[problem]);
        assert_eq!(
            result.github_lines(),
            [
                "::warning title=arz diverged-range::diverged".to_owned(),
                "arz facts: success (exit 0)".to_owned()
            ]
        );
    }

    // ARZ-29: nothing to release is the rejected outcome, so any other error wins over it (SPEC §7.1).
    #[test]
    fn nothing_to_release_is_rejected_and_loses_to_every_other_error() {
        let none = Problem::error(Code::NoRelease, "x");
        assert_eq!(Code::NoRelease.as_str(), "no-release");
        assert_eq!(
            RunOutcome::of(std::slice::from_ref(&none)),
            RunOutcome::Rejected
        );
        for other in [Code::ConfigInvalid, Code::TagsMissing, Code::Internal] {
            let outcome = RunOutcome::of(&[none.clone(), Problem::error(other, "y")]);
            assert_ne!(outcome, RunOutcome::Rejected, "{other:?}");
        }
        let warning = Problem::warning(Code::FirstRelease, "x");
        assert_eq!(Code::FirstRelease.as_str(), "first-release");
        assert_eq!(RunOutcome::of(&[warning]), RunOutcome::Success);
    }

    // ARZ-29 AC #5: the version object is part of the result only when a command made one.
    #[test]
    fn the_version_object_is_absent_unless_the_command_made_a_release() {
        let plain = RunResult::new("facts", 0, Vec::new(), None, &[]);
        assert!(!plain.to_json().unwrap().contains("\"version\""));
        let release = Release::first(
            "app-v",
            VersionRule::Semver,
            Version::parse("0.1.0").unwrap(),
            ObjectId::parse("1111111111111111111111111111111111111111").unwrap(),
        );
        let result = RunResult::new("version", 0, Vec::new(), None, &[]).with_release(release);
        let json = result.to_json().unwrap();
        let problems = json.find("\"problems\"").unwrap();
        let version = json.find("\"version\": {").unwrap();
        assert!(problems < version, "the version object comes last: {json}");
        assert!(json.contains("\"tag\": \"app-v0.1.0\""), "{json}");
    }

    // ARZ-29 AC #5: --format github prints the release as one notice before the summary line.
    #[test]
    fn github_lines_hold_one_notice_for_a_release() {
        let release = Release::first(
            "app-v",
            VersionRule::Semver,
            Version::parse("0.1.0").unwrap(),
            ObjectId::parse("1111111111111111111111111111111111111111").unwrap(),
        );
        let warning = Problem::warning(Code::FirstRelease, "no release yet");
        let result =
            RunResult::new("version", 0, Vec::new(), None, &[warning]).with_release(release);
        assert_eq!(
            result.github_lines(),
            [
                "::warning title=arz first-release::no release yet".to_owned(),
                "::notice title=arz version::first release app-v0.1.0 (version 0.1.0; the configured initial version)".to_owned(),
                "arz version: success (exit 0)".to_owned()
            ]
        );
    }
}
