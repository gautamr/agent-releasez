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
    let mut memo = Memo::new(glob.len(), name.len());
    match_from(&glob, 0, &name, 0, &mut memo)
}

/// The results already known for a position in the glob and one in the text, so a glob with
/// many `*` takes time polynomial in the two lengths, never exponential: globs and the names
/// they are matched against may both come from the repository being read.
pub(crate) struct Memo {
    width: usize,
    known: Vec<Option<bool>>,
}

impl Memo {
    pub(crate) fn new(glob_len: usize, text_len: usize) -> Self {
        let width = text_len.saturating_add(1);
        Self {
            width,
            known: vec![None; glob_len.saturating_add(1).saturating_mul(width)],
        }
    }

    fn slot(&self, glob_at: usize, text_at: usize) -> usize {
        glob_at.saturating_mul(self.width).saturating_add(text_at)
    }

    pub(crate) fn get(&self, glob_at: usize, text_at: usize) -> Option<bool> {
        self.known
            .get(self.slot(glob_at, text_at))
            .copied()
            .flatten()
    }

    pub(crate) fn set(&mut self, glob_at: usize, text_at: usize, result: bool) -> bool {
        let slot = self.slot(glob_at, text_at);
        if let Some(known) = self.known.get_mut(slot) {
            *known = Some(result);
        }
        result
    }
}

fn match_from(glob: &[char], at: usize, name: &[char], from: usize, memo: &mut Memo) -> bool {
    if let Some(known) = memo.get(at, from) {
        return known;
    }
    let next = at.saturating_add(1);
    let result = match glob.get(at..).unwrap_or_default().split_first() {
        None => from == name.len(),
        Some(('*', _)) => (from..=name.len()).any(|skip| match_from(glob, next, name, skip, memo)),
        Some((&first, rest)) => match name.get(from) {
            None => false,
            Some(&character) => {
                let after = from.saturating_add(1);
                match first {
                    '?' => match_from(glob, next, name, after, memo),
                    '[' => match class(rest, character) {
                        Some((true, behind)) => match_from(
                            glob,
                            glob.len().saturating_sub(behind.len()),
                            name,
                            after,
                            memo,
                        ),
                        Some((false, _)) => false,
                        // An unclosed `[` is a literal `[`.
                        None => character == '[' && match_from(glob, next, name, after, memo),
                    },
                    '\\' => match rest.first() {
                        Some(&literal) => {
                            literal == character
                                && match_from(glob, next.saturating_add(1), name, after, memo)
                        }
                        None => character == '\\' && after == name.len(),
                    },
                    literal => literal == character && match_from(glob, next, name, after, memo),
                }
            }
        },
    };
    memo.set(at, from, result)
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
    fn many_stars_take_polynomial_time() {
        let glob = format!("{}b", "*a".repeat(40));
        let name = "a".repeat(200);
        assert!(!matches(&glob, &name));
        assert!(matches(&glob, &format!("{name}b")));
    }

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
