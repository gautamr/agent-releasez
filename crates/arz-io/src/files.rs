//! Files arz reads from and writes to the working tree, always relative to the repository root.

use std::path::{Path, PathBuf};

use arz_core::{Code, Problem};

use crate::env::EnvSnapshot;

/// The right to read and write files under one repository root.
#[derive(Debug, Clone)]
pub struct Workspace {
    root: PathBuf,
}

impl Workspace {
    /// The workspace at a repository root.
    #[must_use]
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
        }
    }

    /// The bytes of a repository-relative file, or `None` when it does not exist. A path through
    /// a symbolic link is refused, so a file named by the configuration cannot lead out of the
    /// repository.
    ///
    /// # Errors
    ///
    /// A part of the path is a symbolic link, or the file exists and cannot be read.
    pub fn read(&self, relative: &str) -> Result<Option<Vec<u8>>, Problem> {
        let path = self.inside(relative)?;
        match std::fs::read(path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(Problem::error(
                Code::PathAccess,
                format!("cannot read {relative}: {error}"),
            )),
        }
    }

    /// Writes a repository-relative file, creating its folders. A path through a symbolic link
    /// is refused, so the output folder cannot lead out of the repository.
    ///
    /// # Errors
    ///
    /// A part of the path is a symbolic link, or a folder or the file cannot be written.
    pub fn write(&self, relative: &str, contents: &[u8]) -> Result<(), Problem> {
        let path = self.inside(relative)?;
        let access = |error: std::io::Error| {
            Problem::error(
                Code::PathAccess,
                format!("cannot write {relative}: {error}"),
            )
        };
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(access)?;
        }
        std::fs::write(&path, contents).map_err(access)
    }

    /// The path of `relative` under the root, after checking that no part of it that exists is
    /// a symbolic link.
    fn inside(&self, relative: &str) -> Result<PathBuf, Problem> {
        let mut path = self.root.clone();
        for part in Path::new(relative).components() {
            path.push(part);
            if std::fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.is_symlink()) {
                return Err(Problem::error(
                    Code::ConfigInvalid,
                    format!(
                        "{relative} goes through the symbolic link {}; arz reads and writes only inside the repository",
                        path.strip_prefix(&self.root).unwrap_or(&path).display()
                    ),
                ));
            }
        }
        Ok(path)
    }
}

/// Writes a file the caller names on the command line, such as `--result`: a relative path is
/// taken from the working directory, an absolute one as given, and its folders are created.
/// The file is output for the caller, never part of the facts.
///
/// # Errors
///
/// A folder or the file cannot be written (`path-access`).
pub fn write_file(env: &EnvSnapshot, path: &str, contents: &[u8]) -> Result<(), Problem> {
    let target = env.working_dir().join(path);
    let access = |error: std::io::Error| {
        Problem::error(Code::PathAccess, format!("cannot write {path}: {error}"))
    };
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(access)?;
    }
    std::fs::write(&target, contents).map_err(access)
}

/// A file in a new private folder under the system's temporary folder, removed when dropped.
/// The folder is created with `create_dir` (it must not exist yet) and is readable only by this
/// user, so no other user can place or swap the file arz hands to a tool.
#[derive(Debug)]
pub(crate) struct ScratchFile {
    folder: PathBuf,
    path: PathBuf,
}

impl ScratchFile {
    pub(crate) fn new(name: &str, contents: &[u8]) -> Result<Self, Problem> {
        use std::os::unix::fs::DirBuilderExt;

        let access = |error: std::io::Error| {
            Problem::error(
                Code::PathAccess,
                format!("cannot write a temporary file: {error}"),
            )
        };
        let base = std::env::temp_dir();
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.subsec_nanos());
        let folder = (0..16_u32)
            .map(|attempt| base.join(format!("arz-{}-{nanos}-{attempt}", std::process::id())))
            .find(|folder| {
                std::fs::DirBuilder::new()
                    .mode(0o700)
                    .create(folder)
                    .is_ok()
            })
            .ok_or_else(|| access(std::io::Error::other("no free folder name")))?;
        let scratch = Self {
            path: folder.join(name),
            folder,
        };
        std::fs::write(&scratch.path, contents).map_err(access)?;
        Ok(scratch)
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for ScratchFile {
    fn drop(&mut self) {
        // A folder left behind in the temporary folder is harmless; the run's result stands.
        let _ignored = std::fs::remove_dir_all(&self.folder);
    }
}
