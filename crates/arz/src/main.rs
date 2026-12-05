//! The `arz` binary: parses the command line, runs the command and maps the outcome to an exit
//! code. Only this crate decides the exit code.

mod facts;

use std::io::Write;
use std::process::ExitCode;

use arz_core::{Outcome, Problem};
use clap::{Parser, Subcommand};

/// Release deltas from a ref range, for a repository or a path inside a monorepo.
///
/// The commands arrive with the tasks that build them: facts, render, check, schema, prompt,
/// tag and, later, write.
#[derive(Debug, Parser)]
#[command(name = "arz", version, about, long_about = None, arg_required_else_help = true)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Resolve a ref range and write its facts file.
    Facts(facts::FactsArgs),
}

fn main() -> ExitCode {
    match Cli::try_parse() {
        Ok(Cli {
            command: Command::Facts(args),
        }) => finish(facts::run(&args).map(|report| {
            let mut stderr = std::io::stderr().lock();
            for warning in &report.warnings {
                // A message that cannot be printed changes nothing about the outcome.
                let _ignored = writeln!(stderr, "{warning}");
            }
            let _ignored = writeln!(std::io::stdout().lock(), "{}", report.written);
        })),
        // clap prints help and version to standard output and errors to standard error, and
        // chooses the code: 0 for help and version, 2 for a usage error.
        Err(error) => match error.print() {
            Ok(()) => u8::try_from(error.exit_code()).map_or(ExitCode::FAILURE, ExitCode::from),
            Err(_) => ExitCode::FAILURE,
        },
    }
}

/// Prints a failing problem and chooses the exit code of SPEC §7.1.
fn finish(result: Result<(), Problem>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            let _ignored = writeln!(std::io::stderr().lock(), "{problem}");
            ExitCode::from(match problem.code.outcome() {
                Outcome::Usage => 2,
                Outcome::Surroundings => 3,
                Outcome::Internal => 5,
            })
        }
    }
}
