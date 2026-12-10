//! `arz facts`: resolve the range and write the facts file (SPEC §2, §3.1, §4).

use std::collections::{BTreeMap, BTreeSet};

use arz_core::cliff::DEFAULT_CONFIG;
use arz_core::component::is_relative_path;
use arz_core::config::{Board, Component, Config};
use arz_core::facts::{
    self, ComponentFacts, DecisionItem, Facts, FileFacts, Kind, Kinds, RangeFacts, Reason, TaskItem,
};
use arz_core::range::{Range, Shape};
use arz_core::{Code, Problem};
use arz_io::board::BoardRead;
use arz_io::{Cliff, EnvSnapshot, Git, Workspace};

use crate::output::OutputArgs;

/// The flags of `arz facts`.
#[derive(Debug, clap::Args)]
pub(crate) struct FactsArgs {
    /// The start of the range (excluded), as any git revision.
    #[arg(long)]
    from_ref: String,
    /// The end of the range (included), as any git revision.
    #[arg(long)]
    to_ref: String,
    /// The component; may be left out when the configuration has one.
    #[arg(long)]
    component: Option<String>,
    /// The configuration file, relative to the repository root [default: .arz.toml].
    #[arg(long)]
    config: Option<String>,
    /// A checkout of the repository that holds a board configured in another repository
    /// (board.repository); a relative path is taken from the working directory.
    #[arg(long, value_name = "DIR")]
    board_checkout: Option<String>,
    /// The commit to read that board at, as any git revision of its checkout [default: HEAD].
    #[arg(long, value_name = "REF")]
    board_ref: Option<String>,
    /// How the result is printed, and where it is also written.
    #[command(flatten)]
    pub(crate) output: OutputArgs,
}

/// What a successful run did.
#[derive(Debug)]
pub(crate) struct Report {
    /// The facts file written, relative to the repository root.
    pub(crate) written: String,
    /// The kinds in the facts, for the result's counts.
    pub(crate) kinds: Kinds,
    /// Warnings about the range.
    pub(crate) warnings: Vec<Problem>,
}

pub(crate) const DEFAULT_CONFIG_PATH: &str = ".arz.toml";

pub(crate) fn run(args: &FactsArgs, env: &EnvSnapshot) -> Result<Report, Problem> {
    let git = Git::discover(env)?;
    let workspace = Workspace::new(git.root());
    let (config, config_file) = load_config(&git, &workspace, args.config.as_deref())?;
    let (component_name, component) = config
        .component(args.component.as_deref())
        .map_err(|invalid| Problem::error(Code::ComponentUnknown, invalid.0))?;
    refuse_unbuilt_kinds(component_name, component)?;
    refuse_unused_board_flags(args, config.board.as_ref())?;
    let (cliff_path, cliff_config) = load_cliff_config(&config, &workspace)?;
    // Usage problems come before problems with the surroundings (SPEC §7.1): the refs are
    // resolved before the pushed ref and git-cliff are looked for.
    let (range, pushed) = arz_io::range::resolve_with_pushed(
        &git,
        &args.from_ref,
        &args.to_ref,
        config.pushed.as_deref(),
    )?;
    // The board before git-cliff: a board path in this repository with no board is a usage
    // problem, which comes before a missing tool (SPEC §7.1).
    let board = config
        .board
        .as_ref()
        .map(|board| read_board(args, env, &git, &range, board))
        .transpose()?;
    let cliff = Cliff::pinned(env)?;
    let pushed_commits = match &pushed {
        Some(commit) => arz_io::range::pushed_commits(&git, &range, commit)?,
        None => BTreeSet::new(),
    };
    let gathered = arz_io::commits::gather(
        &git,
        &cliff,
        &range,
        &component.path,
        &cliff_config,
        &pushed_commits,
        board.as_ref().map(|board| &board.snapshot),
    )?;
    let from_board = match (&board, &config.board) {
        (Some(read), Some(configured)) => board_kinds(&git, &range, read, configured, &gathered)?,
        _ => BoardKinds::not_configured(),
    };
    let facts = Facts {
        schema_version: facts::SCHEMA_VERSION,
        component: ComponentFacts {
            name: component_name.to_owned(),
            path: component.path.as_str().to_owned(),
        },
        range: RangeFacts::from_refs(
            &range,
            &args.from_ref,
            &args.to_ref,
            config.pushed.as_deref().zip(pushed),
        ),
        config: config_file,
        cliff: FileFacts {
            path: cliff_path,
            blob: git.hash_blob(&cliff_config)?,
        },
        board: board.as_ref().map(|board| board.facts.clone()),
        tools: if gathered.cliff_ran {
            facts::tools_with_cliff()
        } else {
            BTreeMap::new()
        },
        kinds: Kinds {
            commits: Kind::produced(gathered.items),
            // Without a board no message is searched (SPEC §4.1).
            tasks: from_board.tasks,
            decisions: from_board.decisions,
            migrations: Kind::unavailable(Reason::NotConfigured),
            contract: Kind::unavailable(Reason::NotConfigured),
            // No hints and no contract or migrations: nothing for consumers to do.
            consumers: Kind::produced(Vec::new()),
        },
    };
    let json = facts.to_json().map_err(|error| {
        Problem::error(
            Code::Internal,
            format!("cannot write the facts as JSON: {error}"),
        )
    })?;
    let written = format!(
        "{}/{component_name}/{}..{}/facts.json",
        config.output,
        range.from.short12(),
        range.to.short12()
    );
    workspace.write(&written, json.as_bytes())?;
    Ok(Report {
        written,
        kinds: facts.kinds,
        warnings: warnings(&range, &args.from_ref, &args.to_ref)
            .into_iter()
            .chain(board.into_iter().flat_map(|board| board.warnings))
            .chain(from_board.warnings)
            .collect(),
    })
}

/// `--board-checkout` and `--board-ref` name where a board in another repository is checked
/// out; with any other configuration they are a usage error rather than silently ignored.
fn refuse_unused_board_flags(args: &FactsArgs, board: Option<&Board>) -> Result<(), Problem> {
    let in_another = board.is_some_and(|board| board.repository.is_some());
    let given = [
        ("--board-checkout", args.board_checkout.is_some()),
        ("--board-ref", args.board_ref.is_some()),
    ];
    match given.iter().find(|(_, set)| *set) {
        Some((flag, _)) if !in_another => Err(Problem::error(
            Code::FlagInvalid,
            format!(
                "{flag} is only for a board in another repository (board.repository in the configuration), and this configuration has none"
            ),
        )),
        _ => Ok(()),
    }
}

/// Reads the configured board: in this repository at the range's to-commit, or in another
/// repository from `--board-checkout` at `--board-ref` (SPEC §4.1).
fn read_board(
    args: &FactsArgs,
    env: &EnvSnapshot,
    git: &Git,
    range: &Range,
    board: &Board,
) -> Result<BoardRead, Problem> {
    let Some(label) = board.repository.as_deref() else {
        return arz_io::board::read(git, &range.to, &board.path, None);
    };
    let checkout = args.board_checkout.as_deref().ok_or_else(|| {
        Problem::error(
            Code::BoardMissing,
            format!(
                "the board is in the {label} repository; pass --board-checkout <dir> with a clone of it (and --board-ref <ref> to read it at a commit other than its HEAD)"
            ),
        )
    })?;
    let board_git = arz_io::board::open_checkout(env, &env.working_dir().join(checkout), label)?;
    let reference = args.board_ref.as_deref().unwrap_or("HEAD");
    let commit = board_git.resolve_commit(reference)?.ok_or_else(|| {
        Problem::error(
            Code::BoardMissing,
            format!(
                "--board-ref {:?} does not resolve in the {label} checkout; fetch it there first",
                arz_core::untrusted_text(reference.as_bytes())
            ),
        )
    })?;
    arz_io::board::read(&board_git, &commit, &board.path, Some(label))
}

/// The kinds a board gives, and the warnings about ids it does not hold.
struct BoardKinds {
    tasks: Kind<TaskItem>,
    decisions: Kind<DecisionItem>,
    warnings: Vec<Problem>,
}

impl BoardKinds {
    /// Without a board no message is searched (SPEC §4.1).
    const fn not_configured() -> Self {
        Self {
            tasks: Kind::unavailable(Reason::NotConfigured),
            decisions: Kind::unavailable(Reason::NotConfigured),
            warnings: Vec::new(),
        }
    }
}

/// The tasks and decisions kinds from the board, and a warning for each id the commits name
/// that the board does not hold (SPEC §4.1). Decisions of a board in this repository are the
/// decision files the range adds; a board in another repository shares no history with the
/// range, so its decisions are those the commit messages name.
fn board_kinds(
    git: &Git,
    range: &Range,
    read: &BoardRead,
    configured: &Board,
    gathered: &arz_io::commits::Gathered,
) -> Result<BoardKinds, Problem> {
    let tasks = read.snapshot.task_items(&gathered.items);
    let missing_tasks = tasks.iter().filter(|task| !task.on_board).map(|task| {
        Problem::warning(
            Code::TaskNotOnBoard,
            format!(
                "{} is named in a commit message but is not on the board; it is listed with on_board false",
                task.id
            ),
        )
    });
    let (decisions, missing_decisions) = if configured.repository.is_some() {
        read.snapshot.decisions_named(&gathered.decisions_named)
    } else {
        let added = arz_io::added::added_files(
            git,
            range,
            &arz_io::board::under(&configured.path, "decisions"),
        )?;
        let base = match range.shape {
            Shape::Linear => Some(&range.from),
            Shape::Diverged => range.merge_base.as_ref(),
            Shape::Rollback => None,
        };
        let at_base = match base {
            Some(base) if !added.is_empty() => {
                arz_io::board::decision_numbers_at(git, base, &configured.path)?
            }
            _ => BTreeSet::new(),
        };
        (read.snapshot.decisions_added(&added, &at_base), Vec::new())
    };
    let missing_decisions = missing_decisions.into_iter().map(|number| {
        Problem::warning(
            Code::DecisionNotOnBoard,
            format!(
                "decision-{number} is named in a commit message but is not on the board; it is left out"
            ),
        )
    });
    Ok(BoardKinds {
        warnings: missing_tasks.chain(missing_decisions).collect(),
        tasks: Kind::produced(tasks),
        decisions: Kind::produced(decisions),
    })
}

/// Refuses configuration for a kind this arz cannot produce yet, so the facts never mark a
/// configured kind as produced with no items, or as unavailable for a reason that is not true.
fn refuse_unbuilt_kinds(component_name: &str, component: &Component) -> Result<(), Problem> {
    let unbuilt = [
        (
            component.openapi.is_some(),
            format!("components.{component_name}.openapi"),
            "ARZ-5",
        ),
        (
            !component.migrations.is_empty(),
            format!("components.{component_name}.migrations"),
            "ARZ-5",
        ),
        (
            !component.hints.is_empty(),
            format!("components.{component_name}.hints"),
            "ARZ-5",
        ),
    ];
    unbuilt
        .into_iter()
        .find(|(set, _, _)| *set)
        .map_or(Ok(()), |(_, key, task)| {
            Err(Problem::error(
                Code::ConfigUnsupported,
                format!(
                    "{key} is configured, but this arz cannot read it yet ({task} adds it); remove it from the configuration for now"
                ),
            ))
        })
}

/// The git-cliff configuration: the configured file, or arz's embedded default.
fn load_cliff_config(
    config: &Config,
    workspace: &Workspace,
) -> Result<(Option<String>, Vec<u8>), Problem> {
    match &config.cliff {
        Some(path) => {
            let bytes = workspace.read(path)?.ok_or_else(|| {
                Problem::error(
                    Code::ConfigInvalid,
                    format!("cliff names {path}, which does not exist"),
                )
            })?;
            Ok((Some(path.clone()), bytes))
        }
        None => Ok((None, DEFAULT_CONFIG.as_bytes().to_vec())),
    }
}

pub(crate) fn load_config(
    git: &Git,
    workspace: &Workspace,
    requested: Option<&str>,
) -> Result<(Config, Option<FileFacts>), Problem> {
    let path = requested.unwrap_or(DEFAULT_CONFIG_PATH);
    if !is_relative_path(path) {
        return Err(Problem::error(
            Code::ConfigInvalid,
            format!("--config {path:?} must be relative to the repository root and not leave it"),
        ));
    }
    match (workspace.read(path)?, requested) {
        (Some(bytes), _) => {
            let text = std::str::from_utf8(&bytes).map_err(|error| {
                Problem::error(Code::ConfigInvalid, format!("{path} is not UTF-8: {error}"))
            })?;
            let config = Config::parse(text).map_err(|invalid| {
                Problem::error(Code::ConfigInvalid, format!("{path}: {}", invalid.0))
            })?;
            let file = FileFacts {
                path: Some(path.to_owned()),
                blob: git.hash_blob(&bytes)?,
            };
            Ok((config, Some(file)))
        }
        (None, Some(_)) => Err(Problem::error(
            Code::ConfigInvalid,
            format!("the configuration {path} does not exist"),
        )),
        (None, None) => Ok((Config::implicit(), None)),
    }
}

fn warnings(range: &Range, from_ref: &str, to_ref: &str) -> Vec<Problem> {
    let (from, to) = (
        arz_core::untrusted_text(from_ref.as_bytes()),
        arz_core::untrusted_text(to_ref.as_bytes()),
    );
    match range.shape {
        Shape::Linear => Vec::new(),
        Shape::Rollback => vec![Problem::warning(
            Code::RollbackRange,
            format!(
                "{to} is an ancestor of {from}: a rollback that drops {} commit(s); the range holds none",
                range.dropped
            ),
        )],
        Shape::Diverged => vec![Problem::warning(
            Code::DivergedRange,
            format!(
                "{from} is not an ancestor of {to}: the range is diverged, with merge base {} and {} commit(s) of {from} not in {to}",
                range
                    .merge_base
                    .as_ref()
                    .map_or_else(|| "none".to_owned(), ToString::to_string),
                range.dropped
            ),
        )],
    }
}
