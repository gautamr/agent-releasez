//! `arz tag`: creates a deploy tag once the deploy is confirmed (SPEC §3.3, §6 rule 5). It never
//! moves or deletes a tag, and pushes only with `--push`.

use arz_core::config::Anchor;
use arz_core::deploy::{self, Confirmation, NotConfirmed, Stamp};
use arz_core::{Code, Problem};
use arz_io::EnvSnapshot;

use crate::facts::Setup;
use crate::output::OutputArgs;

/// The flags of `arz tag`.
#[derive(Debug, clap::Args)]
pub(crate) struct TagArgs {
    /// The component that was deployed; may be left out when the configuration has one.
    #[arg(long)]
    component: Option<String>,
    /// The environment it was deployed to, as configured under the component's environments.
    #[arg(long)]
    environment: String,
    /// The commit that was deployed, as any git revision (in a workflow, the commit it built).
    #[arg(long, value_name = "REF")]
    commit: String,
    /// Who or what confirmed the deploy, in one line: in a deploy workflow, the run's URL. Without
    /// it no tag is created.
    #[arg(long, value_name = "TEXT")]
    confirmed_by: Option<String>,
    /// The store or beta build number of an upload, for an environment anchored on builds.
    #[arg(long, value_name = "NUMBER")]
    build: Option<String>,
    /// Also push the tag, and only it, to the remote; never forced.
    #[arg(long)]
    push: bool,
    /// The remote --push pushes to.
    #[arg(long, default_value = "origin", requires = "push")]
    remote: String,
    /// The configuration file, relative to the repository root [default: .arz.toml].
    #[arg(long)]
    config: Option<String>,
    /// The time of the confirmation instead of the clock, as YYYYMMDDTHHMMSSZ; only in debug
    /// builds, so command tests can name their tags.
    #[cfg(debug_assertions)]
    #[arg(long, hide = true)]
    debug_at: Option<String>,
    /// How the result is printed, and where it is also written.
    #[command(flatten)]
    pub(crate) output: OutputArgs,
}

/// Creates the tag and, with `--push`, pushes it; returns its name.
///
/// # Errors
///
/// A usage problem (an environment, build number, confirmation or commit that is not valid), a
/// refusal (no confirmation, or a tag that exists), or git failing to tag or push.
pub(crate) fn run(args: &TagArgs, env: &EnvSnapshot) -> Result<String, Problem> {
    let setup = Setup::open(env, args.config.as_deref(), args.component.as_deref())?;
    let environment = &args.environment;
    let anchor = setup
        .component
        .environments
        .get(environment)
        .map(|configured| &configured.anchor)
        .ok_or_else(|| unknown_environment(&setup, environment))?;
    let build = match (anchor, args.build.as_deref()) {
        (Anchor::DeployTag, None) => None,
        (Anchor::Build, Some(text)) => Some(crate::facts::parse_build(text)?),
        (Anchor::Build, None) => {
            return Err(flag_invalid(format!(
                "environment {environment} is anchored on builds: pass --build with the build number that was uploaded"
            )));
        }
        (Anchor::DeployTag, Some(_)) => {
            return Err(flag_invalid(format!(
                "--build is for an environment anchored on builds, and {environment} is anchored on deploy tags"
            )));
        }
        (Anchor::Endpoint { .. }, _) => {
            return Err(flag_invalid(format!(
                "environment {environment} is anchored on an endpoint, which shows what runs and confirms no deploy, so it is never tagged"
            )));
        }
    };
    let confirmation = match Confirmation::parse(args.confirmed_by.as_deref()) {
        Ok(confirmation) => Ok(confirmation),
        Err(NotConfirmed::Invalid(why)) => {
            return Err(flag_invalid(format!("--confirmed-by: {why}")));
        }
        Err(NotConfirmed::Missing) => Err(()),
    };
    let commit = setup.git.resolve_commit(&args.commit)?.ok_or_else(|| {
        Problem::error(
            Code::RefNotFound,
            format!(
                "--commit {:?} does not resolve to a commit in this clone",
                arz_core::untrusted_text(args.commit.as_bytes())
            ),
        )
    })?;
    let confirmation = confirmation.map_err(|()| {
        Problem::error(
            Code::DeployUnconfirmed,
            "the deploy is not confirmed, so no tag is created: pass --confirmed-by with who or what confirmed it (in a deploy workflow, the run's URL), from a step that runs only after the deploy succeeded",
        )
    })?;
    let stamp = stamp(args)?;
    let name = deploy::tag_name(&setup.name, environment, &stamp);
    if setup.git.tag_exists(&name)? {
        return Err(Problem::error(
            Code::TagExists,
            format!(
                "the tag {name} already exists; deploy tags are never moved, so tag again a second later"
            ),
        ));
    }
    let message = deploy::message(&setup.name, environment, &confirmation, build.as_ref());
    setup.git.create_tag(&name, &commit, &message)?;
    if args.push {
        setup.git.push_tag(&args.remote, &name)?;
    }
    Ok(name)
}

fn flag_invalid(message: String) -> Problem {
    Problem::error(Code::FlagInvalid, message)
}

/// A usage problem naming the environments the component has.
pub(crate) fn unknown_environment(setup: &Setup, environment: &str) -> Problem {
    let configured: Vec<&str> = setup
        .component
        .environments
        .keys()
        .map(String::as_str)
        .collect();
    let listed = if configured.is_empty() {
        "none".to_owned()
    } else {
        configured.join(", ")
    };
    flag_invalid(format!(
        "component {} has no environment {:?}; its environments are: {listed} (components.{}.environments in the configuration)",
        setup.name,
        arz_core::untrusted_text(environment.as_bytes()),
        setup.name
    ))
}

/// The time of the confirmation: the clock, or in a debug build `--debug-at`.
fn stamp(args: &TagArgs) -> Result<Stamp, Problem> {
    #[cfg(debug_assertions)]
    if let Some(at) = args.debug_at.as_deref() {
        return Stamp::parse(at)
            .ok_or_else(|| flag_invalid(format!("--debug-at {at:?} is not YYYYMMDDTHHMMSSZ")));
    }
    #[cfg(not(debug_assertions))]
    let _unused = args;
    let seconds = arz_io::clock::now_seconds()?;
    Stamp::at(seconds).ok_or_else(|| {
        Problem::error(
            Code::Internal,
            format!("the clock reads {seconds}, outside years 0 to 9999"),
        )
    })
}
