//! Resolving a range: git walks, the core decides (SPEC §2.2).

use std::collections::BTreeSet;

use arz_core::range::{self, Range, Shape};
use arz_core::{Code, ObjectId, Problem};

use crate::git::Git;

/// Resolves `from_ref..to_ref`: both ends, the shape, the commits and, for a diverged range, the
/// merge base. On a shallow clone, any shallow commit reachable from either end is refused:
/// git hides its parents, and a walk may pass it as an excluded commit without showing it, so
/// only the reachable set, not the walks' output, can show the range is complete.
///
/// # Errors
///
/// A ref that does not resolve (`ref-not-found`, or `shallow-history` or `tags-missing` when the
/// clone lacks history or tags), a walk across the shallow boundary, or git failing.
pub fn resolve(git: &Git, from_ref: &str, to_ref: &str) -> Result<Range, Problem> {
    let shallow = git.shallow_commits()?;
    let from = end(git, from_ref, &shallow)?;
    let to = end(git, to_ref, &shallow)?;
    // After the refs: a usage problem comes before one with the surroundings (SPEC §7.1).
    git.refuse_grafts()?;
    let reachable = if shallow.is_empty() {
        BTreeSet::new()
    } else {
        git.reachable(&[&from, &to])?
    };
    if range::crosses_shallow_boundary(&reachable, &shallow) {
        return Err(Problem::error(
            Code::ShallowHistory,
            format!(
                "the clone is shallow and history behind {from_ref} or {to_ref} is cut off, so the range could come out longer or shorter than it is; {FETCH_HISTORY}"
            ),
        ));
    }
    let forward = git.rev_list(&to, &from)?;
    let backward = git.rev_list(&from, &to)?;
    let merge_bases = match Shape::of(&forward, &backward) {
        Shape::Diverged => git.merge_bases(&from, &to)?,
        Shape::Linear | Shape::Rollback => BTreeSet::new(),
    };
    Ok(Range::new(from, to, forward, &backward, &merge_bases))
}

const FETCH_HISTORY: &str = "fetch it with `git fetch --unshallow --tags`, or check out with `fetch-depth: 0` in actions/checkout";

fn end(git: &Git, reference: &str, shallow: &BTreeSet<ObjectId>) -> Result<ObjectId, Problem> {
    if let Some(id) = git.resolve_commit(reference)? {
        return Ok(id);
    }
    let shown = arz_core::untrusted_text(reference.as_bytes());
    if !shallow.is_empty() {
        Err(Problem::error(
            Code::ShallowHistory,
            format!("{shown:?} does not resolve in this shallow clone; {FETCH_HISTORY}"),
        ))
    } else if !git.has_tags()? {
        Err(Problem::error(
            Code::TagsMissing,
            format!(
                "{shown:?} does not resolve and the clone has no tags; fetch them with `git fetch --tags`, or set `fetch-tags: true` in actions/checkout"
            ),
        ))
    } else {
        Err(Problem::error(
            Code::RefNotFound,
            format!("{shown:?} does not name a commit in this repository"),
        ))
    }
}
