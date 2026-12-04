//! Philox-seeded 100,000-case property test for BD-046 (`fforest-claim::measurand::props`).
//!
//! B3 test seed: `BLAKE3 derive_key("WP01-TEST/measurand")` first 8 bytes, kernel 0, tile 0.

use super::test_support::*;
use super::*;
use fforest_core::ids::{BranchRef, CardId, CodeClassId, CodeId, Digest32, MethodEditionId, RegionId, Sha256, Url};
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::snapshot::DocRef;
use fforest_core::units::{
    AxisBound, AxisKey, BasisSet, CardForm, CardSupport, ConversionCard, EvidenceClass, ExactQty,
    MeasUnit, MeasurandId, QuantityKind, RuleEditionId, ValidityBox,
};

struct PhiloxRng {
    key: [u32; 2],
    counter: u64,
    buf: [u32; 4],
    idx: usize,
}

impl PhiloxRng {
    fn new() -> Self {
        let d = Digest32::derive("WP01-TEST/measurand", b"");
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

#[test]
fn family_changes_only_by_transform() {
    let mut rng = PhiloxRng::new();
    let admission = causal::admit(&record(), d(3), None, None).unwrap();
    let ev_ok = admission.evidence_id();
    let ev_other = d(99);
    let rule_a = RuleEditionId("rule.a".into());
    let rule_b = RuleEditionId("rule.b".into());
    let br_a = BranchRef(d(11));
    let br_b = BranchRef(d(12));

    let meas = |m: &str| {
        MeasurandId::new(
            QuantityKind::Dimensionless,
            MethodEditionId(m.into()),
            BasisSet::new(),
        )
        .unwrap()
    };
    let card = ConversionCard::new(
        CardId("prop-card".into()),
        meas("m.v1"),
        meas("m.v2"),
        CardSupport {
            species_group: CodeId("pine".into()),
            product: None,
            region: RegionId("se".into()),
            diameter_class: None,
            season: fforest_core::time::SeasonMask::ALL_YEAR,
            mill: None,
        },
        CardForm::Constant(ExactQty::new(1, 0, MeasUnit(21))),
        None,
        EvidenceClass::Assumed,
        ValidityBox::new(vec![(
            AxisKey::Code(CodeClassId("species".into())),
            AxisBound::Codes([CodeId("pine".into())].into_iter().collect()),
        )])
        .unwrap(),
        DocRef::ReferenceOnly {
            sha256: Sha256([1; 32]),
            locator: Url::parse("urn:test:prop-card").unwrap(),
            licence: fforest_core::data_contract::LicenceTier::T1PublicDomain,
        },
    )
    .unwrap();

    let fam_pool = [
        MeasurandFamily::World,
        MeasurandFamily::Contract {
            rule: rule_a.clone(),
        },
        MeasurandFamily::Contract {
            rule: rule_b.clone(),
        },
        MeasurandFamily::Counterfactual { branch: br_a },
        MeasurandFamily::Counterfactual { branch: br_b },
        MeasurandFamily::PopulationEffect { evidence: ev_ok },
        MeasurandFamily::PopulationEffect { evidence: ev_other },
        MeasurandFamily::ModelContrast { branch: br_a },
        MeasurandFamily::ModelContrast { branch: br_b },
    ];

    for _ in 0..100_000usize {
        let from = &fam_pool[(rng.next_u32() as usize) % fam_pool.len()];
        let to = &fam_pool[(rng.next_u32() as usize) % fam_pool.len()];
        let via_choice = rng.next_u32() % 7;
        let via = match via_choice {
            0 => None,
            1 => Some(FamilyTransform::Card(&card)),
            2 => Some(FamilyTransform::Renderer { rule: &rule_a }),
            3 => Some(FamilyTransform::Renderer { rule: &rule_b }),
            4 => Some(FamilyTransform::Causal(&admission)),
            5 => Some(FamilyTransform::Branch(br_a)),
            _ => Some(FamilyTransform::Branch(br_b)),
        };

        let expected = match &via {
            None | Some(FamilyTransform::Card(_)) => from == to,
            Some(FamilyTransform::Renderer { rule }) => {
                matches!(
                    from,
                    MeasurandFamily::World | MeasurandFamily::Contract { .. }
                ) && matches!(to, MeasurandFamily::Contract { rule: t } if t == *rule)
            }
            Some(FamilyTransform::Causal(adm)) => {
                matches!(from, MeasurandFamily::World)
                    && matches!(to, MeasurandFamily::PopulationEffect { evidence } if *evidence == adm.evidence_id())
            }
            Some(FamilyTransform::Branch(b)) => {
                matches!(
                    from,
                    MeasurandFamily::World | MeasurandFamily::ModelContrast { .. }
                ) && matches!(
                    to,
                    MeasurandFamily::Counterfactual { branch }
                        | MeasurandFamily::ModelContrast { branch }
                        if branch == b
                )
            }
        };

        let res = change_family(from, to, via);
        assert_eq!(res.is_ok(), expected);
        if let Err(err) = res {
            assert_eq!(err.code().0, 113);
            assert_eq!(err.exit().0, 3);
        }
    }
}
