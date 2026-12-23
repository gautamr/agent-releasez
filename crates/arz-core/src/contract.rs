//! API contract changes: oasdiff's changelog read into facts (SPEC §4.1), and the impact of a
//! change on its consumers.

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::ObjectId;
use crate::component::{CommitSet, PathPrefix, RepoPath, is_relative_path};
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

/// The largest contract changes file arz reads, in bytes (ARZ-45).
pub const MAX_CHANGES_FILE_BYTES: usize = 1 << 20;

/// The most changes a contract changes file may hold (ARZ-45).
pub const MAX_FILE_CHANGES: usize = 1000;

/// The keys of a change in a contract changes file.
const FILE_CHANGE_KEYS: [&str; 7] = [
    "id",
    "impact",
    "level",
    "operation",
    "text",
    "spec",
    "paths",
];

/// One change of a committed contract changes file, checked, before the commits that made it
/// are known (SPEC §4.1, ARZ-45).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileChange {
    /// The rule id.
    pub id: String,
    /// Breaking or compatible, agreeing with `level`.
    pub impact: Impact,
    /// The level.
    pub level: Level,
    /// The operation, for example `GET /v1/items`, or `None`.
    pub operation: Option<String>,
    /// One line of text.
    pub text: String,
    /// The spec name.
    pub spec: String,
    /// The files whose commits the change cites; empty for the changes file itself.
    pub paths: BTreeSet<String>,
}

/// Reads a committed contract changes file, `{"changes": [...]}`: each change has an `id` and a
/// `spec` (letters, digits, `.`, `_` and `-`, at most 100), an `impact` (`breaking` or
/// `compatible`) that agrees with its `level` (`error`, `warning` or `info`) as for oasdiff, an
/// `operation` (null, or one line of at most 200 characters), a `text` (one line of at most 1000
/// characters) and optional `paths`, repository-relative files inside `within`. The file is
/// repository content: an error names the item by index (and its id when that is well formed) and
/// the rule it breaks, in arz's own words, never repeating a value from the file.
///
/// # Errors
///
/// The bytes are larger than [`MAX_CHANGES_FILE_BYTES`], are not that shape, or hold more than
/// [`MAX_FILE_CHANGES`] changes.
pub fn parse_changes_file(
    bytes: &[u8],
    within: &PathPrefix,
) -> Result<Vec<FileChange>, Unreadable> {
    if bytes.len() > MAX_CHANGES_FILE_BYTES {
        return Err(Unreadable(format!(
            "it is larger than {MAX_CHANGES_FILE_BYTES} bytes"
        )));
    }
    let document: serde_json::Value = serde_json::from_slice(bytes).map_err(|error| {
        Unreadable(format!(
            "it is not JSON (line {}, column {})",
            error.line(),
            error.column()
        ))
    })?;
    let listed = document
        .as_object()
        .filter(|object| object.len() == 1)
        .and_then(|object| object.get("changes"))
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| {
            Unreadable("it must be an object with one key, \"changes\", a list".to_owned())
        })?;
    if listed.len() > MAX_FILE_CHANGES {
        return Err(Unreadable(format!(
            "it holds more than {MAX_FILE_CHANGES} changes"
        )));
    }
    listed
        .iter()
        .enumerate()
        .map(|(at, value)| file_change(at, value, within))
        .collect()
}

/// One change of the file, checked.
fn file_change(
    at: usize,
    value: &serde_json::Value,
    within: &PathPrefix,
) -> Result<FileChange, Unreadable> {
    let id = value.get("id").and_then(serde_json::Value::as_str);
    let named = id
        .filter(|id| is_name(id))
        .map_or_else(String::new, |id| format!(" ({id:?})"));
    let problem = |what: &str| Unreadable(format!("changes[{at}]{named}: {what}"));
    let object = value
        .as_object()
        .ok_or_else(|| problem("each change must be an object"))?;
    if object
        .keys()
        .any(|key| !FILE_CHANGE_KEYS.contains(&key.as_str()))
    {
        return Err(problem(&format!(
            "an unknown key; the keys are {}",
            FILE_CHANGE_KEYS.join(", ")
        )));
    }
    let text_of = |key: &str| -> Result<&str, Unreadable> {
        match object.get(key) {
            None => Err(problem(&format!("{key} is missing"))),
            Some(field) => field
                .as_str()
                .ok_or_else(|| problem(&format!("{key} must be a string"))),
        }
    };
    let id = text_of("id")?;
    let spec = text_of("spec")?;
    if !is_name(id) || !is_name(spec) {
        return Err(problem(
            "id and spec must be 1 to 100 letters, digits, '.', '_' or '-'",
        ));
    }
    let impact = match text_of("impact")? {
        "breaking" => Impact::Breaking,
        "compatible" => Impact::Compatible,
        _ => return Err(problem("impact must be breaking or compatible")),
    };
    let level = match text_of("level")? {
        "error" => Level::Error,
        "warning" => Level::Warning,
        "info" => Level::Info,
        _ => return Err(problem("level must be error, warning or info")),
    };
    if impact != self::impact(level) {
        return Err(problem(&format!(
            "impact {} does not agree with level {}: error and warning are breaking, info is compatible",
            impact_name(impact),
            level_name(level)
        )));
    }
    let text = text_of("text")?;
    if !is_line(text, 1000) {
        return Err(problem("text must be one line of 1 to 1000 characters"));
    }
    let operation = match object.get("operation") {
        None | Some(serde_json::Value::Null) => None,
        Some(serde_json::Value::String(operation)) if is_line(operation, 200) => {
            Some(clean(operation.trim()))
        }
        Some(_) => {
            return Err(problem(
                "operation must be null or one line of 1 to 200 characters",
            ));
        }
    };
    let paths = match object.get("paths") {
        None => BTreeSet::new(),
        Some(serde_json::Value::Array(paths)) => paths
            .iter()
            .enumerate()
            .map(|(index, path)| {
                path.as_str()
                    .filter(|path| {
                        is_relative_path(path)
                            && within.takes(&BTreeSet::from([RepoPath::new(
                                path.as_bytes().to_vec(),
                            )]))
                    })
                    .map(str::to_owned)
                    .ok_or_else(|| {
                        problem(&format!(
                            "paths[{index}] must be a repository-relative file inside the component's path"
                        ))
                    })
            })
            .collect::<Result<_, _>>()?,
        Some(_) => return Err(problem("paths must be a list of files")),
    };
    Ok(FileChange {
        id: id.to_owned(),
        impact,
        level,
        operation,
        text: clean(text),
        spec: spec.to_owned(),
        paths,
    })
}

/// A name in a contract changes file: 1 to 100 letters, digits, `.`, `_` or `-`.
fn is_name(text: &str) -> bool {
    (1..=100).contains(&text.len())
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// One line of at most `max` characters, with no control character, that is not blank.
fn is_line(text: &str, max: usize) -> bool {
    !text.trim().is_empty() && text.chars().count() <= max && !text.chars().any(char::is_control)
}

/// The contract items of a contract changes file at `file`: each change cites the commits of
/// `changed` that changed a file in its `paths`, or `file` itself when it names none.
#[must_use]
pub fn cite_file_changes(
    listed: Vec<FileChange>,
    file: &str,
    changed: &CommitSet,
) -> Vec<ContractItem> {
    in_order(
        listed
            .into_iter()
            .map(|change| {
                let files = if change.paths.is_empty() {
                    BTreeSet::from([file.to_owned()])
                } else {
                    change.paths
                };
                ContractItem {
                    id: change.id,
                    impact: change.impact,
                    level: change.level,
                    operation: change.operation,
                    text: change.text,
                    commits: commits_changing(changed, &files),
                    spec: Some(change.spec),
                }
            })
            .collect(),
    )
}

const fn impact_name(impact: Impact) -> &'static str {
    match impact {
        Impact::Breaking => "breaking",
        Impact::Compatible => "compatible",
    }
}

const fn level_name(level: Level) -> &'static str {
    match level {
        Level::Error => "error",
        Level::Warning => "warning",
        Level::Info => "info",
    }
}

/// The end of a range whose `OpenAPI` file oasdiff could not load.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailedEnd {
    /// The first end, oasdiff's base.
    Base,
    /// The second end, oasdiff's revision.
    Revision,
}

/// Which end oasdiff could not load, read from its standard error, or `None` when it failed
/// for another reason (an external reference refused, say).
#[must_use]
pub fn failed_end(stderr: &[u8]) -> Option<FailedEnd> {
    let starts = |prefix: &[u8]| stderr.trim_ascii_start().starts_with(prefix);
    if starts(b"Error: failed to load base spec from ") {
        Some(FailedEnd::Base)
    } else if starts(b"Error: failed to load revision spec from ") {
        Some(FailedEnd::Revision)
    } else {
        None
    }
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

/// The rule id arz gives an `OpenAPI` file that is at the second end of a range only.
pub const SPEC_ADDED: &str = "spec-added";

/// The rule id arz gives an `OpenAPI` file that is at the first end of a range only.
pub const SPEC_REMOVED: &str = "spec-removed";

/// The spec name of an `OpenAPI` file: its file stem, the last segment without its last
/// extension.
///
/// ```
/// use arz_core::contract::spec_name;
///
/// assert_eq!(spec_name("api/admin.json"), "admin");
/// assert_eq!(spec_name("v2.openapi.yaml"), "v2.openapi");
/// assert_eq!(spec_name("api/openapi"), "openapi");
/// ```
#[must_use]
pub fn spec_name(path: &str) -> &str {
    let file = path.rsplit_once('/').map_or(path, |(_, file)| file);
    match file.rsplit_once('.') {
        Some((stem, _)) if !stem.is_empty() => stem,
        _ => file,
    }
}

/// Which end of the range an `OpenAPI` file is at, when it is at one end only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OneEnd {
    /// Only at the second end: the range added it.
    Added,
    /// Only at the first end: the range removed it.
    Removed,
}

/// The ids of the commits of `changed` that changed one of `files`.
fn commits_changing(changed: &CommitSet, files: &BTreeSet<String>) -> Vec<ObjectId> {
    changed
        .iter()
        .filter(|(_, paths)| {
            paths
                .iter()
                .any(|path| files.iter().any(|file| file.as_bytes() == path.as_bytes()))
        })
        .map(|(id, _)| id.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// The contract items of `reported`, oasdiff's changes to the `OpenAPI` file `openapi`, each
/// naming its spec and citing the commits of `changed` (the range's commits with the files
/// each changes) that changed a file the change was found in, or `openapi` when oasdiff named
/// none. Put the items of every file through [`in_order`].
#[must_use]
pub fn items(reported: Vec<Change>, openapi: &str, changed: &CommitSet) -> Vec<ContractItem> {
    reported
        .into_iter()
        .map(|change| {
            let files = if change.sources.is_empty() {
                BTreeSet::from([openapi.to_owned()])
            } else {
                change.sources
            };
            ContractItem {
                id: change.id,
                impact: impact(change.level),
                level: change.level,
                operation: change.operation,
                text: change.text,
                commits: commits_changing(changed, &files),
                spec: Some(clean(spec_name(openapi))),
            }
        })
        .collect()
}

/// The item of an `OpenAPI` file at one end of the range only: an added spec is compatible
/// (`info`); a removed one is breaking (`error`), as its consumers lose the whole API. It
/// cites the commits of `changed` that changed the file.
#[must_use]
pub fn one_end_item(openapi: &str, end: OneEnd, changed: &CommitSet) -> ContractItem {
    let (id, level, verb) = match end {
        OneEnd::Added => (SPEC_ADDED, Level::Info, "added"),
        OneEnd::Removed => (SPEC_REMOVED, Level::Error, "removed"),
    };
    ContractItem {
        id: id.to_owned(),
        impact: impact(level),
        level,
        operation: None,
        text: format!("the OpenAPI file {} was {verb}", clean(openapi)),
        commits: commits_changing(changed, &BTreeSet::from([openapi.to_owned()])),
        spec: Some(clean(spec_name(openapi))),
    }
}

/// The contract items of every spec in canonical order: operation, id, text and spec, as SPEC
/// §4.2 orders them; level and commits break the remaining ties, so the order never depends on
/// oasdiff's or on the order the files are configured in.
#[must_use]
pub fn in_order(mut items: Vec<ContractItem>) -> Vec<ContractItem> {
    items.sort_by(|a, b| {
        (&a.operation, &a.id, &a.text, &a.spec, a.level, &a.commits).cmp(&(
            &b.operation,
            &b.id,
            &b.text,
            &b.spec,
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

    use super::{
        Change, FailedEnd, Impact, MAX_CHANGES_FILE_BYTES, MAX_FILE_CHANGES, OneEnd, SPEC_ADDED,
        SPEC_REMOVED, changes, cite_file_changes, failed_end, impact, in_order, is_pinned_oasdiff,
        items, one_end_item, parse_changes_file, spec_name,
    };
    use crate::ObjectId;
    use crate::component::{CommitSet, PathPrefix, RepoPath};
    use crate::facts::Level;
    use crate::laws;

    const A: &str = "1111111111111111111111111111111111111111";
    const B: &str = "2222222222222222222222222222222222222222";

    fn id(hex: &str) -> ObjectId {
        ObjectId::parse(hex).unwrap()
    }

    // ARZ-45 AC #1 and #2: a committed changes file gives contract items, each citing the
    // commits that changed the files it names, or the changes file itself.
    #[test]
    fn a_changes_file_gives_items_citing_the_commits_of_their_files() {
        let changed = CommitSet::from([
            (
                id(A),
                BTreeSet::from([RepoPath::new(b"api/changes.json".to_vec())]),
            ),
            (
                id(B),
                BTreeSet::from([RepoPath::new(b"src/routes.ts".to_vec())]),
            ),
        ]);
        let bytes = br#"{"changes": [
          {"id": "endpoint-added", "impact": "compatible", "level": "info", "operation": "POST /v1/items", "text": "endpoint added", "spec": "public"},
          {"id": "api-path-removed", "impact": "breaking", "level": "error", "operation": null, "text": "removed\u202ex", "spec": "public", "paths": ["src/routes.ts"]}
        ]}"#;
        let parsed = parse_changes_file(bytes, &PathPrefix::whole_repository()).unwrap();
        let read = cite_file_changes(parsed, "api/changes.json", &changed);
        assert_eq!(read.len(), 2);
        assert_eq!(read[0].operation, None);
        assert_eq!(read[0].id, "api-path-removed");
        assert_eq!(read[0].impact, Impact::Breaking);
        assert_eq!(read[0].text, "removed\u{FFFD}x");
        assert_eq!(read[0].commits, [id(B)]);
        assert_eq!(read[0].spec.as_deref(), Some("public"));
        assert_eq!(read[1].operation.as_deref(), Some("POST /v1/items"));
        assert_eq!(read[1].commits, [id(A)]);
        let empty = parse_changes_file(br#"{"changes": []}"#, &PathPrefix::whole_repository());
        assert_eq!(empty.unwrap(), []);
    }

    // ARZ-45 AC #1 and its reviews: a file that breaks the shape is refused, naming the item in
    // arz's own words; no value from the file reaches the message, even one built to look like
    // serde's.
    #[test]
    fn a_changes_file_that_breaks_the_shape_names_the_item() {
        let item = |fields: &str| {
            format!(
                r#"{{"changes": [{{"id": "x", "impact": "breaking", "level": "error", "operation": null, "text": "t", "spec": "s"}}, {{{fields}}}]}}"#
            )
        };
        let full = r#""id": "y-1", "impact": "breaking", "level": "error", "operation": null, "text": "t", "spec": "s""#;
        let escape = "\\u001b]8;;leak-me\\u0007\\n::error::leak-me";
        let api = PathPrefix::parse("api").unwrap();
        for (bytes, expected) in [
            ("not json".to_owned(), "not JSON"),
            (r#"{"changes": [], "more": 1}"#.to_owned(), "one key"),
            ("[]".to_owned(), "one key"),
            (
                item(&format!(r#"{full}, "extra, expected {escape}": 1"#)),
                r#"changes[1] ("y-1"): an unknown key; the keys are id,"#,
            ),
            (
                item(&full.replace(r#""breaking""#, &format!(r#""x, expected {escape}""#))),
                r#"changes[1] ("y-1"): impact must be breaking or compatible"#,
            ),
            (
                item(&full.replace(r#""error""#, r#""info""#)),
                "impact breaking does not agree with level info",
            ),
            (
                item(&full.replace(r#""t""#, r#"" ""#)),
                "text must be one line",
            ),
            (
                item(&full.replace(r#""t""#, &format!(r#""{escape}""#))),
                "text must be one line",
            ),
            (
                item(&full.replace(r#""y-1""#, &format!(r#""{escape}""#))),
                "changes[1]: id and spec must be",
            ),
            (
                item(&full.replace(r#""spec": "s""#, r#""spec": 7"#)),
                r#"changes[1] ("y-1"): spec must be a string"#,
            ),
            (
                item(&full.replace("null", &format!(r#""{escape}""#))),
                "operation must be null or one line",
            ),
            (
                item(&format!(r#"{full}, "paths": ["/etc/leak-me"]"#)),
                "paths[0] must be a repository-relative file",
            ),
            (
                item(&format!(r#"{full}, "paths": ["web/leak-me.ts"]"#)),
                "inside the component's path",
            ),
            (
                item(r#""id": "z", "impact": "breaking""#),
                r#"changes[1] ("z"): spec is missing"#,
            ),
        ] {
            let error = parse_changes_file(bytes.as_bytes(), &api).unwrap_err().0;
            assert!(error.contains(expected), "{expected} in {error}");
            assert!(
                !error.contains("leak-me") && !error.contains('\u{1b}'),
                "{error}"
            );
        }
        let many = format!(
            r#"{{"changes": [{}]}}"#,
            vec!["{}"; MAX_FILE_CHANGES + 1].join(",")
        );
        assert!(
            parse_changes_file(many.as_bytes(), &api)
                .unwrap_err()
                .0
                .contains("more than")
        );
        let large = vec![b' '; MAX_CHANGES_FILE_BYTES + 1];
        assert!(
            parse_changes_file(&large, &api)
                .unwrap_err()
                .0
                .contains("larger than")
        );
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
        let listed = in_order(items(
            vec![
                change("b-rule", Some("POST /x"), &[]),
                change("a-rule", Some("GET /x"), &["api/schemas.yaml"]),
                change("c-rule", None, &["elsewhere.yaml"]),
            ],
            "api/openapi.yaml",
            &changed,
        ));
        let order: Vec<&str> = listed.iter().map(|item| item.id.as_str()).collect();
        assert_eq!(order, ["c-rule", "a-rule", "b-rule"]);
        assert_eq!(listed[0].commits, Vec::<ObjectId>::new());
        assert_eq!(listed[1].commits, [id(B)]);
        // No source named: the commits that changed the OpenAPI file itself.
        assert_eq!(listed[2].commits, [id(A)]);
        assert!(
            listed
                .iter()
                .all(|item| item.spec.as_deref() == Some("openapi"))
        );
    }

    // ARZ-28 AC #2: the same change in two specs is two items, ordered by spec after operation,
    // id and text, whatever order the files are configured in.
    #[test]
    fn the_same_change_in_two_specs_is_ordered_by_spec() {
        let change = || Change {
            id: "endpoint-added".to_owned(),
            level: Level::Info,
            operation: Some("GET /health".to_owned()),
            text: "endpoint added".to_owned(),
            sources: BTreeSet::new(),
        };
        let changed = CommitSet::new();
        let listed = in_order(
            items(vec![change()], "v2/public.yaml", &changed)
                .into_iter()
                .chain(items(vec![change()], "api/admin.json", &changed))
                .collect(),
        );
        let specs: Vec<Option<&str>> = listed.iter().map(|item| item.spec.as_deref()).collect();
        assert_eq!(specs, [Some("admin"), Some("public")]);
    }

    // ARZ-28 AC #3: a spec at one end only is an added (compatible) or removed (breaking) item
    // citing the commits that changed the file.
    #[test]
    fn a_spec_at_one_end_only_is_added_or_removed() {
        let changed: CommitSet = [
            (
                id(A),
                BTreeSet::from([RepoPath::new(b"api/partner.yaml".to_vec())]),
            ),
            (
                id(B),
                BTreeSet::from([RepoPath::new(b"README.md".to_vec())]),
            ),
        ]
        .into_iter()
        .collect();
        let added = one_end_item("api/partner.yaml", OneEnd::Added, &changed);
        assert_eq!(
            (added.id.as_str(), added.impact, added.level),
            (SPEC_ADDED, Impact::Compatible, Level::Info)
        );
        assert_eq!(added.text, "the OpenAPI file api/partner.yaml was added");
        assert_eq!(added.commits, [id(A)]);
        assert_eq!(added.spec.as_deref(), Some("partner"));
        assert_eq!(added.operation, None);
        let removed = one_end_item("api/old.yaml", OneEnd::Removed, &changed);
        assert_eq!(
            (removed.id.as_str(), removed.impact, removed.level),
            (SPEC_REMOVED, Impact::Breaking, Level::Error)
        );
        assert_eq!(removed.commits, Vec::<ObjectId>::new());
    }

    #[test]
    fn the_spec_name_is_the_file_stem() {
        assert_eq!(spec_name("api/openapi.yaml"), "openapi");
        assert_eq!(spec_name("openapi.json"), "openapi");
        assert_eq!(spec_name("a/b/v2.public.yml"), "v2.public");
        assert_eq!(spec_name("api/.openapi"), ".openapi");
        assert_eq!(spec_name("contract"), "contract");
    }

    #[test]
    fn a_load_failure_names_its_end() {
        assert_eq!(
            failed_end(b"Error: failed to load base spec from \"x:a.yaml\": yaml error"),
            Some(FailedEnd::Base)
        );
        assert_eq!(
            failed_end(b"Error: failed to load revision spec from \"y:a.json\": json error\n"),
            Some(FailedEnd::Revision)
        );
        assert_eq!(failed_end(b"Error: external $ref not allowed"), None);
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
