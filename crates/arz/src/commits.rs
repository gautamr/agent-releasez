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
            let range =
                arz_io::range::resolve(&git, from, args.to_ref.as_deref().unwrap_or("HEAD"))?;
            arz_core::conventional::improper(&git.commit_objects(&range.commits)?)
                .iter()
                .map(|(id, subject)| unconventional(id, subject, Severity::Error))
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

/// The problem for commit `id` with `subject`, which is not a Conventional Commit: an error where
/// it can still be reworded (a pull request), a warning once it is history arz reads (ARZ-51).
pub(crate) fn unconventional(id: &ObjectId, subject: &str, severity: Severity) -> Problem {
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
                "{what}, so arz counts it as a patch and cannot tell a feature or a breaking change; check pull requests with arz check-commits to keep new ones out"
            ),
        ),
    }
}

/// The first line of `message`, cleaned and cut to 100 characters, to quote in a message.
fn subject_of(message: &str) -> String {
    let subject = arz_core::untrusted_text(message.lines().next().unwrap_or_default().as_bytes());
    subject.chars().take(100).collect()
}
