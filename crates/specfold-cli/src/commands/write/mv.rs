//! `spec mv`.

use super::preview;
use crate::cli::args::{global::Global, write::MvArgs};
use crate::output::Output;
use crate::session;
use anyhow::Result;
use serde_json::json;
use specfold_core::authoring::mv::{self, Move};
use specfold_core::authoring::plan::Plan;
use specfold_core::check::Options;
use specfold_core::check::limits::ratchet;
use specfold_core::model::{DocId, Tier};
use specfold_core::workspace::vcs;

/// A move to another owner carries the document's ratcheted counts to that owner in the same
/// plan, so the move alone raises or lowers no owner's count. Returns the record it rewrites.
fn carry_ratchet(s: &session::Session, idx: usize, to: &str, plan: &mut Plan) -> Result<Option<String>> {
    let d = &s.corpus.docs[idx];
    let Some(to) = DocId::parse(to) else { return Ok(None) };
    if plan.changes.is_empty() || to.owner == d.id.owner {
        return Ok(None);
    }
    let old = d.dir.clone().unwrap_or_else(|| d.path.clone());
    let commands = crate::cli::describe::commands().into_iter().map(|c| c.name).collect();
    let opts = Options { commands, ..Options::default() };
    let owners = (d.id.owner.as_str(), to.owner.as_str());
    let Some((rel, text)) = ratchet::follow_move(&s.corpus, &s.graph, &opts, &old, owners)? else { return Ok(None) };
    plan.write(rel.clone(), text, false);
    Ok(Some(rel))
}

pub fn run(g: &Global, a: &MvArgs) -> Result<Output> {
    let s = session::open(g)?;
    let idx = session::resolve(&s, &a.doc)?;
    let (moved, mut plan) = mv::plan(
        &s.corpus,
        idx,
        &Move {
            owner: a.owner.clone(),
            slug: a.slug.clone(),
            tier: a.tier.as_deref().map(|t| if t == "local" { Tier::Local } else { Tier::Committed }),
        },
    )?;
    let o = Output::new("mv")
        .unpaged()
        .field("from", moved.from.clone())
        .field("to", moved.to.clone())
        .field("path", moved.path.clone())
        .field("references", moved.references)
        .head(format!(
            "{} -> {}  ({} other document(s) citing it rewritten; files outside documents are not: spec check --rule L6)",
            moved.from, moved.to, moved.references
        ));
    let old_path = s.corpus.docs[idx].path.clone();
    let mut o = o;
    if let Some(record) = carry_ratchet(&s, idx, &moved.to, &mut plan)? {
        o = o.field("ratchet", record);
    }
    let mut cited = 0;
    if a.cited_paths {
        // Plain-text paths in READMEs and notes are not references, so mv does not rewrite
        // them; listing them lets the caller fix each one.
        let root = &s.corpus.cfg.spec_home;
        let docs: std::collections::HashSet<&str> = s.corpus.docs.iter().map(|d| d.path.as_str()).collect();
        for f in vcs::tracked(root, &[]).unwrap_or_default() {
            if !f.ends_with(".md") || docs.contains(f.as_str()) {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(root.join(&f)) else { continue };
            for (i, line) in text.lines().enumerate() {
                if line.contains(&old_path) {
                    cited += 1;
                    let at = format!("{f}:{}", i + 1);
                    o = o.item(
                        json!({"path": at, "cites": old_path, "now": moved.path}),
                        format!("cites old path  {at}"),
                    );
                }
            }
        }
        o = o.field("cited_paths", cited);
    }
    // C108: the rerun keeps every flag that shaped the move.
    let mut rerun = format!("spec mv {}", specfold_core::suggest::shell::quote(&a.doc));
    for (flag, v) in [("--owner", &a.owner), ("--slug", &a.slug), ("--tier", &a.tier)] {
        if let Some(v) = v {
            rerun.push_str(&format!(" {flag} {}", specfold_core::suggest::shell::quote(v)));
        }
    }
    if a.cited_paths {
        rerun.push_str(" --cited-paths");
    }
    rerun.push_str(" --write");
    if plan.changes.is_empty() {
        // C164: already there; as set does, nothing written and no undo.
        return Ok(o
            .field("written", false)
            .field("changed", false)
            .foot("no change: the document is already at this id and path")
            .next(format!("spec show {}", specfold_core::suggest::shell::word(&moved.to))));
    }
    let max = s.corpus.cfg.raw.write.max_files;
    let (o, written) = preview::finish_bounded(o, &plan, &s.corpus.cfg.spec_home, max, a.write, a.yes, &rerun)?;
    Ok(if !written && o.summary.contains_key("bounded") {
        o
    } else if cited > 0 && written {
        o.next(format!("replace {old_path} with {} in the {cited} line(s) listed", moved.path))
    } else if cited > 0 {
        o.foot(format!("{cited} line(s) outside the documents cite the old path; fix them after the move"))
    } else if written {
        o.next(format!(
            "spec check --rule L1 --rule P1 --rule S2 --rule L8  # then: spec show {}",
            specfold_core::suggest::shell::word(&moved.to)
        ))
    } else {
        o
    })
}
