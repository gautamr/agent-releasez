//! The `arz` binary: parses the command line, runs the command and maps the outcome to an exit
//! code. Only this crate decides the exit code.

use std::process::ExitCode;

use clap::Parser;

/// Release deltas from a ref range, for a repository or a path inside a monorepo.
///
/// The commands arrive with the tasks that build them: facts, render, check, schema, prompt,
/// tag and, later, write.
#[derive(Debug, Parser)]
#[command(name = "arz", version, about, long_about = None, arg_required_else_help = true)]
struct Cli {}

fn main() -> ExitCode {
    match Cli::try_parse() {
        Ok(Cli {}) => ExitCode::SUCCESS,
        // clap prints help and version to standard output and errors to standard error, and
        // chooses the code: 0 for help and version, 2 for a usage error.
        Err(error) => match error.print() {
            Ok(()) => u8::try_from(error.exit_code()).map_or(ExitCode::FAILURE, ExitCode::from),
            Err(_) => ExitCode::FAILURE,
        },
    }
}
