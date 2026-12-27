#![forbid(unsafe_code)]
//! Full-graph stub (BD-024): `fforest-ingest` (V).

use fforest_authz::Authz;
use fforest_belief::Belief;
use fforest_cards::Cards;
use fforest_claim::Claim;
use fforest_core::Core;
use fforest_geo::Geo;
use fforest_growth::Growth;
use fforest_growth::cards::GrowthCards;
use fforest_growth::inventory::GrowthInventory;
use fforest_growth::state::GrowthState;
use fforest_hazard::Hazard;
use fforest_landbase::Landbase;
use fforest_obligations::Obligations;

pub struct Ingest;
