//! L6: documents cited from outside the spec corpus (code comments, READMEs, agent instruction
//! files) still resolve. Old paths keep spreading through text agents read, so a moved or
//! retired target is reported where it is cited, not only inside documents.

use super::added::added_lines;
use super::cites_scan::{self, Patterns, Source};
use crate::check::context::Ctx;
use crate::check::finding::Finding;
use crate::check::rule::{Rule, RuleInfo};
use crate::check::scope::Range;
use crate::corpus::graph::Resolution;
use crate::corpus::trace;
use crate::workspace::owners::{PathMatch, matcher};
use regex::Regex;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::OnceLock;

pub struct CitesOutside;

/// Statuses whose documents should no longer be cited as current guidance.
const PAST: &[&str] = &["superseded", "archived", "rejected"];

fn path_token_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?:[A-Za-z0-9_.@-]+/)+[A-Za-z0-9_.@-]+").expect("static regex is valid"))
}

/// `type:owner/key`: outside documents, `[[…]]` is also TOML, shell and array syntax, so only
/// this shape (or a known alias) is read as a reference that must resolve.
fn id_shaped(target: &str) -> bool {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"^[a-z][a-z0-9-]*:[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(#\S+)?$").expect("static regex is valid")
    })
    .is_match(target)
}

struct Files {
    include: Vec<PathMatch>,
    exclude: Vec<PathMatch>,
    /// Generated copies: their sources carry the citations.
    generated: crate::check::limits::generated::Generated,
}

impl Files {
    fn wants(&self, ctx: &Ctx, p: &str) -> bool {
        self.include.iter().any(|m| m.is_match(p))
            && !self.exclude.iter().any(|m| m.is_match(p))
            && !ctx.graph.by_path.contains_key(p)
            && !ctx.corpus.cfg.raw.owners.in_nested(p)
            && !self.generated.holds(p)
    }
}

/// The files to read and, for staged or ranged runs, the lines each change added.
fn targets(ctx: &Ctx, files: &Files) -> Listed {
    let root = &ctx.corpus.cfg.spec_home;
    match &ctx.scope.range {
        Range::All => {
            let walk = crate::workspace::walk(&ctx.corpus.cfg, root).build().flatten();
            walk.filter(|e| e.file_type().is_some_and(|t| t.is_file()))
                .filter_map(|e| crate::paths::rel_of(root, e.path()))
                .filter(|p| files.wants(ctx, p))
                .map(|p| (p, None))
                .collect()
        }
        Range::Paths(named) => named.iter().filter(|p| files.wants(ctx, p)).map(|p| (p.clone(), None)).collect(),
        _ => added_lines(ctx)
            .unwrap_or_default()
            .into_iter()
            .filter(|(p, _)| files.wants(ctx, p))
            .map(|(p, lines)| (p, Some(lines)))
            .collect(),
    }
}

/// Files to read, each with the lines a ranged run reads (`None`: every line).
type Listed = Vec<(String, Option<BTreeSet<usize>>)>;

/// The files `[cites]` names for a run and what each holds, made once per run and shared by L6
/// and L11.
pub(crate) struct CitesScan {
    list: Listed,
    extracts: Vec<cites_scan::Extract>,
}

/// The run's `[cites]` scan, or `None` when `[cites]` names no paths. The runner makes it once,
/// before the rules run, so the walk, the git reads and the cache write happen once per run.
pub(crate) fn scan_cites(ctx: &Ctx) -> Option<CitesScan> {
    let cfg = &ctx.corpus.cfg.raw.cites;
    if cfg.paths.is_empty() {
        return None;
    }
    let files = Files {
        include: cfg.paths.iter().filter_map(|p| matcher(p)).collect(),
        exclude: cfg.exclude.iter().filter_map(|p| matcher(p)).collect(),
        generated: crate::check::limits::generated::load(&ctx.corpus.cfg).unwrap_or_default(),
    };
    let history: Vec<Regex> = cfg.history.iter().filter_map(|r| Regex::new(r).ok()).collect();
    let spec_paths = ctx.corpus.cfg.path_cite_re();
    let start = std::time::Instant::now();
    let list = targets(ctx, &files);
    if trace::enabled() {
        eprintln!("specfold:   L6 list      {:>7.1} ms, {} files", ms(start), list.len());
    }
    let pats = Patterns { spec_paths: &spec_paths, token: path_token_re(), history: &history };
    let known = |t: &str| ctx.graph.by_path.contains_key(t) || ctx.graph.by_alias.contains_key(t);
    let names: HashSet<u64> =
        ctx.graph.by_path.keys().chain(ctx.graph.by_alias.keys()).map(|k| cites_scan::token_hash(k)).collect();
    let src = match ctx.scope.range {
        Range::Staged => Source::Staged(&ctx.scope.in_submodules),
        _ => Source::Disk,
    };
    let extracts = cites_scan::run(&ctx.corpus.cfg, &list, src, &pats, &known, &names);
    Some(CitesScan { list, extracts })
}

/// The `[[…]]` references in `[cites]` files as L6 reads them: file, line and target.
pub(super) fn wiki_refs(ctx: &Ctx) -> Vec<(String, usize, String)> {
    let Some(s) = ctx.cites.as_ref() else { return vec![] };
    let mut out = vec![];
    for ((path, _), ex) in s.list.iter().zip(&s.extracts) {
        out.extend(ex.wiki.iter().map(|(no, _, target)| (path.clone(), *no, target.clone())));
    }
    out
}

/// Remote lookups already made in this run: each touches the filesystem, and a target is often
/// cited many times (B2).
type Memo = HashMap<String, crate::workspace::remotes::Remote>;

fn judge(ctx: &Ctx, memo: &mut Memo, at: (&str, usize), written: &str, target: &str, by_path: bool) -> Option<Finding> {
    let (path, line) = at;
    let id_of = |idx: usize| ctx.corpus.docs[idx].id.to_string();
    if !by_path {
        use crate::workspace::remotes::Remote;
        let found = memo
            .entry(target.to_string())
            .or_insert_with(|| crate::workspace::remotes::resolve(&ctx.corpus.cfg, target))
            .clone();
        let problem = match found {
            Remote::Local => None,
            Remote::Absent { .. } | Remote::Found { .. } => return None,
            Remote::Missing { name, id } => Some(format!("{written} names no document in the remote {name} ({id})")),
            Remote::OutsideSubset { name, id } => {
                let m = super::targets::outside_subset(&name, &id);
                return Some(Finding::warn("L11", path, line, format!("{written} {m}")));
            }
            Remote::MissingAnchor { name, id, anchor } => Some(format!("{name}:{id} has no anchor #{anchor}")),
            Remote::Ambiguous { name, ids } => {
                Some(format!("{written} is ambiguous in the remote {name}: {}", ids.join(", ")))
            }
        };
        if let Some(m) = problem {
            return Some(Finding::error("L6", path, line, m));
        }
    }
    match ctx.graph.resolve_from(&ctx.corpus.owners.containing(path).id, target) {
        Resolution::Doc { idx, anchor, via_alias } => {
            let id = match anchor {
                Some(a) => format!("{}#{a}", id_of(idx)),
                None => id_of(idx),
            };
            let status = ctx.corpus.docs[idx].status().unwrap_or_default();
            if via_alias || by_path {
                let how = if via_alias { "an old name" } else { "a path" };
                return Some(
                    Finding::warn("L6", path, line, format!("{written} is {how} for {id}"))
                        .fix_replace(written.to_string(), format!("[[{id}]]")),
                );
            }
            PAST.contains(&status.as_str())
                .then(|| Finding::warn("L6", path, line, format!("{written} cites {id}, which is {status}")))
        }
        Resolution::Ambiguous(list) => {
            let c: Vec<String> = list.into_iter().map(id_of).collect();
            Some(Finding::error("L6", path, line, format!("{written} is ambiguous")).with_candidates(c))
        }
        Resolution::MissingAnchor { idx, anchor } => {
            Some(Finding::error("L6", path, line, format!("{} has no anchor #{anchor}", id_of(idx))))
        }
        Resolution::Missing if by_path || !id_shaped(target) => None,
        Resolution::Missing if ctx.unchecked_target(target).is_some() => None,
        Resolution::Missing => Some(Finding::error("L6", path, line, format!("{written} names no document"))),
    }
}

impl Rule for CitesOutside {
    fn info(&self) -> &RuleInfo {
        &RuleInfo {
            id: "L6",
            title: "citations outside documents still resolve",
            explain: "Files listed in [cites] paths (code, READMEs, agent instructions) are read for [[id]] references, paths into spec directories and old paths from the alias table; a bash test such as `[[ -f x ]]` or `[[ $a == b ]]` is not a reference. A reference that names nothing is an error, and so is `[[<remote>:<id>]]` that names nothing in a configured remote whose directory is present (an absent remote directory is skipped here and reported once by L11, and an id that a remote declaring `[spec] subset = true` does not hold is an L11 warning); a reference to an owner whose directory is, or lies under, a submodule not checked out here is skipped and reported by L13; an old name or a path is reported with the id to write; a citation of a superseded, archived or rejected document is reported. Staged and ranged runs read only the lines the change adds, and lines matching [cites] history are left alone. Files inside a nested project ([owners] nested) are its own to check.",
            on_commit: true,
        }
    }

    fn run(&self, ctx: &Ctx, out: &mut Vec<Finding>) {
        let Some(s) = ctx.cites.as_ref() else { return };
        let known = |t: &str| ctx.graph.by_path.contains_key(t) || ctx.graph.by_alias.contains_key(t);
        let start = std::time::Instant::now();
        let mut memo = Memo::new();
        for ((path, _), ex) in s.list.iter().zip(&s.extracts) {
            for (no, written, target) in &ex.wiki {
                out.extend(judge(ctx, &mut memo, (path, *no), written, target, false));
            }
            for (no, t) in ex.tokens.iter().filter(|(_, t)| known(t)) {
                out.extend(judge(ctx, &mut memo, (path, *no), t, t, true));
            }
        }
        if trace::enabled() {
            eprintln!("specfold:   L6 judge     {:>7.1} ms, {} remote targets", ms(start), memo.len());
        }
    }
}

fn ms(start: std::time::Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.0
}
