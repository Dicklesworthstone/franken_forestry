//! Pure stdin/stdout probe for BD-048 (`e2e/claim_uu.sh`).
//! ZERO filesystem or environment access (K0 capability discipline).

use std::io::{self, BufRead, Write};

use fforest_claim::claim::{
    Additivity, Claim, ClaimDraft, EpistemicStatus, ProvenanceNode, Representation, Support,
    TransformCap, codec,
    support::{ExtBy, SpatialSupport, TemporalSupport},
};
use fforest_claim::guards::{DecisionUse, check_uu};
use fforest_claim::measurand::MeasurandFamily;
use fforest_claim::uu::{FloorTable, RefClassRegistry, UuTerm, refclass_list_json};
use fforest_core::{
    authz::Label,
    canonical::{self, Canonical, Value},
    ids::{
        BaselineId, CELL_CLAIM, Digest32, MethodEditionId, Principal, ProjectionPolicyId, StandId,
        SubjectRef, TenantId, WorldKind,
    },
    kernelctl::DeterminismClass,
    sha256::sha256,
    time::{ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeSource},
    units::{
        BasisSet, BasisTag, ExactQty, Interval, MeasUnit, MeasurandId, QtySpec, QuantityKind,
        ValidityBox,
    },
};

fn build_world_claim(uu: Option<UuTerm>) -> Claim {
    let unit = MeasUnit(11);
    let transform = Digest32([0x42; 32]);
    let prep = ProvenanceNode::from_edges(vec![], transform, vec![], vec![]).unwrap();
    let (provenance, provenance_spill) = prep.into_parts();
    let bases: BasisSet = [BasisTag::Solid, BasisTag::InsideBark].into_iter().collect();
    let t0 = ForestTime::from_micros(1_700_000_000_000_000);
    let t1 = ForestTime::from_micros(1_700_000_100_000_000);
    let tb = TimeBounds::new(
        t0,
        t1,
        TimeEvidence {
            source: TimeSource::Publisher,
            receipt: None,
        },
    )
    .unwrap();
    let stamp = TemporalStamp {
        valid: Interval::new(t0, t1).unwrap(),
        collected: None,
        available: tb,
        recorded: RecordRef {
            cell: CELL_CLAIM,
            seq: 1,
            at: tb,
        },
        vintage: None,
    };
    let draft = ClaimDraft {
        world: WorldKind::Real {
            tenant: TenantId::new("syn-north").unwrap(),
        },
        subject: SubjectRef(Digest32([1; 32])),
        measurand: MeasurandId::new(
            QuantityKind::Volume,
            MethodEditionId::new("fia.v1").unwrap(),
            bases.clone(),
        )
        .unwrap(),
        family: MeasurandFamily::World,
        qty: QtySpec {
            unit,
            bases,
            scale: Some(2),
        },
        support: Support {
            landbase: None,
            space: SpatialSupport::Stand(StandId::new("stand-S").unwrap()),
            time: TemporalSupport::Instant(t0),
            cluster: None,
        },
        additivity: Additivity::Extensive { by: ExtBy::Volume },
        repr: Representation::Projected {
            value: ExactQty::new(100, 2, unit),
            policy: ProjectionPolicyId(Digest32([0x77; 32])),
        },
        epistemic: EpistemicStatus::KnownKnown,
        absence: None,
        uu,
        validity: ValidityBox::new(vec![]).unwrap(),
        provenance,
        provenance_spill,
        confidentiality: Label::public(),
        origin: Principal::Baseline {
            id: BaselineId::new("base-e2e").unwrap(),
        },
        forecast: None,
        time: stamp,
        determinism: DeterminismClass::Exact,
        supersedes: None,
    };
    Claim::new(draft, &[], TransformCap::assertion(transform)).unwrap()
}

fn handle(req: &Value) -> Value {
    let op = req.get("op").and_then(Value::as_str).unwrap_or("");
    match op {
        "load_refclass" => {
            let toml = req.get("toml").and_then(Value::as_str).unwrap_or("");
            let in_sha = sha256(toml.as_bytes()).to_hex();
            match RefClassRegistry::load(toml.as_bytes()) {
                Ok(reg) => {
                    let list_p8 = refclass_list_json(&reg);
                    canonical::obj([
                        ("count", Value::Int(reg.list().len() as i128)),
                        ("input_sha256", Value::str(in_sha)),
                        ("list_bytes", Value::Int(list_p8.len() as i128)),
                        ("ok", Value::Bool(true)),
                    ])
                }
                Err(r) => canonical::obj([
                    ("code", Value::Int(i128::from(r.code().0))),
                    ("exit", Value::Int(i128::from(r.exit().0))),
                    ("input_sha256", Value::str(in_sha)),
                    ("ok", Value::Bool(false)),
                ]),
            }
        }
        "load_floor" => {
            let toml = req.get("toml").and_then(Value::as_str).unwrap_or("");
            let in_sha = sha256(toml.as_bytes()).to_hex();
            match FloorTable::load(toml.as_bytes()) {
                Ok(tbl) => canonical::obj([
                    ("input_sha256", Value::str(in_sha)),
                    ("ok", Value::Bool(true)),
                    ("world_h_min", Value::str(tbl.h_min("World").to_string())),
                ]),
                Err(r) => canonical::obj([
                    ("code", Value::Int(i128::from(r.code().0))),
                    ("exit", Value::Int(i128::from(r.exit().0))),
                    ("input_sha256", Value::str(in_sha)),
                    ("ok", Value::Bool(false)),
                ]),
            }
        }
        "check_claim" => {
            let reg_toml = req.get("refclass_toml").and_then(Value::as_str).unwrap_or("");
            let fl_toml = req.get("floor_toml").and_then(Value::as_str).unwrap_or("");
            let claim_json = req.get("claim_json").and_then(Value::as_str).unwrap_or("");
            let in_sha = sha256(claim_json.as_bytes()).to_hex();
            let reg = match RefClassRegistry::load(reg_toml.as_bytes()) {
                Ok(r) => r,
                Err(e) => {
                    return canonical::obj([
                        ("code", Value::Int(i128::from(e.code().0))),
                        ("exit", Value::Int(i128::from(e.exit().0))),
                        ("input_sha256", Value::str(in_sha)),
                        ("ok", Value::Bool(false)),
                    ]);
                }
            };
            let floors = match FloorTable::load(fl_toml.as_bytes()) {
                Ok(f) => f,
                Err(e) => {
                    return canonical::obj([
                        ("code", Value::Int(i128::from(e.code().0))),
                        ("exit", Value::Int(i128::from(e.exit().0))),
                        ("input_sha256", Value::str(in_sha)),
                        ("ok", Value::Bool(false)),
                    ]);
                }
            };
            let parsed = match canonical::decode(claim_json.trim().as_bytes()) {
                Ok(v) => v,
                Err(_) => {
                    return canonical::obj([
                        ("code", Value::Int(218)),
                        ("exit", Value::Int(8)),
                        ("input_sha256", Value::str(in_sha)),
                        ("ok", Value::Bool(false)),
                    ]);
                }
            };
            let decision = Digest32::from_value(parsed.get("decision").unwrap()).unwrap();
            let terms_arr = parsed.get("terms").and_then(Value::as_array).unwrap();
            let mut terms = Vec::with_capacity(terms_arr.len());
            let mut rt_ok = true;
            for tv in terms_arr {
                let term = UuTerm::from_value(tv).unwrap();
                // Round-trip through both P-8 JSON and FMT-CLAIM-2 binary body codec.
                let p8 = canonical::to_bytes(&term).unwrap();
                let p8_rt: UuTerm = canonical::from_bytes(&p8).unwrap();
                let c_body = build_world_claim(Some(term.clone()));
                let bin = codec::encode_v2(&c_body).unwrap();
                let codec::DecodedClaim::V2(c_rt) = codec::decode(&bin).unwrap() else {
                    panic!("expected v2");
                };
                if p8_rt != term || c_rt.uu.as_ref() != Some(&term) {
                    rt_ok = false;
                }
                terms.push(term);
            }
            let claim = build_world_claim(if terms.len() == 1 {
                Some(terms[0].clone())
            } else {
                None
            });
            let refs: Vec<&UuTerm> = terms.iter().collect();
            match check_uu(&claim, &refs, &DecisionUse::DecisionCard(decision), &reg, &floors) {
                Ok(()) => canonical::obj([
                    ("input_sha256", Value::str(in_sha)),
                    ("ok", Value::Bool(rt_ok)),
                    ("round_trip", Value::Bool(rt_ok)),
                ]),
                Err(r) => canonical::obj([
                    ("code", Value::Int(i128::from(r.code().0))),
                    ("exit", Value::Int(i128::from(r.exit().0))),
                    ("input_sha256", Value::str(in_sha)),
                    ("ok", Value::Bool(false)),
                    ("round_trip", Value::Bool(rt_ok)),
                ]),
            }
        }
        _ => canonical::obj([
            ("code", Value::Int(110)),
            ("exit", Value::Int(2)),
            ("ok", Value::Bool(false)),
        ]),
    }
}

fn emit(out: &mut impl Write, val: &Value) {
    let bytes = canonical::encode(val).expect("canonical response");
    out.write_all(&bytes).unwrap();
    out.write_all(b"\n").unwrap();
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
        let req = canonical::decode(trimmed.as_bytes()).expect("valid request");
        emit(&mut out, &handle(&req));
    }
    out.flush().unwrap();
}

#[cfg(test)]
mod uu_e2e_harness {
    use super::*;

    #[test]
    fn uu_probe_all_14_fixtures() {
        let valid_toml = include_str!("../../../tests/fixtures/uu/refclass_valid.toml");
        let inverted_toml = include_str!("../../../tests/fixtures/uu/refclass_inverted.toml");
        let bad_eps_toml = include_str!("../../../tests/fixtures/uu/refclass_bad_eps.toml");
        let empty_toml = include_str!("../../../tests/fixtures/uu/refclass_empty.toml");
        let floor_010_toml = include_str!("../../../tests/fixtures/uu/uu_floor_010.toml");
        let floor_dup_toml = include_str!("../../../tests/fixtures/uu/uu_floor_dup.toml");

        let steps: Vec<(&str, Value)> = vec![
            ("load:refclass_valid.toml", canonical::obj([("op", Value::str("load_refclass")), ("toml", Value::str(valid_toml))])),
            ("load:refclass_inverted.toml", canonical::obj([("op", Value::str("load_refclass")), ("toml", Value::str(inverted_toml))])),
            ("load:refclass_bad_eps.toml", canonical::obj([("op", Value::str("load_refclass")), ("toml", Value::str(bad_eps_toml))])),
            ("load:refclass_empty.toml", canonical::obj([("op", Value::str("load_refclass")), ("toml", Value::str(empty_toml))])),
            ("load:uu_floor_010.toml", canonical::obj([("op", Value::str("load_floor")), ("toml", Value::str(floor_010_toml))])),
            ("load:uu_floor_dup.toml", canonical::obj([("op", Value::str("load_floor")), ("toml", Value::str(floor_dup_toml))])),
            ("check:claim_missing_uu.json", canonical::obj([
                ("claim_json", Value::str(include_str!("../../../tests/fixtures/uu/claim_missing_uu.json"))),
                ("floor_toml", Value::str(valid_toml)),
                ("op", Value::str("check_claim")),
                ("refclass_toml", Value::str(valid_toml)),
            ])),
            ("check:claim_two_terms.json", canonical::obj([
                ("claim_json", Value::str(include_str!("../../../tests/fixtures/uu/claim_two_terms.json"))),
                ("floor_toml", Value::str(valid_toml)),
                ("op", Value::str("check_claim")),
                ("refclass_toml", Value::str(valid_toml)),
            ])),
            ("check:claim_catchall_049.json", canonical::obj([
                ("claim_json", Value::str(include_str!("../../../tests/fixtures/uu/claim_catchall_049.json"))),
                ("floor_toml", Value::str(valid_toml)),
                ("op", Value::str("check_claim")),
                ("refclass_toml", Value::str(valid_toml)),
            ])),
            ("check:claim_catchall_050.json", canonical::obj([
                ("claim_json", Value::str(include_str!("../../../tests/fixtures/uu/claim_catchall_050.json"))),
                ("floor_toml", Value::str(valid_toml)),
                ("op", Value::str("check_claim")),
                ("refclass_toml", Value::str(valid_toml)),
            ])),
            ("check:claim_floor010_009.json", canonical::obj([
                ("claim_json", Value::str(include_str!("../../../tests/fixtures/uu/claim_floor010_009.json"))),
                ("floor_toml", Value::str(floor_010_toml)),
                ("op", Value::str("check_claim")),
                ("refclass_toml", Value::str(valid_toml)),
            ])),
            ("check:claim_floor010_010.json", canonical::obj([
                ("claim_json", Value::str(include_str!("../../../tests/fixtures/uu/claim_floor010_010.json"))),
                ("floor_toml", Value::str(floor_010_toml)),
                ("op", Value::str("check_claim")),
                ("refclass_toml", Value::str(valid_toml)),
            ])),
            ("check:claim_flipmargin_joint.json", canonical::obj([
                ("claim_json", Value::str(include_str!("../../../tests/fixtures/uu/claim_flipmargin_joint.json"))),
                ("floor_toml", Value::str(empty_toml)),
                ("op", Value::str("check_claim")),
                ("refclass_toml", Value::str(empty_toml)),
            ])),
            ("check:claim_seedless_catchall.json", canonical::obj([
                ("claim_json", Value::str(include_str!("../../../tests/fixtures/uu/claim_seedless_catchall.json"))),
                ("floor_toml", Value::str(empty_toml)),
                ("op", Value::str("check_claim")),
                ("refclass_toml", Value::str(empty_toml)),
            ])),
        ];

        for (_step, req) in steps {
            let resp = handle(&req);
            let bytes = canonical::encode(&resp).unwrap();
            println!("UU_RESP:{}", std::str::from_utf8(&bytes).unwrap());
        }
    }
}
