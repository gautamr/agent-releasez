# The algebra of agent-releasez

Values in arz combine through small algebraic structures with written laws, and a test checks
each law. This page lists the structures that exist, with their tests, and the structures and
laws the plan proposes. A proposed law becomes a tested law in the task that builds its
structure, and moves to the first table then. The style follows agent-layerz's
[algebra page](https://github.com/gautamr/agent-layerz/blob/main/docs/algebra.md).

## Structures in the code

| Structure | `a ⊕ b` | Algebra | Laws under test | Used for |
| --- | --- | --- | --- | --- |
| [`Delivery`](../crates/arz-core/src/delivery.rs) | the further of `a` and `b` on `Committed < Pushed < Deployed` | a bounded join-semilattice | associative, commutative, idempotent, `Committed` is the identity, monotone; no merge of unconfirmed states yields `Deployed` | how far a change has travelled |
| [`Bump`](../crates/arz-core/src/version.rs) | the greater of `a` and `b` on `None < Patch < Minor < Major` | a bounded join-semilattice | associative, commutative, idempotent, `None` is the identity, monotone; the bump of several changes is the greatest whatever their order (property test) | the next version of a component (`arz version`) |
| [`Impact`](../crates/arz-core/src/contract.rs) | the more breaking of `a` and `b` on `Compatible < Breaking` | a bounded join-semilattice | associative, commutative, idempotent, `Compatible` is the identity, monotone | API contract changes |
| [Ranges](../crates/arz-io/src/range.rs) | `a..b ∪ b..c`, for `a` an ancestor of `b` and `b` of `c` | a split of a set difference | `a..c` is the disjoint union of `a..b` and `b..c`; each resolved range equals the model `R(y) \ R(x)`, where `R(x)` is the commits reachable from `x`; the shape follows ancestry ([`range_law.rs`](../crates/arz-io/tests/range_law.rs), property tests through real git on generated commit graphs) | release and sprint notes that add up |
| [`FactSet`](../crates/arz-core/src/fact_set.rs) | union keyed by commit, task and decision id; two entries for one key merged part by part: a commit's `delivery` by the `Delivery` join, its `tasks` by union and its other fields by the greater value; a task's `commits` by union and a decision's `commit` by the greater value; board text (a task's `on_board`, title, status and final summary, a decision's title and status) from the entry read at the later board commit (committer time, then id), and by the greater value between entries read at one commit | a join-semilattice: a product of semilattices, with board text a lexicographic product of a chain (the board commit) and a semilattice | associative, commutative, idempotent, the empty set is the identity, no commit moves back, the later board commit gives the status (property and unit tests beside the code); `facts(a..c) = facts(a..b) ⊕ facts(b..c)` for linear ranges on the fixture histories, for ids, commit fields, `delivery`, task commits and decision commits, and for board text of tasks the later range names (command tests) | sprint notes from release notes |
| [Deploy tags](../crates/arz-core/src/deploy.rs) | the next deploy of a component and environment, `deploy/<c>/<e>/<t>` with `t` later | a chain, ordered by the timestamp, append-only | a later second gives a greater name in byte order, so the newest tag is the greatest; the build read back from the message is the one written (property tests beside the code); consecutive `--deploy` ranges meet end to start and `--since-deploy` starts where the last one ended (`consecutive_deploys_form_a_chain_of_ranges` in [deploy.rs](../crates/arz/tests/deploy.rs)) | deploy notes that add up |
| [`CommitSet`](../crates/arz-core/src/component.rs) | union keyed by commit id | a set union filtered by a component | `only(p, x ⊕ y) = only(p, x) ⊕ only(p, y)` and `only("", x) = x` (property tests beside the code) | commits per component |

`Delivery`, `Impact` and `Bump` are finite, so [`laws::bounded_join_semilattice`](../crates/arz-core/src/laws.rs)
checks every value, which proves each law rather than sampling it. Ranges and commit sets are
unbounded and use `proptest`, as agent-layerz does. The range law runs through git itself: each
case writes a generated graph with `git fast-import` and resolves ranges with arz-io, so it tests
the code arz runs, not a copy of it. Commit sets come from one repository, where an id fixes the
files a commit changes, so two sets agree on every id they share.

## Proposed structures and laws

### Fact sets

Tested since ARZ-3 (first table); since ARZ-9, `release_law.rs` checks on generated histories
that the release ranges of a sprint are disjoint and add up to the sprint range. A sprint is the case that uses the merge most: the release
ranges of a sprint follow one another from the previous sprint's tag to this sprint's tag (SPEC
§2.3), so the sprint's facts are the merge of its releases' facts. A diverged range is detected
and stated, never merged as if linear. Git fixes a commit's fields, so two observations of a
commit never disagree; the greater value only keeps the merge lawful. Board text can disagree (a
task moves from In Progress to Done between two releases), and the greater string is not the
later state, so board text comes from the later board commit, which the facts record as
`board.commit` and `board.committed_at` (ARZ-4). The range law then holds for board text with
one limit: `facts(a..c)` reads the board at `c`, while a task only `a..b` names was read at `b`,
so its merged text is its text at `b`. The law also assumes what a release history normally gives:
the board writes its ids the same way at `b` and `c`, no decision file is deleted in `b..c` (a
deleted one is in `facts(a..b)` but not `facts(a..c)`), and `c` is committed later than `b` (with
equal committer seconds the commit id breaks the tie).

### The citation check

`check` accepts a note only when every line but blank lines and headings cites a task, decision
or commit present in the facts, every citation names one, and every deployed claim, headings
included, is backed (SPEC §6.1). The renderer must satisfy it for every input:

```text
check(facts, render(facts)) = accepted           for all facts
```

Tested since ARZ-6: `every_rendered_note_passes_the_check` in
[render.rs](../crates/arz-core/src/render.rs), over generated facts for every audience, with text
written to attack a note (forged citations, headings, HTML, quote marks, claim words), and
`rendered_notes_pass_the_check` on the board fixture. A written note from mode 1, 2 or 3 meets the
same check, with no exception for the model.

### Delivery of a task

A task is deployed only when every one of its commits is, so a task's delivery is the meet (the
least) of its commits' `Delivery`, not the join used when two entries for one commit merge.
`Delivery` is a finite chain, so it is a bounded lattice: the meet is associative, commutative and
idempotent with `Deployed` as its identity, and absorption links it to the join
(`a ∨ (a ∧ b) = a`). The deployed-claim check of SPEC §6.1 uses the meet (`Delivery::meet`,
`citable.rs`). Test: exhaustive, like the join laws:
`the_meet_is_a_bounded_meet_semilattice_that_absorbs_the_join` in `delivery.rs`.

### Determinism and the schema

```text
facts(refs, config) twice  → byte-identical files
parse(print(f)) = f                              the facts file round-trips through its schema
```

Both are tested since ARZ-3: the round trip as a property test over generated facts files
(`facts.rs`), byte-identical files as command tests against the snapshots in
`fixtures/expected/` under another time zone, locale and local git configuration.

Ordered collections (`BTreeMap`, `BTreeSet`) everywhere in output, never `HashMap`; the core's
`clippy.toml` bans the hashed collections.

### Deploy tags

Tested since ARZ-7 (first table). Tags are `deploy/<component>/<environment>/<YYYYMMDDTHHMMSSZ>`,
annotated, on the deployed commit (SPEC §3.3). Tagging is append-only: `arz tag` refuses to move
or delete a tag and refuses to tag before the deploy is confirmed. For one component and
environment, the tags ordered by timestamp form a chain of ranges, so the range law above applies
to consecutive deploys.
