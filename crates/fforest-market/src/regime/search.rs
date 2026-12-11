//! §15.3/§15.4 `ADR-REG-07` legal-first paired regime search (`BD-186` search engine,
//! `BD-183` `GATE-REG-SEARCH-01`, `ADR-REG-06`, `B3D-WP-05a-49`, `B3D-WP-05b-15`,
//! `B3D-WP-05b-24`).
//!
//! Pure K2 module:
//! - canonically expands [`RegimeGrammar`] up to [`MAX_GRAMMAR_SPECS`] (`4,096`), refusing
//!   `FFOREST-REF-139` (`GrammarTooLarge`, exit 2) on `4,097+` expanded specs;
//! - pre-filters illegal and uncarded specs via [`super::legality::check`] and
//!   [`super::admission::admit_regime_cards`], counting every dropped spec by refusal code
//!   (`FFOREST-REF-143` once per uncarded spec) and retaining the legal incumbent;
//! - runs the nested `16 / 32 / 64` shared-draw race (`INV-GROW-3`) keeping `ceil(N / 4)` then
//!   `ceil(N / 2)` (ties broken by canonical `RegimeId` bytes), reusing prefix draws so a full
//!   `4,096`-spec legal grammar evaluates exactly `98,816` spec-draws;
//! - freezes the winner and up to `8` finalists strictly before evaluating `64` disjoint holdout
//!   draws seeded via BLAKE3 over canonical `(seed_root, "holdout")`;
//! - runs Holm-Bonferroni at `0.05` over all `k * (k - 1) / 2` two-sided paired Student-`t`
//!   comparisons among the finalists using `fforest_core::lift::det` (`BitwisePortable`, zero
//!   platform `libm`) and offers the winner, every finalist not significantly below it, and the
//!   incumbent;
//! - holds zero discount factor or LEV algebra (`ADR-REG-06`, `FFOREST-REF-524`): callers supply
//!   paired advantages through [`SearchAdvantageEvaluator`] (for example priced by §20
//!   `fforest-market::value`).

use super::admission::{StandTreatmentContext, admit_regime_cards};
use super::compare::RegimeComparison;
use super::legality::{self, SimEditionTable};
use super::types::{Action, RegimeSpec, Trigger, read_field};
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::ids::{
    Digest32, RealizationIdx, RealizationSetId, RealizationSpaceId, RegimeId, WorldKind,
};
use fforest_core::lift::det;
use fforest_core::money::Money;
use fforest_core::rand::{self, DrawIdentity, DrawLink, PhiloxKey};
use fforest_core::refusal::{REF_139, REF_218, Refusal};
use fforest_growth::cards::CardSet;
use std::cmp::Ordering;
use std::collections::BTreeMap;

/// Maximum number of expanded specifications permitted in one [`RegimeGrammar`] (`ADR-REG-07`).
/// Expanding `4,097+` specifications refuses `FFOREST-REF-139` (`GrammarTooLarge`, exit 2).
pub const MAX_GRAMMAR_SPECS: usize = 4_096;

/// Stage-1 shared-draw count in the nested `16 / 32 / 64` race (`ADR-REG-07`).
pub const RACE_STAGE_1_DRAWS: usize = 16;
/// Stage-2 cumulative shared-draw count (`16` additional draws reusing `0..16`).
pub const RACE_STAGE_2_DRAWS: usize = 32;
/// Stage-3 cumulative shared-draw count (`32` additional draws reusing `0..32`).
pub const RACE_STAGE_3_DRAWS: usize = 64;
/// Maximum number of finalists frozen after Stage 3 before holdout (`ADR-REG-07`).
pub const MAX_FINALISTS: usize = 8;
/// Disjoint holdout draw count (`ADR-REG-07`).
pub const HOLDOUT_DRAWS: usize = 64;
/// Familywise significance level for two-sided paired-`t` Holm screening (`ADR-REG-07`).
pub const HOLM_ALPHA: f64 = 0.05;
/// Exact spec-draw budget of a full `4,096`-spec legal grammar with cached incumbent
/// (`4096*16 + 1024*16 + 512*32 + 8*64 = 98,816`).
pub const FULL_GRAMMAR_SPEC_DRAWS: u64 = 98_816;

/// BLAKE3 `derive_key` domain for canonical [`RegimeGrammar`] digests.
pub const REGIME_GRAMMAR_DOMAIN: &str = "FMT-REGIME-1/grammar";
/// BLAKE3 `derive_key` domain for canonical [`RegimeSearchReport`] digests.
pub const REGIME_SEARCH_REPORT_DOMAIN: &str = "FMT-REGIME-1/search-report";
/// BLAKE3 `derive_key` domain for disjoint holdout seed derivation `(seed_root, "holdout")`.
pub const REGIME_SEARCH_HOLDOUT_DOMAIN: &str = "FMT-REGIME-1/search-holdout";
/// BLAKE3 `derive_key` domain for race/holdout `RealizationSetId` derivation.
pub const REGIME_SEARCH_SET_DOMAIN: &str = "FMT-REGIME-1/search-set";
/// Canonical `B3D-WP-05a-49` `SeedRoot` domain for `GATE-REG-SEARCH-01` seed `20261128`.
pub const GATE_REG_SEARCH_01_SEED_DOMAIN: &str = "GATE-REG-SEARCH-01/20261128";

/// Typed non-negative Student-`t` statistic (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TStatistic(pub f64);

/// Typed open-interval uniform sample `u in (0, 1)` (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitUniform(pub f64);

/// Typed paired advantage mean (`candidate - incumbent`, `INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdvantageMean(pub f64);

fn ref_139(locator: &str) -> Refusal {
    Refusal::at(REF_139, locator).expect("registered REF_139")
}

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

/// One grammar step slot `(step_idx, choices)` overriding `base.steps[step_idx]` (`ADR-REG-07`).
pub type GrammarStepOptions = (u8, Vec<Option<(Trigger, Action)>>);

/// §15.4 regime grammar expanded canonically by [`expand_grammar`] (`ADR-REG-07`, `BD-183`,
/// `BD-186`).
///
/// Each entry `(step_idx, choices)` overrides `base.steps[step_idx]` with one option from
/// `choices`, where `None` drops that step and `Some((trigger, action))` replaces it. Every
/// `Action::Plant { species, tpa, stock }` carries its FIA `SpeciesCode` (`B3D-WP-05b-24`).
#[derive(Clone, Debug, PartialEq)]
pub struct RegimeGrammar {
    pub base: RegimeSpec,
    pub incumbent: RegimeId,
    pub options: Vec<GrammarStepOptions>,
}

impl RegimeGrammar {
    /// Encode to canonical P-8 JSON bytes.
    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        canonical::encode(&self.to_value()).map_err(|_| ref_218("regime.search.grammar_encode"))
    }

    /// Decode and verify canonical P-8 JSON bytes.
    pub fn from_p8_bytes(bytes: &[u8]) -> Result<Self, Refusal> {
        let val = canonical::decode(bytes).map_err(|_| ref_218("regime.search.grammar_decode"))?;
        let grammar = Self::from_value(&val).map_err(|_| ref_218("regime.search.grammar_schema"))?;
        if grammar.to_p8_bytes()?.as_slice() != bytes {
            return Err(ref_218("regime.search.grammar_noncanonical"));
        }
        Ok(grammar)
    }

    /// Domain-separated BLAKE3 digest of this grammar.
    pub fn digest(&self) -> Result<Digest32, Refusal> {
        Ok(Digest32::derive(REGIME_GRAMMAR_DOMAIN, &self.to_p8_bytes()?))
    }
}

impl Canonical for RegimeGrammar {
    fn to_value(&self) -> Value {
        let mut sorted_opts = self.options.clone();
        sorted_opts.sort_by_key(|(idx, _)| *idx);
        let opts_val = Value::Array(
            sorted_opts
                .iter()
                .map(|(idx, choices)| {
                    let choices_val = Value::Array(
                        choices
                            .iter()
                            .map(|opt| match opt {
                                None => Value::Null,
                                Some((tr, ac)) => obj([
                                    ("action", ac.to_value()),
                                    ("trigger", tr.to_value()),
                                ]),
                            })
                            .collect(),
                    );
                    obj([("choices", choices_val), ("step_idx", idx.to_value())])
                })
                .collect(),
        );
        obj([
            ("base", self.base.to_value()),
            ("incumbent", self.incumbent.to_value()),
            ("options", opts_val),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["base", "incumbent", "options"])?;
        let base: RegimeSpec = read_field(value, "base")?;
        let incumbent: RegimeId = read_field(value, "incumbent")?;
        let arr = value
            .get("options")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "RegimeGrammar.options must be array"))?;
        let mut options = Vec::with_capacity(arr.len());
        for entry in arr {
            require_fields(entry, &["choices", "step_idx"])?;
            let step_idx: u8 = read_field(entry, "step_idx")?;
            let choices_arr = entry
                .get("choices")
                .and_then(Value::as_array)
                .ok_or_else(|| CanonicalError::new(0, "option choices must be array"))?;
            let mut choices = Vec::with_capacity(choices_arr.len());
            for item in choices_arr {
                if matches!(item, Value::Null) {
                    choices.push(None);
                } else {
                    require_fields(item, &["action", "trigger"])?;
                    let trigger: Trigger = read_field(item, "trigger")?;
                    let action: Action = read_field(item, "action")?;
                    choices.push(Some((trigger, action)));
                }
            }
            options.push((step_idx, choices));
        }
        Ok(Self {
            base,
            incumbent,
            options,
        })
    }
}

/// §15.4 output report of `ADR-REG-07` legal-first paired regime search (`BD-183`, `BD-186`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegimeSearchReport {
    pub legal: u32,
    pub illegal: Vec<(u16, u32)>,
    pub race: RealizationSetId,
    pub holdout: RealizationSetId,
    pub incumbent: RegimeId,
    pub winner: Option<RegimeComparison>,
    pub near_ties: Vec<RegimeId>,
    pub selection_gap: Option<Money>,
}

impl RegimeSearchReport {
    /// Encode to canonical P-8 JSON bytes.
    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        canonical::encode(&self.to_value()).map_err(|_| ref_218("regime.search.report_encode"))
    }

    /// Decode and verify canonical P-8 JSON bytes.
    pub fn from_p8_bytes(bytes: &[u8]) -> Result<Self, Refusal> {
        let val = canonical::decode(bytes).map_err(|_| ref_218("regime.search.report_decode"))?;
        let report = Self::from_value(&val).map_err(|_| ref_218("regime.search.report_schema"))?;
        if report.to_p8_bytes()?.as_slice() != bytes {
            return Err(ref_218("regime.search.report_noncanonical"));
        }
        Ok(report)
    }

    /// Domain-separated BLAKE3 digest of this search report.
    pub fn digest(&self) -> Result<Digest32, Refusal> {
        Ok(Digest32::derive(
            REGIME_SEARCH_REPORT_DOMAIN,
            &self.to_p8_bytes()?,
        ))
    }
}

impl Canonical for RegimeSearchReport {
    fn to_value(&self) -> Value {
        let illegal_val = Value::Array(
            self.illegal
                .iter()
                .map(|(code, count)| obj([("code", code.to_value()), ("count", count.to_value())]))
                .collect(),
        );
        obj([
            ("holdout", self.holdout.to_value()),
            ("illegal", illegal_val),
            ("incumbent", self.incumbent.to_value()),
            ("legal", self.legal.to_value()),
            ("near_ties", self.near_ties.to_value()),
            ("race", self.race.to_value()),
            ("selection_gap", self.selection_gap.to_value()),
            ("winner", self.winner.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "holdout",
                "illegal",
                "incumbent",
                "legal",
                "near_ties",
                "race",
                "selection_gap",
                "winner",
            ],
        )?;
        let illegal_arr = value
            .get("illegal")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "RegimeSearchReport.illegal must be array"))?;
        let mut illegal = Vec::with_capacity(illegal_arr.len());
        for entry in illegal_arr {
            require_fields(entry, &["code", "count"])?;
            illegal.push((read_field(entry, "code")?, read_field(entry, "count")?));
        }
        Ok(Self {
            legal: read_field(value, "legal")?,
            illegal,
            race: read_field(value, "race")?,
            holdout: read_field(value, "holdout")?,
            incumbent: read_field(value, "incumbent")?,
            winner: read_field(value, "winner")?,
            near_ties: read_field(value, "near_ties")?,
            selection_gap: read_field(value, "selection_gap")?,
        })
    }
}

/// Complete diagnostic outcome returned alongside [`RegimeSearchReport`] so gates such as
/// `GATE-REG-SEARCH-01` can inspect race bias, holdout means, exact spec-draw count, and Holm
/// pair counts without altering §15.4's [`RegimeSearchReport`] wire schema.
#[derive(Clone, Debug, PartialEq)]
pub struct RegimeSearchOutcome {
    pub grammar_digest: Digest32,
    pub expanded_specs: u32,
    pub spec_draws_evaluated: u64,
    pub frozen_winner_id: Option<RegimeId>,
    pub finalist_ids: Vec<RegimeId>,
    pub race_winner_mean: Option<f64>,
    pub holdout_winner_mean: Option<f64>,
    pub finalist_holdout_means: Vec<(RegimeId, f64)>,
    pub holm_pairs_tested: usize,
    pub all_finalists_retained: bool,
    pub report: RegimeSearchReport,
}

/// Caller-supplied paired advantage evaluator (`candidate - incumbent`) over shared draws
/// (`INV-GROW-3`, `ADR-REG-06`, `ADR-REG-07`).
///
/// `eval_holdout_draw` is NEVER invoked until the nested `16 / 32 / 64` race has frozen the
/// winner and up to `8` finalists.
pub trait SearchAdvantageEvaluator {
    fn eval_race_draw(&mut self, spec: &RegimeSpec, draw_idx: usize) -> Result<f64, Refusal>;
    fn eval_holdout_draw(&mut self, spec: &RegimeSpec, draw_idx: usize) -> Result<f64, Refusal>;
}

/// Count the Cartesian expansion size of `grammar` without allocating specifications, refusing
/// `FFOREST-REF-139` (`GrammarTooLarge`, exit 2) whenever the product exceeds
/// [`MAX_GRAMMAR_SPECS`] (`4,096`).
pub fn expanded_grammar_count(grammar: &RegimeGrammar) -> Result<usize, Refusal> {
    if grammar.base.recomputed_id()? != grammar.base.id {
        return Err(ref_218("regime.search.base_id_mismatch"));
    }
    let mut seen_steps = BTreeMap::new();
    let mut total: usize = 1;
    for (step_idx, choices) in &grammar.options {
        if usize::from(*step_idx) >= grammar.base.steps.len() {
            return Err(ref_218("regime.search.option_step_out_of_range"));
        }
        if choices.is_empty() {
            return Err(ref_218("regime.search.empty_option_choices"));
        }
        if seen_steps.insert(*step_idx, choices.len()).is_some() {
            return Err(ref_218("regime.search.duplicate_option_step"));
        }
        total = total
            .checked_mul(choices.len())
            .ok_or_else(|| ref_139("regime.search.grammar_overflow"))?;
        if total > MAX_GRAMMAR_SPECS {
            return Err(ref_139("regime.search.grammar_too_large"));
        }
    }
    Ok(total)
}

/// Expand `grammar` canonically in ascending `(step_idx, choice_idx)` order (`ADR-REG-07`).
///
/// Refuses `FFOREST-REF-139` (`GrammarTooLarge`, exit 2) whenever the expanded spec count exceeds
/// `4,096`.
pub fn expand_grammar(grammar: &RegimeGrammar) -> Result<Vec<RegimeSpec>, Refusal> {
    let total = expanded_grammar_count(grammar)?;
    let mut sorted_opts = grammar.options.clone();
    sorted_opts.sort_by_key(|(idx, _)| *idx);

    let mut specs = Vec::with_capacity(total);
    let n_opts = sorted_opts.len();
    let mut choice_indices = vec![0usize; n_opts];
    let mut override_map: BTreeMap<usize, Option<&(Trigger, Action)>> = BTreeMap::new();

    for _ in 0..total {
        override_map.clear();
        for (slot, (step_idx, choices)) in sorted_opts.iter().enumerate() {
            override_map.insert(usize::from(*step_idx), choices[choice_indices[slot]].as_ref());
        }
        let mut steps = Vec::with_capacity(grammar.base.steps.len());
        for (idx, base_step) in grammar.base.steps.iter().enumerate() {
            match override_map.get(&idx) {
                None => steps.push(base_step.clone()),
                Some(Some(repl)) => steps.push((*repl).clone()),
                Some(None) => {}
            }
        }
        specs.push(RegimeSpec::new(
            steps,
            grammar.base.edition.clone(),
            grammar.base.currency,
            grammar.base.continuation,
        )?);

        // Lexicographic odometer advance (last slot fastest).
        for slot in (0..n_opts).rev() {
            choice_indices[slot] += 1;
            if choice_indices[slot] < sorted_opts[slot].1.len() {
                break;
            }
            choice_indices[slot] = 0;
        }
    }
    Ok(specs)
}

/// Derive the disjoint holdout seed root via BLAKE3 over canonical `(seed_root, "holdout")`
/// (`ADR-REG-07`).
pub fn derive_holdout_seed_root(seed_root: Digest32) -> Result<Digest32, Refusal> {
    let payload = canonical::encode(&obj([
        ("domain", Value::str("holdout")),
        ("seed_root", seed_root.to_value()),
    ]))
    .map_err(|_| ref_218("regime.search.holdout_seed_encode"))?;
    Ok(Digest32::derive(REGIME_SEARCH_HOLDOUT_DOMAIN, &payload))
}

/// Derive a deterministic `RealizationSetId` for either the race or holdout draw roster.
pub fn derive_search_realization_set(
    label: &str,
    seed_root: Digest32,
    n_draws: u32,
) -> Result<RealizationSetId, Refusal> {
    let payload = canonical::encode(&obj([
        ("label", Value::str(label)),
        ("n_draws", n_draws.to_value()),
        ("seed_root", seed_root.to_value()),
    ]))
    .map_err(|_| ref_218("regime.search.set_encode"))?;
    Ok(RealizationSetId(Digest32::derive(
        REGIME_SEARCH_SET_DOMAIN,
        &payload,
    )))
}

/// Derive a `B3D-WP-05a-49` replicate stream [`PhiloxKey`] under `space` (`family = "dgp"`,
/// `member = stream_name`, empty `entity`, `DrawLink::None`).
pub fn derive_dgp_stream_key(
    space: RealizationSpaceId,
    replicate: u32,
    stream_name: &str,
    kernel_word: u32,
) -> Result<PhiloxKey, Refusal> {
    let id = DrawIdentity {
        space,
        r: RealizationIdx(replicate),
        family: "dgp".to_owned(),
        member: stream_name.to_owned(),
        entity: String::new(),
        link: DrawLink::None,
    };
    PhiloxKey::derive(&id, kernel_word).map_err(|_| ref_218("regime.search.dgp_stream_key"))
}

/// Deterministic `Φ⁻¹(u)` standard normal quantile using strictly `fforest_core::lift::det`
/// (`B3D-WP-05a-49`, `BitwisePortable`, zero platform `libm`).
pub fn det_standard_normal_quantile(u: UnitUniform) -> Result<f64, Refusal> {
    let p = u.0;
    if !p.is_finite() || p <= 0.0 || p >= 1.0 {
        return Err(ref_218("regime.search.normal_quantile_domain"));
    }
    const A: [f64; 6] = [
        -3.969_683_028_665_376e1,
        2.209_460_984_245_205e2,
        -2.759_285_104_469_687e2,
        1.383_577_518_672_69e2,
        -3.066_479_806_614_716e1,
        2.506_628_277_459_239,
    ];
    const B: [f64; 5] = [
        -5.447_609_879_822_406e1,
        1.615_858_368_580_409e2,
        -1.556_989_798_598_866e2,
        6.680_131_188_771_972e1,
        -1.328_068_155_288_572e1,
    ];
    const C: [f64; 6] = [
        -7.784_894_002_430_293e-3,
        -3.223_964_580_411_365e-1,
        -2.400_758_277_161_838,
        -2.549_732_539_343_734,
        4.374_664_141_464_968,
        2.938_163_982_698_783,
    ];
    const D: [f64; 4] = [
        7.784_695_709_041_462e-3,
        3.224_671_290_700_398e-1,
        2.445_134_137_142_996,
        3.754_408_661_907_416,
    ];
    const P_LOW: f64 = 0.02425;
    const P_HIGH: f64 = 1.0 - P_LOW;
    const FRAC_1_SQRT_2: f64 = std::f64::consts::FRAC_1_SQRT_2;
    const INV_SQRT_2PI: f64 = 0.398_942_280_401_432_7;

    let mut z = if p < P_LOW {
        let q = det::sqrt(-2.0 * det::ln(p));
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    } else if p <= P_HIGH {
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    } else {
        let q = det::sqrt(-2.0 * det::ln(1.0 - p));
        -(((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    };

    // Two Halley refinement steps against det::erfc for full IEEE-754 precision.
    for _ in 0..2 {
        let err = 0.5 * det::erfc(-z * FRAC_1_SQRT_2) - p;
        let pdf = det::exp(-0.5 * z * z) * INV_SQRT_2PI;
        if pdf > 0.0 {
            let step = err / pdf;
            z -= step / (1.0 - 0.5 * z * step);
        }
    }
    Ok(z)
}

/// Draw one deterministic standard-normal variate from `key` at index `draw_index` per
/// `B3D-WP-05a-49`: `u = (⌊(w1·2³² + w0)/2¹¹⌋ + 0.5) / 2⁵³`, `z = Φ⁻¹(u)`.
pub fn draw_standard_normal(key: &PhiloxKey, draw_index: u64) -> Result<f64, Refusal> {
    let w64 = rand::draw_u64(key, draw_index);
    let u = ((w64 >> 11) as f64 + 0.5) / ((1_u64 << 53) as f64);
    det_standard_normal_quantile(UnitUniform(u))
}

fn det_ln_gamma(z: f64) -> f64 {
    const COEF: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    const HALF_LN_2PI: f64 = 0.918_938_533_204_672_7;
    let zm1 = z - 1.0;
    let mut x = COEF[0];
    for (idx, &c) in COEF.iter().enumerate().skip(1) {
        x += c / (zm1 + idx as f64);
    }
    let t = zm1 + 7.5;
    HALF_LN_2PI + (zm1 + 0.5) * det::ln(t) - t + det::ln(x)
}

fn betacf(a: f64, b: f64, x: f64) -> f64 {
    const MAX_IT: usize = 200;
    const EPS: f64 = 1e-14;
    const FPMIN: f64 = 1e-30;

    let qab = a + b;
    let qap = a + 1.0;
    let qam = a - 1.0;
    let mut c = 1.0;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < FPMIN {
        d = FPMIN;
    }
    d = 1.0 / d;
    let mut h = d;
    for m in 1..=MAX_IT {
        let mf = m as f64;
        let m2 = 2.0 * mf;
        let aa_even = mf * (b - mf) * x / ((qam + m2) * (a + m2));
        d = 1.0 + aa_even * d;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = 1.0 + aa_even / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        h *= d * c;

        let aa_odd = -(a + mf) * (qab + mf) * x / ((a + m2) * (qap + m2));
        d = 1.0 + aa_odd * d;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = 1.0 + aa_odd / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() < EPS {
            break;
        }
    }
    h
}

fn regularized_incomplete_beta(a: f64, b: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let bt = det::exp(
        det_ln_gamma(a + b) - det_ln_gamma(a) - det_ln_gamma(b)
            + a * det::ln(x)
            + b * det::ln(1.0 - x),
    );
    if x < (a + 1.0) / (a + b + 2.0) {
        (bt * betacf(a, b, x) / a).clamp(0.0, 1.0)
    } else {
        (1.0 - bt * betacf(b, a, 1.0 - x) / b).clamp(0.0, 1.0)
    }
}

/// Exact deterministic two-sided Student-`t` p-value `P(|T_df| >= |t|)` computed strictly via
/// `fforest_core::lift::det` (`BitwisePortable`).
pub fn student_t_two_sided_p(t: TStatistic, df: u32) -> f64 {
    if df == 0 || !t.0.is_finite() {
        return 0.0;
    }
    let ta = t.0.abs();
    if ta == 0.0 {
        return 1.0;
    }
    let dff = f64::from(df);
    let x = dff / (dff + ta * ta);
    regularized_incomplete_beta(0.5 * dff, 0.5, x)
}

/// Pairwise Holm-Bonferroni screening summary among the frozen finalists.
#[derive(Clone, Debug, PartialEq)]
struct HolmResult {
    pairs_tested: usize,
    retained_indices: Vec<usize>,
    all_retained: bool,
}

/// Run Holm-Bonferroni at `HOLM_ALPHA` (`0.05`) over all `k * (k - 1) / 2` two-sided paired
/// Student-`t` comparisons (`df = n - 1`) among the `k` frozen finalists (index `0` is the frozen
/// race winner). Retains the winner and every finalist not significantly below the winner.
fn holm_screen_finalists(holdout_draws: &[Vec<f64>]) -> HolmResult {
    let k = holdout_draws.len();
    if k <= 1 {
        return HolmResult {
            pairs_tested: 0,
            retained_indices: (0..k).collect(),
            all_retained: true,
        };
    }
    let n = holdout_draws[0].len();
    let nf = n as f64;
    let df = (n.saturating_sub(1)) as u32;

    let means: Vec<f64> = holdout_draws
        .iter()
        .map(|row| row.iter().sum::<f64>() / nf)
        .collect();

    let mut pairs: Vec<(f64, usize, usize)> = Vec::with_capacity(k * (k - 1) / 2);
    for i in 0..k {
        for j in (i + 1)..k {
            let mut sum_d = 0.0_f64;
            for r in 0..n {
                sum_d += holdout_draws[i][r] - holdout_draws[j][r];
            }
            let d_bar = sum_d / nf;
            let mut sum_sq = 0.0_f64;
            for r in 0..n {
                let dev = (holdout_draws[i][r] - holdout_draws[j][r]) - d_bar;
                sum_sq += dev * dev;
            }
            let p_val = if n <= 1 {
                1.0
            } else if sum_sq == 0.0 {
                if d_bar == 0.0 { 1.0 } else { 0.0 }
            } else {
                let s2 = sum_sq / (nf - 1.0);
                let se = det::sqrt(s2 / nf);
                if se == 0.0 {
                    if d_bar == 0.0 { 1.0 } else { 0.0 }
                } else {
                    student_t_two_sided_p(TStatistic(d_bar.abs() / se), df)
                }
            };
            pairs.push((p_val, i, j));
        }
    }

    let m = pairs.len();
    pairs.sort_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| a.2.cmp(&b.2))
    });

    let mut winner_vs_adj_p: BTreeMap<usize, f64> = BTreeMap::new();
    let mut running_max = 0.0_f64;
    for (rank, &(raw_p, i, j)) in pairs.iter().enumerate() {
        let mult = (m - rank) as f64;
        let adj = (raw_p * mult).min(1.0).max(running_max);
        running_max = adj;
        if i == 0 {
            winner_vs_adj_p.insert(j, adj);
        }
    }

    let mut retained_indices = Vec::with_capacity(k);
    retained_indices.push(0);
    for j in 1..k {
        let adj_p = winner_vs_adj_p.get(&j).copied().unwrap_or(1.0);
        let significantly_below_winner = means[j] < means[0] && adj_p < HOLM_ALPHA;
        if !significantly_below_winner {
            retained_indices.push(j);
        }
    }
    let all_retained = retained_indices.len() == k;
    HolmResult {
        pairs_tested: m,
        retained_indices,
        all_retained,
    }
}

/// Configuration for running [`run_regime_search`] (`ADR-REG-07`).
pub struct RegimeSearchConfig<'a> {
    pub editions: &'a SimEditionTable,
    pub world: &'a WorldKind,
    pub cards: Option<&'a CardSet>,
    pub stand_ctx: Option<&'a StandTreatmentContext>,
    pub seed_root: Digest32,
}

struct RankedCandidate {
    spec: RegimeSpec,
    race_sum: f64,
    race_count: usize,
}

impl RankedCandidate {
    fn mean(&self) -> f64 {
        self.race_sum / (self.race_count as f64)
    }
}

fn rank_candidates(candidates: &mut [RankedCandidate]) {
    candidates.sort_by(|a, b| {
        b.mean()
            .total_cmp(&a.mean())
            .then_with(|| a.spec.id.0.0.cmp(&b.spec.id.0.0))
    });
}

/// Run the full `ADR-REG-07` legal-first paired regime search (`BD-186` engine, `BD-183`
/// `GATE-REG-SEARCH-01`).
///
/// 1. Expands `grammar` canonically (`<= 4,096` specs, else `FFOREST-REF-139` exit 2).
/// 2. Pre-filters every expanded spec through `legality::check` and (when `cards` and `stand_ctx`
///    are provided) `admit_regime_cards`, counting every refused spec once by refusal code.
/// 3. Races legal candidates on nested `16 / 32 / 64` shared draws keeping `ceil(N / 4)` after 16
///    and `ceil(N / 2)` after 32 (ties by canonical `RegimeId`).
/// 4. Freezes the winner and up to `8` finalists before drawing `64` disjoint holdout draws.
/// 5. Screens finalists with two-sided paired-`t` Holm at `0.05` and emits `winner`, `near_ties`,
///    and caller-priced `selection_gap` (via `build_winner`, keeping `regime` free of §20 LEV
///    algebra).
pub fn run_regime_search<E, F>(
    grammar: &RegimeGrammar,
    cfg: &RegimeSearchConfig<'_>,
    evaluator: &mut E,
    build_winner: F,
) -> Result<RegimeSearchOutcome, Refusal>
where
    E: SearchAdvantageEvaluator,
    F: FnOnce(
        &RegimeSpec,
        AdvantageMean,
        AdvantageMean,
    ) -> Result<(Option<RegimeComparison>, Option<Money>), Refusal>,
{
    let grammar_digest = grammar.digest()?;
    let expanded = expand_grammar(grammar)?;
    let expanded_specs =
        u32::try_from(expanded.len()).map_err(|_| ref_218("regime.search.expanded_overflow"))?;

    let mut illegal_counts: BTreeMap<u16, u32> = BTreeMap::new();
    let mut legal_candidates: Vec<RankedCandidate> = Vec::new();
    for spec in expanded {
        match legality::check(&spec, cfg.world, cfg.editions) {
            Err(r) => {
                *illegal_counts.entry(r.code().0).or_insert(0) += 1;
                continue;
            }
            Ok(_receipt) => {}
        }
        if let (Some(cards), Some(stand_ctx)) = (cfg.cards, cfg.stand_ctx)
            && let Err(r) = admit_regime_cards(&spec, stand_ctx, cfg.world, cards)
        {
            *illegal_counts.entry(r.code().0).or_insert(0) += 1;
            continue;
        }
        legal_candidates.push(RankedCandidate {
            spec,
            race_sum: 0.0,
            race_count: 0,
        });
    }

    let legal_count = u32::try_from(legal_candidates.len())
        .map_err(|_| ref_218("regime.search.legal_overflow"))?;
    let illegal: Vec<(u16, u32)> = illegal_counts.into_iter().collect();

    let race_set = derive_search_realization_set("race", cfg.seed_root, RACE_STAGE_3_DRAWS as u32)?;
    let holdout_seed = derive_holdout_seed_root(cfg.seed_root)?;
    let holdout_set =
        derive_search_realization_set("holdout", holdout_seed, HOLDOUT_DRAWS as u32)?;

    if legal_candidates.is_empty() {
        return Ok(RegimeSearchOutcome {
            grammar_digest,
            expanded_specs,
            spec_draws_evaluated: 0,
            frozen_winner_id: None,
            finalist_ids: Vec::new(),
            race_winner_mean: None,
            holdout_winner_mean: None,
            finalist_holdout_means: Vec::new(),
            holm_pairs_tested: 0,
            all_finalists_retained: true,
            report: RegimeSearchReport {
                legal: 0,
                illegal,
                race: race_set,
                holdout: holdout_set,
                incumbent: grammar.incumbent,
                winner: None,
                near_ties: vec![grammar.incumbent],
                selection_gap: None,
            },
        });
    }

    let mut spec_draws_evaluated: u64 = 0;

    // Stage 1: shared draws 0..16 on all N legal candidates; keep ceil(N / 4).
    for cand in &mut legal_candidates {
        for draw_idx in 0..RACE_STAGE_1_DRAWS {
            let v = evaluator.eval_race_draw(&cand.spec, draw_idx)?;
            if !v.is_finite() {
                return Err(ref_218("regime.search.nonfinite_race_draw"));
            }
            cand.race_sum += v;
            cand.race_count += 1;
            spec_draws_evaluated += 1;
        }
    }
    rank_candidates(&mut legal_candidates);
    let keep_stage_1 = legal_candidates.len().div_ceil(4).max(1);
    legal_candidates.truncate(keep_stage_1);

    // Stage 2: shared draws 16..32 reusing 0..16; keep ceil(k1 / 2).
    for cand in &mut legal_candidates {
        for draw_idx in RACE_STAGE_1_DRAWS..RACE_STAGE_2_DRAWS {
            let v = evaluator.eval_race_draw(&cand.spec, draw_idx)?;
            if !v.is_finite() {
                return Err(ref_218("regime.search.nonfinite_race_draw"));
            }
            cand.race_sum += v;
            cand.race_count += 1;
            spec_draws_evaluated += 1;
        }
    }
    rank_candidates(&mut legal_candidates);
    let keep_stage_2 = legal_candidates.len().div_ceil(2).max(1);
    legal_candidates.truncate(keep_stage_2);

    // Stage 3: shared draws 32..64 reusing 0..32; freeze winner + up to 8 finalists.
    for cand in &mut legal_candidates {
        for draw_idx in RACE_STAGE_2_DRAWS..RACE_STAGE_3_DRAWS {
            let v = evaluator.eval_race_draw(&cand.spec, draw_idx)?;
            if !v.is_finite() {
                return Err(ref_218("regime.search.nonfinite_race_draw"));
            }
            cand.race_sum += v;
            cand.race_count += 1;
            spec_draws_evaluated += 1;
        }
    }
    rank_candidates(&mut legal_candidates);
    legal_candidates.truncate(MAX_FINALISTS);

    // Freeze winner & finalists strictly BEFORE any holdout draw is requested.
    let frozen_winner_spec = legal_candidates[0].spec.clone();
    let frozen_winner_id = frozen_winner_spec.id;
    let race_winner_mean = legal_candidates[0].mean();
    let finalist_ids: Vec<RegimeId> = legal_candidates.iter().map(|c| c.spec.id).collect();

    // Disjoint 64-draw holdout evaluation strictly on frozen finalists.
    let mut holdout_draws: Vec<Vec<f64>> = Vec::with_capacity(legal_candidates.len());
    let mut finalist_holdout_means: Vec<(RegimeId, f64)> =
        Vec::with_capacity(legal_candidates.len());
    for cand in &legal_candidates {
        let mut draws = Vec::with_capacity(HOLDOUT_DRAWS);
        let mut sum = 0.0_f64;
        for draw_idx in 0..HOLDOUT_DRAWS {
            let v = evaluator.eval_holdout_draw(&cand.spec, draw_idx)?;
            if !v.is_finite() {
                return Err(ref_218("regime.search.nonfinite_holdout_draw"));
            }
            draws.push(v);
            sum += v;
            spec_draws_evaluated += 1;
        }
        finalist_holdout_means.push((cand.spec.id, sum / (HOLDOUT_DRAWS as f64)));
        holdout_draws.push(draws);
    }
    let holdout_winner_mean = finalist_holdout_means[0].1;

    // Holm at 0.05 over all k*(k-1)/2 two-sided paired t comparisons among frozen finalists.
    let holm = holm_screen_finalists(&holdout_draws);
    let mut near_ties: Vec<RegimeId> = holm
        .retained_indices
        .iter()
        .map(|&idx| legal_candidates[idx].spec.id)
        .collect();
    if !near_ties.contains(&grammar.incumbent) {
        near_ties.push(grammar.incumbent);
    }

    let (winner_cmp, selection_gap) = build_winner(
        &frozen_winner_spec,
        AdvantageMean(race_winner_mean),
        AdvantageMean(holdout_winner_mean),
    )?;

    Ok(RegimeSearchOutcome {
        grammar_digest,
        expanded_specs,
        spec_draws_evaluated,
        frozen_winner_id: Some(frozen_winner_id),
        finalist_ids,
        race_winner_mean: Some(race_winner_mean),
        holdout_winner_mean: Some(holdout_winner_mean),
        finalist_holdout_means,
        holm_pairs_tested: holm.pairs_tested,
        all_finalists_retained: holm.all_retained,
        report: RegimeSearchReport {
            legal: legal_count,
            illegal,
            race: race_set,
            holdout: holdout_set,
            incumbent: grammar.incumbent,
            winner: winner_cmp,
            near_ties,
            selection_gap,
        },
    })
}

/// Tie-break comparison helper matching ADR-REG-07 (higher mean first, then lower `RegimeId`).
pub fn compare_race_order(
    mean_a: AdvantageMean,
    id_a: RegimeId,
    mean_b: AdvantageMean,
    id_b: RegimeId,
) -> Ordering {
    mean_b
        .0
        .total_cmp(&mean_a.0)
        .then_with(|| id_a.0.0.cmp(&id_b.0.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regime::legality::SIM_EDITION_DEFAULT;
    use crate::regime::types::{AgeWindow, RegenMethod, RegimeCurrency, WastePolicy};
    use fforest_core::data_contract::SpeciesCode;
    use fforest_core::ids::{EvaluatorId, FamilyDigest, HostId, TruthCommitment, WorldId};
    use fforest_core::units::RuleEditionId;
    use fforest_growth::state::StockClass;

    fn sim_world() -> WorldKind {
        WorldKind::Sim {
            world: WorldId(Digest32::derive("regime-search-test", b"sim-world")),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32::derive("regime-search-test", b"family")),
                Digest32::derive("regime-search-test", b"truth"),
                Vec::new(),
                HostId::new("sim-search-test").unwrap(),
            )
            .unwrap(),
        }
    }

    fn base_rotation_spec(harvest_age: u16) -> RegimeSpec {
        RegimeSpec::new(
            vec![
                (
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 500,
                        stock: StockClass::BareRootCmc,
                    },
                ),
                (
                    Trigger::Age(18),
                    Action::Defer {
                        until: Trigger::Age(20),
                    },
                ),
                (
                    Trigger::Age(harvest_age),
                    Action::FinalHarvest {
                        window: AgeWindow::new(18, 40).unwrap(),
                        waste: Some(WastePolicy::LeaveOnSite),
                    },
                ),
                (
                    Trigger::Age(harvest_age + 1),
                    Action::Regenerate {
                        method: RegenMethod::Plant,
                        within_d: 365,
                    },
                ),
            ],
            RuleEditionId(SIM_EDITION_DEFAULT.into()),
            RegimeCurrency::Evaluated {
                evaluator: EvaluatorId(Digest32::derive("regime-search-test", b"eval")),
            },
            Digest32::derive("regime-search-test", b"continuation"),
        )
        .unwrap()
    }

    #[test]
    fn student_t_two_sided_p_matches_known_critical_values() {
        assert!((student_t_two_sided_p(TStatistic(0.0), 63) - 1.0).abs() < 1e-12);
        // Critical t_{0.975, 63} ~= 1.9983405 -> two-sided p ~= 0.05
        assert!((student_t_two_sided_p(TStatistic(1.998_340_5), 63) - 0.05).abs() < 1e-6);
        // Critical t_{0.995, 63} ~= 2.656145 -> two-sided p ~= 0.01
        assert!((student_t_two_sided_p(TStatistic(2.656_145), 63) - 0.01).abs() < 1e-6);
        // Critical t_{0.9995, 63} ~= 3.4518 -> two-sided p ~= 0.001
        assert!((student_t_two_sided_p(TStatistic(3.451_8), 63) - 0.001).abs() < 1e-5);
    }

    #[test]
    fn det_normal_quantile_is_symmetric_and_inverts_erfc() {
        for u in [0.001, 0.025, 0.1, 0.5, 0.9, 0.975, 0.999] {
            let z = det_standard_normal_quantile(UnitUniform(u)).unwrap();
            let p_back = 0.5 * det::erfc(-z * std::f64::consts::FRAC_1_SQRT_2);
            assert!((p_back - u).abs() < 1e-13, "u={u} z={z} back={p_back}");
        }
        let z_lo = det_standard_normal_quantile(UnitUniform(0.025)).unwrap();
        let z_hi = det_standard_normal_quantile(UnitUniform(0.975)).unwrap();
        assert!((z_lo + z_hi).abs() < 1e-13);
        assert!((z_hi - 1.959_963_984_540_054).abs() < 1e-12);
    }

    #[test]
    fn grammar_p8_roundtrip_and_4097_refuses_139() {
        let base = base_rotation_spec(28);
        // 17 * 241 = 4,097 > 4,096 -> refuses REF_139 (exit 2).
        let plant_choices: Vec<Option<(Trigger, Action)>> = (0..17u16)
            .map(|k| {
                Some((
                    Trigger::Age(0),
                    Action::Plant {
                        species: SpeciesCode(131),
                        tpa: 400 + k * 10,
                        stock: StockClass::BareRootCmc,
                    },
                ))
            })
            .collect();
        let harvest_choices: Vec<Option<(Trigger, Action)>> = (0..241u16)
            .map(|k| {
                Some((
                    Trigger::Age(28),
                    Action::FinalHarvest {
                        window: AgeWindow::new(18 + (k / 32), 28 + (k % 32)).unwrap(),
                        waste: Some(WastePolicy::LeaveOnSite),
                    },
                ))
            })
            .collect();
        let g = RegimeGrammar {
            incumbent: base.id,
            base: base.clone(),
            options: vec![(0, plant_choices), (2, harvest_choices)],
        };
        let err = expand_grammar(&g).unwrap_err();
        assert_eq!(err.code(), REF_139);
        assert_eq!(err.exit().0, 2);

        // Small grammar P-8 round-trip preserves digest and Plant species.
        let small = RegimeGrammar {
            incumbent: base.id,
            base,
            options: vec![(
                0,
                vec![
                    Some((
                        Trigger::Age(0),
                        Action::Plant {
                            species: SpeciesCode(131),
                            tpa: 450,
                            stock: StockClass::BareRootCmc,
                        },
                    )),
                    Some((
                        Trigger::Age(0),
                        Action::Plant {
                            species: SpeciesCode(131),
                            tpa: 550,
                            stock: StockClass::BareRootCmc,
                        },
                    )),
                ],
            )],
        };
        let bytes = small.to_p8_bytes().unwrap();
        let decoded = RegimeGrammar::from_p8_bytes(&bytes).unwrap();
        assert_eq!(decoded, small);
        assert_eq!(decoded.digest().unwrap(), small.digest().unwrap());
    }

    #[test]
    fn no_legal_candidates_retains_incumbent_and_counts() {
        let editions = SimEditionTable::load_builtin().unwrap();
        let world = sim_world();
        let base = base_rotation_spec(28);
        // Drop FinalHarvest's Regenerate step (index 3) -> every expanded spec refuses REF_141.
        let grammar = RegimeGrammar {
            incumbent: base.id,
            base,
            options: vec![(3, vec![None])],
        };
        struct UnusedEval;
        impl SearchAdvantageEvaluator for UnusedEval {
            fn eval_race_draw(&mut self, _: &RegimeSpec, _: usize) -> Result<f64, Refusal> {
                panic!("illegal candidates must never be raced")
            }
            fn eval_holdout_draw(&mut self, _: &RegimeSpec, _: usize) -> Result<f64, Refusal> {
                panic!("illegal candidates must never reach holdout")
            }
        }
        let cfg = RegimeSearchConfig {
            editions: &editions,
            world: &world,
            cards: None,
            stand_ctx: None,
            seed_root: Digest32::derive("test", b"no-legal"),
        };
        let out = run_regime_search(&grammar, &cfg, &mut UnusedEval, |_, _, _| Ok((None, None)))
            .unwrap();
        assert_eq!(out.report.legal, 0);
        assert_eq!(out.report.illegal, vec![(141, 1)]);
        assert!(out.report.winner.is_none());
        assert_eq!(out.report.incumbent, grammar.incumbent);
        assert_eq!(out.report.near_ties, vec![grammar.incumbent]);
        assert_eq!(out.spec_draws_evaluated, 0);
    }
}
