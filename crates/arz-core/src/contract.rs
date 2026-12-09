//! The impact of an API contract change on its consumers.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The impact of an API contract change, ordered from harmless to breaking.
///
/// A change set is as breaking as its most breaking change, so merging keeps the greater
/// (a join on this order): one breaking change marks the whole set breaking, and no later
/// change can mark it compatible again.
///
/// ```
/// use arz_core::Impact;
///
/// assert_eq!(Impact::Breaking.merge(Impact::Compatible), Impact::Breaking);
/// ```
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Default,
    Serialize,
    Deserialize,
    JsonSchema,
)]
#[serde(rename_all = "lowercase")]
#[schemars(
    description = "The impact of an API contract change: compatible, or breaking when at least one existing consumer must change"
)]
pub enum Impact {
    /// Existing consumers keep working.
    #[default]
    Compatible,
    /// At least one existing consumer must change.
    Breaking,
}

impl Impact {
    /// The join of two impacts: the more breaking of the two.
    ///
    /// Associative, commutative and idempotent, with [`Impact::Compatible`] as the identity, and
    /// monotone.
    #[must_use]
    pub fn merge(self, later: Self) -> Self {
        self.max(later)
    }
}

#[cfg(test)]
mod tests {
    use super::Impact;
    use crate::laws;

    #[test]
    fn merging_is_a_bounded_join_semilattice() {
        laws::bounded_join_semilattice(
            &[Impact::Compatible, Impact::Breaking],
            Impact::merge,
            Impact::default(),
        );
    }
}
