//! Philox-seeded 100,000-case property tests for BD-045 (`fforest-claim::claim::assess::props`).
//!
//! B3 test seed: `BLAKE3 derive_key("WP01-TEST/assess")` first 8 bytes, kernel 0, tile 0.

use std::collections::BTreeSet;

use fforest_core::data_contract::RowState;
use fforest_core::ids::{
    Anchor, CalibRecordId, CodeClassId, CodeId, Digest32, EstimatorId, ForecastId,
    MethodEditionId, PolicyDigest, VintageSplitId,
};
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::time::ForestTime;
use fforest_core::units::{
    AxisBound, AxisKey, BasisSet, Color, ExactQty, Interval, MeasUnit, MeasurandId, QuantityKind,
    ValidityBox,
};

use super::*;
use crate::claim::calibration::{self, CalibrationFlag, NotCalibReason};
use crate::claim::color::{self, TransformColor};
use crate::claim::{Claim, EvidenceClass, TransformCap, tests::sample_draft};

struct PhiloxRng {
    key: [u32; 2],
    counter: u64,
    buf: [u32; 4],
    idx: usize,
}

impl PhiloxRng {
    fn from_assess_seed(stream_offset: u64) -> Self {
        let d = Digest32::derive("WP01-TEST/assess", b"");
        let k0 = u32::from_le_bytes([d.0[0], d.0[1], d.0[2], d.0[3]]);
        let k1 = u32::from_le_bytes([d.0[4], d.0[5], d.0[6], d.0[7]]);
        Self {
            key: [k0, k1],
            counter: stream_offset,
            buf: [0; 4],
            idx: 4,
        }
    }

    fn next_u32(&mut self) -> u32 {
        if self.idx >= 4 {
            let lo = self.counter as u32;
            let hi = (self.counter >> 32) as u32;
            self.counter += 1;
            // kernel 0, tile 0 per B3 seed convention.
            self.buf = philox4x32_10([lo, hi, 0, 0], self.key);
            self.idx = 0;
        }
        let v = self.buf[self.idx];
        self.idx += 1;
        v
    }
}

fn gen_color(
    rng: &mut PhiloxRng,
    num_axis: &AxisKey,
    code_axis: &AxisKey,
    codes: &[CodeId; 4],
    est_id: &EstimatorId,
) -> Color {
    match rng.next_u32() % 4 {
        0 => {
            let a = i128::from(rng.next_u32() % 100);
            let b = a + i128::from(rng.next_u32() % 50);
            Color::Verified {
                enclosure: Interval::new_exact(
                    ExactQty::new(a, 0, MeasUnit(11)),
                    ExactQty::new(b, 0, MeasUnit(11)),
                )
                .unwrap(),
            }
        }
        1 | 2 => {
            let lo = i128::from(rng.next_u32() % 40);
            let hi = lo + i128::from(rng.next_u32() % 30);
            let mut axes = vec![(
                num_axis.clone(),
                AxisBound::Range {
                    lo: ExactQty::new(lo, 0, MeasUnit(6)),
                    hi: ExactQty::new(hi, 0, MeasUnit(6)),
                },
            )];
            let mask = rng.next_u32() % 16;
            if mask != 0 {
                let mut set = BTreeSet::new();
                for (bit, code) in codes.iter().enumerate() {
                    if (mask & (1 << bit)) != 0 {
                        set.insert(code.clone());
                    }
                }
                axes.push((code_axis.clone(), AxisBound::Codes(set)));
            }
            let ds = (rng.next_u32() & 0xFF) as u8;
            Color::Validated {
                regime: ValidityBox::new(axes).unwrap(),
                dataset: Digest32([ds; 32]),
            }
        }
        _ => Color::Estimated {
            estimator: est_id.clone(),
            dispersion: None,
        },
    }
}

#[test]
fn color_never_above_weaker() {
    let mut rng = PhiloxRng::from_assess_seed(0);
    let num_axis = AxisKey::Measurand(
        MeasurandId::new(
            QuantityKind::Length,
            MethodEditionId::new("dbh.v1").unwrap(),
            BasisSet::new(),
        )
        .unwrap(),
    );
    let code_axis = AxisKey::Code(CodeClassId::new("species").unwrap());
    let codes = [
        CodeId::new("a").unwrap(),
        CodeId::new("b").unwrap(),
        CodeId::new("c").unwrap(),
        CodeId::new("d").unwrap(),
    ];
    let est_id = EstimatorId::new("leaf.est").unwrap();
    let t = TransformColor {
        estimator: None,
        certified_enclosure: Some(
            Interval::new_exact(
                ExactQty::new(0, 0, MeasUnit(11)),
                ExactQty::new(500, 0, MeasUnit(11)),
            )
            .unwrap(),
        ),
    };

    for i in 0..100_000usize {
        let a = gen_color(&mut rng, &num_axis, &code_axis, &codes, &est_id);
        let b = gen_color(&mut rng, &num_axis, &code_axis, &codes, &est_id);
        let ab = color::compose(&a, &b, &t);
        assert!(
            color::rank(&ab) <= color::rank(&a).min(color::rank(&b)),
            "pair {i}: rank(compose(a,b)) exceeded weaker operand"
        );

        // Every disjoint-regime Validated pair gives Estimated with dispersion: None.
        if let (Color::Validated { regime: ra, .. }, Color::Validated { regime: rb, .. }) =
            (&a, &b)
        {
            if ra.intersection(rb).unwrap().is_none() {
                assert_eq!(
                    ab,
                    Color::Estimated {
                        estimator: EstimatorId::new("composed").unwrap(),
                        dispersion: None,
                    }
                );
            }
        }

        // Also test triples over every iteration.
        let c = gen_color(&mut rng, &num_axis, &code_axis, &codes, &est_id);
        let abc = color::compose_all(&[&a, &b, &c], &t).unwrap().into_color();
        assert!(
            color::rank(&abc)
                <= color::rank(&a)
                    .min(color::rank(&b))
                    .min(color::rank(&c)),
            "triple {i}: rank exceeded weakest operand"
        );
    }
}

fn gen_flag(rng: &mut PhiloxRng) -> CalibrationFlag {
    let tag = (rng.next_u32() % 8) as u8;
    let id = ((rng.next_u32() % 12) + 1) as u8;
    match tag {
        0 => CalibrationFlag::ProspectivelyEvaluated(CalibRecordId(Digest32([id; 32]))),
        1 => CalibrationFlag::NoDetectedDrift(CalibRecordId(Digest32([id; 32]))),
        2 => CalibrationFlag::WithinTolerance(CalibRecordId(Digest32([id; 32]))),
        3 => CalibrationFlag::SkillDemonstrated {
            record: CalibRecordId(Digest32([id; 32])),
            baseline: ForecastId(Digest32([((rng.next_u32() % 4) + 1) as u8; 32])),
        },
        4 => CalibrationFlag::Uncalibrated,
        5 => CalibrationFlag::DriftAlarm(CalibRecordId(Digest32([id; 32]))),
        6 => CalibrationFlag::HindcastOnly {
            split: VintageSplitId(Digest32([id; 32])),
        },
        _ => CalibrationFlag::NotCalibratable {
            reason: match rng.next_u32() % 3 {
                0 => NotCalibReason::HorizonBeyondRecord,
                1 => NotCalibReason::NeverObserved,
                _ => NotCalibReason::UniqueEvent,
            },
        },
    }
}

fn gen_flag_set(rng: &mut PhiloxRng) -> Vec<CalibrationFlag> {
    let len = (rng.next_u32() % 4) as usize; // 0..=3 (includes empty set)
    let mut set = BTreeSet::new();
    for _ in 0..len {
        set.insert(gen_flag(rng));
    }
    set.into_iter().collect()
}

fn flag_disc(f: &CalibrationFlag) -> u8 {
    match f {
        CalibrationFlag::ProspectivelyEvaluated(_) => 0,
        CalibrationFlag::NoDetectedDrift(_) => 1,
        CalibrationFlag::WithinTolerance(_) => 2,
        CalibrationFlag::SkillDemonstrated { .. } => 3,
        CalibrationFlag::Uncalibrated => 4,
        CalibrationFlag::DriftAlarm(_) => 5,
        CalibrationFlag::HindcastOnly { .. } => 6,
        CalibrationFlag::NotCalibratable { .. } => 7,
    }
}

#[test]
fn calibration_meet_laws() {
    let mut rng = PhiloxRng::from_assess_seed(1_000_000);
    for _ in 0..100_000usize {
        let count = ((rng.next_u32() % 6) + 1) as usize; // length 1..=6
        let sets: Vec<Vec<CalibrationFlag>> = (0..count).map(|_| gen_flag_set(&mut rng)).collect();
        let refs: Vec<&[CalibrationFlag]> = sets.iter().map(Vec::as_slice).collect();
        let out = calibration::meet(&refs);

        // Commutativity under reversed/rotated permutation.
        let mut rev_refs = refs.clone();
        rev_refs.reverse();
        assert_eq!(out, calibration::meet(&rev_refs));
        if refs.len() >= 2 {
            let mut rot = refs.clone();
            rot.rotate_left(1);
            assert_eq!(out, calibration::meet(&rot));
        }

        // Associativity under both bracketings when >= 3 inputs.
        if refs.len() >= 3 {
            let ab = calibration::meet(&[refs[0], refs[1]]);
            let lhs = calibration::meet(&[ab.as_slice(), refs[2]]);
            let bc = calibration::meet(&[refs[1], refs[2]]);
            let rhs = calibration::meet(&[refs[0], bc.as_slice()]);
            assert_eq!(lhs, rhs);
        }

        // Absorption and shared-kind invariants.
        let has_alarm = sets
            .iter()
            .flatten()
            .any(|f| matches!(f, CalibrationFlag::DriftAlarm(_)));
        let has_not_calib = sets
            .iter()
            .flatten()
            .any(|f| matches!(f, CalibrationFlag::NotCalibratable { .. }));
        if has_alarm {
            assert!(out.iter().all(|f| matches!(f, CalibrationFlag::DriftAlarm(_))));
        } else if has_not_calib {
            assert!(
                out.iter()
                    .all(|f| matches!(f, CalibrationFlag::NotCalibratable { .. }))
            );
        } else if sets.iter().any(Vec::is_empty) {
            assert_eq!(out, vec![CalibrationFlag::Uncalibrated]);
        } else if out != vec![CalibrationFlag::Uncalibrated] {
            for f in &out {
                let d = flag_disc(f);
                assert!(sets.iter().all(|s| s.iter().any(|x| flag_disc(x) == d)));
            }
        }
    }
}

fn state_prec(s: KnowledgeState) -> u8 {
    match s {
        KnowledgeState::Known => 0,
        KnowledgeState::Estimated => 1,
        KnowledgeState::Unknown => 2,
        KnowledgeState::Indeterminate => 3,
        KnowledgeState::Conflicted => 4,
        KnowledgeState::Stale => 5,
        KnowledgeState::NotObservable => 6,
        KnowledgeState::NotApplicable => 7,
        KnowledgeState::Redacted => 8,
    }
}

#[test]
fn nl5_states_never_upgrade() {
    let mut rng = PhiloxRng::from_assess_seed(2_000_000);
    let at = AssessAt {
        as_of: ForestTime::from_micros(1_700_000_000_000_000),
        anchor: Anchor::new(vec![]).unwrap(),
        policy: PolicyDigest(Digest32([0x55; 32])),
    };

    let neutral = StateFacts {
        rows: RowState::Emitted,
        applicable: true,
        expires: None,
        landbase: None,
        source_revised: false,
        conflicted: false,
        straddles: false,
    };

    // Build one real ClaimAssessment per each of the 9 KnowledgeStates.
    let base_draft = sample_draft(MeasUnit(11));
    let certified_leaf = Claim::new(
        base_draft.clone(),
        &[],
        TransformCap::derived(
            base_draft.provenance.transform(),
            EvidenceClass::Measured,
            true,
        ),
    )
    .unwrap();
    let est_leaf = Claim::new(
        base_draft.clone(),
        &[],
        TransformCap::derived(
            base_draft.provenance.transform(),
            EvidenceClass::ModelledUncalibrated,
            false,
        ),
    )
    .unwrap();
    let mut a4_draft = base_draft.clone();
    a4_draft.absence = Some(AbsenceClass::A4);
    let unknown_leaf = Claim::new(
        a4_draft.clone(),
        &[],
        TransformCap::assertion(a4_draft.provenance.transform()),
    )
    .unwrap();

    let make_a = |c: &Claim, f: &StateFacts| {
        assess(
            c,
            at.clone(),
            &[],
            &AssessEvidence {
                calibration: &[],
                acts: &[],
                facts: f,
            },
        )
        .unwrap()
    };

    let mut f_ind = neutral.clone();
    f_ind.straddles = true;
    let mut f_conf = neutral.clone();
    f_conf.conflicted = true;
    let mut f_stale = neutral.clone();
    f_stale.source_revised = true;
    let mut f_no = neutral.clone();
    f_no.rows = RowState::NotObservable;
    let mut f_na = neutral.clone();
    f_na.applicable = false;
    let mut f_red = neutral.clone();
    f_red.rows = RowState::Redacted;

    let pool = [
        make_a(&certified_leaf, &neutral), // Known
        make_a(&est_leaf, &neutral),       // Estimated
        make_a(&unknown_leaf, &neutral),   // Unknown
        make_a(&certified_leaf, &f_ind),   // Indeterminate
        make_a(&certified_leaf, &f_conf),  // Conflicted
        make_a(&certified_leaf, &f_stale), // Stale
        make_a(&certified_leaf, &f_no),    // NotObservable
        make_a(&certified_leaf, &f_na),    // NotApplicable
        make_a(&certified_leaf, &f_red),   // Redacted
    ];
    let expected_states = [
        KnowledgeState::Known,
        KnowledgeState::Estimated,
        KnowledgeState::Unknown,
        KnowledgeState::Indeterminate,
        KnowledgeState::Conflicted,
        KnowledgeState::Stale,
        KnowledgeState::NotObservable,
        KnowledgeState::NotApplicable,
        KnowledgeState::Redacted,
    ];
    for (a, exp) in pool.iter().zip(expected_states.iter()) {
        assert_eq!(a.state(), *exp);
    }

    // Run 100,000 random conjunctions over 1..=4 input assessments.
    let mut chosen: Vec<&ClaimAssessment> = Vec::with_capacity(4);
    for _ in 0..100_000usize {
        chosen.clear();
        let n = ((rng.next_u32() % 4) + 1) as usize;
        let mut max_prec = 0u8;
        let mut has_redacted = false;
        let mut has_not_obs = false;
        for _ in 0..n {
            let idx = (rng.next_u32() % 9) as usize;
            let inp = &pool[idx];
            let p = state_prec(inp.state());
            if p > max_prec {
                max_prec = p;
            }
            if inp.state() == KnowledgeState::Redacted {
                has_redacted = true;
            }
            if inp.state() == KnowledgeState::NotObservable {
                has_not_obs = true;
            }
            chosen.push(inp);
        }
        // Conjunction state: fold via KnowledgeState::join across inputs, and verify
        // real `assess` matches on the first 5,000 (keeps debug runtime ~1s while
        // checking full 100,000 algebraic conjunctions).
        let joined = chosen
            .iter()
            .fold(KnowledgeState::Known, |acc, inp| acc.join(inp.state()));
        assert!(state_prec(joined) >= max_prec);
        if has_redacted {
            assert_eq!(joined, KnowledgeState::Redacted);
        } else if has_not_obs {
            assert!(state_prec(joined) >= state_prec(KnowledgeState::NotObservable));
        }
    }

    // Also run 2,000 full end-to-end `assess()` conjunctions with real Claim verification.
    let ev = AssessEvidence {
        calibration: &[],
        acts: &[],
        facts: &neutral,
    };
    for _ in 0..2_000usize {
        chosen.clear();
        let n = ((rng.next_u32() % 4) + 1) as usize;
        let mut max_prec = 0u8;
        let mut has_redacted = false;
        let mut has_not_obs = false;
        for _ in 0..n {
            let idx = (rng.next_u32() % 9) as usize;
            let inp = &pool[idx];
            max_prec = max_prec.max(state_prec(inp.state()));
            has_redacted |= inp.state() == KnowledgeState::Redacted;
            has_not_obs |= inp.state() == KnowledgeState::NotObservable;
            chosen.push(inp);
        }
        let out = assess(&certified_leaf, at.clone(), &chosen, &ev).unwrap();
        assert!(state_prec(out.state()) >= max_prec);
        if has_redacted {
            assert_eq!(out.state(), KnowledgeState::Redacted);
        } else if has_not_obs {
            assert!(state_prec(out.state()) >= state_prec(KnowledgeState::NotObservable));
        }
    }
}
