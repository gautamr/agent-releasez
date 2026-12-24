//! `arz check-commits`: every commit of a range, or a message such as a pull request title,
//! must be a Conventional Commit, so the commits arz reads say what they changed (ARZ-51).

use arz_core::{Code, ObjectId, Problem, Severity};
use arz_io::{EnvSnapshot, Git};

use crate::Done;
use crate::output::OutputArgs;

/// The flags of `arz check-commits`.
#[derive(Debug, clap::Args)]
#[command(group = clap::ArgGroup::new("what").required(true).multiple(true).args(["from_ref", "message"]))]
pub(crate) struct CheckCommitsArgs {
    /// The start of the range (excluded), as any git revision: in a pull request, its base.
    #[arg(long)]
    from_ref: Option<String>,
    /// The end of the range (included), as any git revision [default: HEAD].
    #[arg(long, requires = "from_ref")]
    to_ref: Option<String>,
    /// A message to check as well, such as the pull request title a squash merge commits with;
    /// repeat it for several.
    #[arg(long, value_name = "TEXT")]
    message: Vec<String>,
    /// How the result is printed, and where it is also written.
    #[command(flatten)]
    pub(crate) output: OutputArgs,
}

/// Checks each commit of the range, merges left out, and each message given; every one that is
/// not a Conventional Commit is an error. It needs no configuration and writes nothing.
///
/// # Errors
///
/// The repository or the refs cannot be read.
pub(crate) fn run(args: &CheckCommitsArgs, env: &EnvSnapshot) -> Result<Done, Problem> {
    let in_range = match &args.from_ref {
        Some(from) => {
            let git = Git::discover(env)?;
            let to = args.to_ref.as_deref().unwrap_or("HEAD");
            let range = arz_io::range::resolve(&git, from, to)?;
            // A rollback or diverged range is said, so an empty check is never silent.
            crate::facts::range_warnings(&range, from, to)
                .into_iter()
                .chain(unconventional_all(
                    &arz_core::conventional::improper(&git.commit_objects(&range.commits)?),
                    Severity::Error,
                ))
                .collect()
        }
        None => Vec::new(),
    };
    let given = args
        .message
        .iter()
        .filter(|message| !arz_core::conventional::proper(message))
        .map(|message| {
            Problem::error(
                Code::UnconventionalCommit,
                format!(
                    "the message {:?} is not a Conventional Commit; write it as type(scope)!: description, for example \"fix(api): handle an empty list\"",
                    subject_of(message)
                ),
            )
        });
    Ok(Done {
        written: Vec::new(),
        kinds: None,
        release: None,
        tag: None,
        problems: in_range.into_iter().chain(given).collect(),
        instructions: Vec::new(),
    })
}

/// The most commits named one by one; the rest are counted in one more problem, so a long
/// history does not flood the output or the annotations a runner shows.
const MAX_NAMED: usize = 20;

/// The problems for `improper` commits: the first [`MAX_NAMED`] by name, then one with the count
/// of the rest.
pub(crate) fn unconventional_all(
    improper: &[(ObjectId, String)],
    severity: Severity,
) -> Vec<Problem> {
    let rest = improper.len().saturating_sub(MAX_NAMED);
    let more = (rest > 0).then(|| {
        let message = format!(
            "{rest} more commit(s) of the range are not Conventional Commits either; only the first {MAX_NAMED} are named"
        );
        match severity {
            Severity::Error => Problem::error(Code::UnconventionalCommit, message),
            Severity::Warning => Problem::warning(Code::UnconventionalCommit, message),
        }
    });
    improper
        .iter()
        .take(MAX_NAMED)
        .map(|(id, subject)| unconventional(id, subject, severity))
        .chain(more)
        .collect()
}

/// The problem for commit `id` with `subject`, which is not a Conventional Commit: an error where
/// it can still be reworded (a pull request), a warning once it is history arz reads (ARZ-51).
fn unconventional(id: &ObjectId, subject: &str, severity: Severity) -> Problem {
    let what = format!(
        "commit {} {:?} is not a Conventional Commit",
        id.short12(),
        subject_of(subject)
    );
    match severity {
        Severity::Error => Problem::error(
            Code::UnconventionalCommit,
            format!(
                "{what}; reword it before it merges, as type(scope)!: description, for example \"fix(api): handle an empty list\""
            ),
        ),
        Severity::Warning => Problem::warning(
            Code::UnconventionalCommit,
            format!(
                "{what}, so arz cannot tell from it a feature, a fix or a breaking change (the semver rule counts it as a patch); check pull requests with arz check-commits to keep new ones out"
            ),
        ),
    }
}

/// The first line of `message`, cleaned and cut to 100 characters, to quote in a message.
fn subject_of(message: &str) -> String {
    let subject = arz_core::untrusted_text(message.lines().next().unwrap_or_default().as_bytes());
    subject.chars().take(100).collect()
}
