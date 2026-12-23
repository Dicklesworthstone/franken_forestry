#![forbid(unsafe_code)]
//! Pure K2 integration tests for `ff-wp-06-fyq.2` (§19.3 deliverable-supply filters).

use fforest_core::refusal;
use fforest_core::units::{EvidenceClass, Ratio};
use fforest_market::market::supply_filters::{
    FilterKind, RatioOrRange, SupplyFilter, compute_supply_waterfall, reject_raw_fia_as_supply,
};

#[test]
fn gemini_known_answer_range_and_non_binding_capacity() {
    // 1. Pinned exact known answer: 1,000,000 -> 700,000 -> 630,000 -> 535,500 -> 508,725 -> min(450,000) = 450,000
    let filters = vec![
        SupplyFilter {
            kind: FilterKind::Willingness,
            factor: RatioOrRange::Exact(Ratio::new(7, 10).unwrap()),
            evidence: EvidenceClass::ModelledUncalibrated,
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
    ];
    let wf = compute_supply_waterfall(
        "SABINE-PINE-01",
        "CNS",
        "WINTER",
        Ratio::new(1_000_000, 1).unwrap(),
        EvidenceClass::Measured,
        &filters,
    )
    .unwrap();
    assert_eq!(wf.pre_capacity_lo, Ratio::new(508_725, 1).unwrap());
    assert_eq!(wf.pre_capacity_hi, Ratio::new(508_725, 1).unwrap());
    assert_eq!(wf.deliverable_lo, Ratio::new(450_000, 1).unwrap());
    assert_eq!(wf.deliverable_hi, Ratio::new(450_000, 1).unwrap());
    assert_eq!(wf.binding, FilterKind::Capacity);
    assert_eq!(wf.evidence, EvidenceClass::ModelledUncalibrated);

    // 2. When capacity is non-binding (600,000 t > 508,725 t), Willingness (300,000 t drop) binds!
    let mut non_binding = filters.clone();
    non_binding[4].factor = RatioOrRange::Exact(Ratio::new(600_000, 1).unwrap());
    let wf2 = compute_supply_waterfall(
        "SABINE-PINE-01",
        "CNS",
        "SUMMER",
        Ratio::new(1_000_000, 1).unwrap(),
        EvidenceClass::Measured,
        &non_binding,
    )
    .unwrap();
    assert_eq!(wf2.deliverable_hi, Ratio::new(508_725, 1).unwrap());
    assert_eq!(wf2.binding, FilterKind::Willingness);

    // 3. Interval range filter preserves exact [lo, hi] bounds through capacity min
    let mut range_filters = filters;
    range_filters[1].factor = RatioOrRange::Range {
        lo: Ratio::new(88, 100).unwrap(),
        hi: Ratio::new(92, 100).unwrap(),
    };
    let wf3 = compute_supply_waterfall(
        "SABINE-PINE-01",
        "CNS",
        "WINTER",
        Ratio::new(1_000_000, 1).unwrap(),
        EvidenceClass::Measured,
        &range_filters,
    )
    .unwrap();
    assert!(wf3.pre_capacity_lo < wf3.pre_capacity_hi);
    assert_eq!(wf3.deliverable_lo, Ratio::new(450_000, 1).unwrap());
    assert_eq!(wf3.deliverable_hi, Ratio::new(450_000, 1).unwrap());

    // 4. Direct raw FIA refusal
    let err = reject_raw_fia_as_supply(Ratio::new(1_000_000, 1).unwrap()).unwrap_err();
    assert_eq!(err.code(), Some(refusal::code(210)));
}
