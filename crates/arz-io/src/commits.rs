//! Gathering the commits of a range for one component (SPEC §4.1, §4.2).

use arz_core::component::{self, CommitSet};
use arz_core::facts::{self, CommitItem};
use arz_core::range::Range;
use arz_core::{PathPrefix, Problem};

use crate::cliff::Cliff;
use crate::git::{Git, internal};

/// The commit items of `range` that belong to the component with `prefix`, in canonical order,
/// each with its git-cliff group under `cliff_config`, and whether git-cliff ran: it does not
/// when no commit belongs to the component.
///
/// # Errors
///
/// git or git-cliff fails, or prints what arz cannot read.
pub fn gather(
    git: &Git,
    cliff: &Cliff,
    range: &Range,
    prefix: &PathPrefix,
    cliff_config: &[u8],
) -> Result<(Vec<CommitItem>, bool), Problem> {
    let kept = if prefix.is_whole_repository() {
        range.commits.clone()
    } else {
        // A commit that changes no file has no entry in git's output; it belongs only to the
        // whole repository.
        let changed = git.changed_paths(&range.commits)?;
        let all: CommitSet = range
            .commits
            .iter()
            .map(|id| (id.clone(), changed.get(id).cloned().unwrap_or_default()))
            .collect();
        component::only(prefix, &all).into_keys().collect()
    };
    if kept.is_empty() {
        return Ok((Vec::new(), false));
    }
    let objects = git.commit_objects(&kept)?;
    let groups = cliff.groups(git, &range.from, &range.to, cliff_config)?;
    let items = facts::commit_items(objects, &groups).map_err(internal)?;
    Ok((items, true))
}
