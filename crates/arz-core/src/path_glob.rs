//! Path globs of the configuration (SPEC §3.1): gitignore-style matching on repository-relative
//! paths, anchored at the root (a glob without `/` does not float to other folders), and a glob
//! that matches a folder matches everything inside it. `*` and `?` stop at `/`, `**` as a whole segment crosses
//! directories, and a segment is otherwise matched as a release tag glob is, classes and `\\`
//! escapes included ([`crate::tag_glob`]).

use crate::tag_glob::{self, Memo};

/// Whether the repository-relative `path` matches `glob`.
///
/// A leading or inner `**` matches no directory or several; a trailing `**` matches everything
/// inside, but not the folder itself. A path matches when it, or a folder it lies in, matches.
///
/// ```
/// use arz_core::path_glob::matches;
///
/// assert!(matches("db/migrations/**", "db/migrations/2026/0001.sql"));
/// assert!(matches("config/*.toml", "config/app.toml"));
/// assert!(!matches("config/*.toml", "config/env/app.toml"));
/// assert!(matches("**/openapi.yaml", "openapi.yaml"));
/// assert!(matches("db/migrations", "db/migrations/0001.sql"));
/// ```
#[must_use]
pub fn matches(glob: &str, path: &str) -> bool {
    let glob: Vec<&str> = glob.split('/').collect();
    let path: Vec<&str> = path.split('/').collect();
    // The path itself, then each folder it lies in, deepest first.
    (1..=path.len()).rev().any(|end| {
        let prefix = path.get(..end).unwrap_or_default();
        let mut memo = Memo::new(glob.len(), prefix.len());
        match_segments(&glob, 0, prefix, 0, &mut memo)
    })
}

fn match_segments(glob: &[&str], at: usize, path: &[&str], from: usize, memo: &mut Memo) -> bool {
    if let Some(known) = memo.get(at, from) {
        return known;
    }
    let next = at.saturating_add(1);
    let rest = path.get(from..).unwrap_or_default();
    let result = match glob.get(at..).unwrap_or_default() {
        [] => rest.is_empty(),
        ["**"] => !rest.is_empty(),
        ["**", ..] => (from..=path.len()).any(|skip| match_segments(glob, next, path, skip, memo)),
        [segment, ..] => rest.first().is_some_and(|name| {
            tag_glob::matches(segment, name)
                && match_segments(glob, next, path, from.saturating_add(1), memo)
        }),
    };
    memo.set(at, from, result)
}

/// The folder every match of `glob` lies in: its leading segments without a wildcard, or `.`
/// (the repository root) when the first segment has one. git is asked only about that folder.
///
/// ```
/// use arz_core::path_glob::base;
///
/// assert_eq!(base("db/migrations/**"), "db/migrations");
/// assert_eq!(base("**/*.sql"), ".");
/// ```
#[must_use]
pub fn base(glob: &str) -> String {
    let literal: Vec<&str> = glob
        .split('/')
        .take_while(|segment| !segment.contains(['*', '?', '[', '\\']))
        .collect();
    if literal.is_empty() {
        ".".to_owned()
    } else {
        literal.join("/")
    }
}

#[cfg(test)]
mod tests {
    use super::{base, matches};

    #[test]
    fn a_single_star_stops_at_a_slash() {
        assert!(matches("src/*", "src/a.rs"));
        assert!(!matches("src/*.rs", "src/a/b.rs"));
        // src/a matches src/*, so what is inside it does too, as in gitignore.
        assert!(matches("src/*", "src/a/b.rs"));
        assert!(!matches("*.toml", "config/app.toml"));
        assert!(matches("src/?.rs", "src/a.rs"));
        assert!(!matches("src/?.rs", "src/ab.rs"));
    }

    #[test]
    fn a_double_star_crosses_directories() {
        assert!(matches("db/**", "db/a.sql"));
        assert!(matches("db/**", "db/x/y/a.sql"));
        assert!(!matches("db/**", "db"));
        assert!(!matches("db/**", "dbx/a.sql"));
        assert!(matches("**/a.sql", "a.sql"));
        assert!(matches("**/a.sql", "db/x/a.sql"));
        assert!(matches("db/**/a.sql", "db/a.sql"));
        assert!(matches("db/**/a.sql", "db/x/y/a.sql"));
        assert!(!matches("db/**/a.sql", "other/db/a.sql"));
    }

    #[test]
    fn many_double_stars_take_polynomial_time() {
        let glob = format!("{}x", "**/".repeat(30));
        let path = format!("{}b", "a/".repeat(60));
        assert!(!matches(&glob, &path));
        assert!(matches(&glob, &format!("{}x", "a/".repeat(60))));
    }

    #[test]
    fn globs_are_anchored_at_the_root() {
        assert!(matches("openapi.yaml", "openapi.yaml"));
        assert!(!matches("openapi.yaml", "api/openapi.yaml"));
        assert!(!matches("*.toml", "config/app.toml"));
    }

    #[test]
    fn a_glob_that_matches_a_folder_matches_what_is_inside() {
        assert!(matches("api", "api/openapi.yaml"));
        assert!(matches("db/migrations", "db/migrations/2026/0001.sql"));
        assert!(matches("db/*", "db/migrations/0001.sql"));
        assert!(!matches("db/migrations", "db/migrations-old/0001.sql"));
        assert!(!matches("db/migrations", "db"));
    }

    #[test]
    fn classes_and_escapes_work_inside_a_segment() {
        assert!(matches("db/[0-9]*.sql", "db/0001.sql"));
        assert!(!matches("db/[0-9]*.sql", "db/init.sql"));
        assert!(matches("a/\\*", "a/*"));
        assert!(!matches("a/\\*", "a/b"));
    }

    #[test]
    fn the_base_is_the_literal_folder_before_the_first_wildcard() {
        assert_eq!(
            base("services/api/migrations/**"),
            "services/api/migrations"
        );
        assert_eq!(base("config/*.toml"), "config");
        assert_eq!(base("db/[0-9]/x"), "db");
        assert_eq!(base("openapi.yaml"), "openapi.yaml");
        assert_eq!(base("*"), ".");
    }
}
