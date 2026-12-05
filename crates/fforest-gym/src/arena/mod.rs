//! Sealer-private arena boundary (`fforest-gym::arena`, layer E; §27.7, BD-080..BD-085).
//!
//! Only modules inside `crate::arena` can mint or open [`seal::SealedTruth`] values
//! using a [`seal::SealKey`]. The public `fforest-sealer` binary invokes arena entry
//! points without ever naming `mint` or `open`.

pub mod crypto;
pub mod layout;
pub mod probe;
pub mod protocol;
pub mod seal;
pub mod toy;
