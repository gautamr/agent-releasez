//! What consumers must do (SPEC §3.2): the path hints of the configuration, matched on the files
//! each commit changes, and the two implicit hints, a breaking contract change and an added
//! migration. Matching is plain path globbing in the core, with no model, and the action text
//! comes from the configuration or from arz, never from a commit.

use std::collections::{BTreeMap, BTreeSet};

use crate::ObjectId;
use crate::component::CommitSet;
use crate::config::Component;
use crate::contract::{Impact, spec_name};
use crate::facts::{ConsumerItem, ContractItem, MigrationItem};
use crate::path_glob;
use crate::text::{clean, untrusted_text};

/// The name of the implicit hint for a breaking contract change; no configured hint may take it.
pub const CONTRACT_HINT: &str = "contract";

/// The name of the implicit hint for an added migration; no configured hint may take it.
pub const MIGRATIONS_HINT: &str = "migrations";

/// The action of the implicit contract hint.
pub const CONTRACT_ACTION: &str =
    "Update the API clients for the breaking contract changes before this release reaches them.";

/// The action of the implicit migrations hint.
pub const MIGRATIONS_ACTION: &str = "Apply the added migrations when this release is deployed.";

/// The migration items: the files of `added` (each with the first commit of the range that added
/// it) that match one of `globs`, in byte order of their paths.
#[must_use]
pub fn migration_items(
    added: BTreeMap<String, Option<ObjectId>>,
    globs: &[String],
) -> Vec<MigrationItem> {
    added
        .into_iter()
        .filter(|(path, _)| globs.iter().any(|glob| path_glob::matches(glob, path)))
        .map(|(path, commit)| MigrationItem {
            path: clean(&path),
            commit,
        })
        .collect()
}

/// The consumer items of `component`, by hint name in byte order: one per configured hint that
/// a commit of `commits` (the component's commits with the files each changes) touches, one for
/// the breaking changes of `contract` and one for `migrations`, each only when it has something
/// to say. A hint without audiences speaks to every audience of the component.
#[must_use]
pub fn consumer_items(
    component: &Component,
    commits: &CommitSet,
    contract: &[ContractItem],
    migrations: &[MigrationItem],
) -> Vec<ConsumerItem> {
    let configured = component.hints.iter().filter_map(|hint| {
        let touched: Vec<(&ObjectId, Vec<String>)> = commits
            .iter()
            .map(|(id, changed)| {
                let paths = changed
                    .iter()
                    // A name that is not UTF-8 is matched and listed as cleaned text, so a
                    // hinted change in it is never missed.
                    .map(|path| untrusted_text(path.as_bytes()))
                    .filter(|path| hint.paths.iter().any(|glob| path_glob::matches(glob, path)))
                    .collect();
                (id, paths)
            })
            .filter(|(_, paths): &(&ObjectId, Vec<String>)| !paths.is_empty())
            .collect();
        (!touched.is_empty()).then(|| ConsumerItem {
            hint: hint.name.clone(),
            action: clean(&hint.action),
            audiences: hint
                .audiences
                .clone()
                .unwrap_or_else(|| component.audiences.clone()),
            paths: sorted(touched.iter().flat_map(|(_, paths)| paths.iter().cloned())),
            commits: sorted(touched.iter().map(|(id, _)| (*id).clone())),
        })
    });
    let breaking: Vec<&ContractItem> = contract
        .iter()
        .filter(|change| change.impact == Impact::Breaking)
        .collect();
    // The files whose spec has a breaking change, in byte order; the committed changes file
    // when the changes come from one (ARZ-45).
    let breaking_files: Vec<String> = match &component.contract_changes {
        Some(file) if !breaking.is_empty() => vec![clean(file)],
        Some(_) => Vec::new(),
        None => sorted(
            component
                .openapi
                .iter()
                .filter(|openapi| {
                    breaking
                        .iter()
                        .any(|change| change.spec.as_deref() == Some(spec_name(openapi)))
                })
                .map(|openapi| clean(openapi)),
        ),
    };
    let contract_hint = (!breaking_files.is_empty()).then(|| ConsumerItem {
        hint: CONTRACT_HINT.to_owned(),
        action: CONTRACT_ACTION.to_owned(),
        audiences: component.audiences.clone(),
        paths: breaking_files,
        commits: sorted(
            breaking
                .iter()
                .flat_map(|change| change.commits.iter().cloned()),
        ),
    });
    let migrations_hint = (!migrations.is_empty()).then(|| ConsumerItem {
        hint: MIGRATIONS_HINT.to_owned(),
        action: MIGRATIONS_ACTION.to_owned(),
        audiences: component.audiences.clone(),
        paths: sorted(migrations.iter().map(|migration| migration.path.clone())),
        commits: sorted(
            migrations
                .iter()
                .filter_map(|migration| migration.commit.clone()),
        ),
    });
    let mut items: Vec<ConsumerItem> = configured
        .chain(contract_hint)
        .chain(migrations_hint)
        .collect();
    items.sort_by(|a, b| a.hint.cmp(&b.hint));
    items
}

fn sorted<T: Ord>(values: impl Iterator<Item = T>) -> Vec<T> {
    values.collect::<BTreeSet<T>>().into_iter().collect()
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::{CONTRACT_ACTION, MIGRATIONS_ACTION, consumer_items, migration_items};
    use crate::ObjectId;
    use crate::component::{CommitSet, RepoPath};
    use crate::config::{Component, Hint};
    use crate::contract::Impact;
    use crate::facts::{ContractItem, Level, MigrationItem};

    const A: &str = "1111111111111111111111111111111111111111";
    const B: &str = "2222222222222222222222222222222222222222";
    const C: &str = "3333333333333333333333333333333333333333";

    fn id(hex: &str) -> ObjectId {
        ObjectId::parse(hex).unwrap()
    }

    fn commits(entries: &[(&str, &[&str])]) -> CommitSet {
        entries
            .iter()
            .map(|(hex, paths)| {
                (
                    id(hex),
                    paths
                        .iter()
                        .map(|path| RepoPath::new(path.as_bytes().to_vec()))
                        .collect::<BTreeSet<_>>(),
                )
            })
            .collect()
    }

    fn component(hints: Vec<Hint>, openapi: Option<&str>) -> Component {
        let mut component =
            Component::whole(vec!["engineering".to_owned(), "operations".to_owned()]);
        component.hints = hints;
        component.openapi = openapi.map(str::to_owned).into_iter().collect();
        component
    }

    fn hint(name: &str, paths: &[&str], audiences: Option<&[&str]>) -> Hint {
        Hint {
            name: name.to_owned(),
            paths: paths.iter().map(|p| (*p).to_owned()).collect(),
            action: format!("Act on {name}."),
            audiences: audiences.map(|list| list.iter().map(|a| (*a).to_owned()).collect()),
        }
    }

    fn change(impact: Impact, commits: &[&str]) -> ContractItem {
        ContractItem {
            id: "rule".to_owned(),
            impact,
            level: match impact {
                Impact::Breaking => Level::Error,
                Impact::Compatible => Level::Info,
            },
            operation: None,
            text: "t".to_owned(),
            commits: commits.iter().map(|hex| id(hex)).collect(),
            spec: Some("openapi".to_owned()),
        }
    }

    #[test]
    fn migrations_are_the_added_files_under_a_glob() {
        let added = BTreeMap::from([
            ("db/migrations/0002.sql".to_owned(), Some(id(A))),
            ("db/seed.sql".to_owned(), Some(id(A))),
            ("db/migrations/old/0001.sql".to_owned(), None),
        ]);
        let items = migration_items(added, &["db/migrations/**".to_owned()]);
        assert_eq!(
            items,
            [
                MigrationItem {
                    path: "db/migrations/0002.sql".to_owned(),
                    commit: Some(id(A))
                },
                MigrationItem {
                    path: "db/migrations/old/0001.sql".to_owned(),
                    commit: None
                },
            ]
        );
    }

    #[test]
    fn file_names_from_the_repository_are_cleaned() {
        let hostile = "db/migrations/a\u{202E}b\u{1b}[31m.sql";
        let items = migration_items(
            BTreeMap::from([(hostile.to_owned(), Some(id(A)))]),
            &["db/**".to_owned()],
        );
        assert_eq!(items[0].path, "db/migrations/a\u{FFFD}b\u{FFFD}[31m.sql");
        let component = component(vec![hint("db", &["db/**"], None)], None);
        let consumers = consumer_items(&component, &commits(&[(A, &[hostile])]), &[], &[]);
        assert_eq!(
            consumers[0].paths,
            ["db/migrations/a\u{FFFD}b\u{FFFD}[31m.sql"]
        );
    }

    #[test]
    fn a_hint_marks_the_commits_that_touch_its_paths() {
        let component = component(
            vec![
                hint("keys", &["config/*.toml"], Some(&["operations"])),
                hint("docs", &["docs/**"], None),
                hint("untouched", &["nothing/**"], None),
            ],
            None,
        );
        let commits = commits(&[
            (B, &["config/b.toml", "src/x.rs"]),
            (A, &["config/a.toml"]),
            (C, &["config/env/c.toml", "docs/guide/a.md"]),
        ]);
        let items = consumer_items(&component, &commits, &[], &[]);
        let names: Vec<&str> = items.iter().map(|item| item.hint.as_str()).collect();
        assert_eq!(names, ["docs", "keys"]);
        assert_eq!(items[0].audiences, ["engineering", "operations"]);
        assert_eq!(items[0].commits, [id(C)]);
        assert_eq!(items[1].audiences, ["operations"]);
        assert_eq!(items[1].paths, ["config/a.toml", "config/b.toml"]);
        assert_eq!(items[1].commits, [id(A), id(B)]);
        assert_eq!(items[1].action, "Act on keys.");
    }

    #[test]
    fn a_breaking_contract_change_is_always_action_required() {
        let component = component(Vec::new(), Some("api/openapi.yaml"));
        let only_compatible = consumer_items(
            &component,
            &CommitSet::new(),
            &[change(Impact::Compatible, &[A])],
            &[],
        );
        assert_eq!(only_compatible, []);
        let items = consumer_items(
            &component,
            &CommitSet::new(),
            &[
                change(Impact::Breaking, &[B]),
                change(Impact::Compatible, &[A]),
                change(Impact::Breaking, &[B, C]),
            ],
            &[],
        );
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].hint, "contract");
        assert_eq!(items[0].action, CONTRACT_ACTION);
        assert_eq!(items[0].paths, ["api/openapi.yaml"]);
        assert_eq!(items[0].commits, [id(B), id(C)]);
        assert_eq!(items[0].audiences, ["engineering", "operations"]);
    }

    // ARZ-28: the contract hint lists only the files whose spec has a breaking change.
    #[test]
    fn the_contract_hint_lists_the_specs_with_breaking_changes() {
        let mut component = component(Vec::new(), None);
        component.openapi = vec!["api/public.yaml".to_owned(), "api/admin.json".to_owned()];
        let in_spec = |spec: &str, impact| ContractItem {
            spec: Some(spec.to_owned()),
            ..change(impact, &[A])
        };
        let items = consumer_items(
            &component,
            &CommitSet::new(),
            &[
                in_spec("admin", Impact::Breaking),
                in_spec("public", Impact::Compatible),
            ],
            &[],
        );
        assert_eq!(items[0].paths, ["api/admin.json"]);
    }

    #[test]
    fn an_added_migration_is_always_action_required() {
        let component = component(vec![hint("zeta", &["db/**"], None)], None);
        let migrations = [
            MigrationItem {
                path: "db/b.sql".to_owned(),
                commit: Some(id(B)),
            },
            MigrationItem {
                path: "db/a.sql".to_owned(),
                commit: None,
            },
        ];
        let items = consumer_items(
            &component,
            &commits(&[(B, &["db/b.sql"])]),
            &[],
            &migrations,
        );
        let names: Vec<&str> = items.iter().map(|item| item.hint.as_str()).collect();
        assert_eq!(names, ["migrations", "zeta"]);
        assert_eq!(items[0].action, MIGRATIONS_ACTION);
        assert_eq!(items[0].paths, ["db/a.sql", "db/b.sql"]);
        assert_eq!(items[0].commits, [id(B)]);
    }
}
