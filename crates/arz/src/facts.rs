//! `arz facts`: resolve the range and write the facts file (SPEC §2, §3.1, §4).

use std::collections::BTreeSet;

use arz_core::cliff::DEFAULT_CONFIG;
use arz_core::component::is_relative_path;
use arz_core::config::{Board, Component, Config};
use arz_core::facts::{
    self, ComponentFacts, DecisionItem, Facts, FileFacts, Kind, Kinds, RangeFacts, Reason, Source,
    TaskItem,
};
use arz_core::range::{Range, Shape};
use arz_core::{Code, Problem};
use arz_io::board::BoardRead;
use arz_io::{Cliff, EnvSnapshot, Git, Workspace};

use crate::delta::{self, EndNames};
use crate::output::OutputArgs;

/// The flags of `arz facts`.
#[derive(Debug, clap::Args)]
pub(crate) struct FactsArgs {
    /// The start of the range (excluded), as any git revision; with --release or --sprint, it
    /// replaces the previous release or sprint (for the first one).
    #[arg(long, required_unless_present_any = ["release", "sprint", "since_release"])]
    from_ref: Option<String>,
    /// The end of the range (included), as any git revision; with --since-release, HEAD when
    /// left out.
    #[arg(long, required_unless_present_any = ["release", "sprint", "since_release"], conflicts_with_all = ["release", "sprint"])]
    to_ref: Option<String>,
    /// The changes not released yet, at any time: the range runs from the latest release tag
    /// (matching the component's tags glob) on the main line behind the to-ref to the to-ref.
    #[arg(long, conflicts_with_all = ["release", "sprint", "from_ref"])]
    since_release: bool,
    /// A release tag of the component: the range runs from the release before it (the nearest
    /// earlier tag matching the component's tags glob) to it.
    #[arg(long, value_name = "TAG", conflicts_with = "sprint")]
    release: Option<String>,
    /// A sprint number N: the range runs from tag sprint/COMPONENT/N-1 to
    /// sprint/COMPONENT/N.
    #[arg(long, value_name = "N")]
    sprint: Option<u32>,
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

/// Why a run wrote no facts: one problem, or several found together, such as every `OpenAPI`
/// file that failed to load (ARZ-28).
#[derive(Debug)]
pub(crate) struct Failed(pub(crate) Vec<Problem>);

impl From<Problem> for Failed {
    fn from(problem: Problem) -> Self {
        Self(vec![problem])
    }
}

pub(crate) const DEFAULT_CONFIG_PATH: &str = ".arz.toml";

/// The git-cliff configuration a run classifies commits with: its path in the repository, if
/// configured, and its bytes.
pub(crate) type CliffConfig = (Option<String>, Vec<u8>);

/// What every command that gathers facts opens first: the repository, the configuration and the
/// component it chose.
#[derive(Debug)]
pub(crate) struct Setup {
    pub(crate) git: Git,
    workspace: Workspace,
    config: Config,
    config_file: Option<FileFacts>,
    pub(crate) name: String,
    pub(crate) component: Component,
}

impl Setup {
    /// Finds the repository, reads the configuration (`--config`, else `.arz.toml`) and picks
    /// the component (`--component`, else the only one).
    ///
    /// # Errors
    ///
    /// No repository, a configuration that is invalid, or a component that does not exist.
    pub(crate) fn open(
        env: &EnvSnapshot,
        config_path: Option<&str>,
        component: Option<&str>,
    ) -> Result<Self, Problem> {
        let git = Git::discover(env)?;
        let workspace = Workspace::new(git.root());
        let (config, config_file) = load_config(&git, &workspace, config_path)?;
        let (name, component) = config
            .component(component)
            .map_err(|invalid| Problem::error(Code::ComponentUnknown, invalid.0))?;
        let (name, component) = (name.to_owned(), component.clone());
        Ok(Self {
            git,
            workspace,
            config,
            config_file,
            name,
            component,
        })
    }

    /// The same setup for the component with `component`'s settings in place of its own, such as
    /// one with the kinds a command does not read left out.
    pub(crate) fn with_component(self, component: Component) -> Self {
        Self { component, ..self }
    }

    /// The git-cliff configuration: the configured file, or arz's embedded default.
    pub(crate) fn cliff(&self) -> Result<CliffConfig, Problem> {
        load_cliff_config(&self.config, &self.workspace)
    }
}

/// What one gathering of facts is given besides the `Setup`.
#[derive(Debug)]
pub(crate) struct Gather<'a> {
    pub(crate) env: &'a EnvSnapshot,
    pub(crate) cliff: &'a CliffConfig,
    pub(crate) ends: (RangeEnd, RangeEnd),
    /// The flags that say where the board is, or `None` when the facts are not to read it.
    pub(crate) board: Option<&'a FactsArgs>,
}

/// The facts of a range, in memory.
#[derive(Debug)]
pub(crate) struct Collected {
    pub(crate) facts: Facts,
    pub(crate) range: Range,
    /// Warnings about the range and the board.
    pub(crate) warnings: Vec<Problem>,
}

pub(crate) fn run(args: &FactsArgs, env: &EnvSnapshot) -> Result<Report, Failed> {
    let setup = Setup::open(env, args.config.as_deref(), args.component.as_deref())?;
    refuse_unused_board_flags(args, setup.config.board.as_ref())?;
    let cliff = setup.cliff()?;
    let ends = range_ends(args, &setup.git, &setup.name, &setup.component)?;
    let collected = setup.gather(Gather {
        env,
        cliff: &cliff,
        ends,
        board: Some(args),
    })?;
    let json = collected.facts.to_json().map_err(|error| {
        Problem::error(
            Code::Internal,
            format!("cannot write the facts as JSON: {error}"),
        )
    })?;
    let written = format!(
        "{}/{}/{}..{}/facts.json",
        setup.config.output,
        setup.name,
        collected.range.from.short12(),
        collected.range.to.short12()
    );
    setup.workspace.write(&written, json.as_bytes())?;
    Ok(Report {
        written,
        kinds: collected.facts.kinds,
        warnings: collected.warnings,
    })
}

impl Setup {
    /// Gathers the facts of the range between `ends` for the component, in memory: nothing is
    /// written. The board is read only when `board` is given.
    ///
    /// # Errors
    ///
    /// The refs, the board, the tools or the files the facts come from are missing or wrong;
    /// every `OpenAPI` file that fails to load is reported.
    pub(crate) fn gather(&self, request: Gather<'_>) -> Result<Collected, Failed> {
        let Gather {
            env,
            cliff: (cliff_path, cliff_config),
            ends: (from, to),
            board: board_flags,
        } = request;
        let (git, component, config) = (&self.git, &self.component, &self.config);
        // Usage problems come before problems with the surroundings (SPEC §7.1): the refs are
        // resolved before the pushed ref and git-cliff are looked for.
        let (range, pushed) = arz_io::range::resolve_with_pushed(
            git,
            &from.revision,
            &to.revision,
            config.pushed.as_deref(),
        )?;
        // A contract path that is not a file is a usage problem, found with git before the board
        // and the tools are looked for (SPEC §7.1).
        let names = EndNames {
            from: &from.recorded,
            to: &to.recorded,
        };
        let located = delta::locate(git, &range, names, &self.name, component)?;
        // The board before git-cliff: a board path in this repository with no board is a usage
        // problem, which comes before a missing tool (SPEC §7.1).
        let board = board_flags
            .zip(config.board.as_ref())
            .map(|(args, board)| read_board(args, env, git, &range, board))
            .transpose()?;
        let cliff = Cliff::pinned(env)?;
        let contract = located.with_tools(env)?;
        let pushed_commits = match &pushed {
            Some(commit) => arz_io::range::pushed_commits(git, &range, commit)?,
            None => BTreeSet::new(),
        };
        let gathered = arz_io::commits::gather(
            git,
            &cliff,
            &range,
            &component.path,
            cliff_config,
            &pushed_commits,
            board.as_ref().map(|board| &board.snapshot),
        )?;
        let component_commits = gathered.items.iter().map(|item| item.id.clone()).collect();
        let path_kinds = delta::gather(&contract, git, &range, component, &component_commits)?;
        let from_board = match (&board, &config.board) {
            (Some(read), Some(configured)) => {
                board_kinds(git, &range, read, configured, &gathered)?
            }
            _ => BoardKinds::not_configured(),
        };
        let facts = Facts {
            schema_version: facts::SCHEMA_VERSION,
            component: ComponentFacts {
                name: self.name.clone(),
                path: component.path.as_str().to_owned(),
            },
            range: RangeFacts::from_refs(
                &range,
                (&from.recorded, from.source),
                (&to.recorded, to.source),
                config.pushed.as_deref().zip(pushed),
            ),
            config: self.config_file.clone(),
            cliff: FileFacts {
                path: cliff_path.clone(),
                blob: git.hash_blob(cliff_config)?,
            },
            board: board.as_ref().map(|board| board.facts.clone()),
            tools: facts::tools(gathered.cliff_ran, path_kinds.oasdiff_ran),
            kinds: Kinds {
                commits: Kind::produced(gathered.items),
                // Without a board no message is searched (SPEC §4.1).
                tasks: from_board.tasks,
                decisions: from_board.decisions,
                migrations: path_kinds.migrations,
                contract: path_kinds.contract,
                consumers: path_kinds.consumers,
            },
        };
        let warnings = warnings(&range, &from.recorded, &to.recorded)
            .into_iter()
            .chain(board.into_iter().flat_map(|board| board.warnings))
            .chain(from_board.warnings)
            .collect();
        Ok(Collected {
            facts,
            range,
            warnings,
        })
    }
}

/// One end of the range: the revision git resolves, the name the facts record and how it was
/// found (SPEC §4.2 `source`).
#[derive(Debug)]
pub(crate) struct RangeEnd {
    pub(crate) revision: String,
    pub(crate) recorded: String,
    pub(crate) source: Source,
}

impl RangeEnd {
    pub(crate) fn flag(value: &str) -> Self {
        Self {
            revision: value.to_owned(),
            recorded: value.to_owned(),
            source: Source::Ref,
        }
    }

    pub(crate) fn tag(name: &str, source: Source) -> Self {
        Self {
            revision: format!("refs/tags/{name}"),
            recorded: name.to_owned(),
            source,
        }
    }
}

/// The two ends from `--from-ref` and `--to-ref`, `--release`, `--sprint` or `--since-release`
/// (SPEC §2.3). An explicit `--from-ref` replaces the previous release or sprint, for the first
/// one.
fn range_ends(
    args: &FactsArgs,
    git: &Git,
    component_name: &str,
    component: &Component,
) -> Result<(RangeEnd, RangeEnd), Problem> {
    let given_from = args.from_ref.as_deref().map(RangeEnd::flag);
    let release_glob = |flag: &str| {
        component.tags.as_deref().ok_or_else(|| {
            Problem::error(
                Code::FlagInvalid,
                format!(
                    "{flag} needs the component's release tags: set components.{component_name}.tags to their glob, such as \"{component_name}-v*\""
                ),
            )
        })
    };
    if args.since_release {
        return since_release(args, git, release_glob("--since-release")?);
    }
    if let Some(tag) = args.release.as_deref() {
        let glob = release_glob("--release")?;
        // A usage problem, found before git is asked anything (SPEC §7.1).
        if !arz_core::tag_glob::matches(glob, tag) {
            return Err(Problem::error(
                Code::FlagInvalid,
                format!(
                    "{:?} does not match the release tags of component {component_name} ({glob:?})",
                    arz_core::untrusted_text(tag.as_bytes())
                ),
            ));
        }
        let to = RangeEnd::tag(tag, Source::Release);
        // A tag that does not resolve is reported when the range is resolved, like any ref.
        if git.resolve_commit(&to.revision)?.is_none() {
            return Ok((
                given_from.unwrap_or_else(|| RangeEnd::tag(tag, Source::Release)),
                to,
            ));
        }
        let from = match given_from {
            Some(from) => from,
            None => arz_io::range::previous_release(git, tag, glob)?
                .map(|previous| RangeEnd::tag(&previous, Source::Release))
                .ok_or_else(|| {
                    Problem::error(
                        Code::RefNotFound,
                        format!(
                            "{:?} is the first release matching {glob:?} in this clone; if earlier releases exist, fetch them with `git fetch --tags`, otherwise pass --from-ref with the commit its range starts after",
                            arz_core::untrusted_text(tag.as_bytes())
                        ),
                    )
                })?,
        };
        return Ok((from, to));
    }
    if let Some(sprint) = args.sprint {
        let tag = |n: u32| format!("sprint/{component_name}/{n}");
        let to = RangeEnd::tag(&tag(sprint), Source::Sprint);
        let from = match (given_from, sprint.checked_sub(1)) {
            (Some(from), _) => from,
            (None, Some(previous)) => {
                let from = RangeEnd::tag(&tag(previous), Source::Sprint);
                // In a complete clone with tags, name the tag to create; otherwise the range
                // resolution reports the shallow clone or the missing tags.
                let fixable = git.resolve_commit(&from.revision)?.is_none()
                    && git.resolve_commit(&to.revision)?.is_some()
                    && git.shallow_commits()?.is_empty();
                if fixable {
                    return Err(Problem::error(
                        Code::RefNotFound,
                        format!(
                            "sprint {sprint} starts after tag {}, which is not in this clone; fetch it with `git fetch --tags` if it exists, otherwise tag the commit of the previous sprint's last release (`git tag -a {} -m {} <commit>`) or pass --from-ref",
                            from.recorded, from.recorded, from.recorded
                        ),
                    ));
                }
                from
            }
            (None, None) => {
                return Err(Problem::error(
                    Code::FlagInvalid,
                    "sprint 0 has no sprint before it; pass --from-ref with the commit it starts after",
                ));
            }
        };
        return Ok((from, to));
    }
    match (given_from, args.to_ref.as_deref()) {
        (Some(from), Some(to)) => Ok((from, RangeEnd::flag(to))),
        // clap requires both when none of --release, --sprint and --since-release is given.
        _ => Err(Problem::error(
            Code::FlagInvalid,
            "give --from-ref and --to-ref, --release <tag>, --sprint <n> or --since-release",
        )),
    }
}

/// The ends of `--since-release`: the latest release in the to-ref's history (default `HEAD`)
/// to the to-ref.
fn since_release(args: &FactsArgs, git: &Git, glob: &str) -> Result<(RangeEnd, RangeEnd), Problem> {
    let to = RangeEnd::flag(args.to_ref.as_deref().unwrap_or("HEAD"));
    // A to-ref that does not resolve is reported when the range is resolved, like any ref.
    let Some(to_commit) = git.resolve_commit(&to.revision)? else {
        return Ok((RangeEnd::flag(&to.recorded), to));
    };
    let to = RangeEnd {
        revision: to_commit.to_string(),
        ..to
    };
    // The latest release is looked up from the resolved commit, so both ends describe one
    // commit even if the ref moves while arz runs.
    let from = arz_io::range::latest_release(git, &to_commit, glob)?
        .map(|latest| RangeEnd::tag(&latest, Source::Release))
        .ok_or_else(|| {
            Problem::error(
                Code::RefNotFound,
                format!(
                    "no release matching {glob:?} is in the history of {:?} in this clone; fetch tags with `git fetch --tags` if there are any, otherwise use --from-ref and --to-ref",
                    arz_core::untrusted_text(to.recorded.as_bytes())
                ),
            )
        })?;
    Ok((from, to))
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

/// The git-cliff configuration: the configured file, or arz's embedded default.
fn load_cliff_config(config: &Config, workspace: &Workspace) -> Result<CliffConfig, Problem> {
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
