//! The facts file, schema version 1 (SPEC §4.2): every field, in the order the specification
//! lists them, and the parser that reads the file back. Every closed set of values (`status`,
//! `reason`, `source`, `shape`, `delivery`, `impact`, `level`) is an enum, so a value outside it
//! can neither be written nor read.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::ObjectId;
use crate::board::BoardSnapshot;
use crate::cliff;
use crate::contract::Impact;
use crate::conventional;
use crate::delivery::Delivery;
use crate::git_output::{CommitObject, Unreadable};
use crate::range::{Range, Shape};
use crate::text::{clean, untrusted_text};
use crate::time::rfc3339_utc;

/// The facts file's schema version.
pub const SCHEMA_VERSION: u32 = 1;

/// The facts for one range and component.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(title = "agent-releasez facts file, schema version 1")]
pub struct Facts {
    /// Always 1 in this version.
    #[schemars(range(min = 1, max = 1))]
    pub schema_version: u32,
    /// The component the facts cover.
    pub component: ComponentFacts,
    /// The range and how each end was found.
    pub range: RangeFacts,
    /// The configuration file read; null when none was read.
    pub config: Option<FileFacts>,
    /// The git-cliff configuration that classified the commits; `path` is null for arz's
    /// embedded default.
    pub cliff: FileFacts,
    /// The committed contract changes file the contract changes were read from, at the range's
    /// second end; null when oasdiff compared `OpenAPI` files or no contract is configured, and
    /// in a facts file written before this field.
    #[serde(default)]
    pub contract_changes: Option<FileFacts>,
    /// The board read; null without a board.
    pub board: Option<BoardFacts>,
    /// The pinned versions of the tools that ran; a tool that did not run is absent.
    pub tools: BTreeMap<String, String>,
    /// Every delta kind, produced or not.
    pub kinds: Kinds,
}

/// `component` in the facts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ComponentFacts {
    /// Its name in the configuration.
    pub name: String,
    /// Its path prefix; `""` for the whole repository.
    pub path: String,
}

/// How one end of the range was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Source {
    /// A ref given as a flag.
    Ref,
    /// A release tag (ARZ-9).
    Release,
    /// A sprint tag (ARZ-9).
    Sprint,
    /// A deploy tag (ARZ-7).
    DeployTag,
    /// An endpoint that reports the running commit (ARZ-7).
    Endpoint,
    /// The deploy tag of an uploaded build (ARZ-7).
    Build,
}

/// One end of the range.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct End {
    /// The flag value for `ref`; the tag name for `release`, `sprint`, `deploy-tag` and
    /// `build`; the URL for `endpoint`.
    #[serde(rename = "ref")]
    pub reference: String,
    /// The resolved commit.
    pub commit: ObjectId,
    /// How the end was found.
    pub source: Source,
}

/// The configured `pushed` ref and the commit it resolved to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PushedFacts {
    /// The ref, as configured.
    #[serde(rename = "ref")]
    pub reference: String,
    /// The commit it resolved to.
    pub commit: ObjectId,
}

/// `range` in the facts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RangeFacts {
    /// The from end, excluded from the range.
    pub from: End,
    /// The to end, included in the range.
    pub to: End,
    /// How the ends relate.
    pub shape: Shape,
    /// Set only for a diverged range whose histories share a commit.
    pub merge_base: Option<ObjectId>,
    /// The number of commits in `to..from`; 0 for a linear range.
    pub dropped: usize,
    /// The environment whose anchor gave `to`, if any.
    pub environment: Option<String>,
    /// The configured `pushed` ref; null when none is configured.
    pub pushed: Option<PushedFacts>,
}

/// A file the facts depend on: its repository-relative path and git blob id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FileFacts {
    /// The path, or null for a file embedded in arz.
    pub path: Option<String>,
    /// The git blob id of its bytes.
    pub blob: ObjectId,
}

/// The board the tasks and decisions were read from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BoardFacts {
    /// The configured repository label, or null for this repository.
    pub repository: Option<String>,
    /// The board folder inside its repository.
    pub path: String,
    /// The commit the board was read at.
    pub commit: ObjectId,
    /// That commit's committer time, in UTC, as RFC 3339 with seconds and `Z`; merging facts
    /// keeps the board text of the latest board commit (docs/algebra.md).
    #[schemars(pattern(r"^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z$"))]
    pub committed_at: String,
}

/// Every delta kind. None is ever omitted (SPEC §4.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Kinds {
    /// The commits of the range that belong to the component.
    pub commits: Kind<CommitItem>,
    /// The tasks named in commit messages.
    pub tasks: Kind<TaskItem>,
    /// The decisions recorded in the range (SPEC §4.1).
    pub decisions: Kind<DecisionItem>,
    /// The files added under a migrations folder.
    pub migrations: Kind<MigrationItem>,
    /// The API contract changes between the two refs.
    pub contract: Kind<ContractItem>,
    /// What consumers must do, from path hints and contract changes.
    pub consumers: Kind<ConsumerItem>,
}

/// Why a kind could not be produced.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Reason {
    /// The configuration names no board, `openapi` file or migrations folder for it.
    NotConfigured,
    /// No configured `OpenAPI` file is at either ref.
    NoOpenapiFile,
}

impl Reason {
    /// The reason as written.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NotConfigured => "not-configured",
            Self::NoOpenapiFile => "no-openapi-file",
        }
    }
}

/// Whether a kind was produced. `reason` exists only when it was not, so an unavailable kind
/// without a reason cannot be written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum Availability {
    /// The items were gathered, possibly none.
    Produced,
    /// The repository content does not allow the kind.
    Unavailable {
        /// Why.
        reason: Reason,
    },
}

/// One delta kind: whether it was produced, and its items in canonical order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(rename = "KindOf{T}")]
pub struct Kind<T> {
    /// `status`, and `reason` when unavailable.
    #[serde(flatten)]
    pub availability: Availability,
    /// The items; always empty when unavailable.
    pub items: Vec<T>,
}

impl<T> Kind<T> {
    /// A produced kind.
    #[must_use]
    pub const fn produced(items: Vec<T>) -> Self {
        Self {
            availability: Availability::Produced,
            items,
        }
    }

    /// A kind that could not be produced, for `reason`.
    #[must_use]
    pub const fn unavailable(reason: Reason) -> Self {
        Self {
            availability: Availability::Unavailable { reason },
            items: Vec::new(),
        }
    }
}

/// A commit in the facts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CommitItem {
    /// The commit id.
    pub id: ObjectId,
    /// Committer time, in UTC, as RFC 3339 with seconds and `Z`.
    #[schemars(pattern(r"^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z$"))]
    pub committed_at: String,
    /// The Conventional Commit type, lowercase, or null.
    #[serde(rename = "type")]
    pub kind: Option<String>,
    /// The Conventional Commit scope, or null.
    pub scope: Option<String>,
    /// Marked breaking with `!` or a `BREAKING CHANGE` footer.
    pub breaking: bool,
    /// The description of a Conventional Commit, otherwise the subject line.
    pub summary: String,
    /// The message after the subject line, without its trailing footers and trailers, or null
    /// when there is none; a facts file written before this field reads as null.
    #[serde(default)]
    pub body: Option<String>,
    /// The breaking-change footer, or null.
    pub breaking_note: Option<String>,
    /// The git-cliff group, or null when git-cliff gave none.
    pub group: Option<String>,
    /// The task ids found in the message, in byte order.
    pub tasks: Vec<String>,
    /// How far the commit has travelled.
    pub delivery: Delivery,
}

/// A task named in a commit message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TaskItem {
    /// The task id, in the board's case.
    pub id: String,
    /// Its title; null when it is not on the board.
    pub title: Option<String>,
    /// Its status; null when it is not on the board.
    pub status: Option<String>,
    /// The task's Final Summary section, or null when it has none.
    pub final_summary: Option<String>,
    /// The commits of the range that name it, in byte order.
    pub commits: Vec<ObjectId>,
    /// Whether the board holds it.
    pub on_board: bool,
}

/// A decision recorded in the range: added to a board in this repository, or named in a commit
/// message for a board in another repository (SPEC §4.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DecisionItem {
    /// The decision id.
    pub id: String,
    /// Its title.
    pub title: String,
    /// Its status.
    pub status: String,
    /// The first commit of the range that added it, or null (SPEC §4.1).
    pub commit: Option<ObjectId>,
}

/// A file added under a migrations folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MigrationItem {
    /// The repository-relative path.
    pub path: String,
    /// The first commit of the range that added it, or null (SPEC §4.1).
    pub commit: Option<ObjectId>,
}

/// How oasdiff rates a change.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    /// oasdiff's `ERR`.
    Error,
    /// oasdiff's `WARN`.
    Warning,
    /// oasdiff's `INFO`.
    Info,
}

/// An API contract change between the two refs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ContractItem {
    /// The oasdiff rule id, or arz's `spec-added` or `spec-removed`.
    pub id: String,
    /// `breaking` for oasdiff's `ERR` and `WARN`, `compatible` for `INFO`.
    pub impact: Impact,
    /// The level oasdiff reports.
    pub level: Level,
    /// The operation, for example `GET /v1/items`, or null.
    pub operation: Option<String>,
    /// oasdiff's text, or arz's for an added or removed spec.
    pub text: String,
    /// The commits of the range that changed the file, in byte order.
    pub commits: Vec<ObjectId>,
    /// The spec the change came from: the file stem of its `OpenAPI` file. Absent from facts
    /// written before arz compared several files per component.
    #[serde(default)]
    pub spec: Option<String>,
}

/// What consumers must do, from a path hint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ConsumerItem {
    /// The hint's name; `contract` and `migrations` for the implicit hints.
    pub hint: String,
    /// What to do.
    pub action: String,
    /// The audiences the hint is for.
    pub audiences: Vec<String>,
    /// The changed paths that matched, in byte order.
    pub paths: Vec<String>,
    /// The commits that changed them, in byte order.
    pub commits: Vec<ObjectId>,
}

/// A facts file that cannot be read: not JSON, not the schema, or another schema version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FactsInvalid(pub String);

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

    /// Reads a facts file of this schema version. Fields this version does not know are
    /// ignored (SPEC §4.2, versioning rule).
    ///
    /// # Errors
    ///
    /// Text that is not JSON, a `schema_version` other than [`SCHEMA_VERSION`] (the message
    /// names both), a document that does not match the schema, or an unavailable kind with
    /// items.
    pub fn parse(text: &str) -> Result<Self, FactsInvalid> {
        let document: serde_json::Value = serde_json::from_str(text)
            .map_err(|error| FactsInvalid(format!("the facts file is not JSON: {error}")))?;
        match document.get("schema_version") {
            None => {
                return Err(FactsInvalid(
                    "the facts file has no schema_version".to_owned(),
                ));
            }
            Some(found) if found.as_u64() == Some(u64::from(SCHEMA_VERSION)) => {}
            Some(found) if found.is_u64() => {
                return Err(FactsInvalid(format!(
                    "the facts file has schema version {found}, and this arz reads version {SCHEMA_VERSION} only; write it again with this arz"
                )));
            }
            Some(found) => {
                return Err(FactsInvalid(format!(
                    "the facts file's schema_version is {found}, not a whole number"
                )));
            }
        }
        let facts: Self = serde_json::from_str(text).map_err(|error| {
            FactsInvalid(format!(
                "the facts file does not match schema version {SCHEMA_VERSION}: {error}"
            ))
        })?;
        if let Some(kind) = facts.kinds.unavailable_with_items() {
            return Err(FactsInvalid(format!(
                "kind {kind} is unavailable but lists items"
            )));
        }
        match facts
            .kinds
            .commits
            .items
            .iter()
            .find(|item| !is_utc_time(&item.committed_at))
        {
            Some(item) => Err(FactsInvalid(format!(
                "commit {} has committed_at {:?}, not a UTC time like 2026-12-04T10:15:00Z",
                item.id, item.committed_at
            ))),
            None => match &facts.board {
                Some(board) if !is_utc_time(&board.committed_at) => Err(FactsInvalid(format!(
                    "board.committed_at is {:?}, not a UTC time like 2026-12-04T10:15:00Z",
                    board.committed_at
                ))),
                _ => Ok(facts),
            },
        }
    }

    /// The JSON Schema (draft 2020-12) of this schema version, as `arz schema` prints it: two
    /// spaces, `\n` and a final newline.
    ///
    /// # Errors
    ///
    /// Never for these types; the error is serde's.
    pub fn json_schema() -> Result<String, serde_json::Error> {
        let schema = schemars::generate::SchemaSettings::draft2020_12()
            .with_transform(schemars::transform::RecursiveTransform(as_written))
            .into_generator()
            .into_root_schema_for::<Self>();
        serde_json::to_string_pretty(&schema).map(|json| json + "\n")
    }
}

/// Whether `text` is a UTC time as the facts write it: `YYYY-MM-DDTHH:MM:SSZ`.
fn is_utc_time(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 20
        && bytes.iter().enumerate().all(|(index, byte)| match index {
            4 | 7 => *byte == b'-',
            10 => *byte == b'T',
            13 | 16 => *byte == b':',
            19 => *byte == b'Z',
            _ => byte.is_ascii_digit(),
        })
}

/// Makes the schema describe exactly what arz writes: every field of an object is present (a
/// field that may be null is written as null, never left out) unless it has a default, and an
/// unavailable kind has no items, as [`Facts::parse`] requires.
fn as_written(schema: &mut schemars::Schema) {
    let Some(object) = schema.as_object_mut() else {
        return;
    };
    let unavailable = object
        .get("properties")
        .and_then(|properties| properties.get("status"))
        .and_then(|status| status.get("const"))
        .is_some_and(|value| value == "unavailable");
    if let (true, Some(serde_json::Value::Object(properties))) =
        (unavailable, object.get_mut("properties"))
    {
        properties.insert("items".to_owned(), serde_json::json!({ "maxItems": 0 }));
    }
    let names: Option<Vec<serde_json::Value>> = object
        .get("properties")
        .and_then(serde_json::Value::as_object)
        .map(|properties| {
            // A field with a default may be left out: that is how a later optional field joins
            // version 1 without making earlier files invalid (SPEC §4.2, versioning rule).
            properties
                .iter()
                .filter(|(_, property)| property.get("default").is_none())
                .map(|(name, _)| serde_json::Value::String(name.clone()))
                .collect()
        });
    if let Some(names) = names {
        object.insert("required".to_owned(), serde_json::Value::Array(names));
    }
}

impl Kinds {
    /// The name, availability and item count of every kind, in the order of SPEC §4.2.
    #[must_use]
    pub fn summary(&self) -> [(&'static str, Availability, usize); 6] {
        [
            (
                "commits",
                self.commits.availability,
                self.commits.items.len(),
            ),
            ("tasks", self.tasks.availability, self.tasks.items.len()),
            (
                "decisions",
                self.decisions.availability,
                self.decisions.items.len(),
            ),
            (
                "migrations",
                self.migrations.availability,
                self.migrations.items.len(),
            ),
            (
                "contract",
                self.contract.availability,
                self.contract.items.len(),
            ),
            (
                "consumers",
                self.consumers.availability,
                self.consumers.items.len(),
            ),
        ]
    }

    fn unavailable_with_items(&self) -> Option<&'static str> {
        self.summary()
            .into_iter()
            .find(|(_, availability, count)| {
                matches!(availability, Availability::Unavailable { .. }) && *count > 0
            })
            .map(|(name, _, _)| name)
    }
}

/// The canonical order of task and decision ids: the prefix by bytes, then the number after the
/// last `-` numerically, so `ARZ-2` comes before `ARZ-10`; a subtask's dotted number part by
/// part, so `ARZ-3` < `ARZ-3.1` < `ARZ-3.2` < `ARZ-10`. An id without a number after a `-`
/// sorts by its bytes.
#[must_use]
pub fn id_order(a: &str, b: &str) -> Ordering {
    fn split(id: &str) -> (&str, Option<Vec<u64>>) {
        id.rsplit_once('-')
            .and_then(|(prefix, number)| {
                number
                    .split('.')
                    .map(|part| part.parse().ok())
                    .collect::<Option<Vec<u64>>>()
                    .map(|number| (prefix, Some(number)))
            })
            .unwrap_or((id, None))
    }
    let (a_prefix, a_number) = split(a);
    let (b_prefix, b_number) = split(b);
    a_prefix
        .cmp(b_prefix)
        .then(a_number.cmp(&b_number))
        .then_with(|| a.cmp(b))
}

/// The commit items for `objects`, in canonical order: committer time, then id. Each commit
/// takes its group from `groups` (a commit git-cliff skipped has none) and is `pushed` when it is
/// in `pushed`, otherwise `committed`. Its `tasks` are the ids its message names on `board`; no
/// message is searched without a board (SPEC §4.1).
///
/// # Errors
///
/// A committer time RFC 3339 cannot write.
pub fn commit_items(
    objects: Vec<CommitObject>,
    groups: &BTreeMap<ObjectId, Option<String>>,
    pushed: &BTreeSet<ObjectId>,
    board: Option<&BoardSnapshot>,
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
            let tasks = board.map_or_else(Vec::new, |board| board.task_ids_in(&message));
            let parsed = conventional::parse(&message);
            let body = conventional::body(&message).as_deref().map(clean);
            let subject = message.lines().next().unwrap_or_default().trim_end();
            let group = groups.get(&object.id).cloned().flatten();
            let delivery = if pushed.contains(&object.id) {
                Delivery::Pushed
            } else {
                Delivery::Committed
            };
            Ok(match parsed {
                Some(parsed) => CommitItem {
                    id: object.id,
                    committed_at,
                    kind: Some(clean(&parsed.kind)),
                    scope: parsed.scope.as_deref().map(clean),
                    breaking: parsed.breaking,
                    summary: clean(&parsed.description),
                    body,
                    breaking_note: parsed.breaking_note.as_deref().map(clean),
                    group,
                    tasks,
                    delivery,
                },
                None => CommitItem {
                    id: object.id,
                    committed_at,
                    kind: None,
                    scope: None,
                    breaking: false,
                    summary: clean(subject),
                    body,
                    breaking_note: None,
                    group,
                    tasks,
                    delivery,
                },
            })
        })
        .collect()
}

impl RangeFacts {
    /// The range part of the facts: each end as it was given (the flag value or the tag name)
    /// and how it was found, and the configured `pushed` ref, if any, with its commit.
    #[must_use]
    pub fn from_refs(
        range: &Range,
        from: (&str, Source),
        to: (&str, Source),
        pushed: Option<(&str, ObjectId)>,
    ) -> Self {
        Self {
            from: End {
                reference: untrusted_text(from.0.as_bytes()),
                commit: range.from.clone(),
                source: from.1,
            },
            to: End {
                reference: untrusted_text(to.0.as_bytes()),
                commit: range.to.clone(),
                source: to.1,
            },
            shape: range.shape,
            merge_base: range.merge_base.clone(),
            dropped: range.dropped,
            environment: None,
            pushed: pushed.map(|(reference, commit)| PushedFacts {
                reference: untrusted_text(reference.as_bytes()),
                commit,
            }),
        }
    }
}

/// The `tools` map: the pinned version of each tool that ran (SPEC §4.2).
#[must_use]
pub fn tools(cliff_ran: bool, oasdiff_ran: bool) -> BTreeMap<String, String> {
    [
        (cliff_ran, "git-cliff", cliff::VERSION),
        (oasdiff_ran, "oasdiff", crate::contract::OASDIFF_VERSION),
    ]
    .into_iter()
    .filter(|(ran, _, _)| *ran)
    .map(|(_, tool, version)| (tool.to_owned(), version.to_owned()))
    .collect()
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;
    use std::collections::{BTreeMap, BTreeSet};

    use proptest::prelude::*;
    use proptest::strategy::ValueTree;

    use super::{Facts, commit_items, id_order};
    use crate::arbitrary;
    use crate::git_output::CommitObject;
    use crate::{Delivery, ObjectId};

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
        let items = commit_items(objects, &groups, &BTreeSet::new(), None).unwrap();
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
        // ARZ-44 AC #1: the body, cleaned like the summary, or null.
        assert_eq!(items[0].body.as_deref(), Some("body"));
        assert_eq!(items[1].body, None);
        assert_eq!(items[2].body, None);
    }

    // ARZ-44 AC #1: the body keeps its newlines, loses control characters and trailers.
    #[test]
    fn a_commit_body_is_cleaned_and_keeps_its_lines() {
        let message = "feat: a\n\nfirst\u{7} line\n\nsecond [ARZ-1]\n# not a heading\n\nCo-Authored-By: X <x@e.test>\n";
        let items = commit_items(
            vec![object(1, 10, message)],
            &BTreeMap::new(),
            &BTreeSet::new(),
            None,
        )
        .unwrap();
        assert_eq!(
            items[0].body.as_deref(),
            Some("first\u{FFFD} line\n\nsecond [ARZ-1]\n# not a heading")
        );
    }

    // ARZ-45 AC #3: contract_changes is optional, so a facts file written before it still reads.
    #[test]
    fn a_facts_file_without_contract_changes_still_reads() {
        let mut runner = proptest::test_runner::TestRunner::deterministic();
        let mut facts = arbitrary::facts().new_tree(&mut runner).unwrap().current();
        let mut json: serde_json::Value = serde_json::from_str(&facts.to_json().unwrap()).unwrap();
        json.as_object_mut().unwrap().remove("contract_changes");
        let read = Facts::parse(&json.to_string()).unwrap();
        facts.contract_changes = None;
        assert_eq!(read, facts);
    }

    // ARZ-44 AC #1: body is optional, so a facts file written before it still reads.
    #[test]
    fn a_facts_file_without_commit_bodies_still_reads() {
        let mut runner = proptest::test_runner::TestRunner::deterministic();
        let mut facts = arbitrary::facts().new_tree(&mut runner).unwrap().current();
        let mut json: serde_json::Value = serde_json::from_str(&facts.to_json().unwrap()).unwrap();
        for item in json["kinds"]["commits"]["items"].as_array_mut().unwrap() {
            item.as_object_mut().unwrap().remove("body");
        }
        let read = Facts::parse(&json.to_string()).unwrap();
        facts
            .kinds
            .commits
            .items
            .iter_mut()
            .for_each(|item| item.body = None);
        assert_eq!(read, facts);
    }

    #[test]
    fn a_commit_is_pushed_only_when_the_pushed_ref_reaches_it() {
        let objects = vec![object(1, 10, "feat: a\n"), object(2, 20, "feat: b\n")];
        let pushed = BTreeSet::from([id(1)]);
        let items = commit_items(objects, &BTreeMap::new(), &pushed, None).unwrap();
        let delivery: Vec<_> = items.iter().map(|item| item.delivery).collect();
        assert_eq!(delivery, [Delivery::Pushed, Delivery::Committed]);
        assert!(items.iter().all(|item| item.tasks.is_empty()));
    }

    #[test]
    fn ids_order_by_prefix_then_number() {
        let mut ids = vec![
            "ARZ-10",
            "ARZ-2",
            "ABC-3",
            "ARZ-2.10",
            "ARZ-1",
            "ARZ-2.2",
            "decision-12",
            "decision-2",
        ];
        ids.sort_by(|a, b| id_order(a, b));
        assert_eq!(
            ids,
            [
                "ABC-3",
                "ARZ-1",
                "ARZ-2",
                "ARZ-2.2",
                "ARZ-2.10",
                "ARZ-10",
                "decision-2",
                "decision-12"
            ]
        );
        assert_eq!(id_order("x", "x"), Ordering::Equal);
    }

    #[test]
    fn another_schema_version_names_both_versions() {
        let error = Facts::parse(r#"{"schema_version": 2}"#).unwrap_err();
        assert!(error.0.contains("schema version 2"), "{}", error.0);
        assert!(error.0.contains("version 1"), "{}", error.0);
    }

    proptest! {
        // AC #2: parse(print(f)) = f.
        #[test]
        fn facts_round_trip_through_their_json(facts in arbitrary::facts()) {
            let json = facts.to_json().unwrap();
            prop_assert_eq!(Facts::parse(&json).unwrap(), facts);
        }

        #[test]
        fn printing_ends_with_one_newline_and_uses_no_carriage_return(facts in arbitrary::facts()) {
            let json = facts.to_json().unwrap();
            let well_formed = json.ends_with("}\n") && !json.contains('\r');
            prop_assert!(well_formed);
        }
    }

    #[test]
    fn an_unavailable_kind_with_items_is_invalid() {
        let mut runner = proptest::test_runner::TestRunner::deterministic();
        let facts = arbitrary::facts().new_tree(&mut runner).unwrap().current();
        let mut value: serde_json::Value = serde_json::from_str(&facts.to_json().unwrap()).unwrap();
        value["kinds"]["tasks"] = serde_json::json!({
            "status": "unavailable",
            "reason": "not-configured",
            "items": [{"id": "ARZ-1", "title": null, "status": null, "final_summary": null, "commits": [], "on_board": false}]
        });
        let error = Facts::parse(&value.to_string()).unwrap_err();
        assert!(error.0.contains("tasks is unavailable"), "{}", error.0);
    }

    #[test]
    fn unknown_fields_are_ignored_and_malformed_ids_rejected() {
        let mut runner = proptest::test_runner::TestRunner::deterministic();
        let facts = arbitrary::facts().new_tree(&mut runner).unwrap().current();
        let mut value: serde_json::Value = serde_json::from_str(&facts.to_json().unwrap()).unwrap();
        value["a_later_optional_field"] = serde_json::json!(true);
        assert_eq!(Facts::parse(&value.to_string()).unwrap(), facts);
        value["cliff"]["blob"] = serde_json::json!("ABC");
        assert!(
            Facts::parse(&value.to_string())
                .unwrap_err()
                .0
                .contains("object id")
        );
    }

    #[test]
    fn an_unavailable_kind_is_written_with_its_reason_before_its_items() {
        let kind: super::Kind<super::TaskItem> =
            super::Kind::unavailable(super::Reason::NotConfigured);
        assert_eq!(
            serde_json::to_string(&kind).unwrap(),
            r#"{"status":"unavailable","reason":"not-configured","items":[]}"#
        );
        let produced: super::Kind<super::TaskItem> = super::Kind::produced(Vec::new());
        assert_eq!(
            serde_json::to_string(&produced).unwrap(),
            r#"{"status":"produced","items":[]}"#
        );
    }

    #[test]
    fn the_schema_is_draft_2020_12_and_pins_the_version() {
        let schema: serde_json::Value =
            serde_json::from_str(&Facts::json_schema().unwrap()).unwrap();
        assert_eq!(
            schema["$schema"],
            "https://json-schema.org/draft/2020-12/schema"
        );
        assert_eq!(schema["properties"]["schema_version"]["minimum"], 1);
        assert_eq!(schema["properties"]["schema_version"]["maximum"], 1);
        let required: Vec<&str> = schema["required"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        for field in [
            "schema_version",
            "component",
            "range",
            "config",
            "cliff",
            "board",
            "tools",
            "kinds",
        ] {
            assert!(
                required.contains(&field),
                "{field} not required: {required:?}"
            );
        }
        let unavailable = &schema["$defs"]["KindOfTaskItem"]["oneOf"][1];
        assert_eq!(unavailable["properties"]["status"]["const"], "unavailable");
        assert_eq!(unavailable["properties"]["items"]["maxItems"], 0);
        assert!(!Facts::json_schema().unwrap().contains("```"));
    }

    #[test]
    fn a_commit_time_that_is_not_utc_is_invalid() {
        let mut runner = proptest::test_runner::TestRunner::deterministic();
        let mut facts = arbitrary::facts().new_tree(&mut runner).unwrap().current();
        facts.kinds.commits = super::Kind::produced(vec![
            arbitrary::commit().new_tree(&mut runner).unwrap().current(),
        ]);
        let mut value: serde_json::Value = serde_json::from_str(&facts.to_json().unwrap()).unwrap();
        value["kinds"]["commits"]["items"][0]["committed_at"] =
            serde_json::json!("2026-01-01T00:00:00+13:45");
        let error = Facts::parse(&value.to_string()).unwrap_err();
        assert!(error.0.contains("not a UTC time"), "{}", error.0);
    }

    #[test]
    fn a_version_that_is_not_a_whole_number_says_so() {
        let error = Facts::parse(r#"{"schema_version": 1.5}"#).unwrap_err();
        assert!(error.0.contains("not a whole number"), "{}", error.0);
    }

    #[test]
    fn a_file_without_a_version_or_not_json_is_invalid() {
        assert!(
            Facts::parse("{}")
                .unwrap_err()
                .0
                .contains("no schema_version")
        );
        assert!(Facts::parse("nope").unwrap_err().0.contains("not JSON"));
    }
}
