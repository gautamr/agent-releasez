---
id: ARZ-36
title: 'Reject links, images and bare URLs in a note: arz check'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-22T19:54:00Z'
updated_date: '2026-12-24T01:01:00Z'
labels:
  - discovered
milestone: m-0
dependencies:
  - ARZ-8
priority: medium
type: feature
ordinal: 35000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found in the ARZ-8 security review (22 Dec). The writer prompt forbids links, images and HTML, but arz check strips HTML and accepts Markdown links, images and bare URLs. In modes 2 and 3 a commit message can steer a model into a cited line such as "upgrade at https://..."; the check passes it and GitHub renders a live link in the published note. The prompt is guidance, not a control, so the check must enforce it before ARZ-12 and ARZ-13 embed the prompt. A changed note rule is an owner decision: which shapes are rejected, and whether a URL inside an escaped, cited quote of repository text stays allowed. Relies on ARZ-8.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 arz check rejects a line with a Markdown link, an image or an autolink outside a cited quote, with its own code (unit and command tests)
- [x] #2 arz check rejects a bare http or https URL outside a cited quote, or the owner's decision on it is recorded in SPEC §6.1 (test)
- [x] #3 Every note arz render writes still passes the check (the existing property test)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-23 (ARZ-13 security review): mode 3 now writes notes with no person in the loop, so an injected commit message can get a cited line with an image or link that leaks facts when the note is rendered. This makes ARZ-36 the first follow-up before mode 3 is used on private repositories.

2026-12-23: the owner asked to finish ARZ-36, then ARZ-44 to ARZ-46, one by one, which settles the owner decision. Recommended choices applied: (1) arz check rejects, with its own code link-in-note, an unescaped Markdown link or image (](, ][, ![), an HTML tag or autolink (< then a letter or /), a URL (an unescaped :// or www.) anywhere outside a quoted span that is exactly the escaped text of an item the line cites; HTML comments stay allowed and invisible; (2) inside such a quote a URL is allowed, and the renderer's escape writes :// as \:// and www. as www\. so GitHub cannot make it a live link; (3) bare email addresses are not rejected (they open a mail program, they fetch nothing).

Evidence (2026-12-23):
- Tests first: check.rs links_images_urls_and_html_are_rejected_outside_a_cited_quote and a_cited_quote_may_hold_a_url_and_it_is_escaped; crates/arz/tests/notes.rs check_rejects_... now expects link-in-note for a URL, an image, a Markdown link and an autolink (exit 1).
- AC1/AC2: mise run test exit 0 (304 tests); the unit test covers links, images, reference definitions (tab after a list marker, <...> destination with a space), footnotes, HTML comments opening an HTML block, autolinks, bare http/HTTP/www URLs, e-mail addresses, @-mentions and math \href/\url.
- AC3: rendered notes still pass (notes::rendered_notes_pass_the_check and the render property test with URL, link and HTML attack strings in arbitrary.rs).
- Every line that passes arz check in a 41-line attack set was rendered through GitHub's markdown API (gh api markdown, mode gfm): none produced a link, image or HTML element.
- mise run lint exit 0; mise run rust:ci exit 0 (80 crates, no new dependency).
- Reviews: security-reviewer found three bypasses (HTML block after <!--, tab after a list marker, <...> destination); architect-review found the same definition gap and asked for prompt escapes and command tests. All fixed in the second commit.
- Decisions changed by the review: HTML comments are now rejected too (a line starting <!-- opens an HTML block where escapes stop working); e-mail addresses and @-mentions are rejected outside quotes (GitHub links them and a mention notifies); any line opening [label]: is taken for a definition.
- Compatibility: rendered bytes change for a summary with :// or www. (now \: and \.); notes rendered by an earlier arz fail the new check.

Landed on main as e343f11 (PR #11, merged 2026-12-24) after all six required checks passed.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
arz check rejects a note line with link-in-note (exit 1) when, outside a quote of a cited item's own escaped text, it has an inline link or image, HTML of any kind (comments included), an autolink, a ://, a word-starting www., an e-mail address or @-mention, a math \href or \url, or opens a link reference definition or footnote. The renderer escapes the : of :// and the . of www., so URLs in quoted commit text are no live links and every rendered note still passes. SPEC 6.1 and 7.1, usage and the writer prompt state the rule. Checks: mise run lint 0, mise run test 0 (304), mise run rust:ci 0; passing lines verified against GitHub's markdown API. Open: ARZ-47 (mentions and e-mail addresses inside quoted repository text still link on GitHub).
<!-- SECTION:FINAL_SUMMARY:END -->
