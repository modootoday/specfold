//! Owners whose directory is, or lies under, a submodule this checkout has not initialised (a CI
//! job with submodules off): their documents cannot be on disk, so a target naming them, or a
//! target naming no owner at all, cannot be proven missing.

use super::patterns::{fill, uncapture};
use super::types::Owners;
use crate::config::Config;
use crate::model::{DocId, RefText};
use crate::paths::is_under;
use std::collections::BTreeSet;
use std::path::Path;

/// Why a target that names nothing here is not checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unchecked<'a> {
    /// Its owner's directory is, or lies under, this submodule, which is not checked out.
    Owner(&'a str),
    /// It names no owner (a slug, an alias, an old path) while such a submodule is not checked
    /// out, so it may name a document there.
    Bare,
}

/// The submodules not checked out that may hold an owner of `[owners.kinds]`, and how owner ids
/// map onto directories.
#[derive(Debug, Clone, Default)]
pub struct UncheckedOwners {
    subs: Vec<String>,
    /// Each kind as (pattern, id template).
    kinds: Vec<(String, String)>,
    /// Owner ids found on disk outside those submodules, which stay checked.
    present: BTreeSet<String>,
}

impl UncheckedOwners {
    /// Reads the repository's submodules once and keeps those that hold no files and that an
    /// owner kind's directory is, or lies under.
    pub fn load(cfg: &Config, owners: &Owners) -> Self {
        let raw = &cfg.raw.owners;
        if raw.kinds.is_empty() {
            return Self::default();
        }
        let root = &cfg.spec_home;
        let subs: Vec<String> = crate::workspace::projects::submodules(root)
            .into_iter()
            .filter(|p| !raw.in_nested(p) && raw.kinds.iter().any(|k| may_hold(&k.pattern, p)))
            .filter(|p| not_checked_out(&root.join(p)))
            .collect();
        if subs.is_empty() {
            return Self::default();
        }
        let present =
            owners.list.iter().filter(|o| !subs.iter().any(|s| is_under(&o.path, s))).map(|o| o.id.clone()).collect();
        let kinds = raw.kinds.iter().map(|k| (k.pattern.clone(), k.id.clone())).collect();
        UncheckedOwners { subs, kinds, present }
    }

    /// Whether every submodule an owner may live in is checked out.
    pub fn is_empty(&self) -> bool {
        self.subs.is_empty()
    }

    /// The submodules not checked out that may hold owners, in repository order.
    pub fn submodules(&self) -> &[String] {
        &self.subs
    }

    /// Why `target`, which names nothing here, is not checked: `None` when it can be judged.
    pub fn why(&self, target: &str) -> Option<Unchecked<'_>> {
        if self.subs.is_empty() {
            return None;
        }
        match DocId::parse(&RefText::parse(target).target) {
            Some(id) => self.submodule_of_owner(&id.owner).map(Unchecked::Owner),
            None => Some(Unchecked::Bare),
        }
    }

    /// The submodule not checked out that holds owner `owner`: its directory, rendered from a
    /// kind whose id template gives that id, is or lies under the submodule.
    fn submodule_of_owner(&self, owner: &str) -> Option<&str> {
        if self.present.contains(owner) {
            return None;
        }
        self.kinds.iter().find_map(|(pattern, template)| {
            let dir = fill(pattern, &uncapture(template, owner)?)?;
            self.subs.iter().find(|s| is_under(&dir, s)).map(String::as_str)
        })
    }
}

/// Whether a directory `pattern` names can be `sub` or lie under it: `sub`'s segments match the
/// pattern's leading ones, a `*` matching any name.
fn may_hold(pattern: &str, sub: &str) -> bool {
    let pat: Vec<&str> = pattern.trim_matches('/').split('/').collect();
    let segs: Vec<&str> = sub.trim_matches('/').split('/').collect();
    segs.len() <= pat.len() && segs.iter().zip(&pat).all(|(s, p)| *p == "*" || p == s)
}

/// A gitlink's directory before `git submodule update --init`: absent, or present and empty.
fn not_checked_out(dir: &Path) -> bool {
    match std::fs::read_dir(dir) {
        Ok(mut entries) => entries.next().is_none(),
        Err(_) => true,
    }
}

#[cfg(test)]
mod tests {
    use super::may_hold;

    #[test]
    fn a_submodule_may_hold_owners_at_or_below_it() {
        assert!(may_hold("apps/*", "apps/shop"));
        assert!(may_hold("libs/family/tiers/*", "libs/family"));
        assert!(may_hold("apps/shop/tools/*", "apps/shop"));
        assert!(!may_hold("apps/*", "apps/shop/vendor"));
        assert!(!may_hold("apps/*", "vendor/lib"));
    }
}
