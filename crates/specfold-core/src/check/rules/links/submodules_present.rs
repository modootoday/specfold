//! L13: the submodules holding owners are checked out, so citations of their documents, and
//! citations that name no owner, are checked.

use super::added::{added_lines, fm_line_naming, reads};
use super::cites::wiki_refs;
use super::resolve::external_note;
use super::targets::parent_problem;
use crate::check::context::{Ctx, key_line};
use crate::check::finding::Finding;
use crate::check::rule::{Rule, RuleInfo, skipped};
use crate::corpus::graph::{DOC_RELATIONS, Resolution};
use crate::model::{DocId, RefText};
use crate::suggest::shell::quote;
use crate::workspace::owners::Unchecked;
use crate::workspace::remotes;
use std::collections::{BTreeMap, BTreeSet, HashSet};

pub struct SubmodulesPresent;

/// A citation's file and line.
type At = (String, usize);

/// Every citation L1, L3 or L6 skipped: by submodule with the owners cited there, and apart, those
/// that name no owner.
#[derive(Default)]
struct Cited {
    subs: BTreeMap<String, (BTreeSet<String>, Vec<At>)>,
    bare: Vec<At>,
}

impl Cited {
    fn note(&mut self, why: Unchecked, target: &str, at: At) {
        match why {
            Unchecked::Owner(sub) => {
                let entry = self.subs.entry(sub.to_string()).or_default();
                entry.0.extend(DocId::parse(&RefText::parse(target).target).map(|id| id.owner));
                entry.1.push(at);
            }
            Unchecked::Bare => self.bare.push(at),
        }
    }
}

/// Why L1, L3 or L6 skips `target`: local, missing here, not left to a mounting workspace, and
/// either of an owner in a submodule not checked out or of no owner while one is absent. L1 also
/// reports an external note first, so a body reference passes `body`.
fn skipped_for<'a>(ctx: &'a Ctx, from_owner: &str, target: &str, body: bool) -> Option<Unchecked<'a>> {
    if remotes::split(&ctx.corpus.cfg, target).is_some() {
        return None;
    }
    if !matches!(ctx.graph.resolve_from(from_owner, target), Resolution::Missing) {
        return None;
    }
    if parent_problem(ctx, target, None).is_some() {
        return None;
    }
    if body && external_note(ctx, &RefText::parse(target).target).is_some() {
        return None;
    }
    ctx.unchecked_target(target)
}

/// The body references and relation targets of the covered documents, keeping in a ranged run
/// only those on a line the change adds.
fn in_documents(ctx: &Ctx, cited: &mut Cited) {
    let added = added_lines(ctx);
    let added = added.as_ref();
    for (i, d) in ctx.corpus.docs.iter().enumerate() {
        if !ctx.scope.covers(i) || skipped(d, "L13") {
            continue;
        }
        for l in d.links.iter().filter(|l| reads(added, &l.path, l.line)) {
            if let Some(why) = skipped_for(ctx, &d.id.owner, &l.item, true) {
                cited.note(why, &l.item, (l.path.clone(), l.line));
            }
        }
        let rels = d.rel().into_iter().filter(|(kind, _)| DOC_RELATIONS.contains(&kind.as_str()));
        for t in rels.flat_map(|(_, ts)| ts) {
            let Some(why) = skipped_for(ctx, &d.id.owner, &t, false) else { continue };
            let line = match fm_line_naming(ctx, added, &d.path, "rel", &t) {
                Some(line) => line,
                None if added.is_none() => key_line(ctx, &d.path, "rel"),
                None => continue,
            };
            cited.note(why, &t, (d.path.clone(), line));
        }
    }
}

/// The `[[…]]` references of `[cites]` files; the scan already keeps only added lines in a
/// ranged run. L6 reports a reference that names no owner only when it is id-shaped, so only
/// owner targets count here.
fn in_cites(ctx: &Ctx, cited: &mut Cited) {
    // A [cites] glob may reach a bundle's chapter files, whose references d.links already holds.
    let chapters: HashSet<&str> = ctx.corpus.docs.iter().flat_map(|d| d.chapters.iter().map(String::as_str)).collect();
    for (path, line, target) in wiki_refs(ctx) {
        if chapters.contains(path.as_str()) {
            continue;
        }
        let owner = &ctx.corpus.owners.containing(&path).id;
        if let Some(why @ Unchecked::Owner(_)) = skipped_for(ctx, owner, &target, false) {
            cited.note(why, &target, (path, line));
        }
    }
}

/// `n target(s)`.
fn targets(n: usize) -> String {
    if n == 1 { "1 target".to_string() } else { format!("{n} targets") }
}

impl Rule for SubmodulesPresent {
    fn info(&self) -> &RuleInfo {
        &RuleInfo {
            id: "L13",
            title: "the submodules holding owners are checked out",
            explain: "An owner from [owners.kinds] may live in a submodule (a gitlink in the index, or a .gitmodules entry): its directory is the submodule, or lies under it (a kind such as libs/family/tiers/* inside the submodule libs/family). The owner's directory is found by reading its id back through the kind's id template. In a checkout without submodules, such as a CI job with submodules off, that directory is empty, so a reference, relation or [cites] citation of one of its documents cannot be found: L1, L3 and L6 skip such a target instead of reporting it as naming no document. While such a submodule is absent, a reference or relation target that names no owner (a slug, an alias, an old path) and is found nowhere may name a document there, so L1 and L3 skip it too. L13 reports once per submodule, at its first citation, with the owners cited there, how many citations went unchecked and the command that checks it out; targets without an owner get one finding of their own, with their count and the submodules not checked out. A submodule that is checked out is read like any directory, so a missing id there is still an L1, L3 or L6 error, and so is a target without an owner when every such submodule is checked out; an owner whose plain directory is merely empty, or one also found on disk outside the submodule, stays checked. Staged and ranged runs report it only when the change adds such a citation. It is a warning; `[check.severity] L13 = \"error\"` fails a run that cannot check them, and `\"off\"` silences it for a job that never checks submodules out. Remotes (L11) and the mounting workspace (L12) are reported by their own rules.",
            on_commit: true,
        }
    }

    fn run(&self, ctx: &Ctx, out: &mut Vec<Finding>) {
        if ctx.corpus.cfg.raw.owners.kinds.is_empty() {
            return;
        }
        let mut cited = Cited::default();
        in_documents(ctx, &mut cited);
        in_cites(ctx, &mut cited);
        for (sub, (owners, mut at)) in cited.subs {
            at.sort();
            let Some((path, line)) = at.first() else { continue };
            let owners: Vec<&str> = owners.iter().map(String::as_str).collect();
            let who = match owners.as_slice() {
                [one] => format!("owner {one} lives"),
                many => format!("owners {} live", many.join(", ")),
            };
            // The -- keeps a path that starts with a dash from being read as an option.
            let word = quote(&sub);
            let cmd = format!("git submodule update --init -- {word}");
            let n = targets(at.len());
            let msg = format!("{who} in submodule {sub}, which is not checked out: {n} unchecked; next: {cmd}");
            out.push(Finding::warn("L13", path, *line, msg).fix_cmd(cmd));
        }
        cited.bare.sort();
        if let Some((path, line)) = cited.bare.first() {
            let subs = ctx.unchecked_owners().submodules();
            let (noun, verb) = if subs.len() == 1 { ("submodule", "is") } else { ("submodules", "are") };
            let n = targets(cited.bare.len());
            let cmd = "git submodule update --init";
            let msg = format!(
                "{n} without an owner unchecked while {noun} {} {verb} not checked out; next: {cmd}",
                subs.join(", ")
            );
            out.push(Finding::warn("L13", path, *line, msg).fix_cmd(cmd));
        }
    }
}
