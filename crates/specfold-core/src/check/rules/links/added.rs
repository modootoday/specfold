//! The lines a staged or ranged run reads for citations: only those the change adds, so a
//! citation already in the base is not reported again (L6, L11, L12).

use crate::check::context::Ctx;
use crate::check::scope::Range;
use crate::workspace::vcs;
use std::collections::{BTreeSet, HashMap};

/// The lines each changed file gains, for staged and ranged runs; `None` for a full run or named
/// paths, which read every line.
pub(super) fn added_lines(ctx: &Ctx) -> Option<HashMap<String, BTreeSet<usize>>> {
    let root = &ctx.corpus.cfg.spec_home;
    let added = match &ctx.scope.range {
        Range::All | Range::Paths(_) => return None,
        Range::Staged => vcs::added_lines(root, None),
        Range::Changed(base) => vcs::added_lines(root, Some(base)),
        Range::Commit(sha) => vcs::added_lines(root, Some(&vcs::commit_diff(root, sha))),
    };
    Some(added.unwrap_or_default().into_iter().map(|(p, lines)| (p, lines.into_iter().collect())).collect())
}

/// Where document file `path` names `target` in its frontmatter or body: the first line holding
/// it, and in a ranged run the first such line the change adds; `None` when no line qualifies.
pub(super) fn line_naming(
    ctx: &Ctx,
    added: Option<&HashMap<String, BTreeSet<usize>>>,
    path: &str,
    target: &str,
) -> Option<usize> {
    let text = ctx.current(path)?;
    let kept = added.map(|a| a.get(path));
    text.lines()
        .enumerate()
        .map(|(n, l)| (n + 1, l))
        .filter(|(no, _)| kept.is_none_or(|set| set.is_some_and(|s| s.contains(no))))
        .find(|(_, l)| l.contains(target))
        .map(|(no, _)| no)
}

/// Whether a body citation at `path:line` belongs to the run.
pub(super) fn reads(added: Option<&HashMap<String, BTreeSet<usize>>>, path: &str, line: usize) -> bool {
    added.is_none_or(|a| a.get(path).is_some_and(|s| s.contains(&line)))
}
