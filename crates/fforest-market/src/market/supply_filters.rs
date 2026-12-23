#![forbid(unsafe_code)]
//! §19.3 deliverable-supply filters: FIA paper inventory to basket-deliverable supply
//! (`ff-wp-06-fyq.2`).
//!
//! Never admits raw FIA standing volume as deliverable supply. Applies four ordered
//! multiplicative haircut filters (`Willingness`, `SetAside`, `SeasonalOperability`,
//! `DiameterForm`) followed last by `Capacity` applied strictly as a minimum, propagating
//! [`EvidenceClass`] monotonically through `fforest_claim::claim::evidence::meet` so any
//! `[U]` (`ModelledUncalibrated`) or weaker filter caps the waterfall's evidence class.

use super::MarketError;
use fforest_claim::claim::evidence::meet;
use fforest_core::refusal;
use fforest_core::units::{EvidenceClass, Ratio};

/// Canonical filter stages translating FIA paper volume into basket-deliverable supply.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum FilterKind {
    Willingness,
    SetAside,
    SeasonalOperability,
    DiameterForm,
    Capacity,
}

impl FilterKind {
    /// Exact canonical order: four multiplicative haircuts, then capacity as a minimum last.
    pub const CANONICAL_ORDER: [Self; 5] = [
        Self::Willingness,
        Self::SetAside,
        Self::SeasonalOperability,
        Self::DiameterForm,
        Self::Capacity,
    ];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Willingness => "willingness",
            Self::SetAside => "set_aside",
            Self::SeasonalOperability => "seasonal_operability",
            Self::DiameterForm => "diameter_form",
            Self::Capacity => "capacity",
        }
    }
}

/// Exact scalar factor or inclusive `[lo, hi]` scenario interval for a supply filter.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RatioOrRange {
    Exact(Ratio),
    Range { lo: Ratio, hi: Ratio },
}

impl RatioOrRange {
    #[must_use]
    pub const fn bounds(self) -> (Ratio, Ratio) {
        match self {
            Self::Exact(r) => (r, r),
            Self::Range { lo, hi } => (lo, hi),
        }
    }

    fn validate_haircut(self, kind: FilterKind) -> Result<(), MarketError> {
        let (lo, hi) = self.bounds();
        if lo < Ratio::ZERO || hi > Ratio::ONE || lo > hi {
            return Err(MarketError::at(
                refusal::code(110),
                "market.supply_filters.haircut_bounds",
                format!(
                    "haircut filter `{}` requires 0 <= lo <= hi <= 1",
                    kind.as_str()
                ),
            ));
        }
        Ok(())
    }

    fn validate_capacity(self) -> Result<(), MarketError> {
        let (lo, hi) = self.bounds();
        if lo < Ratio::ZERO || lo > hi {
            return Err(MarketError::at(
                refusal::code(110),
                "market.supply_filters.capacity_bounds",
                "capacity filter requires 0 <= lo <= hi",
            ));
        }
        Ok(())
    }
}

/// One ordered supply filter step carrying its factor (or capacity ceiling) and evidence class.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SupplyFilter {
    pub kind: FilterKind,
    pub factor: RatioOrRange,
    pub evidence: EvidenceClass,
}

/// Audited record for one stage of a [`SupplyWaterfall`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WaterfallStep {
    pub kind: FilterKind,
    pub input_lo: Ratio,
    pub input_hi: Ratio,
    pub output_lo: Ratio,
    pub output_hi: Ratio,
    pub step_evidence: EvidenceClass,
    pub cumulative_evidence: EvidenceClass,
    pub binding: bool,
}

/// Complete FIA-to-deliverable supply waterfall with propagated evidence class and binding stage.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SupplyWaterfall {
    pub basket: String,
    pub product: String,
    pub season: String,
    pub raw_fia_tons: Ratio,
    pub pre_capacity_lo: Ratio,
    pub pre_capacity_hi: Ratio,
    pub deliverable_lo: Ratio,
    pub deliverable_hi: Ratio,
    pub evidence: EvidenceClass,
    pub binding: FilterKind,
    pub steps: Vec<WaterfallStep>,
}

fn r_mul(a: Ratio, b: Ratio) -> Result<Ratio, MarketError> {
    a.checked_mul(b).ok_or_else(|| {
        MarketError::at(
            refusal::code(110),
            "market.supply_filters.mul",
            "rational multiplication overflow",
        )
    })
}

fn r_sub(a: Ratio, b: Ratio) -> Result<Ratio, MarketError> {
    a.checked_sub(b).ok_or_else(|| {
        MarketError::at(
            refusal::code(110),
            "market.supply_filters.sub",
            "rational subtraction overflow",
        )
    })
}

/// Explicitly refuse raw FIA standing volume offered directly as basket-deliverable supply.
pub fn reject_raw_fia_as_supply(raw_fia_tons: Ratio) -> Result<SupplyWaterfall, MarketError> {
    Err(MarketError::at(
        refusal::code(210),
        "market.supply_filters.raw_fia_refused",
        format!(
            "raw FIA paper inventory ({}/{} t) cannot be used directly as deliverable supply; apply all five ordered supply filters",
            raw_fia_tons.num(),
            raw_fia_tons.den()
        ),
    ))
}

/// Derive basket-deliverable supply by applying all five supply filters in strict canonical order:
/// 1. `Willingness` (haircut in `[0, 1]`)
/// 2. `SetAside` (haircut in `[0, 1]`)
/// 3. `SeasonalOperability` (haircut in `[0, 1]`)
/// 4. `DiameterForm` (haircut in `[0, 1]`)
/// 5. `Capacity` (absolute tonnage ceiling applied LAST as `min(running, capacity)`)
///
/// Refuses raw FIA volume (empty or incomplete filters), out-of-order filters, or invalid bounds.
pub fn compute_supply_waterfall(
    basket: impl Into<String>,
    product: impl Into<String>,
    season: impl Into<String>,
    raw_fia_tons: Ratio,
    raw_fia_evidence: EvidenceClass,
    filters: &[SupplyFilter],
) -> Result<SupplyWaterfall, MarketError> {
    let basket = basket.into();
    let product = product.into();
    let season = season.into();
    if basket.trim().is_empty() || product.trim().is_empty() || season.trim().is_empty() {
        return Err(MarketError::at(
            refusal::code(110),
            "market.supply_filters.scope",
            "basket, product, and season must be non-empty",
        ));
    }
    if raw_fia_tons <= Ratio::ZERO {
        return Err(MarketError::at(
            refusal::code(110),
            "market.supply_filters.raw_fia",
            "raw FIA volume must be positive",
        ));
    }
    if filters.is_empty() {
        return reject_raw_fia_as_supply(raw_fia_tons);
    }
    if filters.len() != FilterKind::CANONICAL_ORDER.len() {
        return Err(MarketError::at(
            refusal::code(210),
            "market.supply_filters.incomplete",
            format!(
                "deliverable supply requires all 5 canonical filters, got {}",
                filters.len()
            ),
        ));
    }
    for (idx, (&want, got)) in FilterKind::CANONICAL_ORDER
        .iter()
        .zip(filters.iter())
        .enumerate()
    {
        if got.kind != want {
            return Err(MarketError::at(
                refusal::code(110),
                "market.supply_filters.order",
                format!(
                    "filter[{idx}] must be `{}`, got `{}` (capacity must be applied last as a minimum)",
                    want.as_str(),
                    got.kind.as_str()
                ),
            ));
        }
    }

    let mut cur_lo = raw_fia_tons;
    let mut cur_hi = raw_fia_tons;
    let mut cur_ev = raw_fia_evidence;
    let mut steps = Vec::with_capacity(5);
    let mut largest_haircut_drop = Ratio::ZERO;
    let mut largest_haircut_kind = FilterKind::Willingness;

    // Apply the 4 ordered multiplicative haircuts.
    for filter in &filters[..4] {
        filter.factor.validate_haircut(filter.kind)?;
        let (f_lo, f_hi) = filter.factor.bounds();
        let next_lo = r_mul(cur_lo, f_lo)?;
        let next_hi = r_mul(cur_hi, f_hi)?;
        let drop_hi = r_sub(cur_hi, next_hi)?;
        if drop_hi > largest_haircut_drop {
            largest_haircut_drop = drop_hi;
            largest_haircut_kind = filter.kind;
        }
        cur_ev = meet(&cur_ev, &filter.evidence);
        steps.push(WaterfallStep {
            kind: filter.kind,
            input_lo: cur_lo,
            input_hi: cur_hi,
            output_lo: next_lo,
            output_hi: next_hi,
            step_evidence: filter.evidence.clone(),
            cumulative_evidence: cur_ev.clone(),
            binding: false,
        });
        cur_lo = next_lo;
        cur_hi = next_hi;
    }

    let pre_capacity_lo = cur_lo;
    let pre_capacity_hi = cur_hi;

    // Apply Capacity LAST strictly as a minimum (never a multiplicative haircut).
    let cap_filter = &filters[4];
    cap_filter.factor.validate_capacity()?;
    let (cap_lo, cap_hi) = cap_filter.factor.bounds();
    let deliv_lo = cur_lo.min(cap_lo);
    let deliv_hi = cur_hi.min(cap_hi);
    let capacity_binds = cap_hi < cur_hi || cap_lo < cur_lo;
    cur_ev = meet(&cur_ev, &cap_filter.evidence);

    steps.push(WaterfallStep {
        kind: FilterKind::Capacity,
        input_lo: cur_lo,
        input_hi: cur_hi,
        output_lo: deliv_lo,
        output_hi: deliv_hi,
        step_evidence: cap_filter.evidence.clone(),
        cumulative_evidence: cur_ev.clone(),
        binding: capacity_binds,
    });

    let binding = if capacity_binds {
        FilterKind::Capacity
    } else {
        for s in &mut steps {
            if s.kind == largest_haircut_kind {
                s.binding = true;
            }
        }
        largest_haircut_kind
    };

    Ok(SupplyWaterfall {
        basket,
        product,
        season,
        raw_fia_tons,
        pre_capacity_lo,
        pre_capacity_hi,
        deliverable_lo: deliv_lo,
        deliverable_hi: deliv_hi,
        evidence: cur_ev,
        binding,
        steps,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pinned_filters(ev_willing: EvidenceClass) -> Vec<SupplyFilter> {
        vec![
            SupplyFilter {
                kind: FilterKind::Willingness,
                factor: RatioOrRange::Exact(Ratio::new(7, 10).unwrap()),
                evidence: ev_willing,
            },
            SupplyFilter {
                kind: FilterKind::SetAside,
                factor: RatioOrRange::Exact(Ratio::new(9, 10).unwrap()),
                evidence: EvidenceClass::Measured,
            },
            SupplyFilter {
                kind: FilterKind::SeasonalOperability,
                factor: RatioOrRange::Exact(Ratio::new(85, 100).unwrap()),
                evidence: EvidenceClass::Measured,
            },
            SupplyFilter {
                kind: FilterKind::DiameterForm,
                factor: RatioOrRange::Exact(Ratio::new(95, 100).unwrap()),
                evidence: EvidenceClass::Measured,
            },
            SupplyFilter {
                kind: FilterKind::Capacity,
                factor: RatioOrRange::Exact(Ratio::new(450_000, 1).unwrap()),
                evidence: EvidenceClass::Measured,
            },
        ]
    }

    #[test]
    fn pinned_known_answer_reproduces_508725_pre_capacity_and_450000_deliverable() {
        let wf = compute_supply_waterfall(
            "SABINE-PINE-01",
            "CNS",
            "WINTER",
            Ratio::new(1_000_000, 1).unwrap(),
            EvidenceClass::Measured,
            &pinned_filters(EvidenceClass::ModelledUncalibrated),
        )
        .unwrap();

        assert_eq!(wf.steps[0].output_hi, Ratio::new(700_000, 1).unwrap());
        assert_eq!(wf.steps[1].output_hi, Ratio::new(630_000, 1).unwrap());
        assert_eq!(wf.steps[2].output_hi, Ratio::new(535_500, 1).unwrap());
        assert_eq!(wf.steps[3].output_hi, Ratio::new(508_725, 1).unwrap());
        assert_eq!(wf.pre_capacity_hi, Ratio::new(508_725, 1).unwrap());
        assert_eq!(wf.deliverable_lo, Ratio::new(450_000, 1).unwrap());
        assert_eq!(wf.deliverable_hi, Ratio::new(450_000, 1).unwrap());
        assert_eq!(wf.binding, FilterKind::Capacity);
        assert!(wf.steps[4].binding);
        // One [U] (ModelledUncalibrated) filter caps the entire waterfall to ModelledUncalibrated!
        assert_eq!(wf.evidence, EvidenceClass::ModelledUncalibrated);
    }

    #[test]
    fn canonical_order_enforced_and_raw_fia_refused() {
        // Raw FIA with empty filter list refuses 210
        let err = compute_supply_waterfall(
            "SABINE",
            "CNS",
            "WINTER",
            Ratio::new(1_000_000, 1).unwrap(),
            EvidenceClass::Measured,
            &[],
        )
        .unwrap_err();
        assert_eq!(err.code(), Some(refusal::code(210)));

        // Swapping Capacity ahead of DiameterForm refuses 110
        let mut bad = pinned_filters(EvidenceClass::Measured);
        bad.swap(3, 4);
        let err_order = compute_supply_waterfall(
            "SABINE",
            "CNS",
            "WINTER",
            Ratio::new(1_000_000, 1).unwrap(),
            EvidenceClass::Measured,
            &bad,
        )
        .unwrap_err();
        assert_eq!(err_order.code(), Some(refusal::code(110)));
    }

    #[test]
    fn evidence_propagation_degrades_on_single_uncalibrated_or_assumed_filter() {
        let wf_m = compute_supply_waterfall(
            "SABINE",
            "CNS",
            "SUMMER",
            Ratio::new(1_000_000, 1).unwrap(),
            EvidenceClass::Measured,
            &pinned_filters(EvidenceClass::Measured),
        )
        .unwrap();
        assert_eq!(wf_m.evidence, EvidenceClass::Measured);

        let wf_u = compute_supply_waterfall(
            "SABINE",
            "CNS",
            "SUMMER",
            Ratio::new(1_000_000, 1).unwrap(),
            EvidenceClass::Measured,
            &pinned_filters(EvidenceClass::ModelledUncalibrated),
        )
        .unwrap();
        assert_eq!(wf_u.evidence, EvidenceClass::ModelledUncalibrated);

        let wf_a = compute_supply_waterfall(
            "SABINE",
            "CNS",
            "SUMMER",
            Ratio::new(1_000_000, 1).unwrap(),
            EvidenceClass::Measured,
            &pinned_filters(EvidenceClass::Assumed),
        )
        .unwrap();
        assert_eq!(wf_a.evidence, EvidenceClass::Assumed);
    }
}
