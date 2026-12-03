//! Full-graph stub (BD-024): `fforest-market::value` (K4).

use fforest_authz::Authz;
use fforest_belief::Belief;
use fforest_carbon::Carbon;
use fforest_cards::Cards;
use fforest_claim::Claim;
use fforest_core::Core;
use fforest_field::Field;
use fforest_growth::Growth;
use fforest_growth::cards::GrowthCards;
use fforest_growth::inventory::GrowthInventory;
use fforest_growth::state::GrowthState;
use fforest_hazard::Hazard;
use fforest_landbase::Landbase;
use crate::Market;
use crate::contracts::MarketContracts;
use crate::market::MarketMarket;
use crate::market::basket::MarketMarketBasket;
use crate::regime::MarketRegime;
use crate::regime::rows::MarketRegimeRows;
use crate::regime::slate::MarketRegimeSlate;
use crate::woodflow::MarketWoodflow;
use fforest_obligations::Obligations;

pub struct MarketValue;
