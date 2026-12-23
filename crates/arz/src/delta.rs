//! The kinds that come from the files a range changes: migrations, the API contract and what
//! consumers must do (SPEC §3.2, §4.1).

use std::collections::{BTreeMap, BTreeSet};

use arz_core::component::CommitSet;
use arz_core::config::Component;
use arz_core::consumers;
use arz_core::contract::{FileChange, OneEnd};
use arz_core::facts::{ConsumerItem, ContractItem, FileFacts, Kind, MigrationItem, Reason};
use arz_core::git_output::TreeEntry;
use arz_core::range::Range;
use arz_core::{Code, ObjectId, Problem, path_glob};
use arz_io::{At, EnvSnapshot, Git, Oasdiff};

use crate::facts::Failed;

/// Where one configured `OpenAPI` file stands at the two ends, read from git.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Standing {
    /// At both ends: oasdiff compares it.
    Both,
    /// At one end only: an added or removed spec, and oasdiff is not needed for it.
    OneEnd(OneEnd),
    /// At neither end: nothing to say about it.
    Neither,
}

/// What the facts can say about the API contract, with the checked oasdiff when a file is at
/// both ends.
#[derive(Debug)]
enum ContractPlan {
    /// No `openapi` is configured.
    NotConfigured,
    /// No configured file is at either end: `no-openapi-file`.
    Missing,
    /// Each configured file with where it stands, in the order written.
    Compare {
        files: Vec<(String, Standing)>,
        oasdiff: Option<Oasdiff>,
    },
    /// A committed contract changes file, read and checked at the second end (ARZ-45).
    File(ChangesFile),
}

/// A committed contract changes file, read at the second end and checked (ARZ-45).
#[derive(Debug, Clone)]
struct ChangesFile {
    path: String,
    read: FileFacts,
    changes: Vec<FileChange>,
}

/// The names of the two ends, as given, for messages.
#[derive(Debug, Clone, Copy)]
pub(crate) struct EndNames<'a> {
    pub(crate) from: &'a str,
    pub(crate) to: &'a str,
}

/// The `OpenAPI` files located at the two ends, before any tool is looked for; empty when none
/// is configured.
#[derive(Debug)]
pub(crate) struct Located {
    files: Vec<(String, Standing)>,
    changes_file: Option<ChangesFile>,
    from: String,
    to: String,
}

/// The contract comparison, ready to run.
#[derive(Debug)]
pub(crate) struct Contract {
    plan: ContractPlan,
    from: String,
    to: String,
}

/// Reads with git what each end of `range` holds at each of the component's `OpenAPI` paths. It
/// reads nothing else, so it runs with the other usage checks, before the board and the tools
/// (SPEC §7.1).
///
/// # Errors
///
/// git fails, or a configured path holds a folder, a symbolic link or a submodule at an end
/// (`config-invalid`).
pub(crate) fn locate(
    git: &Git,
    range: &Range,
    names: EndNames<'_>,
    component_name: &str,
    component: &Component,
) -> Result<Located, Problem> {
    let ends = [(&range.from, names.from), (&range.to, names.to)];
    let files = component
        .openapi
        .iter()
        .map(|path| {
            let [at_from, at_to] = ends.map(|(commit, named)| {
                match git.entry_at(commit, path)? {
                    TreeEntry::File => Ok(true),
                    TreeEntry::Missing => Ok(false),
                    TreeEntry::Other => Err(Problem::error(
                        Code::ConfigInvalid,
                        format!(
                            "components.{component_name}.openapi names {path}, which at {} ({}) is a folder, a symbolic link or a submodule, not a file",
                            arz_core::untrusted_text(named.as_bytes()),
                            commit.short12()
                        ),
                    )),
                }
            });
            let standing = match (at_from?, at_to?) {
                (true, true) => Standing::Both,
                (false, true) => Standing::OneEnd(OneEnd::Added),
                (true, false) => Standing::OneEnd(OneEnd::Removed),
                (false, false) => Standing::Neither,
            };
            Ok((path.clone(), standing))
        })
        .collect::<Result<Vec<_>, Problem>>()?;
    // A committed changes file is read and checked here, with git only, so a wrong file is a
    // usage problem found before any tool is looked for (SPEC §7.1, ARZ-45).
    let changes_file = component
        .contract_changes
        .as_ref()
        .map(|path| read_changes_file(git, range, names.to, component_name, component, path))
        .transpose()?;
    Ok(Located {
        files,
        changes_file,
        from: names.from.to_owned(),
        to: names.to.to_owned(),
    })
}

impl Located {
    /// Checks oasdiff when a file is at both ends; it is never skipped then, and never needed
    /// otherwise.
    ///
    /// # Errors
    ///
    /// oasdiff is missing or at another version (`tool-missing`, `tool-version`).
    pub(crate) fn with_tools(self, env: &EnvSnapshot) -> Result<Contract, Problem> {
        let plan = if let Some(path) = self.changes_file {
            ContractPlan::File(path)
        } else if self.files.is_empty() {
            ContractPlan::NotConfigured
        } else if self
            .files
            .iter()
            .all(|(_, standing)| *standing == Standing::Neither)
        {
            ContractPlan::Missing
        } else {
            let oasdiff = self
                .files
                .iter()
                .any(|(_, standing)| *standing == Standing::Both)
                .then(|| Oasdiff::pinned(env))
                .transpose()?;
            ContractPlan::Compare {
                files: self.files,
                oasdiff,
            }
        };
        Ok(Contract {
            plan,
            from: self.from,
            to: self.to,
        })
    }
}

/// The migrations, contract and consumers kinds, and whether oasdiff ran.
#[derive(Debug)]
pub(crate) struct PathKinds {
    pub(crate) migrations: Kind<MigrationItem>,
    pub(crate) contract: Kind<ContractItem>,
    pub(crate) consumers: Kind<ConsumerItem>,
    pub(crate) oasdiff_ran: bool,
    /// The committed contract changes file read, with its blob id (ARZ-45).
    pub(crate) contract_file: Option<FileFacts>,
}

/// Gathers the migrations added in `range`, the contract changes between its ends and the
/// consumer items they and the path hints give; `component_commits` are the ids of the range's
/// commits that belong to `component`.
///
/// # Errors
///
/// git or oasdiff fails, or prints what arz cannot read; every `OpenAPI` file that fails to load
/// is reported.
pub(crate) fn gather(
    contract: &Contract,
    git: &Git,
    range: &Range,
    component: &Component,
    component_commits: &BTreeSet<ObjectId>,
) -> Result<PathKinds, Failed> {
    let migrations = if component.migrations.is_empty() {
        Kind::unavailable(Reason::NotConfigured)
    } else {
        Kind::produced(consumers::migration_items(
            added_under(git, range, &component.migrations)?,
            &component.migrations,
        ))
    };
    let needs_paths = !component.hints.is_empty()
        || matches!(
            contract.plan,
            ContractPlan::Compare { .. } | ContractPlan::File(_)
        );
    let changed: CommitSet = if needs_paths {
        git.changed_paths(&range.commits)?
    } else {
        CommitSet::new()
    };
    let mut contract_file = None;
    let (contract_kind, oasdiff_ran) = match &contract.plan {
        ContractPlan::NotConfigured => (Kind::unavailable(Reason::NotConfigured), false),
        ContractPlan::Missing => (Kind::unavailable(Reason::NoOpenapiFile), false),
        ContractPlan::File(file) => {
            contract_file = Some(file.read.clone());
            // Its changes count only when the range changed the file, so the changes of an
            // earlier release are never repeated.
            let touched = changed.values().any(|paths| {
                paths
                    .iter()
                    .any(|changed| changed.as_bytes() == file.path.as_bytes())
            });
            let items = if touched {
                arz_core::contract::cite_file_changes(file.changes.clone(), &file.path, &changed)
            } else {
                Vec::new()
            };
            (Kind::produced(items), false)
        }
        ContractPlan::Compare { files, oasdiff } => (
            Kind::produced(compare(
                contract,
                files,
                oasdiff.as_ref(),
                git,
                range,
                &changed,
            )?),
            oasdiff.is_some(),
        ),
    };
    let of_component: CommitSet = changed
        .into_iter()
        .filter(|(id, _)| component_commits.contains(id))
        .collect();
    let consumers = Kind::produced(consumers::consumer_items(
        component,
        &of_component,
        &contract_kind.items,
        &migrations.items,
    ));
    Ok(PathKinds {
        migrations,
        contract: contract_kind,
        consumers,
        oasdiff_ran,
        contract_file,
    })
}

/// The contract items of every configured file: oasdiff's changes for each file at both ends
/// and an added or removed item for each file at one end, in canonical order. Every file is
/// compared even when one fails to load, so each failure is reported (ARZ-28).
fn compare(
    contract: &Contract,
    files: &[(String, Standing)],
    oasdiff: Option<&Oasdiff>,
    git: &Git,
    range: &Range,
    changed: &CommitSet,
) -> Result<Vec<ContractItem>, Failed> {
    let per_file: Vec<Result<Vec<ContractItem>, Problem>> = files
        .iter()
        .map(|(path, standing)| match (standing, oasdiff) {
            (Standing::Both, Some(oasdiff)) => oasdiff
                .changelog(
                    git,
                    path,
                    At {
                        commit: &range.from,
                        named: &contract.from,
                    },
                    At {
                        commit: &range.to,
                        named: &contract.to,
                    },
                )
                .map(|reported| arz_core::contract::items(reported, path, changed)),
            (Standing::OneEnd(end), _) => {
                Ok(vec![arz_core::contract::one_end_item(path, *end, changed)])
            }
            (Standing::Both, None) => Err(Problem::error(
                Code::Internal,
                format!(
                    "{} is at both ends but oasdiff was not checked; this is a bug in arz, please report it",
                    arz_core::untrusted_text(path.as_bytes())
                ),
            )),
            (Standing::Neither, _) => Ok(Vec::new()),
        })
        .collect();
    let failures: Vec<Problem> = per_file
        .iter()
        .filter_map(|result| result.as_ref().err().cloned())
        .collect();
    if failures.is_empty() {
        Ok(arz_core::contract::in_order(
            per_file.into_iter().flatten().flatten().collect(),
        ))
    } else {
        Err(Failed(failures))
    }
}

/// Reads the committed contract changes file at `path` at the second end of `range` and checks
/// its shape (SPEC §4.1, ARZ-45).
///
/// # Errors
///
/// git fails, or the path is not a file there or the file is not a contract changes file
/// (`config-invalid`).
fn read_changes_file(
    git: &Git,
    range: &Range,
    to_named: &str,
    component_name: &str,
    component: &Component,
    path: &str,
) -> Result<ChangesFile, Problem> {
    let at = || {
        format!(
            "{} ({})",
            arz_core::untrusted_text(to_named.as_bytes()),
            range.to.short12()
        )
    };
    let bytes = match git.entry_at(&range.to, path)? {
        TreeEntry::File => git
            .files_content_at(&range.to, &[path.to_owned()])?
            .into_iter()
            .next()
            .flatten(),
        TreeEntry::Missing | TreeEntry::Other => None,
    }
    .ok_or_else(|| {
        Problem::error(
            Code::ConfigInvalid,
            format!(
                "components.{component_name}.contract_changes names {path}, which is not a file at {}; commit it there, or leave the key out",
                at()
            ),
        )
    })?;
    let changes =
        arz_core::contract::parse_changes_file(&bytes, &component.path).map_err(|unreadable| {
            Problem::error(
                Code::ConfigInvalid,
                format!(
                    "the contract changes file {path} at {} cannot be read: {}",
                    at(),
                    unreadable.0
                ),
            )
        })?;
    Ok(ChangesFile {
        path: path.to_owned(),
        read: FileFacts {
            path: Some(path.to_owned()),
            blob: git.hash_blob(&bytes)?,
        },
        changes,
    })
}

/// The files the range adds under the folder of each glob, with the commit that added each.
fn added_under(
    git: &Git,
    range: &Range,
    globs: &[String],
) -> Result<BTreeMap<String, Option<ObjectId>>, Problem> {
    let bases: BTreeSet<String> = globs.iter().map(|glob| path_glob::base(glob)).collect();
    bases.iter().try_fold(BTreeMap::new(), |mut all, base| {
        all.extend(arz_io::added::added_files(git, range, base)?);
        Ok(all)
    })
}
