//! Wood-property cards: §32.5 `material-tsv-v1` reader, downstream twins, wood-moisture
//! law analogues (Eq. 4-5, Eq. 4-9, Eq. 5-3), FMT-ASK-1 reader, and M0 substrate leaves
//! (BD-449, BD-460, BD-451, BD-450, BD-821).
//!
//! Boundary module of `fforest-growth` (layer K0 once split to `fforest-cards` at M2;
//! §31.5, §31.6, ADR-GROW-06). Pure over caller-supplied bytes: performs zero filesystem,
//! environment, or network I/O (`xtask check-caps` clean).

pub mod asks;
pub mod growth;
pub mod law;
pub mod reader;
pub mod twins;
pub mod verbs;

#[cfg(test)]
pub(crate) mod embedded_corpus;

pub use asks::{AskRow, ask_list, decode_asks_toml, encode_asks_canonical};
pub use growth::{
    BoxEdge, ClimateClassSet, EffectiveDensity, GrowthValidity, InteractionRule, RegimeClassSet,
    ReleaseSupport, ResponseCard, ResponseForm, ResponseTarget, StandLevelResponse, StandMetrics,
    StandResponseMetric, TreatmentKind,
};
pub use law::{
    DryMoisturePct, LawCompleteness, PropertyValue, RelativeHumidity, TempCelsius, WoodEquation,
    emc_eq4_5, law_completeness, moisture_adjusted_property, property_eq5_3, shrinkage_eq4_9,
};
pub use reader::{
    ACTIVE_FF_SIM_REV, CardBasis, CardClaim, CardColour, CardConvention, CardCorpus,
    CardRefusalDetail, CardSource, CardUncertainty, CardValue, MaterialQty, ObservationRow, Pack,
    PackSource, SpeciesId, basis_of, basis_string, corpus_p8_digest, parse_basis, parse_pack,
    parse_ref_539_detail, read_pinned, verify_pin_bytes,
};
pub use twins::{twin_card, twin_for_species, upstream_card, verify_published_capture_match};
pub use verbs::{card_explain, card_show, card_verify};
