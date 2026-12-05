//! git-cliff, reached only through [`Cliff`]: it groups commits and nothing else (SPEC §4.1).

use arz_core::{Code, ObjectId, Problem, cliff};
use std::collections::BTreeMap;

use crate::env::EnvSnapshot;
use crate::files::ScratchFile;
use crate::git::{Git, internal};
use crate::process;

/// The right to run the pinned git-cliff, checked at creation.
#[derive(Debug, Clone)]
pub struct Cliff {
    env: EnvSnapshot,
}

impl Cliff {
    /// Checks that git-cliff is on `PATH` at the pinned version.
    ///
    /// # Errors
    ///
    /// `tool-missing` or `tool-version`.
    pub fn pinned(env: &EnvSnapshot) -> Result<Self, Problem> {
        let finished = process::run(env, "git-cliff", &["--version"], &env.working_dir, None)?;
        if finished.success && cliff::is_pinned_version(&finished.stdout) {
            Ok(Self { env: env.clone() })
        } else {
            Err(Problem::error(
                Code::ToolVersion,
                format!(
                    "arz needs git-cliff {}; found {:?} (mise install)",
                    cliff::VERSION,
                    arz_core::untrusted_text(finished.stdout.trim_ascii())
                ),
            ))
        }
    }

    /// The group git-cliff gives each commit of `from..to`, under the configuration `config`.
    /// The configuration is written to a private temporary file, so git-cliff reads exactly the
    /// bytes whose blob id the facts record and never looks for one of its own.
    ///
    /// # Errors
    ///
    /// The temporary file cannot be written, git-cliff fails, or its output cannot be read.
    pub fn groups(
        &self,
        git: &Git,
        from: &ObjectId,
        to: &ObjectId,
        config: &[u8],
    ) -> Result<BTreeMap<ObjectId, Option<String>>, Problem> {
        let file = ScratchFile::new("cliff.toml", config)?;
        let config_path = file.path().to_string_lossy().into_owned();
        let range = format!("{from}..{to}");
        let args = [
            range.as_str(),
            "--context",
            "--offline",
            "--no-exec",
            // A repository's configuration may name an output file; the context goes to
            // standard output, never into the working tree.
            "--output",
            "-",
            "--config",
            config_path.as_str(),
        ];
        let finished = process::run(&self.env, "git-cliff", &args, git.root(), None)?;
        if !finished.success {
            return Err(process::failed("git-cliff", &args, &finished));
        }
        cliff::groups(&finished.stdout).map_err(internal)
    }
}
