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
| [`Impact`](../crates/arz-core/src/contract.rs) | the more breaking of `a` and `b` on `Compatible < Breaking` | a bounded join-semilattice | associative, commutative, idempotent, `Compatible` is the identity, monotone | API contract changes |

Both sets are finite, so [`laws::bounded_join_semilattice`](../crates/arz-core/src/laws.rs)
checks every value, which proves each law rather than sampling it. Structures over unbounded
values will use `proptest`, as agent-layerz does.

## Proposed structures and laws

### Facts over ref ranges

Write `R(x)` for the commits reachable from `x`, and `a..b` for `R(b) \ R(a)`, as git does. When
`a` is an ancestor of `b` and `b` an ancestor of `c`, `R(a) ⊆ R(b) ⊆ R(c)`, so:

```text
a..c = (a..b) ∪ (b..c)        and the two parts are disjoint
```

Let `facts` map a range to a fact set. If fact sets merge by union keyed by commit, task and
decision id, with two entries for one key merged by their own structure (for example
`Delivery`), then fact sets form a join-semilattice: associative, commutative, idempotent, with
the empty set as the identity. The proposed law is that `facts` is a homomorphism over that split:

```text
facts(a..c) = facts(a..b) ⊕ facts(b..c)        for a ancestor of b, b ancestor of c
```

This is what makes notes incremental: two consecutive deltas add up to the delta across both, so
no change is lost or counted twice between releases or deploys. A sprint note is the case that
uses it most: the release ranges of a sprint follow one another from the previous sprint's tag to
this sprint's tag (SPEC §2.3), so the sprint's facts are the merge of its releases' facts. It does not hold when `a` is not an ancestor
of `c` (a rebased or force-pushed branch); the core must detect that case and say so, not guess.
Test: property tests on generated commit graphs.

### Components

A component is a repository plus a path prefix. Filtering by prefix should distribute over the
merge, and the empty prefix should change nothing:

```text
only(p, x ⊕ y) = only(p, x) ⊕ only(p, y)
only("", x) = x                                  a single repository is one component
```

### The citation check

`check` accepts a note only when every line cites a task, decision or commit present in the
facts. The renderer must satisfy it for every input:

```text
check(facts, render(facts)) = accepted           for all facts
```

Test: a property test over generated facts. A written note from mode 1, 2 or 3 meets the same
check, with no exception for the model.

### Delivery of a task

A task is deployed only when every one of its commits is, so a task's delivery is the meet (the
least) of its commits' `Delivery`, not the join used when two entries for one commit merge.
`Delivery` is a finite chain, so it is a bounded lattice: the meet is associative, commutative and
idempotent with `Deployed` as its identity, and absorption links it to the join
(`a ∨ (a ∧ b) = a`). The deployed-claim check of SPEC §6.1 uses the meet. Test: exhaustive, like
the join laws, in ARZ-6.

### Determinism and the schema

```text
facts(refs, config) twice  → byte-identical files
parse(print(f)) = f                              the facts file round-trips through its schema
```

Ordered collections (`BTreeMap`, `BTreeSet`) everywhere in output, never `HashMap`; the core's
`clippy.toml` bans the hashed collections.

### Deploy tags

Tags are `deploy/<component>/<environment>/<YYYYMMDDTHHMMSSZ>`, annotated, on the deployed commit
(SPEC §3.3).
Tagging is append-only: the tag script refuses to move or delete a tag and refuses to tag before
the deploy is confirmed. For one component and environment, the tags ordered by timestamp form a
chain of ranges, so the range law above applies to consecutive deploys.
