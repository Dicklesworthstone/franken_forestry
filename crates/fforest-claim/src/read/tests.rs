use std::collections::BTreeSet;

use fforest_core::authz::Label;
use fforest_core::canonical::{self, Value};
use fforest_core::data_contract::RowState;
use fforest_core::ids::{
    AgentId, Anchor, BaselineId, CELL_CLAIM, CellId, ClusterId, CodeClassId, CodeId, Digest32,
    Fips, GridId, LandbaseId, MethodEditionId, PolicyDigest, Principal, ProjectionPolicyId,
    RealizationSpaceId, RefClassId, StandId, SubjectRef, TenantId, TileId, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::{REF_105, Refusal, VerbTable};
use fforest_core::registry::{self, Value as TomlValue};
use fforest_core::time::{
    ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeInterval, TimeSource,
};
use fforest_core::units::{
    BasisSet, BasisTag, DistSpec, EvidenceClass, ExactQty, Interval, Known, MeasUnit, MeasurandId,
    QtySpec, QuantityKind, Ratio, ValidityBox,
};

use crate::absence::{ObservationModel, SurveyLikelihood};
use crate::claim::assess::{AssessAt, AssessEvidence, StateFacts, assess};
use crate::claim::interval::{
    ClaimInterval, IntervalEnds, IntervalKind, IntervalMetadata, IntervalScope,
};
use crate::claim::provenance::ProvenanceNode;
use crate::claim::representation::{CodeClass, CodeClassTable, Representation};
use crate::claim::state::AbsenceClass;
use crate::claim::support::{
    Additivity, CoarseSupport, ExtBy, FuzzedPoint, GridSpec, SpatialSupport, Support, SupportAtoms,
    SupportOp, TemporalSupport, WeightKind,
};
use crate::claim::{Claim, ClaimDraft, EpistemicStatus, TransformCap};
use crate::measurand::MeasurandFamily;
use crate::read::{
    View, claim_absence_json, claim_refclass_list_json, claim_refclass_show_json, claim_show_json,
    claim_support_check_json, claim_support_show_json, parse_view_flag,
};
use crate::uu::RefClassRegistry;

const VALID_REFCLASS_TOML: &[u8] = include_bytes!("../../../../tests/fixtures/uu/refclass_valid.toml");
const VERBS_TOML: &[u8] = include_bytes!("../../../../registries/verbs.toml");

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn t0() -> ForestTime {
    ForestTime::from_micros(1_700_000_000_000_000)
}

fn t1() -> ForestTime {
    ForestTime::from_micros(1_700_086_400_000_000)
}

fn t2() -> ForestTime {
    ForestTime::from_micros(1_700_172_800_000_000)
}

fn world() -> WorldKind {
    WorldKind::Real {
        tenant: TenantId::new("ten-a").unwrap(),
    }
}

fn iv_meta(scope: IntervalScope) -> IntervalMetadata {
    IntervalMetadata {
        target: d(1),
        population: d(2),
        horizon: TimeInterval::new(t0(), t1()).unwrap(),
        conditioning: d(3),
        method: d(4),
        scope,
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

fn make_draft(
    repr: Representation,
    space: SpatialSupport,
    additivity: Additivity,
    absence: Option<AbsenceClass>,
) -> ClaimDraft {
    let mut bases = BasisSet::new();
    bases.insert(BasisTag::OvenDry);
    let meas = MeasurandId {
        kind: QuantityKind::Mass,
        method: MethodEditionId::new("read-test-v1").unwrap(),
        bases: bases.clone(),
    };
    let tf = d(0x41);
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
    ClaimDraft {
        world: world(),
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
            space,
            time: TemporalSupport::Instant(t0()),
            cluster: Some(ClusterId::new("cl-pine-se").unwrap()),
        },
        additivity,
        repr,
        epistemic: EpistemicStatus::KnownKnown,
        absence,
        uu: None,
        validity: ValidityBox::new(vec![]).unwrap(),
        provenance: node,
        provenance_spill: spill,
        confidentiality: Label::public(),
        origin: Principal::Baseline {
            id: BaselineId::new("read-test").unwrap(),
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
    }
}

fn make_claim(repr: Representation, enc: bool) -> (Claim, crate::claim::assess::ClaimAssessment) {
    let draft = make_draft(
        repr,
        SpatialSupport::Stand(StandId::new("stand-1").unwrap()),
        Additivity::Extensive { by: ExtBy::Area },
        None,
    );
    let tf = draft.provenance.transform();
    let claim = Claim::new(draft, &[], TransformCap::derived(tf, EvidenceClass::Measured, enc)).unwrap();
    let assessment = assess(
        &claim,
        at_now(),
        &[],
        &AssessEvidence {
            facts: &clean_facts(),
            calibration: &[],
            acts: &[],
        },
    )
    .unwrap();
    (claim, assessment)
}

#[test]
fn claim_show_card_golden() {
    let iv = ClaimInterval::new(
        IntervalEnds::Closed {
            lo: ExactQty::new(980, 0, MeasUnit(11)),
            hi: ExactQty::new(1_020, 0, MeasUnit(11)),
        },
        IntervalKind::Enclosure,
        None,
        iv_meta(IntervalScope::Marginal),
        MeasUnit(11),
    )
    .unwrap();
    let (claim, assessment) = make_claim(Representation::Interval(iv), true);
    let bytes = claim_show_json(&claim, &assessment, &world(), Some(t0()), View::Card, None).unwrap();
    let v = canonical::from_bytes::<Value>(&bytes).unwrap();
    assert_eq!(v.get("id").and_then(Value::as_str), Some(claim.id.0.to_hex().as_str()));
    assert_eq!(v.get("state").and_then(Value::as_str), Some("Known"));
    assert_eq!(v.get("unit").and_then(Value::as_int), Some(11));
    assert!(v.get("range").is_some_and(|r| !matches!(r, Value::Null)));
    // Deterministic byte equality on re-run.
    assert_eq!(
        bytes,
        claim_show_json(&claim, &assessment, &world(), Some(t0()), View::Card, None).unwrap()
    );
}

#[test]
fn claim_show_full_golden() {
    let (claim, assessment) = make_claim(
        Representation::Projected {
            value: ExactQty::new(1_000, 0, MeasUnit(11)),
            policy: ProjectionPolicyId(d(0x31)),
        },
        true,
    );
    let bytes = claim_show_json(&claim, &assessment, &world(), Some(t0()), View::Full, None).unwrap();
    let v = canonical::from_bytes::<Value>(&bytes).unwrap();
    // FMT-ASSESS-1 digest matches assessment.digest()
    assert_eq!(
        v.get("assessment_digest").and_then(Value::as_str),
        Some(assessment.digest().to_hex().as_str())
    );
    assert!(v.get("assessment").is_some());
    assert!(v.get("repr").is_some());
    assert!(v.get("world").is_some());
    // Card inside full view has range: null for non-interval Projected repr.
    assert_eq!(v.get("card").and_then(|c| c.get("range")), Some(&Value::Null));
}

#[test]
fn claim_show_card_alias_retired() {
    assert_eq!(parse_view_flag(None, true).unwrap(), View::Card);
    assert_eq!(parse_view_flag(Some("card"), true).unwrap(), View::Card);
    assert_eq!(parse_view_flag(Some("card"), false).unwrap(), View::Card);
    assert_eq!(parse_view_flag(Some("full"), false).unwrap(), View::Full);
    // Conflicting --card with --view full refuses 110.
    assert_eq!(parse_view_flag(Some("full"), true).unwrap_err().code().0, 110);

    // Registry row for `claim show` declares `--card` in `aliases`.
    let doc = registry::parse("registries/verbs.toml", VERBS_TOML).unwrap();
    let TomlValue::Array(rows) = doc.root.get("verb").unwrap() else {
        panic!("expected [[verb]]");
    };
    let show_row = rows
        .iter()
        .find_map(|r| match r {
            TomlValue::Table(t) if matches!(t.get("name"), Some(TomlValue::Str(s)) if s == "claim show") => Some(t),
            _ => None,
        })
        .expect("claim show row registered");
    let TomlValue::Array(aliases) = show_row.get("aliases").unwrap() else {
        panic!("aliases array");
    };
    assert!(aliases.iter().any(|a| matches!(a, TomlValue::Str(s) if s == "--card")));
}

#[test]
fn claim_show_preserves_interval_semantics() {
    let cases = [
        (
            IntervalEnds::Lower(ExactQty::new(250, 0, MeasUnit(11))),
            IntervalKind::Confidence,
            Some(Ratio::new(19, 20).unwrap()),
            "Confidence",
        ),
        (
            IntervalEnds::Upper(ExactQty::new(900, 0, MeasUnit(11))),
            IntervalKind::Prediction,
            Some(Ratio::new(9, 10).unwrap()),
            "Prediction",
        ),
    ];
    for (ends, kind, level, expected_kind) in cases {
        let iv = ClaimInterval::new(
            ends,
            kind,
            level,
            iv_meta(IntervalScope::Simultaneous { family: d(0xaa) }),
            MeasUnit(11),
        )
        .unwrap();
        let (claim, assessment) = make_claim(Representation::Interval(iv), false);
        let bytes = claim_show_json(&claim, &assessment, &world(), None, View::Card, None).unwrap();
        let v = canonical::from_bytes::<Value>(&bytes).unwrap();
        let range = v.get("range").unwrap();
        assert_eq!(range.get("kind").and_then(Value::as_str), Some(expected_kind));
        assert!(range.get("level").is_some_and(|l| !matches!(l, Value::Null)));
        assert!(range.get("ends").is_some());
    }
}

#[test]
fn claim_absence_golden() {
    let agent = AgentId::new("spb-dendroctonus").unwrap();
    let footprint = Support {
        landbase: Some(LandbaseId(d(0x20))),
        space: SpatialSupport::Stand(StandId::new("stand-1").unwrap()),
        time: TemporalSupport::Instant(t0()),
        cluster: None,
    };
    let obs = ObservationModel::new(Ratio::new(4, 5).unwrap(), Ratio::ZERO, None).unwrap();
    let survey = SurveyLikelihood::new(
        TimeInterval::new(t0(), t1()).unwrap(),
        footprint,
        d(0x55),
        obs.digest().unwrap(),
        None,
        t2(),
    )
    .unwrap();

    // A2 renders extent, q, decay_date, and estimated state.
    let draft_a2 = make_draft(
        Representation::Projected {
            value: ExactQty::new(0, 0, MeasUnit(11)),
            policy: ProjectionPolicyId(d(0x31)),
        },
        SpatialSupport::Stand(StandId::new("stand-1").unwrap()),
        Additivity::Extensive { by: ExtBy::Area },
        Some(AbsenceClass::A2),
    );
    let tf = draft_a2.provenance.transform();
    let c_a2 = Claim::new(draft_a2, &[], TransformCap::derived(tf, EvidenceClass::Measured, false)).unwrap();
    let a_a2 = assess(
        &c_a2,
        at_now(),
        &[],
        &AssessEvidence {
            facts: &clean_facts(),
            calibration: &[],
            acts: &[],
        },
    )
    .unwrap();
    let bytes = claim_absence_json(&c_a2, &a_a2, &world(), &agent, Some(&survey), Some(&obs)).unwrap();
    let v = canonical::from_bytes::<Value>(&bytes).unwrap();
    assert_eq!(v.get("absence_class").and_then(Value::as_str), Some("A2"));
    assert_eq!(v.get("state").and_then(Value::as_str), Some("estimated"));
    assert_eq!(v.get("q").and_then(Value::as_str), Some("4/5"));
    assert_eq!(v.get("decay_date").and_then(Value::as_int), Some(1_700_172_800_000_000));
    assert!(v.get("extent").is_some_and(|e| !matches!(e, Value::Null)));

    // A0 and A1 subjects render not_observable (NL-11).
    for cls in [AbsenceClass::A0, AbsenceClass::A1] {
        let draft = make_draft(
            Representation::Projected {
                value: ExactQty::new(0, 0, MeasUnit(11)),
                policy: ProjectionPolicyId(d(0x31)),
            },
            SpatialSupport::Stand(StandId::new("stand-1").unwrap()),
            Additivity::Extensive { by: ExtBy::Area },
            Some(cls),
        );
        let tf = draft.provenance.transform();
        let c = Claim::new(draft, &[], TransformCap::derived(tf, EvidenceClass::Measured, false)).unwrap();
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
        let bytes = claim_absence_json(&c, &a, &world(), &agent, Some(&survey), Some(&obs)).unwrap();
        let v = canonical::from_bytes::<Value>(&bytes).unwrap();
        assert_eq!(v.get("state").and_then(Value::as_str), Some("not_observable"));
        assert_eq!(v.get("decay_date"), Some(&Value::Null));
        assert_eq!(v.get("q"), Some(&Value::Null));
    }
}

#[test]
fn claim_refclass_list_golden() {
    let reg = RefClassRegistry::load(VALID_REFCLASS_TOML).unwrap();
    let bytes = claim_refclass_list_json(&reg).unwrap();
    let v = canonical::from_bytes::<Value>(&bytes).unwrap();
    let arr = v.as_array().expect("refclass list array");
    assert!(!arr.is_empty());
    // Deterministic byte equality.
    assert_eq!(bytes, claim_refclass_list_json(&reg).unwrap());
}

#[test]
fn claim_refclass_show_unknown_110() {
    let reg = RefClassRegistry::load(VALID_REFCLASS_TOML).unwrap();
    let err = claim_refclass_show_json(&reg, &RefClassId::new("rc-missing").unwrap()).unwrap_err();
    assert_eq!(err.code().0, 110);
    assert_eq!(err.exit().0, 2);
}

#[test]
fn claim_support_show_golden() {
    let (claim, _) = make_claim(
        Representation::Projected {
            value: ExactQty::new(100, 0, MeasUnit(11)),
            policy: ProjectionPolicyId(d(0x31)),
        },
        true,
    );
    let bytes = claim_support_show_json(&claim, &world()).unwrap();
    let v = canonical::from_bytes::<Value>(&bytes).unwrap();
    assert_eq!(v.get("cluster").and_then(Value::as_str), Some("cl-pine-se"));
    assert_eq!(
        v.get("landbase").and_then(Value::as_str),
        Some(d(0x20).to_hex().as_str())
    );
    assert!(v.get("support").is_some());
    assert!(v.get("additivity").is_some());
}

struct EmptyAtoms;
impl SupportAtoms for EmptyAtoms {
    fn atoms(
        &self,
        _landbase: LandbaseId,
        _unit: &SpatialSupport,
        _at: &TemporalSupport,
    ) -> Known<Vec<(CellId, u16, u32)>> {
        Known::Is(vec![])
    }
}

#[test]
fn claim_support_check_sum_102() {
    // Summing two Intensive claims refuses 102 and suggests weighted mean in next_actions.
    let d_a = make_draft(
        Representation::Projected {
            value: ExactQty::new(50, 0, MeasUnit(11)),
            policy: ProjectionPolicyId(d(0x31)),
        },
        SpatialSupport::Stand(StandId::new("stand-a").unwrap()),
        Additivity::Intensive {
            weight: WeightKind::Area,
        },
        None,
    );
    let d_b = make_draft(
        Representation::Projected {
            value: ExactQty::new(60, 0, MeasUnit(11)),
            policy: ProjectionPolicyId(d(0x31)),
        },
        SpatialSupport::Stand(StandId::new("stand-b").unwrap()),
        Additivity::Intensive {
            weight: WeightKind::Area,
        },
        None,
    );
    let a = Claim::new(d_a, &[], TransformCap::derived(d(0x41), EvidenceClass::Measured, true)).unwrap();
    let b = Claim::new(d_b, &[], TransformCap::derived(d(0x41), EvidenceClass::Measured, true)).unwrap();

    let bytes = claim_support_check_json(&a, &b, &world(), SupportOp::Sum, None, &EmptyAtoms, None)
        .unwrap();
    let v = canonical::from_bytes::<Value>(&bytes).unwrap();
    assert_eq!(v.get("dry_run"), Some(&Value::Bool(true)));
    assert_eq!(v.get("persisted"), Some(&Value::Bool(false)));
    assert_eq!(v.get("lawful"), Some(&Value::Bool(false)));
    assert_eq!(
        v.get("refusal")
            .and_then(|r| r.get("code"))
            .and_then(Value::as_str),
        Some("FFOREST-REF-102")
    );
}

#[test]
fn claim_support_check_join_120() {
    // Joining a FuzzedPoint FIA plot with a fine Cell refuses 120 (below-coarse-support).
    let grid = GridSpec {
        id: GridId::new("fia-grid-2km").unwrap(),
        side_m: 2_000,
    };
    let fuzzed = FuzzedPoint::new(CoarseSupport::County(Fips::new("13001").unwrap()), Some(&grid), 1_600, 0)
        .unwrap();
    let d_a = make_draft(
        Representation::Projected {
            value: ExactQty::new(50, 0, MeasUnit(11)),
            policy: ProjectionPolicyId(d(0x31)),
        },
        SpatialSupport::FuzzedPoint(fuzzed),
        Additivity::Extensive { by: ExtBy::Area },
        None,
    );
    let d_b = make_draft(
        Representation::Projected {
            value: ExactQty::new(60, 0, MeasUnit(11)),
            policy: ProjectionPolicyId(d(0x31)),
        },
        SpatialSupport::Cell(CellId {
            tile: TileId { x: 0, y: 0 },
            row: 1,
            col: 1,
        }),
        Additivity::Extensive { by: ExtBy::Area },
        None,
    );
    let a = Claim::new(d_a, &[], TransformCap::derived(d(0x41), EvidenceClass::Measured, true)).unwrap();
    let b = Claim::new(d_b, &[], TransformCap::derived(d(0x41), EvidenceClass::Measured, true)).unwrap();

    let bytes = claim_support_check_json(&a, &b, &world(), SupportOp::Join, None, &EmptyAtoms, None)
        .unwrap();
    let v = canonical::from_bytes::<Value>(&bytes).unwrap();
    assert_eq!(
        v.get("refusal")
            .and_then(|r| r.get("code"))
            .and_then(Value::as_str),
        Some("FFOREST-REF-120")
    );
    assert_eq!(v.get("persisted"), Some(&Value::Bool(false)));
}

#[test]
fn claim_support_check_next_actions() {
    // Stand joined with Cell refuses 102 and lists lawful next_actions without persisting any claim.
    let d_a = make_draft(
        Representation::Projected {
            value: ExactQty::new(50, 0, MeasUnit(11)),
            policy: ProjectionPolicyId(d(0x31)),
        },
        SpatialSupport::Stand(StandId::new("stand-a").unwrap()),
        Additivity::Extensive { by: ExtBy::Area },
        None,
    );
    let d_b = make_draft(
        Representation::Projected {
            value: ExactQty::new(60, 0, MeasUnit(11)),
            policy: ProjectionPolicyId(d(0x31)),
        },
        SpatialSupport::Cell(CellId {
            tile: TileId { x: 0, y: 0 },
            row: 2,
            col: 2,
        }),
        Additivity::Extensive { by: ExtBy::Area },
        None,
    );
    let a = Claim::new(d_a, &[], TransformCap::derived(d(0x41), EvidenceClass::Measured, true)).unwrap();
    let b = Claim::new(d_b, &[], TransformCap::derived(d(0x41), EvidenceClass::Measured, true)).unwrap();

    let bytes = claim_support_check_json(&a, &b, &world(), SupportOp::Join, None, &EmptyAtoms, None)
        .unwrap();
    let v = canonical::from_bytes::<Value>(&bytes).unwrap();
    assert_eq!(v.get("dry_run"), Some(&Value::Bool(true)));
    assert_eq!(v.get("persisted"), Some(&Value::Bool(false)));
    let actions = v
        .get("next_actions")
        .and_then(Value::as_array)
        .expect("next_actions array");
    assert!(!actions.is_empty());
    assert!(actions
        .iter()
        .any(|s| s.as_str().is_some_and(|t| t.contains("stand claim by reference"))));
}

#[test]
fn claim_show_card_range_none_for_non_interval() {
    let cls = CodeClassId::new("site_class").unwrap();
    let code = CodeId::new("II").unwrap();
    let table = CodeClassTable::new(vec![(cls.clone(), BTreeSet::from([code.clone()]))]).unwrap();
    let non_intervals = [
        Representation::Closed(DistSpec::Normal { mu: 10.0, sd: 2.0 }),
        Representation::Ensemble {
            space: RealizationSpaceId(d(0x55)),
            artifact: d(0x66),
        },
        Representation::Quantiles(vec![(0.1, 1.0), (0.5, 2.0), (0.9, 3.0)]),
        Representation::Category(CodeClass::new(cls, code, &table).unwrap()),
        Representation::Projected {
            value: ExactQty::new(1_200, 0, MeasUnit(11)),
            policy: ProjectionPolicyId(d(0x77)),
        },
        Representation::Refused(Refusal::at(REF_105, "read.fixture").unwrap()),
    ];

    for repr in non_intervals {
        let is_refused = matches!(repr, Representation::Refused(_));
        let (claim, assessment) = make_claim(repr, false);
        let card_bytes =
            claim_show_json(&claim, &assessment, &world(), None, View::Card, None).unwrap();
        let card_v = canonical::from_bytes::<Value>(&card_bytes).unwrap();
        let full_bytes =
            claim_show_json(&claim, &assessment, &world(), None, View::Full, None).unwrap();
        let full_v = canonical::from_bytes::<Value>(&full_bytes).unwrap();
        if is_refused {
            assert!(card_v.get("refusal").is_some());
            assert!(full_v.get("refusal").is_some());
        } else {
            assert_eq!(card_v.get("range"), Some(&Value::Null));
            assert!(full_v.get("repr").is_some());
        }
    }
}

#[test]
fn verbs_rows_claim() {
    // Parse registries/verbs.toml via strict §30.6 subset and verify all six M0 claim rows.
    let doc = registry::parse("registries/verbs.toml", VERBS_TOML).unwrap();
    let TomlValue::Array(rows) = doc.root.get("verb").unwrap() else {
        panic!("expected [[verb]]");
    };
    let expected_names = [
        "claim absence",
        "claim refclass list",
        "claim refclass show",
        "claim show",
        "claim support check",
        "claim support show",
    ];
    let claim_rows: Vec<&registry::Table> = rows
        .iter()
        .filter_map(|r| match r {
            TomlValue::Table(t)
                if matches!(t.get("cluster"), Some(TomlValue::Str(c)) if c == "claim") =>
            {
                Some(t)
            }
            _ => None,
        })
        .collect();
    assert_eq!(claim_rows.len(), 6);
    let actual_names: Vec<&str> = claim_rows
        .iter()
        .map(|t| match t.get("name").unwrap() {
            TomlValue::Str(s) => s.as_str(),
            _ => panic!("name"),
        })
        .collect();
    assert_eq!(actual_names, expected_names);

    for t in &claim_rows {
        let name = match t.get("name").unwrap() {
            TomlValue::Str(s) => s.as_str(),
            _ => unreachable!(),
        };
        assert_eq!(t.get("milestone"), Some(&TomlValue::Str("M0".into())));
        assert_eq!(t.get("kind"), Some(&TomlValue::Str("read".into())));
        assert_eq!(t.get("action_class"), Some(&TomlValue::Str(String::new())));
        assert_eq!(
            t.get("latency_class"),
            Some(&TomlValue::Str("fast_sync".into()))
        );
        assert_eq!(t.get("default_timeout_s"), Some(&TomlValue::Int(10)));
        assert_eq!(
            t.get("pagination_supported"),
            Some(&TomlValue::Bool(name == "claim refclass list"))
        );
        assert_eq!(t.get("batch_stdin_supported"), Some(&TomlValue::Bool(false)));
        assert_eq!(t.get("idempotency"), Some(&TomlValue::Str(String::new())));
        assert_eq!(t.get("dry_run"), Some(&TomlValue::Str("n/a".into())));
        assert_eq!(
            t.get("confirm_digest_required"),
            Some(&TomlValue::Bool(false))
        );
    }

    // Embedded VerbTable resolves `claim refclass list` so G-UU 490 emits a registered fix_cmd.
    let verbs = VerbTable::embedded();
    for name in expected_names {
        assert!(verbs.get(name).is_some(), "VerbTable missing {name}");
    }
    let uu_ref = Refusal::unbudgeted_unknowns("unregistered_refclass", "World", verbs).unwrap();
    assert_eq!(
        uu_ref.fix_cmd().map(|c| c.verb.as_str()),
        Some("claim refclass list")
    );
}
