//! BD-046 E2E probe: pure stdin/stdout NDJSON processor for `MeasurandFamily`,
//! NL-9 transforms, G-MEAS `check_mix` / `check_edition_mix`, INV-CLAIM-4
//! `check_construction` (104/114), FMT-CAUSAL-1 `admit`, `paired_mean` KAT,
//! and `BranchRef::of` (INV-CX-1: zero `std::{fs,net,env,time}`).
#![forbid(unsafe_code)]

use std::io::{self, BufRead, Write};

use fforest_claim::claim::interval::{
    ClaimInterval, IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope,
};
use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
use fforest_claim::measurand::causal::{
    self, AssignUnit, Assignment, CausalDraft, CausalEvidence, Identification, Interference,
    OverlapResult, TransportResult,
};
use fforest_claim::measurand::{
    FamilyTransform, MeasurandFamily, change_family, check_construction, check_mix,
};
use fforest_core::canonical::{self, Value, obj};
use fforest_core::ids::{
    Anchor, AnchorPoint, AnchorRef, BranchRef, BranchSpec, CardId, CodeClassId, CodeId, Digest32,
    DrawId, DrawKey, FamilyDigest, HostId, InterventionId, JustificationId, MethodEditionId,
    RegionId, Sha256, TenantId, TruthCommitment, Url, WorldId, WorldKind,
};
use fforest_core::money::wide::WorkBudget;
use fforest_core::sha256::sha256;
use fforest_core::snapshot::DocRef;
use fforest_core::time::{ForestTime, SeasonMask, TimeInterval};
use fforest_core::units::{
    AxisBound, AxisKey, Basis, CardForm, CardSupport, ConversionCard, EvidenceClass, ExactQty,
    MappingIndex, MassGreen, MeasUnit, MeasurandId, MeasurandMapping, QuantityKind, Ratio,
    RuleEditionId, UnitRegistry, ValidityBox,
};

fn d(n: u8) -> Digest32 {
    Digest32([n; 32])
}

fn unit_registry() -> UnitRegistry {
    UnitRegistry::embedded().unwrap()
}

fn sample_outcome(method: &str) -> MeasurandId {
    MeasurandId::new(
        QuantityKind::Mass,
        MethodEditionId(method.into()),
        MassGreen::tags(),
    )
    .unwrap()
}

fn sample_horizon() -> TimeInterval {
    TimeInterval::new(ForestTime::from_micros(0), ForestTime::from_micros(10)).unwrap()
}

fn sample_interval(kind: IntervalKind) -> ClaimInterval {
    ClaimInterval::new(
        IntervalEnds::Closed {
            lo: ExactQty::new(1, 0, MeasUnit(1)),
            hi: ExactQty::new(5, 0, MeasUnit(1)),
        },
        kind,
        if matches!(
            kind,
            IntervalKind::Enclosure | IntervalKind::PartialIdentification
        ) {
            None
        } else {
            Some(Ratio::from_parts(4, 5).unwrap())
        },
        IntervalMetadata {
            target: d(4),
            population: d(3),
            horizon: sample_horizon(),
            conditioning: d(5),
            method: d(6),
            scope: IntervalScope::Marginal,
        },
        MeasUnit(1),
    )
    .unwrap()
}

fn sample_causal_draft() -> CausalDraft {
    CausalDraft {
        treatment: d(1),
        comparator: d(2),
        outcome: sample_outcome("tally.v1"),
        population: d(3),
        horizon: sample_horizon(),
        assignment: Assignment::Randomized {
            unit: AssignUnit::Individual,
            blocks: Some(d(7)),
            protocol: d(8),
        },
        interference: Interference::Absent {
            why: JustificationId(d(9)),
        },
        estimator: d(10),
        identification: Identification::Randomization,
        transport: None,
        uncertainty: sample_interval(IntervalKind::Confidence),
    }
}

fn sample_card(from: MeasurandId, to: MeasurandId) -> ConversionCard {
    ConversionCard::new(
        CardId("e2e-card".into()),
        from,
        to,
        CardSupport {
            species_group: CodeId("pine".into()),
            product: None,
            region: RegionId("se".into()),
            diameter_class: None,
            season: SeasonMask::ALL_YEAR,
            mill: None,
        },
        CardForm::Constant(ExactQty::new(1, 0, MeasUnit(1))),
        None,
        EvidenceClass::Derived,
        ValidityBox::new(vec![(
            AxisKey::Code(CodeClassId("species".into())),
            AxisBound::Codes([CodeId("pine".into())].into_iter().collect()),
        )])
        .unwrap(),
        DocRef::ReferenceOnly {
            sha256: Sha256([2; 32]),
            locator: Url::parse("urn:test:e2e-card").unwrap(),
            licence: fforest_core::data_contract::LicenceTier::T1PublicDomain,
        },
    )
    .unwrap()
}

fn sample_support(sealed: bool) -> Support {
    Support::new(
        None,
        if sealed {
            SpatialSupport::SealedWorld {
                family: FamilyDigest(d(20)),
                draw: DrawId(d(21)),
            }
        } else {
            SpatialSupport::NonSpatial
        },
        TemporalSupport::Atemporal,
        None,
    )
    .unwrap()
}

fn sample_sim() -> WorldKind {
    WorldKind::Sim {
        world: WorldId(d(22)),
        truth: TruthCommitment::new(FamilyDigest(d(20)), d(23), vec![], HostId("sealer".into()))
            .unwrap(),
    }
}

fn parse_family(name: &str, ev_id: Digest32) -> MeasurandFamily {
    match name {
        "World" => MeasurandFamily::World,
        "ContractA" => MeasurandFamily::Contract {
            rule: RuleEditionId("rule.a".into()),
        },
        "ContractB" => MeasurandFamily::Contract {
            rule: RuleEditionId("rule.b".into()),
        },
        "Counterfactual" => MeasurandFamily::Counterfactual {
            branch: BranchRef(d(1)),
        },
        "PopulationEffect" => MeasurandFamily::PopulationEffect { evidence: ev_id },
        "ModelContrast" => MeasurandFamily::ModelContrast {
            branch: BranchRef(d(1)),
        },
        _ => MeasurandFamily::World,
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
            ]);
        }
    };
    let step = req.get("step").and_then(Value::as_str).unwrap_or("unknown");
    let op = req.get("op").and_then(Value::as_str).unwrap_or("");
    let rec = CausalEvidence::new(sample_causal_draft()).unwrap();
    let adm = causal::admit(&rec, d(3), None, None).unwrap();

    match op {
        "change_family" => {
            let from = parse_family(
                req.get("from").and_then(Value::as_str).unwrap_or("World"),
                adm.evidence_id(),
            );
            let to = parse_family(
                req.get("to").and_then(Value::as_str).unwrap_or("World"),
                adm.evidence_id(),
            );
            let rule_a = RuleEditionId("rule.a".into());
            let card = sample_card(sample_outcome("tally.v1"), sample_outcome("tally.v2"));
            let via = match req.get("via").and_then(Value::as_str).unwrap_or("none") {
                "none" => None,
                "renderer_a" => Some(FamilyTransform::Renderer { rule: &rule_a }),
                "card" => Some(FamilyTransform::Card(&card)),
                "causal" => Some(FamilyTransform::Causal(&adm)),
                "branch" => Some(FamilyTransform::Branch(BranchRef(d(1)))),
                _ => None,
            };
            match change_family(&from, &to, via) {
                Ok(()) => obj([
                    ("input_sha256", Value::str(in_sha)),
                    ("ok", Value::Bool(true)),
                    ("step", Value::str(step)),
                ]),
                Err(r) => obj([
                    ("code", Value::Int(i128::from(r.code().0))),
                    ("exit", Value::Int(i128::from(r.exit().0))),
                    ("input_sha256", Value::str(in_sha)),
                    ("ok", Value::Bool(false)),
                    ("step", Value::str(step)),
                ]),
            }
        }
        "check_mix" => {
            let mode = req.get("mode").and_then(Value::as_str).unwrap_or("");
            let m1 = sample_outcome("tally.v1");
            let m2 = sample_outcome("tally.v2");
            let w = MeasurandFamily::World;
            let rule = RuleEditionId("rule.a".into());
            let contract = MeasurandFamily::Contract { rule: rule.clone() };
            let mut idx = MappingIndex::new();
            let res = match mode {
                "edition_unmapped" => check_mix((&w, &m1), (&w, &m2), None, &idx),
                "edition_mapped" => {
                    let map = MeasurandMapping::new(sample_card(m1.clone(), m2.clone())).unwrap();
                    map.register(&mut idx).unwrap();
                    check_mix((&w, &m1), (&w, &m2), None, &idx)
                }
                "edition_reversed" => {
                    let map = MeasurandMapping::new(sample_card(m1.clone(), m2.clone())).unwrap();
                    map.register(&mut idx).unwrap();
                    check_mix((&w, &m2), (&w, &m1), None, &idx)
                }
                "family_no_renderer" => check_mix((&w, &m1), (&contract, &m1), None, &idx),
                "family_with_renderer" => check_mix((&w, &m1), (&contract, &m1), Some(&rule), &idx),
                _ => check_mix((&w, &m1), (&w, &m1), None, &idx),
            };
            match res {
                Ok(_) => obj([
                    ("input_sha256", Value::str(in_sha)),
                    ("ok", Value::Bool(true)),
                    ("step", Value::str(step)),
                ]),
                Err(r) => obj([
                    ("code", Value::Int(i128::from(r.code().0))),
                    ("exit", Value::Int(i128::from(r.exit().0))),
                    ("input_sha256", Value::str(in_sha)),
                    ("ok", Value::Bool(false)),
                    ("step", Value::str(step)),
                ]),
            }
        }
        "check_construction" => {
            let mode = req.get("mode").and_then(Value::as_str).unwrap_or("");
            let real = WorldKind::Real {
                tenant: TenantId::new("t1").unwrap(),
            };
            let replay = WorldKind::Replay {
                as_of: AnchorRef::new(AnchorPoint::new(
                    ForestTime::from_micros(0),
                    Anchor::new(vec![]).unwrap(),
                    None,
                )),
            };
            let cf = MeasurandFamily::Counterfactual {
                branch: BranchRef(d(1)),
            };
            let res = match mode {
                "sealed_real_114" => check_construction(
                    &MeasurandFamily::World,
                    &sample_support(true),
                    &real,
                    &EvidenceClass::Derived,
                    None,
                ),
                "sealed_replay_114" => check_construction(
                    &MeasurandFamily::World,
                    &sample_support(true),
                    &replay,
                    &EvidenceClass::Derived,
                    None,
                ),
                "sealed_sim_ok" => check_construction(
                    &cf,
                    &sample_support(true),
                    &sample_sim(),
                    &EvidenceClass::Derived,
                    None,
                ),
                "real_cf_measured_104" => check_construction(
                    &cf,
                    &sample_support(false),
                    &real,
                    &EvidenceClass::Measured,
                    None,
                ),
                "real_cf_elicited_ok" => check_construction(
                    &cf,
                    &sample_support(false),
                    &real,
                    &EvidenceClass::Elicited,
                    None,
                ),
                _ => Ok(()),
            };
            match res {
                Ok(()) => obj([
                    ("input_sha256", Value::str(in_sha)),
                    ("ok", Value::Bool(true)),
                    ("step", Value::str(step)),
                ]),
                Err(r) => obj([
                    ("code", Value::Int(i128::from(r.code().0))),
                    ("exit", Value::Int(i128::from(r.exit().0))),
                    ("input_sha256", Value::str(in_sha)),
                    ("ok", Value::Bool(false)),
                    ("step", Value::str(step)),
                ]),
            }
        }
        "causal_admit" => {
            let mode = req.get("mode").and_then(Value::as_str).unwrap_or("");
            let res = match mode {
                "randomized_ok" => causal::admit(&rec, d(3), None, None).map(|_| ()),
                "unidentified_104" => {
                    let mut v = sample_causal_draft();
                    v.identification = Identification::Unidentified;
                    causal::admit(&CausalEvidence::new(v).unwrap(), d(3), None, None).map(|_| ())
                }
                "obs_randomization_104" => {
                    let mut v = sample_causal_draft();
                    v.assignment = Assignment::Observational {
                        unit: AssignUnit::Individual,
                    };
                    causal::admit(&CausalEvidence::new(v).unwrap(), d(3), None, None).map(|_| ())
                }
                "unmodelled_interference_104" => {
                    let mut v = sample_causal_draft();
                    v.interference = Interference::Unmodelled;
                    causal::admit(&CausalEvidence::new(v).unwrap(), d(3), None, None).map(|_| ())
                }
                "within_cluster_ind_104" => {
                    let mut v = sample_causal_draft();
                    v.interference = Interference::WithinCluster;
                    causal::admit(&CausalEvidence::new(v).unwrap(), d(3), None, None).map(|_| ())
                }
                "pop_no_transport_104" => causal::admit(&rec, d(44), None, None).map(|_| ()),
                "transport_missing_result_104" => {
                    let mut v = sample_causal_draft();
                    v.transport = Some(d(31));
                    causal::admit(&CausalEvidence::new(v).unwrap(), d(44), None, None).map(|_| ())
                }
                "transport_wrong_digest_104" => {
                    let mut v = sample_causal_draft();
                    v.transport = Some(d(31));
                    let tr = TransportResult {
                        transport: d(32),
                        population: d(44),
                    };
                    causal::admit(&CausalEvidence::new(v).unwrap(), d(44), None, Some(&tr))
                        .map(|_| ())
                }
                "transport_wrong_pop_104" => {
                    let mut v = sample_causal_draft();
                    v.transport = Some(d(31));
                    let tr = TransportResult {
                        transport: d(31),
                        population: d(45),
                    };
                    causal::admit(&CausalEvidence::new(v).unwrap(), d(44), None, Some(&tr))
                        .map(|_| ())
                }
                "transport_ok" => {
                    let mut v = sample_causal_draft();
                    v.transport = Some(d(31));
                    let tr = TransportResult {
                        transport: d(31),
                        population: d(44),
                    };
                    causal::admit(&CausalEvidence::new(v).unwrap(), d(44), None, Some(&tr))
                        .map(|_| ())
                }
                "overlap_outside_104" => {
                    let mut v = sample_causal_draft();
                    v.assignment = Assignment::Observational {
                        unit: AssignUnit::Individual,
                    };
                    v.identification = Identification::Adjustment {
                        covariates: d(11),
                        overlap: d(12),
                    };
                    let ov = OverlapResult {
                        overlap: d(12),
                        population: d(3),
                        inside: false,
                    };
                    causal::admit(&CausalEvidence::new(v).unwrap(), d(3), Some(&ov), None)
                        .map(|_| ())
                }
                "overlap_inside_ok" => {
                    let mut v = sample_causal_draft();
                    v.assignment = Assignment::Observational {
                        unit: AssignUnit::Individual,
                    };
                    v.identification = Identification::Adjustment {
                        covariates: d(11),
                        overlap: d(12),
                    };
                    let ov = OverlapResult {
                        overlap: d(12),
                        population: d(3),
                        inside: true,
                    };
                    causal::admit(&CausalEvidence::new(v).unwrap(), d(3), Some(&ov), None)
                        .map(|_| ())
                }
                "partial_confidence_104" => {
                    let mut v = sample_causal_draft();
                    v.identification = Identification::Partial { bounds: d(15) };
                    causal::admit(&CausalEvidence::new(v).unwrap(), d(3), None, None).map(|_| ())
                }
                _ => Ok(()),
            };
            match res {
                Ok(()) => obj([
                    ("input_sha256", Value::str(in_sha)),
                    ("ok", Value::Bool(true)),
                    ("step", Value::str(step)),
                ]),
                Err(r) => obj([
                    ("code", Value::Int(i128::from(r.code().0))),
                    ("exit", Value::Int(i128::from(r.exit().0))),
                    ("input_sha256", Value::str(in_sha)),
                    ("ok", Value::Bool(false)),
                    ("step", Value::str(step)),
                ]),
            }
        }
        "paired_mean_kat" => {
            let reg = unit_registry();
            let q = |n: i128| {
                reg.bind_exact(ExactQty::new(n, 0, MeasUnit(1)), MassGreen::tags())
                    .unwrap()
            };
            let pairs = [(q(9), q(7)), (q(12), q(8))];
            let mut budget = WorkBudget::default();
            let eff = adm.paired_mean(&pairs, &reg, &mut budget).unwrap();
            let (exact_val, _) = eff
                .quantity()
                .to_exact(0, None, &reg, &mut budget)
                .unwrap();
            let exact_qty = exact_val.value();
            obj([
                ("input_sha256", Value::str(in_sha)),
                ("mantissa", Value::Int(exact_qty.mantissa)),
                ("ok", Value::Bool(exact_qty.mantissa == 3 && exact_qty.scale == 0)),
                ("scale", Value::Int(i128::from(exact_qty.scale))),
                ("step", Value::str(step)),
            ])
        }
        "branch_ref_of" => {
            let spec = BranchSpec {
                world: WorldId(d(0x31)),
                at: ForestTime::from_micros(1_700_000_000_000_000),
                intervention: InterventionId(d(0x32)),
                draw: DrawKey(d(0x9E)),
            };
            let bref = BranchRef::of(&spec);
            let mut spec2 = spec;
            spec2.draw = DrawKey(d(0x9F));
            let bref2 = BranchRef::of(&spec2);
            let p8 = canonical::to_bytes(&spec).unwrap();
            let matches = bref == BranchRef(Digest32::derive("BranchRef", &p8)) && bref != bref2;
            obj([
                ("branch_ref", Value::str(bref.0.to_hex())),
                ("input_sha256", Value::str(in_sha)),
                ("ok", Value::Bool(matches)),
                ("step", Value::str(step)),
            ])
        }
        _ => obj([
            ("code", Value::Int(110)),
            ("exit", Value::Int(2)),
            ("input_sha256", Value::str(in_sha)),
            ("ok", Value::Bool(false)),
            ("step", Value::str(step)),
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
mod family_e2e_harness {
    use super::*;

    #[test]
    fn family_probe_all_cases() {
        let cases = include_str!("../tests/fixtures/family/cases.ndjson");
        for line in cases.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let resp = handle(trimmed);
            let bytes = canonical::encode(&resp).unwrap();
            println!("FAMILY_RESP:{}", std::str::from_utf8(&bytes).unwrap());
        }
    }
}
