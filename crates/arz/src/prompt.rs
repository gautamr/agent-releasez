//! `arz prompt`: prints the writer prompt every writing mode follows (SPEC §5, §6.3).

use arz_core::prompt::writer_prompt_with;
use arz_core::{Code, Problem};
use arz_io::{EnvSnapshot, Git, Workspace};

/// The flags of `arz prompt`.
#[derive(Debug, clap::Args)]
pub(crate) struct PromptArgs {
    /// The audience the note is for; one of the configuration's `audiences`.
    #[arg(long)]
    audience: String,
    /// The configuration file, relative to the repository root [default: .arz.toml].
    #[arg(long)]
    config: Option<String>,
}

/// The prompt for a configured audience, with the writer instructions the configuration adds for
/// it, if any, after the rules (ARZ-46).
///
/// # Errors
///
/// The configuration cannot be read, or does not list the audience (`audience-unknown`).
pub(crate) fn run(args: &PromptArgs, env: &EnvSnapshot) -> Result<String, Problem> {
    let git = Git::discover(env)?;
    let workspace = Workspace::new(git.root());
    let (config, _) = crate::facts::load_config(&git, &workspace, args.config.as_deref())?;
    if config.audiences.contains(&args.audience) {
        Ok(writer_prompt_with(
            &args.audience,
            config.instructions.get(&args.audience).map(String::as_str),
        ))
    } else {
        Err(Problem::error(
            Code::AudienceUnknown,
            format!(
                "--audience {:?} is not configured; the configuration lists: {}. Add it to \
                 `audiences` in the configuration, or pass one of those",
                args.audience,
                config.audiences.join(", ")
            ),
        ))
    }
}
