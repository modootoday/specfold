//! L11: a remote that documents cite can be read, so their citations of it are checked.

use super::added::{added_lines, fm_line_naming, reads};
use super::cites::wiki_refs;
use crate::check::context::{Ctx, key_line};
use crate::check::finding::Finding;
use crate::check::rule::{Rule, RuleInfo, skipped};
use crate::corpus::graph::DOC_RELATIONS;
use crate::workspace::remotes;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::PathBuf;

pub struct RemotesPresent;

/// Why a remote cannot be read.
enum Absent {
    /// None of its directories is on disk; the directories tried.
    NoDir(Vec<PathBuf>),
    /// Its directory is on disk but its spec.toml cannot be read.
    Unreadable(PathBuf),
}

/// A frontmatter citation: the top-level key it sits under and its target.
type FmTarget = (&'static str, String);

/// The relation and pin targets of the documents the run covers, whatever remote they name.
fn fm_targets(ctx: &Ctx) -> Vec<(usize, Vec<FmTarget>)> {
    let mut out = vec![];
    for (i, d) in ctx.corpus.docs.iter().enumerate() {
        if !ctx.scope.covers(i) || skipped(d, "L11") {
            continue;
        }
        let rel = d.rel().into_iter().filter(|(k, _)| DOC_RELATIONS.contains(&k.as_str()));
        let mut ts: Vec<FmTarget> = rel.flat_map(|(_, ts)| ts).map(|t| ("rel", t)).collect();
        let pins = d.fm().and_then(|m| m.get("pins")).and_then(|p| p.as_object());
        ts.extend(pins.into_iter().flat_map(|m| m.keys().map(|k| ("pins", k.clone()))));
        out.push((i, ts));
    }
    out
}

/// The remotes named by any citation the run may read, found without reading a remote.
fn cited_names<'a>(
    ctx: &'a Ctx,
    fm: &'a [(usize, Vec<FmTarget>)],
    refs: &'a [(String, usize, String)],
) -> BTreeSet<&'a str> {
    let cfg = &ctx.corpus.cfg;
    let links = fm.iter().flat_map(|(i, _)| ctx.corpus.docs[*i].links.iter().map(|l| l.item.as_str()));
    let fm = fm.iter().flat_map(|(_, ts)| ts.iter().map(|(_, t)| t.as_str()));
    let refs = refs.iter().map(|(_, _, t)| t.as_str());
    links.chain(fm).chain(refs).filter_map(|t| remotes::split(cfg, t).map(|(name, _)| name)).collect()
}

/// Each cited remote the other L rules skip because it cannot be loaded. Only a cited remote is
/// loaded, so a run that cites none reads no remote.
fn absent(ctx: &Ctx, cited: &BTreeSet<&str>) -> BTreeMap<String, Absent> {
    let cfg = &ctx.corpus.cfg;
    let mut out = BTreeMap::new();
    for (name, r) in cfg.raw.remotes.iter().filter(|(name, _)| cited.contains(name.as_str())) {
        if remotes::load(cfg, name).is_some() {
            continue;
        }
        let mut tried: Vec<PathBuf> = vec![];
        for p in std::iter::once(&r.path).chain(&r.paths).map(|p| cfg.expand_path(p)) {
            if !tried.contains(&p) {
                tried.push(p);
            }
        }
        let why = match tried.iter().find(|p| p.is_dir()) {
            Some(dir) => Absent::Unreadable(dir.clone()),
            None => Absent::NoDir(tried),
        };
        out.insert(name.clone(), why);
    }
    out
}

/// Every citation the run reads of an absent remote, by remote: file and line.
fn citations(
    ctx: &Ctx,
    absent: &BTreeMap<String, Absent>,
    fm: &[(usize, Vec<FmTarget>)],
    refs: Vec<(String, usize, String)>,
) -> BTreeMap<String, Vec<(String, usize)>> {
    let cfg = &ctx.corpus.cfg;
    let added = added_lines(ctx);
    let added = added.as_ref();
    let of_absent = |text: &str| remotes::split(cfg, text).is_some_and(|(name, _)| absent.contains_key(name));
    let mut cited: BTreeMap<String, Vec<(String, usize)>> = BTreeMap::new();
    let mut note = |text: &str, path: &str, line: usize| {
        if let Some((name, _)) = remotes::split(cfg, text) {
            cited.entry(name.to_string()).or_default().push((path.to_string(), line));
        }
    };
    for (i, ts) in fm {
        let d = &ctx.corpus.docs[*i];
        for l in d.links.iter().filter(|l| of_absent(&l.item) && reads(added, &l.path, l.line)) {
            note(&l.item, &l.path, l.line);
        }
        for (key, t) in ts.iter().filter(|(_, t)| of_absent(t)) {
            // A ranged run counts a frontmatter citation only on a line the change adds.
            match fm_line_naming(ctx, added, &d.path, key, t) {
                Some(line) => note(t, &d.path, line),
                None if added.is_none() => note(t, &d.path, key_line(ctx, &d.path, key)),
                None => {}
            }
        }
    }
    // A [cites] glob may reach a bundle's chapter files, whose references d.links already holds.
    let chapters: HashSet<&str> = ctx.corpus.docs.iter().flat_map(|d| d.chapters.iter().map(String::as_str)).collect();
    for (path, line, target) in refs {
        if of_absent(&target) && !chapters.contains(path.as_str()) {
            note(&target, &path, line);
        }
    }
    cited
}

/// The finding's reason and next step for remote `name`.
fn why(name: &str, absent: &Absent) -> String {
    match absent {
        Absent::NoDir(tried) => {
            let tried: Vec<String> = tried.iter().map(|p| p.display().to_string()).collect();
            format!(
                "none of its directories is on disk (tried {}); check it out there or fix [remotes.{name}] in spec.toml",
                tried.join(", ")
            )
        }
        Absent::Unreadable(dir) => format!(
            "{} is on disk but its spec.toml cannot be read; run spec check there, or fix [remotes.{name}] in spec.toml",
            dir.display()
        ),
    }
}

impl Rule for RemotesPresent {
    fn info(&self) -> &RuleInfo {
        &RuleInfo {
            id: "L11",
            title: "every cited remote is on disk",
            explain: "A body reference, relation, pin or [cites] citation written <remote>:<id> is checked only when that remote can be read; L1, L3, L6 and L7 skip it otherwise, so a repository cloned on its own, or a CI job without that checkout, would pass without reading it. L11 reports each remote in [remotes] that is cited at least once and cannot be read: either none of its directories (path, then paths) is on disk, or the directory is there but its spec.toml cannot be read (bad TOML, an unknown key, an unsupported schema). It reports once per remote, at its first citation, with the number of citations and every directory tried, or the directory whose spec.toml failed. A remote nobody cites is not reported, and neither is a target under a relation name L3 does not know. Staged and ranged runs report a remote only when the change adds a citation of it: a body reference on an added line, or a frontmatter target written as a whole token on an added frontmatter line. It is a warning, so a checkout without the remote still passes; to require the remote, set `[check.severity] L11 = \"error\"`. To clear it, check the remote out at one of those directories (or repair its spec.toml), add the directory it has here to `paths`, or drop the citations. A remote whose own spec.toml sets `[spec] subset = true` is a vendored copy of some documents of the real repository: a reference, relation, pin or [cites] citation of an id it does not hold cannot be checked here, so L1, L3, L6 and L7 report it as an L11 warning at each citation instead of an error; ids it holds are checked as usual. The workspace that mounts this repository (`[owners] mount`) is L12's.",
            on_commit: true,
        }
    }

    fn run(&self, ctx: &Ctx, out: &mut Vec<Finding>) {
        if ctx.corpus.cfg.raw.remotes.is_empty() {
            return;
        }
        let fm = fm_targets(ctx);
        let refs = wiki_refs(ctx);
        let absent = absent(ctx, &cited_names(ctx, &fm, &refs));
        if absent.is_empty() {
            return;
        }
        for (name, mut at) in citations(ctx, &absent, &fm, refs) {
            let Some(reason) = absent.get(&name).map(|a| why(&name, a)) else { continue };
            at.sort();
            let n = at.len();
            let Some((path, line)) = at.first() else { continue };
            let (what, verb) = if n == 1 { ("citation", "is") } else { ("citations", "are") };
            let msg = format!("{n} {what} of the remote {name} {verb} not checked: {reason}");
            out.push(Finding::warn("L11", path, *line, msg).fix_cmd("spec doctor"));
        }
    }
}
