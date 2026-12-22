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
    resolve_with_pushed(git, from_ref, to_ref, None).map(|(range, _)| range)
}

/// [`resolve`], with the configured `pushed` ref (SPEC §3.1) resolved too and its walk part of
/// the shallow check. Returns the range and the commit `pushed` resolved to.
///
/// # Errors
///
/// Those of [`resolve`], and `pushed-missing` when the configured ref does not resolve: arz
/// never treats it as unset, since that would call pushed commits merely committed.
pub fn resolve_with_pushed(
    git: &Git,
    from_ref: &str,
    to_ref: &str,
    pushed_ref: Option<&str>,
) -> Result<(Range, Option<ObjectId>), Problem> {
    let shallow = git.shallow_commits()?;
    let from = end(git, from_ref, &shallow)?;
    let to = end(git, to_ref, &shallow)?;
    // After the refs: a usage problem comes before one with the surroundings (SPEC §7.1).
    git.refuse_grafts()?;
    let pushed = pushed_ref
        .map(|reference| pushed_end(git, reference))
        .transpose()?;
    let tips: Vec<&ObjectId> = [Some(&from), Some(&to), pushed.as_ref()]
        .into_iter()
        .flatten()
        .collect();
    let reachable = if shallow.is_empty() {
        BTreeSet::new()
    } else {
        git.reachable(&tips)?
    };
    if range::crosses_shallow_boundary(&reachable, &shallow) {
        let shown =
            |reference: &str| format!("{:?}", arz_core::untrusted_text(reference.as_bytes()));
        let ends = pushed_ref.map_or_else(
            || format!("{} or {}", shown(from_ref), shown(to_ref)),
            |pushed| {
                format!(
                    "{}, {} or {}",
                    shown(from_ref),
                    shown(to_ref),
                    shown(pushed)
                )
            },
        );
        return Err(Problem::error(
            Code::ShallowHistory,
            format!(
                "the clone is shallow and history behind {ends} is cut off, so the range could come out longer or shorter than it is; {FETCH_HISTORY}"
            ),
        ));
    }
    let forward = git.rev_list(&to, &from)?;
    let backward = git.rev_list(&from, &to)?;
    let merge_bases = match Shape::of(&forward, &backward) {
        Shape::Diverged => git.merge_bases(&from, &to)?,
        Shape::Linear | Shape::Rollback => BTreeSet::new(),
    };
    Ok((
        Range::new(from, to, forward, &backward, &merge_bases),
        pushed,
    ))
}

/// The commit `reference` names, for a command that needs one end and no range.
///
/// # Errors
///
/// A ref that does not resolve (`ref-not-found`, or `shallow-history` or `tags-missing` when the
/// clone lacks history or tags), or git failing.
pub fn resolve_end(git: &Git, reference: &str) -> Result<ObjectId, Problem> {
    end(git, reference, &git.shallow_commits()?)
}

/// The commits of `range` that `pushed` reaches: those it records as `pushed`.
///
/// # Errors
///
/// git fails or prints what arz cannot read.
pub fn pushed_commits(
    git: &Git,
    range: &Range,
    pushed: &ObjectId,
) -> Result<BTreeSet<ObjectId>, Problem> {
    if range.commits.is_empty() {
        return Ok(BTreeSet::new());
    }
    let reached = git.rev_list(pushed, &range.from)?;
    Ok(range.commits.intersection(&reached).cloned().collect())
}

fn pushed_end(git: &Git, reference: &str) -> Result<ObjectId, Problem> {
    git.resolve_commit(reference)?.ok_or_else(|| {
        let shown = arz_core::untrusted_text(reference.as_bytes());
        let fetch = shown
            .strip_prefix("refs/remotes/")
            .and_then(|rest| rest.split_once('/'))
            .map_or_else(
                || format!("fetch {shown:?}"),
                |(remote, branch)| {
                    format!("run `git fetch {remote} +refs/heads/{branch}:refs/remotes/{remote}/{branch}`")
                },
            );
        Problem::error(
            Code::PushedMissing,
            format!(
                "the configured pushed ref {shown:?} does not resolve in this clone, so arz cannot tell pushed commits from committed ones; {fetch}, or check out with `fetch-depth: 0` in actions/checkout"
            ),
        )
    })
}

/// The release before `tag` of a component whose release tags match `glob` (SPEC §2.3): the
/// nearest tag matching `glob` on the first-parent history of the tag's first parent. `None` for
/// a first release.
///
/// # Errors
///
/// `shallow-history` when the clone is shallow and no earlier release is found, since it may be
/// beyond the boundary; git failing.
pub fn previous_release(git: &Git, tag: &str, glob: &str) -> Result<Option<String>, Problem> {
    let parent = format!("refs/tags/{tag}^");
    // A root commit has no parent and so no earlier release; describe would fail on it.
    let previous = match git.resolve_commit(&parent)? {
        Some(_) => git.nearest_tag(&parent, glob)?,
        None => None,
    };
    if previous.is_none() && !git.shallow_commits()?.is_empty() {
        return Err(Problem::error(
            Code::ShallowHistory,
            format!(
                "no release before {:?} is in this shallow clone; {FETCH_HISTORY}",
                arz_core::untrusted_text(tag.as_bytes())
            ),
        ));
    }
    Ok(previous)
}

/// The latest release of a component whose release tags match `glob`: the nearest matching tag
/// on the first-parent history of `commit`, `commit` included. [`previous_release`] of a tag is
/// the latest release of the tag's first parent, so the changes not released yet at a commit
/// are exactly those of the release later tagged on it. `None` when the history holds no
/// release.
///
/// # Errors
///
/// `shallow-history` in a shallow clone and `tags-missing` in a clone without tags when no
/// release is found, since it may be beyond the boundary or not fetched; git failing.
pub fn latest_release(git: &Git, commit: &ObjectId, glob: &str) -> Result<Option<String>, Problem> {
    // A grafts file could hide a release from describe.
    git.refuse_grafts()?;
    let latest = git.nearest_tag(commit.as_str(), glob)?;
    if latest.is_none() && !git.shallow_commits()?.is_empty() {
        return Err(Problem::error(
            Code::ShallowHistory,
            format!(
                "no release is in the history of {commit} in this shallow clone; {FETCH_HISTORY}"
            ),
        ));
    }
    if latest.is_none() && !git.has_tags()? {
        return Err(Problem::error(
            Code::TagsMissing,
            "the clone has no tags, so no release can be found; fetch them with `git fetch --tags`, or set `fetch-tags: true` in actions/checkout",
        ));
    }
    Ok(latest)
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
