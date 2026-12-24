//! The kinds that come from the files a range changes: migrations, the API contract and what
//! consumers must do (SPEC §3.2, §4.1).

use std::collections::{BTreeMap, BTreeSet};

use arz_core::component::CommitSet;
use arz_core::config::Component;
use arz_core::consumers;
use arz_core::contract::OneEnd;
use arz_core::facts::{ConsumerItem, ContractItem, Kind, MigrationItem, Reason};
use arz_core::git_output::TreeEntry;
use arz_core::range::Range;
use arz_core::{Code, ObjectId, Problem, Severity, path_glob};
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
    Ok(Located {
        files,
        from: names.from.to_owned(),
        to: names.to.to_owned(),
    })
}

impl Located {
    /// The configured files at neither end, with an `openapi-missing` problem of `severity` for
    /// each (ARZ-52): an error where it can still be fixed (a pull request), else a warning,
    /// since an older range can predate a spec listed later.
    pub(crate) fn missing(&self, component_name: &str, severity: Severity) -> Vec<Problem> {
        self.files
            .iter()
            .filter(|(_, standing)| *standing == Standing::Neither)
            .map(|(path, _)| {
                let message = format!(
                    "components.{component_name}.openapi names {}, which is at neither {} nor {}; commit the OpenAPI file, or fix the path",
                    arz_core::untrusted_text(path.as_bytes()),
                    arz_core::untrusted_text(self.from.as_bytes()),
                    arz_core::untrusted_text(self.to.as_bytes())
                );
                match severity {
                    Severity::Error => Problem::error(Code::OpenapiMissing, message),
                    Severity::Warning => Problem::warning(Code::OpenapiMissing, message),
                }
            })
            .collect()
    }

    /// Checks oasdiff when a file is at the to-end: it compares a file at both ends, and loads a
    /// new one so a broken spec is found (ARZ-52); it is never needed otherwise.
    ///
    /// # Errors
    ///
    /// oasdiff is missing or at another version (`tool-missing`, `tool-version`).
    pub(crate) fn with_tools(self, env: &EnvSnapshot) -> Result<Contract, Problem> {
        let plan = if self.files.is_empty() {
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
                .any(|(_, standing)| {
                    matches!(standing, Standing::Both | Standing::OneEnd(OneEnd::Added))
                })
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
    let needs_paths =
        !component.hints.is_empty() || matches!(contract.plan, ContractPlan::Compare { .. });
    let changed: CommitSet = if needs_paths {
        git.changed_paths(&range.commits)?
    } else {
        CommitSet::new()
    };
    let (contract_kind, oasdiff_ran) = match &contract.plan {
        ContractPlan::NotConfigured => (Kind::unavailable(Reason::NotConfigured), false),
        ContractPlan::Missing => (Kind::unavailable(Reason::NoOpenapiFile), false),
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
            // A new spec is loaded at the to-end, comparing it with itself, so a broken one fails
            // here as a changed one does (ARZ-52).
            (Standing::OneEnd(OneEnd::Added), Some(oasdiff)) => {
                let to = At {
                    commit: &range.to,
                    named: &contract.to,
                };
                oasdiff.changelog(git, path, to, to).map(|_| {
                    vec![arz_core::contract::one_end_item(
                        path,
                        OneEnd::Added,
                        changed,
                    )]
                })
            }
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
