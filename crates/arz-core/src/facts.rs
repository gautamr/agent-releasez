//! The facts file (SPEC §4.2). ARZ-2 writes the component, the range, the configuration files
//! and the commits kind; ARZ-3 completes schema version 1 (the other kinds, `range.pushed`,
//! `delivery`) and adds `arz schema`.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::ObjectId;
use crate::cliff;
use crate::conventional;
use crate::git_output::{CommitObject, Unreadable};
use crate::range::{Range, Shape};
use crate::text::{clean, untrusted_text};
use crate::time::rfc3339_utc;

/// The facts file's schema version.
pub const SCHEMA_VERSION: u32 = 1;

/// The facts for one range and component. Fields serialise in the order SPEC §4.2 lists them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Facts {
    /// Always [`SCHEMA_VERSION`].
    pub schema_version: u32,
    /// The component the facts cover.
    pub component: ComponentFacts,
    /// The range and how each end was found.
    pub range: RangeFacts,
    /// The configuration file read, or `None` without one.
    pub config: Option<FileFacts>,
    /// The git-cliff configuration used; `path` is `None` for arz's default.
    pub cliff: FileFacts,
    /// The pinned versions of the tools that ran.
    pub tools: BTreeMap<String, String>,
    /// The delta kinds.
    pub kinds: Kinds,
}

/// `component` in the facts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ComponentFacts {
    /// Its name.
    pub name: String,
    /// Its path prefix; `""` for the whole repository.
    pub path: String,
}

/// One end of the range.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct End {
    /// The flag value the end came from.
    #[serde(rename = "ref")]
    pub reference: String,
    /// The resolved commit.
    pub commit: ObjectId,
    /// How it was found; `ref` until anchors (ARZ-7) and sprints (ARZ-9) add sources.
    pub source: &'static str,
}

/// `range` in the facts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RangeFacts {
    /// The from end.
    pub from: End,
    /// The to end.
    pub to: End,
    /// How the ends relate.
    pub shape: Shape,
    /// Set only for a diverged range whose histories share a commit.
    pub merge_base: Option<ObjectId>,
    /// Commits in `to..from`.
    pub dropped: usize,
    /// The environment whose anchor gave `to`; none until ARZ-7.
    pub environment: Option<String>,
}

/// A file the facts depend on: its repository-relative path and git blob id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FileFacts {
    /// The path, or `None` for a file embedded in arz.
    pub path: Option<String>,
    /// The git blob id of its bytes.
    pub blob: ObjectId,
}

/// The delta kinds; ARZ-2 produces commits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Kinds {
    /// The commits of the range that belong to the component.
    pub commits: Kind<CommitItem>,
}

/// One delta kind with its items.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Kind<T> {
    /// `produced`.
    pub status: &'static str,
    /// The items, in canonical order.
    pub items: Vec<T>,
}

impl<T> Kind<T> {
    /// A produced kind.
    #[must_use]
    pub const fn produced(items: Vec<T>) -> Self {
        Self {
            status: "produced",
            items,
        }
    }
}

/// A commit in the facts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CommitItem {
    /// The commit id.
    pub id: ObjectId,
    /// Committer time, UTC, RFC 3339.
    pub committed_at: String,
    /// The Conventional Commit type, lowercase, or `None`.
    #[serde(rename = "type")]
    pub kind: Option<String>,
    /// The Conventional Commit scope.
    pub scope: Option<String>,
    /// Marked breaking.
    pub breaking: bool,
    /// The description of a Conventional Commit, otherwise the subject line.
    pub summary: String,
    /// The breaking-change footer.
    pub breaking_note: Option<String>,
    /// The git-cliff group.
    pub group: Option<String>,
}

/// The commit items for `objects`, in canonical order: committer time, then id. Each commit
/// takes its group from `groups`; a commit git-cliff skipped has none.
///
/// # Errors
///
/// A committer time RFC 3339 cannot write.
pub fn commit_items(
    objects: Vec<CommitObject>,
    groups: &BTreeMap<ObjectId, Option<String>>,
) -> Result<Vec<CommitItem>, Unreadable> {
    let mut objects = objects;
    objects.sort_by(|a, b| (a.committed_at, &a.id).cmp(&(b.committed_at, &b.id)));
    objects
        .into_iter()
        .map(|object| {
            let committed_at = rfc3339_utc(object.committed_at).ok_or_else(|| {
                Unreadable(format!(
                    "commit {} has a committer time outside years 0000 to 9999",
                    object.id
                ))
            })?;
            let message = String::from_utf8_lossy(&object.message);
            let parsed = conventional::parse(&message);
            let subject = message.lines().next().unwrap_or_default().trim_end();
            let group = groups.get(&object.id).cloned().flatten();
            Ok(match parsed {
                Some(parsed) => CommitItem {
                    id: object.id,
                    committed_at,
                    kind: Some(clean(&parsed.kind)),
                    scope: parsed.scope.as_deref().map(clean),
                    breaking: parsed.breaking,
                    summary: clean(&parsed.description),
                    breaking_note: parsed.breaking_note.as_deref().map(clean),
                    group,
                },
                None => CommitItem {
                    id: object.id,
                    committed_at,
                    kind: None,
                    scope: None,
                    breaking: false,
                    summary: clean(subject),
                    breaking_note: None,
                    group,
                },
            })
        })
        .collect()
}

impl RangeFacts {
    /// The range part of the facts, with both ends found from flags.
    #[must_use]
    pub fn from_refs(range: &Range, from_ref: &str, to_ref: &str) -> Self {
        Self {
            from: End {
                reference: untrusted_text(from_ref.as_bytes()),
                commit: range.from.clone(),
                source: "ref",
            },
            to: End {
                reference: untrusted_text(to_ref.as_bytes()),
                commit: range.to.clone(),
                source: "ref",
            },
            shape: range.shape,
            merge_base: range.merge_base.clone(),
            dropped: range.dropped,
            environment: None,
        }
    }
}

impl Facts {
    /// The file's bytes: UTF-8 JSON, two-space indentation, `\n` line endings and a final
    /// newline. Text in the facts was cleaned of control and format characters, so the encoder
    /// escapes only `"`, `\` and `\n`.
    ///
    /// # Errors
    ///
    /// Never for these types; the error is serde's.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self).map(|json| json + "\n")
    }
}

/// The tools map for a run that used git-cliff.
#[must_use]
pub fn tools_with_cliff() -> BTreeMap<String, String> {
    BTreeMap::from([("git-cliff".to_owned(), cliff::VERSION.to_owned())])
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::commit_items;
    use crate::ObjectId;
    use crate::git_output::CommitObject;

    fn id(n: u8) -> ObjectId {
        ObjectId::parse(&format!("{n:040x}")).unwrap()
    }

    fn object(n: u8, time: i64, message: &str) -> CommitObject {
        CommitObject {
            id: id(n),
            committed_at: time,
            message: message.as_bytes().to_vec(),
        }
    }

    #[test]
    fn items_are_ordered_by_time_then_id_and_keep_unconventional_commits() {
        let objects = vec![
            object(3, 20, "Merge branch 'side'\n"),
            object(2, 10, "random\u{1b}[2J message\r\n\nbody"),
            object(1, 20, "fix(api)!: drop v1\n\nBREAKING CHANGE: v1 is gone"),
        ];
        let groups = BTreeMap::from([(id(1), Some("Bug Fixes".to_owned())), (id(3), None)]);
        let items = commit_items(objects, &groups).unwrap();
        let order: Vec<_> = items.iter().map(|item| item.id.clone()).collect();
        assert_eq!(order, [id(2), id(1), id(3)]);
        assert_eq!(items[0].summary, "random\u{FFFD}[2J message");
        assert_eq!(items[0].kind, None);
        assert_eq!(items[0].group, None);
        assert_eq!(items[1].kind.as_deref(), Some("fix"));
        assert_eq!(items[1].summary, "drop v1");
        assert!(items[1].breaking);
        assert_eq!(items[1].group.as_deref(), Some("Bug Fixes"));
        assert_eq!(items[2].summary, "Merge branch 'side'");
    }
}
