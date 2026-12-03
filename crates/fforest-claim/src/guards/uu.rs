//! G-UU guard (§7.5, INV-CLAIM-2, FFOREST-REF-490 UnbudgetedUnknowns; BD-048).

use fforest_core::{
    ids::{Digest32, GateId},
    refusal::{Refusal, VerbTable},
    units::Ratio,
};

use crate::claim::Claim;
use crate::uu::{FloorTable, RefClassRegistry, UuTerm, measurand_family_tag};

/// The five decision-facing consumers named in §7.4.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DecisionUse {
    DecisionCard(Digest32),
    PlanCertificate(Digest32),
    EffectReceipt(Digest32),
    Gate(GateId),
    RenderDecisionGrade,
}

fn refuse_uu(reason: &str, family: &str, verbs: &VerbTable) -> Refusal {
    Refusal::unbudgeted_unknowns(reason, family, verbs).expect("fixed 490 refusal")
}

/// G-UU guard using the embedded verb table (`VerbTable::embedded()`).
pub fn check_uu(
    claim: &Claim,
    presented: &[&UuTerm],
    use_: &DecisionUse,
    refclass: &RefClassRegistry,
    floors: &FloorTable,
) -> Result<(), Refusal> {
    check_uu_with_verbs(claim, presented, use_, refclass, floors, VerbTable::embedded())
}

/// G-UU guard using an explicit `VerbTable` (allows `fix_cmd = fforest claim refclass list`
/// once BD-051 registers the verb row).
pub fn check_uu_with_verbs(
    claim: &Claim,
    presented: &[&UuTerm],
    use_: &DecisionUse,
    refclass: &RefClassRegistry,
    floors: &FloorTable,
    verbs: &VerbTable,
) -> Result<(), Refusal> {
    let family = measurand_family_tag(&claim.family);

    // Resolve the single effective term across claim.uu and consumer-presented terms.
    let term: &UuTerm = match presented {
        [] => match claim.uu.as_ref() {
            Some(t) => t,
            None => return Err(refuse_uu("missing", family, verbs)),
        },
        [single] => {
            if let Some(body) = claim.uu.as_ref() {
                if body != *single {
                    return Err(refuse_uu("multiple", family, verbs));
                }
            }
            single
        }
        _ => return Err(refuse_uu("multiple", family, verbs)),
    };

    // OPEN-CLAIM-2 seedless mode (B3D-WP-01b-02): empty [[refclass]] admits FlipMargin only.
    if refclass.is_empty() && !matches!(term, UuTerm::FlipMargin(_)) {
        return Err(refuse_uu("seedless_requires_flipmargin", family, verbs));
    }

    match term {
        UuTerm::RefClass { class, eps } => {
            let Some(row) = refclass.get(class) else {
                return Err(refuse_uu("unregistered_refclass", family, verbs));
            };
            if *eps <= Ratio::ZERO || *eps >= Ratio::ONE {
                return Err(refuse_uu("eps_out_of_range", family, verbs));
            }
            if *eps < row.eps {
                return Err(refuse_uu("eps_narrower", family, verbs));
            }
            Ok(())
        }
        UuTerm::CatchAll { h0 } => {
            let h_min = floors.h_min(family);
            if *h0 >= Ratio::ONE {
                return Err(refuse_uu("h0_out_of_range", family, verbs));
            }
            if *h0 < h_min {
                return Err(refuse_uu("h0_below_floor", family, verbs));
            }
            Ok(())
        }
        UuTerm::FlipMargin(fm) => {
            // B3D-WP-01b-03 rule 5: FlipMargin.decision must equal consuming DecisionCard digest.
            match use_ {
                DecisionUse::DecisionCard(digest) if fm.decision() == *digest => Ok(()),
                _ => Err(refuse_uu("flipmargin_wrong_decision", family, verbs)),
            }
        }
        UuTerm::NotDecisionRelevant { why: _ } => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claim::{TransformCap, tests::sample_draft};
    use crate::measurand::MeasurandFamily;
    use fforest_core::{
        ids::{Digest32, GateId, JustificationId, RefClassId, VerbId},
        refusal::{Milestone, VerbKind, VerbSpec},
        units::{ExactQty, FlipBound, FlipMargin, MeasUnit},
    };

    const VALID_TOML: &[u8] = include_bytes!("../../../../tests/fixtures/uu/refclass_valid.toml");
    const EMPTY_TOML: &[u8] = include_bytes!("../../../../tests/fixtures/uu/refclass_empty.toml");
    const FLOOR_010_TOML: &[u8] = include_bytes!("../../../../tests/fixtures/uu/uu_floor_010.toml");

    fn make_claim(family: MeasurandFamily, uu: Option<UuTerm>) -> Claim {
        let mut draft = sample_draft(MeasUnit(11));
        draft.family = family;
        draft.uu = uu;
        let cap = TransformCap::assertion(draft.provenance.transform());
        Claim::new(draft, &[], cap).unwrap()
    }

    #[test]
    fn g_uu_missing_term_490() {
        let reg = RefClassRegistry::load(VALID_TOML).unwrap();
        let floors = FloorTable::load(VALID_TOML).unwrap();
        let claim = make_claim(MeasurandFamily::World, None);
        let uses = [
            DecisionUse::DecisionCard(Digest32([9; 32])),
            DecisionUse::PlanCertificate(Digest32([9; 32])),
            DecisionUse::EffectReceipt(Digest32([9; 32])),
            DecisionUse::Gate(GateId::new("GATE-CLAIM-02").unwrap()),
            DecisionUse::RenderDecisionGrade,
        ];
        for u in &uses {
            let err = check_uu(&claim, &[], u, &reg, &floors).unwrap_err();
            assert_eq!(err.code().0, 490);
            assert_eq!(err.exit().0, 3);
        }
    }

    #[test]
    fn g_uu_multiple_terms_490() {
        let reg = RefClassRegistry::load(VALID_TOML).unwrap();
        let floors = FloorTable::load(VALID_TOML).unwrap();
        let t1 = UuTerm::CatchAll {
            h0: Ratio::new(1, 10).unwrap(),
        };
        let t2 = UuTerm::NotDecisionRelevant {
            why: JustificationId(Digest32([7; 32])),
        };
        let claim = make_claim(MeasurandFamily::World, None);
        let err = check_uu(
            &claim,
            &[&t1, &t2],
            &DecisionUse::DecisionCard(Digest32([9; 32])),
            &reg,
            &floors,
        )
        .unwrap_err();
        assert_eq!(err.code().0, 490);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn g_uu_unregistered_refclass_490() {
        let reg = RefClassRegistry::load(VALID_TOML).unwrap();
        let floors = FloorTable::load(VALID_TOML).unwrap();
        let term = UuTerm::RefClass {
            class: RefClassId::new("rc-unknown").unwrap(),
            eps: Ratio::new(1, 10).unwrap(),
        };
        let claim = make_claim(MeasurandFamily::World, Some(term.clone()));
        let err = check_uu(
            &claim,
            &[&term],
            &DecisionUse::DecisionCard(Digest32([9; 32])),
            &reg,
            &floors,
        )
        .unwrap_err();
        assert_eq!(err.code().0, 490);
        assert_eq!(err.exit().0, 3);
    }

    #[test]
    fn g_uu_refclass_eps_narrower_490() {
        let reg = RefClassRegistry::load(VALID_TOML).unwrap();
        let floors = FloorTable::load(VALID_TOML).unwrap();
        // rc-growth-se-v1 has row.eps = 1/20 (0.05); 1/25 (0.04) is narrower -> 490.
        let term = UuTerm::RefClass {
            class: RefClassId::new("rc-growth-se-v1").unwrap(),
            eps: Ratio::new(1, 25).unwrap(),
        };
        let claim = make_claim(MeasurandFamily::World, Some(term.clone()));
        let err = check_uu(
            &claim,
            &[&term],
            &DecisionUse::DecisionCard(Digest32([9; 32])),
            &reg,
            &floors,
        )
        .unwrap_err();
        assert_eq!(err.code().0, 490);
    }

    #[test]
    fn g_uu_refclass_eps_wider_passes() {
        let reg = RefClassRegistry::load(VALID_TOML).unwrap();
        let floors = FloorTable::load(VALID_TOML).unwrap();
        for eps in [Ratio::new(1, 20).unwrap(), Ratio::new(1, 10).unwrap()] {
            let term = UuTerm::RefClass {
                class: RefClassId::new("rc-growth-se-v1").unwrap(),
                eps,
            };
            let claim = make_claim(MeasurandFamily::World, Some(term.clone()));
            assert!(
                check_uu(
                    &claim,
                    &[&term],
                    &DecisionUse::DecisionCard(Digest32([9; 32])),
                    &reg,
                    &floors
                )
                .is_ok()
            );
        }
    }

    #[test]
    fn g_uu_h0_default_floor() {
        let reg = RefClassRegistry::load(VALID_TOML).unwrap();
        let floors = FloorTable::load(VALID_TOML).unwrap();
        let ok_term = UuTerm::CatchAll {
            h0: Ratio::new(1, 20).unwrap(),
        };
        let claim_ok = make_claim(MeasurandFamily::World, Some(ok_term.clone()));
        assert!(
            check_uu(
                &claim_ok,
                &[&ok_term],
                &DecisionUse::RenderDecisionGrade,
                &reg,
                &floors
            )
            .is_ok()
        );

        let bad_term = UuTerm::CatchAll {
            h0: Ratio::new(49, 1000).unwrap(),
        };
        let claim_bad = make_claim(MeasurandFamily::World, Some(bad_term.clone()));
        let err = check_uu(
            &claim_bad,
            &[&bad_term],
            &DecisionUse::RenderDecisionGrade,
            &reg,
            &floors,
        )
        .unwrap_err();
        assert_eq!(err.code().0, 490);
    }

    #[test]
    fn g_uu_family_floor_010() {
        let reg = RefClassRegistry::load(VALID_TOML).unwrap();
        let floors = FloorTable::load(FLOOR_010_TOML).unwrap();
        let ok_term = UuTerm::CatchAll {
            h0: Ratio::new(1, 10).unwrap(),
        };
        let c_ok = make_claim(MeasurandFamily::World, Some(ok_term.clone()));
        assert!(
            check_uu(
                &c_ok,
                &[&ok_term],
                &DecisionUse::DecisionCard(Digest32([9; 32])),
                &reg,
                &floors
            )
            .is_ok()
        );

        let bad_term = UuTerm::CatchAll {
            h0: Ratio::new(9, 100).unwrap(),
        };
        let c_bad = make_claim(MeasurandFamily::World, Some(bad_term.clone()));
        let err = check_uu(
            &c_bad,
            &[&bad_term],
            &DecisionUse::DecisionCard(Digest32([9; 32])),
            &reg,
            &floors,
        )
        .unwrap_err();
        assert_eq!(err.code().0, 490);
    }

    #[test]
    fn g_uu_h0_one_490() {
        let reg = RefClassRegistry::load(VALID_TOML).unwrap();
        let floors = FloorTable::load(VALID_TOML).unwrap();
        let term = UuTerm::CatchAll { h0: Ratio::ONE };
        let c = make_claim(MeasurandFamily::World, Some(term.clone()));
        let err = check_uu(
            &c,
            &[&term],
            &DecisionUse::RenderDecisionGrade,
            &reg,
            &floors,
        )
        .unwrap_err();
        assert_eq!(err.code().0, 490);
    }

    #[test]
    fn g_uu_flipmargin_passes() {
        let reg = RefClassRegistry::load(VALID_TOML).unwrap();
        let floors = FloorTable::load(VALID_TOML).unwrap();
        let dec = Digest32([0x5a; 32]);
        let term = UuTerm::FlipMargin(FlipMargin::new(
            dec,
            ExactQty::new(-150, 2, MeasUnit(11)),
            FlipBound::Joint {
                proof: Digest32([0x77; 32]),
            },
        ));
        let c = make_claim(MeasurandFamily::World, Some(term.clone()));
        assert!(
            check_uu(&c, &[&term], &DecisionUse::DecisionCard(dec), &reg, &floors).is_ok()
        );
    }

    #[test]
    fn g_uu_flipmargin_wrong_decision_490() {
        let reg = RefClassRegistry::load(VALID_TOML).unwrap();
        let floors = FloorTable::load(VALID_TOML).unwrap();
        let term = UuTerm::FlipMargin(FlipMargin::new(
            Digest32([0x5a; 32]),
            ExactQty::new(100, 0, MeasUnit(11)),
            FlipBound::Unbounded,
        ));
        let c = make_claim(MeasurandFamily::World, Some(term.clone()));
        let err = check_uu(
            &c,
            &[&term],
            &DecisionUse::DecisionCard(Digest32([0x5b; 32])),
            &reg,
            &floors,
        )
        .unwrap_err();
        assert_eq!(err.code().0, 490);
    }

    #[test]
    fn g_uu_not_decision_relevant_passes() {
        let reg = RefClassRegistry::load(VALID_TOML).unwrap();
        let floors = FloorTable::load(VALID_TOML).unwrap();
        let term = UuTerm::NotDecisionRelevant {
            why: JustificationId(Digest32([0x88; 32])),
        };
        let c = make_claim(MeasurandFamily::World, Some(term.clone()));
        assert!(
            check_uu(
                &c,
                &[&term],
                &DecisionUse::Gate(GateId::new("GATE-CLAIM-02").unwrap()),
                &reg,
                &floors
            )
            .is_ok()
        );
    }

    #[test]
    fn g_uu_not_decision_facing_unchecked() {
        // Non-decision-facing claims do not pass through check_uu; Claim::new allows uu: None.
        let c = make_claim(MeasurandFamily::World, None);
        assert!(c.uu.is_none());
        assert!(c.verify().is_ok());
    }

    #[test]
    fn g_uu_seedless_flipmargin_only() {
        let reg = RefClassRegistry::load(EMPTY_TOML).unwrap();
        let floors = FloorTable::load(EMPTY_TOML).unwrap();
        let dec = Digest32([0x12; 32]);
        let use_ = DecisionUse::DecisionCard(dec);

        let fm = UuTerm::FlipMargin(FlipMargin::new(
            dec,
            ExactQty::new(50, 0, MeasUnit(11)),
            FlipBound::Unbounded,
        ));
        let c_fm = make_claim(MeasurandFamily::World, Some(fm.clone()));
        assert!(check_uu(&c_fm, &[&fm], &use_, &reg, &floors).is_ok());

        for non_fm in [
            UuTerm::RefClass {
                class: RefClassId::new("rc-growth-se-v1").unwrap(),
                eps: Ratio::new(1, 10).unwrap(),
            },
            UuTerm::CatchAll {
                h0: Ratio::new(1, 10).unwrap(),
            },
            UuTerm::NotDecisionRelevant {
                why: JustificationId(Digest32([1; 32])),
            },
        ] {
            let c = make_claim(MeasurandFamily::World, Some(non_fm.clone()));
            let err = check_uu(&c, &[&non_fm], &use_, &reg, &floors).unwrap_err();
            assert_eq!(err.code().0, 490);
            assert_eq!(err.exit().0, 3);
        }
    }

    #[test]
    fn g_uu_refusal_fields() {
        let reg = RefClassRegistry::load(VALID_TOML).unwrap();
        let floors = FloorTable::load(VALID_TOML).unwrap();
        let verbs = VerbTable::new(
            vec![VerbSpec {
                name: VerbId("claim refclass list".into()),
                milestone: Milestone::M0,
                kind: VerbKind::Read,
                args: vec![],
            }],
            Milestone::M0,
        )
        .unwrap();

        let term = UuTerm::RefClass {
            class: RefClassId::new("rc-not-registered").unwrap(),
            eps: Ratio::new(1, 10).unwrap(),
        };
        let c = make_claim(MeasurandFamily::World, Some(term.clone()));
        let err = check_uu_with_verbs(
            &c,
            &[&term],
            &DecisionUse::DecisionCard(Digest32([9; 32])),
            &reg,
            &floors,
            &verbs,
        )
        .unwrap_err();
        assert_eq!(err.code().0, 490);
        assert_eq!(err.exit().0, 3);
        assert_eq!(
            err.fix_cmd().map(|cmd| cmd.verb.as_str()),
            Some("claim refclass list")
        );
        assert!(err.fix_hint().contains("CatchAll"));

        // Non-unregistered refusal has fix_cmd = None and requires_input naming term author.
        let c_missing = make_claim(MeasurandFamily::World, None);
        let err_missing = check_uu_with_verbs(
            &c_missing,
            &[],
            &DecisionUse::RenderDecisionGrade,
            &reg,
            &floors,
            &verbs,
        )
        .unwrap_err();
        assert_eq!(err_missing.code().0, 490);
        assert!(err_missing.fix_cmd().is_none());
        assert!(!err_missing.requires_input().is_empty());
    }
}
