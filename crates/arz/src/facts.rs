//! `arz facts`: resolve the range and write the facts file (SPEC §2, §3.1, §4).

use std::collections::{BTreeMap, BTreeSet};

use arz_core::cliff::DEFAULT_CONFIG;
use arz_core::component::is_relative_path;
use arz_core::config::{Component, Config};
use arz_core::facts::{self, ComponentFacts, Facts, FileFacts, Kind, Kinds, RangeFacts, Reason};
use arz_core::range::{Range, Shape};
use arz_core::{Code, Problem};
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

const DEFAULT_CONFIG_PATH: &str = ".arz.toml";

pub(crate) fn run(args: &FactsArgs, env: &EnvSnapshot) -> Result<Report, Problem> {
    let git = Git::discover(env)?;
    let workspace = Workspace::new(git.root());
    let (config, config_file) = load_config(&git, &workspace, args.config.as_deref())?;
    let (component_name, component) = config
        .component(args.component.as_deref())
        .map_err(|invalid| Problem::error(Code::ComponentUnknown, invalid.0))?;
    refuse_unbuilt_kinds(&config, component_name, component)?;
    let (cliff_path, cliff_config) = match &config.cliff {
        Some(path) => {
            let bytes = workspace.read(path)?.ok_or_else(|| {
                Problem::error(
                    Code::ConfigInvalid,
                    format!("cliff names {path}, which does not exist"),
                )
            })?;
            (Some(path.clone()), bytes)
        }
        None => (None, DEFAULT_CONFIG.as_bytes().to_vec()),
    };
    // Usage problems come before problems with the surroundings (SPEC §7.1): the refs are
    // resolved before the pushed ref and git-cliff are looked for.
    let (range, pushed) = arz_io::range::resolve_with_pushed(
        &git,
        &args.from_ref,
        &args.to_ref,
        config.pushed.as_deref(),
    )?;
    let cliff = Cliff::pinned(env)?;
    let pushed_commits = match &pushed {
        Some(commit) => arz_io::range::pushed_commits(&git, &range, commit)?,
        None => BTreeSet::new(),
    };
    let (items, cliff_ran) = arz_io::commits::gather(
        &git,
        &cliff,
        &range,
        &component.path,
        &cliff_config,
        &pushed_commits,
    )?;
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
        board: None,
        tools: if cliff_ran {
            facts::tools_with_cliff()
        } else {
            BTreeMap::new()
        },
        kinds: Kinds {
            commits: Kind::produced(items),
            // Without a board no message is searched (SPEC §4.1); a configured board is
            // refused above until ARZ-4 reads it.
            tasks: Kind::unavailable(Reason::NotConfigured),
            decisions: Kind::unavailable(Reason::NotConfigured),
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
        warnings: warnings(&range, &args.from_ref, &args.to_ref),
    })
}

/// Refuses configuration for a kind this arz cannot produce yet, so the facts never mark a
/// configured kind as produced with no items, or as unavailable for a reason that is not true.
fn refuse_unbuilt_kinds(
    config: &Config,
    component_name: &str,
    component: &Component,
) -> Result<(), Problem> {
    let unbuilt = [
        (config.board.is_some(), "board".to_owned(), "ARZ-4"),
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

fn load_config(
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
