//! Files added in a range, and the commit that added each (SPEC §4.1): decision files now,
//! migrations with ARZ-5.

use std::collections::{BTreeMap, BTreeSet};

use arz_core::range::{Range, Shape};
use arz_core::{ObjectId, Problem};

use crate::git::Git;

/// The files under `dir` present at the to-commit and absent at the base (the from-commit of a
/// linear range, the merge base of a diverged one or the empty tree when there is none; a
/// rollback adds nothing), each with the first commit of the range, in the canonical order
/// (committer time, then id), that added it against its first parent, or `None` when no commit
/// of the range did.
///
/// # Errors
///
/// git fails or prints what arz cannot read.
pub fn added_files(
    git: &Git,
    range: &Range,
    dir: &str,
) -> Result<BTreeMap<String, Option<ObjectId>>, Problem> {
    let base = match range.shape {
        Shape::Rollback => return Ok(BTreeMap::new()),
        Shape::Linear => Some(&range.from),
        Shape::Diverged => range.merge_base.as_ref(),
    };
    let added = git.added_between(base, &range.to, dir)?;
    if added.is_empty() {
        return Ok(BTreeMap::new());
    }
    let by_commit = git.added_by_commit(&range.commits, dir)?;
    let adders: BTreeSet<ObjectId> = by_commit.keys().cloned().collect();
    let times: BTreeMap<ObjectId, i64> = git
        .commit_objects(&adders)?
        .into_iter()
        .map(|object| (object.id, object.committed_at))
        .collect();
    Ok(added
        .into_iter()
        .map(|path| {
            let first = by_commit
                .iter()
                .filter(|(_, paths)| {
                    paths
                        .iter()
                        .any(|added| added.as_bytes() == path.as_bytes())
                })
                .filter_map(|(id, _)| times.get(id).map(|time| (*time, id)))
                .min()
                .map(|(_, id)| id.clone());
            (path, first)
        })
        .collect())
}
