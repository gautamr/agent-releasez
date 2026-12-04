//! Law checks shared by the structures of this crate.
//!
//! A structure over a small finite set is checked on every value, which proves the law rather
//! than samples it. Structures over unbounded values (fact sets, ranges) use `proptest` instead.

use std::fmt::Debug;

/// Checks that `merge` is a bounded join-semilattice on `all` with `bottom` as its identity:
/// associative, commutative, idempotent, with an identity, and monotone (`a ≤ a ⊕ b`).
pub(crate) fn bounded_join_semilattice<T>(all: &[T], merge: fn(T, T) -> T, bottom: T)
where
    T: Copy + Ord + Debug,
{
    for &a in all {
        assert_eq!(merge(a, a), a, "idempotent at {a:?}");
        assert_eq!(merge(bottom, a), a, "left identity at {a:?}");
        assert_eq!(merge(a, bottom), a, "right identity at {a:?}");
        for &b in all {
            assert_eq!(merge(a, b), merge(b, a), "commutative at {a:?}, {b:?}");
            assert!(a <= merge(a, b), "monotone at {a:?}, {b:?}");
            for &c in all {
                assert_eq!(
                    merge(merge(a, b), c),
                    merge(a, merge(b, c)),
                    "associative at {a:?}, {b:?}, {c:?}"
                );
            }
        }
    }
}
