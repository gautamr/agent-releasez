//! The one place arz reads its own environment.

use std::ffi::OsString;
use std::path::PathBuf;

use arz_core::{Code, Problem};

/// What arz takes from the environment it was started in: the working directory and `PATH`.
/// Nothing else reaches a tool, so a terminal and a runner give the same output (SPEC §6
/// rule 9).
#[derive(Debug, Clone)]
pub struct EnvSnapshot {
    pub(crate) working_dir: PathBuf,
    pub(crate) path: Option<OsString>,
}

impl EnvSnapshot {
    /// Reads the working directory and `PATH`.
    ///
    /// # Errors
    ///
    /// The working directory cannot be read.
    pub fn capture() -> Result<Self, Problem> {
        let working_dir = std::env::current_dir().map_err(|error| {
            Problem::error(
                Code::PathAccess,
                format!("cannot read the working directory: {error}"),
            )
        })?;
        Ok(Self {
            working_dir,
            path: std::env::var_os("PATH"),
        })
    }

    /// The working directory arz was started in.
    #[must_use]
    pub fn working_dir(&self) -> &std::path::Path {
        &self.working_dir
    }

    /// Whether colour is allowed: `NO_COLOR` is unset or empty (no-color.org). The caller also
    /// checks that the stream is a terminal.
    #[must_use]
    pub fn colour_allowed() -> bool {
        std::env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
    }

    /// A snapshot with a given working directory, for tests.
    #[must_use]
    pub fn at(working_dir: PathBuf) -> Self {
        Self {
            working_dir,
            path: std::env::var_os("PATH"),
        }
    }

    /// The fixed environment every fact-producing tool runs with.
    pub(crate) fn tool_environment(&self) -> Vec<(OsString, OsString)> {
        let fixed = [
            ("LC_ALL", "C"),
            ("TZ", "UTC"),
            ("GIT_CONFIG_NOSYSTEM", "1"),
            ("GIT_CONFIG_GLOBAL", "/dev/null"),
            ("GIT_NO_REPLACE_OBJECTS", "1"),
            ("GIT_LITERAL_PATHSPECS", "1"),
            ("NO_COLOR", "1"),
        ]
        .map(|(key, value)| (OsString::from(key), OsString::from(value)));
        fixed
            .into_iter()
            .chain(
                self.path
                    .iter()
                    .map(|path| (OsString::from("PATH"), path.clone())),
            )
            .collect()
    }
}
