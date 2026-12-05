//! git-cliff's part: the group it gives each commit, read from `--context` JSON (SPEC §4.1).

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::ObjectId;
use crate::git_output::Unreadable;
use crate::text::clean;

/// The git-cliff configuration arz uses when the repository names none: every filter off.
pub const DEFAULT_CONFIG: &str = include_str!("cliff-default.toml");

/// The git-cliff version arz is built against; `mise.toml` pins the same one.
pub const VERSION: &str = "2.14.2";

#[derive(Deserialize)]
struct Release {
    #[serde(default)]
    commits: Vec<Commit>,
}

#[derive(Deserialize)]
struct Commit {
    id: String,
    group: Option<String>,
}

/// The group of each commit in git-cliff's context. A commit git-cliff split into several
/// entries takes the group of its first; release-level fields are ignored.
///
/// # Errors
///
/// JSON that is not git-cliff's context, or a commit id that is not a full object id.
pub fn groups(context: &[u8]) -> Result<BTreeMap<ObjectId, Option<String>>, Unreadable> {
    let releases: Vec<Release> = serde_json::from_slice(context)
        .map_err(|error| Unreadable(format!("git-cliff context: {error}")))?;
    let mut groups = BTreeMap::new();
    for commit in releases.into_iter().flat_map(|release| release.commits) {
        let id = ObjectId::parse(&commit.id)
            .ok_or_else(|| Unreadable(format!("git-cliff context: commit id {:?}", commit.id)))?;
        groups
            .entry(id)
            .or_insert_with(|| commit.group.as_deref().map(clean));
    }
    Ok(groups)
}

/// Whether `git-cliff --version` printed the pinned version.
#[must_use]
pub fn is_pinned_version(output: &[u8]) -> bool {
    output.trim_ascii() == format!("git-cliff {VERSION}").as_bytes()
}

#[cfg(test)]
mod tests {
    use super::{DEFAULT_CONFIG, groups, is_pinned_version};

    const A: &str = "1111111111111111111111111111111111111111";

    #[test]
    fn reads_groups_across_releases_and_keeps_the_first_split_entry() {
        let context = format!(
            r#"[{{"version":null,"commits":[{{"id":"{A}","group":"Features","extra":1}},{{"id":"{A}","group":"Other"}}]}},{{"commits":[]}}]"#
        );
        let groups = groups(context.as_bytes()).unwrap();
        assert_eq!(groups.len(), 1);
        assert_eq!(groups.values().next().unwrap().as_deref(), Some("Features"));
    }

    #[test]
    fn a_group_from_the_repository_is_cleaned() {
        let context =
            format!(r#"[{{"commits":[{{"id":"{A}","group":"<!-- 1 -->\u001b[31mFix"}}]}}]"#);
        let groups = groups(context.as_bytes()).unwrap();
        assert_eq!(
            groups.values().next().unwrap().as_deref(),
            Some("<!-- 1 -->\u{FFFD}[31mFix")
        );
    }

    #[test]
    fn the_default_configuration_turns_every_filter_off() {
        for line in [
            "filter_unconventional = false",
            "filter_commits = false",
            "split_commits = false",
            "require_conventional = false",
        ] {
            assert!(DEFAULT_CONFIG.contains(line), "{line}");
        }
        assert!(!DEFAULT_CONFIG.contains("skip ="));
    }

    #[test]
    fn only_the_pinned_version_passes() {
        assert!(is_pinned_version(b"git-cliff 2.14.2\n"));
        assert!(!is_pinned_version(b"git-cliff 2.14.3\n"));
    }
}
