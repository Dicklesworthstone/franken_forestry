//! Wood-property cards and FS-1 treatment response cards: §32.5 `material-tsv-v1` reader,
//! downstream twins, wood-moisture law analogues (Eq. 4-5, Eq. 4-9, Eq. 5-3), `FMT-ASK-1` reader,
//! M0 substrate leaves (`BD-449`, `BD-460`, `BD-451`, `BD-450`, `BD-821`), §14.4 growth-card DTOs
//! (`BD-150`, `BD-151`), and FS-1 response-card application, interaction rules, `FMT-ELICIT-1`,
//! human-only `ElicitationRecord`, and `BET-REG-1` validation (`BD-171`).
//!
//! Boundary module of `fforest-growth` (layer K0 once split to `fforest-cards` at M2;
//! §31.5, §31.6, ADR-GROW-06). Pure over caller-supplied bytes: performs zero filesystem,
//! environment, or network I/O (`xtask check-caps` clean).

pub mod asks;
pub mod contribute;
pub mod elicit;
pub mod growth;
pub mod law;
pub mod reader;
pub mod response;
pub mod twins;
pub mod verbs;

#[cfg(test)]
pub(crate) mod embedded_corpus;
#[cfg(test)]
mod tests;

pub use asks::{AskRow, ask_list, decode_asks_toml, encode_asks_canonical};
pub use contribute::{
    DraftInputs, FixtureOracleCheck, OUTBOX_REL_ROOT, PATCH_AUTHOR, PATCH_DATE,
    PreparedContribution, prepare_contribution, render_uncompiled_format_patch,
};
pub use elicit::{
    BET_REG_1_ENTRY_DOMAIN, BetReg1DecisionEntry, BetReg1Outcome, BetReg1SourceRow, BetReg1Status,
    BetReg1TreatmentRecord, CardLineage, ELICITATION_PROTOCOLS_PATH, ElicitationProtocol,
    ElicitationRecord, FMT_ELICIT_1_DOMAIN, FMT_ELICIT_1_RECORD_DOMAIN, FS1_RESPONSE_V1_DIGEST_HEX,
    FS1_TREATMENTS, M0_ELICIT_METHOD, M0_ELICIT_PROTOCOL_ID, UpgradedResponseCard,
    attempt_upgrade_or_quarantine, decode_protocols_toml, encode_protocols_canonical,
    evaluate_bet_reg_1, upgrade_card, validate_card_lineage,
};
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
pub use response::{
    ActiveCardApplication, CardChoice, CardSet, CohortOrigin, CohortSummary, CombinedResponse,
    GROWTH_CARD_DOMAIN, PlantingEntry, PriorApplication, ResolvedInteraction, ResponseCardEntry,
    ResponseCardEnvelope, ResponseInput, SpeciesGroupDef, StandFacts, UNIT_DIMENSIONLESS,
    WoodQualityEffect, applicable_card, apply_thinning_response, combine_responses,
    eval_band_point, eval_multiplier_path, eval_response_input, reineke_sdi,
    resolve_planting_doses, stand_age_from_cohorts,
};
pub use twins::{twin_card, twin_for_species, upstream_card, verify_published_capture_match};
pub use verbs::{card_explain, card_show, card_verify};
