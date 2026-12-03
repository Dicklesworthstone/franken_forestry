#![forbid(unsafe_code)]
//! Full-graph stub (BD-024): `fforest-woodflow` (K2).

use fforest_authz::Authz;
use fforest_belief::Belief;
use fforest_cards::Cards;
use fforest_claim::Claim;
use fforest_core::Core;
use fforest_growth::Growth;
use fforest_growth::cards::GrowthCards;
use fforest_growth::inventory::GrowthInventory;
use fforest_growth::state::GrowthState;
use fforest_hazard::Hazard;
use fforest_landbase::Landbase;
use fforest_market::contracts::MarketContracts;
use fforest_market::market::MarketMarket;
use fforest_market::market::basket::MarketMarketBasket;
use fforest_obligations::Obligations;

pub struct Woodflow;
