//! L12: the workspace that mounts this repository is on disk when targets are left to it.

use super::added::{added_lines, fm_line_naming, reads};
use crate::check::context::{Ctx, key_line};
use crate::check::finding::Finding;
use crate::check::rule::{Rule, RuleInfo, skipped};
use crate::corpus::graph::{DOC_RELATIONS, Resolution};
use crate::workspace::remotes::{self, Parent};

pub struct MountPresent;

/// Every reference and relation target the run reads that L1 or L3 hands to the mounting
/// workspace: file and line. L1 hands over a reference that names nothing here; L3 also a
/// target whose anchor is missing here.
fn left_to_parent(ctx: &Ctx) -> Vec<(String, usize)> {
    let cfg = &ctx.corpus.cfg;
    let added = added_lines(ctx);
    let added = added.as_ref();
    let local = |t: &str| remotes::split(cfg, t).is_none();
    let body = |owner: &str, t: &str| local(t) && matches!(ctx.graph.resolve_from(owner, t), Resolution::Missing);
    let rel = |owner: &str, t: &str| {
        local(t) && matches!(ctx.graph.resolve_from(owner, t), Resolution::Missing | Resolution::MissingAnchor { .. })
    };
    let mut out = vec![];
    for (i, d) in ctx.corpus.docs.iter().enumerate() {
        if !ctx.scope.covers(i) || skipped(d, "L12") {
            continue;
        }
        for l in d.links.iter().filter(|l| reads(added, &l.path, l.line) && body(&d.id.owner, &l.item)) {
            out.push((l.path.clone(), l.line));
        }
        for (kind, targets) in d.rel() {
            if !DOC_RELATIONS.contains(&kind.as_str()) {
                continue;
            }
            for t in targets.iter().filter(|t| rel(&d.id.owner, t)) {
                match fm_line_naming(ctx, added, &d.path, t) {
                    Some(line) => out.push((d.path.clone(), line)),
                    None if added.is_none() => out.push((d.path.clone(), key_line(ctx, &d.path, "rel"))),
                    None => {}
                }
            }
        }
    }
    out
}

impl Rule for MountPresent {
    fn info(&self) -> &RuleInfo {
        &RuleInfo {
            id: "L12",
            title: "the mounting workspace is on disk when targets are left to it",
            explain: "In a repository with `[owners] mount`, a reference or relation target that names nothing here (for a relation, also one whose anchor is missing here) is looked up in the workspace that mounts it: the repository root minus the mount, holding a spec.toml. When that workspace is not on disk, as in a clone checked out on its own, L1 and L3 skip such targets, so a target that names nothing anywhere would pass. L12 reports that once, at the first such target, with how many there are and the directory where the workspace was looked for. A mounted repository whose targets all resolve here is not reported, and without a mount the rule does nothing. Staged and ranged runs report it only when the change adds such a target. It is a warning; `[check.severity] L12 = \"error\"` fails a run that cannot check them, and `\"off\"` silences it for a clone that is meant to be checked alone. It is separate from L11, which reports absent [remotes]: a remote is named in each citation, while the workspace receives whatever names nothing here, so a project may hold the two to different levels.",
            on_commit: true,
        }
    }

    fn run(&self, ctx: &Ctx, out: &mut Vec<Finding>) {
        let cfg = &ctx.corpus.cfg;
        let Some(mount) = cfg.raw.owners.mount_dir() else { return };
        // A present workspace is the usual case, and parent() is read once per process.
        if !matches!(remotes::parent(cfg), Parent::Absent) {
            return;
        }
        let mut at = left_to_parent(ctx);
        at.sort();
        let n = at.len();
        let Some((path, line)) = at.first() else { return };
        let home = std::fs::canonicalize(&cfg.spec_home).unwrap_or_else(|_| cfg.spec_home.clone());
        let why = match remotes::root_of(&home, mount) {
            Some(dir) => format!("{} holds no readable spec.toml", dir.display()),
            None => format!("this checkout is not at {mount} inside a workspace"),
        };
        let (what, verb) = if n == 1 { ("reference", "is") } else { ("references", "are") };
        let msg = format!(
            "{n} {what} left to the mounting workspace {verb} not checked: {why}; check this repository out at {mount} in the workspace, or set [check.severity] L12 = \"off\" for a clone checked alone"
        );
        out.push(Finding::warn("L12", path, *line, msg));
    }
}
