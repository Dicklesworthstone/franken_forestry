#![forbid(unsafe_code)]
//! §17.4–§17.5 executed vs prescribed sort: logger pay schemes, uncalibrated `SortCompliance`
//! world-condition family, keyed compliance draws, and stump-to-ticket sort-ratio audits
//! (`ff-wp-06-fyq.1`).
//!
//! Compliance is modeled strictly as a declared world condition (never a fitted behavioral
//! model). All tonnage, leakage, valuation, and bonus-payoff calculations use exact rational
//! arithmetic with HalfEven rounding at the final cent boundary.

use super::HaulError;
use fforest_core::ids::Digest32;
use fforest_core::lift::hash::hash_bytes;
use fforest_core::units::Ratio;
use std::collections::{BTreeMap, BTreeSet};

const DRAW_DOMAIN: &[u8] = b"FFOREST-SORT-COMPLIANCE-DRAW-1";

/// Validated non-empty product identifier for prescribed/executed sort splits.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct SortProductId(String);

impl SortProductId {
    pub fn new(raw: impl Into<String>) -> Result<Self, HaulError> {
        let s = raw.into();
        if s.trim().is_empty() {
            return Err(HaulError::new(
                110,
                "sort_compliance.product_id",
                "product identifier must be non-empty",
            ));
        }
        Ok(Self(s))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Logger compensation scheme attached to a contract or harvest work order (§17.3/§17.5).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LoggerPayScheme {
    /// Flat cut-and-load fee in cents per delivered ton across all products.
    FlatPerTon { rate_cents_per_ton: i64 },
    /// Base cut-and-load fee plus explicit per-product sort bonuses in cents per delivered ton.
    TieredSortBonus {
        base_cents_per_ton: i64,
        bonus_by_product_cents_per_ton: BTreeMap<SortProductId, i64>,
    },
    /// Pay-as-cut share of delivered gross value expressed as an exact Ratio in `[0, 1]`.
    PayAsCutShare { share: Ratio },
}

impl LoggerPayScheme {
    pub fn validate(&self) -> Result<(), HaulError> {
        match self {
            Self::FlatPerTon { rate_cents_per_ton } => {
                if *rate_cents_per_ton < 0 {
                    return Err(HaulError::new(
                        110,
                        "sort_compliance.pay_scheme.flat_rate",
                        "flat cut-and-load rate must be nonnegative",
                    ));
                }
            }
            Self::TieredSortBonus {
                base_cents_per_ton,
                bonus_by_product_cents_per_ton,
            } => {
                if *base_cents_per_ton < 0 {
                    return Err(HaulError::new(
                        110,
                        "sort_compliance.pay_scheme.base_rate",
                        "base cut-and-load rate must be nonnegative",
                    ));
                }
                for bonus in bonus_by_product_cents_per_ton.values() {
                    if *bonus < 0 {
                        return Err(HaulError::new(
                            110,
                            "sort_compliance.pay_scheme.bonus_rate",
                            "product sort bonus must be nonnegative",
                        ));
                    }
                }
            }
            Self::PayAsCutShare { share } => {
                if *share < Ratio::ZERO || *share > Ratio::ONE {
                    return Err(HaulError::new(
                        110,
                        "sort_compliance.pay_scheme.share",
                        "pay-as-cut share must lie in [0, 1]",
                    ));
                }
            }
        }
        Ok(())
    }

    #[must_use]
    pub const fn label(&self) -> &'static str {
        match self {
            Self::FlatPerTon { .. } => "flat_per_ton",
            Self::TieredSortBonus { .. } => "tiered_sort_bonus",
            Self::PayAsCutShare { .. } => "pay_as_cut_share",
        }
    }
}

/// One prescribed-to-downgraded leak pair with exact compliance probability in `[0, 1]`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LeakPair {
    pub prescribed: SortProductId,
    pub downgraded: SortProductId,
    /// Exact probability in `[0, 1]` that a prescribed stem stays in `prescribed`.
    pub compliance: Ratio,
}

/// Uncalibrated world-condition family mapping `(pay_scheme, audit_present)` to per-pair
/// sort compliance probabilities.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SortCompliance {
    pub family: String,
    pub audit_present: bool,
    pub leak_pairs: Vec<LeakPair>,
}

impl SortCompliance {
    pub fn new(
        family: impl Into<String>,
        audit_present: bool,
        leak_pairs: Vec<LeakPair>,
    ) -> Result<Self, HaulError> {
        let family = family.into();
        if family.trim().is_empty() {
            return Err(HaulError::new(
                110,
                "sort_compliance.family",
                "compliance world-condition family name must be non-empty",
            ));
        }
        let mut seen_prescribed = BTreeSet::new();
        for pair in &leak_pairs {
            if pair.prescribed == pair.downgraded {
                return Err(HaulError::new(
                    110,
                    "sort_compliance.leak_pair",
                    "prescribed and downgraded products must differ",
                ));
            }
            if pair.compliance < Ratio::ZERO || pair.compliance > Ratio::ONE {
                return Err(HaulError::new(
                    110,
                    "sort_compliance.compliance",
                    "compliance probability must lie in [0, 1]",
                ));
            }
            if !seen_prescribed.insert(pair.prescribed.clone()) {
                return Err(HaulError::new(
                    110,
                    "sort_compliance.leak_pair.duplicate",
                    "duplicate prescribed product in SortCompliance leak_pairs",
                ));
            }
        }
        Ok(Self {
            family,
            audit_present,
            leak_pairs,
        })
    }

    /// Declared uncalibrated scenario mapping `(pay_scheme, audit_present)` to a baseline
    /// compliance probability in `{0.5, 0.75, 0.9, 1.0}` for declared leak pairs.
    ///
    /// This is a declared scenario family, never a fitted empirical behavioral model.
    #[must_use]
    pub fn scenario_compliance_for(scheme: &LoggerPayScheme, audit_present: bool) -> Ratio {
        match (scheme, audit_present) {
            (LoggerPayScheme::FlatPerTon { .. }, false) => Ratio::new(1, 2).expect("1/2"),
            (LoggerPayScheme::FlatPerTon { .. }, true) => Ratio::new(3, 4).expect("3/4"),
            (LoggerPayScheme::PayAsCutShare { .. }, false) => Ratio::new(3, 4).expect("3/4"),
            (LoggerPayScheme::PayAsCutShare { .. }, true) => Ratio::new(9, 10).expect("9/10"),
            (LoggerPayScheme::TieredSortBonus { .. }, false) => Ratio::new(9, 10).expect("9/10"),
            (LoggerPayScheme::TieredSortBonus { .. }, true) => Ratio::ONE,
        }
    }
}

/// Exact rational tonnage split across products.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LotSplit {
    pub tons_by_product: BTreeMap<SortProductId, Ratio>,
}

impl LotSplit {
    pub fn new(tons_by_product: BTreeMap<SortProductId, Ratio>) -> Result<Self, HaulError> {
        for tons in tons_by_product.values() {
            if *tons < Ratio::ZERO {
                return Err(HaulError::new(
                    110,
                    "sort_compliance.lot_split",
                    "lot split tonnage must be nonnegative",
                ));
            }
        }
        Ok(Self { tons_by_product })
    }

    #[must_use]
    pub fn tons(&self, product: &SortProductId) -> Ratio {
        self.tons_by_product
            .get(product)
            .copied()
            .unwrap_or(Ratio::ZERO)
    }

    pub fn total_tons(&self) -> Result<Ratio, HaulError> {
        let mut acc = Ratio::ZERO;
        for &t in self.tons_by_product.values() {
            acc = ratio_add(acc, t)?;
        }
        Ok(acc)
    }
}

/// Per-leak-pair accounting line proving `prescribed = executed + leaked` and exact dollar loss.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LeakageLine {
    pub prescribed: SortProductId,
    pub downgraded: SortProductId,
    pub prescribed_tons: Ratio,
    pub executed_tons: Ratio,
    pub leaked_tons: Ratio,
    pub unit_gap_cents_per_ton: i64,
    pub leakage_cents: i64,
}

/// Complete prescribed-vs-executed valuation, per-pair leakage, and logger bonus cost report.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutedSort {
    pub prescribed: LotSplit,
    pub executed: LotSplit,
    pub leakage: Vec<LeakageLine>,
    pub prescribed_value_cents: i64,
    pub executed_value_cents: i64,
    pub total_leakage_cents: i64,
    pub base_pay_cents: i64,
    pub bonus_cost_cents: i64,
    pub total_logger_pay_cents: i64,
    pub net_after_logger_pay_cents: i64,
}

/// Card-line comparison deciding whether a sort bonus pays against a baseline pay scheme.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BonusPayoffComparison {
    pub recovered_leakage_cents: i64,
    pub incremental_bonus_cost_cents: i64,
    pub net_bonus_gain_cents: i64,
    /// True iff recovered leakage strictly exceeds incremental bonus cost.
    pub bonus_pays: bool,
}

impl BonusPayoffComparison {
    #[must_use]
    pub fn compare(baseline: &ExecutedSort, candidate: &ExecutedSort) -> Self {
        let recovered = baseline
            .total_leakage_cents
            .saturating_sub(candidate.total_leakage_cents);
        let inc_bonus = candidate
            .bonus_cost_cents
            .saturating_sub(baseline.bonus_cost_cents);
        let net_gain = recovered.saturating_sub(inc_bonus);
        Self {
            recovered_leakage_cents: recovered,
            incremental_bonus_cost_cents: inc_bonus,
            net_bonus_gain_cents: net_gain,
            bonus_pays: recovered > inc_bonus,
        }
    }
}

/// Stump-to-ticket audit measurand comparing prescribed vs ticket product ratio per load.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SortAudit {
    pub contractor: String,
    pub load: String,
    pub focus_product: SortProductId,
    pub prescribed_ratio: Ratio,
    pub ticket_ratio: Ratio,
    pub ratio_shortfall: Ratio,
    pub audit_present: bool,
}

/// One prescribed stem input for keyed deterministic Bernoulli compliance draws.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PrescribedStem {
    pub stem_index: u64,
    pub product: SortProductId,
    pub tons: Ratio,
}

fn ratio_add(a: Ratio, b: Ratio) -> Result<Ratio, HaulError> {
    a.checked_add(b).ok_or_else(|| {
        HaulError::new(
            110,
            "sort_compliance.arithmetic",
            "rational addition overflow",
        )
    })
}

fn ratio_sub(a: Ratio, b: Ratio) -> Result<Ratio, HaulError> {
    a.checked_sub(b).ok_or_else(|| {
        HaulError::new(
            110,
            "sort_compliance.arithmetic",
            "rational subtraction overflow",
        )
    })
}

fn ratio_mul(a: Ratio, b: Ratio) -> Result<Ratio, HaulError> {
    a.checked_mul(b).ok_or_else(|| {
        HaulError::new(
            110,
            "sort_compliance.arithmetic",
            "rational multiplication overflow",
        )
    })
}

fn ratio_div(a: Ratio, b: Ratio) -> Result<Ratio, HaulError> {
    if b.num() <= 0 {
        return Err(HaulError::new(
            110,
            "sort_compliance.arithmetic",
            "division by non-positive ratio",
        ));
    }
    a.checked_div(b).ok_or_else(|| {
        HaulError::new(
            110,
            "sort_compliance.arithmetic",
            "rational division overflow",
        )
    })
}

/// Exact HalfEven rounding of signed rational `num / den` (`den > 0`) to whole cents (`i64`).
fn round_half_even_cents(num: i128, den: u128) -> Result<i64, HaulError> {
    if den == 0 {
        return Err(HaulError::new(
            110,
            "sort_compliance.round",
            "zero denominator",
        ));
    }
    let neg = num < 0;
    let abs_num = num.unsigned_abs();
    let q = abs_num / den;
    let r = abs_num % den;
    let twice_r = r.saturating_mul(2);
    let rounded = if twice_r > den || (twice_r == den && (q & 1) == 1) {
        q + 1
    } else {
        q
    };
    let signed: i128 = if neg {
        -i128::try_from(rounded).map_err(|_| {
            HaulError::new(110, "sort_compliance.round", "rounded cent overflow")
        })?
    } else {
        i128::try_from(rounded).map_err(|_| {
            HaulError::new(110, "sort_compliance.round", "rounded cent overflow")
        })?
    };
    i64::try_from(signed)
        .map_err(|_| HaulError::new(110, "sort_compliance.round", "cents exceed i64"))
}

fn price_tons_exact_cents(tons: Ratio, price_cents_per_ton: i64) -> Result<i64, HaulError> {
    let num = i128::from(tons.num()) * i128::from(price_cents_per_ton);
    round_half_even_cents(num, u128::from(tons.den()))
}

fn value_split_cents(
    split: &LotSplit,
    prices_cents_per_ton: &BTreeMap<SortProductId, i64>,
) -> Result<i64, HaulError> {
    let mut num_acc = 0i128;
    let mut den_acc = 1u128;
    for (prod, &tons) in &split.tons_by_product {
        if tons == Ratio::ZERO {
            continue;
        }
        let price = *prices_cents_per_ton.get(prod).ok_or_else(|| {
            HaulError::new(
                210,
                "sort_compliance.price_missing",
                format!("missing price for product `{}`", prod.as_str()),
            )
        })?;
        let line_num = i128::from(tons.num()) * i128::from(price);
        let line_den = u128::from(tons.den());
        // Exact sum over common reduced denominator via gcd.
        let g = gcd_u128(den_acc, line_den);
        let lhs = num_acc
            .checked_mul(i128::try_from(line_den / g).unwrap_or(i128::MAX))
            .ok_or_else(|| HaulError::new(110, "sort_compliance.value", "overflow"))?;
        let rhs = line_num
            .checked_mul(i128::try_from(den_acc / g).unwrap_or(i128::MAX))
            .ok_or_else(|| HaulError::new(110, "sort_compliance.value", "overflow"))?;
        num_acc = lhs
            .checked_add(rhs)
            .ok_or_else(|| HaulError::new(110, "sort_compliance.value", "overflow"))?;
        den_acc = (den_acc / g)
            .checked_mul(line_den)
            .ok_or_else(|| HaulError::new(110, "sort_compliance.value", "overflow"))?;
        let reduce = gcd_u128(num_acc.unsigned_abs(), den_acc);
        if reduce > 1 {
            num_acc /= i128::try_from(reduce).unwrap_or(1);
            den_acc /= reduce;
        }
    }
    round_half_even_cents(num_acc, den_acc)
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a.max(1)
}

fn compute_logger_pay(
    executed: &LotSplit,
    executed_value_cents: i64,
    scheme: &LoggerPayScheme,
) -> Result<(i64, i64), HaulError> {
    scheme.validate()?;
    match scheme {
        LoggerPayScheme::FlatPerTon { rate_cents_per_ton } => {
            let total = executed.total_tons()?;
            let base = price_tons_exact_cents(total, *rate_cents_per_ton)?;
            Ok((base, 0))
        }
        LoggerPayScheme::TieredSortBonus {
            base_cents_per_ton,
            bonus_by_product_cents_per_ton,
        } => {
            let total = executed.total_tons()?;
            let base = price_tons_exact_cents(total, *base_cents_per_ton)?;
            let mut bonus_total = 0i64;
            for (prod, &bonus_rate) in bonus_by_product_cents_per_ton {
                let delivered = executed.tons(prod);
                if delivered > Ratio::ZERO {
                    let b = price_tons_exact_cents(delivered, bonus_rate)?;
                    bonus_total = bonus_total.checked_add(b).ok_or_else(|| {
                        HaulError::new(110, "sort_compliance.bonus", "bonus cent overflow")
                    })?;
                }
            }
            Ok((base, bonus_total))
        }
        LoggerPayScheme::PayAsCutShare { share } => {
            let num = i128::from(executed_value_cents) * i128::from(share.num());
            let pay = round_half_even_cents(num, u128::from(share.den()))?;
            Ok((pay, 0))
        }
    }
}

/// Evaluate the exact rational prescribed-vs-executed split, per-pair leakage, and logger
/// bonus cost under a declared [`LoggerPayScheme`] and [`SortCompliance`] world condition.
pub fn evaluate_executed_sort(
    prescribed: &LotSplit,
    prices_cents_per_ton: &BTreeMap<SortProductId, i64>,
    scheme: &LoggerPayScheme,
    compliance: &SortCompliance,
) -> Result<ExecutedSort, HaulError> {
    scheme.validate()?;
    let mut exec_map = prescribed.tons_by_product.clone();
    let mut leakage = Vec::with_capacity(compliance.leak_pairs.len());

    for pair in &compliance.leak_pairs {
        let p_tons = prescribed.tons(&pair.prescribed);
        let kept = ratio_mul(p_tons, pair.compliance)?;
        let leaked = ratio_sub(p_tons, kept)?;
        // Conservation check: kept + leaked == p_tons
        if ratio_add(kept, leaked)? != p_tons {
            return Err(HaulError::new(
                165,
                "sort_compliance.conservation",
                "per-pair kept + leaked != prescribed",
            ));
        }

        exec_map.insert(pair.prescribed.clone(), kept);
        let prev_down = exec_map
            .get(&pair.downgraded)
            .copied()
            .unwrap_or(Ratio::ZERO);
        exec_map.insert(pair.downgraded.clone(), ratio_add(prev_down, leaked)?);

        let p_price = *prices_cents_per_ton.get(&pair.prescribed).ok_or_else(|| {
            HaulError::new(
                210,
                "sort_compliance.price_missing",
                format!("missing price for `{}`", pair.prescribed.as_str()),
            )
        })?;
        let d_price = *prices_cents_per_ton.get(&pair.downgraded).ok_or_else(|| {
            HaulError::new(
                210,
                "sort_compliance.price_missing",
                format!("missing price for `{}`", pair.downgraded.as_str()),
            )
        })?;
        let unit_gap = p_price.checked_sub(d_price).ok_or_else(|| {
            HaulError::new(110, "sort_compliance.price_gap", "price gap overflow")
        })?;
        let leak_cents = price_tons_exact_cents(leaked, unit_gap)?;
        leakage.push(LeakageLine {
            prescribed: pair.prescribed.clone(),
            downgraded: pair.downgraded.clone(),
            prescribed_tons: p_tons,
            executed_tons: kept,
            leaked_tons: leaked,
            unit_gap_cents_per_ton: unit_gap,
            leakage_cents: leak_cents,
        });
    }

    let executed = LotSplit::new(exec_map)?;
    if executed.total_tons()? != prescribed.total_tons()? {
        return Err(HaulError::new(
            165,
            "sort_compliance.conservation",
            "total executed tonnage differs from prescribed tonnage",
        ));
    }

    let prescribed_value_cents = value_split_cents(prescribed, prices_cents_per_ton)?;
    let executed_value_cents = value_split_cents(&executed, prices_cents_per_ton)?;
    let total_leakage_cents = prescribed_value_cents
        .checked_sub(executed_value_cents)
        .ok_or_else(|| HaulError::new(110, "sort_compliance.leakage", "leakage overflow"))?;
    let (base_pay_cents, bonus_cost_cents) =
        compute_logger_pay(&executed, executed_value_cents, scheme)?;
    let total_logger_pay_cents = base_pay_cents
        .checked_add(bonus_cost_cents)
        .ok_or_else(|| HaulError::new(110, "sort_compliance.pay", "logger pay overflow"))?;
    let net_after_logger_pay_cents = executed_value_cents
        .checked_sub(total_logger_pay_cents)
        .ok_or_else(|| HaulError::new(110, "sort_compliance.net", "net value overflow"))?;

    Ok(ExecutedSort {
        prescribed: prescribed.clone(),
        executed,
        leakage,
        prescribed_value_cents,
        executed_value_cents,
        total_leakage_cents,
        base_pay_cents,
        bonus_cost_cents,
        total_logger_pay_cents,
        net_after_logger_pay_cents,
    })
}

/// Deterministic keyed Bernoulli compliance draw for one stem using BLAKE3.
///
/// Exact comparison `draw_u64 * den < num * 2^64` guarantees:
/// - `compliance == 0` never complies;
/// - `compliance == 1` always complies;
/// - zero floating-point rounding and bit-identical draws across all ISAs.
#[must_use]
pub fn stem_complies_keyed(
    seed: Digest32,
    stand_key: &str,
    stem_index: u64,
    pair: &LeakPair,
) -> bool {
    if pair.compliance <= Ratio::ZERO {
        return false;
    }
    if pair.compliance >= Ratio::ONE {
        return true;
    }
    let mut msg = Vec::with_capacity(
        DRAW_DOMAIN.len() + 32 + stand_key.len() + 8 + pair.prescribed.as_str().len() + pair.downgraded.as_str().len() + 4,
    );
    msg.extend_from_slice(DRAW_DOMAIN);
    msg.extend_from_slice(&seed.0);
    msg.extend_from_slice(stand_key.as_bytes());
    msg.push(0);
    msg.extend_from_slice(&stem_index.to_le_bytes());
    msg.extend_from_slice(pair.prescribed.as_str().as_bytes());
    msg.push(0);
    msg.extend_from_slice(pair.downgraded.as_str().as_bytes());
    let digest = hash_bytes(&msg);
    let draw_u64 = u64::from_le_bytes(digest.0[0..8].try_into().expect("8 bytes"));
    let lhs = u128::from(draw_u64) * u128::from(pair.compliance.den());
    let rhs = u128::from(pair.compliance.num().unsigned_abs()) * (1u128 << 64);
    lhs < rhs
}

/// Execute a deterministic keyed per-stem sort-compliance draw across a stand's prescribed
/// stems, preserving exact per-pair and total mass conservation.
pub fn draw_executed_sort_keyed(
    seed: Digest32,
    stand_key: &str,
    stems: &[PrescribedStem],
    prices_cents_per_ton: &BTreeMap<SortProductId, i64>,
    scheme: &LoggerPayScheme,
    compliance: &SortCompliance,
) -> Result<ExecutedSort, HaulError> {
    scheme.validate()?;
    let pair_by_prescribed: BTreeMap<&SortProductId, &LeakPair> = compliance
        .leak_pairs
        .iter()
        .map(|p| (&p.prescribed, p))
        .collect();

    let mut prescribed_map: BTreeMap<SortProductId, Ratio> = BTreeMap::new();
    let mut executed_map: BTreeMap<SortProductId, Ratio> = BTreeMap::new();
    let mut pair_prescribed: BTreeMap<SortProductId, Ratio> = BTreeMap::new();
    let mut pair_kept: BTreeMap<SortProductId, Ratio> = BTreeMap::new();
    let mut pair_leaked: BTreeMap<SortProductId, Ratio> = BTreeMap::new();

    for stem in stems {
        if stem.tons < Ratio::ZERO {
            return Err(HaulError::new(
                110,
                "sort_compliance.stem.tons",
                "stem tonnage must be nonnegative",
            ));
        }
        let cur_p = prescribed_map
            .get(&stem.product)
            .copied()
            .unwrap_or(Ratio::ZERO);
        prescribed_map.insert(stem.product.clone(), ratio_add(cur_p, stem.tons)?);

        if let Some(pair) = pair_by_prescribed.get(&stem.product) {
            let pp = pair_prescribed
                .get(&pair.prescribed)
                .copied()
                .unwrap_or(Ratio::ZERO);
            pair_prescribed.insert(pair.prescribed.clone(), ratio_add(pp, stem.tons)?);

            if stem_complies_keyed(seed, stand_key, stem.stem_index, pair) {
                let cur_e = executed_map
                    .get(&pair.prescribed)
                    .copied()
                    .unwrap_or(Ratio::ZERO);
                executed_map.insert(pair.prescribed.clone(), ratio_add(cur_e, stem.tons)?);
                let pk = pair_kept
                    .get(&pair.prescribed)
                    .copied()
                    .unwrap_or(Ratio::ZERO);
                pair_kept.insert(pair.prescribed.clone(), ratio_add(pk, stem.tons)?);
            } else {
                let cur_d = executed_map
                    .get(&pair.downgraded)
                    .copied()
                    .unwrap_or(Ratio::ZERO);
                executed_map.insert(pair.downgraded.clone(), ratio_add(cur_d, stem.tons)?);
                let pl = pair_leaked
                    .get(&pair.prescribed)
                    .copied()
                    .unwrap_or(Ratio::ZERO);
                pair_leaked.insert(pair.prescribed.clone(), ratio_add(pl, stem.tons)?);
            }
        } else {
            let cur_e = executed_map
                .get(&stem.product)
                .copied()
                .unwrap_or(Ratio::ZERO);
            executed_map.insert(stem.product.clone(), ratio_add(cur_e, stem.tons)?);
        }
    }

    let prescribed = LotSplit::new(prescribed_map)?;
    let executed = LotSplit::new(executed_map)?;
    if prescribed.total_tons()? != executed.total_tons()? {
        return Err(HaulError::new(
            165,
            "sort_compliance.draw.conservation",
            "keyed draw violated mass conservation",
        ));
    }

    let mut leakage = Vec::with_capacity(compliance.leak_pairs.len());
    for pair in &compliance.leak_pairs {
        let p_tons = pair_prescribed
            .get(&pair.prescribed)
            .copied()
            .unwrap_or(Ratio::ZERO);
        let kept = pair_kept
            .get(&pair.prescribed)
            .copied()
            .unwrap_or(Ratio::ZERO);
        let leaked = pair_leaked
            .get(&pair.prescribed)
            .copied()
            .unwrap_or(Ratio::ZERO);
        if ratio_add(kept, leaked)? != p_tons {
            return Err(HaulError::new(
                165,
                "sort_compliance.draw.pair_conservation",
                "keyed draw violated per-pair conservation",
            ));
        }
        let p_price = *prices_cents_per_ton.get(&pair.prescribed).ok_or_else(|| {
            HaulError::new(
                210,
                "sort_compliance.price_missing",
                format!("missing price for `{}`", pair.prescribed.as_str()),
            )
        })?;
        let d_price = *prices_cents_per_ton.get(&pair.downgraded).ok_or_else(|| {
            HaulError::new(
                210,
                "sort_compliance.price_missing",
                format!("missing price for `{}`", pair.downgraded.as_str()),
            )
        })?;
        let unit_gap = p_price.checked_sub(d_price).ok_or_else(|| {
            HaulError::new(110, "sort_compliance.price_gap", "price gap overflow")
        })?;
        let leak_cents = price_tons_exact_cents(leaked, unit_gap)?;
        leakage.push(LeakageLine {
            prescribed: pair.prescribed.clone(),
            downgraded: pair.downgraded.clone(),
            prescribed_tons: p_tons,
            executed_tons: kept,
            leaked_tons: leaked,
            unit_gap_cents_per_ton: unit_gap,
            leakage_cents: leak_cents,
        });
    }

    let prescribed_value_cents = value_split_cents(&prescribed, prices_cents_per_ton)?;
    let executed_value_cents = value_split_cents(&executed, prices_cents_per_ton)?;
    let total_leakage_cents = prescribed_value_cents
        .checked_sub(executed_value_cents)
        .ok_or_else(|| HaulError::new(110, "sort_compliance.leakage", "leakage overflow"))?;
    let (base_pay_cents, bonus_cost_cents) =
        compute_logger_pay(&executed, executed_value_cents, scheme)?;
    let total_logger_pay_cents = base_pay_cents
        .checked_add(bonus_cost_cents)
        .ok_or_else(|| HaulError::new(110, "sort_compliance.pay", "logger pay overflow"))?;
    let net_after_logger_pay_cents = executed_value_cents
        .checked_sub(total_logger_pay_cents)
        .ok_or_else(|| HaulError::new(110, "sort_compliance.net", "net value overflow"))?;

    Ok(ExecutedSort {
        prescribed,
        executed,
        leakage,
        prescribed_value_cents,
        executed_value_cents,
        total_leakage_cents,
        base_pay_cents,
        bonus_cost_cents,
        total_logger_pay_cents,
        net_after_logger_pay_cents,
    })
}

/// Compute the stump-to-ticket sort-ratio audit measurand for one load and contractor.
pub fn compute_sort_audit(
    contractor: impl Into<String>,
    load: impl Into<String>,
    focus_product: SortProductId,
    prescribed: &LotSplit,
    executed: &LotSplit,
    audit_present: bool,
) -> Result<SortAudit, HaulError> {
    let contractor = contractor.into();
    let load = load.into();
    if contractor.trim().is_empty() || load.trim().is_empty() {
        return Err(HaulError::new(
            110,
            "sort_compliance.audit",
            "contractor and load identifiers must be non-empty",
        ));
    }
    let p_total = prescribed.total_tons()?;
    let e_total = executed.total_tons()?;
    if p_total <= Ratio::ZERO || e_total <= Ratio::ZERO {
        return Err(HaulError::new(
            110,
            "sort_compliance.audit.total",
            "audit requires positive total tonnage",
        ));
    }
    let prescribed_ratio = ratio_div(prescribed.tons(&focus_product), p_total)?;
    let ticket_ratio = ratio_div(executed.tons(&focus_product), e_total)?;
    let ratio_shortfall = ratio_sub(prescribed_ratio, ticket_ratio)?;
    Ok(SortAudit {
        contractor,
        load,
        focus_product,
        prescribed_ratio,
        ticket_ratio,
        ratio_shortfall,
        audit_present,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cns() -> SortProductId {
        SortProductId::new("CNS").unwrap()
    }
    fn pulp() -> SortProductId {
        SortProductId::new("PULP").unwrap()
    }
    fn pole() -> SortProductId {
        SortProductId::new("POLE").unwrap()
    }
    fn saw() -> SortProductId {
        SortProductId::new("SAW").unwrap()
    }

    fn gemini_price_ladder() -> BTreeMap<SortProductId, i64> {
        BTreeMap::from([
            (cns(), 1_678),  // $16.78/t
            (pulp(), 518),   // $5.18/t ($11.60/t gap)
            (pole(), 6_500), // $65.00/t
            (saw(), 4_500),  // $45.00/t ($20.00/t gap)
        ])
    }

    #[test]
    fn pinned_known_answer_reproduces_to_the_exact_cent() {
        // 1,000 t total: 400 t prescribed CNS ($16.78/t), 600 t prescribed PULP ($5.18/t)
        let prescribed = LotSplit::new(BTreeMap::from([
            (cns(), Ratio::new(400, 1).unwrap()),
            (pulp(), Ratio::new(600, 1).unwrap()),
        ]))
        .unwrap();
        let prices = gemini_price_ladder();

        // Flat fee $13.50/t, compliance 0.5
        let flat = LoggerPayScheme::FlatPerTon {
            rate_cents_per_ton: 1_350,
        };
        let comp_05 = SortCompliance::new(
            "gemini-uncalibrated-v1",
            false,
            vec![LeakPair {
                prescribed: cns(),
                downgraded: pulp(),
                compliance: Ratio::new(1, 2).unwrap(),
            }],
        )
        .unwrap();
        let flat_res = evaluate_executed_sort(&prescribed, &prices, &flat, &comp_05).unwrap();
        assert_eq!(flat_res.executed.tons(&cns()), Ratio::new(200, 1).unwrap());
        assert_eq!(flat_res.executed.tons(&pulp()), Ratio::new(800, 1).unwrap());
        assert_eq!(flat_res.leakage[0].leaked_tons, Ratio::new(200, 1).unwrap());
        assert_eq!(flat_res.leakage[0].unit_gap_cents_per_ton, 1_160);
        assert_eq!(flat_res.total_leakage_cents, 232_000); // $2,320.00
        assert_eq!(flat_res.bonus_cost_cents, 0);

        // Tiered bonus $3.00/t on delivered CNS, compliance 0.9
        let tiered = LoggerPayScheme::TieredSortBonus {
            base_cents_per_ton: 1_350,
            bonus_by_product_cents_per_ton: BTreeMap::from([(cns(), 300)]),
        };
        let comp_09 = SortCompliance::new(
            "gemini-uncalibrated-v1",
            false,
            vec![LeakPair {
                prescribed: cns(),
                downgraded: pulp(),
                compliance: Ratio::new(9, 10).unwrap(),
            }],
        )
        .unwrap();
        let tiered_res = evaluate_executed_sort(&prescribed, &prices, &tiered, &comp_09).unwrap();
        assert_eq!(tiered_res.executed.tons(&cns()), Ratio::new(360, 1).unwrap());
        assert_eq!(tiered_res.executed.tons(&pulp()), Ratio::new(640, 1).unwrap());
        assert_eq!(tiered_res.leakage[0].leaked_tons, Ratio::new(40, 1).unwrap());
        assert_eq!(tiered_res.total_leakage_cents, 46_400); // $464.00
        assert_eq!(tiered_res.bonus_cost_cents, 108_000); // $1,080.00

        let cmp = BonusPayoffComparison::compare(&flat_res, &tiered_res);
        assert_eq!(cmp.recovered_leakage_cents, 185_600); // $1,856.00
        assert_eq!(cmp.incremental_bonus_cost_cents, 108_000); // $1,080.00
        assert_eq!(cmp.net_bonus_gain_cents, 77_600); // +$776.00
        assert!(cmp.bonus_pays);

        // Audit measurand on flat vs tiered
        let audit_flat =
            compute_sort_audit("C-01", "L-01", cns(), &prescribed, &flat_res.executed, false)
                .unwrap();
        assert_eq!(audit_flat.prescribed_ratio, Ratio::new(2, 5).unwrap());
        assert_eq!(audit_flat.ticket_ratio, Ratio::new(1, 5).unwrap());
        assert_eq!(audit_flat.ratio_shortfall, Ratio::new(1, 5).unwrap());
    }

    #[test]
    fn keyed_draws_are_deterministic_and_conserve_every_pair() {
        let mut stems = Vec::new();
        for idx in 0..100u64 {
            let prod = if idx < 40 {
                cns()
            } else if idx < 50 {
                pole()
            } else {
                pulp()
            };
            stems.push(PrescribedStem {
                stem_index: idx,
                product: prod,
                tons: Ratio::new(10, 1).unwrap(),
            });
        }
        let scheme = LoggerPayScheme::PayAsCutShare {
            share: Ratio::new(1, 4).unwrap(),
        };
        let comp = SortCompliance::new(
            "multi-pair-v1",
            true,
            vec![
                LeakPair {
                    prescribed: cns(),
                    downgraded: pulp(),
                    compliance: Ratio::new(3, 4).unwrap(),
                },
                LeakPair {
                    prescribed: pole(),
                    downgraded: saw(),
                    compliance: Ratio::new(9, 10).unwrap(),
                },
            ],
        )
        .unwrap();
        let prices = gemini_price_ladder();
        let seed = Digest32([0x77; 32]);
        let run1 =
            draw_executed_sort_keyed(seed, "STAND-A", &stems, &prices, &scheme, &comp).unwrap();
        let run2 =
            draw_executed_sort_keyed(seed, "STAND-A", &stems, &prices, &scheme, &comp).unwrap();
        assert_eq!(run1, run2, "keyed compliance draw must be deterministic");
        assert_eq!(
            run1.prescribed.total_tons().unwrap(),
            run1.executed.total_tons().unwrap()
        );
        for line in &run1.leakage {
            assert_eq!(
                ratio_add(line.executed_tons, line.leaked_tons).unwrap(),
                line.prescribed_tons
            );
        }
    }

    #[test]
    fn compliance_domain_and_scheme_boundaries_refuse() {
        assert!(
            SortCompliance::new(
                "bad",
                false,
                vec![LeakPair {
                    prescribed: cns(),
                    downgraded: pulp(),
                    compliance: Ratio::new(11, 10).unwrap(),
                }],
            )
            .is_err()
        );
        assert!(
            SortCompliance::new(
                "dup",
                false,
                vec![
                    LeakPair {
                        prescribed: cns(),
                        downgraded: pulp(),
                        compliance: Ratio::new(1, 2).unwrap(),
                    },
                    LeakPair {
                        prescribed: cns(),
                        downgraded: saw(),
                        compliance: Ratio::new(1, 2).unwrap(),
                    },
                ],
            )
            .is_err()
        );
        assert!(
            LoggerPayScheme::FlatPerTon {
                rate_cents_per_ton: -1,
            }
            .validate()
            .is_err()
        );
    }
}
