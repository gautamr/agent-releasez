//! API contract changes: oasdiff's changelog read into facts (SPEC §4.1), and the impact of a
//! change on its consumers.

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::ObjectId;
use crate::component::{CommitSet, is_relative_path};
use crate::facts::{ContractItem, Level};
use crate::git_output::Unreadable;
use crate::text::clean;

/// The oasdiff version arz is built against; `mise.toml` pins the same one.
pub const OASDIFF_VERSION: &str = "1.38.0";

/// The stability threshold arz passes to oasdiff: endpoints marked `draft` or `alpha` are left
/// out of the changelog, as oasdiff's own default does (SPEC §4.1). It is passed explicitly so a
/// later oasdiff with another default cannot change the facts.
pub const STABILITY_LEVEL: &str = "beta";

/// Whether `oasdiff --version` printed the pinned version.
#[must_use]
pub fn is_pinned_oasdiff(output: &[u8]) -> bool {
    output.trim_ascii() == format!("oasdiff version {OASDIFF_VERSION}").as_bytes()
}

/// One change of oasdiff's changelog, before the commits that made it are known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// The oasdiff rule id.
    pub id: String,
    /// The level oasdiff reports.
    pub level: Level,
    /// The operation, for example `GET /v1/items`, or `None`.
    pub operation: Option<String>,
    /// oasdiff's text.
    pub text: String,
    /// The repository-relative files oasdiff found the change in, at either end.
    pub sources: BTreeSet<String>,
}

#[derive(Deserialize)]
struct RawChange {
    id: String,
    text: String,
    level: u8,
    #[serde(default)]
    operation: String,
    #[serde(default)]
    path: String,
    #[serde(rename = "baseSource")]
    base_source: Option<RawSource>,
    #[serde(rename = "revisionSource")]
    revision_source: Option<RawSource>,
}

#[derive(Deserialize)]
struct RawSource {
    file: String,
}

/// Reads `oasdiff changelog --format json`. Its text is untrusted and cleaned; a source file
/// that is not a repository-relative path is dropped, so no absolute path reaches the facts.
///
/// # Errors
///
/// Output that is not oasdiff's JSON changelog, or a level other than 1, 2 or 3.
pub fn changes(output: &[u8]) -> Result<Vec<Change>, Unreadable> {
    let raw: Vec<RawChange> = serde_json::from_slice(output)
        .map_err(|error| Unreadable(format!("oasdiff changelog: {error}")))?;
    raw.into_iter().map(change).collect()
}

fn change(raw: RawChange) -> Result<Change, Unreadable> {
    let level = match raw.level {
        3 => Level::Error,
        2 => Level::Warning,
        1 => Level::Info,
        other => {
            return Err(Unreadable(format!(
                "oasdiff changelog: level {other} of {:?}",
                clean(&raw.id)
            )));
        }
    };
    let operation = match (raw.operation.trim(), raw.path.trim()) {
        ("", "") => None,
        (method, "") => Some(clean(method)),
        ("", path) => Some(clean(path)),
        (method, path) => Some(clean(&format!("{method} {path}"))),
    };
    let sources = [raw.base_source, raw.revision_source]
        .into_iter()
        .flatten()
        .map(|source| source.file)
        .filter(|file| is_relative_path(file))
        .collect();
    Ok(Change {
        id: clean(&raw.id),
        level,
        operation,
        text: clean(&raw.text),
        sources,
    })
}

/// The impact of a change at `level`: oasdiff's `ERR` and `WARN` (a change that may break) are
/// breaking, `INFO` is compatible.
#[must_use]
pub const fn impact(level: Level) -> Impact {
    match level {
        Level::Error | Level::Warning => Impact::Breaking,
        Level::Info => Impact::Compatible,
    }
}

/// The contract items of `reported` in canonical order (operation, then id, then text, then
/// level and commits), each
/// citing the commits of `changed` (the range's commits with the files each changes) that
/// changed a file the change was found in, or the `OpenAPI` file `openapi` when oasdiff named
/// none.
#[must_use]
pub fn items(reported: Vec<Change>, openapi: &str, changed: &CommitSet) -> Vec<ContractItem> {
    let mut items: Vec<ContractItem> = reported
        .into_iter()
        .map(|change| {
            let files = if change.sources.is_empty() {
                BTreeSet::from([openapi.to_owned()])
            } else {
                change.sources
            };
            let commits: BTreeSet<ObjectId> = changed
                .iter()
                .filter(|(_, paths)| {
                    paths
                        .iter()
                        .any(|path| files.iter().any(|file| file.as_bytes() == path.as_bytes()))
                })
                .map(|(id, _)| id.clone())
                .collect();
            ContractItem {
                id: change.id,
                impact: impact(change.level),
                level: change.level,
                operation: change.operation,
                text: change.text,
                commits: commits.into_iter().collect(),
            }
        })
        .collect();
    // Operation, id and text, as SPEC §4.2 orders them; level and commits break the remaining
    // ties, so the order never depends on oasdiff's.
    items.sort_by(|a, b| {
        (&a.operation, &a.id, &a.text, a.level, &a.commits).cmp(&(
            &b.operation,
            &b.id,
            &b.text,
            b.level,
            &b.commits,
        ))
    });
    items
}

/// The impact of an API contract change, ordered from harmless to breaking.
///
/// A change set is as breaking as its most breaking change, so merging keeps the greater
/// (a join on this order): one breaking change marks the whole set breaking, and no later
/// change can mark it compatible again.
///
/// ```
/// use arz_core::Impact;
///
/// assert_eq!(Impact::Breaking.merge(Impact::Compatible), Impact::Breaking);
/// ```
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Default,
    Serialize,
    Deserialize,
    JsonSchema,
)]
#[serde(rename_all = "lowercase")]
#[schemars(
    description = "The impact of an API contract change: compatible, or breaking when at least one existing consumer must change"
)]
pub enum Impact {
    /// Existing consumers keep working.
    #[default]
    Compatible,
    /// At least one existing consumer must change.
    Breaking,
}

impl Impact {
    /// The join of two impacts: the more breaking of the two.
    ///
    /// Associative, commutative and idempotent, with [`Impact::Compatible`] as the identity, and
    /// monotone.
    #[must_use]
    pub fn merge(self, later: Self) -> Self {
        self.max(later)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{Change, Impact, changes, impact, is_pinned_oasdiff, items};
    use crate::ObjectId;
    use crate::component::{CommitSet, RepoPath};
    use crate::facts::Level;
    use crate::laws;

    const A: &str = "1111111111111111111111111111111111111111";
    const B: &str = "2222222222222222222222222222222222222222";

    fn id(hex: &str) -> ObjectId {
        ObjectId::parse(hex).unwrap()
    }

    #[test]
    fn reads_levels_operations_and_relative_sources() {
        let output = br#"[
          {"id":"api-path-removed-without-deprecation","text":"API path removed","level":3,"operation":"GET","path":"/v1/old","baseSource":{"file":"api/openapi.yaml","line":1}},
          {"id":"request-parameter-removed","text":"deleted q","level":2,"operation":"GET","path":"/v1/items","comment":"ignored","fingerprint":"x"},
          {"id":"endpoint-added","text":"endpoint added","level":1,"operation":"POST","path":"/v1/items","revisionSource":{"file":"/tmp/abs/openapi.yaml"}},
          {"id":"api-schema-removed","text":"schema removed","level":1}
        ]"#;
        let read = changes(output).unwrap();
        assert_eq!(
            read.iter().map(|change| change.level).collect::<Vec<_>>(),
            [Level::Error, Level::Warning, Level::Info, Level::Info]
        );
        assert_eq!(read[0].operation.as_deref(), Some("GET /v1/old"));
        assert_eq!(
            read[0].sources,
            BTreeSet::from(["api/openapi.yaml".to_owned()])
        );
        // An absolute source path never reaches the facts.
        assert!(read[2].sources.is_empty());
        assert_eq!(read[3].operation, None);
    }

    #[test]
    fn text_from_the_contract_is_cleaned() {
        let output = br#"[{"id":"x\u001b[31m","text":"a\u202eb\u0009c","level":1,"operation":"GET","path":"/\u0007"}]"#;
        let read = changes(output).unwrap();
        assert_eq!(read[0].id, "x\u{FFFD}[31m");
        assert_eq!(read[0].text, "a\u{FFFD}b\u{FFFD}c");
        assert_eq!(read[0].operation.as_deref(), Some("GET /\u{FFFD}"));
    }

    #[test]
    fn an_unknown_level_or_other_output_is_unreadable() {
        assert!(changes(br#"[{"id":"x","text":"y","level":4}]"#).is_err());
        assert!(changes(b"1 changes: 0 error").is_err());
    }

    #[test]
    fn errors_and_warnings_are_breaking_and_info_is_compatible() {
        assert_eq!(impact(Level::Error), Impact::Breaking);
        assert_eq!(impact(Level::Warning), Impact::Breaking);
        assert_eq!(impact(Level::Info), Impact::Compatible);
    }

    #[test]
    fn items_cite_the_commits_that_changed_their_source_files_in_canonical_order() {
        let changed: CommitSet = [
            (
                id(A),
                BTreeSet::from([RepoPath::new(b"api/openapi.yaml".to_vec())]),
            ),
            (
                id(B),
                BTreeSet::from([RepoPath::new(b"api/schemas.yaml".to_vec())]),
            ),
        ]
        .into_iter()
        .collect();
        let change = |id: &str, operation: Option<&str>, sources: &[&str]| Change {
            id: id.to_owned(),
            level: Level::Info,
            operation: operation.map(str::to_owned),
            text: "t".to_owned(),
            sources: sources.iter().map(|s| (*s).to_owned()).collect(),
        };
        let listed = items(
            vec![
                change("b-rule", Some("POST /x"), &[]),
                change("a-rule", Some("GET /x"), &["api/schemas.yaml"]),
                change("c-rule", None, &["elsewhere.yaml"]),
            ],
            "api/openapi.yaml",
            &changed,
        );
        let order: Vec<&str> = listed.iter().map(|item| item.id.as_str()).collect();
        assert_eq!(order, ["c-rule", "a-rule", "b-rule"]);
        assert_eq!(listed[0].commits, Vec::<ObjectId>::new());
        assert_eq!(listed[1].commits, [id(B)]);
        // No source named: the commits that changed the OpenAPI file itself.
        assert_eq!(listed[2].commits, [id(A)]);
    }

    #[test]
    fn only_the_pinned_oasdiff_passes() {
        assert!(is_pinned_oasdiff(b"oasdiff version 1.38.0\n"));
        assert!(!is_pinned_oasdiff(b"oasdiff version 1.41.0\n"));
        assert!(!is_pinned_oasdiff(b""));
    }

    #[test]
    fn merging_is_a_bounded_join_semilattice() {
        laws::bounded_join_semilattice(
            &[Impact::Compatible, Impact::Breaking],
            Impact::merge,
            Impact::default(),
        );
    }
}
