//! `arz version`: the next release version of a component, from the changes since its latest
//! release tag (SPEC §2.4). It gathers the facts in memory, writes no file and never creates,
//! moves or pushes a tag.

use arz_core::config::Component;
use arz_core::facts::Source;
use arz_core::version::{Previous, Release, Version, VersionRule, tag_prefix};
use arz_core::{Code, ObjectId, Problem};
use arz_io::EnvSnapshot;

use crate::facts::{Collected, Failed, Gather, RangeEnd, Setup};
use crate::output::OutputArgs;

/// The flags of `arz version`.
#[derive(Debug, clap::Args)]
pub(crate) struct VersionArgs {
    /// The end of the range (included), as any git revision [default: HEAD]: the changes since
    /// the component's latest release tag on the main line behind it.
    #[arg(long)]
    to_ref: Option<String>,
    /// The component; may be left out when the configuration has one.
    #[arg(long)]
    component: Option<String>,
    /// The configuration file, relative to the repository root [default: .arz.toml].
    #[arg(long)]
    config: Option<String>,
    /// The repository has never released: print the initial version in a clone with no tags at
    /// all. A shallow clone must still fetch its history first.
    #[arg(long)]
    first_release: bool,
    /// How the result is printed, and where it is also written.
    #[command(flatten)]
    pub(crate) output: OutputArgs,
}

/// What a successful run found: the release and the warnings about how it was found.
#[derive(Debug)]
pub(crate) struct Found {
    pub(crate) release: Release,
    pub(crate) warnings: Vec<Problem>,
}

pub(crate) fn run(args: &VersionArgs, env: &EnvSnapshot) -> Result<Found, Failed> {
    let setup = Setup::open(env, args.config.as_deref(), args.component.as_deref())?;
    let glob = setup.component.tags.clone().ok_or_else(|| {
        Problem::error(
            Code::FlagInvalid,
            format!(
                "arz version needs the component's release tags: set components.{0}.tags to their glob, such as \"{0}-v*\"",
                setup.name
            ),
        )
    })?;
    let prefix = tag_prefix(&glob).map_err(|invalid| {
        Problem::error(
            Code::ConfigInvalid,
            format!("components.{}.tags: {}", setup.name, invalid.0),
        )
    })?;
    let cliff = setup.cliff()?;
    let to_ref = args.to_ref.as_deref().unwrap_or("HEAD");
    let to = arz_io::range::resolve_end(&setup.git, to_ref)?;
    let latest = match arz_io::range::latest_release(&setup.git, &to, &glob) {
        Ok(Some(tag)) => tag,
        // A complete clone with tags, none of them a release of this component.
        Ok(None) => {
            let warning = (!args.first_release).then(|| no_release_tag(&glob, to_ref));
            return Ok(first_release(&setup, prefix, to, warning));
        }
        // A complete clone without tags cannot show whether a release exists; the owner says it
        // never released. A shallow clone is not taken on trust: its releases may lie beyond the
        // boundary, and a shallow CI checkout must never print the initial version again.
        Err(problem) if args.first_release && problem.code == Code::TagsMissing => {
            return Ok(first_release(&setup, prefix, to, None));
        }
        Err(problem) => return Err(problem.into()),
    };
    // A latest release that is not a plain version is a usage problem, found before any tool.
    Version::of_tag(prefix, &latest)
        .map_err(|invalid| Problem::error(Code::ConfigInvalid, invalid.0))?;
    let commit = setup
        .git
        .resolve_commit(&format!("refs/tags/{latest}"))?
        .ok_or_else(|| {
            Problem::error(
                Code::Internal,
                format!(
                    "the release tag {:?} was found and does not resolve; this is a bug in arz, please report it",
                    arz_core::untrusted_text(latest.as_bytes())
                ),
            )
        })?;
    let component = Component {
        // Only what the rule reads is gathered: no migrations or hints, and no contract unless
        // the contract rule decides.
        migrations: Vec::new(),
        hints: Vec::new(),
        openapi: match setup.component.version_rule {
            VersionRule::Contract => setup.component.openapi.clone(),
            VersionRule::Semver => Vec::new(),
        },
        ..setup.component.clone()
    };
    let setup = setup.with_component(component);
    let Collected {
        facts,
        range,
        warnings,
    } = setup.gather(Gather {
        env,
        cliff: &cliff,
        ends: (
            RangeEnd::tag(&latest, Source::Release),
            RangeEnd {
                revision: to.to_string(),
                recorded: to_ref.to_owned(),
                source: Source::Ref,
            },
        ),
        board: None,
    })?;
    let previous = Previous {
        tag: latest.clone(),
        commit,
    };
    let release = Release::next(
        prefix,
        setup.component.version_rule,
        previous,
        &range.to,
        &facts.kinds,
    )
    .map_err(|invalid| Problem::error(Code::ConfigInvalid, invalid.0))?
    .ok_or_else(|| nothing_to_release(&setup, &latest))?;
    Ok(Found { release, warnings })
}

/// The first release: the component's initial version, with the warning when the clone is
/// complete, has tags, and shows none for this component.
fn first_release(setup: &Setup, prefix: &str, to: ObjectId, warning: Option<Problem>) -> Found {
    Found {
        release: Release::first(
            prefix,
            setup.component.version_rule,
            setup.component.initial_version,
            to,
        ),
        warnings: warning.into_iter().collect(),
    }
}

fn no_release_tag(glob: &str, to_ref: &str) -> Problem {
    Problem::warning(
        Code::FirstRelease,
        format!(
            "no release matching {:?} is in the history of {:?}, so this is taken for the first release and the initial version is printed; if releases exist, fetch their tags with `git fetch --tags`",
            arz_core::untrusted_text(glob.as_bytes()),
            arz_core::untrusted_text(to_ref.as_bytes())
        ),
    )
}

fn nothing_to_release(setup: &Setup, latest: &str) -> Problem {
    let latest = arz_core::untrusted_text(latest.as_bytes());
    let what = match setup.component.version_rule {
        VersionRule::Semver => format!("no commit of component {} since {latest}", setup.name),
        VersionRule::Contract => format!(
            "no API contract change of component {} since {latest}, whatever the commits say",
            setup.name
        ),
    };
    Problem::error(
        Code::NoRelease,
        format!(
            "nothing to release: {what} (rule {})",
            setup.component.version_rule.as_str()
        ),
    )
}
