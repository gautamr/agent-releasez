//! `arz facts`: resolve the range and write the facts file (SPEC §2, §3.1, §4).

use std::collections::BTreeMap;

use arz_core::cliff::DEFAULT_CONFIG;
use arz_core::component::is_relative_path;
use arz_core::config::Config;
use arz_core::facts::{self, ComponentFacts, Facts, FileFacts, Kind, Kinds, RangeFacts};
use arz_core::range::{Range, Shape};
use arz_core::{Code, Problem};
use arz_io::{Cliff, EnvSnapshot, Git, Workspace};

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
}

/// What a successful run did.
#[derive(Debug)]
pub(crate) struct Report {
    /// The facts file written, relative to the repository root.
    pub(crate) written: String,
    /// Warnings about the range.
    pub(crate) warnings: Vec<Problem>,
}

const DEFAULT_CONFIG_PATH: &str = ".arz.toml";

pub(crate) fn run(args: &FactsArgs) -> Result<Report, Problem> {
    let env = EnvSnapshot::capture()?;
    let git = Git::discover(&env)?;
    let workspace = Workspace::new(git.root());
    let (config, config_file) = load_config(&git, &workspace, args.config.as_deref())?;
    let (component_name, component) = config
        .component(args.component.as_deref())
        .map_err(|invalid| Problem::error(Code::ComponentUnknown, invalid.0))?;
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
    // resolved before git-cliff is looked for.
    let range = arz_io::range::resolve(&git, &args.from_ref, &args.to_ref)?;
    let cliff = Cliff::pinned(&env)?;
    let (items, cliff_ran) =
        arz_io::commits::gather(&git, &cliff, &range, &component.path, &cliff_config)?;
    let facts = Facts {
        schema_version: facts::SCHEMA_VERSION,
        component: ComponentFacts {
            name: component_name.to_owned(),
            path: component.path.as_str().to_owned(),
        },
        range: RangeFacts::from_refs(&range, &args.from_ref, &args.to_ref),
        config: config_file,
        cliff: FileFacts {
            path: cliff_path,
            blob: git.hash_blob(&cliff_config)?,
        },
        tools: if cliff_ran {
            facts::tools_with_cliff()
        } else {
            BTreeMap::new()
        },
        kinds: Kinds {
            commits: Kind::produced(items),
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
        warnings: warnings(&range, &args.from_ref, &args.to_ref),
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
