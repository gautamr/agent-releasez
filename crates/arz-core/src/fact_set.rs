//! Fact sets and their merge (docs/algebra.md, "Fact sets").
//!
//! A fact set holds the commits, tasks and decisions of some facts, keyed by their ids. Two sets
//! merge by union; two entries for one key merge part by part, so the merge is a product of
//! join-semilattices and is itself one, with the empty set as its identity:
//!
//! - a commit's `delivery` by the join of [`Delivery`](crate::Delivery), its `tasks` by union,
//!   and its other fields, which git fixes, by the greater value;
//! - a task's `commits` by union, and a decision's `commit` by the greater value;
//! - the board's text (a task's `on_board`, title, status and final summary, a decision's title
//!   and status) from the entry read at the later board commit, ordered by the commit's
//!   committer time and then its id; between entries read at one commit, by the greater value.
//!   A total order followed by a join is a lexicographic product, again a join-semilattice.
//!
//! For consecutive linear ranges this gives `facts(a..c) = facts(a..b) ⊕ facts(b..c)` for the
//! ids, the commit fields, `delivery`, task commits and decision commits. Board text is the
//! latest one read: equal to `facts(a..c)`'s for a task the range `b..c` names too, and the
//! text at `b` for a task only `a..b` names, since `facts(a..c)` reads the board at `c`.

use std::collections::{BTreeMap, BTreeSet};

use crate::ObjectId;
use crate::facts::{CommitItem, DecisionItem, Facts, TaskItem, id_order};

/// When a board was read: the committer time of the board commit (RFC 3339 in UTC, which sorts
/// as time does) and its id. `None` sorts first, for items with no board.
pub type BoardSeen = Option<(String, ObjectId)>;

/// An item with the board commit it was read at.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Seen<T> {
    at: BoardSeen,
    item: T,
}

/// The commits, tasks and decisions of some facts, keyed by id.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FactSet {
    commits: BTreeMap<ObjectId, CommitItem>,
    tasks: BTreeMap<String, Seen<TaskItem>>,
    decisions: BTreeMap<String, Seen<DecisionItem>>,
}

impl FactSet {
    /// The empty set, the identity of [`FactSet::merge`].
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// The fact set of one facts file, its board items seen at its board commit.
    #[must_use]
    pub fn of(facts: &Facts) -> Self {
        Self::from_items(
            facts.kinds.commits.items.clone(),
            facts.kinds.tasks.items.clone(),
            facts.kinds.decisions.items.clone(),
            &facts
                .board
                .as_ref()
                .map(|board| (board.committed_at.clone(), board.commit.clone())),
        )
    }

    /// A fact set from items, the tasks and decisions read at board commit `seen`; two items
    /// with one id are merged.
    #[must_use]
    pub fn from_items(
        commits: Vec<CommitItem>,
        tasks: Vec<TaskItem>,
        decisions: Vec<DecisionItem>,
        seen: &BoardSeen,
    ) -> Self {
        let at = |item| Seen {
            at: seen.clone(),
            item,
        };
        Self {
            commits: keyed(commits, |item| item.id.clone(), merge_commit),
            tasks: keyed(
                tasks.into_iter().map(at).collect(),
                |seen| seen.item.id.clone(),
                merge_task,
            ),
            decisions: keyed(
                decisions
                    .into_iter()
                    .map(|item| Seen {
                        at: seen.clone(),
                        item,
                    })
                    .collect(),
                |seen| seen.item.id.clone(),
                merge_decision,
            ),
        }
    }

    /// The join of two fact sets: the union, with entries for one key merged.
    #[must_use]
    pub fn merge(self, other: Self) -> Self {
        Self {
            commits: union(self.commits, other.commits, merge_commit),
            tasks: union(self.tasks, other.tasks, merge_task),
            decisions: union(self.decisions, other.decisions, merge_decision),
        }
    }

    /// The commits in the canonical order of SPEC §4.2: committer time, then id.
    #[must_use]
    pub fn commits(&self) -> Vec<CommitItem> {
        let mut items: Vec<CommitItem> = self.commits.values().cloned().collect();
        items.sort_by(|a, b| (&a.committed_at, &a.id).cmp(&(&b.committed_at, &b.id)));
        items
    }

    /// The tasks in canonical id order.
    #[must_use]
    pub fn tasks(&self) -> Vec<TaskItem> {
        let mut items: Vec<TaskItem> = self.tasks.values().map(|seen| seen.item.clone()).collect();
        items.sort_by(|a, b| id_order(&a.id, &b.id));
        items
    }

    /// The decisions in canonical id order.
    #[must_use]
    pub fn decisions(&self) -> Vec<DecisionItem> {
        let mut items: Vec<DecisionItem> = self
            .decisions
            .values()
            .map(|seen| seen.item.clone())
            .collect();
        items.sort_by(|a, b| id_order(&a.id, &b.id));
        items
    }
}

fn keyed<T, K: Ord>(items: Vec<T>, key: impl Fn(&T) -> K, merge: fn(T, T) -> T) -> BTreeMap<K, T> {
    items.into_iter().fold(BTreeMap::new(), |map, item| {
        union(map, BTreeMap::from([(key(&item), item)]), merge)
    })
}

fn union<K: Ord, T>(a: BTreeMap<K, T>, b: BTreeMap<K, T>, merge: fn(T, T) -> T) -> BTreeMap<K, T> {
    b.into_iter().fold(a, |mut map, (key, item)| {
        let merged = match map.remove(&key) {
            Some(existing) => merge(existing, item),
            None => item,
        };
        map.insert(key, merged);
        map
    })
}

fn sorted_union<T: Ord>(a: Vec<T>, b: Vec<T>) -> Vec<T> {
    a.into_iter()
        .chain(b)
        .collect::<BTreeSet<T>>()
        .into_iter()
        .collect()
}

/// The board text of the later board commit; at one commit, the greater text.
fn latest<T: Ord>(a: (&BoardSeen, T), b: (&BoardSeen, T)) -> T {
    match a.0.cmp(b.0) {
        std::cmp::Ordering::Greater => a.1,
        std::cmp::Ordering::Less => b.1,
        std::cmp::Ordering::Equal => a.1.max(b.1),
    }
}

type CommitFixed = (
    String,
    Option<String>,
    Option<String>,
    bool,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
);

fn commit_fixed(item: &CommitItem) -> CommitFixed {
    (
        item.committed_at.clone(),
        item.kind.clone(),
        item.scope.clone(),
        item.breaking,
        item.summary.clone(),
        item.body.clone(),
        item.breaking_note.clone(),
        item.group.clone(),
    )
}

fn merge_commit(a: CommitItem, b: CommitItem) -> CommitItem {
    let (committed_at, kind, scope, breaking, summary, body, breaking_note, group) =
        commit_fixed(&a).max(commit_fixed(&b));
    CommitItem {
        id: a.id,
        committed_at,
        kind,
        scope,
        breaking,
        summary,
        body,
        breaking_note,
        group,
        tasks: sorted_union(a.tasks, b.tasks),
        delivery: a.delivery.merge(b.delivery),
    }
}

fn merge_task(a: Seen<TaskItem>, b: Seen<TaskItem>) -> Seen<TaskItem> {
    let (on_board, title, status, final_summary) = latest(
        (
            &a.at,
            (
                a.item.on_board,
                a.item.title,
                a.item.status,
                a.item.final_summary,
            ),
        ),
        (
            &b.at,
            (
                b.item.on_board,
                b.item.title,
                b.item.status,
                b.item.final_summary,
            ),
        ),
    );
    Seen {
        at: a.at.max(b.at),
        item: TaskItem {
            id: a.item.id,
            title,
            status,
            final_summary,
            commits: sorted_union(a.item.commits, b.item.commits),
            on_board,
        },
    }
}

fn merge_decision(a: Seen<DecisionItem>, b: Seen<DecisionItem>) -> Seen<DecisionItem> {
    let (title, status) = latest(
        (&a.at, (a.item.title, a.item.status)),
        (&b.at, (b.item.title, b.item.status)),
    );
    Seen {
        at: a.at.max(b.at),
        item: DecisionItem {
            id: a.item.id,
            title,
            status,
            commit: a.item.commit.max(b.item.commit),
        },
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::{BoardSeen, FactSet};
    use crate::arbitrary::{commit, decision, object_id, task};
    use crate::facts::TaskItem;

    fn seen() -> impl Strategy<Value = BoardSeen> {
        prop::option::of((
            prop::sample::select(vec!["2026-01-01T00:00:00Z", "2026-01-02T00:00:00Z"])
                .prop_map(str::to_owned),
            object_id(),
        ))
    }

    fn fact_set() -> impl Strategy<Value = FactSet> {
        (
            prop::collection::vec(commit(), 0..5),
            prop::collection::vec(task(), 0..4),
            prop::collection::vec(decision(), 0..4),
            seen(),
        )
            .prop_map(|(commits, tasks, decisions, seen)| {
                FactSet::from_items(commits, tasks, decisions, &seen)
            })
    }

    fn board_task(status: &str) -> TaskItem {
        TaskItem {
            id: "ARZ-1".to_owned(),
            title: Some("t".to_owned()),
            status: Some(status.to_owned()),
            final_summary: None,
            commits: Vec::new(),
            on_board: true,
        }
    }

    // The ARZ-3 review (S1): "In Progress" is greater than "Done" in byte order, yet the status
    // read at the later board commit wins, in either order of merging.
    #[test]
    fn the_later_board_commit_gives_the_status() {
        let earlier = Some((
            "2026-01-01T00:00:00Z".to_owned(),
            crate::ObjectId::parse(&"f".repeat(40)).unwrap(),
        ));
        let later = Some((
            "2026-01-02T00:00:00Z".to_owned(),
            crate::ObjectId::parse(&"0".repeat(40)).unwrap(),
        ));
        let old = FactSet::from_items(vec![], vec![board_task("In Progress")], vec![], &earlier);
        let new = FactSet::from_items(vec![], vec![board_task("Done")], vec![], &later);
        for merged in [old.clone().merge(new.clone()), new.merge(old)] {
            assert_eq!(merged.tasks()[0].status.as_deref(), Some("Done"));
        }
    }

    proptest! {
        #[test]
        fn merge_is_associative(a in fact_set(), b in fact_set(), c in fact_set()) {
            prop_assert_eq!(
                a.clone().merge(b.clone()).merge(c.clone()),
                a.merge(b.merge(c))
            );
        }

        #[test]
        fn merge_is_commutative(a in fact_set(), b in fact_set()) {
            prop_assert_eq!(a.clone().merge(b.clone()), b.merge(a));
        }

        #[test]
        fn merge_is_idempotent(a in fact_set()) {
            prop_assert_eq!(a.clone().merge(a.clone()), a);
        }

        #[test]
        fn the_empty_set_is_the_identity(a in fact_set()) {
            prop_assert_eq!(FactSet::empty().merge(a.clone()), a.clone());
            prop_assert_eq!(a.clone().merge(FactSet::empty()), a);
        }

        #[test]
        fn merge_never_moves_a_commit_back(a in fact_set(), b in fact_set()) {
            let merged = a.clone().merge(b);
            for item in a.commits() {
                let after = merged.commits().into_iter().find(|m| m.id == item.id).unwrap();
                prop_assert!(after.delivery >= item.delivery);
            }
        }

        #[test]
        fn output_is_in_canonical_order(a in fact_set()) {
            let commits = a.commits();
            prop_assert!(commits.windows(2).all(|w| (&w[0].committed_at, &w[0].id) < (&w[1].committed_at, &w[1].id)));
            let tasks: Vec<String> = a.tasks().into_iter().map(|t| t.id).collect();
            let mut sorted = tasks.clone();
            sorted.sort_by(|x, y| crate::facts::id_order(x, y));
            prop_assert_eq!(tasks, sorted);
        }
    }
}
