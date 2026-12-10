//! Release tag globs (SPEC §2.3), matched as git matches `describe --match` and `tag --list`:
//! wildmatch without the path flag, so `*` matches any run of characters, `/` included.

/// Whether tag `name` matches `glob`: `*` any run of characters, `?` any one character,
/// `[...]` a class (ranges `a-z`, negated by a leading `!` or `^`), and `\` makes the next
/// character literal.
///
/// ```
/// use arz_core::tag_glob::matches;
///
/// assert!(matches("api-v*", "api-v1.4.0"));
/// assert!(matches("v[0-9]*", "v2/beta"));
/// assert!(!matches("api-v*", "web-v1.0.0"));
/// ```
#[must_use]
pub fn matches(glob: &str, name: &str) -> bool {
    let glob: Vec<char> = glob.chars().collect();
    let name: Vec<char> = name.chars().collect();
    match_from(&glob, &name)
}

fn match_from(glob: &[char], name: &[char]) -> bool {
    match glob.split_first() {
        None => name.is_empty(),
        Some(('*', rest)) => {
            (0..=name.len()).any(|skip| match_from(rest, name.get(skip..).unwrap_or_default()))
        }
        Some((&first, rest)) => {
            let Some((&character, name_rest)) = name.split_first() else {
                return false;
            };
            match first {
                '?' => match_from(rest, name_rest),
                '[' => match class(rest, character) {
                    Some((true, after)) => match_from(after, name_rest),
                    Some((false, _)) => false,
                    // An unclosed `[` is a literal `[`.
                    None => character == '[' && match_from(rest, name_rest),
                },
                '\\' => match rest.split_first() {
                    Some((&literal, after)) => literal == character && match_from(after, name_rest),
                    None => character == '\\' && name_rest.is_empty(),
                },
                literal => literal == character && match_from(rest, name_rest),
            }
        }
    }
}

/// Whether `character` is in the class that starts after `[`, and the glob after its `]`; `None`
/// when the class is not closed.
fn class(glob: &[char], character: char) -> Option<(bool, &[char])> {
    let (negated, mut at) = match glob.first() {
        Some('!' | '^') => (true, 1),
        _ => (false, 0),
    };
    let mut found = false;
    let mut first = true;
    loop {
        let &item = glob.get(at)?;
        if item == ']' && !first {
            return Some((found != negated, glob.get(at + 1..).unwrap_or_default()));
        }
        first = false;
        let item = if item == '\\' {
            at += 1;
            *glob.get(at)?
        } else {
            item
        };
        match (glob.get(at + 1), glob.get(at + 2)) {
            (Some('-'), Some(&last)) if last != ']' => {
                found |= (item..=last).contains(&character);
                at += 3;
            }
            _ => {
                found |= item == character;
                at += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::matches;

    #[test]
    fn globs_match_as_git_describe_does() {
        for (glob, name, expected) in [
            ("app-v*", "app-v1.0.0", true),
            ("app-v*", "app-v", true),
            ("app-v*", "other-v1.0.0", false),
            ("*", "release/2026/1", true),
            ("rel-*-final", "rel-a/b-final", true),
            ("v?.0", "v1.0", true),
            ("v?.0", "v10.0", false),
            ("v[0-9].*", "v3.1", true),
            ("v[!0-9]*", "v3", false),
            ("v[^0-9]*", "vx", true),
            ("v[]]", "v]", true),
            ("a\\*", "a*", true),
            ("a\\*", "ab", false),
            ("a[b", "a[b", true),
            ("", "", true),
            ("x", "", false),
        ] {
            assert_eq!(matches(glob, name), expected, "{glob} against {name}");
        }
    }
}
