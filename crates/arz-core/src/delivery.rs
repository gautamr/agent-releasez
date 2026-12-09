//! How far a change has travelled: committed, pushed or deployed.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// How far a change has travelled, ordered from least to furthest.
///
/// The three states stay distinct in every fact and note: a change that is only committed or
/// pushed is never described as deployed. Merging two observations of the same change keeps the
/// further one, so evidence can only move a change forward (a join on this order).
///
/// ```
/// use arz_core::Delivery;
///
/// assert_eq!(Delivery::Pushed.merge(Delivery::Committed), Delivery::Pushed);
/// assert!(!Delivery::Pushed.is_deployed());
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
    description = "How far a change has travelled: committed, pushed (reachable from the configured pushed ref) or deployed (confirmed by the owner or CI)"
)]
pub enum Delivery {
    /// In a commit in the range; the least a change in a release delta can be.
    #[default]
    Committed,
    /// On the remote branch the environment deploys from.
    Pushed,
    /// Running in the environment, confirmed by the owner or by CI.
    Deployed,
}

impl Delivery {
    /// The join of two observations: the further of the two.
    ///
    /// Associative, commutative and idempotent, with [`Delivery::Committed`] as the identity, and
    /// monotone: the result is never less far than either side.
    #[must_use]
    pub fn merge(self, later: Self) -> Self {
        self.max(later)
    }

    /// Whether a note may say this change is deployed.
    #[must_use]
    pub const fn is_deployed(self) -> bool {
        matches!(self, Self::Deployed)
    }
}

#[cfg(test)]
mod tests {
    use super::Delivery;
    use crate::laws;

    const ALL: [Delivery; 3] = [Delivery::Committed, Delivery::Pushed, Delivery::Deployed];

    #[test]
    fn merging_is_a_bounded_join_semilattice() {
        laws::bounded_join_semilattice(&ALL, Delivery::merge, Delivery::default());
    }

    #[test]
    fn only_a_deployed_change_may_be_called_deployed() {
        let called_deployed: Vec<Delivery> = ALL
            .into_iter()
            .filter(|state| state.is_deployed())
            .collect();
        assert_eq!(called_deployed, [Delivery::Deployed]);
    }

    #[test]
    fn no_merge_with_an_unconfirmed_state_makes_a_change_deployed() {
        let unconfirmed = [Delivery::Committed, Delivery::Pushed];
        assert!(
            unconfirmed
                .iter()
                .flat_map(|a| unconfirmed.iter().map(move |b| a.merge(*b)))
                .all(|merged| !merged.is_deployed())
        );
    }
}
