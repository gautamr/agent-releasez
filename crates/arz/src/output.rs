//! How a run's result is printed and written (SPEC §7.2). Only presentation adapts: the files a
//! command writes are the same in every format.

use std::io::Write;

use arz_core::component::is_relative_path;
use arz_core::result::RunResult;
use arz_core::{Code, Problem};
use arz_io::{EnvSnapshot, Workspace};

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
    /// Also write the JSON result to this file, relative to the working directory, whatever
    /// --format is.
    #[arg(long, value_name = "PATH")]
    pub(crate) result: Option<String>,
}

/// Writes the JSON result to `--result`.
///
/// # Errors
///
/// An absolute path or one that leaves the working directory (`config-invalid`), or a file that
/// cannot be written (`path-access`).
pub(crate) fn write_result(
    path: &str,
    env: &EnvSnapshot,
    result: &RunResult,
) -> Result<(), Problem> {
    if !is_relative_path(path) {
        return Err(Problem::error(
            Code::ConfigInvalid,
            format!("--result {path:?} must be relative to the working directory and not leave it"),
        ));
    }
    let json = result.to_json().map_err(|error| {
        Problem::error(
            Code::Internal,
            format!("cannot write the result as JSON: {error}"),
        )
    })?;
    Workspace::new(env.working_dir()).write(path, json.as_bytes())
}

/// Prints the result in `format`. A line that cannot be printed changes nothing about the
/// outcome, which the exit code carries.
pub(crate) fn print(format: Format, result: &RunResult, problems: &[Problem]) {
    let mut stdout = std::io::stdout().lock();
    match format {
        Format::Text => {
            let mut stderr = std::io::stderr().lock();
            for problem in problems {
                let _ignored = writeln!(stderr, "{problem}");
            }
            for path in &result.written {
                let _ignored = writeln!(stdout, "{path}");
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
