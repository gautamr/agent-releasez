//! Running a tool: an argument array, never a shell string, and a cleared environment.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use arz_core::{Code, Problem};

use crate::env::EnvSnapshot;

/// What a finished tool printed.
#[derive(Debug)]
pub(crate) struct Finished {
    pub(crate) success: bool,
    pub(crate) code: Option<i32>,
    pub(crate) stdout: Vec<u8>,
    pub(crate) stderr: Vec<u8>,
}

/// Runs `program` with `args` in `dir`, feeding `stdin` if given.
///
/// # Errors
///
/// `tool-missing` when the program is not on `PATH`, `tool-failed` when it cannot be started or
/// its input cannot be written.
pub(crate) fn run(
    env: &EnvSnapshot,
    program: &str,
    args: &[&str],
    dir: &Path,
    stdin: Option<&[u8]>,
) -> Result<Finished, Problem> {
    let mut child = Command::new(program)
        .args(args)
        .current_dir(dir)
        .env_clear()
        .envs(env.tool_environment())
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                Problem::error(
                    Code::ToolMissing,
                    format!("{program} is not on PATH; install the version mise.toml pins (mise install)"),
                )
            } else {
                Problem::error(Code::ToolFailed, format!("cannot start {program}: {error}"))
            }
        })?;
    // Write the input on another thread so a tool that prints while it reads cannot block on a
    // full pipe.
    let writer = stdin.zip(child.stdin.take()).map(|(bytes, mut pipe)| {
        let bytes = bytes.to_vec();
        std::thread::spawn(move || pipe.write_all(&bytes))
    });
    let output = child
        .wait_with_output()
        .map_err(|error| Problem::error(Code::ToolFailed, format!("{program} failed: {error}")))?;
    if let Some(writer) = writer {
        writer
            .join()
            .map_err(|_panic| {
                Problem::error(Code::Internal, format!("writing to {program} panicked"))
            })?
            .map_err(|error| {
                Problem::error(
                    Code::ToolFailed,
                    format!("cannot write to {program}: {error}"),
                )
            })?;
    }
    Ok(Finished {
        success: output.status.success(),
        code: output.status.code(),
        stdout: output.stdout,
        stderr: output.stderr,
    })
}

/// A `tool-failed` problem quoting the tool's own message, cleaned of control characters.
pub(crate) fn failed(program: &str, args: &[&str], finished: &Finished) -> Problem {
    Problem::error(
        Code::ToolFailed,
        format!(
            "{program} {} failed: {}",
            args.first().copied().unwrap_or_default(),
            arz_core::untrusted_text(finished.stderr.trim_ascii())
        ),
    )
}
