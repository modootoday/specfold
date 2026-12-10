//! L rules: every reference resolves to one document, written as an id; plain Markdown links
//! lead somewhere (L8, L9), citations from outside the corpus resolve (L6), and pinned remote
//! documents are watched (L7); in a mounted repository, governed paths start with the mount (L10).
//! What those rules cannot check is reported: a cited remote not on disk (L11), and a mounting
//! workspace not on disk while targets are left to it (L12).

mod added;
mod anchors;
mod cites;
mod cites_scan;
mod governs;
mod md_links;
mod mount_present;
mod mounted;
mod path_cites;
mod pins;
mod relations;
mod remotes_present;
mod resolve;
mod targets;

pub use anchors::AnchorsUnique;
pub use cites::CitesOutside;
pub(crate) use cites::{CitesScan, scan_cites};
pub use governs::GovernsExists;
pub use md_links::{ImageAlt, LocalLinks};
pub use mount_present::MountPresent;
pub use mounted::GovernsMounted;
pub use path_cites::NoPathCites;
pub use pins::PinsHold;
pub use relations::RelationsResolve;
pub use remotes_present::RemotesPresent;
pub use resolve::LinksResolve;
