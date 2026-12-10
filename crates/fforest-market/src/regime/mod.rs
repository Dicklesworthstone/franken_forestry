//! Silvicultural regimes (§15.4–§15.6, `BD-180`, partial `BD-181`).
//!
//! - [`types`]: §15.4 regime specifications, closed M0–M1 `ObservedQuantity` vocabulary, and
//!   receipt-gated cash-line admission (`INV-REG-1`, `INV-REG-2`, `INV-REG-3`).
//! - [`legality`]: fixed-precedence legality checker (`FFOREST-REF-140/141/142/144/146`) and
//!   digest-verified synthetic Sim rule-edition table (`editions_sim.json`).
//! - [`fmt_regime`]: `FMT-REGIME-1` P-8 canonical JSON codec and domain-separated digests.
//! - [`physical`]: supplied physical regime compilation (partial `BD-181`).
//!
//! Response-card admission (`BD-182`), full `RegimeColumn` product-envelope compilation (`BD-181`),
//! executable slates (`BD-183`), and registered CLI verbs (`BD-186`) remain separate open work.

pub mod fmt_regime;
pub mod legality;
pub mod physical;
pub mod types;

pub use fmt_regime::{
    FMT_REGIME_1_CHECKS_DOMAIN, FMT_REGIME_1_COLUMN_DOMAIN, FMT_REGIME_1_DOMAIN,
    FMT_REGIME_1_EDITIONS_SIM_DOMAIN, FMT_REGIME_1_RECEIPT_DOMAIN, FmtRegimeBundle,
    column_record_digest, decode_action, decode_bundle, decode_column_digest, decode_receipt,
    decode_spec, decode_trigger, encode_action, encode_bundle, encode_column_digest,
    encode_receipt, encode_spec, encode_trigger, receipt_digest, spec_digest,
};
pub use legality::{
    CheckKind, SIM_EDITION_DEFAULT, SIM_EDITION_MANDATORY_SALVAGE, SIM_EDITION_STRICT_REGEN,
    SIM_EDITIONS_BYTES, SIM_EDITIONS_DIGEST_HEX, SimEditionTable, SyntheticEdition, check,
};
pub use types::{
    Action, AdmittedRegimeCashLine, AgeWindow, Cmp, HerbicideKind, LegalityReceipt, ObsSource,
    ObservedQuantity, QTY_BA_FT2_AC, QTY_QMD_IN, QTY_SDI_REINEKE, QTY_TPA, REGIME_ID_DOMAIN,
    RegenMethod, RegimeColumnDigest, RegimeCurrency, RegimeEvent, RegimeRuleId, RegimeSpec,
    RetentionKind, Sign, SitePrepKind, SuccessorTrigger, ThinKind, ThinTarget, Trigger,
    UNIT_INCHES, UNIT_SQFT_PER_ACRE, UNIT_TREES_PER_ACRE, WastePolicy, observed_quantities,
    observed_quantity, validate_observed_trigger, validate_trigger,
};
