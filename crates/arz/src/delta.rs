//! The kinds that come from the files a range changes: migrations, the API contract and what
//! consumers must do (SPEC §3.2, §4.1).

use std::collections::{BTreeMap, BTreeSet};

use arz_core::component::CommitSet;
use arz_core::config::Component;
use arz_core::consumers;
use arz_core::facts::{ConsumerItem, ContractItem, Kind, MigrationItem, Reason};
use arz_core::git_output::TreeEntry;
use arz_core::range::Range;
use arz_core::{Code, ObjectId, Problem, path_glob};
use arz_io::{At, EnvSnapshot, Git, Oasdiff};

/// What the facts can say about the API contract, decided from git before any tool is looked
/// for, so a usage problem comes before a missing oasdiff (SPEC §7.1).
#[derive(Debug)]
enum ContractPlan {
    /// No `openapi` is configured.
    NotConfigured,
    /// The file is missing at one of the two ends: `no-openapi-file`, and oasdiff is not needed.
    Missing,
    /// The file is at both ends; the pinned oasdiff compares it.
    Compare { path: String, oasdiff: Oasdiff },
}

/// The names of the two ends, as given, for messages.
#[derive(Debug, Clone, Copy)]
pub(crate) struct EndNames<'a> {
    pub(crate) from: &'a str,
    pub(crate) to: &'a str,
}

/// The contract comparison, prepared: where the `OpenAPI` file stands, and the checked oasdiff
/// when there is something to compare.
#[derive(Debug)]
pub(crate) struct Contract {
    plan: ContractPlan,
    from: String,
    to: String,
}

/// Prepares the contract comparison: reads with git what each end of `range` holds at the
/// component's `OpenAPI` path, then, only when the file is at both ends, checks oasdiff. oasdiff
/// is never skipped when there is a contract to compare.
///
/// # Errors
///
/// git fails; the configured path holds a folder, a symbolic link or a submodule at an end
/// (`config-invalid`); oasdiff is missing or at another version (`tool-missing`,
/// `tool-version`).
pub(crate) fn prepare(
    env: &EnvSnapshot,
    git: &Git,
    range: &Range,
    names: EndNames<'_>,
    component_name: &str,
    component: &Component,
) -> Result<Contract, Problem> {
    let contract = |plan| Contract {
        plan,
        from: names.from.to_owned(),
        to: names.to.to_owned(),
    };
    let Some(path) = component.openapi.as_deref() else {
        return Ok(contract(ContractPlan::NotConfigured));
    };
    let ends = [(&range.from, names.from), (&range.to, names.to)];
    let entries = ends
        .iter()
        .map(|(commit, named)| Ok((git.entry_at(commit, path)?, *commit, *named)))
        .collect::<Result<Vec<_>, Problem>>()?;
    if let Some((_, commit, named)) = entries
        .iter()
        .find(|(entry, _, _)| *entry == TreeEntry::Other)
    {
        return Err(Problem::error(
            Code::ConfigInvalid,
            format!(
                "components.{component_name}.openapi names {path}, which at {} ({}) is a folder, a symbolic link or a submodule, not a file",
                arz_core::untrusted_text(named.as_bytes()),
                commit.short12()
            ),
        ));
    }
    if entries
        .iter()
        .all(|(entry, _, _)| *entry == TreeEntry::File)
    {
        Ok(contract(ContractPlan::Compare {
            path: path.to_owned(),
            oasdiff: Oasdiff::pinned(env)?,
        }))
    } else {
        Ok(contract(ContractPlan::Missing))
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
/// git or oasdiff fails, or prints what arz cannot read.
pub(crate) fn gather(
    contract: &Contract,
    git: &Git,
    range: &Range,
    component: &Component,
    component_commits: &BTreeSet<ObjectId>,
) -> Result<PathKinds, Problem> {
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
        ContractPlan::Compare { path, oasdiff } => {
            let reported = oasdiff.changelog(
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
            )?;
            (
                Kind::produced(arz_core::contract::items(reported, path, &changed)),
                true,
            )
        }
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
