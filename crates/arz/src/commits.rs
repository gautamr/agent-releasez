//! `arz check-commits`: every commit of a range, or a message such as a pull request title,
//! must be a Conventional Commit, so the commits arz reads say what they changed (ARZ-51).

use std::collections::BTreeSet;

use arz_core::config::{Component, Config};
use arz_core::git_output::CommitObject;
use arz_core::range::Range;
use arz_core::{Code, ObjectId, Problem, Severity};
use arz_io::{EnvSnapshot, Git, Workspace};

use crate::Done;
use crate::delta::{self, EndNames};
use crate::facts::Failed;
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
    /// The configuration file, relative to the repository root [default: .arz.toml]; its
    /// components' `openapi` files are checked too when it names any.
    #[arg(long)]
    config: Option<String>,
    /// A message to check as well, such as the pull request title a squash merge commits with;
    /// repeat it for several.
    #[arg(long, value_name = "TEXT")]
    message: Vec<String>,
    /// How the result is printed, and where it is also written.
    #[command(flatten)]
    pub(crate) output: OutputArgs,
}

/// Checks each commit of the range and each message given; every one that is not a Conventional
/// Commit is an error. With a configuration that names `openapi` files, the contract checks of
/// [`contract_problems`] run too. It writes nothing.
///
/// # Errors
///
/// The repository or the refs cannot be read.
pub(crate) fn run(args: &CheckCommitsArgs, env: &EnvSnapshot) -> Result<Done, Problem> {
    let (in_range, breaking) = match &args.from_ref {
        Some(from) => {
            let git = Git::discover(env)?;
            let to = args.to_ref.as_deref().unwrap_or("HEAD");
            let range = arz_io::range::resolve(&git, from, to)?;
            let objects = git.commit_objects(&range.commits)?;
            let workspace = Workspace::new(git.root());
            let (config, _) = crate::facts::load_config(&git, &workspace, args.config.as_deref())?;
            let config = with_base_specs(&git, &range, config, args.config.as_deref())?;
            let marked = marked_breaking(&objects);
            // A breaking message marks the squash commit, and so every change of the range.
            let title_marked = args.message.iter().any(|message| {
                arz_core::conventional::parse(message).is_some_and(|parsed| parsed.breaking)
            });
            let (contract, breaking_items) = contract_problems(
                env,
                &git,
                &range,
                &config,
                EndNames { from, to },
                (!title_marked).then_some(&marked),
            )?;
            // A rollback or diverged range is said, so an empty check is never silent.
            let problems = crate::facts::range_warnings(&range, from, to)
                .into_iter()
                .chain(unconventional_all(
                    &arz_core::conventional::improper(&objects),
                    Severity::Error,
                ))
                .chain(contract)
                .collect();
            (problems, breaking_items || !marked.is_empty())
        }
        None => (Vec::new(), false),
    };
    let given = args.message.iter().filter_map(|message| {
        match arz_core::conventional::parse(message) {
            _ if !arz_core::conventional::proper(message) => Some(Problem::error(
                Code::UnconventionalCommit,
                format!(
                    "the message {:?} is not a Conventional Commit; write it as type(scope)!: description, for example \"fix(api): handle an empty list\"",
                    subject_of(message)
                ),
            )),
            // A squash merge commits with the message alone, so it must carry the marker the
            // range's commits or contract call for (the ARZ-52 security review).
            Some(parsed) if breaking && !parsed.breaking => Some(Problem::error(
                Code::UnmarkedBreakingChange,
                format!(
                    "the message {:?} is not marked breaking, but the range holds a breaking change; a squash merge commits with this message, so mark it with ! or a BREAKING CHANGE footer",
                    subject_of(message)
                ),
            )),
            _ => None,
        }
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

/// The commits marked breaking: `!` or a `BREAKING CHANGE` footer.
pub(crate) fn marked_breaking(objects: &[CommitObject]) -> BTreeSet<ObjectId> {
    objects
        .iter()
        .filter(|object| {
            arz_core::conventional::parse(&String::from_utf8_lossy(&object.message))
                .is_some_and(|parsed| parsed.breaking)
        })
        .map(|object| object.id.clone())
        .collect()
}

/// `config` with the `openapi` files the configuration at the from-commit names added to each
/// component, and its components the head dropped, so a pull request cannot take a spec out of
/// the check by editing the configuration it is checked with (the ARZ-52 security review). A
/// configuration at the from-commit that is missing or does not parse adds nothing.
///
/// # Errors
///
/// git fails.
fn with_base_specs(
    git: &Git,
    range: &Range,
    config: Config,
    requested: Option<&str>,
) -> Result<Config, Problem> {
    let path = requested
        .unwrap_or(crate::facts::DEFAULT_CONFIG_PATH)
        .to_owned();
    let base = git
        .files_content_at(&range.from, &[path])?
        .into_iter()
        .flatten()
        .next()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .and_then(|text| Config::parse(&text).ok());
    Ok(match base {
        None => config,
        Some(base) => {
            let mut components = config.components.clone();
            for (name, before) in base.components {
                let component = components.entry(name).or_insert_with(|| before.clone());
                let extra: Vec<String> = before
                    .openapi
                    .into_iter()
                    .filter(|path| !component.openapi.contains(path))
                    .collect();
                component.openapi.extend(extra);
            }
            Config {
                components,
                ..config
            }
        }
    })
}

/// The contract checks of a pull request (ARZ-52), for each component that names `openapi`
/// files: each must be at one end at least (`openapi-missing`), a file at the to-end must load,
/// and a breaking change must come from a commit in `marked` (`unmarked-breaking-change`). All
/// are errors, since a pull request can still be fixed. The flag says whether any contract
/// change was breaking.
///
/// # Errors
///
/// git fails, a configured path is not a file, or oasdiff is missing or at another version.
fn contract_problems(
    env: &EnvSnapshot,
    git: &Git,
    range: &Range,
    config: &Config,
    names: EndNames<'_>,
    marked: Option<&BTreeSet<ObjectId>>,
) -> Result<(Vec<Problem>, bool), Problem> {
    config
        .components
        .iter()
        .filter(|(_, component)| !component.openapi.is_empty())
        .try_fold(
            (Vec::new(), false),
            |(found, breaking), (name, component)| {
                let (more, breaks) =
                    component_contract(env, git, range, names, (name, component), marked)?;
                Ok(([found, more].concat(), breaking || breaks))
            },
        )
}

/// The contract checks of [`contract_problems`] for one component, and whether a change of its
/// contract was breaking.
///
/// # Errors
///
/// git fails, or a configured path is not a file.
fn component_contract(
    env: &EnvSnapshot,
    git: &Git,
    range: &Range,
    names: EndNames<'_>,
    (name, component): (&String, &Component),
    marked: Option<&BTreeSet<ObjectId>>,
) -> Result<(Vec<Problem>, bool), Problem> {
    // Only the contract is read: no migrations or hints.
    let component = Component {
        migrations: Vec::new(),
        hints: Vec::new(),
        ..component.clone()
    };
    let located = delta::locate(git, range, names, name, &component)?;
    // A file never committed is an error; one removed earlier is a warning, since the entry
    // stays until the release that removes it is out (the ARZ-52 review).
    let missing = located
        .missing_paths()
        .into_iter()
        .map(|path| {
            let severity = if git.ever_had(&range.to, path)? {
                Severity::Warning
            } else {
                Severity::Error
            };
            Ok(located.missing_problem(name, path, severity))
        })
        .collect::<Result<Vec<_>, Problem>>()?;
    // A missing tool joins the other problems, so the exit code follows SPEC §7.1.
    let gathered = located
        .with_tools(env)
        .map_err(|problem| Failed(vec![problem]))
        .and_then(|contract| delta::gather(&contract, git, range, &component, &BTreeSet::new()));
    Ok(match gathered {
        Ok(kinds) => {
            let items = &kinds.contract.items;
            // No set: a breaking message marks the squash commit, and so every change.
            let unmarked = marked.map_or_else(Vec::new, |marked| {
                arz_core::contract::unmarked(items, marked)
                    .into_iter()
                    .map(|item| arz_core::contract::unmarked_problem(item, Severity::Error))
                    .collect()
            });
            let breaking = items
                .iter()
                .any(|item| item.impact == arz_core::contract::Impact::Breaking);
            ([missing, unmarked].concat(), breaking)
        }
        Err(Failed(failures)) => ([missing, failures].concat(), false),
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
