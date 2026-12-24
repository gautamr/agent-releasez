//! Gathering the commits of a range for one component (SPEC §4.1, §4.2).

use std::collections::BTreeSet;

use arz_core::board::{self, BoardSnapshot};
use arz_core::component::{self, CommitSet};
use arz_core::facts::{self, CommitItem};
use arz_core::range::Range;
use arz_core::{ObjectId, PathPrefix, Problem};

use crate::cliff::Cliff;
use crate::git::{Git, internal};

/// The commits of a component's range.
#[derive(Debug)]
pub struct Gathered {
    /// The commit items, in canonical order.
    pub items: Vec<CommitItem>,
    /// The numbers of the decision ids their messages name (SPEC §4.1, a board in another
    /// repository).
    pub decisions_named: BTreeSet<u64>,
    /// Whether git-cliff ran: it does not when no commit belongs to the component.
    pub cliff_ran: bool,
    /// The component's commits whose messages are not Conventional Commits, merges left out,
    /// oldest first, with their subject lines (ARZ-51).
    pub improper: Vec<(ObjectId, String)>,
}

/// The commit items of `range` that belong to the component with `prefix`, in canonical order,
/// each with its git-cliff group under `cliff_config`, `pushed` when it is in `pushed`, and the
/// task ids its message names on `board`.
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
    pushed: &BTreeSet<ObjectId>,
    board: Option<&BoardSnapshot>,
) -> Result<Gathered, Problem> {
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
        return Ok(Gathered {
            items: Vec::new(),
            decisions_named: BTreeSet::new(),
            cliff_ran: false,
            improper: Vec::new(),
        });
    }
    let objects = git.commit_objects(&kept)?;
    let decisions_named = objects
        .iter()
        .flat_map(|object| board::decision_numbers_in(&String::from_utf8_lossy(&object.message)))
        .collect();
    let improper = arz_core::conventional::improper(&objects);
    let groups = cliff.groups(git, &range.from, &range.to, cliff_config)?;
    let items = facts::commit_items(objects, &groups, pushed, board).map_err(internal)?;
    Ok(Gathered {
        items,
        decisions_named,
        cliff_ran: true,
        improper,
    })
}
