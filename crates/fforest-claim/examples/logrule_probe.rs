//! Stdin/stdout probe for `e2e/wp01_logrules.sh` (BD-036, OPEN-UNIT-1 & OPEN-UNIT-2).
//!
//! Pure stdin/stdout JSON driver with zero filesystem, env, or capability-gated calls.
//! Operations (selected by `"op"` in stdin JSON):
//! - `"status"`
//! - `"render"` (`family`, `d_in`, `l_ft`)
//! - `"map"` (`mode`: `"no_card"` | `"unpinned_edition"`)
//! - `"lumber_actual"` (`thickness_in`, `width_in`, `length_in`)

use std::collections::BTreeSet;
use std::io::{self, Read};

use fforest_claim::claim::map::{map, map_registered};
use fforest_claim::claim::provenance::ProvenanceNode;
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::{Additivity, ExtBy, SpatialSupport, Support, TemporalSupport};
use fforest_claim::claim::{Claim, ClaimDraft, EpistemicStatus, TransformCap};
use fforest_claim::measurand::MeasurandFamily;
use fforest_core::authz::Label;
use fforest_core::canonical::{self, Value, obj};
use fforest_core::data_contract::LicenceTier;
use fforest_core::ids::{
    BaselineId, CELL_CLAIM, CardId, CodeClassId, CodeId, Digest32, DocRef, LandbaseId,
    MethodEditionId, Principal, ProjectionPolicyId, RegionId, StandId, SubjectRef, TenantId, Url,
    WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::sha256::sha256;
use fforest_core::time::{
    ForestTime, RecordRef, SeasonMask, TemporalStamp, TimeBounds, TimeEvidence, TimeSource,
};
use fforest_core::units::logrule::{LogDims, RendererStatus, render, renderer_status};
use fforest_core::units::{
    AxisBound, AxisKey, BasisSet, BasisTag, CardForm, CardSupport, ConversionCard, Doyle,
    EvidenceClass, ExactQty, InternationalQuarterInch, Interval, LumberBoardFeet, MeasUnit,
    MeasurandId, MemCardBook, MerchSpecId, QtySpec, QuantityKind, RuleEditionId, ScribnerDecimalC,
    UnitRegistry, ValidityBox,
};

const BASE_UNITS: &str = include_str!("../../../registries/units.toml");
const LABEL_ONLY: &str =
    include_str!("../../fforest-core/tests/fixtures/boardfeet/label_only.toml");
const EXTRA_EDITIONS: &str = r#"
[[rule_edition]]
id = "fixture-scribner-v1"
family = "scribner-decimal-c"
source = "fixture:scribner"
[[rule_edition]]
id = "fixture-international-v1"
family = "international-quarter-inch"
source = "fixture:international"
[[merch_spec]]
id = "fixture-merch-scribner"
rule_edition = "fixture-scribner-v1"
limits = []
deductions = []
[[merch_spec]]
id = "fixture-merch-international"
rule_edition = "fixture-international-v1"
limits = []
deductions = []
"#;

fn fixture_registry() -> UnitRegistry {
    UnitRegistry::parse(format!("{BASE_UNITS}\n{LABEL_ONLY}\n{EXTRA_EDITIONS}").as_bytes()).unwrap()
}

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn doyle_claim() -> Claim {
    let t0 = ForestTime::from_micros(1_700_000_000_000_000);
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
    let bases: BasisSet = [
        BasisTag::Rule(RuleEditionId("fixture-doyle-v1".into())),
        BasisTag::Merch(MerchSpecId("fixture-merch-v1".into())),
    ]
    .into();
    let measurand = MeasurandId {
        kind: QuantityKind::LogScaleBoardFeet,
        bases: bases.clone(),
        method: MethodEditionId("scale-doyle-v1".into()),
    };
    let validity = ValidityBox::new(vec![
        (
            AxisKey::Measurand(measurand.clone()),
            AxisBound::Range {
                lo: ExactQty::new(100, 0, MeasUnit(16)),
                hi: ExactQty::new(1_000, 0, MeasUnit(16)),
            },
        ),
        (
            AxisKey::Code(CodeClassId::new("species").unwrap()),
            AxisBound::Codes(BTreeSet::from([CodeId::new("syp").unwrap()])),
        ),
    ])
    .unwrap();
    let prov = ProvenanceNode::from_edges(vec![], d(0x41), vec![], vec![])
        .unwrap()
        .into_parts()
        .0;
    let draft = ClaimDraft {
        world: WorldKind::Real {
            tenant: TenantId::new("tenant-a").unwrap(),
        },
        subject: SubjectRef(d(0x11)),
        measurand,
        family: MeasurandFamily::Contract {
            rule: RuleEditionId("fixture-doyle-v1".into()),
        },
        qty: QtySpec {
            unit: MeasUnit(16),
            bases,
            scale: Some(0),
        },
        support: Support {
            space: SpatialSupport::Stand(StandId::new("ST-1").unwrap()),
            time: TemporalSupport::Instant(t0),
            landbase: Some(LandbaseId(d(0x20))),
            cluster: None,
        },
        additivity: Additivity::Extensive { by: ExtBy::Area },
        repr: Representation::Projected {
            value: ExactQty::new(500, 0, MeasUnit(16)),
            policy: ProjectionPolicyId(d(0x31)),
        },
        epistemic: EpistemicStatus::KnownKnown,
        absence: None,
        uu: None,
        validity,
        provenance: prov,
        provenance_spill: None,
        confidentiality: Label::public(),
        origin: Principal::Baseline {
            id: BaselineId::new("open-unit-1-probe").unwrap(),
        },
        forecast: None,
        time: TemporalStamp {
            valid: Interval::new(t0, t1).unwrap(),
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
    Claim::new(draft, &[], TransformCap::assertion(d(0x41))).unwrap()
}

fn recovery_card(from: &MeasurandId) -> ConversionCard {
    let to = MeasurandId {
        kind: QuantityKind::Volume,
        bases: [BasisTag::Solid].into(),
        method: MethodEditionId("solid-vol-v1".into()),
    };
    let validity = ValidityBox::new(vec![
        (
            AxisKey::Measurand(from.clone()),
            AxisBound::Range {
                lo: ExactQty::new(0, 0, MeasUnit(16)),
                hi: ExactQty::new(10_000, 0, MeasUnit(16)),
            },
        ),
        (
            AxisKey::Code(CodeClassId::new("species").unwrap()),
            AxisBound::Codes(BTreeSet::from([CodeId::new("syp").unwrap()])),
        ),
    ])
    .unwrap();
    let support = CardSupport {
        species_group: CodeId::new("syp").unwrap(),
        product: None,
        region: RegionId::new("US-SE").unwrap(),
        diameter_class: None,
        season: SeasonMask::ALL_YEAR,
        mill: None,
    };
    let source = DocRef::ReferenceOnly {
        sha256: fforest_core::ids::Sha256([0x66; 32]),
        locator: Url::parse("urn:fixture:open-unit-1-probe").unwrap(),
        licence: LicenceTier::T1PublicDomain,
    };
    ConversionCard::new(
        CardId("card-doyle-to-vol".into()),
        from.clone(),
        to,
        support,
        CardForm::Table(vec![
            (ExactQty::new(0, 0, MeasUnit(16)), ExactQty::new(0, 0, MeasUnit(11))),
            (
                ExactQty::new(10_000, 0, MeasUnit(16)),
                ExactQty::new(50, 0, MeasUnit(11)),
            ),
        ]),
        None,
        EvidenceClass::Derived,
        validity,
        source,
    )
    .unwrap()
}

fn format_exact_decimal(q: ExactQty) -> String {
    let scale = usize::from(q.scale);
    let neg = q.mantissa < 0;
    let digits = q.mantissa.unsigned_abs().to_string();
    let body = if scale == 0 {
        digits
    } else if digits.len() <= scale {
        format!("0.{}{}", "0".repeat(scale - digits.len()), digits)
    } else {
        let split = digits.len() - scale;
        format!("{}.{}", &digits[..split], &digits[split..])
    };
    if neg { format!("-{body}") } else { body }
}

fn run_op(op: &str, input_bytes: &[u8]) -> (Value, i32) {
    let input_hash = sha256(input_bytes).to_hex();
    let trimmed = std::str::from_utf8(input_bytes)
        .expect("utf8 fixture")
        .trim();
    let val = canonical::decode(trimmed.as_bytes()).expect("valid canonical JSON fixture");
    match op {
        "status" => {
            let embedded = UnitRegistry::embedded().unwrap();
            let embedded_count = embedded.rule_editions().count() as i128;
            let reg = fixture_registry();
            let mut rows = Vec::new();
            for row in reg.rule_editions() {
                let st = match renderer_status(&row.id, &reg) {
                    RendererStatus::Unpinned => "Unpinned",
                    RendererStatus::Pinned { .. } => "Pinned",
                };
                rows.push(obj([
                    ("edition", Value::str(&row.id.0)),
                    ("family", Value::str(&row.family)),
                    ("status", Value::str(st)),
                ]));
            }
            (
                obj([
                    ("branch", Value::str("B")),
                    ("embedded_editions", Value::Int(embedded_count)),
                    ("fixture_editions", Value::Array(rows)),
                    ("input_sha256", Value::str(input_hash)),
                    ("ok", Value::Bool(true)),
                    ("op", Value::str("status")),
                ]),
                0,
            )
        }
        "render" => {
            let family = val.get("family").and_then(Value::as_str).unwrap();
            let d_in = val.get("d_in").and_then(Value::as_int).unwrap() as i128;
            let l_ft = val.get("l_ft").and_then(Value::as_int).unwrap() as i128;
            let reg = fixture_registry();
            let dims = LogDims {
                small_end_diameter_in: ExactQty::new(d_in, 0, MeasUnit(7)),
                length_ft: ExactQty::new(l_ft, 0, MeasUnit(6)),
            };
            let refusal = match family {
                "doyle" => render::<Doyle>(
                    &RuleEditionId("fixture-doyle-v1".into()),
                    &MerchSpecId("fixture-merch-v1".into()),
                    &dims,
                    &reg,
                )
                .unwrap_err(),
                "scribner-decimal-c" => render::<ScribnerDecimalC>(
                    &RuleEditionId("fixture-scribner-v1".into()),
                    &MerchSpecId("fixture-merch-scribner".into()),
                    &dims,
                    &reg,
                )
                .unwrap_err(),
                "international-quarter-inch" => render::<InternationalQuarterInch>(
                    &RuleEditionId("fixture-international-v1".into()),
                    &MerchSpecId("fixture-merch-international".into()),
                    &dims,
                    &reg,
                )
                .unwrap_err(),
                other => panic!("unknown log-rule family {other}"),
            };
            let exit = i32::from(refusal.exit().0);
            (
                obj([
                    ("code", Value::Int(i128::from(refusal.code().0))),
                    ("exit", Value::Int(i128::from(exit))),
                    ("family", Value::str(family)),
                    ("fix_hint", Value::str(refusal.fix_hint())),
                    ("input_sha256", Value::str(input_hash)),
                    ("op", Value::str("render")),
                    ("where", Value::str(refusal.where_().as_str())),
                ]),
                exit,
            )
        }
        "map" => {
            let mode = val.get("mode").and_then(Value::as_str).unwrap();
            let claim = doyle_claim();
            let refusal = match mode {
                "no_card" => {
                    let empty = MemCardBook::new();
                    map_registered(&claim, &CardId("missing-card".into()), &empty).unwrap_err()
                }
                "unpinned_edition" => {
                    let card = recovery_card(&claim.measurand);
                    map(&claim, &card).unwrap_err()
                }
                other => panic!("unknown map mode {other}"),
            };
            let exit = i32::from(refusal.exit().0);
            (
                obj([
                    ("code", Value::Int(i128::from(refusal.code().0))),
                    ("exit", Value::Int(i128::from(exit))),
                    ("input_sha256", Value::str(input_hash)),
                    ("mode", Value::str(mode)),
                    ("op", Value::str("map")),
                    ("where", Value::str(refusal.where_().as_str())),
                ]),
                exit,
            )
        }
        "lumber_actual" => {
            let t = val.get("thickness_in").and_then(Value::as_int).unwrap() as i128;
            let w = val.get("width_in").and_then(Value::as_int).unwrap() as i128;
            let l = val.get("length_in").and_then(Value::as_int).unwrap() as i128;
            let reg = UnitRegistry::embedded().unwrap();
            let bf_ratio = LumberBoardFeet::actual_piece_ratio(
                ExactQty::new(t, 0, MeasUnit(7)),
                ExactQty::new(w, 0, MeasUnit(7)),
                ExactQty::new(l, 0, MeasUnit(7)),
                &reg,
            )
            .unwrap();
            assert_eq!(bf_ratio.den(), 1, "fixture piece must be whole BF");
            let bf = LumberBoardFeet::actual(
                ExactQty::new(i128::from(bf_ratio.num()), 0, MeasUnit(14)),
                &reg,
            )
            .unwrap();
            let vol = bf.solid_volume().unwrap();
            (
                obj([
                    ("bf", Value::Int(i128::from(bf_ratio.num()))),
                    ("cubic_metres", Value::str(format_exact_decimal(vol.value()))),
                    ("exit", Value::Int(0)),
                    ("input_sha256", Value::str(input_hash)),
                    ("mantissa", Value::Int(vol.value().mantissa)),
                    ("ok", Value::Bool(true)),
                    ("op", Value::str("lumber_actual")),
                    ("scale", Value::Int(i128::from(vol.value().scale))),
                ]),
                0,
            )
        }
        other => panic!("unknown logrule_probe op `{other}`"),
    }
}

fn run_stdin(input_bytes: &[u8]) -> (Value, i32) {
    let trimmed = std::str::from_utf8(input_bytes)
        .expect("utf8 fixture")
        .trim();
    let val = canonical::decode(trimmed.as_bytes()).expect("valid canonical JSON fixture");
    let op = val
        .get("op")
        .and_then(Value::as_str)
        .expect("fixture must carry op");
    run_op(op, input_bytes)
}

fn main() {
    let mut buf = Vec::new();
    io::stdin().read_to_end(&mut buf).expect("read stdin");
    let (out, exit) = run_stdin(&buf);
    let bytes = canonical::encode(&out).expect("encode probe JSON");
    println!("{}", String::from_utf8(bytes).unwrap());
    if exit != 0 {
        std::process::exit(exit);
    }
}

#[cfg(test)]
mod logrule_e2e_harness {
    use super::*;

    const FIX_STATUS: &[u8] = include_bytes!("../tests/fixtures/logrules/status.json");
    const FIX_DOYLE: &[u8] = include_bytes!("../tests/fixtures/logrules/render_doyle_12_16.json");
    const FIX_SCRIBNER: &[u8] =
        include_bytes!("../tests/fixtures/logrules/render_scribner_12_16.json");
    const FIX_INTL: &[u8] =
        include_bytes!("../tests/fixtures/logrules/render_international_12_16.json");
    const FIX_MAP_NO_CARD: &[u8] = include_bytes!("../tests/fixtures/logrules/map_no_card.json");
    const FIX_MAP_UNPINNED: &[u8] = include_bytes!("../tests/fixtures/logrules/map_unpinned.json");
    const FIX_LUMBER: &[u8] =
        include_bytes!("../tests/fixtures/logrules/lumber_actual_1_12_12.json");

    #[test]
    fn logrule_probe_all_fixtures() {
        let (v, exit) = run_stdin(FIX_STATUS);
        assert_eq!(exit, 0);
        assert_eq!(v.get("branch").and_then(Value::as_str), Some("B"));
        assert_eq!(v.get("embedded_editions").and_then(Value::as_int), Some(0));

        for (name, bytes) in [
            ("doyle", FIX_DOYLE),
            ("scribner-decimal-c", FIX_SCRIBNER),
            ("international-quarter-inch", FIX_INTL),
        ] {
            let (v, exit) = run_stdin(bytes);
            assert_eq!(exit, 3, "render {name} must exit 3");
            assert_eq!(v.get("code").and_then(Value::as_int), Some(109));
            assert!(v
                .get("fix_hint")
                .and_then(Value::as_str)
                .unwrap()
                .contains("OPEN-UNIT-1"));
        }

        for bytes in [FIX_MAP_NO_CARD, FIX_MAP_UNPINNED] {
            let (v, exit) = run_stdin(bytes);
            assert_eq!(exit, 3);
            assert_eq!(v.get("code").and_then(Value::as_int), Some(109));
        }

        let (v, exit) = run_stdin(FIX_LUMBER);
        assert_eq!(exit, 0);
        assert_eq!(v.get("bf").and_then(Value::as_int), Some(1));
        assert_eq!(v.get("cubic_metres").and_then(Value::as_str), Some("0.002359737216"));
        assert_eq!(v.get("mantissa").and_then(Value::as_int), Some(2_359_737_216));
        assert_eq!(v.get("scale").and_then(Value::as_int), Some(12));
    }
}
