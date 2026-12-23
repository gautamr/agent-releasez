//! The Markdown of a note as renderers write it and the check reads it (SPEC §6.1).
//!
//! A renderer escapes text from the facts with [`escape`] and marks it as quoted with
//! [`quote`]: `“…”`. The check splits each line into [`Token`]s, so a citation inside escaped
//! text is never a citation, and a quoted span is known by its exact bytes.

/// The characters a renderer escapes with `\` in text from the facts.
const ESCAPED: [char; 11] = ['\\', '[', ']', '<', '>', '`', '*', '_', '!', '“', '”'];

/// Escapes text from the facts for a note: `\`, `[`, `]`, `<`, `>`, `` ` ``, `*`, `_`, `!`, `“`
/// and `”` are preceded by `\`, so are the `:` of `://` and the `.` of a word-starting `www.`, a
/// `#` that would start the text by `\`, and every line break
/// becomes a space, so the text stays on its own line and can neither forge a citation, nor end
/// a quoted span, nor become a heading, a link, an image or HTML.
///
/// ```
/// use arz_core::markdown::escape;
///
/// assert_eq!(escape("# [deadbeef] <b>\nnext"), r"\# \[deadbeef\] \<b\> next");
/// ```
#[must_use]
pub fn escape(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    if text.starts_with('#') {
        out.push('\\');
    }
    for (at, &character) in chars.iter().enumerate() {
        match character {
            '\n' | '\r' => out.push(' '),
            c if ESCAPED.contains(&c) || starts_autolink(&chars, at) => {
                out.push('\\');
                out.push(c);
            }
            c => out.push(c),
        }
    }
    out
}

/// Whether the character at `at` is the `:` of a `://` or the `.` of a `www.` that starts a
/// word: escaped, neither becomes a link GitHub makes from plain text (ARZ-36).
fn starts_autolink(chars: &[char], at: usize) -> bool {
    match chars.get(at) {
        Some(':') => chars.get(at + 1..at + 3) == Some(&['/', '/'][..]),
        Some('.') => at
            .checked_sub(3)
            .is_some_and(|start| starts_www(chars, start)),
        _ => false,
    }
}

/// Whether the line opens a `CommonMark` link reference definition or footnote: after any block
/// quote and list markers, an unescaped `[` whose label closes with `]:`. Any such line is taken
/// for one, title or not, since a definition's destination may sit on the next line or in `<…>`
/// with spaces; `[ARZ-1]: Fixed it` is refused with it, and `- Fixed it [ARZ-1]` says the same.
fn is_reference_definition(line: &str) -> bool {
    let mut rest = line.trim_start_matches([' ', '\t']);
    loop {
        let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let marker = if rest.starts_with(['>', '-', '*', '+']) {
            rest.get(1..)
        } else if digits > 0 {
            rest.get(digits..)
                .and_then(|after| after.strip_prefix(['.', ')']))
        } else {
            None
        };
        // A marker counts when a space, a tab or the end follows it; `>` needs nothing after it.
        match marker.filter(|after| {
            rest.starts_with('>') || after.is_empty() || after.starts_with([' ', '\t'])
        }) {
            Some(after) => rest = after.trim_start_matches([' ', '\t']),
            None => break,
        }
    }
    let Some(label) = rest.strip_prefix('[') else {
        return false;
    };
    let chars: Vec<char> = label.chars().collect();
    let mut at = 0;
    loop {
        match chars.get(at) {
            Some('\\') => at += 2,
            Some(']') => return at > 0 && chars.get(at + 1) == Some(&':'),
            Some(_) => at += 1,
            None => return false,
        }
    }
}

/// Whether `www.` (any case) starts a word at `at`.
fn starts_www(chars: &[char], at: usize) -> bool {
    let www = chars.get(at..at + 4).is_some_and(|four| {
        four.iter()
            .zip(['w', 'w', 'w', '.'])
            .all(|(have, want)| have.eq_ignore_ascii_case(&want))
    });
    let word_start = at
        .checked_sub(1)
        .and_then(|before| chars.get(before))
        .is_none_or(|before| !before.is_alphanumeric());
    www && word_start
}

/// What in `text` a rendered note would show as a link, an image, a URL or HTML, read with its
/// escapes: an unescaped `](` or `![`, a `<` before a letter, `/`, `!` or `?` (HTML, a comment or
/// an autolink), a `://`, a `www.` that starts a word, an `@` before a letter or digit (an e-mail
/// address or an @-mention, which GitHub links), or a line that is a link reference definition,
/// which a `[text][label]` would link to, or a math `\href` or `\url` (SPEC §6.1). `None` when there is none.
///
/// ```
/// use arz_core::markdown::{escape, link_shape};
///
/// assert_eq!(link_shape("see https://x.test"), Some("a URL"));
/// assert_eq!(link_shape(&escape("see https://x.test or [a](b)")), None);
/// ```
#[must_use]
pub fn link_shape(text: &str) -> Option<&'static str> {
    if is_reference_definition(text) {
        return Some("a link reference definition");
    }
    // GitHub renders `$…$` as math, where these make links whatever the Markdown escapes say.
    if text.contains("\\href") || text.contains("\\url") {
        return Some("a math link");
    }
    let chars: Vec<char> = text.chars().collect();
    let mut at = 0;
    while let Some(&character) = chars.get(at) {
        if character == '\\' {
            at += 2;
            continue;
        }
        let next = chars.get(at + 1).copied();
        let found = match (character, next) {
            (']', Some('(')) => Some("a Markdown link"),
            ('!', Some('[')) => Some("an image"),
            // A tag, an autolink, a comment, a declaration or a processing instruction: at the
            // start of a line the last three open an HTML block, where escapes stop working.
            ('<', Some(after))
                if after.is_ascii_alphabetic() || matches!(after, '/' | '!' | '?') =>
            {
                Some("HTML or an autolink")
            }
            (':', Some('/')) if chars.get(at + 2) == Some(&'/') => Some("a URL"),
            ('w' | 'W', _) if starts_www(&chars, at) => Some("a URL"),
            ('@', Some(after)) if after.is_alphanumeric() || after == '_' => {
                Some("an e-mail address or an @-mention")
            }
            _ => None,
        };
        if found.is_some() {
            return found;
        }
        at += 1;
    }
    None
}

/// Text from the facts, escaped and marked as quoted: `“<escaped>”`.
#[must_use]
pub fn quote(text: &str) -> String {
    format!("“{}”", escape(text))
}

/// A piece of a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    /// Plain text, with escapes resolved.
    Text(String),
    /// The content of `[…]` when it has the shape of an id (task, decision or commit).
    Citation(String),
    /// The content of `“…”` exactly as written, escapes kept.
    Quoted(String),
}

/// Whether the line is a heading: up to three spaces, one to six `#`, then a space or the end.
#[must_use]
pub fn is_heading(line: &str) -> bool {
    let indent = line.len() - line.trim_start_matches(' ').len();
    let rest = line.trim_start_matches(' ');
    let hashes = rest.len() - rest.trim_start_matches('#').len();
    indent <= 3
        && (1..=6).contains(&hashes)
        && rest
            .get(hashes..)
            .is_some_and(|after| after.is_empty() || after.starts_with([' ', '\t']))
}

/// Whether bracket content has the shape of an id: a commit prefix (7 to 64 lowercase hex
/// digits), a decision (`decision-<n>`) or a task (`<prefix>-<n>` or `<prefix>-<n>.<m>…`).
#[must_use]
pub fn is_id_shaped(content: &str) -> bool {
    let hex = (7..=64).contains(&content.len())
        && content
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    let numbered = content.rsplit_once('-').is_some_and(|(prefix, number)| {
        prefix.starts_with(|c: char| c.is_ascii_alphabetic())
            && prefix.chars().all(|c| c.is_ascii_alphanumeric())
            && !number.is_empty()
            && number
                .split('.')
                .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
    });
    hex || numbered
}

/// The line with its unescaped HTML comments and tags removed, as a reader sees it once the
/// note is rendered: a citation inside `<!-- -->` is invisible and so cites nothing, and
/// `de<b></b>ployed` reads as `deployed`. A comment left open runs to the end of the line.
#[must_use]
pub fn without_html(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::with_capacity(line.len());
    let mut at = 0;
    while let Some(&character) = chars.get(at) {
        let opens_comment = chars.get(at..at + 4) == Some(&['<', '!', '-', '-'][..]);
        let opens_tag = chars
            .get(at + 1)
            .is_some_and(|c| c.is_ascii_alphabetic() || *c == '/');
        match character {
            '\\' => {
                out.push('\\');
                if let Some(&next) = chars.get(at + 1) {
                    out.push(next);
                }
                at += 2;
            }
            '<' if opens_comment => {
                at = (at + 4..chars.len())
                    .find(|&end| chars.get(end..end + 3) == Some(&['-', '-', '>'][..]))
                    .map_or(chars.len(), |end| end + 3);
            }
            '<' if opens_tag => {
                if let Some(end) = (at + 1..chars.len()).find(|&end| chars.get(end) == Some(&'>')) {
                    at = end + 1;
                } else {
                    out.push('<');
                    at += 1;
                }
            }
            c => {
                out.push(c);
                at += 1;
            }
        }
    }
    out
}

/// Splits a line into text, citations and quoted spans. A `\` makes the next character plain
/// text; `[…]` whose content is not id-shaped, and a `[` or `“` with no closing partner, are
/// plain text too.
#[must_use]
pub fn tokens(line: &str) -> Vec<Token> {
    let chars: Vec<char> = line.chars().collect();
    let mut out = Vec::new();
    let mut text = String::new();
    let mut at = 0;
    while let Some(&character) = chars.get(at) {
        match character {
            '\\' => {
                if let Some(&next) = chars.get(at + 1) {
                    text.push(next);
                    at += 2;
                } else {
                    text.push('\\');
                    at += 1;
                }
            }
            '[' => {
                if let Some(end) = closing(&chars, at + 1, ']', Some('[')) {
                    let content: String =
                        chars.get(at + 1..end).unwrap_or_default().iter().collect();
                    if is_id_shaped(&content) {
                        flush(&mut out, &mut text);
                        out.push(Token::Citation(content));
                    } else {
                        text.push('[');
                        text.push_str(&content);
                        text.push(']');
                    }
                    at = end + 1;
                } else {
                    text.push('[');
                    at += 1;
                }
            }
            '“' => {
                if let Some(end) = closing(&chars, at + 1, '”', None) {
                    flush(&mut out, &mut text);
                    out.push(Token::Quoted(
                        chars.get(at + 1..end).unwrap_or_default().iter().collect(),
                    ));
                    at = end + 1;
                } else {
                    text.push('“');
                    at += 1;
                }
            }
            c => {
                text.push(c);
                at += 1;
            }
        }
    }
    flush(&mut out, &mut text);
    out
}

/// The index of the first unescaped `close` from `start`, or `None`; an unescaped `stop` before
/// it ends the search.
fn closing(chars: &[char], start: usize, close: char, stop: Option<char>) -> Option<usize> {
    let mut at = start;
    while let Some(&character) = chars.get(at) {
        match character {
            '\\' => at += 2,
            c if c == close => return Some(at),
            c if Some(c) == stop => return None,
            _ => at += 1,
        }
    }
    None
}

fn flush(out: &mut Vec<Token>, text: &mut String) {
    if !text.is_empty() {
        out.push(Token::Text(std::mem::take(text)));
    }
}

/// The words that make a line a deployed claim (SPEC §6.1).
const CLAIMS: [&[&str]; 5] = [
    &["deployed"],
    &["live"],
    &["shipped"],
    &["released"],
    &["rolled", "out"],
];

/// Whether `text` holds a deployed claim: one of the claim words, matched case-insensitively on
/// word boundaries (`rolled out` as two words with any space between). Emphasis and code marks
/// (`*`, `~`, `` ` ``) and format characters (soft hyphens, zero-width joiners) are dropped
/// first, since they vanish when the note is rendered: `de*ploy*ed` reads as `deployed`.
#[must_use]
pub fn has_claim(text: &str) -> bool {
    let lower: String = text
        .chars()
        .filter(|&c| !matches!(c, '*' | '~' | '`') && !crate::text::is_format(c))
        .collect::<String>()
        .to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|word| !word.is_empty())
        .collect();
    // `_` joins words in Markdown source, but renders as text; split on it too so `_live_`
    // is the word `live`.
    let words: Vec<&str> = words
        .iter()
        .flat_map(|word| word.split('_'))
        .filter(|word| !word.is_empty())
        .collect();
    (0..words.len()).any(|at| {
        CLAIMS
            .iter()
            .any(|claim| words.get(at..at + claim.len()) == Some(*claim))
    })
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::{Token, escape, has_claim, is_heading, quote, tokens};

    #[test]
    fn escaped_text_holds_no_citation_and_no_quote_end() {
        let hostile = "[deadbeef] [ARZ-1] ”deployed“ \\[x\\] # head\n# line";
        let line = format!("- {} [abcdef0]", quote(hostile));
        let found = tokens(&line);
        assert_eq!(
            found,
            vec![
                Token::Text("- ".to_owned()),
                Token::Quoted(escape(hostile)),
                Token::Text(" ".to_owned()),
                Token::Citation("abcdef0".to_owned()),
            ]
        );
    }

    #[test]
    fn brackets_that_are_not_ids_are_text() {
        assert_eq!(
            tokens("[x] [1] [link](u) [ARZ-2.1] [decision-3]"),
            vec![
                Token::Text("[x] [1] [link](u) ".to_owned()),
                Token::Citation("ARZ-2.1".to_owned()),
                Token::Text(" ".to_owned()),
                Token::Citation("decision-3".to_owned()),
            ]
        );
        assert_eq!(tokens(r"\[ARZ-1]"), vec![Token::Text("[ARZ-1]".to_owned())]);
    }

    #[test]
    fn headings_follow_commonmark() {
        assert!(is_heading("# Changes"));
        assert!(is_heading("   ### x"));
        assert!(is_heading("##"));
        assert!(!is_heading("#hashtag"));
        assert!(!is_heading("    # code"));
        assert!(!is_heading("\\# escaped"));
        assert!(!is_heading("####### seven"));
    }

    #[test]
    fn claims_are_words_not_parts_of_words() {
        for claim in [
            "Deployed today",
            "now LIVE.",
            "it shipped",
            "released!",
            "rolled  out",
            "_live_",
        ] {
            assert!(has_claim(claim), "{claim}");
        }
        for not in [
            "olive",
            "deployment",
            "delivery",
            "release",
            "rolled back out",
            "relive",
        ] {
            assert!(!has_claim(not), "{not}");
        }
        // The review of ARZ-6: marks and invisible characters that vanish when rendered.
        for hidden in [
            "de*ploy*ed",
            "l~~i~~ve",
            "ship`ped`",
            "de\u{AD}ployed",
            "li\u{200D}ve",
        ] {
            assert!(has_claim(hidden), "{hidden}");
        }
    }

    #[test]
    fn html_comments_and_tags_are_removed_but_escaped_ones_stay() {
        use super::without_html;
        assert_eq!(without_html("a <!-- [ddddddd] --> b"), "a  b");
        assert_eq!(without_html("de<b></b>ployed"), "deployed");
        assert_eq!(without_html("open <!-- to the end"), "open ");
        assert_eq!(without_html(r"\<b\> 1 < 2"), r"\<b\> 1 < 2");
    }

    proptest! {
        // Escaping loses nothing but line breaks: read back, escaped text is the text itself,
        // so no character a renderer must escape (`<`, `[`, `!` …) can be dropped unnoticed.
        #[test]
        fn escaped_text_reads_back_as_itself(text in "[^\n\r]{1,24}") {
            let read = tokens(&escape(&text));
            prop_assert_eq!(read, vec![Token::Text(text.clone())]);
        }

        // Escaped and quoted text is always one quoted span, whatever it holds.
        #[test]
        fn quoted_text_is_one_span(text in "[\\PC\n\\[\\]“”\\\\#]{0,24}") {
            let found = tokens(&quote(&text));
            prop_assert_eq!(found, vec![Token::Quoted(escape(&text))]);
        }
    }
}
