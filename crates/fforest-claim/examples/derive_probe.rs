//! BD-050 E2E probe for `fforest-claim::derive` over the six DAG fixtures in
//! `tests/fixtures/derive/` (pure stdin/stdout NDJSON processor + `#[test]`
//! fallback via `include_str!`; INV-CX-1 clean: zero `std::{fs,env,net,time}`,
//! zero calls to capability-gated `::verified` or `TransformCap::leaf`).
#![forbid(unsafe_code)]

use std::io::{self, BufRead, Write};

use fforest_claim::claim::assess::{AssessAt, AssessEvidence, StateFacts, assess};
use fforest_claim::claim::interval::{
    ClaimInterval, IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope,
};
use fforest_claim::claim::provenance::ProvenanceNode;
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::{Additivity, ExtBy, SpatialSupport, Support, TemporalSupport};
use fforest_claim::claim::{Claim, ClaimDraft, EdgeKind, EpistemicStatus, TransformCap};
use fforest_claim::derive::{
    AssessmentContext, DeriveInput, DeriveSpec, IdentificationFallback, Transform, TransformKind,
    VerbScope, derive,
};
use fforest_claim::measurand::MeasurandFamily;
use fforest_core::authz::{
    Label, LabelTier, LicenceSet, LicenceTierKey, OcapEntry, PossessionMode, StatutoryFlag,
    SubjectScope,
};
use fforest_core::canonical::{self, Value, obj};
use fforest_core::data_contract::RowState;
use fforest_core::ids::{
    Anchor, AnchorPoint, AnchorRef, BaselineId, CELL_CLAIM, Digest32, FamilyDigest, HostId,
    LandbaseId, MethodEditionId, NationId, PolicyDigest, Principal, ProjectionPolicyId,
    RealizationSpaceId, StandId, SubjectRef, TenantId, TruthCommitment, WorldId, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::{REF_210, Refusal};
use fforest_core::sha256::sha256;
use fforest_core::time::{
    ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeInterval, TimeSource,
};
use fforest_core::units::{
    BasisSet, BasisTag, ExactQty, Interval, MeasUnit, MeasurandId, QtySpec, QuantityKind,
    RuleEditionId, ValidityBox,
};

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn fixed_time() -> ForestTime {
    ForestTime::from_micros(1_700_000_000_000_000)
}

fn default_at() -> AssessAt {
    AssessAt {
        as_of: fixed_time(),
        anchor: Anchor::new(vec![]).unwrap(),
        policy: PolicyDigest(d(0x11)),
    }
}

fn neutral_facts() -> StateFacts {
    StateFacts {
        rows: RowState::Emitted,
        applicable: true,
        expires: None,
        landbase: Some(LandbaseId(d(0x21))),
        source_revised: false,
        conflicted: false,
        straddles: false,
    }
}

fn stamp() -> TemporalStamp {
    let t0 = fixed_time();
    let t1 = ForestTime::from_micros(1_700_086_400_000_000);
    let tb = TimeBounds::new(
        t0,
        ForestTime::from_micros(1_700_000_100_000_000),
        TimeEvidence {
            source: TimeSource::Publisher,
            receipt: None,
        },
    )
    .unwrap();
    TemporalStamp {
        valid: Interval::new(t0, t1).unwrap(),
        collected: None,
        available: tb,
        recorded: RecordRef {
            cell: CELL_CLAIM,
            seq: 1,
            at: tb,
        },
        vintage: None,
    }
}

fn mass_meas(method: &str) -> MeasurandId {
    let mut bases = BasisSet::new();
    bases.insert(BasisTag::Green);
    MeasurandId {
        kind: QuantityKind::Mass,
        method: MethodEditionId::new(method).unwrap(),
        bases,
    }
}

fn stand_support() -> Support {
    Support {
        landbase: Some(LandbaseId(d(0x21))),
        space: SpatialSupport::Stand(StandId::new("ST-PROBE").unwrap()),
        time: TemporalSupport::Instant(fixed_time()),
        cluster: None,
    }
}

fn leaf_claim(
    tag: u8,
    world: WorldKind,
    repr: Representation,
    confidentiality: Label,
) -> (Claim, fforest_claim::claim::ClaimAssessment) {
    let meas = mass_meas("probe-green-v1");
    let tf = d(tag);
    let prov = ProvenanceNode::from_edges(vec![], tf, vec![], vec![])
        .unwrap()
        .into_parts()
        .0;
    let draft = ClaimDraft {
        world,
        subject: SubjectRef(d(tag)),
        measurand: meas.clone(),
        family: MeasurandFamily::World,
        qty: QtySpec {
            unit: MeasUnit(1),
            bases: meas.bases,
            scale: Some(0),
        },
        support: stand_support(),
        additivity: Additivity::Extensive { by: ExtBy::Mass },
        repr,
        epistemic: EpistemicStatus::KnownKnown,
        absence: None,
        uu: None,
        validity: ValidityBox::new(vec![]).unwrap(),
        provenance: prov,
        provenance_spill: None,
        confidentiality,
        origin: Principal::Baseline {
            id: BaselineId::new("derive-probe").unwrap(),
        },
        forecast: None,
        time: stamp(),
        determinism: DeterminismClass::Exact,
        supersedes: None,
    };
    let claim = Claim::new(draft, &[], TransformCap::assertion(tf)).unwrap();
    let facts = neutral_facts();
    let assessment = assess(
        &claim,
        default_at(),
        &[],
        &AssessEvidence {
            calibration: &[],
            acts: &[],
            facts: &facts,
        },
    )
    .unwrap();
    (claim, assessment)
}

fn spec(tag: u8, family: MeasurandFamily, repr: Representation) -> DeriveSpec {
    let meas = mass_meas("probe-green-v1");
    DeriveSpec {
        subject: SubjectRef(d(tag)),
        measurand: meas.clone(),
        family,
        qty: QtySpec {
            unit: MeasUnit(1),
            bases: meas.bases,
            scale: Some(0),
        },
        support: stand_support(),
        additivity: Additivity::Extensive { by: ExtBy::Mass },
        repr,
        epistemic: EpistemicStatus::KnownKnown,
        absence: None,
        uu: None,
        validity: ValidityBox::new(vec![]).unwrap(),
        origin: Principal::Baseline {
            id: BaselineId::new("derive-probe").unwrap(),
        },
        forecast: None,
        time: stamp(),
        determinism: DeterminismClass::Exact,
        supersedes: None,
        docs: vec![],
    }
}

fn proj(v: i128) -> Representation {
    Representation::Projected {
        value: ExactQty::new(v, 0, MeasUnit(1)),
        policy: ProjectionPolicyId(d(0x99)),
    }
}

fn parse_world(v: &Value) -> WorldKind {
    match v.get("kind").and_then(Value::as_str).unwrap_or("Real") {
        "Shadow" => WorldKind::Shadow {
            tenant: TenantId::new(v.get("tenant").and_then(Value::as_str).unwrap_or("ten-a"))
                .unwrap(),
        },
        "Sim" => {
            let seed = v.get("seed").and_then(Value::as_int).unwrap_or(1) as u8;
            let wname = v.get("world").and_then(Value::as_str).unwrap_or("w1");
            WorldKind::Sim {
                world: WorldId(Digest32::derive("BD050-PROBE/world", wname.as_bytes())),
                truth: TruthCommitment::new(
                    FamilyDigest(d(seed)),
                    d(seed.wrapping_add(1)),
                    vec![],
                    HostId::new("host-1").unwrap(),
                )
                .unwrap(),
            }
        }
        "Replay" => {
            let at_us = v.get("at").and_then(Value::as_int).unwrap_or(100) as i64;
            let wit = v.get("witness").and_then(Value::as_int).unwrap_or(1) as u8;
            WorldKind::Replay {
                as_of: AnchorRef::new(AnchorPoint::new(
                    ForestTime::from_micros(at_us),
                    Anchor::new(vec![]).unwrap(),
                    Some(d(wit)),
                )),
            }
        }
        _ => WorldKind::Real {
            tenant: TenantId::new(v.get("tenant").and_then(Value::as_str).unwrap_or("ten-a"))
                .unwrap(),
        },
    }
}

fn handle(line: &str) -> Value {
    let in_sha = sha256(line.as_bytes()).to_hex();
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
    let case = req.get("case").and_then(Value::as_str).unwrap_or("unknown");
    let facts = neutral_facts();
    let ctx = AssessmentContext {
        at: default_at(),
        facts: &facts,
        own_calibration: &[],
    };

    match case {
        "dag_three_level" => {
            let w = WorldKind::Real {
                tenant: TenantId::new("ten-a").unwrap(),
            };
            let verb = VerbScope {
                world: w.clone(),
                tenant: Some(TenantId::new("ten-a").unwrap()),
                scope: d(0xAA),
            };
            let (l1, a1) = leaf_claim(1, w.clone(), proj(10), Label::public());
            let (l2, a2) = leaf_claim(2, w, proj(20), Label::public());
            let mid_tf = Transform {
                digest: d(0x31),
                kind: TransformKind::DesignEstimator,
                estimator: None,
                fallback: None,
                certified_enclosure: None,
            };
            let mid = derive(
                spec(3, MeasurandFamily::World, proj(30)),
                &[
                    DeriveInput::new(&l1, &a1, EdgeKind::Value),
                    DeriveInput::new(&l2, &a2, EdgeKind::Selection),
                ],
                &mid_tf,
                &verb,
                &[],
                &ctx,
            )
            .unwrap();
            let rule = RuleEditionId(
                req.get("rule")
                    .and_then(Value::as_str)
                    .unwrap_or("contract.v1")
                    .to_string(),
            );
            let root_tf = Transform {
                digest: d(0x32),
                kind: TransformKind::ExactRenderer { rule: rule.clone() },
                estimator: None,
                fallback: None,
                certified_enclosure: None,
            };
            let root = derive(
                spec(4, MeasurandFamily::Contract { rule }, proj(30)),
                &[DeriveInput::new(&mid.claim, &mid.assessment, EdgeKind::Value)],
                &root_tf,
                &verb,
                &[],
                &ctx,
            )
            .unwrap();
            let fam = match root.claim.family {
                MeasurandFamily::Contract { .. } => "Contract",
                _ => "Other",
            };
            obj([
                ("depth", Value::Int(3)),
                ("evidence", Value::str(format!("{:?}", root.claim.evidence()))),
                ("family", Value::str(fam)),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(true)),
                ("step", Value::str(case)),
            ])
        }
        "dag_world_mismatch" => {
            let pairs = req
                .get("pairs")
                .and_then(Value::as_array)
                .unwrap_or(&[]);
            let mut all_114 = true;
            let mut checked = 0i128;
            for p in pairs {
                let wa = parse_world(p.get("a").unwrap());
                let wb = parse_world(p.get("b").unwrap());
                let exp_w = p.get("expect_where").and_then(Value::as_str).unwrap_or("");
                let (c1, a1) = leaf_claim(11, wa.clone(), proj(1), Label::public());
                let (c2, a2) = leaf_claim(12, wb, proj(2), Label::public());
                let verb = VerbScope {
                    world: wa,
                    tenant: None,
                    scope: d(0xAA),
                };
                let tf = Transform {
                    digest: d(0x33),
                    kind: TransformKind::Preserve,
                    estimator: None,
                    fallback: None,
                    certified_enclosure: None,
                };
                match derive(
                    spec(13, MeasurandFamily::World, proj(3)),
                    &[
                        DeriveInput::new(&c1, &a1, EdgeKind::Value),
                        DeriveInput::new(&c2, &a2, EdgeKind::Value),
                    ],
                    &tf,
                    &verb,
                    &[],
                    &ctx,
                ) {
                    Err(r) if r.code().0 == 114 && r.exit().0 == 3 && r.where_().as_str() == exp_w => {
                        checked += 1;
                    }
                    _ => all_114 = false,
                }
            }
            obj([
                ("checked_pairs", Value::Int(checked)),
                ("code", Value::Int(114)),
                ("exit", Value::Int(3)),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(all_114 && checked == pairs.len() as i128)),
                ("step", Value::str(case)),
            ])
        }
        "dag_audit_mnpi" => {
            let w = WorldKind::Real {
                tenant: TenantId::new("ten-a").unwrap(),
            };
            let verb = VerbScope {
                world: w.clone(),
                tenant: Some(TenantId::new("ten-a").unwrap()),
                scope: d(0xAA),
            };
            let mut audit_label = Label::public();
            audit_label.tier = LabelTier::Mnpi;
            audit_label
                .tenants
                .insert(TenantId::new("secret-co").unwrap());
            audit_label.ocap.insert(OcapEntry {
                nation: NationId::new("nation-alpha").unwrap(),
                agreement: Some(d(0x41)),
                mode: PossessionMode::Custodial,
                scope: SubjectScope::default(),
                rights: ["read".to_string()].into_iter().collect(),
            });
            audit_label.licences = LicenceSet {
                tiers: [LicenceTierKey::T4].into_iter().collect(),
                sources: Default::default(),
            };
            audit_label.statutory.insert(StatutoryFlag::FiaTpoProtected);

            let (val_c, val_a) = leaf_claim(21, w.clone(), proj(10), Label::public());
            let (aud_c, aud_a) = leaf_claim(22, w, proj(99), audit_label);
            let tf = Transform {
                digest: d(0x34),
                kind: TransformKind::Preserve,
                estimator: None,
                fallback: None,
                certified_enclosure: None,
            };
            let out = derive(
                spec(23, MeasurandFamily::World, proj(10)),
                &[
                    DeriveInput::new(&val_c, &val_a, EdgeKind::Value),
                    DeriveInput::new(&aud_c, &aud_a, EdgeKind::Audit),
                ],
                &tf,
                &verb,
                &[],
                &ctx,
            )
            .unwrap();
            let c = &out.claim.confidentiality;
            let passed = c.tier == LabelTier::Mnpi
                && c.tenants.contains(&TenantId::new("secret-co").unwrap())
                && !c.ocap.is_empty()
                && c.licences.tiers.contains(&LicenceTierKey::T4)
                && c.statutory.contains(&StatutoryFlag::FiaTpoProtected);
            obj([
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(passed)),
                ("step", Value::str(case)),
                ("tier", Value::str(format!("{:?}", c.tier))),
            ])
        }
        "dag_ensemble_spaces" => {
            let w = WorldKind::Real {
                tenant: TenantId::new("ten-a").unwrap(),
            };
            let verb = VerbScope {
                world: w.clone(),
                tenant: Some(TenantId::new("ten-a").unwrap()),
                scope: d(0xAA),
            };
            let s_a = RealizationSpaceId(d(17));
            let s_b = RealizationSpaceId(d(34));
            let (ea1, aa1) = leaf_claim(
                31,
                w.clone(),
                Representation::Ensemble {
                    space: s_a,
                    artifact: d(0xE1),
                },
                Label::public(),
            );
            let (ea2, aa2) = leaf_claim(
                32,
                w.clone(),
                Representation::Ensemble {
                    space: s_a,
                    artifact: d(0xE2),
                },
                Label::public(),
            );
            let (eb1, ab1) = leaf_claim(
                33,
                w,
                Representation::Ensemble {
                    space: s_b,
                    artifact: d(0xE3),
                },
                Label::public(),
            );
            let tf = Transform {
                digest: d(0x35),
                kind: TransformKind::Preserve,
                estimator: None,
                fallback: None,
                certified_enclosure: None,
            };
            let aligned = [0u64, 1, 2, 3];
            let misaligned = [0u64, 1, 5, 3];
            let shared_ok = derive(
                spec(
                    34,
                    MeasurandFamily::World,
                    Representation::Ensemble {
                        space: s_a,
                        artifact: d(0xE4),
                    },
                ),
                &[
                    DeriveInput::new(&ea1, &aa1, EdgeKind::Value).with_indices(&aligned),
                    DeriveInput::new(&ea2, &aa2, EdgeKind::Value).with_indices(&aligned),
                ],
                &tf,
                &verb,
                &[],
                &ctx,
            )
            .is_ok();
            let cross_err = derive(
                spec(
                    35,
                    MeasurandFamily::World,
                    Representation::Ensemble {
                        space: s_a,
                        artifact: d(0xE5),
                    },
                ),
                &[
                    DeriveInput::new(&ea1, &aa1, EdgeKind::Value).with_indices(&aligned),
                    DeriveInput::new(&eb1, &ab1, EdgeKind::Value).with_indices(&aligned),
                ],
                &tf,
                &verb,
                &[],
                &ctx,
            )
            .unwrap_err();
            let mis_err = derive(
                spec(
                    36,
                    MeasurandFamily::World,
                    Representation::Ensemble {
                        space: s_a,
                        artifact: d(0xE6),
                    },
                ),
                &[
                    DeriveInput::new(&ea1, &aa1, EdgeKind::Value).with_indices(&aligned),
                    DeriveInput::new(&ea2, &aa2, EdgeKind::Value).with_indices(&misaligned),
                ],
                &tf,
                &verb,
                &[],
                &ctx,
            )
            .unwrap_err();
            let passed = shared_ok
                && cross_err.code().0 == 244
                && cross_err.exit().0 == 3
                && cross_err.fix_hint().contains(&s_a.0.to_hex())
                && cross_err.fix_hint().contains(&s_b.0.to_hex())
                && mis_err.code().0 == 244
                && mis_err.exit().0 == 3
                && mis_err.where_().as_str().ends_with("/r=2");
            obj([
                ("cross_code", Value::Int(i128::from(cross_err.code().0))),
                ("input_sha256", Value::str(in_sha)),
                ("misaligned_code", Value::Int(i128::from(mis_err.code().0))),
                ("ok", Value::Bool(passed)),
                ("shared_ok", Value::Bool(shared_ok)),
                ("step", Value::str(case)),
            ])
        }
        "dag_contract_calibration" => {
            let w = WorldKind::Real {
                tenant: TenantId::new("ten-a").unwrap(),
            };
            let verb = VerbScope {
                world: w.clone(),
                tenant: Some(TenantId::new("ten-a").unwrap()),
                scope: d(0xAA),
            };
            let (l1, a1) = leaf_claim(41, w, proj(10), Label::public());
            let rule = RuleEditionId("contract.v1".into());
            let c_tf = Transform {
                digest: d(0x36),
                kind: TransformKind::ExactRenderer { rule: rule.clone() },
                estimator: None,
                fallback: None,
                certified_enclosure: None,
            };
            let w_tf = Transform {
                digest: d(0x37),
                kind: TransformKind::Preserve,
                estimator: None,
                fallback: None,
                certified_enclosure: None,
            };
            let c_out = derive(
                spec(42, MeasurandFamily::Contract { rule }, proj(10)),
                &[DeriveInput::new(&l1, &a1, EdgeKind::Value)],
                &c_tf,
                &verb,
                &[],
                &ctx,
            )
            .unwrap();
            let w_out = derive(
                spec(43, MeasurandFamily::World, proj(10)),
                &[DeriveInput::new(&l1, &a1, EdgeKind::Value)],
                &w_tf,
                &verb,
                &[],
                &ctx,
            )
            .unwrap();
            let passed = c_out.assessment.calibration().len() == 1
                && w_out.assessment.calibration().len() == 1
                && matches!(c_out.claim.family, MeasurandFamily::Contract { .. })
                && matches!(w_out.claim.family, MeasurandFamily::World);
            obj([
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(passed)),
                ("step", Value::str(case)),
            ])
        }
        "dag_refused_fallback" => {
            let w = WorldKind::Real {
                tenant: TenantId::new("ten-a").unwrap(),
            };
            let verb = VerbScope {
                world: w.clone(),
                tenant: Some(TenantId::new("ten-a").unwrap()),
                scope: d(0xAA),
            };
            let ref_in = Refusal::at(REF_210, "domain.input").unwrap();
            let (rc, ra) = leaf_claim(51, w, Representation::Refused(ref_in), Label::public());
            let tf_none = Transform {
                digest: d(0x38),
                kind: TransformKind::Preserve,
                estimator: None,
                fallback: None,
                certified_enclosure: None,
            };
            let out_none = derive(
                spec(52, MeasurandFamily::World, proj(10)),
                &[DeriveInput::new(&rc, &ra, EdgeKind::Value)],
                &tf_none,
                &verb,
                &[],
                &ctx,
            )
            .unwrap();
            let tf_manski = Transform {
                digest: d(0x39),
                kind: TransformKind::Preserve,
                estimator: None,
                fallback: Some(IdentificationFallback::ManskiBounds),
                certified_enclosure: None,
            };
            let pi_repr = Representation::Interval(
                ClaimInterval::new(
                    IntervalEnds::Closed {
                        lo: ExactQty::new(10, 0, MeasUnit(1)),
                        hi: ExactQty::new(40, 0, MeasUnit(1)),
                    },
                    IntervalKind::PartialIdentification,
                    None,
                    IntervalMetadata {
                        target: d(1),
                        population: d(2),
                        horizon: TimeInterval::new(
                            fixed_time(),
                            ForestTime::from_micros(1_700_086_400_000_000),
                        )
                        .unwrap(),
                        conditioning: d(3),
                        method: d(4),
                        scope: IntervalScope::Marginal,
                    },
                    MeasUnit(1),
                )
                .unwrap(),
            );
            let out_fb = derive(
                spec(53, MeasurandFamily::World, pi_repr),
                &[DeriveInput::new(&rc, &ra, EdgeKind::Value)],
                &tf_manski,
                &verb,
                &[],
                &ctx,
            )
            .unwrap();
            let passed = matches!(out_none.claim.repr, Representation::Refused(_))
                && matches!(
                    &out_fb.claim.repr,
                    Representation::Interval(iv) if iv.kind() == IntervalKind::PartialIdentification
                );
            obj([
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(passed)),
                ("step", Value::str(case)),
            ])
        }
        _ => obj([
            ("code", Value::Int(110)),
            ("exit", Value::Int(2)),
            ("input_sha256", Value::str(in_sha)),
            ("ok", Value::Bool(false)),
            ("step", Value::str(case)),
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
mod derive_e2e_harness {
    use super::*;

    #[test]
    fn derive_probe_all_fixtures() {
        let fixtures = [
            include_str!("../../../tests/fixtures/derive/dag_three_level.json"),
            include_str!("../../../tests/fixtures/derive/dag_world_mismatch.json"),
            include_str!("../../../tests/fixtures/derive/dag_audit_mnpi.json"),
            include_str!("../../../tests/fixtures/derive/dag_ensemble_spaces.json"),
            include_str!("../../../tests/fixtures/derive/dag_contract_calibration.json"),
            include_str!("../../../tests/fixtures/derive/dag_refused_fallback.json"),
        ];
        for raw in fixtures {
            let resp = handle(raw.trim());
            let bytes = canonical::encode(&resp).unwrap();
            println!("DERIVE_RESP:{}", std::str::from_utf8(&bytes).unwrap());
            assert_eq!(resp.get("ok"), Some(&Value::Bool(true)));
        }
    }
}
