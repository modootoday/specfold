//! A document that moves to another owner takes its ratcheted counts with it, so the record's
//! total does not change and neither owner shows a rise or a fall the move alone caused.

use super::{AUDIT_PREFIX, Record, load, parse_audit_kinds};
use crate::check::audit::types::{Filter, Kind};
use crate::check::finding::Severity;
use crate::check::{Options, Range, Selection};
use crate::corpus::Corpus;
use crate::corpus::graph::Graph;
use anyhow::{Result, anyhow};
use std::collections::BTreeMap;

/// The ratchet record with the counts of everything on `old` (a file, or a bundle folder and
/// what is under it) carried from owner `from` to owner `to`, rendered as written. None when
/// there is no record, the owner does not change, or nothing on `old` is counted.
pub fn follow_move(
    c: &Corpus,
    g: &Graph,
    opts: &Options,
    old: &str,
    (from, to): (&str, &str),
) -> Result<Option<(String, String)>> {
    if from == to || c.cfg.raw.ratchet.is_empty() {
        return Ok(None);
    }
    let (Some(rel), Some(rec)) = (c.cfg.raw.ratchet.file.clone(), load(c)?) else { return Ok(None) };
    let counted = counted_on(c, g, opts, old)?;
    let Some(next) = carried(&rec, &counted, from, to) else { return Ok(None) };
    Ok(Some((rel, serde_json::to_string_pretty(&next)? + "\n")))
}

/// What the record counts today for the files on `old`, per rule or audit kind key.
fn counted_on(c: &Corpus, g: &Graph, opts: &Options, old: &str) -> Result<BTreeMap<String, usize>> {
    let on = |path: &str| path == old || path.strip_prefix(old).is_some_and(|rest| rest.starts_with('/'));
    let mut out = BTreeMap::new();
    let rules = &c.cfg.raw.ratchet.rules;
    if !rules.is_empty() {
        let report = crate::check::run(c, g, Range::All, opts, &Selection { only: rules.clone(), skip: vec![] })?;
        for f in report.findings.iter().filter(|f| f.severity == Severity::Warn && on(&f.path)) {
            if rules.contains(&f.rule) {
                *out.entry(f.rule.clone()).or_default() += 1;
            }
        }
    }
    let kinds = parse_audit_kinds(&c.cfg.raw.ratchet.audit_kinds)
        .map_err(|bad| anyhow!("unknown audit kind '{bad}' in [ratchet] audit_kinds"))?;
    // A gap is counted for an owner as a whole, not for a file, so no move carries one.
    let by_file: Vec<Kind> = kinds.into_iter().filter(|k| *k != Kind::Gap).collect();
    for (key, path) in audit_items(c, g, &by_file) {
        if on(&path) {
            *out.entry(key).or_default() += 1;
        }
    }
    Ok(out)
}

/// Every audit item of these kinds as its record key and path.
fn audit_items(c: &Corpus, g: &Graph, kinds: &[Kind]) -> Vec<(String, String)> {
    if kinds.is_empty() {
        return vec![];
    }
    let mut diag = crate::check::audit::diagnose::run(c, g, &Filter { owners: vec![], kinds: kinds.to_vec() });
    if kinds.contains(&Kind::Plugin) {
        crate::check::audit::plugins::run(c, g, &mut diag.items);
    }
    diag.items.into_iter().map(|item| (format!("{AUDIT_PREFIX}{}", item.kind.as_str()), item.path)).collect()
}

/// The record with `counted` taken from `from` and given to `to`, key by key. A key takes no
/// more than `from` has recorded, so the total never changes. None when nothing moves.
pub fn carried(rec: &Record, counted: &BTreeMap<String, usize>, from: &str, to: &str) -> Option<Record> {
    let mut counts = rec.counts.clone();
    let mut moved = false;
    for (key, n) in counted {
        let Some(per) = counts.get_mut(key) else { continue };
        let have = per.get(from).copied().unwrap_or(0);
        let take = have.min(*n);
        if take == 0 {
            continue;
        }
        moved = true;
        if have == take {
            per.remove(from);
        } else {
            per.insert(from.to_string(), have - take);
        }
        *per.entry(to.to_string()).or_default() += take;
    }
    moved.then(|| Record { schema: rec.schema.clone(), counts })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::limits::ratchet::{Counts, SCHEMA};

    fn record(v: &[(&str, &str, usize)]) -> Record {
        let mut counts = Counts::new();
        for (key, owner, n) in v {
            counts.entry(key.to_string()).or_default().insert(owner.to_string(), *n);
        }
        Record { schema: SCHEMA.into(), counts }
    }

    fn total(r: &Record) -> usize {
        r.counts.values().flat_map(|per| per.values()).sum()
    }

    #[test]
    fn a_move_carries_its_counts_and_keeps_the_total() {
        let rec = record(&[("audit:open-item", "ws", 33), ("audit:open-item", "shop", 4), ("L8", "ws", 2)]);
        let counted = BTreeMap::from([("audit:open-item".to_string(), 5), ("L8".to_string(), 2)]);
        let next = carried(&rec, &counted, "ws", "shop").unwrap();
        assert_eq!(
            next.counts,
            record(&[("audit:open-item", "ws", 28), ("audit:open-item", "shop", 9), ("L8", "shop", 2)]).counts
        );
        assert_eq!(total(&next), total(&rec));
    }

    #[test]
    fn a_move_takes_no_more_than_the_old_owner_has_recorded() {
        let rec = record(&[("L8", "ws", 1)]);
        let counted = BTreeMap::from([("L8".to_string(), 3), ("X2".to_string(), 1)]);
        let next = carried(&rec, &counted, "ws", "shop").unwrap();
        assert_eq!(next.counts, record(&[("L8", "shop", 1)]).counts);
    }

    #[test]
    fn nothing_counted_leaves_the_record_alone() {
        let rec = record(&[("L8", "ws", 1)]);
        assert!(carried(&rec, &BTreeMap::new(), "ws", "shop").is_none());
        assert!(carried(&rec, &BTreeMap::from([("L8".to_string(), 2)]), "blog", "shop").is_none());
    }
}
