//! The few YAML forms a Backlog.md file uses for its top-level scalars: plain, single-quoted and
//! double-quoted values, and literal (`|`) and folded (`>`) blocks, each possibly over several
//! lines. Anything else is not read; arz never needs a full YAML parser for a board.

/// The value of the top-level `key`, or `None` when the key is absent or its value is written
/// in a form this reader does not take (a sequence, a mapping, a bad escape).
pub(crate) fn scalar(yaml: &str, key: &str) -> Option<String> {
    let mut lines = yaml.lines();
    let rest = lines.by_ref().find_map(|line| value_after_key(line, key))?;
    let continuation: Vec<&str> = lines
        .take_while(|line| line.trim().is_empty() || line.starts_with([' ', '\t']))
        .collect();
    let rest = rest.trim();
    match rest.chars().next() {
        Some('|' | '>') => Some(block(rest.starts_with('>'), &continuation)),
        Some('"') => quoted(&joined(rest, &continuation), '"'),
        Some('\'') => quoted(&joined(rest, &continuation), '\''),
        Some('[' | '{' | '&' | '*' | '!') => None,
        _ => Some(plain(rest, &continuation)),
    }
}

fn value_after_key<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let after = line.strip_prefix(key)?.trim_start_matches([' ', '\t']);
    let value = after.strip_prefix(':')?;
    (value.is_empty() || value.starts_with([' ', '\t'])).then_some(value)
}

fn joined(first: &str, continuation: &[&str]) -> String {
    std::iter::once(first)
        .chain(continuation.iter().copied())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Folds the lines of a multi-line flow scalar: a line break between two lines becomes a space,
/// and each empty line between them a newline.
fn fold<'a>(lines: impl IntoIterator<Item = &'a str>) -> String {
    let mut out = String::new();
    let mut pending_breaks = 0_usize;
    let mut started = false;
    for line in lines {
        if line.is_empty() {
            pending_breaks += 1;
            continue;
        }
        if started {
            if pending_breaks == 0 {
                out.push(' ');
            } else {
                out.extend(std::iter::repeat_n('\n', pending_breaks));
            }
        }
        out.push_str(line);
        pending_breaks = 0;
        started = true;
    }
    out
}

fn plain(first: &str, continuation: &[&str]) -> String {
    fold(
        std::iter::once(first)
            .chain(continuation.iter().copied())
            .map(|line| strip_comment(line).trim()),
    )
}

fn strip_comment(line: &str) -> &str {
    if line.starts_with('#') {
        return "";
    }
    line.split_once(" #")
        .or_else(|| line.split_once("\t#"))
        .map_or(line, |(value, _)| value)
}

/// A literal or folded block scalar, with its indentation removed and its trailing line breaks
/// dropped.
fn block(folded: bool, lines: &[&str]) -> String {
    let indent = lines
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.len() - line.trim_start_matches([' ', '\t']).len())
        .min()
        .unwrap_or(0);
    let unindented: Vec<&str> = lines
        .iter()
        .map(|line| line.get(indent..).unwrap_or(""))
        .collect();
    let text = if folded {
        fold(unindented.iter().map(|line| line.trim_end()))
    } else {
        unindented.join("\n")
    };
    text.trim_end().to_owned()
}

/// A single- or double-quoted scalar, folded over lines, up to its closing quote.
fn quoted(text: &str, quote: char) -> Option<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().skip(1).peekable();
    let mut closed = false;
    // Whether the line break at the end of the current line was escaped with `\`.
    let mut joined = false;
    while let Some(character) = chars.next() {
        match (quote, character) {
            ('\'', '\'') if chars.peek() == Some(&'\'') => {
                chars.next();
                current.push('\'');
            }
            (_, c) if c == quote => {
                closed = true;
                break;
            }
            ('"', '\\') => match chars.next()? {
                '\n' => {
                    joined = true;
                    let line = std::mem::take(&mut current);
                    lines.push(line);
                }
                escape => current.push(unescape(escape, &mut chars)?),
            },
            (_, '\n') => {
                let line = std::mem::take(&mut current);
                lines.push(line);
            }
            (_, c) => current.push(c),
        }
    }
    if !closed {
        return None;
    }
    lines.push(current);
    let trimmed: Vec<&str> = lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            let line = if index == 0 {
                line.as_str()
            } else {
                line.trim_start()
            };
            if index + 1 == lines.len() {
                line
            } else {
                line.trim_end()
            }
        })
        .collect();
    if joined {
        // An escaped line break joins the lines with nothing between them. Folding and escaped
        // breaks rarely mix in a board file; when they do, joining keeps every character.
        return Some(trimmed.concat());
    }
    Some(fold_keeping_edges(&trimmed))
}

/// Like [`fold`], but an empty first or last line is part of the value's edges, not a break.
fn fold_keeping_edges(lines: &[&str]) -> String {
    match lines {
        [] => String::new(),
        [only] => (*only).to_owned(),
        _ => fold(lines.iter().copied()),
    }
}

fn unescape(escape: char, rest: &mut impl Iterator<Item = char>) -> Option<char> {
    let hex = |rest: &mut dyn Iterator<Item = char>, digits: usize| {
        let text: String = rest.take(digits).collect();
        (text.len() == digits)
            .then(|| u32::from_str_radix(&text, 16).ok())
            .flatten()
            .and_then(char::from_u32)
    };
    match escape {
        '0' => Some('\0'),
        'a' => Some('\u{7}'),
        'b' => Some('\u{8}'),
        't' | '\t' => Some('\t'),
        'n' => Some('\n'),
        'v' => Some('\u{b}'),
        'f' => Some('\u{c}'),
        'r' => Some('\r'),
        'e' => Some('\u{1b}'),
        ' ' => Some(' '),
        '"' => Some('"'),
        '/' => Some('/'),
        '\\' => Some('\\'),
        'N' => Some('\u{85}'),
        '_' => Some('\u{a0}'),
        'L' => Some('\u{2028}'),
        'P' => Some('\u{2029}'),
        'x' => hex(rest, 2),
        'u' => hex(rest, 4),
        'U' => hex(rest, 8),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::scalar;

    #[test]
    fn reads_plain_and_quoted_values() {
        let yaml =
            "id: ARZ-4\ntitle: 'It''s here'\nstatus: \"In \\\"Progress\\\" \\u00e9\"\nempty:\n";
        assert_eq!(scalar(yaml, "id").as_deref(), Some("ARZ-4"));
        assert_eq!(scalar(yaml, "title").as_deref(), Some("It's here"));
        assert_eq!(
            scalar(yaml, "status").as_deref(),
            Some("In \"Progress\" \u{e9}")
        );
        assert_eq!(scalar(yaml, "empty").as_deref(), Some(""));
        assert_eq!(scalar(yaml, "missing"), None);
    }

    #[test]
    fn reads_folded_and_literal_blocks() {
        let yaml = "title: >-\n  Add tasks and decisions\n  from the board\nnext: x\nbody: |\n  one\n    two\n\nafter: y\n";
        assert_eq!(
            scalar(yaml, "title").as_deref(),
            Some("Add tasks and decisions from the board")
        );
        assert_eq!(scalar(yaml, "body").as_deref(), Some("one\n  two"));
        assert_eq!(scalar(yaml, "after").as_deref(), Some("y"));
    }

    #[test]
    fn folds_quoted_and_plain_values_over_lines() {
        let yaml = "a: \"one\n  two\n\n  three\"\nb: plain words\n  continue here # a comment\nc: 'x\n  y'\n";
        assert_eq!(scalar(yaml, "a").as_deref(), Some("one two\nthree"));
        assert_eq!(
            scalar(yaml, "b").as_deref(),
            Some("plain words continue here")
        );
        assert_eq!(scalar(yaml, "c").as_deref(), Some("x y"));
    }

    #[test]
    fn only_top_level_keys_count() {
        let yaml = "labels:\n  - id: nested\nid: top\n";
        assert_eq!(scalar(yaml, "id").as_deref(), Some("top"));
        assert_eq!(scalar("identity: x\n", "id"), None);
    }

    #[test]
    fn refuses_forms_it_does_not_read() {
        assert_eq!(scalar("id: [a, b]\n", "id"), None);
        assert_eq!(scalar("id: \"open\n", "id"), None);
        assert_eq!(scalar("id: \"bad \\q escape\"\n", "id"), None);
    }

    #[test]
    fn an_escaped_line_break_joins_lines() {
        assert_eq!(
            scalar("a: \"one\\\n  two\"\n", "a").as_deref(),
            Some("onetwo")
        );
    }
}
