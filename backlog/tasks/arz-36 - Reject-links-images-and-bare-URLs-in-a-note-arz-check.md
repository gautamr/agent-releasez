---
id: ARZ-36
title: 'Reject links, images and bare URLs in a note: arz check'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-22T19:54:00Z'
updated_date: '2026-12-23T20:55:00Z'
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
- [ ] #1 arz check rejects a line with a Markdown link, an image or an autolink outside a cited quote, with its own code (unit and command tests)
- [ ] #2 arz check rejects a bare http or https URL outside a cited quote, or the owner's decision on it is recorded in SPEC §6.1 (test)
- [ ] #3 Every note arz render writes still passes the check (the existing property test)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-23 (ARZ-13 security review): mode 3 now writes notes with no person in the loop, so an injected commit message can get a cited line with an image or link that leaks facts when the note is rendered. This makes ARZ-36 the first follow-up before mode 3 is used on private repositories.

2026-12-23: the owner asked to finish ARZ-36, then ARZ-44 to ARZ-46, one by one, which settles the owner decision. Recommended choices applied: (1) arz check rejects, with its own code link-in-note, an unescaped Markdown link or image (](, ][, ![), an HTML tag or autolink (< then a letter or /), a URL (an unescaped :// or www.) anywhere outside a quoted span that is exactly the escaped text of an item the line cites; HTML comments stay allowed and invisible; (2) inside such a quote a URL is allowed, and the renderer's escape writes :// as \:// and www. as www\. so GitHub cannot make it a live link; (3) bare email addresses are not rejected (they open a mail program, they fetch nothing).
<!-- SECTION:NOTES:END -->
