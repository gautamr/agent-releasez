//! Path globs of the configuration (SPEC §3.1): gitignore-style matching on repository-relative
//! paths, anchored at the root. `*` and `?` stop at `/`, `**` as a whole segment crosses
//! directories, and a segment is otherwise matched as a release tag glob is, classes and `\\`
//! escapes included ([`crate::tag_glob`]).

use crate::tag_glob;

/// Whether the repository-relative `path` matches `glob`.
///
/// A leading or inner `**` matches no directory or several; a trailing `**` matches everything
/// inside, but not the folder itself.
///
/// ```
/// use arz_core::path_glob::matches;
///
/// assert!(matches("db/migrations/**", "db/migrations/2026/0001.sql"));
/// assert!(matches("config/*.toml", "config/app.toml"));
/// assert!(!matches("config/*.toml", "config/env/app.toml"));
/// assert!(matches("**/openapi.yaml", "openapi.yaml"));
/// ```
#[must_use]
pub fn matches(glob: &str, path: &str) -> bool {
    let glob: Vec<&str> = glob.split('/').collect();
    let path: Vec<&str> = path.split('/').collect();
    match_segments(&glob, &path)
}

fn match_segments(glob: &[&str], path: &[&str]) -> bool {
    match glob.split_first() {
        None => path.is_empty(),
        Some((&"**", [])) => !path.is_empty(),
        Some((&"**", rest)) => {
            (0..=path.len()).any(|skip| match_segments(rest, path.get(skip..).unwrap_or_default()))
        }
        Some((segment, rest)) => path.split_first().is_some_and(|(name, path_rest)| {
            tag_glob::matches(segment, name) && match_segments(rest, path_rest)
        }),
    }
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
        assert!(!matches("src/*", "src/a/b.rs"));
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
    fn globs_are_anchored_at_the_root() {
        assert!(matches("openapi.yaml", "openapi.yaml"));
        assert!(!matches("openapi.yaml", "api/openapi.yaml"));
        assert!(!matches("api", "api/openapi.yaml"));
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
