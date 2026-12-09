---
name: community-files-baseline
description: arz's SECURITY.md / CODE_OF_CONDUCT.md deliberately mirror the personal layer's (72h ack, 14-day fix-or-plan, conduct reports via GitHub private advisory); not unapproved commitments
metadata:
  type: project
---

ARZ-20 (2026-12-09) copied the community files' commitments from the personal layer's public repo (agent-layerz-personal SECURITY.md and CODE_OF_CONDUCT.md): acknowledgement within 72 hours, a fix or plan within 14 days, latest release only, conduct reports through a GitHub private advisory or GitHub's report-content feature, no email or postal address (owner's choice, recorded in the ARZ-20 description).

**Why:** a reviewer could otherwise flag the response times or the advisory-for-conduct channel as legal text the agent invented without owner approval.
**How to apply:** compare against the personal layer's files before raising such a finding; flag only divergences. Enabling private vulnerability reporting is ARZ-11 AC #4, so a dead advisory link before publishing is expected. See [[review-environment-no-shell]].
