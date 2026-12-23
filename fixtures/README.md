# Fixtures

- `repos/*.sh` build the fixture repositories. Each sets a fixed identity, fixed commit times
  and no user or system git configuration, so a fixture has the same commit ids on every
  machine and in CI. Run one with `sh fixtures/repos/single.sh <new directory>`.
- `expected/*.json` are the facts files `arz facts` must write for those repositories, byte for
  byte. A change to the facts format or to a fixture changes them in the same commit, after
  review of the difference.

| Snapshot | Repository | Command |
| --- | --- | --- |
| `single-v1.0.0..v1.1.0.json` | `single.sh` | `arz facts --from-ref v1.0.0 --to-ref v1.1.0` |
| `monorepo-api-start..end.json` | `monorepo.sh` | `arz facts --component api --from-ref start --to-ref end` |
| `monorepo-web-start..end.json` | `monorepo.sh` | `arz facts --component web --from-ref start --to-ref end` |
| `board-v1.0.0..v1.1.0.json` | `board.sh` | `arz facts --from-ref v1.0.0 --to-ref v1.1.0` |
| `hub-v1.0.0..v1.1.0.json` | `hub.sh` (the hub in `../board-hub`) | `arz facts --from-ref v1.0.0 --to-ref v1.1.0 --board-checkout ../board-hub` |
| `schema-v1.json` | none | `arz schema` |
| none (assertions in the command tests) | `sprints.sh` | `arz facts --component app --release <tag>` and `--sprint <n>` |
| `board-notes/<audience>.md` | `board.sh`, with every audience configured | `arz render --facts <the board facts>` |
| `prompt/<audience>.md` | `board.sh`, with every audience and `release-team` configured | `arz prompt --audience <audience>` |
| `prompt-followed/stakeholders.md` | `board.sh` | a note a fresh writer wrote from `prompt/stakeholders.md` and the board facts; it must pass `arz check` |
| `contract-v1.0.0..v1.1.0.json` | `contract.sh` (oasdiff on `PATH`) | `arz facts --from-ref v1.0.0 --to-ref v1.1.0` |
| `deploys-api-production.json` (and assertions in the command tests) | `deploys.sh`; its header lists the deploy tags | `arz tag …` and `arz facts --deploy`, `--since-deploy`, `--build` |
| none (assertions in the command tests) | `version.sh` (oasdiff on `PATH`); its header lists each `case/<name>` tag and the version expected | `arz version --component <api or app> --to-ref case/<name>` |
