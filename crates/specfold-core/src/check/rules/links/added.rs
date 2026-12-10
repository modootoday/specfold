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

/// Where the frontmatter of document file `path` names `target` as a whole token under the
/// top-level `key` (rel, pins): the first such line, and in a ranged run the first such line the
/// change adds; `None` when no line qualifies.
pub(super) fn fm_line_naming(
    ctx: &Ctx,
    added: Option<&HashMap<String, BTreeSet<usize>>>,
    path: &str,
    key: &str,
    target: &str,
) -> Option<usize> {
    let text = ctx.current(path)?;
    let kept = added.map(|a| a.get(path));
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let mut lines = text.lines().enumerate().map(|(n, l)| (n + 1, l));
    if lines.next().is_none_or(|(_, l)| l.trim_end() != "---") {
        return None;
    }
    let mut under: Option<&str> = None;
    lines
        .take_while(|(_, l)| !matches!(l.trim_end(), "---" | "..."))
        .filter(|(_, l)| {
            if let Some(k) = top_level_key(l) {
                under = Some(k);
            }
            under == Some(key)
        })
        .filter(|(no, _)| kept.is_none_or(|set| set.is_some_and(|s| s.contains(no))))
        .find(|(_, l)| names_token(l, target))
        .map(|(no, _)| no)
}

/// The key a frontmatter line opens at column 0, such as rel in a rel: line; `None` for an
/// indented, list, comment or blank line, which stays under the key above it.
fn top_level_key(line: &str) -> Option<&str> {
    if line.starts_with([' ', '\t', '-', '#']) {
        return None;
    }
    line.split_once(':').map(|(k, _)| k.trim().trim_matches(['"', '\''])).filter(|k| !k.is_empty())
}

/// Whether `line` holds `target` with no id character on either side, so `x/1` is not found in
/// `x/10`. A colon may follow it: a pins key is written `<target>: sha256:...`. Paths, aliases and
/// anchors may be non-ASCII, so any alphanumeric character counts.
fn names_token(line: &str, target: &str) -> bool {
    let inner = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-' | '/' | '#' | '.');
    !target.is_empty()
        && line.match_indices(target).any(|(at, _)| {
            let before = line[..at].chars().next_back();
            let after = line[at + target.len()..].chars().next();
            before.is_none_or(|c| !inner(c) && c != ':') && after.is_none_or(|c| !inner(c))
        })
}

/// Whether a body citation at `path:line` belongs to the run.
pub(super) fn reads(added: Option<&HashMap<String, BTreeSet<usize>>>, path: &str, line: usize) -> bool {
    added.is_none_or(|a| a.get(path).is_some_and(|s| s.contains(&line)))
}

#[cfg(test)]
mod tests {
    use super::{names_token, top_level_key};

    #[test]
    fn only_an_unindented_key_line_opens_a_block() {
        assert_eq!(top_level_key("rel:"), Some("rel"));
        assert_eq!(top_level_key("pins: {}"), Some("pins"));
        assert_eq!(top_level_key("\"rel\":"), Some("rel"));
        assert_eq!(top_level_key("'pins': {}"), Some("pins"));
        assert_eq!(top_level_key("  depends_on: [ci:adr:x/1]"), None);
        assert_eq!(top_level_key("- ci:adr:x/1"), None);
        assert_eq!(top_level_key(""), None);
    }

    #[test]
    fn a_target_is_found_only_as_a_whole_token() {
        assert!(names_token("  - ci:adr:x/1", "ci:adr:x/1"));
        assert!(names_token("rel: {depends_on: [ci:adr:x/1, ci:adr:x/2]}", "ci:adr:x/1"));
        assert!(names_token("  ci:adr:x/1: sha256:0123456789ab", "ci:adr:x/1"));
        assert!(names_token("  - 'ci:adr:x/1'", "ci:adr:x/1"));
        assert!(!names_token("  - ci:adr:x/10", "ci:adr:x/1"), "a prefix of a longer id");
        assert!(!names_token("  - aci:adr:x/1", "ci:adr:x/1"), "a suffix of a longer id");
        assert!(!names_token("  - org:ci:adr:x/1", "ci:adr:x/1"), "inside another remote reference");
        assert!(names_token("  - ci:adr:x/10, ci:adr:x/1", "ci:adr:x/1"), "a later whole occurrence");
        assert!(!names_token("  - ci:docs/설계안", "ci:docs/설계"), "a non-ASCII path continues the token");
    }
}
