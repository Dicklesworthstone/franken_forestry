//! Stable refusal codes shared by the pure core modules.
//!
//! The complete refusal envelope and registry dispatch remain BD-040.
//! These codes are not HTTP statuses and are never inferred from error text.

use std::fmt;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RefusalCode(pub u16);

impl fmt::Display for RefusalCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FFOREST-REF-{:03}", self.0)
    }
}
