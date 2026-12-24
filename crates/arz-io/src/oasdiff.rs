//! oasdiff, reached only through [`Oasdiff`]: the changelog of an `OpenAPI` file between two
//! commits (SPEC §4.1).

use arz_core::contract::{self, Change, OASDIFF_VERSION, STABILITY_LEVEL};
use arz_core::{Code, ObjectId, Problem};

use crate::env::EnvSnapshot;
use crate::files::ScratchFile;
use crate::git::{Git, internal};
use crate::process;

/// The right to run the pinned oasdiff, checked at creation.
#[derive(Debug, Clone)]
pub struct Oasdiff {
    env: EnvSnapshot,
}

/// One end of the comparison: the commit, and the name the problem message shows for it.
#[derive(Debug, Clone, Copy)]
pub struct At<'a> {
    /// The commit the file is read at.
    pub commit: &'a ObjectId,
    /// The ref as given, for messages.
    pub named: &'a str,
}

impl Oasdiff {
    /// Checks that oasdiff is on `PATH` at the pinned version.
    ///
    /// # Errors
    ///
    /// `tool-missing` or `tool-version`.
    pub fn pinned(env: &EnvSnapshot) -> Result<Self, Problem> {
        let finished = process::run(env, "oasdiff", &["--version"], &env.working_dir, None)?;
        if finished.success && contract::is_pinned_oasdiff(&finished.stdout) {
            Ok(Self { env: env.clone() })
        } else {
            Err(Problem::error(
                Code::ToolVersion,
                format!(
                    "arz needs oasdiff {OASDIFF_VERSION}; found {:?} (mise install)",
                    arz_core::untrusted_text(finished.stdout.trim_ascii())
                ),
            ))
        }
    }

    /// The changes of the `OpenAPI` file `path` from `from` to `to`, read from git, never from
    /// the working tree. oasdiff gets an argument array and an empty configuration file, so a
    /// `.oasdiff.*` file in the repository being read cannot change what it does (fetch from a
    /// remote, upload the contract, change the output format); external `$ref`s are refused so
    /// an untrusted contract cannot make it fetch a URL; it never fetches, fails on a level or
    /// opens a browser.
    ///
    /// # Errors
    ///
    /// The configuration file cannot be written, oasdiff cannot load the file at one end or
    /// fails (`tool-failed`, naming the file and both ends), or prints what arz cannot read.
    pub fn changelog(
        &self,
        git: &Git,
        path: &str,
        from: At<'_>,
        to: At<'_>,
    ) -> Result<Vec<Change>, Problem> {
        let config = ScratchFile::new("oasdiff.yaml", b"")?;
        let config_path = config.path().to_string_lossy().into_owned();
        let base = format!("{}:{path}", from.commit);
        let revision = format!("{}:{path}", to.commit);
        let args = [
            "changelog",
            "--format",
            "json",
            "--allow-external-refs=false",
            "--stability-level",
            STABILITY_LEVEL,
            "--config",
            config_path.as_str(),
            base.as_str(),
            revision.as_str(),
        ];
        let finished = process::run(&self.env, "oasdiff", &args, git.root(), None)?;
        if let Some(end) = contract::failed_end(&finished.stderr).filter(|_| !finished.success) {
            let at = match end {
                contract::FailedEnd::Base => from,
                contract::FailedEnd::Revision => to,
            };
            return Err(Problem::error(
                Code::ToolFailed,
                format!(
                    "oasdiff cannot load {path} at {} ({}): {}",
                    arz_core::untrusted_text(at.named.as_bytes()),
                    at.commit.short12(),
                    one_line(&arz_core::untrusted_text(finished.stderr.trim_ascii()))
                ),
            ));
        }
        if !finished.success {
            return Err(Problem::error(
                Code::ToolFailed,
                format!(
                    "oasdiff cannot compare {path} between {} ({}) and {} ({}): {}",
                    arz_core::untrusted_text(from.named.as_bytes()),
                    from.commit.short12(),
                    arz_core::untrusted_text(to.named.as_bytes()),
                    to.commit.short12(),
                    one_line(&arz_core::untrusted_text(finished.stderr.trim_ascii()))
                ),
            ));
        }
        contract::changes(&finished.stdout).map_err(internal)
    }
}

/// `text` on one line, so a spec's content that oasdiff quotes cannot start a line of its own
/// that reads as another problem (the ARZ-52 security review).
fn one_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" | ")
}
