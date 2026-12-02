#![forbid(unsafe_code)]
//! Full-graph stub (BD-024): `fforest-growth` (K1).

pub mod cards;
pub mod inventory;
pub mod state;

use fforest_authz::Authz;
use fforest_cards::Cards;
use fforest_claim::Claim;
use fforest_core::Core;
use crate::cards::GrowthCards;
use fforest_landbase::Landbase;

pub struct Growth;
