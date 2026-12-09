---
id: ARZ-23
title: Decide whether schemars meets the dependency intake bar
status: To Do
assignee: []
created_date: '2026-12-09T17:08:00Z'
labels:
  - owner:human
  - needs:owner-approval
milestone: m-0
dependencies: []
references:
  - crates/arz-core/src/facts.rs
priority: medium
type: task
ordinal: 22000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ARZ-3 added schemars 1.2.3 (MIT) to derive the facts file's JSON Schema, used only by arz schema and never on untrusted input. Intake evidence 2026-12-09: crates.io 751M downloads (297M recent), latest stable 1.2.3; GitHub GREsau/schemars not archived, 1440 stars, last push 2026-10-12; one maintainer in practice (633 commits; the next contributor has 4); OpenSSF Scorecard 4.5 (2026-12-07). It fails the 'more than one maintainer or organisation backing' criterion. Options: keep it (owner accepts the single-maintainer risk; the schema snapshot in fixtures/expected catches any change), or replace it with a hand-written schema plus a test that every generated facts file matches it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The owner records keep or replace as a decision, linked from this task
<!-- AC:END -->
