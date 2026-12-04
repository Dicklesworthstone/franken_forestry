//! Property and metamorphic tests for `fforest-claim::robust` (BD-654, ADR-CLAIM-10).
//!
//! Uses lifted Philox4x32-10 (`fforest_core::lift::philox::philox4x32_10`) with
//! fixed deterministic seeds.

use std::collections::BTreeMap;

use fforest_core::ids::{ClaimId, ClaimRef, Digest32, LandbaseId, StandId, TenantId, WorldKind};
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::time::{ForestTime, TimeInterval};
use fforest_core::units::{BasisSet, ExactQty, MeasUnit, Ratio};

use super::*;
use crate::claim::interval::{IntervalMetadata, IntervalScope};
use crate::claim::support::{SpatialSupport, Support, TemporalSupport};

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn r(n: i64, den: i64) -> Ratio {
    Ratio::new(n, den).unwrap()
}

fn qty(m: i128) -> ExactQty {
    ExactQty::new(m, 0, MeasUnit(21))
}

fn meta() -> IntervalMetadata {
    let t0 = ForestTime::from_micros(1_700_000_000_000_000);
    let t1 = ForestTime::from_micros(1_700_086_400_000_000);
    IntervalMetadata {
        target: d(0xc1),
        population: d(0xc2),
        horizon: TimeInterval::new(t0, t1).unwrap(),
        conditioning: d(0xc3),
        method: d(0xc4),
        scope: IntervalScope::Marginal,
    }
}

fn make_term(id_byte: u8, coef: Ratio) -> AffineTerm {
    let t0 = ForestTime::from_micros(1_700_000_000_000_000);
    let t1 = ForestTime::from_micros(1_700_086_400_000_000);
    AffineTerm {
        dep: d(id_byte),
        claim_id: ClaimId(d(id_byte)),
        realization: d(0x50),
        coef,
        unit: MeasUnit(21),
        bases: BasisSet::new(),
        world: WorldKind::Real {
            tenant: TenantId::new("tenant-a").unwrap(),
        },
        support: Support {
            space: SpatialSupport::Stand(StandId::new("ST-1").unwrap()),
            time: TemporalSupport::Instant(t0),
            landbase: Some(LandbaseId(d(0x21))),
            cluster: None,
        },
        timing: TimeInterval::new(t0, t1).unwrap(),
        expression_id: d(0x01),
    }
}

fn req(a_byte: u8, b_byte: u8) -> ContrastRequest {
    ContrastRequest {
        decision: d(0xa0),
        a: ClaimRef {
            id: ClaimId(d(a_byte)),
            assessment: Some(d(0xa2)),
        },
        b: ClaimRef {
            id: ClaimId(d(b_byte)),
            assessment: Some(d(0xb2)),
        },
        threshold: Ratio::ZERO,
        interval_metadata: meta(),
    }
}

#[test]
fn adding_shared_provenance_term_preserves_contrast() {
    for case in 0_u32..256 {
        let w = philox4x32_10([case, 0, 1, 0x6540], [0xdead_beef, 0x1234_5678]);
        let ca = ((w[0] % 41) as i128) - 20;
        let cb = ((w[1] % 41) as i128) - 20;
        let cu = ((w[2] % 11) as i64) - 5;
        let shared_c = ((w[3] % 15) as i64) - 7;
        let shared_delta = ((w[0] >> 8) % 21) as i128 - 10;

        let a = AffineTotal::new(qty(ca), vec![make_term(0x11, r(cu, 2))]);
        let b = AffineTotal::new(qty(cb), vec![]);

        let shared_term = make_term(0x44, r(shared_c, 3));
        let a_plus = add_term_to_total(&a, qty(shared_delta), shared_term.clone()).unwrap();
        let b_plus = add_term_to_total(&b, qty(shared_delta), shared_term).unwrap();

        let norm1 = normalize_contrast(&a, &b).unwrap();
        let norm2 = normalize_contrast(&a_plus, &b_plus).unwrap();
        assert_eq!(norm1.expression, norm2.expression);

        let mut bounds = BTreeMap::new();
        bounds.insert(d(0x11), ExactBoxInterval::new(qty(-2), qty(3)).unwrap());
        let dom = JointBoxDomain::new(bounds).unwrap();
        let rq = req(0xa1, 0xb1);
        let o1 = bound_contrast(&rq, &norm1.expression, &dom, true, true).unwrap();
        let o2 = bound_contrast(&rq, &norm2.expression, &dom, true, true).unwrap();
        assert_eq!(o1, o2);
    }
}

#[test]
fn swapping_a_and_b_negates_contrast_and_keeps_certification() {
    for case in 0_u32..256 {
        let w = philox4x32_10([case, 1, 2, 0x6540], [0x1111_2222, 0x3333_4444]);
        let ca = ((w[0] % 51) as i128) - 25;
        let cb = ((w[1] % 51) as i128) - 25;
        let c1 = ((w[2] % 9) as i64) - 4;
        let c2 = ((w[3] % 9) as i64) - 4;

        let a = AffineTotal::new(qty(ca), vec![make_term(0x11, r(c1, 2))]);
        let b = AffineTotal::new(qty(cb), vec![make_term(0x22, r(c2, 2))]);

        let norm_ab = normalize_contrast(&a, &b).unwrap();
        let norm_ba = normalize_contrast(&b, &a).unwrap();

        let mut bounds = BTreeMap::new();
        bounds.insert(d(0x11), ExactBoxInterval::new(qty(-3), qty(4)).unwrap());
        bounds.insert(d(0x22), ExactBoxInterval::new(qty(-2), qty(5)).unwrap());
        let dom = JointBoxDomain::new(bounds).unwrap();

        let o_ab = bound_contrast(&req(0xa1, 0xb1), &norm_ab.expression, &dom, true, true).unwrap();
        let o_ba = bound_contrast(&req(0xb1, 0xa1), &norm_ba.expression, &dom, true, true).unwrap();

        match (o_ab, o_ba) {
            (
                RobustnessOutcome::Certified {
                    preferred: p1,
                    checked_proof: pr1,
                    ..
                },
                RobustnessOutcome::Certified {
                    preferred: p2,
                    checked_proof: pr2,
                    ..
                },
            ) => {
                assert_ne!(p1, p2, "swapping a and b must flip Preferred::A <-> Preferred::B");
                assert_eq!(pr2.lower, pr1.upper.checked_neg().unwrap());
                assert_eq!(pr2.upper, pr1.lower.checked_neg().unwrap());
            }
            (
                RobustnessOutcome::Indeterminate {
                    enclosure: Some((l1, u1)),
                    ..
                },
                RobustnessOutcome::Indeterminate {
                    enclosure: Some((l2, u2)),
                    ..
                },
            ) => {
                assert_eq!(l2, u1.checked_neg().unwrap());
                assert_eq!(u2, l1.checked_neg().unwrap());
            }
            (x, y) => panic!("certification status diverged on swap: {x:?} vs {y:?}"),
        }
    }
}

#[test]
fn random_affine_box_bounds_agree_with_corners_and_interior() {
    for case in 0_u32..256 {
        let w0 = philox4x32_10([case, 2, 0, 0x6540], [0x5555_6666, 0x7777_8888]);
        let w1 = philox4x32_10([case, 2, 1, 0x6540], [0x5555_6666, 0x7777_8888]);
        let constant = ((w0[0] % 41) as i128) - 20;
        let deps = [d(0x11), d(0x22), d(0x33)];
        let mut terms = Vec::new();
        let mut bounds = BTreeMap::new();
        let mut intervals = [(0_i128, 0_i128); 3];

        for i in 0..3 {
            let coef_num = ((w0[i + 1] % 11) as i64) - 5;
            let lo = ((w1[i] % 11) as i128) - 5;
            let span = ((w1[i] >> 8) % 6) as i128;
            let hi = lo + span;
            intervals[i] = (lo, hi);
            if coef_num != 0 {
                terms.push(ExpressionTerm {
                    coef: r(coef_num, 2),
                    dep: deps[i],
                });
                bounds.insert(deps[i], ExactBoxInterval::new(qty(lo), qty(hi)).unwrap());
            }
        }
        let expr = NormalizedExpression {
            constant: qty(constant),
            terms,
        };
        let dom = JointBoxDomain::new(bounds).unwrap();
        let out = bound_contrast(&req(0xa1, 0xb1), &expr, &dom, true, true).unwrap();

        // Enumerate all 8 corners + 8 deterministic interior points (midpoints / quarters).
        let mut exact_min: Option<Ratio> = None;
        let mut exact_max: Option<Ratio> = None;
        for mask in 0_usize..8 {
            let mut pt = BTreeMap::new();
            for i in 0..3 {
                let (lo, hi) = intervals[i];
                let val = if (mask >> i) & 1 == 0 { lo } else { hi };
                pt.insert(deps[i], qty(val));
            }
            let v = expr.eval_point_exact(&pt).unwrap();
            exact_min = Some(exact_min.map_or(v, |m| m.min(v)));
            exact_max = Some(exact_max.map_or(v, |m| m.max(v)));
        }
        let lo_c = exact_min.unwrap();
        let hi_c = exact_max.unwrap();

        // Check interior points with scale=1 (e.g., midpoints).
        for step in 0_u32..8 {
            let wi = philox4x32_10([case, 3, step, 0x6540], [0x9999_aaaa, 0xbbbb_cccc]);
            let mut pt = BTreeMap::new();
            for i in 0..3 {
                let (lo, hi) = intervals[i];
                let frac = (wi[i] % 11) as i128; // 0..=10 tenths
                let scaled = lo * 10 + (hi - lo) * frac;
                pt.insert(deps[i], ExactQty::new(scaled, 1, MeasUnit(21)));
            }
            let v = expr.eval_point_exact(&pt).unwrap();
            assert!(v >= lo_c && v <= hi_c);
        }

        match out {
            RobustnessOutcome::Certified {
                preferred,
                checked_proof,
                ..
            } => {
                assert_eq!(checked_proof.lower, lo_c);
                assert_eq!(checked_proof.upper, hi_c);
                match preferred {
                    Preferred::A => assert!(lo_c > Ratio::ZERO),
                    Preferred::B => assert!(hi_c < Ratio::ZERO),
                }
            }
            RobustnessOutcome::Indeterminate {
                enclosure: Some((lo, hi)),
                ..
            } => {
                assert_eq!(lo, lo_c);
                assert_eq!(hi, hi_c);
                assert!(lo <= Ratio::ZERO && hi >= Ratio::ZERO);
            }
            other => panic!("unexpected outcome {other:?}"),
        }
    }
}

#[test]
fn splitting_box_never_falsely_certifies_indeterminate() {
    for case in 0_u32..128 {
        let w = philox4x32_10([case, 4, 0, 0x6540], [0xabcd_ef01, 0x2345_6789]);
        let constant = ((w[0] % 11) as i128) - 5;
        let c1 = ((w[1] % 7) as i64) - 3;
        let c2 = ((w[2] % 7) as i64) - 3;
        if c1 == 0 && c2 == 0 {
            continue;
        }
        let mut terms = Vec::new();
        let mut bounds = BTreeMap::new();
        if c1 != 0 {
            terms.push(ExpressionTerm {
                coef: r(c1, 1),
                dep: d(0x11),
            });
            bounds.insert(d(0x11), ExactBoxInterval::new(qty(0), qty(2)).unwrap());
        }
        if c2 != 0 {
            terms.push(ExpressionTerm {
                coef: r(c2, 1),
                dep: d(0x22),
            });
            bounds.insert(d(0x22), ExactBoxInterval::new(qty(0), qty(2)).unwrap());
        }
        let expr = NormalizedExpression {
            constant: qty(constant),
            terms,
        };
        let whole = JointBoxDomain::new(bounds.clone()).unwrap();
        let rq = req(0xa1, 0xb1);
        let whole_out = bound_contrast(&rq, &expr, &whole, true, true).unwrap();

        // Split [0, 2] along axis 0x11 (if present) or 0x22 into [0, 1] and [1, 2].
        let split_dep = if c1 != 0 { d(0x11) } else { d(0x22) };
        let mut b_left = bounds.clone();
        b_left.insert(split_dep, ExactBoxInterval::new(qty(0), qty(1)).unwrap());
        let mut b_right = bounds;
        b_right.insert(split_dep, ExactBoxInterval::new(qty(1), qty(2)).unwrap());
        let cover = vec![
            CoverBox {
                domain: JointBoxDomain::new(b_left).unwrap(),
                a_feasible: true,
                b_feasible: true,
            },
            CoverBox {
                domain: JointBoxDomain::new(b_right).unwrap(),
                a_feasible: true,
                b_feasible: true,
            },
        ];
        let split_out = bound_contrast_over_boxes(&rq, &expr, &cover).unwrap();

        if matches!(whole_out, RobustnessOutcome::Indeterminate { .. }) {
            assert!(
                matches!(split_out, RobustnessOutcome::Indeterminate { .. }),
                "splitting an Indeterminate box must NEVER turn it into Certified"
            );
        }
    }
}
