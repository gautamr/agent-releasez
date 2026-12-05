//! Conventional Commits 1.0.0 headers and breaking-change footers, parsed by arz itself.
//!
//! git-cliff's context carries the group it assigned but not the commit type, so the type,
//! scope, breaking flag and note come from this parser and only the group from git-cliff
//! (SPEC §4.1).

/// The parts of a Conventional Commit message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conventional {
    /// The type, lowercase: `feat`, `fix`, `chore`.
    pub kind: String,
    /// The scope in parentheses, if any.
    pub scope: Option<String>,
    /// Marked breaking by `!` before the colon or by a `BREAKING CHANGE` footer.
    pub breaking: bool,
    /// The description after `: `.
    pub description: String,
    /// The text of a `BREAKING CHANGE:` or `BREAKING-CHANGE:` footer.
    pub breaking_note: Option<String>,
}

/// Parses a commit message; `None` when its first line is not a Conventional Commit header.
///
/// ```
/// use arz_core::conventional;
///
/// let parsed = conventional::parse("feat(api)!: drop v1\n\nBREAKING CHANGE: v1 is gone\n").unwrap();
/// assert_eq!(parsed.kind, "feat");
/// assert_eq!(parsed.scope.as_deref(), Some("api"));
/// assert!(parsed.breaking);
/// assert_eq!(parsed.breaking_note.as_deref(), Some("v1 is gone"));
/// assert!(conventional::parse("Merge branch 'side'").is_none());
/// ```
#[must_use]
pub fn parse(message: &str) -> Option<Conventional> {
    let mut lines = message.lines();
    let header = lines.next()?.trim_end();
    let (head, description) = header.split_once(": ")?;
    let description = description.trim();
    let (head, bang) = head
        .strip_suffix('!')
        .map_or((head, false), |head| (head, true));
    let (kind, scope) = match head.split_once('(') {
        Some((kind, rest)) => {
            let scope = rest.strip_suffix(')')?;
            let valid_scope = !scope.trim().is_empty() && !scope.contains(['(', ')']);
            (kind, Some(valid_scope.then_some(scope)?))
        }
        None => (head, None),
    };
    let valid_kind = kind.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        && kind
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !valid_kind || description.is_empty() {
        return None;
    }
    let breaking_note = breaking_footer(lines);
    Some(Conventional {
        kind: kind.to_ascii_lowercase(),
        scope: scope.map(str::to_owned),
        breaking: bang || breaking_note.is_some(),
        description: description.to_owned(),
        breaking_note,
    })
}

/// The value of the first breaking-change footer, up to the next footer or the end.
fn breaking_footer<'a>(lines: impl Iterator<Item = &'a str>) -> Option<String> {
    let mut lines = lines.skip_while(|line| breaking_token(line).is_none());
    let first = breaking_token(lines.next()?)?;
    let continuation = lines.take_while(|line| !is_footer(line));
    let note = std::iter::once(first)
        .chain(continuation)
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n");
    let note = note.trim_end();
    (!note.is_empty()).then(|| note.to_owned())
}

fn breaking_token(line: &str) -> Option<&str> {
    ["BREAKING CHANGE: ", "BREAKING-CHANGE: "]
        .into_iter()
        .find_map(|token| line.strip_prefix(token))
}

/// A footer line (`Token: value` or `Token #value`), whose token is a word or `BREAKING CHANGE`.
fn is_footer(line: &str) -> bool {
    breaking_token(line).is_some()
        || [": ", " #"].into_iter().any(|separator| {
            line.split_once(separator).is_some_and(|(token, _)| {
                !token.is_empty() && token.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            })
        })
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn headers_that_are_not_conventional() {
        for message in [
            "random message",
            "feat:no space",
            "feat: ",
            "(scope): x",
            "feat(): x",
            "feat(a)(b): x",
            "fe at: x",
            "1feat: x",
            "",
        ] {
            assert_eq!(parse(message), None, "{message:?}");
        }
    }

    #[test]
    fn type_is_lowercased_and_the_header_may_end_with_cr() {
        let parsed = parse("FIX(Deps): bump\r\n").unwrap();
        assert_eq!(parsed.kind, "fix");
        assert_eq!(parsed.scope.as_deref(), Some("Deps"));
        assert_eq!(parsed.description, "bump");
        assert!(!parsed.breaking);
        assert_eq!(parsed.breaking_note, None);
    }

    #[test]
    fn a_breaking_footer_runs_to_the_next_footer() {
        let parsed = parse(
            "fix: x\n\nbody\n\nBREAKING-CHANGE: one\ntwo\nRefs: #12\nBREAKING CHANGE: later\n",
        )
        .unwrap();
        assert!(parsed.breaking);
        assert_eq!(parsed.breaking_note.as_deref(), Some("one\ntwo"));
    }

    #[test]
    fn bang_without_footer_is_breaking_without_a_note() {
        let parsed = parse("feat!: x").unwrap();
        assert!(parsed.breaking);
        assert_eq!(parsed.breaking_note, None);
    }
}
