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
        colour_for(std::env::var_os("NO_COLOR").as_deref())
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
            // Never interactive (SPEC §7 rule 3): a push with no usable credential fails rather
            // than asking for a password or a key's passphrase.
            ("GIT_TERMINAL_PROMPT", "0"),
            ("GIT_SSH_COMMAND", "ssh -o BatchMode=yes"),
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

/// Whether a `NO_COLOR` value allows colour: only when it is unset or empty (no-color.org).
fn colour_for(no_color: Option<&std::ffi::OsStr>) -> bool {
    no_color.is_none_or(std::ffi::OsStr::is_empty)
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::colour_for;

    // ARZ-6 AC #7: NO_COLOR with any value turns colour off; unset or empty leaves it to the
    // terminal check.
    #[test]
    fn no_color_turns_colour_off() {
        assert!(colour_for(None));
        assert!(colour_for(Some(OsStr::new(""))));
        assert!(!colour_for(Some(OsStr::new("1"))));
        assert!(!colour_for(Some(OsStr::new("false"))));
    }
}
