//! Everything a rule needs: the corpus, its graph, the scope of the run and the options.

use super::rules::CitesScan;
use super::scope::Scope;
use crate::corpus::Corpus;
use crate::corpus::graph::Graph;
use crate::workspace::owners::{Unchecked, UncheckedOwners};
use crate::workspace::vcs;
use std::sync::OnceLock;

#[derive(Debug, Clone, Default)]
pub struct Options {
    /// Run sot `verify` and `generated_by` commands.
    pub run_commands: bool,
    /// Report broken citations in external roots (Claude memory, notes …).
    pub external: bool,
    /// Ask stores whether attachments exist (network, slow).
    pub online: bool,
    /// Run guards over the whole tree in a full run; staged and ranged runs always run them.
    pub guards: bool,
    /// The spec commands this version has, for checking commands named in agent assets; empty
    /// skips that check.
    pub commands: Vec<String>,
}

pub struct Ctx<'a> {
    pub corpus: &'a Corpus,
    pub graph: &'a Graph,
    pub scope: &'a Scope,
    pub opts: &'a Options,
    /// The [cites] scan, made once by the runner before the rules run, when L6 or L11 will read it.
    pub(crate) cites: Option<CitesScan>,
    /// Owners in submodules not checked out, read on the first target missing here. Its init
    /// runs no rayon work, so a rule waiting on it cannot deadlock the pool.
    pub(crate) unchecked: OnceLock<UncheckedOwners>,
}

impl Ctx<'_> {
    /// Why `target`, which names nothing here, cannot be judged because a submodule holding
    /// owners is not checked out: L1, L3 and L6 skip such a target and L13 reports it.
    pub fn unchecked_target(&self, target: &str) -> Option<Unchecked<'_>> {
        self.unchecked_owners().why(target)
    }

    /// The run's owners in submodules not checked out, read once.
    pub fn unchecked_owners(&self) -> &UncheckedOwners {
        self.unchecked.get_or_init(|| UncheckedOwners::load(&self.corpus.cfg, &self.corpus.owners))
    }

    /// The content of a path at the base of the run (HEAD for staged runs).
    pub fn previous(&self, path: &str) -> Option<String> {
        let base = self.scope.base.as_deref()?;
        vcs::show(&self.corpus.cfg.spec_home, base, path)
    }

    /// The content being checked: the index for staged runs (inside a submodule, the commit the
    /// index pins, else its checkout), the working tree otherwise.
    pub fn current(&self, path: &str) -> Option<String> {
        let staged = matches!(self.scope.range, super::scope::Range::Staged);
        if staged {
            let text = vcs::show_staged(&self.corpus.cfg.spec_home, path);
            if text.is_some() || !self.scope.in_submodules.contains(path) {
                return text;
            }
        }
        crate::corpus::overlay::read(&self.corpus.cfg.spec_home.join(path)).ok()
    }
}

/// The 1-based line of a top-level frontmatter key in a file, or 1.
pub fn key_line(ctx: &Ctx, path: &str, key: &str) -> usize {
    let Some(text) = ctx.current(path) else { return 1 };
    let prefix = format!("{key}:");
    text.lines().position(|l| l.starts_with(&prefix)).map(|i| i + 1).unwrap_or(1)
}
