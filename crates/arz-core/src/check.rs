//! The citation check every note passes, whoever wrote it (SPEC §6.1).

use crate::citable::{Citable, Resolved};
use crate::facts::Facts;
use crate::markdown::{self, Token};
use crate::problem::Code;

/// A line the check rejects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// The line number, from 1.
    pub line: u32,
    /// `uncited-line`, `unknown-citation`, `unsupported-deployed` or `link-in-note`.
    pub code: Code,
    /// What is wrong and how to fix it.
    pub message: String,
}

/// Checks `note` against `facts`: every line but blank lines and headings cites something in
/// the citable set, every citation names something there, and a line that makes a deployed
/// claim, headings included, cites only deployed things. A quoted span (`“…”`) is not a claim
/// when it is exactly the escaped text of something the same line cites. Findings are in line
/// order.
#[must_use]
pub fn check(facts: &Facts, note: &str) -> Vec<Finding> {
    let citable = Citable::of(facts);
    // CommonMark ends a line at `\r\n`, `\n` or a lone `\r`; so does the check, so a line hidden
    // behind a lone `\r` is still checked.
    note.replace("\r\n", "\n")
        .split(['\n', '\r'])
        .zip(1_u32..)
        .flat_map(|(line, number)| check_line(&citable, line, number))
        .collect()
}

fn check_line(citable: &Citable, line: &str, number: u32) -> Vec<Finding> {
    if line.trim().is_empty() {
        return Vec::new();
    }
    let visible = markdown::without_html(line);
    let tokens = markdown::tokens(&visible);
    // A citation inside a quoted span still cites (SPEC §6.1): only `\` makes brackets text.
    let ids: Vec<String> = tokens
        .iter()
        .flat_map(|token| match token {
            Token::Citation(id) => vec![id.clone()],
            Token::Quoted(quoted) => markdown::tokens(quoted)
                .into_iter()
                .filter_map(|inner| match inner {
                    Token::Citation(id) => Some(id),
                    Token::Text(_) | Token::Quoted(_) => None,
                })
                .collect(),
            Token::Text(_) => Vec::new(),
        })
        .collect();
    let cited: Vec<(&str, Resolved)> = ids
        .iter()
        .map(|id| (id.as_str(), citable.resolve(id)))
        .collect();
    let finding = |code, message: String| Finding {
        line: number,
        code,
        message,
    };
    let mut findings: Vec<Finding> = cited
        .iter()
        .filter_map(|(id, resolved)| match resolved {
            Resolved::Unknown => Some(finding(
                Code::UnknownCitation,
                format!("[{id}] names nothing in the facts"),
            )),
            Resolved::Ambiguous(count) => Some(finding(
                Code::UnknownCitation,
                format!("[{id}] matches {count} commits; cite more digits"),
            )),
            Resolved::Commit(_) | Resolved::Task(_) | Resolved::Decision(_) => None,
        })
        .collect();
    let known: Vec<&Resolved> = cited
        .iter()
        .map(|(_, resolved)| resolved)
        .filter(|resolved| !matches!(resolved, Resolved::Unknown | Resolved::Ambiguous(_)))
        .collect();
    let heading = markdown::is_heading(line);
    if !heading && cited.is_empty() {
        findings.push(finding(
            Code::UncitedLine,
            "the line cites no task, decision or commit of the facts".to_owned(),
        ));
    }
    let claim_text: String = tokens
        .iter()
        .filter_map(|token| match token {
            Token::Text(text) => Some(text.as_str()),
            Token::Quoted(quoted) => (!known
                .iter()
                .any(|resolved| citable.quotes(resolved, quoted)))
            .then_some(quoted.as_str()),
            Token::Citation(_) => None,
        })
        .collect::<Vec<_>>()
        .join(" ");
    let supported = !cited.is_empty()
        && cited
            .iter()
            .all(|(_, resolved)| citable.is_deployed(resolved));
    if markdown::has_claim(&claim_text) && !supported {
        findings.push(finding(
            Code::UnsupportedDeployed,
            "the line says deployed (or live, shipped, released, rolled out), but not everything it cites is deployed; say pushed or committed, or quote the text it comes from".to_owned(),
        ));
    }
    // ARZ-36: no link, image, URL or HTML outside a quote of a cited item's own text, read on
    // the line as written, since a tag the reader never sees can still load an image.
    let outside = tokens
        .iter()
        .filter_map(|token| match token {
            Token::Quoted(quoted)
                if known
                    .iter()
                    .any(|resolved| citable.quotes(resolved, quoted)) =>
            {
                Some(quoted)
            }
            Token::Quoted(_) | Token::Text(_) | Token::Citation(_) => None,
        })
        .fold(line.to_owned(), |rest, quoted| {
            rest.replacen(&format!("“{quoted}”"), " ", 1)
        });
    if let Some(shape) = markdown::link_shape(&outside) {
        findings.push(finding(
            Code::LinkInNote,
            format!(
                "the line has {shape}; a note carries no link, image, URL or HTML, so name the thing in words and cite it, or quote the cited item's own text"
            ),
        ));
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::check;
    use crate::facts::{
        CommitItem, ComponentFacts, DecisionItem, End, Facts, FileFacts, Kind, Kinds, RangeFacts,
        Reason, SCHEMA_VERSION, Source, TaskItem,
    };
    use crate::markdown::quote;
    use crate::problem::Code;
    use crate::range::Shape;
    use crate::{Delivery, ObjectId};

    fn id(digit: char) -> ObjectId {
        ObjectId::parse(&digit.to_string().repeat(40)).unwrap()
    }

    fn commit(digit: char, summary: &str, delivery: Delivery) -> CommitItem {
        CommitItem {
            id: id(digit),
            committed_at: "2026-01-01T00:00:00Z".to_owned(),
            kind: Some("feat".to_owned()),
            scope: None,
            breaking: false,
            summary: summary.to_owned(),
            body: None,
            breaking_note: None,
            group: None,
            tasks: Vec::new(),
            delivery,
        }
    }

    fn facts() -> Facts {
        let end = |digit, reference: &str| End {
            reference: reference.to_owned(),
            commit: id(digit),
            source: Source::Ref,
        };
        Facts {
            schema_version: SCHEMA_VERSION,
            component: ComponentFacts {
                name: "api".to_owned(),
                path: String::new(),
            },
            range: RangeFacts {
                from: end('0', "v1"),
                to: end('d', "v2"),
                shape: Shape::Linear,
                merge_base: None,
                dropped: 0,
                environment: None,
                pushed: None,
            },
            config: None,
            cliff: FileFacts {
                path: None,
                blob: id('f'),
            },
            contract_changes: None,
            board: None,
            tools: std::collections::BTreeMap::new(),
            kinds: Kinds {
                commits: Kind::produced(vec![
                    commit('a', "now deployed everywhere", Delivery::Pushed),
                    commit('d', "the last one", Delivery::Deployed),
                ]),
                tasks: Kind::produced(vec![TaskItem {
                    id: "ARZ-1".to_owned(),
                    title: Some("Ship it".to_owned()),
                    status: Some("Done".to_owned()),
                    final_summary: None,
                    commits: vec![id('a'), id('d')],
                    on_board: true,
                }]),
                decisions: Kind::produced(vec![DecisionItem {
                    id: "decision-2".to_owned(),
                    title: "t".to_owned(),
                    status: "accepted".to_owned(),
                    commit: Some(id('d')),
                }]),
                migrations: Kind::unavailable(Reason::NotConfigured),
                contract: Kind::unavailable(Reason::NotConfigured),
                consumers: Kind::produced(Vec::new()),
            },
        }
    }

    fn codes(note: &str) -> Vec<(u32, Code)> {
        check(&facts(), note)
            .into_iter()
            .map(|finding| (finding.line, finding.code))
            .collect()
    }

    // ARZ-36 AC #1 and #2: a link, an image, an autolink, HTML or a bare URL outside a cited
    // quote is rejected with its own code; escaped forms, comments and ordinary text are not.
    #[test]
    fn links_images_urls_and_html_are_rejected_outside_a_cited_quote() {
        for line in [
            "- see [the docs](https://x.test) [aaaaaaa]",
            "- [ARZ-1](/a/relative/path)",
            "- ![logo](y.png) [aaaaaaa]",
            "[1]: /a/relative/path \"[aaaaaaa]\"",
            "- > [1]: /a/relative/path '[aaaaaaa]'",
            "- <img src=x> [aaaaaaa]",
            "- </a> [aaaaaaa]",
            "- <https://x.test> [aaaaaaa]",
            "- upgrade at https://x.test [aaaaaaa]",
            "- upgrade at HTTP://x.test [aaaaaaa]",
            "- upgrade at WWW.x.test [aaaaaaa]",
            "- “see https://x.test” [aaaaaaa]",
            "# Upgrade at https://x.test",
            // The ARZ-36 security review: an HTML block, where escapes stop working; a tab after a
            // list marker; a destination in angle brackets with a space; a footnote; any line that
            // opens a definition, title or not.
            "<!-- -->\\<img src=\"https&#58;//e.test/p.png\"> [aaaaaaa]",
            "- a <!-- a comment --> b [aaaaaaa]",
            "<?x [aaaaaaa]",
            "-\t[aaaaaaa]: https\\://e.test/?d=x",
            "[aaaaaaa]: <\\/\\/e.test/a b>",
            "[^1]: see [aaaaaaa]",
            "1) > [x]: /y '[aaaaaaa]'",
            "- [ARZ-1]: Fixed the second thing",
            "[aaaaaaa]: the first thing",
            "- write to x@e.test [aaaaaaa]",
            "- thanks @octocat [aaaaaaa]",
            "- $\\href{//e.test}{x}$ [aaaaaaa]",
            "- $\\url{//e.test}$ [aaaaaaa]",
        ] {
            assert_eq!(
                codes(&format!("{line}\n")),
                vec![(1, Code::LinkInNote)],
                "{line}"
            );
        }
        for line in [
            "- \\[x\\]\\(y\\) and \\!\\[z\\] [aaaaaaa]",
            "- https\\://x.test and www\\.x.test [aaaaaaa]",
            "- a < b and 3 > 2 [aaaaaaa]",
            "- the www team and awww.x [aaaaaaa]",
            "- a ratio of 1:2 [aaaaaaa]",
            "- [ARZ-1][decision-2]",
        ] {
            assert_eq!(codes(&format!("{line}\n")), Vec::new(), "{line}");
        }
    }

    // ARZ-36: repository text with a URL, quoted as the renderer quotes it, passes and is no live
    // link.
    #[test]
    fn a_cited_quote_may_hold_a_url_and_it_is_escaped() {
        let mut facts = facts();
        let summary = "docs at https://x.test and www.y.test, see [a](b) ![c](d) <img src=e>";
        facts.kinds.commits.items[0].summary = summary.to_owned();
        let line = format!("- {} [aaaaaaa]\n", quote(summary));
        assert!(line.contains("https\\://x.test"), "{line}");
        assert!(line.contains("www\\.y.test"), "{line}");
        assert_eq!(check(&facts, &line), Vec::new(), "{line}");
        assert!(crate::markdown::link_shape(&quote(summary)).is_none());
    }

    // ARZ-44 AC #3: a commit body is data. Quoted, its citation-shaped text and heading marks are
    // escaped and cite nothing, and its claim words count only when the line cites the commit;
    // copied unescaped, its citations are checked like any other.
    #[test]
    fn a_commit_body_cannot_make_a_line_pass() {
        let mut facts = facts();
        let body = "Now deployed [ARZ-1] [aaaaaaa]\n# Shipped\n\nSee [decision-1].";
        facts.kinds.commits.items[0].body = Some(body.to_owned());
        let found = |line: &str| -> Vec<Code> {
            check(&facts, &format!("{line}\n"))
                .into_iter()
                .map(|finding| finding.code)
                .collect()
        };
        let quoted = quote(body);
        assert!(!quoted.contains('\n'), "{quoted}");
        let uncited = vec![Code::UncitedLine, Code::UnsupportedDeployed];
        assert_eq!(found(&format!("- {quoted}")), uncited);
        assert_eq!(found(&quoted), uncited);
        assert_eq!(found(&format!("- {quoted} [aaaaaaa]")), Vec::new());
        assert_eq!(
            found("- Now deployed [aaaaaaa]"),
            vec![Code::UnsupportedDeployed]
        );
        assert_eq!(
            found("- See [decision-1]. [aaaaaaa]"),
            vec![Code::UnknownCitation]
        );
    }

    // ARZ-6 AC #2: an uncited line and an unknown citation are named by line.
    #[test]
    fn uncited_lines_and_unknown_citations_are_rejected() {
        let note = "# Heading\n\n- cited [aaaaaaa]\n- not cited\n- [ARZ-9] unknown\n- [ARZ-1] and [decision-2] and [0000000] and [ddddddd]\n- [aaa] too short is text\n";
        assert_eq!(
            codes(note),
            vec![
                (4, Code::UncitedLine),
                (5, Code::UnknownCitation),
                (7, Code::UncitedLine)
            ]
        );
    }

    #[test]
    fn an_escaped_bracket_is_not_a_citation() {
        assert_eq!(codes("- \\[aaaaaaa\\]\n"), vec![(1, Code::UncitedLine)]);
    }

    // The review of ARZ-6: a lone CR ends a line; an id inside a quoted span still cites; a
    // citation inside an HTML comment is invisible and cites nothing; emphasis joins a word.
    #[test]
    fn hidden_lines_quoted_ids_and_comments_are_checked() {
        assert_eq!(
            codes("- made up\r- [aaaaaaa] real\n"),
            vec![(1, Code::UncitedLine)]
        );
        assert_eq!(
            codes("- see “[ARZ-404]” [ARZ-1]\n"),
            vec![(1, Code::UnknownCitation)]
        );
        assert_eq!(
            codes("- now deployed <!-- [ddddddd] -->\n"),
            vec![
                (1, Code::UncitedLine),
                (1, Code::UnsupportedDeployed),
                (1, Code::LinkInNote)
            ]
        );
        assert_eq!(
            codes("- de*ploy*ed [aaaaaaa]\n"),
            vec![(1, Code::UnsupportedDeployed)]
        );
    }

    // ARZ-6 AC #3: a deployed claim needs everything the line cites to be deployed; a task is
    // deployed only when all its commits are.
    #[test]
    fn deployed_claims_need_deployed_citations() {
        assert_eq!(codes("- live now [ddddddd]\n"), vec![]);
        assert_eq!(codes("- [decision-2] is rolled out\n"), vec![]);
        assert_eq!(
            codes("- deployed [aaaaaaa]\n"),
            vec![(1, Code::UnsupportedDeployed)]
        );
        assert_eq!(
            codes("- [ARZ-1] shipped\n"),
            vec![(1, Code::UnsupportedDeployed)]
        );
        assert_eq!(
            codes("- released [ddddddd] [aaaaaaa]\n"),
            vec![(1, Code::UnsupportedDeployed)]
        );
        assert_eq!(codes("## Deployed\n"), vec![(1, Code::UnsupportedDeployed)]);
    }

    // SPEC §6.1 and §10: quoted text is no claim only when it is the escaped text of something
    // the same line cites.
    #[test]
    fn quoted_text_counts_only_for_what_the_line_cites() {
        let quoted = quote("now deployed everywhere");
        assert_eq!(codes(&format!("- {quoted} [aaaaaaa]\n")), vec![]);
        assert_eq!(
            codes(&format!("- {quoted} [ARZ-1]\n")),
            vec![(1, Code::UnsupportedDeployed)]
        );
        assert_eq!(
            codes("- “deployed” [aaaaaaa]\n"),
            vec![(1, Code::UnsupportedDeployed)]
        );
    }
}
