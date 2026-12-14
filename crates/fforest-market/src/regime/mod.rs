//! Silvicultural regimes (§15.3–§15.8, §16.4, `BD-180`, `BD-181`, `BD-182`, `BD-183`, `BD-184`,
//! `BD-185`, `BD-186`).
//!
//! - [`types`]: §15.4 regime specifications, closed M0–M1 `ObservedQuantity` vocabulary, and
//!   receipt-gated cash-line admission (`INV-REG-1`, `INV-REG-2`, `INV-REG-3`).
//! - [`legality`]: fixed-precedence legality checker (`FFOREST-REF-140/141/142/144/146`) and
//!   digest-verified synthetic Sim rule-edition table (`editions_sim.json`).
//! - [`admission`]: response-card class-key/box admission (`BD-181`, `FFOREST-REF-143`) and
//!   `KILL-REG-LEGAL` frozen reviewed-library fallback (`BD-182`, `B3D-WP-05b-13`).
//! - [`slate`]: §16.4 K3 `ExecutableBaseline`, `AnalyticalComparator`, and `StandRegimeSlate`
//!   (`BD-181`, `B3D-WP-05b-12`, `ADR-REG-05`, `INV-REG-3`).
//! - [`compile`]: §15.3/§15.4 `ADR-REG-01` `RegimeColumn` compilation through the growth kernel
//!   (`BD-181`, `FFOREST-REF-145` `UndebitedYield`, `INV-REG-4/5/6/8`).
//! - [`compare`]: §15.4 `RegimeComparison`, `ContrastVerdict`, `FlipQuantity`, `FlipThreshold`,
//!   `CarryChoice` (`FFOREST-REF-147`), and `CompiledRegimeArm` (`BD-184`, `INV-REG-7`,
//!   `ADR-REG-03`, `ADR-REG-06`).
//! - [`search`]: §15.3/§15.4 `ADR-REG-07` legal-first paired regime search (`RegimeGrammar`,
//!   `RegimeSearchReport`, nested `16/32/64` race, disjoint `64`-draw holdout, Holm at `0.05`,
//!   `FFOREST-REF-139` `GrammarTooLarge`; `BD-183`/`BD-186`).
//! - [`gate_legal`]: `GATE-REG-LEGAL-01` 60 hand-authored legality dispositions and independent
//!   fixture loader (`BD-182`).
//! - [`fmt_regime`]: `FMT-REGIME-1` P-8 canonical JSON codec and domain-separated digests.
//! - [`physical`]: supplied physical regime compilation (`BD-181`).
//!
//! Registered CLI verbs (`BD-186`), `BD-735` `KA-ADV-INTERIOR` cross-check, E2E verb scripts, and
//! registered-host `FMT-GATEREC-1` exports remain separate open work.

pub mod admission;
pub mod compare;
pub mod compile;
pub mod fmt_regime;
pub mod gate_legal;
pub mod legality;
pub mod physical;
pub mod rows;
pub mod search;
pub mod slate;
pub mod types;

pub use admission::{
    AdmittedRegimeCompilation, FamilyKillSwitch, KILL_REG_LEGAL_DOMAIN, KILL_REG_LEGAL_ID,
    KillRegLegalGuard, LegalityFamily, ReviewedLibraryEntry, ReviewedLibraryManifest,
    StandTreatmentContext, action_treatment_kind, admit_regime_cards, compile_admit_regime,
    compile_admit_with_kill_switch,
};
pub use compare::{
    AgeGrossFlip, AgeGrossInput, CarryChoice, CompiledRegimeArm, CompiledRegimeArmConfig,
    ContrastVerdict, CopiedK1Flip, FLIP_THRESHOLD_BASIS_DOMAIN, FlipQuantity, FlipThreshold,
    REGIME_COMPARISON_DOMAIN, RegimeComparison, bind_flip_margins, build_regime_comparison,
    check_full_domain_sign_enclosure, compare_regimes_via_growth, flip_age_gross, flip_mortality_k,
    flip_response_band, inherit_verdict, require_carry_choice, round_wide_frac_cents_half_even,
};
pub use search::{
    AdvantageMean, FULL_GRAMMAR_SPEC_DRAWS, GATE_REG_SEARCH_01_SEED_DOMAIN, GrammarStepOptions,
    HOLDOUT_DRAWS, HOLM_ALPHA, MAX_FINALISTS, MAX_GRAMMAR_SPECS, RACE_STAGE_1_DRAWS,
    RACE_STAGE_2_DRAWS, RACE_STAGE_3_DRAWS, REGIME_GRAMMAR_DOMAIN, REGIME_SEARCH_HOLDOUT_DOMAIN,
    REGIME_SEARCH_REPORT_DOMAIN, REGIME_SEARCH_SET_DOMAIN, RegimeGrammar, RegimeSearchConfig,
    RegimeSearchOutcome, RegimeSearchReport, SearchAdvantageEvaluator, TStatistic, UnitUniform,
    compare_race_order, derive_dgp_stream_key, derive_holdout_seed_root,
    derive_search_realization_set, det_standard_normal_quantile, draw_standard_normal,
    expand_grammar, expanded_grammar_count, run_regime_search, student_t_two_sided_p,
};
pub use compile::{
    AnnualGrowthRates, CashEvent, CashItem, CompileContext, CompileReport, OBS_NOISE_DOMAIN,
    ObservationNoiseKey, OpeningEvent, PRODUCT_ENVELOPE_DOMAIN, REGIME_COLUMN_BODY_DOMAIN,
    REGIME_OBLIGATION_DOMAIN, RecordedObservationRead, RegimeColumn, SimulatedObservation,
    StandBeliefRef, StandCompileInput, TerminalStateDigest, UNIT_CUFT_PER_ACRE, ValidityReport,
    YieldClaimOverride, compile_regime_columns, shared_observation_unit_noise,
};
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
