//! Components: a repository plus a path prefix, and which commits belong to one (SPEC §4.2).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::ObjectId;

/// A path git printed, relative to the repository root, kept as bytes: git paths need not be
/// UTF-8, and matching on bytes never confuses two paths.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct RepoPath(Vec<u8>);

impl RepoPath {
    /// Wraps the bytes of a repository-relative path.
    #[must_use]
    pub const fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    /// The path's bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

/// The files a commit changes against its first parent (the empty tree for a root commit).
pub type ChangedPaths = BTreeSet<RepoPath>;

/// Commits keyed by id with the files each changes. The repository gives each id one set of
/// changed paths, so two sets from the same repository agree on every id they share.
pub type CommitSet = BTreeMap<ObjectId, ChangedPaths>;

/// A component's path prefix: `""` for the whole repository, otherwise `/`-separated segments
/// with no empty, `.` or `..` segment and no leading or trailing `/`.
///
/// ```
/// use arz_core::PathPrefix;
///
/// assert!(PathPrefix::parse("services/api").is_some());
/// assert!(PathPrefix::parse("").is_some());
/// for bad in ["/abs", "a/../b", "a/", "a//b", "./a", "a\nb", "a\u{202E}b"] {
///     assert!(PathPrefix::parse(bad).is_none(), "{bad}");
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PathPrefix(String);

impl PathPrefix {
    /// Parses a prefix from the configuration.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        (text.is_empty() || is_relative_path(text)).then(|| Self(text.to_owned()))
    }

    /// The whole repository.
    #[must_use]
    pub const fn whole_repository() -> Self {
        Self(String::new())
    }

    /// The prefix as written in the facts.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether this prefix is the whole repository.
    #[must_use]
    pub fn is_whole_repository(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether a commit that changes `paths` belongs to this component. The whole repository
    /// takes every commit, including one that changes no file.
    #[must_use]
    pub fn takes(&self, paths: &ChangedPaths) -> bool {
        self.is_whole_repository() || paths.iter().any(|path| self.contains(path))
    }

    fn contains(&self, path: &RepoPath) -> bool {
        let prefix = self.0.as_bytes();
        path.0
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(b"/"))
    }
}

impl fmt::Display for PathPrefix {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// Whether `text` is a non-empty relative path in the configuration's form (SPEC §3.1): no
/// empty, `.` or `..` segment, and no control or format character, since paths are printed.
#[must_use]
pub fn is_relative_path(text: &str) -> bool {
    !text.is_empty()
        && crate::text::clean(text) == text
        && !text.contains('\n')
        && text
            .split('/')
            .all(|segment| !matches!(segment, "" | "." | ".."))
}

/// The commits of `set` that belong to the component with `prefix`.
///
/// Filtering distributes over merging (`only(p, x ⊕ y) = only(p, x) ⊕ only(p, y)`), and the
/// whole repository changes nothing (`only("", x) = x`); `docs/algebra.md` lists both laws.
#[must_use]
pub fn only(prefix: &PathPrefix, set: &CommitSet) -> CommitSet {
    set.iter()
        .filter(|(_, paths)| prefix.takes(paths))
        .map(|(id, paths)| (id.clone(), paths.clone()))
        .collect()
}

/// The merge of two commit sets: their union keyed by commit id.
#[must_use]
pub fn merge(mut left: CommitSet, right: CommitSet) -> CommitSet {
    left.extend(right);
    left
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use proptest::prelude::*;

    use super::{ChangedPaths, CommitSet, PathPrefix, RepoPath, merge, only};
    use crate::ObjectId;

    fn paths(list: &[&str]) -> ChangedPaths {
        list.iter()
            .map(|p| RepoPath::new(p.as_bytes().to_vec()))
            .collect()
    }

    #[test]
    fn a_prefix_takes_its_own_folder_and_not_a_sibling_with_the_same_start() {
        let api = PathPrefix::parse("services/api").unwrap();
        assert!(api.takes(&paths(&["services/api/main.rs"])));
        assert!(api.takes(&paths(&["README.md", "services/api"])));
        assert!(!api.takes(&paths(&["services/apiary/main.rs"])));
        assert!(!api.takes(&paths(&[])));
        assert!(PathPrefix::whole_repository().takes(&paths(&[])));
    }

    /// A repository: twelve commits whose changed paths are fixed by their id, drawn from a
    /// small set of folders so prefixes match some commits and not others.
    fn repository() -> impl Strategy<Value = CommitSet> {
        let folders = ["a", "a/b", "ab", "c", "c/d/e"];
        prop::collection::vec(prop::collection::btree_set(0..folders.len(), 0..3), 12).prop_map(
            move |commits| {
                commits
                    .into_iter()
                    .enumerate()
                    .map(|(n, chosen)| {
                        let id = ObjectId::parse(&format!("{n:040x}")).unwrap();
                        let changed = chosen
                            .into_iter()
                            .map(|f| RepoPath::new(format!("{}/file", folders[f]).into_bytes()))
                            .collect();
                        (id, changed)
                    })
                    .collect()
            },
        )
    }

    fn subset(repository: &CommitSet, chosen: &BTreeSet<usize>) -> CommitSet {
        repository
            .iter()
            .enumerate()
            .filter(|(n, _)| chosen.contains(n))
            .map(|(_, (id, changed))| (id.clone(), changed.clone()))
            .collect()
    }

    proptest! {
        #[test]
        fn filtering_by_prefix_distributes_over_merge(
            repository in repository(),
            x in prop::collection::btree_set(0..12_usize, 0..12),
            y in prop::collection::btree_set(0..12_usize, 0..12),
            prefix in prop::sample::select(vec!["", "a", "a/b", "ab", "c/d", "z"]),
        ) {
            let prefix = PathPrefix::parse(prefix).unwrap();
            let (x, y) = (subset(&repository, &x), subset(&repository, &y));
            prop_assert_eq!(
                only(&prefix, &merge(x.clone(), y.clone())),
                merge(only(&prefix, &x), only(&prefix, &y))
            );
        }

        #[test]
        fn the_empty_prefix_changes_nothing(
            repository in repository(),
            x in prop::collection::btree_set(0..12_usize, 0..12),
        ) {
            let x = subset(&repository, &x);
            prop_assert_eq!(only(&PathPrefix::whole_repository(), &x), x);
        }
    }
}
