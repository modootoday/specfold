//! L11: a remote that documents cite is on disk, so their citations of it are checked.

use super::added::{added_lines, line_naming, reads};
use super::cites::wiki_refs;
use crate::check::context::{Ctx, key_line};
use crate::check::finding::Finding;
use crate::check::rule::{Rule, RuleInfo, skipped};
use crate::workspace::remotes;
use std::collections::BTreeMap;
use std::path::PathBuf;

pub struct RemotesPresent;

/// Each configured remote with none of its directories on disk, with the directories tried.
fn absent(ctx: &Ctx) -> BTreeMap<String, Vec<PathBuf>> {
    let cfg = &ctx.corpus.cfg;
    let mut out = BTreeMap::new();
    for (name, r) in &cfg.raw.remotes {
        let mut tried: Vec<PathBuf> = vec![];
        for p in std::iter::once(&r.path).chain(&r.paths).map(|p| cfg.expand_path(p)) {
            if !tried.contains(&p) {
                tried.push(p);
            }
        }
        if !tried.iter().any(|p| p.is_dir()) {
            out.insert(name.clone(), tried);
        }
    }
    out
}

/// Every citation the run reads of an absent remote, by remote: file and line.
fn citations(ctx: &Ctx, absent: &BTreeMap<String, Vec<PathBuf>>) -> BTreeMap<String, Vec<(String, usize)>> {
    let cfg = &ctx.corpus.cfg;
    let added = added_lines(ctx);
    let added = added.as_ref();
    let mut cited: BTreeMap<String, Vec<(String, usize)>> = BTreeMap::new();
    let mut note = |text: &str, path: &str, line: usize| {
        if let Some((name, _)) = remotes::split(cfg, text)
            && absent.contains_key(name)
        {
            cited.entry(name.to_string()).or_default().push((path.to_string(), line));
        }
    };
    for (i, d) in ctx.corpus.docs.iter().enumerate() {
        if !ctx.scope.covers(i) || skipped(d, "L11") {
            continue;
        }
        for l in d.links.iter().filter(|l| reads(added, &l.path, l.line)) {
            note(&l.item, &l.path, l.line);
        }
        let pins = d.fm().and_then(|m| m.get("pins")).and_then(|p| p.as_object()).map(|m| m.keys().cloned());
        let rel = d.rel().into_iter().filter(|(k, _)| k != "governs").flat_map(|(_, ts)| ts);
        for t in rel.chain(pins.into_iter().flatten()) {
            if remotes::split(cfg, &t).is_none() {
                continue;
            }
            // A ranged run counts a frontmatter citation only on a line the change adds.
            match line_naming(ctx, added, &d.path, &t) {
                Some(line) => note(&t, &d.path, line),
                None if added.is_none() => note(&t, &d.path, key_line(ctx, &d.path, "rel")),
                None => {}
            }
        }
    }
    for (path, line, target) in wiki_refs(ctx) {
        note(&target, &path, line);
    }
    cited
}

impl Rule for RemotesPresent {
    fn info(&self) -> &RuleInfo {
        &RuleInfo {
            id: "L11",
            title: "every cited remote is on disk",
            explain: "A body reference, relation, pin or [cites] citation written <remote>:<id> is checked only when that remote's directory is on disk; L1, L3, L6 and L7 skip it otherwise, so a repository cloned on its own, or a CI job without that checkout, would pass without reading it. L11 reports each remote in [remotes] that is cited at least once and has none of its directories (path, then paths) on disk: once per remote, at its first citation, with the number of citations and every directory tried. A remote nobody cites is not reported. Staged and ranged runs report a remote only when the change adds a citation of it, on the lines the change adds, as L6 reads them. It is a warning, so a checkout without the remote still passes; to require the remote, set `[check.severity] L11 = \"error\"`. To clear it, check the remote out at one of those directories, add the directory it has here to `paths`, or drop the citations. The workspace that mounts this repository (`[owners] mount`) is L12's.",
            on_commit: true,
        }
    }

    fn run(&self, ctx: &Ctx, out: &mut Vec<Finding>) {
        let absent = absent(ctx);
        if absent.is_empty() {
            return;
        }
        for (name, mut at) in citations(ctx, &absent) {
            at.sort();
            let n = at.len();
            let (path, line) = &at[0];
            let tried: Vec<String> = absent[&name].iter().map(|p| p.display().to_string()).collect();
            let (what, verb) = if n == 1 { ("citation", "is") } else { ("citations", "are") };
            let msg = format!(
                "{n} {what} of the remote {name} {verb} not checked: none of its directories is on disk (tried {}); check it out there or fix [remotes.{name}] in spec.toml",
                tried.join(", ")
            );
            out.push(Finding::warn("L11", path, *line, msg).fix_cmd("spec doctor"));
        }
    }
}
