#![forbid(unsafe_code)]
//! xtask helpers: std only, and no forestry crate (layer T, §36.1).

/// A unit-variant enum stored by its variant spelling (FMT-GATE-1, FMT-GATEREC-1, FMT-ALLOW-1): `ALL`, `name`,
/// `parse` and `Display`.
macro_rules! spelled_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name { $($variant),+ }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            /// The variant spelling the registries store.
            pub fn name(self) -> &'static str {
                match self { $($name::$variant => stringify!($variant)),+ }
            }

            pub fn parse(s: &str) -> Option<$name> {
                Self::ALL.iter().copied().find(|v| v.name() == s)
            }
        }

        impl ::std::fmt::Display for $name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                f.write_str(self.name())
            }
        }
    };
}

// L-08 lift: its bytes must stay the origin's (xtask check-lifts, BD-017), so rustfmt leaves it alone.
#[rustfmt::skip]
pub mod blake3;
pub mod allowlist;
pub mod api_listing;
pub mod artifacts;
#[cfg(test)]
mod blake3_b3sum;
pub mod capabilities;
pub mod caps;
pub mod cards;
pub mod check_agent_templates;
pub mod check_dry_run;
pub mod check_parity;
pub mod ci;
pub mod claims;
pub mod close_reasons;
pub mod contracts;
pub mod crossings;
pub mod deny;
pub mod det;
pub mod drift;
pub mod features;
pub mod formats;
pub mod gate_agent;
pub mod gates;
pub mod r#gen;
pub mod inflate;
pub mod layers;
pub mod licences;
pub mod lifts;
pub mod mcp_clusters;
pub mod names;
pub mod p8;
pub mod partners;
pub mod pins;
pub mod planted;
pub mod programs;
pub mod refusals;
pub mod registries;
pub mod runtime_ids;
pub mod schedule;
pub mod seal;
pub mod sha1;
pub mod sha256;
pub mod stack;
#[cfg(test)]
mod testkit;
pub mod toml;
pub mod verbs;

// Shared registry grammar uses the same canonical numeric formatter in both closures.
pub(crate) use p8 as canonical_json;
