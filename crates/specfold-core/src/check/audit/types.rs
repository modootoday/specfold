//! Audit items: things that pass every check yet need attention.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// Governed code changed long after the document was last updated.
    Stale,
    /// Active, governs nothing, cited by nothing.
    Orphan,
    /// An owner with code but no active source of truth.
    Gap,
    /// An active plan with no recent update, or an old draft.
    Stalled,
    /// A plan whose tasks and status disagree: all done but active, or archived with open tasks.
    Finished,
    /// Markers of unfinished work inside a document.
    OpenItem,
    /// An anchor of a coverage type that no other document cites.
    Coverage,
    /// An exception (rel.exception_of) past its review_by date.
    Exception,
    /// Leftover compatibility: alias citations, skipped rules.
    Debt,
    /// An agent asset copy that differs from its `.agents/` source, or CLAUDE.md not including AGENTS.md.
    Drift,
    /// Reported by an audit plugin.
    Plugin,
}

impl Kind {
    /// Comma-separated list of all valid audit kind names for error messages.
    pub const ALL_NAMES: &'static str =
        "stale, orphan, gap, stalled, finished, open-item, coverage, exception, debt, drift, plugin";

    /// Parses a kebab-case audit kind name.
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "stale" => Self::Stale,
            "orphan" => Self::Orphan,
            "gap" => Self::Gap,
            "stalled" => Self::Stalled,
            "finished" => Self::Finished,
            "open-item" => Self::OpenItem,
            "coverage" => Self::Coverage,
            "exception" => Self::Exception,
            "debt" => Self::Debt,
            "drift" => Self::Drift,
            "plugin" => Self::Plugin,
            _ => return None,
        })
    }

    /// Kebab-case name of this audit kind.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Stale => "stale",
            Self::Orphan => "orphan",
            Self::Gap => "gap",
            Self::Stalled => "stalled",
            Self::Finished => "finished",
            Self::OpenItem => "open-item",
            Self::Coverage => "coverage",
            Self::Exception => "exception",
            Self::Debt => "debt",
            Self::Drift => "drift",
            Self::Plugin => "plugin",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Item {
    pub kind: Kind,
    /// The document or owner the item is about.
    pub subject: String,
    pub path: String,
    pub line: usize,
    pub detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Diagnosis {
    pub items: Vec<Item>,
    pub docs: usize,
    pub owners: usize,
}

/// Which documents and kinds a diagnosis covers.
#[derive(Debug, Clone, Default)]
pub struct Filter {
    /// Only documents of these owners; empty means all.
    pub owners: Vec<String>,
    /// Only these kinds; empty means all.
    pub kinds: Vec<Kind>,
}
