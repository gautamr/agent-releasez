//! Problems arz reports, with stable codes and the outcome each one leads to (SPEC §7.1).

use std::fmt;

/// How bad a problem is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// The command fails.
    Error,
    /// The command succeeds, and the reader should know.
    Warning,
}

impl Severity {
    /// The severity as written.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
        }
    }
}

/// The outcome a failing problem leads to; the binary maps each to its exit code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Outcome {
    /// Exit 1: a note the check rejects, or nothing for `arz version` to release.
    Rejected,
    /// Exit 2: an unknown flag or ref, an invalid configuration.
    Usage,
    /// Exit 3: history, tags, tools or files the run needs are missing or wrong.
    Surroundings,
    /// Exit 4: an action a rule forbids, such as naming a tag that exists.
    Refused,
    /// Exit 5: a bug in arz, or output from a tool that arz cannot read.
    Internal,
}

/// A stable, kebab-case problem code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Code {
    /// A ref that does not resolve to a commit, in a complete clone.
    RefNotFound,
    /// A configuration that cannot be read or breaks a rule of SPEC §3.1.
    ConfigInvalid,
    /// A configuration key for a delta kind this arz cannot produce yet.
    ConfigUnsupported,
    /// A flag that does not fit the configuration, such as `--board-checkout` without a board
    /// in another repository.
    FlagInvalid,
    /// A facts file that is not JSON, does not match the schema, or is of another version.
    FactsInvalid,
    /// `--component` names no component, or is missing when there are several.
    ComponentUnknown,
    /// `--audience` names an audience the configuration does not list.
    AudienceUnknown,
    /// The clone is shallow and the range needs history it lacks.
    ShallowHistory,
    /// A ref does not resolve and the clone has no tags.
    TagsMissing,
    /// The configured `pushed` ref does not resolve in this clone.
    PushedMissing,
    /// A board in another repository with no checkout to read it from, or a checkout that does
    /// not hold the board at `--board-ref`.
    BoardMissing,
    /// The repository has a grafts file, which git-cliff would follow.
    GraftsPresent,
    /// git, or a pinned tool, is not on `PATH`.
    ToolMissing,
    /// git is too old, or a pinned tool is at another version.
    ToolVersion,
    /// git or a pinned tool failed, or the Messages API could not be reached or refused.
    ToolFailed,
    /// `arz write --engine api` found no usable `ANTHROPIC_API_KEY`, so it writes nothing.
    CredentialMissing,
    /// The working directory is not inside a git repository.
    NotARepository,
    /// A file arz must read or write cannot be.
    PathAccess,
    /// The from-ref is not an ancestor of the to-ref, nor the other way round.
    DivergedRange,
    /// The to-ref is a proper ancestor of the from-ref.
    RollbackRange,
    /// A commit message names a task id the board does not hold.
    TaskNotOnBoard,
    /// A commit message names a decision id the board does not hold.
    DecisionNotOnBoard,
    /// A board file arz cannot read, which is left out of the facts.
    BoardFileUnreadable,
    /// A note line that cites nothing in the facts.
    UncitedLine,
    /// A citation that names nothing in the facts, or several commits.
    UnknownCitation,
    /// A deployed claim the facts do not back.
    UnsupportedDeployed,
    /// A note line with a link, an image, a URL or HTML outside a cited quote (ARZ-36).
    LinkInNote,
    /// `arz version` found nothing to release since the component's latest release.
    NoRelease,
    /// A commit, or a message given to check, that is not a Conventional Commit (ARZ-51).
    UnconventionalCommit,
    /// A configured `OpenAPI` file at neither end of a range (ARZ-52).
    OpenapiMissing,
    /// A breaking contract change none of whose commits is marked breaking (ARZ-52).
    UnmarkedBreakingChange,
    /// The tag a command would name or create already exists; tags are never moved.
    TagExists,
    /// `arz tag` was given no confirmation that the deploy happened, so it creates no tag.
    DeployUnconfirmed,
    /// A tag under an environment's deploy prefix that is not one `arz tag` writes: lightweight,
    /// named without a timestamp that exists, a tag object made for another name or pointing at
    /// a tag, or a message without the subject, one confirmation and a readable build. It is
    /// left out.
    DeployTagIgnored,
    /// `arz version` found no release tag in a complete clone with tags, and printed the
    /// initial version.
    FirstRelease,
    /// A tool printed output arz cannot read.
    Internal,
}

impl Code {
    /// The code as printed.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RefNotFound => "ref-not-found",
            Self::ConfigInvalid => "config-invalid",
            Self::ConfigUnsupported => "config-unsupported",
            Self::FlagInvalid => "flag-invalid",
            Self::FactsInvalid => "facts-invalid",
            Self::ComponentUnknown => "component-unknown",
            Self::AudienceUnknown => "audience-unknown",
            Self::ShallowHistory => "shallow-history",
            Self::TagsMissing => "tags-missing",
            Self::PushedMissing => "pushed-missing",
            Self::BoardMissing => "board-missing",
            Self::GraftsPresent => "grafts-present",
            Self::ToolMissing => "tool-missing",
            Self::ToolVersion => "tool-version",
            Self::ToolFailed => "tool-failed",
            Self::CredentialMissing => "credential-missing",
            Self::NotARepository => "not-a-repository",
            Self::PathAccess => "path-access",
            Self::DivergedRange => "diverged-range",
            Self::RollbackRange => "rollback-range",
            Self::TaskNotOnBoard => "task-not-on-board",
            Self::DecisionNotOnBoard => "decision-not-on-board",
            Self::BoardFileUnreadable => "board-file-unreadable",
            Self::UncitedLine => "uncited-line",
            Self::UnknownCitation => "unknown-citation",
            Self::UnsupportedDeployed => "unsupported-deployed",
            Self::LinkInNote => "link-in-note",
            Self::NoRelease => "no-release",
            Self::UnconventionalCommit => "unconventional-commit",
            Self::OpenapiMissing => "openapi-missing",
            Self::UnmarkedBreakingChange => "unmarked-breaking-change",
            Self::TagExists => "tag-exists",
            Self::DeployUnconfirmed => "deploy-unconfirmed",
            Self::DeployTagIgnored => "deploy-tag-ignored",
            Self::FirstRelease => "first-release",
            Self::Internal => "internal",
        }
    }

    /// The outcome when this problem is an error. `diverged-range`, `rollback-range`,
    /// `task-not-on-board`, `decision-not-on-board`, `board-file-unreadable`, `first-release` and
    /// `deploy-tag-ignored` are only ever warnings, which leave the exit code at 0; their row here is never used.
    #[must_use]
    pub const fn outcome(self) -> Outcome {
        match self {
            Self::RefNotFound
            | Self::ConfigInvalid
            | Self::ConfigUnsupported
            | Self::FlagInvalid
            | Self::FactsInvalid
            | Self::ComponentUnknown
            | Self::AudienceUnknown
            | Self::OpenapiMissing => Outcome::Usage,
            Self::ShallowHistory
            | Self::TagsMissing
            | Self::PushedMissing
            | Self::BoardMissing
            | Self::GraftsPresent
            | Self::ToolMissing
            | Self::ToolVersion
            | Self::ToolFailed
            | Self::CredentialMissing
            | Self::NotARepository
            | Self::PathAccess
            | Self::DivergedRange
            | Self::RollbackRange
            | Self::TaskNotOnBoard
            | Self::DecisionNotOnBoard
            | Self::BoardFileUnreadable
            | Self::FirstRelease
            | Self::DeployTagIgnored => Outcome::Surroundings,
            Self::UncitedLine
            | Self::UnknownCitation
            | Self::UnsupportedDeployed
            | Self::LinkInNote
            | Self::UnconventionalCommit
            | Self::UnmarkedBreakingChange
            | Self::NoRelease => Outcome::Rejected,
            Self::TagExists | Self::DeployUnconfirmed => Outcome::Refused,
            Self::Internal => Outcome::Internal,
        }
    }
}

/// A problem: a code, a severity and a message that says what to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// The stable code.
    pub code: Code,
    /// Error or warning.
    pub severity: Severity,
    /// What happened and, when there is one, the fix.
    pub message: String,
    /// The file it is about, relative to the repository root, if any.
    pub file: Option<String>,
    /// The line in that file, from 1, if any.
    pub line: Option<u32>,
}

impl Problem {
    /// An error with this code.
    #[must_use]
    pub fn error(code: Code, message: impl Into<String>) -> Self {
        Self {
            code,
            severity: Severity::Error,
            message: message.into(),
            file: None,
            line: None,
        }
    }

    /// A warning with this code.
    #[must_use]
    pub fn warning(code: Code, message: impl Into<String>) -> Self {
        Self {
            code,
            severity: Severity::Warning,
            message: message.into(),
            file: None,
            line: None,
        }
    }

    /// The same problem, about `line` of `file`.
    #[must_use]
    pub fn at(self, file: &str, line: Option<u32>) -> Self {
        Self {
            file: Some(file.to_owned()),
            line,
            ..self
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let place = match (&self.file, self.line) {
            (Some(file), Some(line)) => format!("{file}:{line}: "),
            (Some(file), None) => format!("{file}: "),
            (None, _) => String::new(),
        };
        write!(
            formatter,
            "{}[{}]: {place}{}",
            self.severity.as_str(),
            self.code.as_str(),
            self.message
        )
    }
}
