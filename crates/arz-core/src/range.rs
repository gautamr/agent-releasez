//! Ref ranges: their shape, and the shallow-history check (SPEC §2.2).

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::ObjectId;

/// How the two ends of a range relate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    /// `from` is an ancestor of `to`, or equal to it.
    Linear,
    /// `to` is a proper ancestor of `from`: an environment moved back.
    Rollback,
    /// Neither is an ancestor of the other: a rebase, a force-push, or another branch.
    Diverged,
}

impl Shape {
    /// The shape, from the two walks: `forward` is `from..to`, `backward` is `to..from`.
    ///
    /// `to..from` is empty exactly when every commit reachable from `from` is reachable from
    /// `to`, that is when `from` is an ancestor of `to` or equal to it.
    #[must_use]
    pub fn of(forward: &BTreeSet<ObjectId>, backward: &BTreeSet<ObjectId>) -> Self {
        match (forward.is_empty(), backward.is_empty()) {
            (_, true) => Self::Linear,
            (true, false) => Self::Rollback,
            (false, false) => Self::Diverged,
        }
    }

    /// The name written in the facts and in warnings.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Rollback => "rollback",
            Self::Diverged => "diverged",
        }
    }
}

/// A resolved range: both ends, its shape and the commits it contains.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Range {
    /// The resolved from-commit.
    pub from: ObjectId,
    /// The resolved to-commit.
    pub to: ObjectId,
    /// How the ends relate.
    pub shape: Shape,
    /// The smallest id among the best common ancestors, only for a diverged range.
    pub merge_base: Option<ObjectId>,
    /// The number of commits in `to..from`.
    pub dropped: usize,
    /// The commits of `from..to`; none for a rollback.
    pub commits: BTreeSet<ObjectId>,
}

impl Range {
    /// Builds the range from the two walks and, for a diverged range, the merge bases.
    #[must_use]
    pub fn new(
        from: ObjectId,
        to: ObjectId,
        forward: BTreeSet<ObjectId>,
        backward: &BTreeSet<ObjectId>,
        merge_bases: &BTreeSet<ObjectId>,
    ) -> Self {
        let shape = Shape::of(&forward, backward);
        let merge_base = match shape {
            Shape::Diverged => merge_bases.first().cloned(),
            Shape::Linear | Shape::Rollback => None,
        };
        Self {
            from,
            to,
            shape,
            merge_base,
            dropped: backward.len(),
            commits: forward,
        }
    }
}

/// Whether any commit reachable from the range's ends is at the shallow boundary, where git hides
/// the parents: the walks could then give a longer range or a false `diverged` (SPEC §2.2).
#[must_use]
pub fn crosses_shallow_boundary<'a>(
    walked: impl IntoIterator<Item = &'a ObjectId>,
    shallow: &BTreeSet<ObjectId>,
) -> bool {
    walked.into_iter().any(|id| shallow.contains(id))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{Range, Shape, crosses_shallow_boundary};
    use crate::ObjectId;

    fn ids(numbers: &[u8]) -> BTreeSet<ObjectId> {
        numbers
            .iter()
            .map(|n| ObjectId::parse(&format!("{n:040x}")).unwrap())
            .collect()
    }

    #[test]
    fn shapes_follow_the_two_walks() {
        assert_eq!(Shape::of(&ids(&[]), &ids(&[])), Shape::Linear);
        assert_eq!(Shape::of(&ids(&[1]), &ids(&[])), Shape::Linear);
        assert_eq!(Shape::of(&ids(&[]), &ids(&[1])), Shape::Rollback);
        assert_eq!(Shape::of(&ids(&[1]), &ids(&[2])), Shape::Diverged);
    }

    #[test]
    fn a_merge_base_is_kept_only_for_a_diverged_range_and_is_the_smallest() {
        let one = ids(&[1]).pop_first().unwrap();
        let diverged = Range::new(
            one.clone(),
            one.clone(),
            ids(&[5]),
            &ids(&[6]),
            &ids(&[9, 3]),
        );
        assert_eq!(diverged.merge_base, ids(&[3]).pop_first());
        assert_eq!(diverged.dropped, 1);
        let linear = Range::new(one.clone(), one, ids(&[5]), &ids(&[]), &ids(&[3]));
        assert_eq!(linear.merge_base, None);
    }

    #[test]
    fn a_walk_through_a_shallow_commit_is_detected() {
        assert!(crosses_shallow_boundary(&ids(&[1, 2]), &ids(&[2])));
        assert!(!crosses_shallow_boundary(&ids(&[1]), &ids(&[2])));
    }
}
