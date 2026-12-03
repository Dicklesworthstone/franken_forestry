//! Philox-seeded property tests for INV-CLAIM-2 / G-UU (`fforest-claim::guards::uu_props`, BD-048).

use fforest_core::{
    ids::{Digest32, GateId, JustificationId, RefClassId},
    lift::philox::philox4x32_10,
    units::{ExactQty, FlipBound, FlipMargin, MeasUnit, Ratio},
};

use crate::claim::{Claim, TransformCap, tests::sample_draft};
use crate::guards::uu::{DecisionUse, check_uu};
use crate::uu::{FloorTable, RefClassRegistry, UuTerm, catch_all_debit};

struct Rng {
    key: [u32; 2],
    counter: u64,
    buf: [u32; 4],
    idx: usize,
}

impl Rng {
    fn new(domain: &'static str) -> Self {
        let d = Digest32::derive(domain, b"");
        let k0 = u32::from_le_bytes([d.0[0], d.0[1], d.0[2], d.0[3]]);
        let k1 = u32::from_le_bytes([d.0[4], d.0[5], d.0[6], d.0[7]]);
        Self {
            key: [k0, k1],
            counter: 0,
            buf: [0; 4],
            idx: 4,
        }
    }

    fn next_u32(&mut self) -> u32 {
        if self.idx >= 4 {
            let lo = self.counter as u32;
            let hi = (self.counter >> 32) as u32;
            self.counter += 1;
            self.buf = philox4x32_10([lo, hi, 0, 0], self.key);
            self.idx = 0;
        }
        let v = self.buf[self.idx];
        self.idx += 1;
        v
    }
}

fn bare_world_claim() -> Claim {
    let draft = sample_draft(MeasUnit(11));
    let cap = TransformCap::assertion(draft.provenance.transform());
    Claim::new(draft, &[], cap).unwrap()
}

const VALID_TOML: &[u8] = include_bytes!("../../../../tests/fixtures/uu/refclass_valid.toml");

#[test]
fn inv_claim_2_multiset_exact_one_admissible() {
    let mut rng = Rng::new("WP01-TEST/uu-multiset");
    let reg = RefClassRegistry::load(VALID_TOML).unwrap();
    let floors = FloorTable::load(VALID_TOML).unwrap();
    let claim = bare_world_claim();
    let dec = Digest32([0x42; 32]);

    for _ in 0..2000 {
        let use_ = match rng.next_u32() % 5 {
            0 => DecisionUse::DecisionCard(dec),
            1 => DecisionUse::PlanCertificate(dec),
            2 => DecisionUse::EffectReceipt(dec),
            3 => DecisionUse::Gate(GateId::new("GATE-CLAIM-02").unwrap()),
            _ => DecisionUse::RenderDecisionGrade,
        };
        let count = (rng.next_u32() % 4) as usize; // 0..=3
        let mut terms = Vec::with_capacity(count);
        for _ in 0..count {
            let term = match rng.next_u32() % 6 {
                0 => UuTerm::RefClass {
                    class: RefClassId::new("rc-growth-se-v1").unwrap(),
                    eps: Ratio::new(i64::from((rng.next_u32() % 20) + 1), 100).unwrap(),
                },
                1 => UuTerm::RefClass {
                    class: RefClassId::new("rc-unregistered").unwrap(),
                    eps: Ratio::new(1, 10).unwrap(),
                },
                2 => UuTerm::CatchAll {
                    h0: Ratio::new(i64::from(rng.next_u32() % 110), 100).unwrap(),
                },
                3 => UuTerm::FlipMargin(FlipMargin::new(
                    dec,
                    ExactQty::new(10, 0, MeasUnit(11)),
                    FlipBound::Unbounded,
                )),
                4 => UuTerm::FlipMargin(FlipMargin::new(
                    Digest32([0x99; 32]),
                    ExactQty::new(10, 0, MeasUnit(11)),
                    FlipBound::Unbounded,
                )),
                _ => UuTerm::NotDecisionRelevant {
                    why: JustificationId(Digest32([0x11; 32])),
                },
            };
            terms.push(term);
        }
        let refs: Vec<&UuTerm> = terms.iter().collect();
        let res = check_uu(&claim, &refs, &use_, &reg, &floors);
        let expected_ok = if terms.len() != 1 {
            false
        } else {
            match &terms[0] {
                UuTerm::RefClass { class, eps } => reg
                    .get(class)
                    .is_some_and(|row| *eps >= row.eps && *eps < Ratio::ONE),
                UuTerm::CatchAll { h0 } => {
                    let h_min = floors.h_min("World");
                    *h0 >= h_min && *h0 < Ratio::ONE
                }
                UuTerm::FlipMargin(fm) => {
                    matches!(&use_, DecisionUse::DecisionCard(d) if fm.decision() == *d)
                }
                UuTerm::NotDecisionRelevant { .. } => true,
            }
        };
        assert_eq!(res.is_ok(), expected_ok);
    }
}

#[test]
fn catch_all_exact_rational_floor_and_debit_props() {
    let mut rng = Rng::new("WP01-TEST/uu-catchall-floor");
    let reg = RefClassRegistry::load(VALID_TOML).unwrap();
    let claim = bare_world_claim();

    for _ in 0..2000 {
        let floor_num = i64::from((rng.next_u32() % 90) + 5); // 5..94 => [1/20, 94/100]
        let h_min = Ratio::new(floor_num, 100).unwrap();
        let h0_num = i64::from(rng.next_u32() % 110); // 0..109 => [0, 1.09]
        let h0 = Ratio::new(h0_num, 100).unwrap();

        let toml = format!("[[uu_floor]]\nfamily = \"World\"\nh_min = \"{h_min}\"\n");
        let floors = FloorTable::load(toml.as_bytes()).unwrap();
        let term = UuTerm::CatchAll { h0 };
        let res = check_uu(
            &claim,
            &[&term],
            &DecisionUse::RenderDecisionGrade,
            &reg,
            &floors,
        );
        let expected = h0 >= h_min && h0 < Ratio::ONE;
        assert_eq!(res.is_ok(), expected);

        let debit = catch_all_debit(&h0, &h_min);
        assert_eq!(debit.is_ok(), expected);
        if let Ok(next) = debit {
            assert!(next >= h_min);
            // 2 * next == h0 + h_min (exact integer check, zero floats).
            let lhs_num = i128::from(next.num()) * 2;
            let lhs_den = i128::from(next.den());
            let rhs_num =
                i128::from(h0.num()) * i128::from(h_min.den()) + i128::from(h_min.num()) * i128::from(h0.den());
            let rhs_den = i128::from(h0.den()) * i128::from(h_min.den());
            assert_eq!(lhs_num * rhs_den, rhs_num * lhs_den);
        }
    }
}

#[test]
fn registry_row_reordering_metamorphic() {
    let row_a = "\
[[refclass]]
id = \"rc-alpha\"
vintage = \"2026-Q1\"
owner = \"§14\"
measurand = \"1111111111111111111111111111111111111111111111111111111111111111\"
population = \"2222222222222222222222222222222222222222222222222222222222222222\"
source = \"3333333333333333333333333333333333333333333333333333333333333333\"
n = 120
error_q = [\"-0.10@u21\", \"0.00@u21\", \"0.12@u21\"]
eps = \"1/20\"
";
    let row_b = "\
[[refclass]]
id = \"rc-beta\"
vintage = \"2026-Q1\"
owner = \"§10\"
measurand = \"4444444444444444444444444444444444444444444444444444444444444444\"
population = \"5555555555555555555555555555555555555555555555555555555555555555\"
source = \"6666666666666666666666666666666666666666666666666666666666666666\"
n = 45
error_q = [\"-0.20@u21\", \"0.01@u21\", \"0.25@u21\"]
eps = \"1/10\"
";
    let ab = format!("{row_a}\n{row_b}");
    let ba = format!("{row_b}\n{row_a}");
    let reg_ab = RefClassRegistry::load(ab.as_bytes()).unwrap();
    let reg_ba = RefClassRegistry::load(ba.as_bytes()).unwrap();
    assert_eq!(reg_ab.list(), reg_ba.list());

    let floors = FloorTable::default();
    let claim = bare_world_claim();
    let term = UuTerm::RefClass {
        class: RefClassId::new("rc-beta").unwrap(),
        eps: Ratio::new(1, 10).unwrap(),
    };
    assert_eq!(
        check_uu(&claim, &[&term], &DecisionUse::RenderDecisionGrade, &reg_ab, &floors).is_ok(),
        check_uu(&claim, &[&term], &DecisionUse::RenderDecisionGrade, &reg_ba, &floors).is_ok()
    );
}
