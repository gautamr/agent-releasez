//! `arz version`: the next release version of a component, from the changes since its latest
//! release tag (SPEC §2.4). It gathers the facts in memory, writes no file and never creates,
//! moves or pushes a tag.

use arz_core::config::Component;
use arz_core::facts::{Availability, ContractItem, Kind, Reason, Source};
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
        // A complete clone with tags, none of them on the main line behind the to-ref.
        Ok(None) => {
            let off_main_line = setup.git.tags_matching(&glob)?;
            // Releases exist, but not where arz looks: never taken for a first release.
            if !off_main_line.is_empty() {
                return Err(releases_off_the_main_line(&glob, to_ref, &off_main_line).into());
            }
            let warning = (!args.first_release).then(|| no_release_tag(&glob, to_ref));
            return unclaimed(&setup, first_release(&setup, prefix, to, warning));
        }
        // A complete clone without tags cannot show whether a release exists; the owner says it
        // never released. A shallow clone is not taken on trust: its releases may lie beyond the
        // boundary, and a shallow CI checkout must never print the initial version again.
        Err(problem) if args.first_release && problem.code == Code::TagsMissing => {
            return unclaimed(&setup, first_release(&setup, prefix, to, None));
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
        contract_changes: match setup.component.version_rule {
            VersionRule::Contract => setup.component.contract_changes.clone(),
            VersionRule::Semver => None,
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
    .ok_or_else(|| nothing_to_release(&setup, &latest, &facts.kinds.contract))?;
    unclaimed(&setup, Found { release, warnings })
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

fn releases_off_the_main_line(glob: &str, to_ref: &str, tags: &[String]) -> Problem {
    let shown: Vec<String> = tags
        .iter()
        .take(3)
        .map(|tag| format!("{:?}", arz_core::untrusted_text(tag.as_bytes())))
        .collect();
    let more = tags.len().saturating_sub(shown.len());
    Problem::error(
        Code::RefNotFound,
        format!(
            "release tags matching {:?} exist ({}{}), but none is on the main line behind {:?} (its first-parent history), so this is not a first release; tag the release on the main line, or pass --to-ref a commit that has one behind it",
            arz_core::untrusted_text(glob.as_bytes()),
            shown.join(", "),
            if more > 0 {
                format!(" and {more} more")
            } else {
                String::new()
            },
            arz_core::untrusted_text(to_ref.as_bytes())
        ),
    )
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

/// `found`, unless its tag already exists (a hotfix tagged off the main line, say): a workflow
/// would then fail to create it, or move it, and tags are never moved.
fn unclaimed(setup: &Setup, found: Found) -> Result<Found, Failed> {
    let tag = &found.release.tag;
    match setup.git.resolve_commit(&format!("refs/tags/{tag}"))? {
        None => Ok(found),
        Some(commit) => Err(Problem::error(
            Code::TagExists,
            format!(
                "the next tag {tag} already exists, at {} (not on the main line behind the to-ref, or arz would have counted from it); tag the release on the main line, or delete nothing and decide the version by hand",
                commit.short12()
            ),
        )
        .into()),
    }
}

fn nothing_to_release(setup: &Setup, latest: &str, contract: &Kind<ContractItem>) -> Problem {
    let latest = arz_core::untrusted_text(latest.as_bytes());
    let what = match setup.component.version_rule {
        VersionRule::Semver => format!("no commit of component {} since {latest}", setup.name),
        VersionRule::Contract
            if contract.availability
                == (Availability::Unavailable {
                    reason: Reason::NoOpenapiFile,
                }) =>
        {
            format!(
                "no configured OpenAPI file is at either end since {latest}, so there is no contract change; check components.{}.openapi",
                setup.name
            )
        }
        VersionRule::Contract => match &setup.component.contract_changes {
            // The changes file counts only when the range changed it (ARZ-45).
            Some(file) => format!(
                "no API contract change of component {} since {latest}: the range did not change {file}, or it lists no change, whatever the commits say; commit the regenerated file if the contract changed",
                setup.name
            ),
            None => format!(
                "no API contract change of component {} since {latest}, whatever the commits say",
                setup.name
            ),
        },
    };
    Problem::error(
        Code::NoRelease,
        format!(
            "nothing to release: {what} (rule {})",
            setup.component.version_rule.as_str()
        ),
    )
}
