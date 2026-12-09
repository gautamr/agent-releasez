//! Fact sets and their merge (docs/algebra.md, "Fact sets").
//!
//! A fact set holds the commits, tasks and decisions of some facts, keyed by their ids. Two sets
//! merge by union; two entries for one key merge part by part, so the merge is a product of
//! join-semilattices and is itself one, with the empty set as its identity:
//!
//! - a commit's `delivery` by the join of [`Delivery`](crate::Delivery), its `tasks` by union;
//! - a task's `commits` by union and `on_board` by `or`;
//! - every other field by the greater value, so two observations that disagree still merge the
//!   same way in any order.
//!
//! For consecutive linear ranges this gives `facts(a..c) = facts(a..b) ⊕ facts(b..c)` for the
//! ids, the commit fields and `delivery`, which git fixes. Board fields (a task's title, status
//! and final summary, a decision's status) are read at each range's to-commit and can change
//! between ranges; the greater value is lawful but not the latest one, so ARZ-4, which reads the
//! board, orders them by board commit before the law covers them.

use std::collections::{BTreeMap, BTreeSet};

use crate::ObjectId;
use crate::facts::{CommitItem, DecisionItem, Facts, TaskItem, id_order};

/// The commits, tasks and decisions of some facts, keyed by id.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FactSet {
    commits: BTreeMap<ObjectId, CommitItem>,
    tasks: BTreeMap<String, TaskItem>,
    decisions: BTreeMap<String, DecisionItem>,
}

impl FactSet {
    /// The empty set, the identity of [`FactSet::merge`].
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// The fact set of one facts file.
    #[must_use]
    pub fn of(facts: &Facts) -> Self {
        Self::from_items(
            facts.kinds.commits.items.clone(),
            facts.kinds.tasks.items.clone(),
            facts.kinds.decisions.items.clone(),
        )
    }

    /// A fact set from items; two items with one id are merged.
    #[must_use]
    pub fn from_items(
        commits: Vec<CommitItem>,
        tasks: Vec<TaskItem>,
        decisions: Vec<DecisionItem>,
    ) -> Self {
        Self {
            commits: keyed(commits, |item| item.id.clone(), merge_commit),
            tasks: keyed(tasks, |item| item.id.clone(), merge_task),
            decisions: keyed(decisions, |item| item.id.clone(), merge_decision),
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
        let mut items: Vec<TaskItem> = self.tasks.values().cloned().collect();
        items.sort_by(|a, b| id_order(&a.id, &b.id));
        items
    }

    /// The decisions in canonical id order.
    #[must_use]
    pub fn decisions(&self) -> Vec<DecisionItem> {
        let mut items: Vec<DecisionItem> = self.decisions.values().cloned().collect();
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

type CommitFixed = (
    String,
    Option<String>,
    Option<String>,
    bool,
    String,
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
        item.breaking_note.clone(),
        item.group.clone(),
    )
}

fn merge_commit(a: CommitItem, b: CommitItem) -> CommitItem {
    let (committed_at, kind, scope, breaking, summary, breaking_note, group) =
        commit_fixed(&a).max(commit_fixed(&b));
    CommitItem {
        id: a.id,
        committed_at,
        kind,
        scope,
        breaking,
        summary,
        breaking_note,
        group,
        tasks: sorted_union(a.tasks, b.tasks),
        delivery: a.delivery.merge(b.delivery),
    }
}

fn merge_task(a: TaskItem, b: TaskItem) -> TaskItem {
    let (title, status, final_summary) =
        (a.title, a.status, a.final_summary).max((b.title, b.status, b.final_summary));
    TaskItem {
        id: a.id,
        title,
        status,
        final_summary,
        commits: sorted_union(a.commits, b.commits),
        on_board: a.on_board || b.on_board,
    }
}

fn merge_decision(a: DecisionItem, b: DecisionItem) -> DecisionItem {
    let (title, status, commit) = (a.title, a.status, a.commit).max((b.title, b.status, b.commit));
    DecisionItem {
        id: a.id,
        title,
        status,
        commit,
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::FactSet;
    use crate::arbitrary::{commit, decision, task};

    fn fact_set() -> impl Strategy<Value = FactSet> {
        (
            prop::collection::vec(commit(), 0..5),
            prop::collection::vec(task(), 0..4),
            prop::collection::vec(decision(), 0..4),
        )
            .prop_map(|(commits, tasks, decisions)| FactSet::from_items(commits, tasks, decisions))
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
