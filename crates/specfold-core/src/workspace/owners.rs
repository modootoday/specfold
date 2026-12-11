//! Owners of documents.

mod discover;
pub mod patterns;
mod reader;
mod types;
mod unchecked;

pub use patterns::{PathMatch, escape_glob, literal_prefix, matcher};
pub use types::{Owner, Owners};
pub use unchecked::{Unchecked, UncheckedOwners};
