#![forbid(unsafe_code)]
//! Integration tests covering all 18 newly wired M0 CLI verbs (`claim *`,
//! `units *`, `substrate *`) plus locked-verb guards (`ff-d9ea`).

use fforest_claim::claim::assess::{AssessAt, AssessEvidence, StateFacts, assess};
use fforest_claim::claim::codec::{DecodedClaim, decode, encode_v2, encode_validity_box};
use fforest_claim::claim::provenance::ProvenanceNode;
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::state::AbsenceClass;
use fforest_claim::claim::support::{
    Additivity, ExtBy, SpatialSupport, Support, TemporalSupport, WeightKind,
};
use fforest_claim::claim::{Claim, ClaimDraft, EpistemicStatus, TransformCap};
use fforest_claim::measurand::MeasurandFamily;
use fforest_claim::read::{View, claim_show_json, claim_support_show_json};
use fforest_claim::units_json::{units_money_rate_show_json, units_money_show_json, units_show_json, units_time_show_json};
use fforest_cli::{Output, verbs::generated::{built_verbs, run}};
use fforest_core::authz::Label;
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::data_contract::{LicenceTier, RowState};
use fforest_core::ids::{
    Anchor, AoaId, BaselineId, CELL_CLAIM, CardId, ClusterId, CodeClassId, CodeId, Digest32,
    LandbaseId, MethodEditionId, PolicyDigest, Principal, ProjectionPolicyId, RegionId, Sha256,
    SourceId, StandId, SubjectRef, TenantId, Url, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::money::{
    Compounding, DayCount, FaUnitRef, Financing, MoneyBasis, PriceLevel, RateClaim, RateSource,
    TaxBasis,
};
use fforest_core::snapshot::DocRef;
use fforest_core::time::{
    DayOffset, ForestTime, PeriodRule, RecordRef, ReportingCalendar, SeasonMask, SiteCalendar,
    TemporalStamp, TimeBounds, TimeEvidence, TimeSource, ZoneRulesRef,
};
use fforest_core::units::{
    AxisBound, AxisKey, BasisSet, BasisTag, CardForm, CardSupport, ConversionCard, DistSpec,
    EvidenceClass, ExactQty, Interval, MeasUnit, MeasurandId, MerchSpecId, QtySpec, QuantityKind,
    Ratio, RuleEditionId, ValidityBox,
};
use std::fs;
mod support;
use support::TestDir;

const SHADOW: &str = "shadow:syn-m0-test";
const REAL: &str = "real:syn-m0-test";

fn invoke(words: &[&str], env_world: Option<&str>) -> Output {
    let args: Vec<String> = words.iter().map(|s| (*s).to_owned()).collect();
    run(&args, env_world)
}

fn machine_output(output: &Output) -> Value {
    let bytes = output
        .stdout
        .strip_suffix(b"\n")
        .expect("canonical P-8 output ends with newline");
    let val = canonical::decode(bytes).expect("output must be valid P-8 JSON");
    assert_eq!(canonical::encode(&val).unwrap(), bytes, "not canonical P-8");
    val
}

fn assert_refusal(output: &Output, code: u16, exit: u8) {
    assert_eq!(output.exit, exit, "stderr={}", output.stderr);
    let val = machine_output(output);
    let expected = format!("FFOREST-REF-{code:03}");
    assert_eq!(
        val.get("code").and_then(Value::as_str),
        Some(expected.as_str()),
        "got {val:?}"
    );
}

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn t0() -> ForestTime {
    ForestTime::from_micros(1_700_000_000_000_000)
}

fn t1() -> ForestTime {
    ForestTime::from_micros(1_700_086_400_000_000)
}

fn shadow_world() -> WorldKind {
    WorldKind::Shadow {
        tenant: TenantId::new("syn-m0-test").unwrap(),
    }
}

fn build_claim(
    world: WorldKind,
    measurand: MeasurandId,
    qty: QtySpec,
    additivity: Additivity,
    repr: Representation,
    absence: Option<AbsenceClass>,
    evidence: EvidenceClass,
) -> Claim {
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
    let draft = ClaimDraft {
        world,
        subject: SubjectRef(d(0x10)),
        measurand,
        family: MeasurandFamily::World,
        qty,
        support: Support {
            landbase: Some(LandbaseId(d(0x20))),
            space: SpatialSupport::Stand(StandId::new("stand-a").unwrap()),
            time: TemporalSupport::Instant(t0()),
            cluster: Some(ClusterId::new("cl-pine-se").unwrap()),
        },
        additivity,
        repr,
        epistemic: EpistemicStatus::KnownKnown,
        absence,
        uu: None,
        validity: ValidityBox::new(vec![(
            AxisKey::Code(CodeClassId("species".into())),
            AxisBound::Codes([CodeId("pine".into())].into_iter().collect()),
        )])
        .unwrap(),
        provenance: node,
        provenance_spill: spill,
        confidentiality: Label::public(),
        origin: Principal::Baseline {
            id: BaselineId::new("m0-cli-test").unwrap(),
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
    let cap = TransformCap::assertion(tf);
    let base = Claim::new(draft, &[], cap).unwrap();
    match evidence {
        EvidenceClass::Transferred { aoa } => {
            let mut bytes = encode_v2(&base).unwrap();
            let vbytes = encode_validity_box(&base.validity).unwrap();
            let mut needle = Vec::with_capacity(5 + vbytes.len());
            needle.extend_from_slice(&[0, 7, 0, 0, 0]);
            needle.extend_from_slice(&vbytes);
            let pos = bytes
                .windows(needle.len())
                .position(|w| w == needle.as_slice())
                .expect("locate evidence tag before validity box in FMT-CLAIM-2");
            let mut replacement = Vec::with_capacity(33);
            replacement.push(4);
            replacement.extend_from_slice(&aoa.0.0);
            bytes.splice(pos + 1..pos + 2, replacement);
            match decode(&bytes).expect("decode patched Transferred FMT-CLAIM-2") {
                DecodedClaim::V2(c) => {
                    assert_eq!(c.evidence(), &EvidenceClass::Transferred { aoa });
                    c
                }
                DecodedClaim::V1(_) => unreachable!("v2 claim"),
            }
        }
        _ => base,
    }
}

fn sample_mass_claim(
    additivity: Additivity,
    absence: Option<AbsenceClass>,
    bases_list: &[BasisTag],
) -> Claim {
    let bases: BasisSet = bases_list.iter().cloned().collect();
    let meas = MeasurandId::new(
        QuantityKind::Mass,
        MethodEditionId::new("scale.v1").unwrap(),
        bases.clone(),
    )
    .unwrap();
    build_claim(
        shadow_world(),
        meas,
        QtySpec {
            unit: MeasUnit(1),
            bases,
            scale: Some(0),
        },
        additivity,
        Representation::Projected {
            value: ExactQty::new(100, 0, MeasUnit(1)),
            policy: ProjectionPolicyId(d(0x31)),
        },
        absence,
        EvidenceClass::Derived,
    )
}

fn write_claim(dir: &TestDir, name: &str, claim: &Claim) -> String {
    let path = dir.path().join(name);
    fs::write(&path, encode_v2(claim).unwrap()).unwrap();
    path.to_str().unwrap().to_owned()
}

#[test]
fn built_verbs_exposes_all_57_wired_m0_leaves_and_keeps_locked_rows_absent() {
    let names: Vec<&str> = built_verbs().iter().map(|v| v.name).collect();
    assert_eq!(names.len(), 57, "expected 57 wired M0 verbs: {names:?}");
    for wired in [
        "claim absence",
        "claim refclass list",
        "claim refclass show",
        "claim show",
        "claim support check",
        "claim support show",
        "data catalog",
        "data corpus audit",
        "data corpus build",
        "data exchange promote",
        "data exchange withdraw",
        "data license-check",
        "data mirror",
        "data notice",
        "data quarantine",
        "data resolver list",
        "data resolver snapshot",
        "data verify",
        "forecast due",
        "forecast ledger",
        "forecast register",
        "forecast resolve",
        "forest growth family show",
        "forest growth project",
        "forest inventory assimilate",
        "forest inventory cut",
        "forest inventory show",
        "forest regime check",
        "forest regime compile",
        "forest regime explain",
        "forest regime treatments",
        "substrate ask list",
        "substrate card explain",
        "substrate card show",
        "substrate card verify",
        "substrate crate contract",
        "substrate drift",
        "substrate lift list",
        "substrate scope status",
        "substrate status",
        "units calendar show",
        "units cards",
        "units map",
        "units money rate show",
        "units money show",
        "units show",
        "units time show",
    ] {
        assert!(names.contains(&wired), "missing wired verb `{wired}`");
    }
    assert!(!names.contains(&"substrate drift record"));
    assert!(!names.contains(&"substrate lift verify"));
    assert!(!names.contains(&"forest inventory voi"));
    assert!(!names.contains(&"forest regime search"));
}

#[test]
fn claim_show_parity_views_card_alias_world_aoa_and_g_exec_redaction() {
    let dir = TestDir::new("m0");
    let claim = sample_mass_claim(
        Additivity::Extensive { by: ExtBy::Mass },
        None,
        &[BasisTag::Green],
    );
    let path = write_claim(&dir, "mass.claim", &claim);

    // 1. Default view == View::Card exact P-8 byte parity with claim_show_json
    let out = invoke(&["claim", "show", &path, "--world", SHADOW, "--json"], None);
    assert_eq!(out.exit, 0, "{}", out.stderr);
    let facts = StateFacts {
        rows: RowState::Emitted,
        applicable: true,
        expires: None,
        landbase: claim.support.landbase,
        source_revised: false,
        conflicted: false,
        straddles: false,
    };
    let assessment = assess(
        &claim,
        AssessAt {
            as_of: claim.time.recorded.at.hi,
            anchor: Anchor::new(vec![]).unwrap(),
            policy: PolicyDigest(Digest32([0; 32])),
        },
        &[],
        &AssessEvidence {
            calibration: &[],
            acts: &[],
            facts: &facts,
        },
    )
    .unwrap();
    let mut expected =
        claim_show_json(&claim, &assessment, &shadow_world(), None, View::Card, None).unwrap();
    expected.push(b'\n');
    assert_eq!(out.stdout, expected);

    // 2. --view full includes assessment, assessment_digest, card, repr, world
    let full = invoke(
        &["claim", "show", &path, "--view", "full", "--world", SHADOW],
        None,
    );
    assert_eq!(full.exit, 0, "{}", full.stderr);
    let full_val = machine_output(&full);
    assert!(full_val.get("assessment").is_some());
    assert!(full_val.get("assessment_digest").is_some());
    assert!(full_val.get("card").is_some());
    assert!(full_val.get("world").is_some());

    // 3. Retired --card flag alias succeeds with deprecation stderr; conflicts with --view full -> 110
    let card_alias = invoke(&["claim", "show", &path, "--card", "--world", SHADOW], None);
    assert_eq!(card_alias.exit, 0, "{}", card_alias.stderr);
    assert_eq!(card_alias.stdout, expected);
    assert!(card_alias.stderr.contains("deprecated flag alias --card"));
    assert_refusal(
        &invoke(
            &[
                "claim", "show", &path, "--card", "--view", "full", "--world", SHADOW,
            ],
            None,
        ),
        110,
        2,
    );

    // 4. World mismatch refuses 114 (exit 3); Real via env refuses 308 (exit 7)
    assert_refusal(
        &invoke(
            &["claim", "show", &path, "--world", "shadow:other-tenant"],
            None,
        ),
        114,
        3,
    );
    assert_refusal(&invoke(&["claim", "show", &path], Some(REAL)), 308, 7);

    // 5. G-EXEC redaction: Redacted state facts emit state-only with ZERO numeric fields
    let redacted_path = write_claim(&dir, "redacted.claim", &claim);
    fs::write(
        format!("{redacted_path}.facts.json"),
        canonical::encode(&obj([("rows", RowState::Redacted.to_value())])).unwrap(),
    )
    .unwrap();
    let red_out = invoke(&["claim", "show", &redacted_path, "--world", SHADOW], None);
    assert_eq!(red_out.exit, 0, "{}", red_out.stderr);
    let red_val = machine_output(&red_out);
    assert_eq!(red_val.get("state").and_then(Value::as_str), Some("redacted"));
    assert!(red_val.get("value").is_none());
    assert!(red_val.get("card").is_none());

    // 6. G-AOA refusal 212 on Transferred absolute probability without AOA source
    let prob_meas = MeasurandId::new(
        QuantityKind::Dimensionless,
        MethodEditionId::new("prob.v1").unwrap(),
        BasisSet::new(),
    )
    .unwrap();
    let trans_claim = build_claim(
        shadow_world(),
        prob_meas,
        QtySpec {
            unit: MeasUnit(21),
            bases: BasisSet::new(),
            scale: Some(0),
        },
        Additivity::Intensive {
            weight: WeightKind::Area,
        },
        Representation::Closed(DistSpec::Bernoulli {
            p: Ratio::new(1, 2).unwrap(),
        }),
        None,
        EvidenceClass::Transferred { aoa: AoaId(d(0x77)) },
    );
    let trans_path = write_claim(&dir, "transferred.claim", &trans_claim);
    assert_refusal(
        &invoke(&["claim", "show", &trans_path, "--world", SHADOW], None),
        212,
        3,
    );
    // Supplying Inside verdict in .aoa.json allows read
    fs::write(
        format!("{trans_path}.aoa.json"),
        canonical::encode(&obj([(d(0x77).to_hex(), Value::str("Inside"))])).unwrap(),
    )
    .unwrap();
    let aoa_ok = invoke(&["claim", "show", &trans_path, "--world", SHADOW], None);
    assert_eq!(aoa_ok.exit, 0, "{}", aoa_ok.stderr);
}

#[test]
fn claim_absence_refclass_and_support_verbs() {
    let dir = TestDir::new("m0");
    let a0_claim = sample_mass_claim(
        Additivity::Intensive {
            weight: WeightKind::Area,
        },
        Some(AbsenceClass::A0),
        &[BasisTag::OvenDry],
    );
    let path_a = write_claim(&dir, "a.claim", &a0_claim);

    // 1. claim absence A0 -> NL-11 not_observable, null extent/q/decay
    let abs = invoke(
        &[
            "claim", "absence", &path_a, "--agent", "spb-v1", "--world", SHADOW,
        ],
        None,
    );
    assert_eq!(abs.exit, 0, "{}", abs.stderr);
    let abs_val = machine_output(&abs);
    assert_eq!(abs_val.get("absence_class").and_then(Value::as_str), Some("A0"));
    assert_eq!(abs_val.get("state").and_then(Value::as_str), Some("not_observable"));
    assert_eq!(abs_val.get("q"), Some(&Value::Null));
    assert_refusal(
        &invoke(&["claim", "absence", &path_a, "--world", SHADOW], None),
        110,
        2,
    );

    // 2. claim refclass list (seedless live registries/refclass.toml + pagination)
    let rlist = invoke(&["claim", "refclass", "list", "--world", SHADOW], None);
    assert_eq!(rlist.exit, 0, "{}", rlist.stderr);
    let rlist_val = machine_output(&rlist);
    assert_eq!(rlist_val, Value::Array(vec![]));

    let rlist_page = invoke(
        &[
            "claim", "refclass", "list", "--limit", "5", "--cursor", "0", "--world", SHADOW,
        ],
        None,
    );
    assert_eq!(rlist_page.exit, 0, "{}", rlist_page.stderr);
    let rpage_val = machine_output(&rlist_page);
    assert_eq!(rpage_val.get("total"), Some(&Value::Int(0)));
    assert_eq!(rpage_val.get("next_cursor"), Some(&Value::Null));
    assert_refusal(
        &invoke(
            &["claim", "refclass", "list", "--limit", "0", "--world", SHADOW],
            None,
        ),
        110,
        2,
    );

    // 3. claim refclass show (unknown ID -> 110)
    assert_refusal(
        &invoke(
            &["claim", "refclass", "show", "rc-does-not-exist", "--world", SHADOW],
            None,
        ),
        110,
        2,
    );

    // 4. claim support show (exact P-8 parity)
    let sshow = invoke(&["claim", "support", "show", &path_a, "--world", SHADOW], None);
    assert_eq!(sshow.exit, 0, "{}", sshow.stderr);
    let mut expected_ss = claim_support_show_json(&a0_claim, &shadow_world()).unwrap();
    expected_ss.push(b'\n');
    assert_eq!(sshow.stdout, expected_ss);

    // 5. claim support check: summing two Intensive claims refuses 102 with next_actions
    let b_claim = sample_mass_claim(
        Additivity::Intensive {
            weight: WeightKind::Area,
        },
        None,
        &[BasisTag::OvenDry],
    );
    let path_b = write_claim(&dir, "b.claim", &b_claim);
    let scheck = invoke(
        &[
            "claim", "support", "check", &path_a, &path_b, "--op", "sum", "--world", SHADOW,
        ],
        None,
    );
    assert_eq!(scheck.exit, 0, "{}", scheck.stderr);
    let sc_val = machine_output(&scheck);
    assert_eq!(sc_val.get("dry_run"), Some(&Value::Bool(true)));
    assert_eq!(sc_val.get("lawful"), Some(&Value::Bool(false)));
    assert_eq!(sc_val.get("status").and_then(Value::as_str), Some("refused"));
    assert_eq!(
        sc_val
            .get("refusal")
            .and_then(|r| r.get("code"))
            .and_then(Value::as_str),
        Some("FFOREST-REF-102")
    );
    assert_refusal(
        &invoke(
            &[
                "claim", "support", "check", &path_a, &path_b, "--op", "bogus", "--world", SHADOW,
            ],
            None,
        ),
        110,
        2,
    );
}

#[test]
fn units_all_seven_m0_verbs_and_raw_factor_109_refusal() {
    let dir = TestDir::new("m0");
    let claim = sample_mass_claim(
        Additivity::Extensive { by: ExtBy::Mass },
        None,
        &[
            BasisTag::Green,
            BasisTag::Rule(RuleEditionId("doyle.v1".into())),
            BasisTag::Merch(MerchSpecId("logs.16ft".into())),
        ],
    );
    let claim_path = write_claim(&dir, "unit.claim", &claim);

    // 1. units show
    let ushow = invoke(&["units", "show", &claim_path, "--world", SHADOW], None);
    assert_eq!(ushow.exit, 0, "{}", ushow.stderr);
    let mut expected_us = units_show_json(&claim).unwrap();
    expected_us.push(b'\n');
    assert_eq!(ushow.stdout, expected_us);

    // 2. units time show
    let tshow = invoke(&["units", "time", "show", &claim_path, "--world", SHADOW], None);
    assert_eq!(tshow.exit, 0, "{}", tshow.stderr);
    let mut expected_ts = units_time_show_json(&claim).unwrap();
    expected_ts.push(b'\n');
    assert_eq!(tshow.stdout, expected_ts);

    // 3. units calendar show (--site and --source + omitting both -> 110)
    let site_cal = SiteCalendar::new(
        ZoneRulesRef::new("2025b", "America/New_York").unwrap(),
        DayOffset::new(4 * 3600).unwrap(),
    )
    .unwrap();
    let site_path = dir.path().join("us-se.json");
    fs::write(&site_path, canonical::encode(&site_cal.to_value()).unwrap()).unwrap();
    let csite = invoke(
        &[
            "units",
            "calendar",
            "show",
            "--site",
            site_path.to_str().unwrap(),
            "--world",
            SHADOW,
        ],
        None,
    );
    assert_eq!(csite.exit, 0, "{}", csite.stderr);
    assert_eq!(
        machine_output(&csite).get("kind").and_then(Value::as_str),
        Some("site")
    );

    let rep_cal = ReportingCalendar::new(SourceId("ttpt".into()), PeriodRule::Bimonthly).unwrap();
    let rep_path = dir.path().join("ttpt.json");
    fs::write(&rep_path, canonical::encode(&rep_cal.to_value()).unwrap()).unwrap();
    let crep = invoke(
        &[
            "units",
            "calendar",
            "show",
            "--source",
            rep_path.to_str().unwrap(),
            "--world",
            SHADOW,
        ],
        None,
    );
    assert_eq!(crep.exit, 0, "{}", crep.stderr);
    assert_eq!(
        machine_output(&crep).get("kind").and_then(Value::as_str),
        Some("source")
    );
    assert_refusal(
        &invoke(&["units", "calendar", "show", "--world", SHADOW], None),
        110,
        2,
    );

    // 4. units money show <claim> --basis --json
    let unit = FaUnitRef {
        code: "USD".into(),
        version: 1,
    };
    let basis = MoneyBasis {
        level: PriceLevel::Nominal,
        tax: TaxBasis::PreTax,
        financing: Financing::Unlevered,
    };
    fs::write(
        format!("{claim_path}.money.json"),
        canonical::encode(&obj([
            ("basis", basis.to_value()),
            ("unit", unit.to_value()),
        ]))
        .unwrap(),
    )
    .unwrap();
    let mshow = invoke(
        &[
            "units", "money", "show", &claim_path, "--basis", "--world", SHADOW, "--json",
        ],
        None,
    );
    assert_eq!(mshow.exit, 0, "{}", mshow.stderr);
    let mut expected_ms = units_money_show_json(&claim, &unit, &basis).unwrap();
    expected_ms.push(b'\n');
    assert_eq!(mshow.stdout, expected_ms);

    // 5. units money rate show <rate>
    let rate = RateClaim {
        value: Ratio::new(7, 100).unwrap(),
        basis: basis.id().unwrap(),
        valuation_at: t0(),
        compounding: Compounding::Annual,
        day_count: DayCount::Act365Fixed,
        source: RateSource::OwnerHurdle,
    };
    let rate_path = dir.path().join("hurdle.json");
    fs::write(
        &rate_path,
        canonical::encode(&obj([
            ("basis", basis.to_value()),
            ("rate", rate.to_value()),
        ]))
        .unwrap(),
    )
    .unwrap();
    let rshow = invoke(
        &[
            "units",
            "money",
            "rate",
            "show",
            rate_path.to_str().unwrap(),
            "--world",
            SHADOW,
        ],
        None,
    );
    assert_eq!(rshow.exit, 0, "{}", rshow.stderr);
    let mut expected_rs = units_money_rate_show_json(&rate, Some(&basis)).unwrap();
    expected_rs.push(b'\n');
    assert_eq!(rshow.stdout, expected_rs);

    // 6. units cards --from ... --to ... (loads real definitional constants from registries/units.toml)
    let cards_out = invoke(
        &[
            "units",
            "cards",
            "--from",
            "Mass:scale.v1:Green",
            "--to",
            "Mass:scale.v1:OvenDry",
            "--support",
            "region=us-se",
            "--limit",
            "10",
            "--world",
            SHADOW,
        ],
        None,
    );
    assert_eq!(cards_out.exit, 0, "{}", cards_out.stderr);
    let cards_val = machine_output(&cards_out);
    assert_eq!(cards_val.get("cards"), Some(&Value::Array(vec![])));
    assert!(
        cards_val
            .get("constants")
            .and_then(Value::as_array)
            .is_some_and(|a| !a.is_empty()),
        "expected definitional constants from registries/units.toml"
    );

    // 7. units map: raw typed-in factor MUST refuse 109 (exit 3); registered card succeeds!
    let green_claim = sample_mass_claim(
        Additivity::Extensive { by: ExtBy::Mass },
        None,
        &[BasisTag::Green],
    );
    let green_path = write_claim(&dir, "green.claim", &green_claim);
    for raw in ["2.5", "3/2", "1000", "0.5@u21"] {
        assert_refusal(
            &invoke(
                &[
                    "units", "map", &green_path, "--card", raw, "--world", SHADOW,
                ],
                None,
            ),
            109,
            3,
        );
    }

    let from_m = MeasurandId::new(
        QuantityKind::Mass,
        MethodEditionId::new("scale.v1").unwrap(),
        [BasisTag::Green].into_iter().collect(),
    )
    .unwrap();
    let to_m = MeasurandId::new(
        QuantityKind::Mass,
        MethodEditionId::new("scale.v1").unwrap(),
        [BasisTag::OvenDry].into_iter().collect(),
    )
    .unwrap();
    let card = ConversionCard::new(
        CardId("pine-green-to-od-v1".into()),
        from_m,
        to_m,
        CardSupport {
            species_group: CodeId("pine".into()),
            product: None,
            region: RegionId("us-se".into()),
            diameter_class: None,
            season: SeasonMask::ALL_YEAR,
            mill: None,
        },
        CardForm::Constant(ExactQty::new(5, 1, MeasUnit(21))),
        None,
        EvidenceClass::Derived,
        ValidityBox::new(vec![(
            AxisKey::Code(CodeClassId("species".into())),
            AxisBound::Codes([CodeId("pine".into())].into_iter().collect()),
        )])
        .unwrap(),
        DocRef::ReferenceOnly {
            sha256: Sha256([0x11; 32]),
            locator: Url::parse("urn:test:pine-card").unwrap(),
            licence: LicenceTier::T1PublicDomain,
        },
    )
    .unwrap();
    let card_path = dir.path().join("pine_card.json");
    fs::write(&card_path, canonical::encode(&card.to_value()).unwrap()).unwrap();
    let mapped = invoke(
        &[
            "units",
            "map",
            &green_path,
            "--card",
            card_path.to_str().unwrap(),
            "--dry-run",
            "--world",
            SHADOW,
        ],
        None,
    );
    assert_eq!(mapped.exit, 0, "{}", mapped.stderr);
    let mapped_val = machine_output(&mapped);
    assert_eq!(mapped_val.get("dry_run"), Some(&Value::Bool(true)));
    assert_eq!(mapped_val.get("persisted"), Some(&Value::Bool(false)));
    assert_eq!(
        mapped_val.get("card_id").and_then(Value::as_str),
        Some("pine-green-to-od-v1")
    );
}

#[test]
fn substrate_all_five_read_verbs_inspect_live_registries() {
    // 1. substrate status (all + --closure filter + invalid closure -> 110)
    let st = invoke(&["substrate", "status", "--world", SHADOW, "--json"], None);
    assert_eq!(st.exit, 0, "{}", st.stderr);
    let st_val = machine_output(&st);
    assert!(
        st_val
            .get("count")
            .and_then(Value::as_int)
            .is_some_and(|n| n >= 5)
    );
    let st_main = invoke(
        &["substrate", "status", "--closure", "Main", "--world", SHADOW],
        None,
    );
    assert_eq!(st_main.exit, 0, "{}", st_main.stderr);
    assert_eq!(
        machine_output(&st_main)
            .get("closure_filter")
            .and_then(Value::as_str),
        Some("Main")
    );
    assert_refusal(
        &invoke(
            &["substrate", "status", "--closure", "Bogus", "--world", SHADOW],
            None,
        ),
        110,
        2,
    );

    // 2. substrate scope status
    let scope = invoke(&["substrate", "scope", "status", "--world", SHADOW], None);
    assert_eq!(scope.exit, 0, "{}", scope.stderr);
    let scope_val = machine_output(&scope);
    assert_eq!(scope_val.get("active").and_then(Value::as_str), Some("M0"));

    // 3. substrate crate contract (full + --section + traversal refusal)
    let con = invoke(
        &[
            "substrate",
            "crate",
            "contract",
            "fforest-cli",
            "--section",
            "refusals",
            "--world",
            SHADOW,
        ],
        None,
    );
    assert_eq!(con.exit, 0, "{}", con.stderr);
    let con_val = machine_output(&con);
    let sections = con_val.get("sections").and_then(Value::as_array).unwrap();
    assert_eq!(sections.len(), 1);
    assert_eq!(
        sections[0].get("heading").and_then(Value::as_str),
        Some("Refusals")
    );
    assert_refusal(
        &invoke(
            &["substrate", "crate", "contract", "../Cargo.toml", "--world", SHADOW],
            None,
        ),
        110,
        2,
    );

    // 4. substrate lift list (all + --id L-03 + unknown -> 110)
    let lifts = invoke(
        &["substrate", "lift", "list", "--id", "L-03", "--world", SHADOW],
        None,
    );
    assert_eq!(lifts.exit, 0, "{}", lifts.stderr);
    assert_eq!(machine_output(&lifts).get("count"), Some(&Value::Int(1)));
    assert_refusal(
        &invoke(
            &["substrate", "lift", "list", "--id", "L-99", "--world", SHADOW],
            None,
        ),
        110,
        2,
    );

    // 5. substrate drift (all + --since filter + malformed --since -> 110)
    let drift = invoke(
        &["substrate", "drift", "--since", "2026-01-01", "--world", SHADOW],
        None,
    );
    assert_eq!(drift.exit, 0, "{}", drift.stderr);
    assert!(
        machine_output(&drift)
            .get("count")
            .and_then(Value::as_int)
            .is_some_and(|n| n >= 1)
    );
    let drift_future = invoke(
        &["substrate", "drift", "--since", "2099-01-01", "--world", SHADOW],
        None,
    );
    assert_eq!(drift_future.exit, 0, "{}", drift_future.stderr);
    assert_eq!(machine_output(&drift_future).get("count"), Some(&Value::Int(0)));
    assert_refusal(
        &invoke(
            &["substrate", "drift", "--since", "not-a-date", "--world", SHADOW],
            None,
        ),
        110,
        2,
    );
}

#[test]
fn substrate_card_and_ask_m0_verbs_end_to_end() {
    // 1. substrate ask list --repo frankensim --json (13 Drafted rows in register order)
    let asks = invoke(
        &[
            "substrate",
            "ask",
            "list",
            "--repo",
            "frankensim",
            "--world",
            SHADOW,
            "--json",
        ],
        None,
    );
    assert_eq!(asks.exit, 0, "{}", asks.stderr);
    let asks_val = machine_output(&asks);
    let rows = asks_val.get("asks").and_then(Value::as_array).unwrap();
    assert_eq!(rows.len(), 13);
    assert_eq!(rows[0].get("id").and_then(Value::as_str), Some("UA-FSIM-1"));

    // 2. substrate card show Sitka MOE --json (si 1.08e10 Pa, line 49, unit MPa)
    let show = invoke(
        &[
            "substrate",
            "card",
            "show",
            "spruce-sitka-fpl-gtr282",
            "--property",
            "modulus_of_elasticity_bending",
            "--world",
            SHADOW,
            "--json",
        ],
        None,
    );
    assert_eq!(show.exit, 0, "{}", show.stderr);
    let show_val = machine_output(&show);
    assert_eq!(show_val.get("unit").and_then(Value::as_str), Some("MPa"));
    assert_eq!(
        show_val
            .get("source")
            .and_then(|s| s.get("line"))
            .and_then(Value::as_int),
        Some(49)
    );

    // 2b. substrate card show unlanded species refuses 537 (exit 6) as P-8 Refusal
    assert_refusal(
        &invoke(
            &[
                "substrate",
                "card",
                "show",
                "unlanded-pine-fpl-gtr282",
                "--property",
                "specific_gravity_basic",
                "--world",
                SHADOW,
                "--json",
            ],
            None,
        ),
        537,
        6,
    );

    // 2c. substrate card show twin pack returns Downstream source
    let show_twin = invoke(
        &[
            "substrate",
            "card",
            "show",
            "pine-loblolly-fpl-gtr282-twin",
            "--property",
            "specific_gravity_basic",
            "--world",
            SHADOW,
            "--json",
        ],
        None,
    );
    assert_eq!(show_twin.exit, 0, "{}", show_twin.stderr);
    let twin_val = machine_output(&show_twin);
    assert_eq!(
        twin_val.get("basis").and_then(Value::as_str),
        Some("Gravity.Basic")
    );
    assert_eq!(
        twin_val
            .get("source")
            .and_then(|s| s.get("kind"))
            .and_then(Value::as_str),
        Some("Downstream")
    );

    // 3. substrate card explain loblolly --law wood_moisture --json (exit 0, Eq4_9 complete, Eq5_3 missing, 3 joined asks)
    let explain = invoke(
        &[
            "substrate",
            "card",
            "explain",
            "pine-loblolly-fpl-gtr282",
            "--law",
            "wood_moisture",
            "--world",
            SHADOW,
            "--json",
        ],
        None,
    );
    assert_eq!(explain.exit, 0, "{}", explain.stderr);
    let exp_val = machine_output(&explain);
    assert_eq!(
        exp_val.get("next_action").and_then(Value::as_str),
        Some("fforest substrate ask list --repo frankensim")
    );
    assert_eq!(
        exp_val.get("twin_id").and_then(Value::as_str),
        Some("pine-loblolly-fpl-gtr282-twin")
    );
    assert_eq!(
        exp_val.get("asks").and_then(Value::as_array).unwrap().len(),
        3
    );

    // 4. substrate card verify --pin <active rev> --json (exit 0, 36 packs)
    let verify = invoke(
        &[
            "substrate",
            "card",
            "verify",
            "--pin",
            "f2cc89fb856c8a187c5ff93f786ab399ffb9fa87",
            "--world",
            SHADOW,
            "--json",
        ],
        None,
    );
    assert_eq!(verify.exit, 0, "{}", verify.stderr);
    let ver_val = machine_output(&verify);
    assert_eq!(ver_val.get("pack_count"), Some(&Value::Int(36)));
    assert_eq!(
        ver_val.get("status").and_then(Value::as_str),
        Some("no record")
    );

    // 4b. abbreviated rev refuses 529 (exit 8) and unknown flag refuses 110 (exit 2)
    assert_refusal(
        &invoke(
            &[
                "substrate",
                "card",
                "verify",
                "--pin",
                "f2cc89fb",
                "--world",
                SHADOW,
                "--json",
            ],
            None,
        ),
        529,
        8,
    );
    assert_refusal(
        &invoke(
            &[
                "substrate",
                "ask",
                "list",
                "--bogus-flag",
                "x",
                "--world",
                SHADOW,
                "--json",
            ],
            None,
        ),
        110,
        2,
    );
}

#[test]
fn forecast_m0_adapters_call_verbs() {
    use fforest_core::data_contract::{
        Cadence, EvidenceMethod, OutcomeVintageRule, OutcomeProductRecord, ResolverSourceSpec,
    };
    use fforest_core::ids::{PersonId, ReleaseId, RoleId, SeriesId, SessionId};
    use fforest_core::sha256::sha256;
    use fforest_core::snapshot::Snapshot;
    use fforest_core::time::{TimeInterval, VintageRef};
    use fforest_ledger::forecast_registry::FcstRegistry;
    use fforest_ledger::forecast_registry::eligibility::InfoSetSnapshots;
    use fforest_ledger::forecast_registry::resolve::{SnapshotOutcomeRow, SnapshotPayload};
    use fforest_ledger::forecast_registry::snapshot_import::{
        LocalGitReceiveSubmitter, MIRROR_ROLE, StagedSnapshotBundle, import_snapshot,
    };
    use fforest_ledger::forecast_registry::verbs::{
        BaselineSpec, DueRequest, LedgerRequest, RegisterRequest, ResolveRequest,
        commit_study_json, due, ledger, parse_question_arg, parse_rule_arg, question_id_of,
        register, resolve, resolve_question_arg, save_store_questions, save_store_resolvers,
    };
    use fforest_ledger::ledger::store::{StorageModel, StoreOptions};
    use fforest_ledger::witness::{WitnessKeyRow, WitnessKeys, synthetic_keypair};
    use std::collections::BTreeMap;

    let store = TestDir::new("forecast-parity");
    let store_dir = store.path().to_path_buf();

    let t = |days: i64| ForestTime::from_micros((1_767_225_600 + days * 86_400) * 1_000_000);
    let evidence_hex = Digest32([0xee; 32]).to_hex();
    let write_opts = StoreOptions {
        storage_model: StorageModel::RecordedExt4LinuxX86_64 {
            evidence: Digest32([0xee; 32]),
        },
        ..StoreOptions::default()
    };
    let public_world = WorldKind::Real {
        tenant: TenantId::new("public").unwrap(),
    };
    let seed = [0x33u8; 32];
    let (pubkey, key_id) = synthetic_keypair(&seed);
    let owner = Principal::Human {
        person: PersonId("owner".into()),
        role: RoleId("owner".into()),
    };
    let keys = WitnessKeys::from_rows(vec![WitnessKeyRow {
        remote: "origin".into(),
        ed25519_pub: pubkey,
        key_id,
        added_by: owner.clone(),
    }])
    .unwrap();
    let resolver = ResolverSourceSpec {
        source_key: "tx.tfs.ttpt".into(),
        stream_id: "tx.ttpt.pine_saw".into(),
        region_domain: "tx-east".into(),
        cluster_unit: "release_epoch".into(),
        unit_basis: "USD/green_short_ton".into(),
        outcome_vintage_rule: OutcomeVintageRule::FirstPublicationHashed,
        expected_lag_days: (46, 72),
        cadence: Cadence::Bimonthly,
        prior_rho: None,
    };
    save_store_resolvers(&store_dir, std::slice::from_ref(&resolver)).unwrap();

    let mut reg = FcstRegistry::open(&store_dir, public_world.clone(), write_opts.clone()).unwrap();
    reg.register_resolver(resolver.clone()).unwrap();
    reg.set_witness_config("origin", keys.clone());
    let clock_t = t(10);
    let clock_bounds = TimeBounds::new(
        clock_t,
        clock_t,
        TimeEvidence {
            source: TimeSource::HostClock,
            receipt: None,
        },
    )
    .unwrap();
    reg.set_ledger_clock(clock_bounds);

    let q_json = format!(
        "{{\"series\":\"tx.ttpt.pine_saw\",\"source\":\"tx.tfs.ttpt\",\"target\":{{\"end\":{},\"start\":{}}}}}",
        t(90).as_micros(),
        t(30).as_micros()
    );
    let q_arg = parse_question_arg(&q_json).unwrap();
    let qid = question_id_of(&q_arg);
    let q_spec = resolve_question_arg(&q_arg, &BTreeMap::new()).unwrap();
    let mut known_qs = BTreeMap::new();
    known_qs.insert(qid, q_spec.clone());
    save_store_questions(&store_dir, &known_qs).unwrap();

    let study_json = format!(
        "{{\"calendar\":[{},{}],\"clusters\":[[\"release_epoch\",1]],\"design\":\"QuarterMerge\",\"domain\":null,\"estimand\":{{\"bases\":[],\"kind\":\"Price\",\"method\":\"ttpt-v1\"}},\"family\":\"World\",\"hindcast_weight\":\"0/1\",\"horizon\":30,\"lane\":\"ttpt.pine_saw\",\"power\":null,\"purpose\":\"Calibration\",\"regime\":\"AnytimeValid\",\"region\":\"tx-east\",\"resolver\":\"tx.ttpt.pine_saw\",\"roster\":[[{},\"{}\"]],\"scoring\":{{\"Crps\":{{\"span\":{{\"Constant\":100}},\"weights\":\"Equal\"}}}},\"support\":{{\"cluster\":null,\"landbase\":null,\"space\":{{\"Region\":\"tx-east\"}},\"time\":{{\"Span\":{{\"hi\":{},\"lo\":{}}}}}}},\"tolerances\":[],\"version\":1,\"vintage\":\"FirstPublicationHashed\"}}",
        t(10).as_micros(),
        t(40).as_micros(),
        t(10).as_micros(),
        qid.0.to_hex(),
        t(90).as_micros(),
        t(30).as_micros(),
    );
    commit_study_json(&mut reg, study_json.as_bytes(), owner).unwrap();

    let dist_json = r#"{"Closed":{"Normal":{"mu":32,"sd":2}}}"#;
    // Exercise a real witnessed historical value, separately from the outcome.
    let import_value = |reg: &mut FcstRegistry, start, end, value, day, release: &str| {
        let payload = SnapshotPayload {
            rows: vec![SnapshotOutcomeRow {
                series: SeriesId("tx.ttpt.pine_saw".into()),
                valid: TimeInterval::new(t(start), t(end)).unwrap(),
                product: OutcomeProductRecord {
                    product_id: "ttpt-pine-saw".into(),
                    source_key: "tx.tfs.ttpt".into(),
                    method: EvidenceMethod::AdministrativeReport,
                    measurand: MeasurandId::new(
                        QuantityKind::Price,
                        MethodEditionId::new("ttpt-v1").unwrap(),
                        BasisSet::new(),
                    )
                    .unwrap(),
                    evalid: None,
                },
                row_state: RowState::Emitted,
                value: Some(ExactQty::new(value, 0, MeasUnit(1))),
                auction_status: None,
                auction_price: None,
                origin: Principal::Human {
                    person: PersonId("mirror".into()),
                    role: RoleId(MIRROR_ROLE.into()),
                },
            }],
        };
        let blob = payload.p8_bytes().unwrap();
        let pub_bounds = TimeBounds::new(
            t(day),
            t(day),
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .unwrap();
        let snap = Snapshot::new(
            SourceId("tx.tfs.ttpt".into()),
            VintageRef {
                source: SourceId("tx.tfs.ttpt".into()),
                tag: release.into(),
            },
            ReleaseId(release.into()),
            pub_bounds,
            sha256(&blob),
            t(day),
            sha256(b"terms-v1"),
            Principal::Human {
                person: PersonId("mirror".into()),
                role: RoleId(MIRROR_ROLE.into()),
            },
        )
        .unwrap();
        let snap_id = snap.id();
        let digest = sha256(&blob);
        let bundle = StagedSnapshotBundle {
            snapshot_bytes: snap.p8_bytes(),
            publisher_blob: blob,
            mirror_receipt: None,
        };
        let submitter = LocalGitReceiveSubmitter {
            seed,
            commit_id: "0123456789abcdef0123456789abcdef01234567".into(),
            refname: "refs/heads/snap".into(),
            received: t(day),
        };
        let h = reg.expected_head().unwrap();
        import_snapshot(reg, &bundle, snap_id, h, &submitter).unwrap();
        digest
    };
    let history = import_value(&mut reg, -60, 0, 37, 5, "2026-01");
    let info =
        fforest_ledger::forecast_registry::inputs::retain_info_set(&store_dir, &[history]).unwrap();
    let info_hex = info.0.to_hex();
    let proc_hex = Digest32([0x44; 32]).to_hex();
    let store_str = store_dir.to_str().unwrap().to_owned();
    let clock_us = clock_t.as_micros().to_string();
    let env_vars = [
        ("FFOREST_STORE", store_str.as_str()),
        ("FFOREST_STORAGE_EVIDENCE", evidence_hex.as_str()),
        ("FFOREST_PRINCIPAL", "agent:fforest-cli:test:1:sess-parity"),
        ("FFOREST_INFO_SET", info_hex.as_str()),
        ("FFOREST_PROCEDURE", proc_hex.as_str()),
        ("FFOREST_LEDGER_CLOCK_US", clock_us.as_str()),
    ];

    // 1. forecast register (--dry-run first, then live commit) exact P-8 byte parity with verbs::register.
    let preview = |question: &str| {
        fforest_cli::with_test_env(&env_vars, || {
            invoke(
                &[
                    "forecast",
                    "register",
                    "--question",
                    question,
                    "--dist",
                    dist_json,
                    "--rule",
                    "strict",
                    "--baseline",
                    "persistence",
                    "--dry-run",
                    "--world",
                    "real:public",
                    "--json",
                ],
                None,
            )
        })
    };
    // The library's in-memory trust configuration cannot authorize a new CLI reader.
    let before = reg.expected_head().unwrap();
    let untrusted = preview(&q_json);
    assert_eq!(untrusted.exit, 3, "{}", untrusted.stderr);
    assert!(untrusted.stderr.contains("FFOREST-REF-224"));
    assert_eq!(reg.expected_head().unwrap(), before);
    let keys_toml = format!(
        "[[key]]\nremote = \"origin\"\ned25519_pub = \"{}\"\nkey_id = \"{}\"\n[key.added_by]\nkind = \"Human\"\nperson = \"owner\"\nrole = \"owner\"\n",
        Digest32(pubkey).to_hex(),
        key_id.to_hex(),
    );
    fs::write(store_dir.join("witness_keys.toml"), keys_toml).unwrap();
    let cli_reg_dry = preview(&q_json);
    assert_eq!(cli_reg_dry.exit, 0, "{}", cli_reg_dry.stderr);
    assert_eq!(reg.expected_head().unwrap(), before);

    let caller = Principal::Agent {
        program: "fforest-cli".into(),
        model: "test".into(),
        version: "1".into(),
        session: SessionId("sess-parity".into()),
    };
    let lib_reg_req = RegisterRequest {
        question: q_arg.clone(),
        dist_json: dist_json.into(),
        rule: parse_rule_arg("strict").unwrap(),
        baseline: Some(BaselineSpec::FromInputs("persistence".into())),
        lead: None,
        procedure: Digest32([0x44; 32]),
        info_set: info,
        status_p: None,
        dry_run: true,
        known_questions: known_qs.clone(),
    };
    let lib_reg_dry = register(&mut reg, &lib_reg_req, Some(caller.clone())).unwrap();
    assert_eq!(cli_reg_dry.stdout.strip_suffix(b"\n").unwrap(), lib_reg_dry.as_slice());

    // Live commit via CLI adapter, then verify idempotent library call returns identical bytes.
    let commit = |question: &str| fforest_cli::with_test_env(&env_vars, || {
        invoke(
            &[
                "forecast",
                "register",
                "--question",
                question,
                "--dist",
                dist_json,
                "--rule",
                "strict",
                "--baseline",
                "persistence",
                "--world",
                "real:public",
                "--json",
            ],
            None,
        )
    });
    let cli_reg = commit(&q_json);
    assert_eq!(cli_reg.exit, 0, "{}", cli_reg.stderr);
    let index = reg.build_index().unwrap();
    let records = index
        .query(|cells| cells[&fforest_core::ids::CELL_FCST].registrations.clone())
        .value;
    assert_eq!(records.len(), 2);
    assert_eq!(records[1].record.baselines, vec![records[0].id]);
    assert_eq!(records[0].record.info_set, info);
    assert!(matches!(&records[0].record.dist,
        fforest_claim::claim::representation::Representation::Closed(fforest_core::units::DistSpec::Dirac{at,..})
        if *at == ExactQty::new(37, 0, MeasUnit(1))));
    let mut lib_reg_live_req = lib_reg_req;
    lib_reg_live_req.dry_run = false;
    let lib_reg_live = register(&mut reg, &lib_reg_live_req, Some(caller)).unwrap();
    assert_eq!(cli_reg.stdout.strip_suffix(b"\n").unwrap(), lib_reg_live.as_slice());

    // A good advisory catalogue must never hide a damaged committed question.
    let head = reg.expected_head().unwrap();
    let id = qid.0.to_hex();
    let preimage = store_dir.join("questions").join(format!("{id}.json"));
    let bytes = fs::read(&preimage).unwrap();
    fs::write(&preimage, b"[]").unwrap();
    for question in [&id, &q_json] {
        for damaged in [preview(question), commit(question)] {
            assert_eq!(damaged.exit, 8, "{question}: {}", damaged.stderr);
            assert!(damaged.stderr.contains("FFOREST-REF-218"));
            assert_eq!(reg.expected_head().unwrap(), head);
            assert_eq!(fs::read(&preimage).unwrap(), b"[]");
        }
    }
    fs::write(&preimage, &bytes).unwrap();

    // Reopen by ID with an unusable legacy cache. An idempotent retry
    // must return the original receipt without advancing the journal.
    let cache = store_dir.join("forecast_questions.p8.json");
    fs::rename(&cache, store_dir.join("held-cache")).unwrap();
    fs::create_dir(&cache).unwrap();
    let retry = commit(&id);
    assert_eq!(reg.expected_head().unwrap(), head);
    assert_eq!(retry.exit, 0, "retry by ID: {}", retry.stderr);
    assert_eq!(retry.stdout, cli_reg.stdout);
    assert_eq!(fs::read(&preimage).unwrap(), bytes);
    assert!(cache.is_dir());

    // 2. forecast due exact P-8 byte parity with verbs::due.
    let now_us = t(100).as_micros().to_string();
    let cli_due = fforest_cli::with_test_env(&env_vars, || {
        invoke(
            &[
                "forecast",
                "due",
                "--now",
                &now_us,
                "--world",
                "real:public",
                "--json",
            ],
            None,
        )
    });
    assert_eq!(cli_due.exit, 0, "{}", cli_due.stderr);
    let lib_due = due(
        &reg,
        &DueRequest {
            now: t(100),
            lane: None,
            auction_lot_dates: BTreeMap::new(),
            info_sets: InfoSetSnapshots::default(),
        },
    )
    .unwrap();
    assert_eq!(cli_due.stdout.strip_suffix(b"\n").unwrap(), lib_due.as_slice());

    // 3. forecast ledger exact P-8 byte parity with verbs::ledger.
    let cli_led = fforest_cli::with_test_env(&env_vars, || {
        invoke(&["forecast", "ledger", "--world", "real:public", "--json"], None)
    });
    assert_eq!(cli_led.exit, 0, "{}", cli_led.stderr);
    let lib_led = ledger(
        &reg,
        &LedgerRequest {
            lane: None,
            question: None,
            known_questions: known_qs.clone(),
            info_sets: InfoSetSnapshots::default(),
        },
    )
    .unwrap();
    assert_eq!(cli_led.stdout.strip_suffix(b"\n").unwrap(), lib_led.as_slice());

    // 4. forecast resolve (--dry-run + --confirm) exact P-8 byte parity with verbs::resolve.
    import_value(&mut reg, 30, 90, 33, 100, "2026-04");

    let cli_res_dry = fforest_cli::with_test_env(&env_vars, || {
        invoke(
            &[
                "forecast",
                "resolve",
                "--question",
                &q_json,
                "--dry-run",
                "--world",
                "real:public",
                "--json",
            ],
            None,
        )
    });
    assert_eq!(cli_res_dry.exit, 0, "{}", cli_res_dry.stderr);
    let lib_res_dry = resolve(
        &mut reg,
        &ResolveRequest {
            question: q_spec.clone(),
            dry_run: true,
            confirm: None,
        },
    )
    .unwrap();
    assert_eq!(cli_res_dry.stdout.strip_suffix(b"\n").unwrap(), lib_res_dry.as_slice());
    let by_id = fforest_cli::with_test_env(&env_vars, || {
        invoke(
            &["forecast", "resolve", "--question", &id, "--dry-run", "--world", "real:public", "--json"],
            None,
        )
    });
    assert_eq!(by_id.exit, 0, "{}", by_id.stderr);
    assert_eq!(by_id.stdout, cli_res_dry.stdout);

    let confirm_hex = machine_output(&cli_res_dry)
        .get("confirm_digest")
        .and_then(Value::as_str)
        .unwrap()
        .to_owned();
    let cli_res_commit = fforest_cli::with_test_env(&env_vars, || {
        invoke(
            &[
                "forecast",
                "resolve",
                "--question",
                &q_json,
                "--confirm",
                &confirm_hex,
                "--world",
                "real:public",
                "--json",
            ],
            None,
        )
    });
    assert_eq!(cli_res_commit.exit, 0, "{}", cli_res_commit.stderr);
    let res_val = machine_output(&cli_res_commit);
    assert_eq!(res_val.get("dry_run"), Some(&Value::Bool(false)));
    assert!(res_val.get("resolution").is_some());
}

#[test]
fn forecast_trust_boundaries_clock_principal_procedure_and_info_set() {
    use fforest_core::canonical::{Canonical, encode};
    use fforest_core::data_contract::{
        Cadence, EvidenceMethod, OutcomeProductRecord, OutcomeVintageRule, ResolverSourceSpec,
        RowState,
    };
    use fforest_core::ids::{
        CELL_FCST, ClaimId, PersonId, ReleaseId, RoleId, SeriesId, SessionId,
    };
    use fforest_core::sha256::sha256;
    use fforest_core::snapshot::Snapshot;
    use fforest_core::time::{TimeInterval, VintageRef};
    use fforest_ledger::forecast_registry::{CorrectionTag, FcstRegistry, ForecasterIdentity};
    use fforest_ledger::forecast_registry::resolve::{SnapshotOutcomeRow, SnapshotPayload};
    use fforest_ledger::forecast_registry::snapshot_import::{
        LocalGitReceiveSubmitter, MIRROR_ROLE, StagedSnapshotBundle, import_snapshot,
    };
    use fforest_ledger::forecast_registry::verbs::{
        commit_study_json, parse_question_arg, question_id_of, save_store_questions,
        save_store_resolvers,
    };
    use fforest_ledger::ledger::RecordKind;
    use fforest_ledger::ledger::store::{CellJournal, StorageModel, StoreOptions};
    use fforest_ledger::witness::{
        GitReceiveToken, WitnessKeyRow, WitnessKeys, WitnessKind, WitnessReceipt, head_manifest,
        prepare_witness_record, synthetic_keypair,
    };
    use std::collections::BTreeMap;

    let store = TestDir::new("forecast-trust-bounds");
    let store_dir = store.path().to_path_buf();
    let t = |days: i64| ForestTime::from_micros((1_767_225_600 + days * 86_400) * 1_000_000);
    let evidence_hex = Digest32([0xee; 32]).to_hex();
    let write_opts = StoreOptions {
        storage_model: StorageModel::RecordedExt4LinuxX86_64 {
            evidence: Digest32([0xee; 32]),
        },
        ..StoreOptions::default()
    };
    let shadow_world = WorldKind::Shadow {
        tenant: TenantId::new("trust-pilot").unwrap(),
    };
    let seed = [0x51u8; 32];
    let (pubkey, key_id) = synthetic_keypair(&seed);
    let owner = Principal::Human {
        person: PersonId("owner".into()),
        role: RoleId("owner".into()),
    };
    let keys = WitnessKeys::from_rows(vec![WitnessKeyRow {
        remote: "origin".into(),
        ed25519_pub: pubkey,
        key_id,
        added_by: owner.clone(),
    }])
    .unwrap();
    let keys_toml = format!(
        "[[key]]\nremote = \"origin\"\ned25519_pub = \"{}\"\nkey_id = \"{}\"\n[key.added_by]\nkind = \"Human\"\nperson = \"owner\"\nrole = \"owner\"\n",
        Digest32(pubkey).to_hex(),
        key_id.to_hex(),
    );
    fs::write(store_dir.join("witness_keys.toml"), keys_toml).unwrap();

    let resolver = ResolverSourceSpec {
        source_key: "tx.tfs.ttpt".into(),
        stream_id: "tx.ttpt.pine_saw".into(),
        region_domain: "tx-east".into(),
        cluster_unit: "release_epoch".into(),
        unit_basis: "USD/green_short_ton".into(),
        outcome_vintage_rule: OutcomeVintageRule::FirstPublicationHashed,
        expected_lag_days: (46, 72),
        cadence: Cadence::Bimonthly,
        prior_rho: None,
    };
    save_store_resolvers(&store_dir, std::slice::from_ref(&resolver)).unwrap();

    let mut reg = FcstRegistry::open(&store_dir, shadow_world.clone(), write_opts).unwrap();
    reg.register_resolver(resolver).unwrap();
    reg.set_witness_config("origin", keys);
    reg.set_fixture_clock(t(10), t(10)).unwrap();

    let q_json = format!(
        "{{\"series\":\"tx.ttpt.pine_saw\",\"source\":\"tx.tfs.ttpt\",\"target\":{{\"end\":{},\"start\":{}}}}}",
        t(90).as_micros(),
        t(30).as_micros()
    );
    let q_arg = parse_question_arg(&q_json).unwrap();
    let qid = question_id_of(&q_arg);
    let q_spec = fforest_ledger::forecast_registry::verbs::resolve_question_arg(
        &q_arg,
        &BTreeMap::new(),
    )
    .unwrap();
    save_store_questions(&store_dir, &BTreeMap::from([(qid, q_spec)])).unwrap();
    let study_json = format!(
        "{{\"calendar\":[{},{}],\"clusters\":[[\"release_epoch\",1]],\"design\":\"QuarterMerge\",\"domain\":null,\"estimand\":{{\"bases\":[],\"kind\":\"Price\",\"method\":\"ttpt-v1\"}},\"family\":\"World\",\"hindcast_weight\":\"0/1\",\"horizon\":30,\"lane\":\"ttpt.pine_saw\",\"power\":null,\"purpose\":\"Calibration\",\"regime\":\"AnytimeValid\",\"region\":\"tx-east\",\"resolver\":\"tx.ttpt.pine_saw\",\"roster\":[[{},\"{}\"]],\"scoring\":{{\"Crps\":{{\"span\":{{\"Constant\":100}},\"weights\":\"Equal\"}}}},\"support\":{{\"cluster\":null,\"landbase\":null,\"space\":{{\"Region\":\"tx-east\"}},\"time\":{{\"Span\":{{\"hi\":{},\"lo\":{}}}}}}},\"tolerances\":[],\"version\":1,\"vintage\":\"FirstPublicationHashed\"}}",
        t(10).as_micros(),
        t(40).as_micros(),
        t(10).as_micros(),
        qid.0.to_hex(),
        t(90).as_micros(),
        t(30).as_micros(),
    );
    commit_study_json(&mut reg, study_json.as_bytes(), owner).unwrap();

    // Stage witnessed historical observation so persistence baseline resolves cleanly.
    let hist_payload = SnapshotPayload {
        rows: vec![SnapshotOutcomeRow {
            series: SeriesId("tx.ttpt.pine_saw".into()),
            valid: TimeInterval::new(t(-60), t(0)).unwrap(),
            product: OutcomeProductRecord {
                product_id: "ttpt-pine-saw".into(),
                source_key: "tx.tfs.ttpt".into(),
                method: EvidenceMethod::AdministrativeReport,
                measurand: MeasurandId::new(
                    QuantityKind::Price,
                    MethodEditionId::new("ttpt-v1").unwrap(),
                    BasisSet::new(),
                )
                .unwrap(),
                evalid: None,
            },
            row_state: RowState::Emitted,
            value: Some(ExactQty::new(37, 0, MeasUnit(1))),
            auction_status: None,
            auction_price: None,
            origin: Principal::Human {
                person: PersonId("mirror".into()),
                role: RoleId(MIRROR_ROLE.into()),
            },
        }],
    };
    let blob = hist_payload.p8_bytes().unwrap();
    let hist_sha = sha256(&blob);
    let snap = Snapshot::new(
        SourceId("tx.tfs.ttpt".into()),
        VintageRef {
            source: SourceId("tx.tfs.ttpt".into()),
            tag: "2026-01".into(),
        },
        ReleaseId("2026-01".into()),
        TimeBounds::new(
            t(5),
            t(5),
            TimeEvidence {
                source: TimeSource::Mirror,
                receipt: None,
            },
        )
        .unwrap(),
        hist_sha,
        t(5),
        sha256(b"terms-v1"),
        Principal::Human {
            person: PersonId("mirror".into()),
            role: RoleId(MIRROR_ROLE.into()),
        },
    )
    .unwrap();
    let submitter = LocalGitReceiveSubmitter {
        seed,
        commit_id: "0123456789abcdef0123456789abcdef01234567".into(),
        refname: "refs/heads/snap".into(),
        received: t(5),
    };
    let h_imp = reg.expected_head().unwrap();
    import_snapshot(
        &mut reg,
        &StagedSnapshotBundle {
            snapshot_bytes: snap.p8_bytes(),
            publisher_blob: blob,
            mirror_receipt: None,
        },
        snap.id(),
        h_imp,
        &submitter,
    )
    .unwrap();
    let info =
        fforest_ledger::forecast_registry::inputs::retain_info_set(&store_dir, &[hist_sha]).unwrap();
    let info_hex = info.0.to_hex();
    let store_str = store_dir.to_str().unwrap().to_owned();
    let dist_json = r#"{"Closed":{"Normal":{"mu":32,"sd":2}}}"#;

    let run_reg = |extra: &[(&str, &str)]| {
        let mut env = vec![
            ("FFOREST_STORE", store_str.as_str()),
            ("FFOREST_STORAGE_EVIDENCE", evidence_hex.as_str()),
        ];
        env.extend_from_slice(extra);
        fforest_cli::with_test_env(&env, || {
            invoke(
                &[
                    "forecast",
                    "register",
                    "--question",
                    &q_json,
                    "--dist",
                    dist_json,
                    "--rule",
                    "strict",
                    "--baseline",
                    "persistence",
                    "--world",
                    "shadow:trust-pilot",
                    "--json",
                ],
                None,
            )
        })
    };

    // 1. Missing clock in Shadow world refuses 222 (exit 3) without mutating head.
    let head0 = reg.expected_head().unwrap();
    let no_clock = run_reg(&[
        ("FFOREST_PRINCIPAL", "human:analyst:forecaster"),
        ("FFOREST_INFO_SET", info_hex.as_str()),
    ]);
    assert_refusal(&no_clock, 222, 3);
    assert_eq!(reg.expected_head().unwrap(), head0);

    // 2. Missing FFOREST_INFO_SET refuses 224 (never silently fabricates b"[]").
    let early_s = t(10).as_micros().to_string();
    let no_info = run_reg(&[
        ("FFOREST_PRINCIPAL", "human:analyst:forecaster"),
        ("FFOREST_LEDGER_CLOCK_US", early_s.as_str()),
    ]);
    assert_refusal(&no_info, 224, 3);
    assert_eq!(reg.expected_head().unwrap(), head0);

    // 3. Interval overlap [t(25), t(30)] and [t(25), t(35)] against window.lo = t(30) refuse 222.
    let lo25 = t(25).as_micros().to_string();
    for hi_day in [30, 35] {
        let hi_s = t(hi_day).as_micros().to_string();
        let overlap = run_reg(&[
            ("FFOREST_PRINCIPAL", "human:analyst:forecaster"),
            ("FFOREST_INFO_SET", info_hex.as_str()),
            ("FFOREST_LEDGER_CLOCK_LO_US", lo25.as_str()),
            ("FFOREST_LEDGER_CLOCK_HI_US", hi_s.as_str()),
        ]);
        assert_refusal(&overlap, 222, 3);
        assert_eq!(reg.expected_head().unwrap(), head0);
    }

    // 4. All Principal variants: Baseline/Reference (string & JSON) refuse 235; Human/Agent/Model JSON succeed.
    for bad_principal in [
        "baseline:persistence",
        "reference:tx.tfs.ttpt:tx.ttpt.pine_saw",
        r#"{"Baseline":{"id":"persistence"}}"#,
        r#"{"Reference":{"institution":"tx.tfs.ttpt","series":"tx.ttpt.pine_saw"}}"#,
    ] {
        let bad = run_reg(&[
            ("FFOREST_PRINCIPAL", bad_principal),
            ("FFOREST_INFO_SET", info_hex.as_str()),
            ("FFOREST_LEDGER_CLOCK_US", early_s.as_str()),
        ]);
        assert_refusal(&bad, 235, 3);
        assert_eq!(reg.expected_head().unwrap(), head0);
    }

    // 5. FFOREST_LEDGER_CLOCK_US in Shadow MUST stamp HostClock + receipt:None (NEVER Mirror!)
    //    and FMT-FORECASTER-1 JSON binds procedure id cleanly; without witness it stays ineligible (225).
    let forecaster = ForecasterIdentity::new(
        Digest32([0x11; 32]),
        Digest32([0x22; 32]),
        Digest32([0x33; 32]),
        Digest32([0x44; 32]),
        Digest32([0x55; 32]),
        Digest32([0x66; 32]),
    );
    let proc_json = String::from_utf8(forecaster.p8_bytes()).unwrap();
    let model_json = String::from_utf8(
        encode(
            &Principal::Model {
                id: fforest_core::ids::ModelId("pine-m1".into()),
                version: fforest_core::ids::SemVer {
                    major: 1,
                    minor: 2,
                    patch: 3,
                },
            }
            .to_value(),
        )
        .unwrap(),
    )
    .unwrap();
    let ok_fixture = run_reg(&[
        ("FFOREST_PRINCIPAL", model_json.as_str()),
        ("FFOREST_INFO_SET", info_hex.as_str()),
        ("FFOREST_LEDGER_CLOCK_US", early_s.as_str()),
        ("FFOREST_PROCEDURE", proc_json.as_str()),
    ]);
    assert_eq!(ok_fixture.exit, 0, "{}", ok_fixture.stderr);
    let journal = CellJournal::open(
        &store_dir,
        CELL_FCST,
        shadow_world.clone(),
        StoreOptions {
            storage_model: StorageModel::ReadOnly,
            ..StoreOptions::default()
        },
    )
    .unwrap();
    let last_reg = journal
        .records()
        .unwrap()
        .into_iter()
        .rev()
        .find(|r| r.kind == RecordKind::Registration)
        .unwrap();
    assert_eq!(last_reg.recorded.evidence.source, TimeSource::HostClock);
    assert_eq!(last_reg.recorded.evidence.receipt, None);

    // Without witness, forecast ledger reports ineligible (225) regardless of caller env hints.
    let led_before = fforest_cli::with_test_env(
        &[
            ("FFOREST_STORE", store_str.as_str()),
            ("FFOREST_LEDGER_CLOCK_US", early_s.as_str()),
            ("FFOREST_PRINCIPAL", "human:owner:owner"),
        ],
        || invoke(&["forecast", "ledger", "--world", "shadow:trust-pilot", "--json"], None),
    );
    assert_eq!(led_before.exit, 0, "{}", led_before.stderr);
    let recs = machine_output(&led_before)
        .get("records")
        .unwrap()
        .as_array()
        .unwrap()
        .to_vec();
    assert_eq!(recs.len(), 2);
    assert!(recs.iter().all(|r| r.get("eligibility") == Some(&Value::str("ineligible"))));

    // 6. Store-bound ledger_clock.p8.json + principal.p8.json + procedure.p8.json override env hints:
    //    changing FFOREST_LEDGER_CLOCK_US to late, FFOREST_PRINCIPAL to baseline, and FFOREST_PROCEDURE
    //    to garbage hex has ZERO effect on the committed record!
    let admitted_clock = TimeBounds::new(
        t(11),
        t(12),
        TimeEvidence {
            source: TimeSource::Witness,
            receipt: Some(Digest32([0xab; 32])),
        },
    )
    .unwrap();
    let bound_principal = Principal::Agent {
        program: "bound-agent".into(),
        model: "m".into(),
        version: "2".into(),
        session: SessionId("sess-bound".into()),
    };
    let bound_corr = CorrectionTag::Corrected {
        correction: ClaimId(Digest32([0x77; 32])),
    };
    let bound_proc_val = Value::object([
        ("correction", bound_corr.to_value()),
        ("identity", forecaster.to_value()),
    ]);
    fs::write(
        store_dir.join("ledger_clock.p8.json"),
        encode(&admitted_clock.to_value()).unwrap(),
    )
    .unwrap();
    fs::write(
        store_dir.join("principal.p8.json"),
        encode(&bound_principal.to_value()).unwrap(),
    )
    .unwrap();
    fs::write(
        store_dir.join("procedure.p8.json"),
        encode(&bound_proc_val).unwrap(),
    )
    .unwrap();

    let late_s = t(50).as_micros().to_string();
    let alt_proc = Digest32([0xfe; 32]).to_hex();
    let run_a = run_reg(&[
        ("FFOREST_PRINCIPAL", "baseline:persistence"),
        ("FFOREST_LEDGER_CLOCK_US", late_s.as_str()),
        ("FFOREST_PROCEDURE", alt_proc.as_str()),
        ("FFOREST_INFO_SET", info_hex.as_str()),
    ]);
    assert_eq!(run_a.exit, 0, "store-bound context must override ignored env hints: {}", run_a.stderr);
    let run_b = run_reg(&[
        ("FFOREST_PRINCIPAL", "human:other:role"),
        ("FFOREST_LEDGER_CLOCK_US", early_s.as_str()),
        ("FFOREST_PROCEDURE", "0000000000000000000000000000000000000000000000000000000000000000"),
        ("FFOREST_INFO_SET", info_hex.as_str()),
    ]);
    assert_eq!(run_b.exit, 0, "{}", run_b.stderr);
    assert_eq!(run_a.stdout, run_b.stdout, "ignored env hints must not alter result");

    // Inspect committed candidate record: author, procedure, correction, and admitted clock all match store bindings.
    let cand_id = fforest_core::ids::ForecastId(
        Digest32::from_hex_full(machine_output(&run_a).get("id").and_then(Value::as_str).unwrap())
            .unwrap(),
    );
    let view = reg
        .view(
            cand_id,
            Some(t(30)),
            &fforest_ledger::forecast_registry::eligibility::InfoSetSnapshots::default(),
        )
        .unwrap()
        .unwrap();
    assert_eq!(view.record().author, bound_principal);
    assert_eq!(view.record().segment.procedure, forecaster.id());
    assert_eq!(view.record().segment.correction, bound_corr);
    assert_eq!(view.record_ref().at, admitted_clock);

    // 7. Independently witness head at t(15) < window.lo (t(30)) -> flips to Eligible on rebuild!
    let mut jw = CellJournal::open(
        &store_dir,
        CELL_FCST,
        shadow_world,
        reg.options().clone(),
    )
    .unwrap();
    let head_w = jw.head().unwrap().unwrap();
    let anchor_w = jw.anchor().unwrap();
    let manifest_w = head_manifest(&anchor_w);
    let tok_w = GitReceiveToken::sign_with_seed(
        &seed,
        manifest_w,
        "0123456789abcdef0123456789abcdef01234567",
        "refs/heads/fcst",
        t(15),
    )
    .unwrap();
    let receipt_w = WitnessReceipt {
        head: anchor_w.clone(),
        manifest: manifest_w,
        witness: WitnessKind::GitReceive,
        token: tok_w.encode().unwrap(),
        at: TimeBounds::new(
            t(15),
            t(15),
            TimeEvidence {
                source: TimeSource::Witness,
                receipt: None,
            },
        )
        .unwrap(),
    };
    let mut cas_w = fforest_ledger::cas::CasStore::open(&store_dir).unwrap();
    let (_, wrec) = prepare_witness_record(
        &mut cas_w,
        &receipt_w,
        CELL_FCST,
        head_w.epoch(),
        head_w.seq() + 1,
        head_w.digest(),
    )
    .unwrap();
    jw.append(head_w.expected(), &anchor_w, &[wrec], |_| Ok(()))
        .unwrap();

    let led_after = fforest_cli::with_test_env(
        &[("FFOREST_STORE", store_str.as_str())],
        || invoke(&["forecast", "ledger", "--world", "shadow:trust-pilot", "--json"], None),
    );
    assert_eq!(led_after.exit, 0, "{}", led_after.stderr);
    let recs_after = machine_output(&led_after)
        .get("records")
        .unwrap()
        .as_array()
        .unwrap()
        .to_vec();
    assert_eq!(recs_after.len(), 4);
    assert!(recs_after.iter().all(|r| r.get("eligibility") == Some(&Value::str("eligible"))));
}
