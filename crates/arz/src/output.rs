//! How a run's result is printed and written (SPEC §7.2). Only presentation adapts: the files a
//! command writes are the same in every format.

use std::io::{IsTerminal, Write};

use arz_core::result::RunResult;
use arz_core::{Code, Problem};
use arz_io::EnvSnapshot;

/// How the result is printed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, clap::ValueEnum)]
pub(crate) enum Format {
    /// Written paths on standard output, problems on standard error.
    #[default]
    Text,
    /// One JSON document on standard output.
    Json,
    /// GitHub workflow commands, then a summary line, on standard output.
    Github,
}

/// The presentation flags every command shares.
#[derive(Debug, Clone, Default, clap::Args)]
pub(crate) struct OutputArgs {
    /// How the result is printed.
    #[arg(long, value_enum, default_value_t = Format::Text)]
    pub(crate) format: Format,
    /// Also write the JSON result to this file, whatever --format is; a relative path is taken
    /// from the working directory.
    #[arg(long, value_name = "PATH")]
    pub(crate) result: Option<String>,
}

/// Writes the JSON result to `--result`. The file is the caller's to place, inside or outside
/// the repository; it is not part of the facts.
///
/// # Errors
///
/// The file cannot be written (`path-access`).
pub(crate) fn write_result(
    path: &str,
    env: &EnvSnapshot,
    result: &RunResult,
) -> Result<(), Problem> {
    let json = result.to_json().map_err(|error| {
        Problem::error(
            Code::Internal,
            format!("cannot write the result as JSON: {error}"),
        )
    })?;
    arz_io::write_file(env, path, json.as_bytes())
}

/// A problem as text, its severity in bold red or yellow when `colour` is on.
fn shown(problem: &Problem, colour: bool) -> String {
    let text = problem.to_string();
    let severity = problem.severity.as_str();
    match (colour, text.strip_prefix(severity)) {
        (true, Some(rest)) => {
            let code = match problem.severity {
                arz_core::Severity::Error => "1;31",
                arz_core::Severity::Warning => "1;33",
            };
            format!("\x1b[{code}m{severity}\x1b[0m{rest}")
        }
        _ => text,
    }
}

/// Prints the result in `format`. A line that cannot be printed changes nothing about the
/// outcome, which the exit code carries.
pub(crate) fn print(format: Format, result: &RunResult, problems: &[Problem]) {
    let mut stdout = std::io::stdout().lock();
    match format {
        Format::Text => {
            let mut stderr = std::io::stderr().lock();
            // Colour only on a terminal and never with NO_COLOR (SPEC §7 rule 4).
            let colour = stderr.is_terminal() && arz_io::EnvSnapshot::colour_allowed();
            for problem in problems {
                let _ignored = writeln!(stderr, "{}", shown(problem, colour));
            }
            // A release is the whole output of arz version: its version, alone, and only when the
            // run succeeded (a result file that cannot be written turns it into a failure).
            // A tag is the whole output of arz tag: its name, alone.
            if let Some(tag) = &result.tag {
                let _ignored = writeln!(stdout, "{tag}");
            }
            match &result.version {
                Some(release) if result.exit_code == 0 => {
                    let _ignored = writeln!(stdout, "{}", release.version);
                }
                Some(_) => {}
                None => {
                    for path in &result.written {
                        let _ignored = writeln!(stdout, "{path}");
                    }
                }
            }
        }
        Format::Json => match result.to_json() {
            Ok(json) => {
                let _ignored = stdout.write_all(json.as_bytes());
            }
            Err(error) => {
                let _ignored =
                    writeln!(std::io::stderr().lock(), "cannot print the result: {error}");
            }
        },
        Format::Github => {
            for line in result.github_lines() {
                let _ignored = writeln!(stdout, "{line}");
            }
        }
    }
}
