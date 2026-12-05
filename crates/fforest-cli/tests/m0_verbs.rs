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
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);
const SHADOW: &str = "shadow:syn-m0-test";
const REAL: &str = "real:syn-m0-test";

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        loop {
            let path = std::env::temp_dir().join(format!(
                "fforest-cli-m0-{}-{}",
                std::process::id(),
                NEXT_DIR.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                Err(e) => panic!("create temp dir: {e}"),
            }
        }
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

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
    let path = dir.0.join(name);
    fs::write(&path, encode_v2(claim).unwrap()).unwrap();
    path.to_str().unwrap().to_owned()
}

#[test]
fn built_verbs_exposes_all_32_wired_m0_leaves_and_keeps_2_locked() {
    let names: Vec<&str> = built_verbs().iter().map(|v| v.name).collect();
    assert_eq!(names.len(), 32, "expected 32 wired M0 verbs: {names:?}");
    for wired in [
        "claim absence",
        "claim refclass list",
        "claim refclass show",
        "claim show",
        "claim support check",
        "claim support show",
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
}

#[test]
fn claim_show_parity_views_card_alias_world_aoa_and_g_exec_redaction() {
    let dir = TestDir::new();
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
    let dir = TestDir::new();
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
    let dir = TestDir::new();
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
    let site_path = dir.0.join("us-se.json");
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
    let rep_path = dir.0.join("ttpt.json");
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
    let rate_path = dir.0.join("hurdle.json");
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
    let card_path = dir.0.join("pine_card.json");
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
