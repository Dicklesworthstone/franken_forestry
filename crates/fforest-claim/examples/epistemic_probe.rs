//! BD-052 E2E probe for §11.4 `EpistemicFold`, zero-sized `NoClaimFlags`,
//! §11.5 G-ENV-1 (`233`, exit 8, quarantined) and G-NOCLAIM-1 (`491`, exit 3)
//! over `tests/fixtures/envelope_summary/` (pure stdin/stdout + `#[test]`,
//! zero `std::{fs,env,net,time}` or capability-gated calls).

use std::io::{self, BufRead, Write};

use fforest_claim::claim::assess::{AssessAt, AssessEvidence, StateFacts, assess};
use fforest_claim::claim::codec::{self, DecodedClaim};
use fforest_claim::claim::provenance::ProvenanceNode;
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::{Additivity, ExtBy, SpatialSupport, Support, TemporalSupport};
use fforest_claim::claim::{Claim, ClaimDraft, EpistemicStatus, TransformCap};
use fforest_claim::envelope_summary::{
    CalCertScope, CeilingId, FoldInputs, NoClaimAllowlist, NoClaimFlags, NonDecisionReason,
    SealerState, SystemText, TextSegment, check_received_flags_quarantined,
    claim_required_cal_scope, lint_template, lint_text, summarize,
};
use fforest_claim::measurand::MeasurandFamily;
use fforest_claim::uu::UuTerm;
use fforest_core::authz::Label;
use fforest_core::canonical::{self, Value, obj};
use fforest_core::data_contract::{LicenceTier, RowState};
use fforest_core::ids::{
    Anchor, BaselineId, CELL_CLAIM, Digest32, DocRef, FamilyDigest, HostId, LandbaseId,
    MethodEditionId, PolicyDigest, Principal, ProjectionPolicyId, Sha256, StandId, SubjectRef,
    TenantId, TruthCommitment, Url, WorldId, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::sha256;
use fforest_core::time::{
    ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeSource,
};
use fforest_core::units::{
    BasisSet, BasisTag, EvidenceClass, ExactQty, FlipBound, FlipMargin, Interval, MeasUnit,
    MeasurandId, QtySpec, QuantityKind, Ratio, ValidityBox,
};

const ALLOWLIST_BYTES: &[u8] =
    include_bytes!("../../../tests/fixtures/envelope_summary/allowlist.toml");
const PLANTED_BYTES: &[u8] =
    include_bytes!("../../../tests/fixtures/envelope_summary/templates_planted.toml");

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn t0() -> ForestTime {
    ForestTime::from_micros(1_700_000_000_000_000)
}

fn t1() -> ForestTime {
    ForestTime::from_micros(1_700_086_400_000_000)
}

fn real_world() -> WorldKind {
    WorldKind::Real {
        tenant: TenantId::new("ten-a").unwrap(),
    }
}

fn sim_world() -> WorldKind {
    WorldKind::Sim {
        world: WorldId(d(1)),
        truth: TruthCommitment::new(
            FamilyDigest(d(2)),
            d(3),
            vec![],
            HostId::new("sealer-1").unwrap(),
        )
        .unwrap(),
    }
}

fn clean_facts() -> StateFacts {
    StateFacts {
        rows: RowState::Emitted,
        applicable: true,
        expires: None,
        landbase: Some(LandbaseId(d(0x20))),
        source_revised: false,
        conflicted: false,
        straddles: false,
    }
}

fn at_now() -> AssessAt {
    AssessAt {
        as_of: t0(),
        anchor: Anchor::new(vec![]).unwrap(),
        policy: PolicyDigest(d(0x90)),
    }
}

fn flip_uu() -> UuTerm {
    UuTerm::FlipMargin(FlipMargin::new(
        d(0x99),
        ExactQty::new(15, 0, MeasUnit(11)),
        FlipBound::Bounded {
            ceiling: ExactQty::new(100, 0, MeasUnit(11)),
            source: DocRef::ReferenceOnly {
                sha256: Sha256([0x11; 32]),
                locator: Url::parse("urn:probe:flip").unwrap(),
                licence: LicenceTier::T1PublicDomain,
            },
        },
    ))
}

fn wire_claim(world: WorldKind, ev_tag: u8, enc: bool, uu: Option<UuTerm>) -> Claim {
    let mut bases = BasisSet::new();
    bases.insert(BasisTag::OvenDry);
    let meas = MeasurandId {
        kind: QuantityKind::Mass,
        method: MethodEditionId::new("epistemic-probe-v1").unwrap(),
        bases: bases.clone(),
    };
    let tf_marker = [0x6B_u8; 32];
    let tf = Digest32(tf_marker);
    let prov = ProvenanceNode::from_edges(vec![], tf, vec![], vec![]).unwrap();
    let (node, spill) = prov.into_parts();
    let tb = TimeBounds::new(
        t0(),
        t0(),
        TimeEvidence {
            source: TimeSource::Publisher,
            receipt: None,
        },
    )
    .unwrap();
    let draft = ClaimDraft {
        world,
        subject: SubjectRef(d(0x10)),
        measurand: meas,
        family: MeasurandFamily::World,
        qty: QtySpec {
            unit: MeasUnit(11),
            bases,
            scale: Some(0),
        },
        support: Support {
            landbase: Some(LandbaseId(d(0x20))),
            space: SpatialSupport::Stand(StandId::new("stand-1").unwrap()),
            time: TemporalSupport::Instant(t0()),
            cluster: None,
        },
        additivity: Additivity::Extensive { by: ExtBy::Area },
        repr: Representation::Projected {
            value: ExactQty::new(100, 0, MeasUnit(11)),
            policy: ProjectionPolicyId(d(0x31)),
        },
        epistemic: EpistemicStatus::KnownKnown,
        absence: None,
        uu: uu.clone(),
        validity: ValidityBox::new(vec![]).unwrap(),
        provenance: node,
        provenance_spill: spill,
        confidentiality: Label::public(),
        origin: Principal::Baseline {
            id: BaselineId::new("epistemic-probe").unwrap(),
        },
        forecast: None,
        time: TemporalStamp {
            valid: Interval::new(t0(), t1()).unwrap(),
            collected: None,
            available: tb,
            recorded: RecordRef {
                cell: CELL_CLAIM,
                seq: 1,
                at: tb,
            },
            vintage: None,
        },
        determinism: DeterminismClass::Exact,
        supersedes: None,
    };
    let base = Claim::new(draft, &[], TransformCap::assertion(tf)).unwrap();
    let wire = codec::encode_v2(&base).unwrap();
    let tf_pos = wire
        .windows(32)
        .position(|w| w == tf_marker)
        .expect("transform marker");
    let uu_len = match &uu {
        None => 1,
        Some(t) => 1 + codec::encode_uu_term(t).unwrap().len(),
    };
    let enc_pos = tf_pos - (1 + 4 + 4 + uu_len + 1 + 1);
    let ev_pos = enc_pos - 1;
    assert_eq!(wire[ev_pos], 7, "expected Assertion tag");
    let mut patched = wire.clone();
    patched[ev_pos] = ev_tag;
    patched[enc_pos] = u8::from(enc);
    let DecodedClaim::V2(decoded) = codec::decode(&patched).unwrap() else {
        panic!("expected v2 decoded claim");
    };
    decoded
}

fn handle(line: &str) -> Value {
    let in_sha = sha256::sha256(line.as_bytes()).to_hex();

    // Handle raw envelope_true_flag.json directly if no `"fixture"` wrapper key.
    if line.contains("\"execution_authorized\"") && !line.contains("\"fixture\"") {
        let err = check_received_flags_quarantined(line.as_bytes()).unwrap_err();
        let passed = err.quarantined && err.refusal.code().0 == 233 && err.refusal.exit().0 == 8;
        return obj([
            ("code", Value::Int(i128::from(err.refusal.code().0))),
            ("exit", Value::Int(i128::from(err.refusal.exit().0))),
            ("input_sha256", Value::str(in_sha)),
            ("ok", Value::Bool(passed)),
            ("quarantined", Value::Bool(err.quarantined)),
            ("step", Value::str("envelope_true_flag")),
        ]);
    }

    let req = match canonical::decode(line.as_bytes()) {
        Ok(v) => v,
        Err(_) => {
            return obj([
                ("code", Value::Int(218)),
                ("exit", Value::Int(8)),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(false)),
                ("step", Value::str("decode")),
            ]);
        }
    };
    let fixture = req
        .get("fixture")
        .and_then(Value::as_str)
        .unwrap_or("unknown");

    match fixture {
        "data_empty" => {
            let inputs = FoldInputs {
                active_ceiling: CeilingId::new("M0").unwrap(),
                ceiling_allows: Some(true),
                within_tolerance: Some(CalCertScope(d(1))),
                sealer: Some(SealerState::Separated),
            };
            let fold = summarize(&[], &real_world(), &inputs);
            let passed = !fold.decision_grade
                && fold.non_decision_reasons == vec![NonDecisionReason::EmptyData]
                && fold.weakest_class == EvidenceClass::Assertion
                && fold.weakest_color.is_none();
            obj([
                ("exit", Value::Int(0)),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(passed)),
                ("step", Value::str(fixture)),
            ])
        }
        "data_sim_estimated" => {
            let c = wire_claim(sim_world(), 3, false, Some(flip_uu()));
            let a = assess(
                &c,
                at_now(),
                &[],
                &AssessEvidence {
                    facts: &clean_facts(),
                    calibration: &[],
                    acts: &[],
                },
            )
            .unwrap();
            let inputs = FoldInputs {
                active_ceiling: CeilingId::new("M2").unwrap(),
                ceiling_allows: Some(true),
                within_tolerance: Some(claim_required_cal_scope(&c)),
                sealer: Some(SealerState::Separated),
            };
            let fold = summarize(&[(&c, &a)], &sim_world(), &inputs);
            let got = String::from_utf8(fold.to_env_json()).unwrap();
            let expected = r#"{"decision_grade":false,"active_claim_ceiling":"M2","non_decision_reasons":["world_not_real"],"weakest_class":"ModelledUncalibrated","weakest_color":"Estimated","states":["estimated"],"uu":["FlipMargin"],"calibration":["Uncalibrated"],"families":["World"],"absence":[]}"#;
            let passed = got == expected;
            obj([
                ("exit", Value::Int(0)),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(passed)),
                ("step", Value::str(fixture)),
            ])
        }
        "data_real_grade" => {
            let c = wire_claim(
                real_world(),
                1, // Derived
                true,
                Some(UuTerm::CatchAll {
                    h0: Ratio::new(1, 10).unwrap(),
                }),
            );
            let a = assess(
                &c,
                at_now(),
                &[],
                &AssessEvidence {
                    facts: &clean_facts(),
                    calibration: &[],
                    acts: &[],
                },
            )
            .unwrap();
            let inputs = FoldInputs {
                active_ceiling: CeilingId::new("M2").unwrap(),
                ceiling_allows: Some(true),
                within_tolerance: Some(claim_required_cal_scope(&c)),
                sealer: Some(SealerState::Separated),
            };
            let fold = summarize(&[(&c, &a)], &real_world(), &inputs);
            let flags_ok = NoClaimFlags.encode_json()
                == br#"{"execution_authorized":false,"regulatory_compliance_claim":false,"certification_conformance_claim":false,"carbon_verification_claim":false,"consultation_adequacy_claim":false,"inventory_disclosure_claim":false}"#;
            let passed = fold.decision_grade && fold.non_decision_reasons.is_empty() && flags_ok;
            obj([
                ("exit", Value::Int(0)),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(passed)),
                ("step", Value::str(fixture)),
            ])
        }
        "data_real_flipmargin_wrong_scope" => {
            let c = wire_claim(real_world(), 1, true, Some(flip_uu()));
            let a = assess(
                &c,
                at_now(),
                &[],
                &AssessEvidence {
                    facts: &clean_facts(),
                    calibration: &[],
                    acts: &[],
                },
            )
            .unwrap();
            let wrong_scope = CalCertScope(d(0xee));
            let inputs = FoldInputs {
                active_ceiling: CeilingId::new("M2").unwrap(),
                ceiling_allows: Some(true),
                within_tolerance: Some(wrong_scope),
                sealer: Some(SealerState::Separated),
            };
            let fold = summarize(&[(&c, &a)], &real_world(), &inputs);
            let passed = !fold.decision_grade
                && fold.non_decision_reasons == vec![NonDecisionReason::CalibrationInadmissible];
            obj([
                ("exit", Value::Int(0)),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(passed)),
                ("step", Value::str(fixture)),
            ])
        }
        "data_above_ceiling" => {
            let c = wire_claim(real_world(), 1, true, Some(flip_uu()));
            let a = assess(
                &c,
                at_now(),
                &[],
                &AssessEvidence {
                    facts: &clean_facts(),
                    calibration: &[],
                    acts: &[],
                },
            )
            .unwrap();
            let inputs = FoldInputs {
                active_ceiling: CeilingId::new("M1").unwrap(),
                ceiling_allows: None, // missing row denies -> AboveCeiling
                within_tolerance: Some(claim_required_cal_scope(&c)),
                sealer: Some(SealerState::Separated),
            };
            let fold = summarize(&[(&c, &a)], &real_world(), &inputs);
            let passed = !fold.decision_grade
                && fold.non_decision_reasons == vec![NonDecisionReason::AboveCeiling];
            obj([
                ("exit", Value::Int(0)),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(passed)),
                ("step", Value::str(fixture)),
            ])
        }
        "templates_planted" => {
            let allowlist = NoClaimAllowlist::load(ALLOWLIST_BYTES).unwrap();
            let planted = NoClaimAllowlist::load(PLANTED_BYTES).unwrap();
            let err = lint_template(&planted.templates[0], &allowlist).unwrap_err();
            let passed = err.code().0 == 491 && err.exit().0 == 3;
            obj([
                ("code", Value::Int(i128::from(err.code().0))),
                ("exit", Value::Int(i128::from(err.exit().0))),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(passed)),
                ("step", Value::str(fixture)),
            ])
        }
        "allowlist" => {
            let allowlist = NoClaimAllowlist::load(ALLOWLIST_BYTES).unwrap();
            let ok_phrase = lint_text(
                &SystemText::from_segments(vec![
                    TextSegment::SystemText("Ledger digest verified and replay matched; status "),
                    TextSegment::Identifier("Compliant"),
                    TextSegment::SystemText(". "),
                    TextSegment::UntrustedPayload("fair market value"),
                ]),
                &allowlist,
            )
            .is_ok();
            let ok_tpl = allowlist
                .templates
                .iter()
                .all(|t| lint_template(t, &allowlist).is_ok());
            let passed = ok_phrase && ok_tpl && allowlist.phrases.len() >= 2;
            obj([
                ("exit", Value::Int(0)),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(passed)),
                ("step", Value::str(fixture)),
            ])
        }
        _ => obj([
            ("code", Value::Int(110)),
            ("exit", Value::Int(2)),
            ("input_sha256", Value::str(in_sha)),
            ("ok", Value::Bool(false)),
            ("step", Value::str(fixture)),
        ]),
    }
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    for line in stdin.lock().lines() {
        let line = line.expect("stdin");
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let resp = handle(trimmed);
        let bytes = canonical::encode(&resp).expect("canonical response");
        out.write_all(&bytes).unwrap();
        out.write_all(b"\n").unwrap();
    }
    out.flush().unwrap();
}

#[cfg(test)]
mod epistemic_e2e_harness {
    use super::*;

    #[test]
    fn epistemic_probe_all_fixtures() {
        let fixtures = [
            include_str!("../../../tests/fixtures/envelope_summary/data_empty.json"),
            include_str!("../../../tests/fixtures/envelope_summary/data_sim_estimated.json"),
            include_str!("../../../tests/fixtures/envelope_summary/data_real_grade.json"),
            include_str!(
                "../../../tests/fixtures/envelope_summary/data_real_flipmargin_wrong_scope.json"
            ),
            include_str!("../../../tests/fixtures/envelope_summary/data_above_ceiling.json"),
            include_str!("../../../tests/fixtures/envelope_summary/envelope_true_flag.json"),
            r#"{"fixture":"templates_planted"}"#,
            r#"{"fixture":"allowlist"}"#,
        ];
        for raw in fixtures {
            let resp = handle(raw.trim());
            let bytes = canonical::encode(&resp).unwrap();
            println!("EPISTEMIC_RESP:{}", std::str::from_utf8(&bytes).unwrap());
            assert_eq!(resp.get("ok"), Some(&Value::Bool(true)));
        }
    }
}
