//! Conventional Commits 1.0.0 headers and breaking-change footers, parsed by arz itself.
//!
//! git-cliff's context carries the group it assigned but not the commit type, so the type,
//! scope, breaking flag and note come from this parser and only the group from git-cliff
//! (SPEC §4.1).

use crate::ObjectId;
use crate::git_output::CommitObject;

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

/// Whether a message has a proper subject (ARZ-51): a Conventional Commit header, or the
/// `Revert "…"` or `Reapply "…"` subject `git revert` writes, with text inside the quotes. For a
/// commit, [`improper`] also asks for the body line git writes with a revert.
///
/// ```
/// use arz_core::conventional::proper;
///
/// assert!(proper("fix(api): handle an empty list\n"));
/// assert!(proper("Revert \"feat: add x\"\n"));
/// assert!(!proper("update stuff\n"));
/// assert!(!proper("Revert \"\n"));
/// assert!(!proper("fixup! feat: add x\n"));
/// ```
#[must_use]
pub fn proper(message: &str) -> bool {
    parse(message).is_some() || reverted(subject(message)).is_some()
}

/// The first line of a message.
fn subject(message: &str) -> &str {
    message.lines().next().unwrap_or_default().trim_end()
}

/// The quoted subject of a `Revert "…"` or `Reapply "…"` subject, when it is not empty.
fn reverted(subject: &str) -> Option<&str> {
    ["Revert \"", "Reapply \""]
        .iter()
        .find_map(|prefix| subject.strip_prefix(prefix))
        .and_then(|rest| rest.strip_suffix('"'))
        .filter(|inner| !inner.trim().is_empty())
}

/// The subject lines git and the hosting services write for a merge.
const MERGE_SUBJECTS: [&str; 6] = [
    "Merge branch '",
    "Merge branches '",
    "Merge remote-tracking branch '",
    "Merge tag '",
    "Merge commit '",
    "Merge pull request #",
];

/// Whether a commit's message is proper (ARZ-51): a merge needs the subject git or the hosting
/// service writes, or a Conventional Commit header; another commit needs a Conventional Commit
/// header, or a revert subject with the `This reverts commit <id>.` line git writes.
fn proper_commit(message: &str, parents: usize) -> bool {
    let reverts = || {
        reverted(subject(message)).is_some()
            && message.lines().any(|line| {
                line.strip_prefix("This reverts commit ")
                    .and_then(|rest| rest.trim_end().strip_suffix('.'))
                    .is_some_and(|id| ObjectId::parse(id).is_some())
            })
    };
    parse(message).is_some()
        || (parents > 1
            && MERGE_SUBJECTS
                .iter()
                .any(|start| subject(message).starts_with(start)))
        || (parents <= 1 && reverts())
}

/// The commits among `objects` whose messages are not proper (ARZ-51), oldest first, each with its
/// subject line.
#[must_use]
pub fn improper(objects: &[CommitObject]) -> Vec<(ObjectId, String)> {
    let mut found: Vec<_> = objects
        .iter()
        .filter_map(|object| {
            let message = String::from_utf8_lossy(&object.message);
            (!proper_commit(&message, object.parents)).then(|| {
                (
                    (object.committed_at, object.id.clone()),
                    subject(&message).to_owned(),
                )
            })
        })
        .collect();
    found.sort();
    found
        .into_iter()
        .map(|((_, id), subject)| (id, subject))
        .collect()
}

/// The commit body: the message after the subject line, with each line's trailing whitespace
/// dropped, without identity trailers (`Signed-off-by`, `Co-authored-by` and the like, which
/// carry e-mail addresses) or `(cherry picked from commit …)` lines wherever they stand, without
/// a last paragraph of trailers (lines such as `Refs: #12`, `Change-Id: I0` or `Closes #4`, or a
/// breaking-change footer, which has its own field), and with the paragraphs left joined by one
/// blank line. `None` when nothing is left. It applies to any message, Conventional or not.
///
/// ```
/// use arz_core::conventional::body;
///
/// let message = "fix: a\n\nWhy it broke.\n\nRefs: #12\nSigned-off-by: X <x@e.test>\n";
/// assert_eq!(body(message).as_deref(), Some("Why it broke."));
/// ```
#[must_use]
pub fn body(message: &str) -> Option<String> {
    let lines: Vec<&str> = message
        .lines()
        .skip(1)
        .map(str::trim_end)
        .filter(|line| {
            !is_identity_trailer(line) && !line.starts_with("(cherry picked from commit ")
        })
        .collect();
    let paragraphs: Vec<&[&str]> = lines
        .split(|line| line.is_empty())
        .filter(|paragraph| !paragraph.is_empty())
        .collect();
    let is_trailers = |paragraph: &&[&str]| match paragraph.first() {
        Some(first) if breaking_token(first).is_some() => true,
        Some(first) if is_trailer(first) => paragraph
            .iter()
            .all(|line| is_trailer(line) || line.starts_with([' ', '\t'])),
        _ => false,
    };
    let kept = match paragraphs.split_last() {
        Some((last, rest)) if is_trailers(last) => rest,
        _ => paragraphs.as_slice(),
    };
    let text = kept
        .iter()
        .map(|paragraph| paragraph.join("\n"))
        .collect::<Vec<_>>()
        .join("\n\n");
    (!text.is_empty()).then_some(text)
}

/// Trailers that name a person, by their token in any case.
const IDENTITY_TRAILERS: [&str; 10] = [
    "signed-off-by",
    "co-authored-by",
    "reviewed-by",
    "acked-by",
    "tested-by",
    "reported-by",
    "suggested-by",
    "helped-by",
    "reviewed-on",
    "cc",
];

/// One-word trailer tokens that are not prose (`Why: …` is prose).
const WORD_TRAILERS: [&str; 10] = [
    "refs", "ref", "closes", "close", "fixes", "fix", "resolves", "resolve", "see", "issue",
];

/// A trailer line that names a person: `Signed-off-by: Ann <ann@e.test>`.
fn is_identity_trailer(line: &str) -> bool {
    line.split_once(':').is_some_and(|(token, _)| {
        IDENTITY_TRAILERS
            .iter()
            .any(|known| token.eq_ignore_ascii_case(known))
    })
}

/// A trailer line: a breaking-change footer, `Token #value`, or `Token: value` whose token has a
/// `-` (`Change-Id`) or is a known word (`Refs`, `Closes`).
fn is_trailer(line: &str) -> bool {
    let word = |token: &str| {
        !token.is_empty() && token.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    };
    breaking_token(line).is_some()
        || line.split_once(" #").is_some_and(|(token, _)| word(token))
        || line.split_once(": ").is_some_and(|(token, _)| {
            word(token)
                && (token.contains('-')
                    || WORD_TRAILERS
                        .iter()
                        .any(|known| token.eq_ignore_ascii_case(known)))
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
    use super::{body, improper, parse, proper};
    use crate::ObjectId;
    use crate::git_output::CommitObject;

    fn object(n: u8, time: i64, parents: usize, message: &str) -> CommitObject {
        CommitObject {
            id: ObjectId::parse(&format!("{n:02x}").repeat(20)).unwrap(),
            committed_at: time,
            message: message.as_bytes().to_vec(),
            parents,
        }
    }

    // ARZ-51 AC #1: a proper message is a Conventional Commit or git's revert subject; merges are
    // left out; the improper ones come oldest first with their subject.
    #[test]
    fn improper_messages_are_found_and_merges_are_left_out() {
        for message in [
            "feat: a",
            "fix(api)!: b\n\nwhy",
            "chore(deps): c",
            "Revert \"feat: a\"",
        ] {
            assert!(proper(message), "{message}");
        }
        for message in [
            "update stuff",
            "",
            "WIP",
            "feat:no space",
            "feat: ",
            "fixup! feat: a",
            "squash! feat: a",
            "Merge branch 'side'",
            "Revert feat",
            "Revert \"",
            "Revert \" \"",
        ] {
            assert!(!proper(message), "{message:?}");
        }
        let reverts = format!(
            "Revert \"feat: good\"\n\nThis reverts commit {}.\n",
            "ab".repeat(20)
        );
        let found = improper(&[
            object(3, 30, 1, "later bad\n\nbody"),
            object(1, 10, 1, "feat: good"),
            object(2, 20, 2, "Merge branch 'side'"),
            object(4, 5, 0, "initial"),
            object(5, 40, 2, "update stuff"),
            object(6, 50, 2, "Merge pull request #3 from x/y"),
            object(7, 60, 1, &reverts),
            object(8, 70, 1, "Revert \"rewrite billing\""),
        ]);
        assert_eq!(
            found
                .iter()
                .map(|(id, subject)| (id.as_str().get(..2).unwrap().to_owned(), subject.as_str()))
                .collect::<Vec<_>>(),
            [
                ("04".to_owned(), "initial"),
                ("03".to_owned(), "later bad"),
                ("05".to_owned(), "update stuff"),
                ("08".to_owned(), "Revert \"rewrite billing\""),
            ]
        );
    }

    // ARZ-44 AC #1: the body is the message after the subject, without the trailing footers.
    #[test]
    fn the_body_is_the_text_between_subject_and_footers() {
        assert_eq!(body("feat: a\n"), None);
        assert_eq!(body("feat: a"), None);
        assert_eq!(body("feat: a\n\n\n"), None);
        assert_eq!(
            body(
                "feat: a\n\nWhy it matters.  \nSecond line.\n\nMore.\n\nCo-Authored-By: X <x@e.test>\nSigned-off-by: Y <y@e.test>\n"
            ),
            Some("Why it matters.\nSecond line.\n\nMore.".to_owned())
        );
        assert_eq!(
            body(
                "fix(api)!: drop v1\r\n\r\nThe old route.\r\n\r\nBREAKING CHANGE: v1 is gone\nmove to v2\nRefs: #12\n"
            ),
            Some("The old route.".to_owned())
        );
        assert_eq!(body("feat: a\n\nCo-Authored-By: X <x@e.test>\n"), None);
        // A paragraph with prose in it is body, even when a line looks like a footer.
        assert_eq!(
            body("Merge branch 'side'\n\nNote: the merge keeps both.\nIt was clean.\n"),
            Some("Note: the merge keeps both.\nIt was clean.".to_owned())
        );
        assert_eq!(
            body("feat: a\nno blank line before\n"),
            Some("no blank line before".to_owned())
        );
    }

    // ARZ-44 reviews: identity trailers go wherever they stand, a cherry-pick line counts as a
    // trailer, and indented lines and prose that looks like `Token: value` stay.
    #[test]
    fn identity_trailers_go_and_prose_stays() {
        let squash = "feat: x (#12)\n\n* part one\n\nSigned-off-by: Ann <ann@e.test>\n\n* part two\n\nCo-authored-by: Bob <bob@e.test>\n";
        assert_eq!(body(squash), Some("* part one\n\n* part two".to_owned()));
        let picked = "fix: y\n\nWhy.\n\nSigned-off-by: Ann <ann@e.test>\n(cherry picked from commit 0123456789abcdef0123456789abcdef01234567)\n";
        assert_eq!(body(picked), Some("Why.".to_owned()));
        let mixed = "fix: y\n\nWhy.\nReviewed-by: Ann <ann@e.test>\nIt held.\n";
        assert_eq!(body(mixed), Some("Why.\nIt held.".to_owned()));
        assert_eq!(
            body("fix: a\n\nRun:\n\n    cargo test\n"),
            Some("Run:\n\n    cargo test".to_owned())
        );
        assert_eq!(
            body("fix: a\n\nWhy: the export was slow.\n"),
            Some("Why: the export was slow.".to_owned())
        );
        assert_eq!(
            body("Merge pull request #7 from x/y\n\nfeat: add x\n"),
            Some("feat: add x".to_owned())
        );
        assert_eq!(body("fix: a\n\nCloses #4\nChange-Id: I0\n"), None);
        for message in [squash, picked, mixed] {
            assert!(
                !body(message).unwrap_or_default().contains('@'),
                "{message}"
            );
        }
    }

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
