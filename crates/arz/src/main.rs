//! The `arz` binary: parses the command line, runs the command and maps the outcome to an exit
//! code. Only this crate decides the exit code.

mod commits;
mod delta;
mod facts;
mod notes;
mod output;
mod prompt;
mod tag;
mod version;
mod write;

use std::io::Write;
use std::panic::{self, AssertUnwindSafe};
use std::process::ExitCode;

use arz_core::facts::{Facts, Kinds};
use arz_core::result::{RunOutcome, RunResult};
use arz_core::version::Release;
use arz_core::{Code, Problem};
use arz_io::EnvSnapshot;
use clap::{Parser, Subcommand};

use crate::output::OutputArgs;

/// Release notes you can trust, from a git range, for a repository or a path inside a monorepo.
///
/// `arz facts` gathers the facts of a range, `arz render` writes a note per audience from them,
/// `arz check` rejects any line of a note that does not cite them, `arz prompt` prints the rules
/// a writer follows, `arz write` has a model write the notes and keeps only those that pass the
/// check, `arz version` prints the next version of a component, and `arz tag` writes a confirmed
/// deploy tag. See docs/usage.md.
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
    /// Print the JSON Schema (draft 2020-12) of the facts file arz writes.
    Schema,
    /// Write a plain note per audience of the component from a facts file, with no model.
    Render(notes::RenderArgs),
    /// Reject a note with a line that cites nothing in the facts, or a deployed claim the facts
    /// do not back; exits 1 when it rejects.
    Check(notes::CheckArgs),
    /// Reject a commit of a range, or a message such as a pull request title, that is not a
    /// Conventional Commit; exits 1 when it rejects. It needs no configuration and writes nothing.
    CheckCommits(commits::CheckCommitsArgs),
    /// Print the writer prompt for an audience: the rules every writer of a note follows, person
    /// or model, so that the note passes arz check.
    Prompt(prompt::PromptArgs),
    /// Print the next release version of a component, counted from its latest release tag; exits
    /// 1 and prints nothing when there is nothing to release. It never creates a tag.
    Version(version::VersionArgs),
    /// Create the deploy tag of a component and environment on the deployed commit, once the
    /// deploy is confirmed; exits 4 without a confirmation or when the tag exists. It never moves
    /// or deletes a tag, and pushes only with --push.
    Tag(tag::TagArgs),
    /// Draft a note per audience with a model from a facts file, and save each one only when it
    /// passes arz check; exits 1 when a draft fails twice and 3 without `ANTHROPIC_API_KEY`.
    Write(write::WriteArgs),
    /// Panics on purpose, so a command test can prove that a bug exits 5 with a result. Built
    /// only into debug builds; a release binary has no such command.
    #[cfg(debug_assertions)]
    #[command(name = "debug-panic", hide = true)]
    DebugPanic(OutputArgs),
}

/// What a command produced: the files it wrote, the kinds of the facts it made or read, the
/// release it found and the problems it found without failing to run (warnings, and the lines a
/// check rejects).
pub(crate) struct Done {
    pub(crate) written: Vec<String>,
    pub(crate) kinds: Option<Kinds>,
    pub(crate) release: Option<Release>,
    pub(crate) tag: Option<String>,
    pub(crate) problems: Vec<Problem>,
    /// The configured writer instructions `arz write` used (ARZ-46).
    pub(crate) instructions: Vec<arz_core::result::UsedInstructions>,
}

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        // clap prints help and version to standard output and errors to standard error, and
        // chooses the code: 0 for help and version, 2 for a usage error.
        Err(error) => {
            return match error.print() {
                Ok(()) => u8::try_from(error.exit_code()).map_or(ExitCode::FAILURE, ExitCode::from),
                Err(_) => ExitCode::FAILURE,
            };
        }
    };
    // Every command runs under the guard, so a panic anywhere exits 5 (SPEC §7.1). `run` also
    // guards its command's body, so that a panic there still produces a result.
    guarded(|| Ok(dispatch(cli))).unwrap_or_else(|problem| {
        let _ignored = writeln!(std::io::stderr().lock(), "{problem}");
        ExitCode::from(exit_code(RunOutcome::Internal))
    })
}

fn dispatch(cli: Cli) -> ExitCode {
    match cli.command {
        Command::Facts(args) => run("facts", &args.output.clone(), |env| {
            Ok(match facts::run(&args, env) {
                Ok(report) => Done {
                    written: vec![report.written],
                    kinds: Some(report.kinds),
                    release: None,
                    tag: None,
                    instructions: Vec::new(),
                    problems: report.warnings,
                },
                // No facts are written; every problem found is reported.
                Err(facts::Failed(problems)) => Done {
                    written: Vec::new(),
                    kinds: None,
                    release: None,
                    tag: None,
                    instructions: Vec::new(),
                    problems,
                },
            })
        }),
        Command::Version(args) => run("version", &args.output.clone(), |env| {
            Ok(match version::run(&args, env) {
                Ok(found) => Done {
                    written: Vec::new(),
                    kinds: None,
                    release: Some(found.release),
                    tag: None,
                    instructions: Vec::new(),
                    problems: found.warnings,
                },
                Err(facts::Failed(problems)) => Done {
                    written: Vec::new(),
                    kinds: None,
                    release: None,
                    tag: None,
                    instructions: Vec::new(),
                    problems,
                },
            })
        }),
        Command::Schema => schema(),
        Command::Tag(args) => run("tag", &args.output.clone(), |env| {
            tag::run(&args, env).map(|tagged| Done {
                written: Vec::new(),
                kinds: None,
                release: None,
                tag: Some(tagged.name),
                instructions: Vec::new(),
                problems: tagged.problems,
            })
        }),
        Command::Prompt(args) => print_prompt(&args),
        Command::Write(args) => run("write", &args.output.clone(), |env| write::run(&args, env)),
        Command::Render(args) => run("render", &args.output.clone(), |env| {
            notes::render(&args, env)
        }),
        Command::Check(args) => run("check", &args.output.clone(), |env| {
            notes::check(&args, env)
        }),
        Command::CheckCommits(args) => run("check-commits", &args.output.clone(), |env| {
            commits::run(&args, env)
        }),
        #[cfg(debug_assertions)]
        Command::DebugPanic(output) => run("debug-panic", &output, |_| {
            panic!("a deliberate panic from debug-panic")
        }),
    }
}

/// Runs a command with a panic caught as an internal failure, then prints and writes its result
/// and chooses the exit code (SPEC §7.1, §7.2).
fn run(
    command: &'static str,
    output: &OutputArgs,
    body: impl FnOnce(&EnvSnapshot) -> Result<Done, Problem>,
) -> ExitCode {
    let env = guarded(EnvSnapshot::capture);
    let outcome = guarded(|| env.as_ref().map_err(Clone::clone).and_then(body));
    let (written, kinds, made, mut problems) = match outcome {
        Ok(done) => (
            done.written,
            done.kinds,
            Made {
                release: done.release,
                tag: done.tag,
                instructions: done.instructions,
            },
            done.problems,
        ),
        Err(problem) => (Vec::new(), None, Made::default(), vec![problem]),
    };
    let mut result = finish(
        command,
        written.clone(),
        kinds.as_ref(),
        &problems,
        made.clone(),
    );
    let result_failure = match (&output.result, &env) {
        (Some(path), Ok(env)) => output::write_result(path, env, &result).err(),
        _ => None,
    };
    if let Some(problem) = result_failure {
        problems.push(problem);
        result = finish(command, written, kinds.as_ref(), &problems, made);
    }
    output::print(output.format, &result, &problems);
    ExitCode::from(result.exit_code)
}

fn finish(
    command: &'static str,
    written: Vec<String>,
    kinds: Option<&Kinds>,
    problems: &[Problem],
    made: Made,
) -> RunResult {
    let result = RunResult::new(
        command,
        exit_code(RunOutcome::of(problems)),
        written,
        kinds,
        problems,
    );
    let result = match made.release {
        Some(release) => result.with_release(release),
        None => result,
    };
    let result = match made.tag {
        Some(tag) => result.with_tag(tag),
        None => result,
    };
    result.with_instructions(made.instructions)
}

/// What a run made besides files: the release `arz version` found, the tag `arz tag` created.
#[derive(Debug, Clone, Default)]
struct Made {
    release: Option<Release>,
    tag: Option<String>,
    instructions: Vec<arz_core::result::UsedInstructions>,
}

/// Runs `body`, turning a panic into an `internal` problem, so a bug exits 5 with a message
/// rather than with the code the runtime picks.
fn guarded<T>(body: impl FnOnce() -> Result<T, Problem>) -> Result<T, Problem> {
    panic::catch_unwind(AssertUnwindSafe(body)).unwrap_or_else(|payload| {
        let message = payload
            .downcast_ref::<&str>()
            .map(|text| (*text).to_owned())
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "no message".to_owned());
        Err(Problem::error(
            Code::Internal,
            format!("arz failed unexpectedly ({message}); this is a bug in arz, please report it"),
        ))
    })
}

/// The exit code of each outcome (SPEC §7.1).
const fn exit_code(outcome: RunOutcome) -> u8 {
    match outcome {
        RunOutcome::Success => 0,
        RunOutcome::Rejected => 1,
        RunOutcome::Usage => 2,
        RunOutcome::Surroundings => 3,
        RunOutcome::Refused => 4,
        RunOutcome::Internal => 5,
    }
}

/// Prints the prompt alone on standard output, like the schema; a problem goes to standard error
/// with the exit code of its outcome.
fn print_prompt(args: &prompt::PromptArgs) -> ExitCode {
    let printed = guarded(|| EnvSnapshot::capture().and_then(|env| prompt::run(args, &env)));
    match printed {
        Ok(text) => match std::io::stdout().lock().write_all(text.as_bytes()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::from(exit_code(RunOutcome::Surroundings)),
        },
        Err(problem) => {
            let _ignored = writeln!(std::io::stderr().lock(), "{problem}");
            ExitCode::from(exit_code(RunOutcome::of(&[problem])))
        }
    }
}

fn schema() -> ExitCode {
    match Facts::json_schema() {
        Ok(schema) => match std::io::stdout().lock().write_all(schema.as_bytes()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::from(exit_code(RunOutcome::Surroundings)),
        },
        Err(error) => {
            let _ignored = writeln!(
                std::io::stderr().lock(),
                "{}",
                Problem::error(Code::Internal, format!("cannot print the schema: {error}"))
            );
            ExitCode::from(exit_code(RunOutcome::Internal))
        }
    }
}

#[cfg(test)]
mod tests {
    use arz_core::result::RunOutcome;
    use arz_core::{Code, Problem};

    use super::{exit_code, guarded};

    // AC #8 (SPEC §7.1): a panic is caught and becomes an internal failure, which exits 5.
    #[test]
    fn a_panic_becomes_an_internal_failure_that_exits_5() {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let caught = guarded::<()>(|| panic!("boom"));
        std::panic::set_hook(previous);
        let problem = caught.unwrap_err();
        assert_eq!(problem.code, Code::Internal);
        assert!(problem.message.contains("boom"), "{}", problem.message);
        assert_eq!(exit_code(RunOutcome::of(&[problem])), 5);
    }

    #[test]
    fn exit_codes_follow_the_table() {
        let codes = [
            RunOutcome::Success,
            RunOutcome::Rejected,
            RunOutcome::Usage,
            RunOutcome::Surroundings,
            RunOutcome::Refused,
            RunOutcome::Internal,
        ]
        .map(exit_code);
        assert_eq!(codes, [0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn a_usage_problem_outranks_one_with_the_surroundings() {
        let problems = [
            Problem::error(Code::ToolMissing, "x"),
            Problem::error(Code::RefNotFound, "y"),
        ];
        assert_eq!(exit_code(RunOutcome::of(&problems)), 2);
    }
}
