//! `arz render` and `arz check`: notes from a facts file, and the citation check (SPEC §5,
//! §6.1).

use arz_core::check::check as check_note;
use arz_core::config::{Component, Config};
use arz_core::facts::Facts;
use arz_core::render::render as render_note;
use arz_core::{Code, Problem};
use arz_io::{EnvSnapshot, Git, Workspace};

use crate::Done;
use crate::output::OutputArgs;

/// The flags of `arz render`.
#[derive(Debug, clap::Args)]
pub(crate) struct RenderArgs {
    /// The facts file, relative to the repository root, as `arz facts` prints it.
    #[arg(long, value_name = "PATH")]
    facts: String,
    /// The configuration file, relative to the repository root [default: .arz.toml].
    #[arg(long)]
    config: Option<String>,
    /// How the result is printed, and where it is also written.
    #[command(flatten)]
    pub(crate) output: OutputArgs,
}

/// The flags of `arz check`.
#[derive(Debug, clap::Args)]
pub(crate) struct CheckArgs {
    /// The facts file the notes are written from, relative to the repository root.
    #[arg(long, value_name = "PATH")]
    facts: String,
    /// The notes to check, relative to the repository root.
    #[arg(required = true, value_name = "NOTE")]
    notes: Vec<String>,
    /// How the result is printed, and where it is also written.
    #[command(flatten)]
    pub(crate) output: OutputArgs,
}

/// Writes one note per audience of the facts' component, beside the facts file, as
/// `<audience>.md`.
pub(crate) fn render(args: &RenderArgs, env: &EnvSnapshot) -> Result<Done, Problem> {
    let git = Git::discover(env)?;
    let workspace = Workspace::new(git.root());
    let facts = read_facts(&workspace, &args.facts)?;
    let (config, _) = crate::facts::load_config(&git, &workspace, args.config.as_deref())?;
    let component = component_of(&config, &facts)?;
    let folder = args
        .facts
        .rsplit_once('/')
        .map_or_else(String::new, |(folder, _)| format!("{folder}/"));
    let written = component
        .audiences
        .iter()
        .map(|audience| {
            let path = format!("{folder}{audience}.md");
            workspace.write(&path, render_note(&facts, audience).as_bytes())?;
            Ok(path)
        })
        .collect::<Result<Vec<_>, Problem>>()?;
    Ok(Done {
        written,
        kinds: Some(facts.kinds),
        release: None,
        tag: None,
        instructions: Vec::new(),
        problems: Vec::new(),
    })
}

/// Checks each note against the facts; every rejected line is an error at its file and line.
pub(crate) fn check(args: &CheckArgs, env: &EnvSnapshot) -> Result<Done, Problem> {
    let git = Git::discover(env)?;
    let workspace = Workspace::new(git.root());
    let facts = read_facts(&workspace, &args.facts)?;
    // A note that cannot be read is one more problem; the others are still checked, so every
    // problem appears in the output (SPEC §7.1).
    let problems = args
        .notes
        .iter()
        .flat_map(|note| match read_text(&workspace, note, "note") {
            Ok(text) => check_note(&facts, &text)
                .into_iter()
                .map(|finding| {
                    Problem::error(finding.code, finding.message).at(note, Some(finding.line))
                })
                .collect(),
            Err(problem) => vec![problem.at(note, None)],
        })
        .collect();
    Ok(Done {
        written: Vec::new(),
        kinds: Some(facts.kinds),
        release: None,
        tag: None,
        instructions: Vec::new(),
        problems,
    })
}

/// The component of the configuration the facts are for.
pub(crate) fn component_of<'a>(
    config: &'a Config,
    facts: &Facts,
) -> Result<&'a Component, Problem> {
    config
        .component(Some(&facts.component.name))
        .map(|(_, component)| component)
        .map_err(|invalid| {
            Problem::error(
                Code::ComponentUnknown,
                format!(
                    "the facts are for component {:?}, which the configuration does not have: {}",
                    facts.component.name, invalid.0
                ),
            )
        })
}

fn read_facts(workspace: &Workspace, path: &str) -> Result<Facts, Problem> {
    read_facts_text(workspace, path).map(|(_, facts)| facts)
}

/// The facts file as written, and parsed.
pub(crate) fn read_facts_text(
    workspace: &Workspace,
    path: &str,
) -> Result<(String, Facts), Problem> {
    let text = read_text(workspace, path, "facts file")?;
    let facts = Facts::parse(&text)
        .map_err(|invalid| Problem::error(Code::FactsInvalid, format!("{path}: {}", invalid.0)))?;
    Ok((text, facts))
}

fn read_text(workspace: &Workspace, path: &str, what: &str) -> Result<String, Problem> {
    let bytes = workspace.read(path)?.ok_or_else(|| {
        Problem::error(
            Code::PathAccess,
            format!("the {what} {path} does not exist; give its path from the repository root"),
        )
    })?;
    String::from_utf8(bytes).map_err(|error| {
        let code = if what == "note" {
            Code::PathAccess
        } else {
            Code::FactsInvalid
        };
        Problem::error(code, format!("the {what} {path} is not UTF-8: {error}"))
    })
}
