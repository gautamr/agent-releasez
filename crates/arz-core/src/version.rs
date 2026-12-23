//! The next version of a component (SPEC §2.4): a plain MAJOR.MINOR.PATCH version read from a
//! release tag, the bump that the changes since it call for, and the release they give.
//!
//! Two rules decide the bump. The semver rule reads the Conventional Commits of the component;
//! the contract rule reads the API contract changes. Either way each change asks for a bump, the
//! bump of several changes is the greatest of them, and the changes that asked for it are the
//! ones the release cites.

use std::fmt;

use serde::{Serialize, Serializer};

use crate::ObjectId;
use crate::contract::Impact;
use crate::facts::{CommitItem, ContractItem, Kinds};

/// The most digits a part of a version has, so that a part always fits and one more still does.
const MAX_DIGITS: usize = 9;

/// Why a version, a tags glob or a tag was refused; the message says what to write instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invalid(pub String);

/// A plain version: `MAJOR.MINOR.PATCH`, each part digits without a leading zero. A pre-release
/// or build suffix is not a version of this kind.
///
/// ```
/// use arz_core::version::{Bump, Version};
///
/// let version = Version::parse("0.3.2").unwrap();
/// assert_eq!(version.next(Bump::Major).unwrap().to_string(), "0.4.0");
/// assert!(Version::parse("1.0.0-rc.1").is_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

impl Version {
    /// The version of a component's first release when its configuration sets none: 0.1.0.
    #[must_use]
    pub const fn default_initial() -> Self {
        Self {
            major: 0,
            minor: 1,
            patch: 0,
        }
    }

    /// Reads a version.
    ///
    /// # Errors
    ///
    /// Anything but three dot-separated parts of one to nine digits, without leading zeros.
    pub fn parse(text: &str) -> Result<Self, Invalid> {
        let mut parts = text.split('.');
        let found = (parts.next(), parts.next(), parts.next(), parts.next());
        if let (Some(major), Some(minor), Some(patch), None) = found
            && let (Some(major), Some(minor), Some(patch)) = (part(major), part(minor), part(patch))
        {
            return Ok(Self {
                major,
                minor,
                patch,
            });
        }
        Err(Invalid(format!(
            "{:?} is not a version: write MAJOR.MINOR.PATCH with plain digits (no leading zeros, no suffix, at most {MAX_DIGITS} digits a part), such as 1.4.0",
            crate::untrusted_text(text.as_bytes())
        )))
    }

    /// The version a release tag names: the tag without `prefix`, the literal start of the
    /// component's tags glob (see [`tag_prefix`]).
    ///
    /// # Errors
    ///
    /// A tag that does not start with `prefix` or does not end in a plain version, such as a
    /// pre-release; the message names the tag.
    pub fn of_tag(prefix: &str, tag: &str) -> Result<Self, Invalid> {
        tag.strip_prefix(prefix)
            .and_then(|rest| Self::parse(rest).ok())
            .ok_or_else(|| {
                Invalid(format!(
                    "the release tag {:?} is not {:?} followed by a plain MAJOR.MINOR.PATCH version, so the next version cannot be counted from it; tag releases as {prefix}1.4.0, or narrow the tags glob",
                    crate::untrusted_text(tag.as_bytes()),
                    crate::untrusted_text(prefix.as_bytes())
                ))
            })
    }

    /// The version after this one for `bump`, or `None` when there is nothing to release. A
    /// bump resets the parts below it, and a major bump moves the minor while the major is 0.
    #[must_use]
    pub const fn next(self, bump: Bump) -> Option<Self> {
        // A part has at most nine digits, so adding one cannot reach the limit of its type.
        match (bump, self.major) {
            (Bump::None, _) => None,
            (Bump::Major, 0) | (Bump::Minor, _) => Some(Self {
                minor: self.minor.saturating_add(1),
                patch: 0,
                ..self
            }),
            (Bump::Major, _) => Some(Self {
                major: self.major.saturating_add(1),
                minor: 0,
                patch: 0,
            }),
            (Bump::Patch, _) => Some(Self {
                patch: self.patch.saturating_add(1),
                ..self
            }),
        }
    }
}

fn part(text: &str) -> Option<u32> {
    let plain = !text.is_empty()
        && text.len() <= MAX_DIGITS
        && text.bytes().all(|byte| byte.is_ascii_digit())
        && (text == "0" || !text.starts_with('0'));
    plain.then(|| text.parse().ok()).flatten()
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl Serialize for Version {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

/// The literal start of a tags glob that ends in one star, such as `api-v` of `api-v*`: what
/// the glob matches is that prefix and a version.
///
/// # Errors
///
/// A glob that does not end in `*`, or has another wildcard (`*`, `?`, `[`) or an escape (`\\`)
/// before it, since the version could not be told from the rest of the tag.
///
/// ```
/// use arz_core::version::tag_prefix;
///
/// assert_eq!(tag_prefix("api-v*"), Ok("api-v"));
/// assert!(tag_prefix("api-v[0-9]*").is_err());
/// ```
pub fn tag_prefix(glob: &str) -> Result<&str, Invalid> {
    match glob.strip_suffix('*') {
        Some(prefix) if is_tag_name_start(prefix) => Ok(prefix),
        _ => Err(Invalid(format!(
            "the tags glob {:?} must be a literal prefix and one star, such as \"api-v*\", so that the version is what follows the prefix",
            crate::untrusted_text(glob.as_bytes())
        ))),
    }
}

/// Whether `prefix` can begin a git tag name that CI can pass along as one plain word: ASCII
/// letters, digits, `-`, `_`, `.` and `/`, not starting with `-`, `.` or `/`, with no `..`,
/// `//` or `/.`. A version, digits and dots, then always completes a valid tag name.
fn is_tag_name_start(prefix: &str) -> bool {
    prefix
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '/'))
        && !prefix.starts_with(['-', '.', '/'])
        && !["..", "//", "/."].iter().any(|bad| prefix.contains(bad))
}

/// How far a set of changes moves a version, from nothing to the major part. Merging keeps the
/// greater: one breaking change makes the whole set breaking, and nothing later lowers it
/// (docs/algebra.md).
///
/// ```
/// use arz_core::version::Bump;
///
/// assert_eq!(Bump::Minor.merge(Bump::Patch), Bump::Minor);
/// assert_eq!(Bump::None.merge(Bump::Patch), Bump::Patch);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Bump {
    /// No change: nothing to release.
    #[default]
    None,
    /// The patch part moves.
    Patch,
    /// The minor part moves.
    Minor,
    /// The major part moves; while the major is 0, the minor does.
    Major,
}

impl Bump {
    /// The join of two bumps: the greater.
    ///
    /// Associative, commutative and idempotent, with [`Bump::None`] as the identity, and
    /// monotone.
    #[must_use]
    pub fn merge(self, other: Self) -> Self {
        self.max(other)
    }

    /// The bump as written.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Patch => "patch",
            Self::Minor => "minor",
            Self::Major => "major",
        }
    }
}

/// How a component's next version is decided (`version_rule`, SPEC §3.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum VersionRule {
    /// Conventional Commits: a breaking commit moves the major, a feat the minor, any other
    /// commit the patch.
    #[default]
    Semver,
    /// API contract changes: a breaking one moves the major, a compatible one the patch; commits
    /// without a contract change release nothing.
    Contract,
}

impl VersionRule {
    /// The rule a configuration value names.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "semver" => Some(Self::Semver),
            "contract" => Some(Self::Contract),
            _ => None,
        }
    }

    /// The rule as written.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Semver => "semver",
            Self::Contract => "contract",
        }
    }
}

/// The bump a commit asks for under the semver rule: breaking is major, `feat` is minor, and
/// any other commit, typed or not, is patch.
#[must_use]
pub fn commit_bump(commit: &CommitItem) -> Bump {
    if commit.breaking {
        Bump::Major
    } else if commit.kind.as_deref() == Some("feat") {
        Bump::Minor
    } else {
        Bump::Patch
    }
}

/// The bump a contract change asks for under the contract rule: breaking (oasdiff's `ERR` and
/// `WARN`, and a removed spec) is major, a compatible change is patch.
#[must_use]
pub const fn contract_bump(item: &ContractItem) -> Bump {
    match item.impact {
        Impact::Breaking => Bump::Major,
        Impact::Compatible => Bump::Patch,
    }
}

/// A commit that asked for the bump.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CommitChange {
    /// The commit id.
    pub commit: ObjectId,
    /// Its Conventional Commit type, or null.
    #[serde(rename = "type")]
    pub kind: Option<String>,
    /// Whether it is marked breaking.
    pub breaking: bool,
}

/// A contract change that asked for the bump.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ContractChange {
    /// The spec it came from, or null in facts that name none.
    pub spec: Option<String>,
    /// The oasdiff rule id, or `spec-added` or `spec-removed`.
    pub id: String,
    /// The operation, or null.
    pub operation: Option<String>,
    /// Its impact.
    pub impact: Impact,
    /// The commits that changed the file, in byte order.
    pub commits: Vec<ObjectId>,
}

/// A change a release cites: what decided the bump.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Change {
    /// A commit, under the semver rule.
    Commit(CommitChange),
    /// A contract change, under the contract rule.
    Contract(ContractChange),
}

/// The bump the changes call for and the changes that asked for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    /// The greatest bump any change asked for; [`Bump::None`] when there is none.
    pub bump: Bump,
    /// The changes whose own bump is that one, in the order of the facts.
    pub changes: Vec<Change>,
}

/// Decides the bump under `rule` from the kinds of the facts: the commits for the semver rule,
/// the contract items for the contract rule. A contract kind that is not produced has no items,
/// so the contract rule releases nothing then.
#[must_use]
pub fn decide(rule: VersionRule, kinds: &Kinds) -> Decision {
    match rule {
        VersionRule::Semver => settle(&kinds.commits.items, commit_bump, |commit| {
            Change::Commit(CommitChange {
                commit: commit.id.clone(),
                kind: commit.kind.clone(),
                breaking: commit.breaking,
            })
        }),
        VersionRule::Contract => settle(&kinds.contract.items, contract_bump, |item| {
            Change::Contract(ContractChange {
                spec: item.spec.clone(),
                id: item.id.clone(),
                operation: item.operation.clone(),
                impact: item.impact,
                commits: item.commits.clone(),
            })
        }),
    }
}

fn settle<T>(items: &[T], bump_of: fn(&T) -> Bump, change: fn(&T) -> Change) -> Decision {
    let bump = items.iter().map(bump_of).fold(Bump::None, Bump::merge);
    let changes = items
        .iter()
        .filter(|item| bump != Bump::None && bump_of(item) == bump)
        .map(change)
        .collect();
    Decision { bump, changes }
}

/// The release a tag and commit stand for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Previous {
    /// The release tag.
    pub tag: String,
    /// The commit it names.
    pub commit: ObjectId,
}

/// The next release of a component: the `version` object of the result (SPEC §7.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Release {
    /// The next version.
    pub version: Version,
    /// The tag that would carry it: the tags glob's prefix and the version. arz never creates it.
    pub tag: String,
    /// The release it follows; null for a first release.
    pub from: Option<Previous>,
    /// The commit the release is of.
    pub to: ObjectId,
    /// The rule that decided.
    pub rule: VersionRule,
    /// The bump the changes called for; null for a first release.
    pub bump: Option<Bump>,
    /// The changes that asked for the bump; none for a first release.
    pub changes: Vec<Change>,
}

impl Release {
    /// The release after `previous` of the changes in `kinds`, or `None` when they call for
    /// none.
    ///
    /// # Errors
    ///
    /// `previous.tag` is not `prefix` and a plain version.
    pub fn next(
        prefix: &str,
        rule: VersionRule,
        previous: Previous,
        to: &ObjectId,
        kinds: &Kinds,
    ) -> Result<Option<Self>, Invalid> {
        let current = Version::of_tag(prefix, &previous.tag)?;
        let decision = decide(rule, kinds);
        Ok(current.next(decision.bump).map(|version| Self {
            tag: format!("{prefix}{version}"),
            version,
            from: Some(previous),
            to: to.clone(),
            rule,
            bump: Some(decision.bump),
            changes: decision.changes,
        }))
    }

    /// The first release of a component: its configured initial version.
    #[must_use]
    pub fn first(prefix: &str, rule: VersionRule, initial: Version, to: ObjectId) -> Self {
        Self {
            tag: format!("{prefix}{initial}"),
            version: initial,
            from: None,
            to,
            rule,
            bump: None,
            changes: Vec::new(),
        }
    }

    /// The release as one line for a GitHub notice.
    #[must_use]
    pub fn notice(&self) -> String {
        match (&self.from, self.bump) {
            (Some(previous), Some(bump)) => format!(
                "next release {} (version {}; {} bump by the {} rule; after {})",
                self.tag,
                self.version,
                bump.as_str(),
                self.rule.as_str(),
                previous.tag
            ),
            _ => format!(
                "first release {} (version {}; the configured initial version)",
                self.tag, self.version
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::{
        Bump, Change, Invalid, Previous, Release, Version, VersionRule, commit_bump, contract_bump,
        decide, tag_prefix,
    };
    use crate::ObjectId;
    use crate::contract::Impact;
    use crate::delivery::Delivery;
    use crate::facts::{CommitItem, ContractItem, Kind, Kinds, Level, Reason};
    use crate::laws;

    const ALL: [Bump; 4] = [Bump::None, Bump::Patch, Bump::Minor, Bump::Major];
    const A: &str = "1111111111111111111111111111111111111111";
    const B: &str = "2222222222222222222222222222222222222222";
    const C: &str = "3333333333333333333333333333333333333333";

    fn id(hex: &str) -> ObjectId {
        ObjectId::parse(hex).unwrap()
    }

    fn version(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    fn commit(hex: &str, kind: Option<&str>, breaking: bool) -> CommitItem {
        CommitItem {
            id: id(hex),
            committed_at: "2026-01-01T00:00:00Z".to_owned(),
            kind: kind.map(str::to_owned),
            scope: None,
            breaking,
            summary: "a change".to_owned(),
            body: None,
            breaking_note: None,
            group: None,
            tasks: Vec::new(),
            delivery: Delivery::Committed,
        }
    }

    fn item(rule: &str, impact: Impact, commits: &[&str]) -> ContractItem {
        ContractItem {
            id: rule.to_owned(),
            impact,
            level: match impact {
                Impact::Breaking => Level::Error,
                Impact::Compatible => Level::Info,
            },
            operation: Some("GET /v1/items".to_owned()),
            text: "a change".to_owned(),
            commits: commits.iter().map(|hex| id(hex)).collect(),
            spec: Some("openapi".to_owned()),
        }
    }

    fn kinds(commits: Vec<CommitItem>, contract: Kind<ContractItem>) -> Kinds {
        Kinds {
            commits: Kind::produced(commits),
            tasks: Kind::unavailable(Reason::NotConfigured),
            decisions: Kind::unavailable(Reason::NotConfigured),
            migrations: Kind::unavailable(Reason::NotConfigured),
            contract,
            consumers: Kind::produced(Vec::new()),
        }
    }

    // AC #2, #3 (ARZ-29): a version is MAJOR.MINOR.PATCH, and prints as it was read.
    #[test]
    fn a_version_prints_as_it_was_read() {
        for text in [
            "0.0.0",
            "0.1.0",
            "1.2.3",
            "10.20.30",
            "0.0.1",
            "999999999.0.0",
        ] {
            assert_eq!(version(text).to_string(), text);
        }
        assert!(version("1.2.3") < version("1.2.10"));
        assert!(version("1.9.9") < version("2.0.0"));
    }

    #[test]
    fn what_is_not_plain_major_minor_patch_is_refused() {
        for text in [
            "",
            "1",
            "1.2",
            "1.2.3.4",
            "01.2.3",
            "1.02.3",
            "1.2.03",
            "00.0.0",
            "-1.2.3",
            "+1.2.3",
            "1.2.3-rc.1",
            "1.2.3+build.5",
            "v1.2.3",
            "1.2.x",
            "1..3",
            ".1.2",
            "1.2.",
            " 1.2.3",
            "1.2.3 ",
            "1.2.3\n",
            "\u{661}.2.3",
            "1.2.1000000000",
            "99999999999999999999.0.0",
        ] {
            let error = Version::parse(text).unwrap_err();
            assert!(!error.0.is_empty(), "{text:?}");
        }
    }

    // The tags glob of a component that arz versions: a literal prefix and one star.
    #[test]
    fn the_tags_glob_must_be_a_literal_prefix_and_one_star() {
        for (glob, prefix) in [
            ("api-v*", "api-v"),
            ("v*", "v"),
            ("*", ""),
            ("release/v*", "release/v"),
        ] {
            assert_eq!(tag_prefix(glob), Ok(prefix), "{glob}");
        }
        for glob in [
            "",
            "api-v",
            "api-v**",
            "api-*-v*",
            "*api-v",
            "api-v*x",
            "api-v?*",
            "api-v[0-9]*",
            "api-\\v*",
            "api-v*\\*",
            // A prefix that could not begin a git tag name, or would carry a line break into a
            // CI output.
            "api v*",
            "api:v*",
            "api~v*",
            "api^v*",
            "api..v*",
            "api@{v*",
            "-v*",
            ".v*",
            "/v*",
            "release//v*",
            "api\nv*",
            "api\u{1b}v*",
        ] {
            let error = tag_prefix(glob).unwrap_err();
            assert!(error.0.contains("tags"), "{glob}: {}", error.0);
        }
    }

    // A tag is the glob's prefix and a version; a latest tag that is neither is named.
    #[test]
    fn a_version_is_the_tag_minus_the_prefix() {
        assert_eq!(Version::of_tag("api-v", "api-v1.4.0"), Ok(version("1.4.0")));
        assert_eq!(Version::of_tag("", "0.3.1"), Ok(version("0.3.1")));
        for tag in [
            "api-v1.4.0-rc.1",
            "api-v1.4",
            "api-vnext",
            "api-v",
            "web-v1.0.0",
            "api-v01.4.0",
        ] {
            let Invalid(message) = Version::of_tag("api-v", tag).unwrap_err();
            assert!(message.contains(tag), "{tag}: {message}");
        }
    }

    // The next version of each bump, in 0.x and from 1.0: a bump resets the lower parts, and
    // a major bump moves the minor while the major is 0.
    #[test]
    fn a_bump_moves_one_part_and_resets_the_lower_ones() {
        for (from, bump, expected) in [
            ("1.2.3", Bump::Major, Some("2.0.0")),
            ("1.2.3", Bump::Minor, Some("1.3.0")),
            ("1.2.3", Bump::Patch, Some("1.2.4")),
            ("1.2.3", Bump::None, None),
            ("0.3.2", Bump::Major, Some("0.4.0")),
            ("0.3.2", Bump::Minor, Some("0.4.0")),
            ("0.3.2", Bump::Patch, Some("0.3.3")),
            ("0.3.2", Bump::None, None),
            ("0.0.5", Bump::Major, Some("0.1.0")),
            ("0.0.0", Bump::Patch, Some("0.0.1")),
            ("1.0.0", Bump::Major, Some("2.0.0")),
            ("9.9.9", Bump::Minor, Some("9.10.0")),
        ] {
            assert_eq!(
                version(from).next(bump),
                expected.map(version),
                "{from} with {bump:?}"
            );
        }
    }

    // The bump of several changes is the greatest of them: a bounded join-semilattice on the
    // chain None < Patch < Minor < Major (docs/algebra.md), checked on every value.
    #[test]
    fn merging_bumps_is_a_bounded_join_semilattice() {
        laws::bounded_join_semilattice(&ALL, Bump::merge, Bump::None);
        assert_eq!(Bump::default(), Bump::None);
        assert!(Bump::None < Bump::Patch && Bump::Patch < Bump::Minor && Bump::Minor < Bump::Major);
    }

    // AC #3: the semver rule reads Conventional Commits: breaking, feat, then anything else.
    #[test]
    fn a_commit_asks_for_a_bump_by_its_type() {
        for (kind, breaking, expected) in [
            (Some("feat"), true, Bump::Major),
            (Some("fix"), true, Bump::Major),
            (None, true, Bump::Major),
            (Some("feat"), false, Bump::Minor),
            (Some("fix"), false, Bump::Patch),
            (Some("docs"), false, Bump::Patch),
            (Some("chore"), false, Bump::Patch),
            (Some("featx"), false, Bump::Patch),
            (None, false, Bump::Patch),
        ] {
            assert_eq!(
                commit_bump(&commit(A, kind, breaking)),
                expected,
                "{kind:?} {breaking}"
            );
        }
    }

    // AC #2: the contract rule reads the impact: breaking (ERR, WARN, spec-removed) or not.
    #[test]
    fn a_contract_change_asks_for_a_bump_by_its_impact() {
        assert_eq!(
            contract_bump(&item(
                "api-path-removed-without-deprecation",
                Impact::Breaking,
                &[A]
            )),
            Bump::Major
        );
        assert_eq!(
            contract_bump(&item("endpoint-added", Impact::Compatible, &[A])),
            Bump::Patch
        );
    }

    #[test]
    fn the_semver_rule_cites_the_commits_that_asked_for_the_bump() {
        let none = Kind::unavailable(Reason::NotConfigured);
        let decision = decide(
            VersionRule::Semver,
            &kinds(
                vec![
                    commit(A, Some("fix"), false),
                    commit(B, Some("feat"), false),
                    commit(C, Some("feat"), true),
                ],
                none.clone(),
            ),
        );
        assert_eq!(decision.bump, Bump::Major);
        assert_eq!(decision.changes.len(), 1);
        assert!(matches!(
            &decision.changes[..],
            [Change::Commit(change)] if change.commit == id(C) && change.breaking
        ));

        let decision = decide(
            VersionRule::Semver,
            &kinds(
                vec![
                    commit(A, Some("fix"), false),
                    commit(B, Some("feat"), false),
                    commit(C, Some("feat"), false),
                ],
                none.clone(),
            ),
        );
        assert_eq!(decision.bump, Bump::Minor);
        let cited: Vec<&ObjectId> = decision
            .changes
            .iter()
            .filter_map(|change| match change {
                Change::Commit(change) => Some(&change.commit),
                Change::Contract(_) => None,
            })
            .collect();
        assert_eq!(cited, [&id(B), &id(C)], "in the order of the facts");

        let decision = decide(
            VersionRule::Semver,
            &kinds(vec![commit(A, Some("docs"), false)], none.clone()),
        );
        assert_eq!(decision.bump, Bump::Patch);
        let decision = decide(VersionRule::Semver, &kinds(Vec::new(), none));
        assert_eq!(decision.bump, Bump::None);
        assert_eq!(decision.changes, Vec::<Change>::new());
    }

    #[test]
    fn the_contract_rule_looks_at_the_contract_only() {
        let breaking = item(
            "api-path-removed-without-deprecation",
            Impact::Breaking,
            &[B],
        );
        let compatible = item("endpoint-added", Impact::Compatible, &[A]);
        let commits = vec![commit(A, Some("feat"), true)];
        let decision = decide(
            VersionRule::Contract,
            &kinds(
                commits.clone(),
                Kind::produced(vec![compatible.clone(), breaking.clone()]),
            ),
        );
        assert_eq!(decision.bump, Bump::Major);
        assert_eq!(decision.changes.len(), 1);
        assert!(matches!(
            &decision.changes[..],
            [Change::Contract(change)] if change.id == breaking.id && change.commits == [id(B)] && change.impact == Impact::Breaking
        ));

        let decision = decide(
            VersionRule::Contract,
            &kinds(commits.clone(), Kind::produced(vec![compatible])),
        );
        assert_eq!(decision.bump, Bump::Patch);

        // Commits without a contract change release nothing, breaking ones included.
        for contract in [
            Kind::produced(Vec::new()),
            Kind::unavailable(Reason::NoOpenapiFile),
            Kind::unavailable(Reason::NotConfigured),
        ] {
            let decision = decide(VersionRule::Contract, &kinds(commits.clone(), contract));
            assert_eq!(decision.bump, Bump::None);
            assert_eq!(decision.changes, Vec::<Change>::new());
        }
    }

    // AC #1, #2: the next release names the tag and what decided it; nothing to release is None.
    #[test]
    fn the_next_release_follows_the_previous_one() {
        let previous = Previous {
            tag: "api-v0.3.2".to_owned(),
            commit: id(A),
        };
        let facts = kinds(
            vec![commit(B, Some("feat"), true)],
            Kind::unavailable(Reason::NotConfigured),
        );
        let release = Release::next(
            "api-v",
            VersionRule::Semver,
            previous.clone(),
            &id(C),
            &facts,
        )
        .unwrap()
        .unwrap();
        assert_eq!(release.version, version("0.4.0"));
        assert_eq!(release.tag, "api-v0.4.0");
        assert_eq!(release.bump, Some(Bump::Major));
        assert_eq!(release.from, Some(previous.clone()));
        assert_eq!(release.to, id(C));

        let quiet = kinds(Vec::new(), Kind::unavailable(Reason::NotConfigured));
        assert_eq!(
            Release::next(
                "api-v",
                VersionRule::Semver,
                previous.clone(),
                &id(C),
                &quiet
            ),
            Ok(None)
        );

        let odd = Previous {
            tag: "web-v1.0.0".to_owned(),
            commit: id(A),
        };
        assert!(Release::next("api-v", VersionRule::Semver, odd, &id(C), &facts).is_err());
    }

    #[test]
    fn a_first_release_has_the_initial_version_and_no_previous_one() {
        let release = Release::first("api-v", VersionRule::Contract, version("0.1.0"), id(C));
        assert_eq!(release.version, version("0.1.0"));
        assert_eq!(release.tag, "api-v0.1.0");
        assert_eq!(release.from, None);
        assert_eq!(release.bump, None);
        assert_eq!(release.changes, Vec::<Change>::new());
    }

    // AC #5: the version object in the result, keys in this order.
    #[test]
    fn the_release_is_written_as_the_version_object_of_the_result() {
        let previous = Previous {
            tag: "api-v1.4.0".to_owned(),
            commit: id(A),
        };
        let facts = kinds(
            Vec::new(),
            Kind::produced(vec![item(
                "api-path-removed-without-deprecation",
                Impact::Breaking,
                &[B],
            )]),
        );
        let release = Release::next("api-v", VersionRule::Contract, previous, &id(C), &facts)
            .unwrap()
            .unwrap();
        let json = serde_json::to_string_pretty(&release).unwrap();
        assert_eq!(
            json,
            format!(
                "{{\n  \"version\": \"2.0.0\",\n  \"tag\": \"api-v2.0.0\",\n  \"from\": {{\n    \"tag\": \"api-v1.4.0\",\n    \"commit\": \"{A}\"\n  }},\n  \"to\": \"{C}\",\n  \"rule\": \"contract\",\n  \"bump\": \"major\",\n  \"changes\": [\n    {{\n      \"spec\": \"openapi\",\n      \"id\": \"api-path-removed-without-deprecation\",\n      \"operation\": \"GET /v1/items\",\n      \"impact\": \"breaking\",\n      \"commits\": [\n        \"{B}\"\n      ]\n    }}\n  ]\n}}"
            )
        );
        let first = Release::first("api-v", VersionRule::Semver, version("0.1.0"), id(C));
        let json = serde_json::to_string(&first).unwrap();
        assert_eq!(
            json,
            format!(
                "{{\"version\":\"0.1.0\",\"tag\":\"api-v0.1.0\",\"from\":null,\"to\":\"{C}\",\"rule\":\"semver\",\"bump\":null,\"changes\":[]}}"
            )
        );
    }

    #[test]
    fn a_semver_change_is_written_with_its_commit_type_and_breaking_mark() {
        let previous = Previous {
            tag: "app-v1.0.0".to_owned(),
            commit: id(A),
        };
        let facts = kinds(
            vec![commit(B, Some("feat"), false)],
            Kind::unavailable(Reason::NotConfigured),
        );
        let release = Release::next("app-v", VersionRule::Semver, previous, &id(C), &facts)
            .unwrap()
            .unwrap();
        let json = serde_json::to_string(&release.changes).unwrap();
        assert_eq!(
            json,
            format!("[{{\"commit\":\"{B}\",\"type\":\"feat\",\"breaking\":false}}]")
        );
    }

    // AC #5: the GitHub notice says what was decided, on one line.
    #[test]
    fn the_notice_names_the_tag_the_rule_and_the_previous_release() {
        let previous = Previous {
            tag: "api-v1.4.0".to_owned(),
            commit: id(A),
        };
        let facts = kinds(
            vec![commit(B, Some("fix"), false)],
            Kind::unavailable(Reason::NotConfigured),
        );
        let release = Release::next("api-v", VersionRule::Semver, previous, &id(C), &facts)
            .unwrap()
            .unwrap();
        assert_eq!(
            release.notice(),
            "next release api-v1.4.1 (version 1.4.1; patch bump by the semver rule; after api-v1.4.0)"
        );
        let first = Release::first("api-v", VersionRule::Contract, version("0.1.0"), id(C));
        assert_eq!(
            first.notice(),
            "first release api-v0.1.0 (version 0.1.0; the configured initial version)"
        );
    }

    fn any_version() -> impl Strategy<Value = Version> {
        (0..1_000_000_u32, 0..1_000_000_u32, 0..1_000_000_u32)
            .prop_map(|(major, minor, patch)| version(&format!("{major}.{minor}.{patch}")))
    }

    fn any_bump() -> impl Strategy<Value = Bump> {
        prop::sample::select(ALL.to_vec())
    }

    proptest! {
        // The general rules of a version: it prints as it was read, a bump moves it forward,
        // a larger bump never gives an earlier version, and nothing to release gives none.
        #[test]
        fn a_version_round_trips_and_a_bump_only_moves_it_forward(
            from in any_version(),
            small in any_bump(),
            large in any_bump(),
        ) {
            prop_assert_eq!(Version::parse(&from.to_string()), Ok(from));
            prop_assert_eq!(from.next(Bump::None), None);
            let (small, large) = (small.min(large), small.max(large));
            if let Some(next) = from.next(small) {
                prop_assert!(next > from);
                prop_assert_eq!(Version::parse(&next.to_string()), Ok(next));
                prop_assert!(from.next(large) >= Some(next));
            }
            prop_assert_eq!(from.next(large).is_some(), large != Bump::None);
        }

        // The bump of changes is that of the greatest one, whatever the order they come in.
        #[test]
        fn the_bump_of_several_changes_is_the_greatest_and_does_not_depend_on_order(
            bumps in prop::collection::vec(any_bump(), 0..8),
        ) {
            let forward = bumps.iter().copied().fold(Bump::None, Bump::merge);
            let backward = bumps.iter().rev().copied().fold(Bump::None, Bump::merge);
            prop_assert_eq!(forward, backward);
            prop_assert_eq!(forward, bumps.iter().copied().max().unwrap_or(Bump::None));
        }
    }
}
