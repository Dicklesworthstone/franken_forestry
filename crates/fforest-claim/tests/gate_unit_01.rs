//! GATE-UNIT-01 (M0, BD-054, §8.7): Definitional constants round-trip,
//! ≥ 50 planted cross-basis / cross-rule / cross-currency / price-base refusals,
//! log-rule renderers (or OPEN-UNIT-1 default), INV-UNIT-3 split/merge metamorphic
//! exact-rational tests, B3D-WP-01a-32 half-cent KAT + negation + leg floor/ceiling
//! + reorder property, and FA-scale overflow refusal 111.
//!
//! Pure K0 test harness: reads fixtures via `include_str!` / `include_bytes!`,
//! with zero filesystem writes or env reads (`check-caps` compliant).

use std::collections::BTreeMap;

use fforest_claim::claim::map::{MapRequest, map_registered, map_request, map_with_context};
use fforest_claim::claim::provenance::ProvenanceNode;
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::{Additivity, ExtBy, SpatialSupport, Support, TemporalSupport};
use fforest_claim::claim::{Claim, ClaimDraft, EpistemicStatus, TransformCap};
use fforest_claim::measurand::MeasurandFamily;
use fforest_core::authz::Label;
use fforest_core::canonical::{self, Value};
use fforest_core::data_contract::LicenceTier;
use fforest_core::ids::{
    BaselineId, CELL_CLAIM, CardId, CodeId, Digest32, DocRef, LandbaseId,
    MethodEditionId, Principal, ProjectionPolicyId, RegionId, RoundingSiteId, Sha256, SourceId,
    StandId, SubjectRef, TenantId, Url, WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::lift::hash::hash_bytes;
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::money::{
    Compounding, DatedCash, DayCount, FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis,
    MoneyBasisBook, MoneyBasisId, PriceLevel, RateClaim, RateSource, Rounding, RoundingRule,
    TaxBasis,
    discount::discount,
    post::{LegId, post},
    wide::{WideFrac, WideInt, WorkBudget},
};
use fforest_core::refusal::{ExitCode, REF_109, REF_111};
use fforest_core::time::{
    ForestTime, RecordRef, SeasonMask, TemporalStamp, TimeBounds, TimeEvidence, TimeSource,
};
use fforest_core::units::{
    AxisBound, AxisKey, BasisSet, BasisTag, CardBinding, CardForm, CardSupport, ConversionCard,
    Doyle, EvidenceClass, ExactQty, ImportedQty, InternationalQuarterInch, Interval, LogDims,
    LogScaleBoardFeet, LumberBoardFeet, MeasUnit, MeasurandId, MeasuredQty, MemCardBook,
    MerchSpecId, MissingDecl, QtySpec, QtyValue, QuantityKind, Ratio, RendererStatus,
    RuleEditionId, ScribnerDecimalC, UnitRegistry, Unregistered, ValidityBox, apply_card,
    render_log_rule, renderer_status,
};

const UNITS_TOML: &str = include_str!("../../../registries/units.toml");
const REFUSALS_TOML: &str = include_str!("../../../registries/refusals.toml");
const GATES_TOML: &str = include_str!("../../../registries/gates.toml");
const OPEN_UNIT_1_MD: &str = include_str!("../../../docs/delivery/OPEN-UNIT-1.md");
const LABEL_ONLY_TOML: &str =
    include_str!("../../fforest-core/tests/fixtures/boardfeet/label_only.toml");
const PLANTED_JSON: &[u8] = include_bytes!("fixtures/gate_unit_01/planted.json");

const SPLIT_MERGE_SEED_TAG: &str = "GATE-UNIT-01/split-merge-v1";
const POSTING_SEED_TAG: &str = "GATE-UNIT-01/posting-props-v1";

fn d(b: u8) -> Digest32 {
    Digest32([b; 32])
}

fn plain_b3_hex(bytes: &[u8]) -> String {
    Digest32(hash_bytes(bytes).0).to_hex()
}

const LABEL_ONLY_EXTRA: &str = r#"
[[rule_edition]]
id = "fixture-scribner-v1"
family = "scribner-decimal-c"
source = "fixture:boardfeet-label"

[[rule_edition]]
id = "fixture-intl-quarter-v1"
family = "international-quarter-inch"
source = "fixture:boardfeet-label"

[[merch_spec]]
id = "fixture-merch-v2"
rule_edition = "fixture-doyle-v1"
limits = []
deductions = []

[[merch_spec]]
id = "fixture-merch-scribner-v1"
rule_edition = "fixture-scribner-v1"
limits = []
deductions = []

[[merch_spec]]
id = "fixture-merch-intl-v1"
rule_edition = "fixture-intl-quarter-v1"
limits = []
deductions = []
"#;

fn label_only_registry() -> UnitRegistry {
    UnitRegistry::parse(format!("{UNITS_TOML}\n{LABEL_ONLY_TOML}\n{LABEL_ONLY_EXTRA}").as_bytes())
        .expect("parse embedded + label_only unit registry")
}

/// Look up the authoritative exit code for `FFOREST-REF-<code>` from `registries/refusals.toml`.
fn registry_exit_for_code(code: u16) -> u8 {
    let needle = format!("code = \"FFOREST-REF-{code}\"");
    let mut in_row = false;
    for line in REFUSALS_TOML.lines() {
        let t = line.trim();
        if t == needle {
            in_row = true;
            continue;
        }
        if in_row {
            if let Some(rest) = t.strip_prefix("exit = ") {
                return rest.parse().expect("valid refusal exit in refusals.toml");
            }
            if t.starts_with("[[refusal]]") {
                break;
            }
        }
    }
    panic!("FFOREST-REF-{code} not found in registries/refusals.toml");
}

fn rounding_half_even(scale: u8, site: &str) -> Rounding {
    Rounding {
        rule: RoundingRule::HalfEven,
        scale,
        site: RoundingSiteId::new(site).unwrap(),
    }
}

fn run_a_constants_roundtrip() -> usize {
    let reg = UnitRegistry::embedded().expect("embedded registries/units.toml");
    let label_reg = label_only_registry();
    let mut checked = 0usize;

    // 1. Every [[constant]] row in registries/units.toml forward + inverse roundtrip within 1 unit of scale.
    for row in reg.constants() {
        let scale: u8 = 6;
        let fwd_scale: u8 = scale + 2;
        let r_fwd = rounding_half_even(fwd_scale, "gate-unit-01.const.fwd");
        let r_back = rounding_half_even(scale, "gate-unit-01.const.back");
        let bases: BasisSet = if let Some(ed) = &row.rule_edition {
            [BasisTag::Rule(ed.clone())].into()
        } else if row.from == MeasUnit(2) {
            [BasisTag::Green].into()
        } else if row.from == MeasUnit(17) {
            [
                BasisTag::Rule(RuleEditionId("fixture-doyle-v1".into())),
                BasisTag::Merch(MerchSpecId("fixture-merch-v1".into())),
            ]
            .into()
        } else {
            BasisSet::new()
        };
        let active_reg = if row.from == MeasUnit(17) {
            &label_reg
        } else {
            &reg
        };
        for orig_mantissa in [1_000_000i128, 123_456_789i128, -98_765_432i128] {
            let orig = ExactQty::new(orig_mantissa, scale, row.from);
            let fwd = active_reg
                .convert_exact(orig, &bases, &row.id, fwd_scale, Some(&r_fwd))
                .unwrap_or_else(|e| panic!("forward convert {} failed: {e}", row.id));
            let back = active_reg
                .invert_exact(fwd.value, &fwd.bases, &row.id, scale, Some(&r_back))
                .unwrap_or_else(|e| panic!("inverse convert {} failed: {e}", row.id));
            assert_eq!(back.value.unit, orig.unit);
            assert_eq!(back.value.scale, orig.scale);
            let diff = (back.value.mantissa - orig.mantissa).abs();
            assert!(
                diff <= 1,
                "constant {} roundtrip diff {diff} > 1 unit at scale {scale}",
                row.id
            );
            checked += 1;
        }
    }

    // 2. ADR-UNIT-02 exact identities: 1 ft = 0.3048 m, 1 lb = 0.45359237 kg, 1 MBF = 1,000 BF, 44/12 tC -> tCO2e.
    let ft_1 = ExactQty::new(1, 0, MeasUnit(6));
    let m_out = reg
        .convert_exact(ft_1, &BasisSet::new(), "ft-to-m", 4, None)
        .expect("1 ft -> 0.3048 m exact without rounding");
    assert_eq!(m_out.value, ExactQty::new(3048, 4, MeasUnit(5)));
    let ft_back = reg
        .invert_exact(m_out.value, &BasisSet::new(), "ft-to-m", 0, None)
        .expect("0.3048 m -> 1 ft exact");
    assert_eq!(ft_back.value, ft_1);
    checked += 1;

    let lb_1 = ExactQty::new(1, 0, MeasUnit(2));
    let green_basis: BasisSet = [BasisTag::Green].into();
    let kg_out = reg
        .convert_exact(lb_1, &green_basis, "lb-to-kg", 8, None)
        .expect("1 lb -> 0.45359237 kg exact");
    assert_eq!(kg_out.value, ExactQty::new(45_359_237, 8, MeasUnit(1)));
    let lb_back = reg
        .invert_exact(kg_out.value, &green_basis, "lb-to-kg", 0, None)
        .expect("0.45359237 kg -> 1 lb exact");
    assert_eq!(lb_back.value, lb_1);
    checked += 1;

    let doyle_bases: BasisSet = [
        BasisTag::Rule(RuleEditionId("fixture-doyle-v1".into())),
        BasisTag::Merch(MerchSpecId("fixture-merch-v1".into())),
    ]
    .into();
    let mbf_1 = ExactQty::new(1, 0, MeasUnit(17));
    let bf_out = label_reg
        .convert_exact(mbf_1, &doyle_bases, "mbf-to-bf", 0, None)
        .expect("1 MBF -> 1000 BF exact");
    assert_eq!(bf_out.value, ExactQty::new(1000, 0, MeasUnit(16)));
    let mbf_back = label_reg
        .invert_exact(bf_out.value, &doyle_bases, "mbf-to-bf", 0, None)
        .expect("1000 BF -> 1 MBF exact");
    assert_eq!(mbf_back.value, mbf_1);
    checked += 1;

    // 3. ADR-UNIT-03 exact identity: Actual lumber BF = 144 in^3 = 0.002359737216 m^3 = 18435447 / 7812500000 m^3.
    let actual_1bf = LumberBoardFeet::actual(ExactQty::new(1, 0, MeasUnit(14)), &reg)
        .expect("1 actual lumber BF");
    let vol = actual_1bf.solid_volume().expect("actual lumber solid volume");
    // 144 * (254/10000)^3 = 0.002359737216 m^3 exact = 18435447 / 7812500000.
    assert_eq!(vol.value(), ExactQty::new(2_359_737_216, 12, MeasUnit(11)));
    let u14 = reg.row(MeasUnit(14)).expect("unit 14");
    assert_eq!(u14.si, Some(Ratio::new(18_435_447, 7_812_500_000).unwrap()));
    checked += 1;

    // 4. 44/12 (= 11/3) with explicit rule edition ipcc-ar6-molar-44-12: 3 tC -> 11 tCO2e exact.
    let ipcc_bases: BasisSet = [BasisTag::Rule(RuleEditionId("ipcc-ar6-molar-44-12".into()))].into();
    let tc_3 = ExactQty::new(3, 0, MeasUnit(19));
    let tco2e = reg
        .convert_exact(tc_3, &ipcc_bases, "tc-to-tco2e", 0, None)
        .expect("3 tC -> 11 tCO2e exact");
    assert_eq!(tco2e.value, ExactQty::new(11, 0, MeasUnit(20)));
    let tc_back = reg
        .invert_exact(tco2e.value, &ipcc_bases, "tc-to-tco2e", 0, None)
        .expect("11 tCO2e -> 3 tC exact");
    assert_eq!(tc_back.value, tc_3);
    checked += 1;

    checked
}

fn run_a_44_12_requires_edition() {
    let reg = UnitRegistry::embedded().expect("embedded units");
    let tc_3 = ExactQty::new(3, 0, MeasUnit(19));
    let err = reg
        .convert_exact(tc_3, &BasisSet::new(), "tc-to-tco2e", 0, None)
        .expect_err("tc-to-tco2e without rule edition must refuse");
    assert_eq!(err.code().unwrap().0, 107);
    let wrong_ed: BasisSet = [BasisTag::Rule(RuleEditionId("other-edition".into()))].into();
    let err2 = reg
        .convert_exact(tc_3, &wrong_ed, "tc-to-tco2e", 0, None)
        .expect_err("tc-to-tco2e with wrong rule edition must refuse");
    assert_eq!(err2.code().unwrap().0, 107);
}

struct PlantedEnv {
    reg: UnitRegistry,
    label_reg: UnitRegistry,
    fa: FaUnitScales,
    book: MoneyBasisBook,
    usd_v1: FaUnitRef,
    usd_v2: FaUnitRef,
    cad_v1: FaUnitRef,
    eur_v1: FaUnitRef,
    gbp_v1: FaUnitRef,
    jpy_v1: FaUnitRef,
    nom_pre_unlev: MoneyBasisId,
    real25_pre_unlev: MoneyBasisId,
    real26_pre_unlev: MoneyBasisId,
    real25_alt_defl: MoneyBasisId,
    nom_after_a: MoneyBasisId,
    nom_after_b: MoneyBasisId,
    nom_pre_lev: MoneyBasisId,
    t0: ForestTime,
    t1: ForestTime,
}

impl PlantedEnv {
    fn new() -> Self {
        let reg = UnitRegistry::embedded().unwrap();
        let label_reg = label_only_registry();
        let usd_v1 = FaUnitRef {
            code: "USD".into(),
            version: 1,
        };
        let usd_v2 = FaUnitRef {
            code: "USD".into(),
            version: 2,
        };
        let cad_v1 = FaUnitRef {
            code: "CAD".into(),
            version: 1,
        };
        let eur_v1 = FaUnitRef {
            code: "EUR".into(),
            version: 1,
        };
        let gbp_v1 = FaUnitRef {
            code: "GBP".into(),
            version: 1,
        };
        let jpy_v1 = FaUnitRef {
            code: "JPY".into(),
            version: 1,
        };
        let fa = FaUnitScales::from_rows([
            (usd_v1.clone(), 2),
            (usd_v2.clone(), 2),
            (cad_v1.clone(), 2),
            (eur_v1.clone(), 2),
            (gbp_v1.clone(), 2),
            (jpy_v1.clone(), 0),
        ])
        .unwrap();

        let t0 = ForestTime::from_micros(1_735_689_600_000_000); // 2025-01-01T00:00:00Z
        let t1 = ForestTime::from_micros(1_767_225_600_000_000); // 2026-01-01T00:00:00Z
        let mut book = MoneyBasisBook::default();
        let nom_pre_unlev = book
            .intern(MoneyBasis {
                level: PriceLevel::Nominal,
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            })
            .unwrap();
        let real25_pre_unlev = book
            .intern(MoneyBasis {
                level: PriceLevel::Real {
                    base: t0,
                    deflator: SourceId::new("src-cpi-u").unwrap(),
                },
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            })
            .unwrap();
        let real26_pre_unlev = book
            .intern(MoneyBasis {
                level: PriceLevel::Real {
                    base: t1,
                    deflator: SourceId::new("src-cpi-u").unwrap(),
                },
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            })
            .unwrap();
        let real25_alt_defl = book
            .intern(MoneyBasis {
                level: PriceLevel::Real {
                    base: t0,
                    deflator: SourceId::new("src-ppi-lumber").unwrap(),
                },
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            })
            .unwrap();
        let nom_after_a = book
            .intern(MoneyBasis {
                level: PriceLevel::Nominal,
                tax: TaxBasis::AfterTax {
                    entity: "entity-a".into(),
                    regime: RuleEditionId("us-fed-2025".into()),
                },
                financing: Financing::Unlevered,
            })
            .unwrap();
        let nom_after_b = book
            .intern(MoneyBasis {
                level: PriceLevel::Nominal,
                tax: TaxBasis::AfterTax {
                    entity: "entity-b".into(),
                    regime: RuleEditionId("us-fed-2025".into()),
                },
                financing: Financing::Unlevered,
            })
            .unwrap();
        let nom_pre_lev = book
            .intern(MoneyBasis {
                level: PriceLevel::Nominal,
                tax: TaxBasis::PreTax,
                financing: Financing::Levered,
            })
            .unwrap();

        Self {
            reg,
            label_reg,
            fa,
            book,
            usd_v1,
            usd_v2,
            cad_v1,
            eur_v1,
            gbp_v1,
            jpy_v1,
            nom_pre_unlev,
            real25_pre_unlev,
            real26_pre_unlev,
            real25_alt_defl,
            nom_after_a,
            nom_after_b,
            nom_pre_lev,
            t0,
            t1,
        }
    }

    fn money(&self, mantissa: i128, unit: &FaUnitRef, basis: MoneyBasisId) -> Money {
        Money::from_minor_units(mantissa, unit.clone(), basis, &self.book, &self.fa).unwrap()
    }

    fn rate(&self, basis: MoneyBasisId) -> RateClaim {
        RateClaim {
            value: Ratio::new(5, 100).unwrap(),
            basis,
            valuation_at: self.t0,
            compounding: Compounding::Annual,
            day_count: DayCount::Act365Fixed,
            source: RateSource::OwnerHurdle,
        }
    }

    fn simple_mass_claim(&self, mantissa: i128, basis: BasisTag) -> (Claim, MeasurandId) {
        let bases: BasisSet = [basis].into();
        let measurand = MeasurandId {
            kind: QuantityKind::Mass,
            bases: bases.clone(),
            method: MethodEditionId("scale-ticket-v1".into()),
        };
        let tb = TimeBounds::new(
            self.t0,
            self.t0,
            TimeEvidence {
                source: TimeSource::Publisher,
                receipt: None,
            },
        )
        .unwrap();
        let validity = ValidityBox::new(vec![(
            AxisKey::Measurand(measurand.clone()),
            AxisBound::Range {
                lo: ExactQty::new(100, 0, MeasUnit(3)),
                hi: ExactQty::new(1_000, 0, MeasUnit(3)),
            },
        )])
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
            measurand: measurand.clone(),
            family: MeasurandFamily::World,
            qty: QtySpec {
                unit: MeasUnit(3),
                bases,
                scale: Some(0),
            },
            support: Support {
                space: SpatialSupport::Stand(StandId::new("ST-1").unwrap()),
                time: TemporalSupport::Instant(self.t0),
                landbase: Some(LandbaseId(d(0x20))),
                cluster: None,
            },
            additivity: Additivity::Extensive { by: ExtBy::Area },
            repr: Representation::Projected {
                value: ExactQty::new(mantissa, 0, MeasUnit(3)),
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
                id: BaselineId::new("gate-unit-01").unwrap(),
            },
            forecast: None,
            time: TemporalStamp {
                valid: Interval::new(self.t0, self.t1).unwrap(),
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
        let claim = Claim::new(draft, &[], TransformCap::assertion(d(0x41))).unwrap();
        (claim, measurand)
    }

    fn green_to_od_card(&self, from: &MeasurandId, lo: i128, hi: i128) -> ConversionCard {
        let to = MeasurandId {
            kind: QuantityKind::Mass,
            bases: [BasisTag::OvenDry].into(),
            method: MethodEditionId("scale-ticket-v1".into()),
        };
        let validity = ValidityBox::new(vec![(
            AxisKey::Measurand(from.clone()),
            AxisBound::Range {
                lo: ExactQty::new(lo, 0, MeasUnit(3)),
                hi: ExactQty::new(hi, 0, MeasUnit(3)),
            },
        )])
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
            sha256: Sha256([0x55; 32]),
            locator: Url::parse("urn:fixture:gate-unit-01-card").unwrap(),
            licence: LicenceTier::T1PublicDomain,
        };
        let rows = vec![
            (ExactQty::new(lo, 0, MeasUnit(3)), ExactQty::new(lo / 2, 0, MeasUnit(3))),
            (ExactQty::new(hi, 0, MeasUnit(3)), ExactQty::new(hi / 2, 0, MeasUnit(3))),
        ];
        ConversionCard::new(
            CardId("card-green-to-od".into()),
            from.clone(),
            to,
            support,
            CardForm::Table(rows),
            None,
            EvidenceClass::Derived,
            validity,
            source,
        )
        .unwrap()
    }

    fn doyle_claim_and_card(&self) -> (Claim, ConversionCard) {
        let bases: BasisSet = [
            BasisTag::Rule(RuleEditionId("fixture-doyle-v1".into())),
            BasisTag::Merch(MerchSpecId("fixture-merch-v1".into())),
        ]
        .into();
        let from = MeasurandId {
            kind: QuantityKind::LogScaleBoardFeet,
            bases: bases.clone(),
            method: MethodEditionId("scale-doyle-v1".into()),
        };
        let to = MeasurandId {
            kind: QuantityKind::Volume,
            bases: [BasisTag::Solid].into(),
            method: MethodEditionId("solid-vol-v1".into()),
        };
        let tb = TimeBounds::new(
            self.t0,
            self.t0,
            TimeEvidence {
                source: TimeSource::Publisher,
                receipt: None,
            },
        )
        .unwrap();
        let validity = ValidityBox::new(vec![(
            AxisKey::Measurand(from.clone()),
            AxisBound::Range {
                lo: ExactQty::new(100, 0, MeasUnit(16)),
                hi: ExactQty::new(1_000, 0, MeasUnit(16)),
            },
        )])
        .unwrap();
        let prov = ProvenanceNode::from_edges(vec![], d(0x42), vec![], vec![])
            .unwrap()
            .into_parts()
            .0;
        let draft = ClaimDraft {
            world: WorldKind::Real {
                tenant: TenantId::new("tenant-a").unwrap(),
            },
            subject: SubjectRef(d(0x12)),
            measurand: from.clone(),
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
                time: TemporalSupport::Instant(self.t0),
                landbase: Some(LandbaseId(d(0x20))),
                cluster: None,
            },
            additivity: Additivity::Extensive { by: ExtBy::Area },
            repr: Representation::Projected {
                value: ExactQty::new(500, 0, MeasUnit(16)),
                policy: ProjectionPolicyId(d(0x32)),
            },
            epistemic: EpistemicStatus::KnownKnown,
            absence: None,
            uu: None,
            validity: validity.clone(),
            provenance: prov,
            provenance_spill: None,
            confidentiality: Label::public(),
            origin: Principal::Baseline {
                id: BaselineId::new("gate-unit-01").unwrap(),
            },
            forecast: None,
            time: TemporalStamp {
                valid: Interval::new(self.t0, self.t1).unwrap(),
                collected: None,
                available: tb,
                recorded: RecordRef {
                    cell: CELL_CLAIM,
                    seq: 2,
                    at: tb,
                },
                vintage: None,
            },
            determinism: DeterminismClass::Exact,
            supersedes: None,
        };
        let claim = Claim::new(draft, &[], TransformCap::assertion(d(0x42))).unwrap();
        let card = ConversionCard::new(
            CardId("card-doyle-recovery".into()),
            from,
            to,
            CardSupport {
                species_group: CodeId::new("syp").unwrap(),
                product: None,
                region: RegionId::new("US-SE").unwrap(),
                diameter_class: None,
                season: SeasonMask::ALL_YEAR,
                mill: None,
            },
            CardForm::Table(vec![
                (ExactQty::new(0, 0, MeasUnit(16)), ExactQty::new(0, 0, MeasUnit(11))),
                (ExactQty::new(10_000, 0, MeasUnit(16)), ExactQty::new(50, 0, MeasUnit(11))),
            ]),
            None,
            EvidenceClass::Derived,
            validity,
            DocRef::ReferenceOnly {
                sha256: Sha256([0x66; 32]),
                locator: Url::parse("urn:fixture:gate-unit-01-doyle").unwrap(),
                licence: LicenceTier::T1PublicDomain,
            },
        )
        .unwrap();
        (claim, card)
    }

    fn execute_planted(&self, id: &str) -> (u16, u8, String) {
        let from_uerr = |e: fforest_core::units::UnitsError| {
            let code = e.code().expect("units error has refusal code").0;
            (code, registry_exit_for_code(code), e.to_string())
        };
        let from_merr = |e: fforest_core::money::MoneyError| {
            (e.code().0, e.refusal.exit().0, e.to_string())
        };
        let from_bferr = |e: fforest_core::units::BoardFeetError| {
            let code = e.code().expect("boardfeet error has refusal code").0;
            (code, registry_exit_for_code(code), e.to_string())
        };
        let from_ref = |r: fforest_core::refusal::Refusal| {
            (r.code().0, r.exit().0, r.what().to_owned())
        };
        let round2 = rounding_half_even(2, "gate-unit-01.disc");

        match id {
            // --- cross_basis (105 & 115) ---
            "green_ton_plus_ovendry_ton" => {
                let a = self
                    .reg
                    .bind_exact(ExactQty::new(100, 0, MeasUnit(3)), [BasisTag::Green].into())
                    .unwrap();
                let b = self
                    .reg
                    .bind_exact(ExactQty::new(100, 0, MeasUnit(3)), [BasisTag::OvenDry].into())
                    .unwrap();
                from_uerr(a.checked_add(&b).unwrap_err())
            }
            "green_kg_sub_ovendry_kg" => {
                let a = self
                    .reg
                    .bind_exact(ExactQty::new(500, 0, MeasUnit(1)), [BasisTag::Green].into())
                    .unwrap();
                let b = self
                    .reg
                    .bind_exact(ExactQty::new(200, 0, MeasUnit(1)), [BasisTag::OvenDry].into())
                    .unwrap();
                from_uerr(a.checked_sub(&b).unwrap_err())
            }
            "wet_vs_dry_moisture_add" => {
                let a = QtyValue {
                    v: 0.45,
                    unit: MeasUnit(21),
                    bases: [BasisTag::WetBasis].into(),
                };
                let b = QtyValue {
                    v: 0.80,
                    unit: MeasUnit(21),
                    bases: [BasisTag::DryBasis].into(),
                };
                from_uerr(a.checked_add(&b, &self.reg).unwrap_err())
            }
            "wet_vs_dry_moisture_sub" => {
                let a = QtyValue {
                    v: 0.45,
                    unit: MeasUnit(21),
                    bases: [BasisTag::WetBasis].into(),
                };
                let b = QtyValue {
                    v: 0.25,
                    unit: MeasUnit(21),
                    bases: [BasisTag::DryBasis].into(),
                };
                from_uerr(a.checked_sub(&b, &self.reg).unwrap_err())
            }
            "solid_vs_stacked_volume_add" => {
                let a = QtyValue {
                    v: 10.0,
                    unit: MeasUnit(11),
                    bases: [BasisTag::Solid].into(),
                };
                let b = QtyValue {
                    v: 10.0,
                    unit: MeasUnit(11),
                    bases: [BasisTag::Stacked].into(),
                };
                from_uerr(a.checked_add(&b, &self.reg).unwrap_err())
            }
            "ib_vs_ob_bark_volume_add" => {
                let a = QtyValue {
                    v: 10.0,
                    unit: MeasUnit(11),
                    bases: [BasisTag::Solid, BasisTag::InsideBark].into(),
                };
                let b = QtyValue {
                    v: 10.0,
                    unit: MeasUnit(11),
                    bases: [BasisTag::Solid, BasisTag::OutsideBark].into(),
                };
                from_uerr(a.checked_add(&b, &self.reg).unwrap_err())
            }
            "apply_card_green_to_ovendry_wrong_basis" => {
                let (_, from) = self.simple_mass_claim(500, BasisTag::Green);
                let card = self.green_to_od_card(&from, 100, 1_000);
                let mut book = MemCardBook::new();
                book.insert(card.clone());
                let mut work = WorkBudget::new(10_000).unwrap();
                let binding = CardBinding::new(&card, MeasUnit(3), MeasUnit(3), &self.reg).unwrap();
                let wrong_qty = MeasuredQty::from_exact(
                    ExactQty::new(500, 0, MeasUnit(3)),
                    MeasurandId {
                        kind: QuantityKind::Mass,
                        bases: [BasisTag::OvenDry].into(),
                        method: MethodEditionId("scale-ticket-v1".into()),
                    },
                    &self.reg,
                    &mut work,
                )
                .unwrap();
                let err = apply_card(&card, &wrong_qty, &binding, &book, &mut work).unwrap_err();
                from_ref(err.refusal().expect("refusal").clone())
            }
            "import_compare_cross_basis" => {
                let a = ImportedQty::registered(QtyValue {
                    v: 10.0,
                    unit: MeasUnit(3),
                    bases: [BasisTag::Green].into(),
                });
                let b = ImportedQty::registered(QtyValue {
                    v: 10.0,
                    unit: MeasUnit(3),
                    bases: [BasisTag::OvenDry].into(),
                });
                from_ref(a.compare(&b, &self.reg).unwrap_err())
            }
            "money_nominal_plus_real" => {
                let a = self.money(1000, &self.usd_v1, self.nom_pre_unlev);
                let b = self.money(1000, &self.usd_v1, self.real25_pre_unlev);
                from_merr(a.checked_add(&b, &self.book, &self.fa).unwrap_err())
            }
            "money_real_base1_plus_real_base2" => {
                let a = self.money(1000, &self.usd_v1, self.real25_pre_unlev);
                let b = self.money(1000, &self.usd_v1, self.real26_pre_unlev);
                from_merr(a.checked_add(&b, &self.book, &self.fa).unwrap_err())
            }
            "money_real_diff_deflator" => {
                let a = self.money(1000, &self.usd_v1, self.real25_pre_unlev);
                let b = self.money(1000, &self.usd_v1, self.real25_alt_defl);
                from_merr(a.checked_add(&b, &self.book, &self.fa).unwrap_err())
            }
            "money_pretax_plus_aftertax" => {
                let a = self.money(1000, &self.usd_v1, self.nom_pre_unlev);
                let b = self.money(1000, &self.usd_v1, self.nom_after_a);
                from_merr(a.checked_add(&b, &self.book, &self.fa).unwrap_err())
            }
            "money_aftertax_diff_entity" => {
                let a = self.money(1000, &self.usd_v1, self.nom_after_a);
                let b = self.money(1000, &self.usd_v1, self.nom_after_b);
                from_merr(a.checked_add(&b, &self.book, &self.fa).unwrap_err())
            }
            "money_unlevered_plus_levered" => {
                let a = self.money(1000, &self.usd_v1, self.nom_pre_unlev);
                let b = self.money(1000, &self.usd_v1, self.nom_pre_lev);
                from_merr(a.checked_add(&b, &self.book, &self.fa).unwrap_err())
            }
            "money_diff_fa_unit_version" => {
                let a = self.money(1000, &self.usd_v1, self.nom_pre_unlev);
                let b = self.money(1000, &self.usd_v2, self.nom_pre_unlev);
                from_merr(a.checked_add(&b, &self.book, &self.fa).unwrap_err())
            }
            "money_unregistered_basis_id" => {
                from_merr(
                    Money::from_minor_units(
                        100,
                        self.usd_v1.clone(),
                        MoneyBasisId(d(0xee)),
                        &self.book,
                        &self.fa,
                    )
                    .unwrap_err(),
                )
            }

            // --- cross_rule (106, 109, 210) ---
            "doyle_plus_scribner" => {
                let a = QtyValue {
                    v: 100.0,
                    unit: MeasUnit(16),
                    bases: [
                        BasisTag::Rule(RuleEditionId("fixture-doyle-v1".into())),
                        BasisTag::Merch(MerchSpecId("fixture-merch-v1".into())),
                    ]
                    .into(),
                };
                let b = QtyValue {
                    v: 100.0,
                    unit: MeasUnit(16),
                    bases: [
                        BasisTag::Rule(RuleEditionId("fixture-scribner-v1".into())),
                        BasisTag::Merch(MerchSpecId("fixture-merch-scribner-v1".into())),
                    ]
                    .into(),
                };
                from_uerr(a.checked_add(&b, &self.label_reg).unwrap_err())
            }
            "doyle_plus_intl_quarter" => {
                let a = QtyValue {
                    v: 100.0,
                    unit: MeasUnit(16),
                    bases: [
                        BasisTag::Rule(RuleEditionId("fixture-doyle-v1".into())),
                        BasisTag::Merch(MerchSpecId("fixture-merch-v1".into())),
                    ]
                    .into(),
                };
                let b = QtyValue {
                    v: 100.0,
                    unit: MeasUnit(16),
                    bases: [
                        BasisTag::Rule(RuleEditionId("fixture-intl-quarter-v1".into())),
                        BasisTag::Merch(MerchSpecId("fixture-merch-intl-v1".into())),
                    ]
                    .into(),
                };
                from_uerr(a.checked_add(&b, &self.label_reg).unwrap_err())
            }
            "scribner_plus_intl_quarter" => {
                let a = QtyValue {
                    v: 100.0,
                    unit: MeasUnit(16),
                    bases: [
                        BasisTag::Rule(RuleEditionId("fixture-scribner-v1".into())),
                        BasisTag::Merch(MerchSpecId("fixture-merch-scribner-v1".into())),
                    ]
                    .into(),
                };
                let b = QtyValue {
                    v: 100.0,
                    unit: MeasUnit(16),
                    bases: [
                        BasisTag::Rule(RuleEditionId("fixture-intl-quarter-v1".into())),
                        BasisTag::Merch(MerchSpecId("fixture-merch-intl-v1".into())),
                    ]
                    .into(),
                };
                from_uerr(a.checked_add(&b, &self.label_reg).unwrap_err())
            }
            "same_rule_diff_merch_spec" => {
                let a = LogScaleBoardFeet::<Doyle>::new(
                    ExactQty::new(100, 0, MeasUnit(16)),
                    RuleEditionId("fixture-doyle-v1".into()),
                    MerchSpecId("fixture-merch-v1".into()),
                    &self.label_reg,
                )
                .unwrap();
                let b = LogScaleBoardFeet::<Doyle>::new(
                    ExactQty::new(100, 0, MeasUnit(16)),
                    RuleEditionId("fixture-doyle-v1".into()),
                    MerchSpecId("fixture-merch-v2".into()),
                    &self.label_reg,
                )
                .unwrap();
                from_bferr(a.checked_add(&b).unwrap_err())
            }
            "log_scale_to_physical_volume" => {
                // Using log-scale BF unit (16) as actual lumber volume refuses 106 (G-UNIT-2).
                from_bferr(
                    LumberBoardFeet::actual(ExactQty::new(100, 0, MeasUnit(16)), &self.reg)
                        .unwrap_err(),
                )
            }
            "nominal_lumber_to_solid_volume" => {
                let nom = LumberBoardFeet::nominal(
                    ExactQty::new(100, 0, MeasUnit(15)),
                    ExactQty::new(2, 0, MeasUnit(7)),
                    ExactQty::new(4, 0, MeasUnit(7)),
                    RuleEditionId("fixture-doyle-v1".into()),
                    &self.label_reg,
                )
                .unwrap();
                from_bferr(nom.solid_volume().unwrap_err())
            }
            "logrule_render_wrong_family" => {
                let dims = LogDims {
                    small_end_diameter_in: ExactQty::new(16, 0, MeasUnit(7)),
                    length_ft: ExactQty::new(16, 0, MeasUnit(6)),
                };
                let err = render_log_rule::<ScribnerDecimalC>(
                    &RuleEditionId("fixture-doyle-v1".into()),
                    &MerchSpecId("fixture-merch-v1".into()),
                    &dims,
                    &self.label_reg,
                )
                .unwrap_err();
                from_ref(err)
            }
            "apply_card_wrong_method_edition" => {
                let (_, from) = self.simple_mass_claim(500, BasisTag::Green);
                let card = self.green_to_od_card(&from, 100, 1_000);
                let mut book = MemCardBook::new();
                book.insert(card.clone());
                let mut work = WorkBudget::new(10_000).unwrap();
                let binding = CardBinding::new(&card, MeasUnit(3), MeasUnit(3), &self.reg).unwrap();
                let wrong_method = MeasuredQty::from_exact(
                    ExactQty::new(500, 0, MeasUnit(3)),
                    MeasurandId {
                        kind: QuantityKind::Mass,
                        bases: [BasisTag::Green].into(),
                        method: MethodEditionId("different-scale-method-v2".into()),
                    },
                    &self.reg,
                    &mut work,
                )
                .unwrap();
                let err = apply_card(&card, &wrong_method, &binding, &book, &mut work).unwrap_err();
                from_ref(err.refusal().expect("refusal").clone())
            }
            "convert_exact_unknown_constant" => {
                let err = self
                    .reg
                    .convert_exact(
                        ExactQty::new(10, 0, MeasUnit(3)),
                        &[BasisTag::Green].into(),
                        "typed-in-custom-factor",
                        2,
                        None,
                    )
                    .unwrap_err();
                from_uerr(err)
            }
            "map_unregistered_card_id" => {
                let (claim, _) = self.simple_mass_claim(500, BasisTag::Green);
                let empty_book = MemCardBook::new();
                from_ref(
                    map_registered(&claim, &CardId("nonexistent-card".into()), &empty_book)
                        .unwrap_err(),
                )
            }
            "apply_card_unregistered_card" => {
                let (_, from) = self.simple_mass_claim(500, BasisTag::Green);
                let card = self.green_to_od_card(&from, 100, 1_000);
                let empty_book = MemCardBook::new();
                let mut work = WorkBudget::new(10_000).unwrap();
                let binding = CardBinding::new(&card, MeasUnit(3), MeasUnit(3), &self.reg).unwrap();
                let qty = MeasuredQty::from_exact(
                    ExactQty::new(500, 0, MeasUnit(3)),
                    from,
                    &self.reg,
                    &mut work,
                )
                .unwrap();
                let err = apply_card(&card, &qty, &binding, &empty_book, &mut work).unwrap_err();
                from_ref(err.refusal().expect("refusal").clone())
            }
            "map_unpinned_doyle_recovery_card" => {
                let (claim, card) = self.doyle_claim_and_card();
                let mut book = MemCardBook::new();
                book.insert(card.clone());
                from_ref(
                    map_with_context(
                        &claim,
                        &card,
                        &book,
                        &self.label_reg,
                        None,
                        None,
                        None,
                        None,
                        None,
                    )
                    .unwrap_err(),
                )
            }
            "map_outside_validity_box_low" => {
                let (claim, from) = self.simple_mass_claim(50, BasisTag::Green);
                let card = self.green_to_od_card(&from, 100, 1_000);
                let mut book = MemCardBook::new();
                book.insert(card.clone());
                from_ref(
                    map_with_context(&claim, &card, &book, &self.reg, None, None, None, None, None)
                        .unwrap_err(),
                )
            }
            "map_outside_validity_box_high" => {
                let (claim, from) = self.simple_mass_claim(2_000, BasisTag::Green);
                let card = self.green_to_od_card(&from, 100, 1_000);
                let mut book = MemCardBook::new();
                book.insert(card.clone());
                from_ref(
                    map_with_context(&claim, &card, &book, &self.reg, None, None, None, None, None)
                        .unwrap_err(),
                )
            }

            // --- cross_currency (116 & 107) ---
            "money_usd_plus_cad" => {
                let a = self.money(1000, &self.usd_v1, self.nom_pre_unlev);
                let b = self.money(1000, &self.cad_v1, self.nom_pre_unlev);
                from_merr(a.checked_add(&b, &self.book, &self.fa).unwrap_err())
            }
            "money_usd_sub_eur" => {
                let a = self.money(1000, &self.usd_v1, self.nom_pre_unlev);
                let b = self.money(1000, &self.eur_v1, self.nom_pre_unlev);
                from_merr(a.checked_sub(&b, &self.book, &self.fa).unwrap_err())
            }
            "money_cad_cmp_usd" => {
                let a = self.money(1000, &self.cad_v1, self.nom_pre_unlev);
                let b = self.money(1000, &self.usd_v1, self.nom_pre_unlev);
                from_merr(a.cmp_value(&b, &self.book, &self.fa).unwrap_err())
            }
            "money_eur_plus_gbp" => {
                let a = self.money(1000, &self.eur_v1, self.nom_pre_unlev);
                let b = self.money(1000, &self.gbp_v1, self.nom_pre_unlev);
                from_merr(a.checked_add(&b, &self.book, &self.fa).unwrap_err())
            }
            "money_usd_plus_jpy" => {
                let a = self.money(1000, &self.usd_v1, self.nom_pre_unlev);
                let b = self.money(1000, &self.jpy_v1, self.nom_pre_unlev);
                from_merr(a.checked_add(&b, &self.book, &self.fa).unwrap_err())
            }
            "discount_mixed_currency_flows" => {
                let flows = vec![
                    DatedCash {
                        amount: self.money(10_000, &self.usd_v1, self.nom_pre_unlev),
                        settlement_at: self.t1,
                    },
                    DatedCash {
                        amount: self.money(10_000, &self.cad_v1, self.nom_pre_unlev),
                        settlement_at: self.t1,
                    },
                ];
                let rate = self.rate(self.nom_pre_unlev);
                let err = discount(&flows, &rate, &self.book, &self.fa, Some(&round2), 10_000)
                    .unwrap_err();
                from_merr(err.error)
            }
            "unregistered_import_add" => {
                let u = ImportedQty::unregistered(Unregistered::new("42", [MissingDecl::Unit]));
                let r = ImportedQty::registered(QtyValue {
                    v: 10.0,
                    unit: MeasUnit(3),
                    bases: [BasisTag::Green].into(),
                });
                from_ref(u.checked_add(&r, &self.reg).unwrap_err())
            }
            "unregistered_import_sub" => {
                let u = ImportedQty::unregistered(Unregistered::new("42", [MissingDecl::Basis]));
                let r = ImportedQty::registered(QtyValue {
                    v: 10.0,
                    unit: MeasUnit(3),
                    bases: [BasisTag::Green].into(),
                });
                from_ref(u.checked_sub(&r, &self.reg).unwrap_err())
            }
            "undeclared_foot_open_unit_2_add" => {
                let u = ImportedQty::unregistered(Unregistered::undeclared_foot("120 ft"));
                let r = ImportedQty::registered(QtyValue {
                    v: 10.0,
                    unit: MeasUnit(6),
                    bases: BasisSet::new(),
                });
                from_ref(u.checked_add(&r, &self.reg).unwrap_err())
            }
            "undeclared_fa_currency_unit" => {
                let unknown = FaUnitRef {
                    code: "ZZZ".into(),
                    version: 1,
                };
                from_merr(
                    Money::from_minor_units(100, unknown, self.nom_pre_unlev, &self.book, &self.fa)
                        .unwrap_err(),
                )
            }

            // --- price_base (117, 115, 107, 121) ---
            "discount_nominal_rate_real_flow" => {
                let flows = vec![DatedCash {
                    amount: self.money(10_000, &self.usd_v1, self.real25_pre_unlev),
                    settlement_at: self.t1,
                }];
                let rate = self.rate(self.nom_pre_unlev);
                let err = discount(&flows, &rate, &self.book, &self.fa, Some(&round2), 10_000)
                    .unwrap_err();
                from_merr(err.error)
            }
            "discount_real_rate_nominal_flow" => {
                let flows = vec![DatedCash {
                    amount: self.money(10_000, &self.usd_v1, self.nom_pre_unlev),
                    settlement_at: self.t1,
                }];
                let rate = self.rate(self.real25_pre_unlev);
                let err = discount(&flows, &rate, &self.book, &self.fa, Some(&round2), 10_000)
                    .unwrap_err();
                from_merr(err.error)
            }
            "discount_pretax_rate_aftertax_flow" => {
                let flows = vec![DatedCash {
                    amount: self.money(10_000, &self.usd_v1, self.nom_after_a),
                    settlement_at: self.t1,
                }];
                let rate = self.rate(self.nom_pre_unlev);
                let err = discount(&flows, &rate, &self.book, &self.fa, Some(&round2), 10_000)
                    .unwrap_err();
                from_merr(err.error)
            }
            "discount_aftertax_rate_pretax_flow" => {
                let flows = vec![DatedCash {
                    amount: self.money(10_000, &self.usd_v1, self.nom_pre_unlev),
                    settlement_at: self.t1,
                }];
                let rate = self.rate(self.nom_after_a);
                let err = discount(&flows, &rate, &self.book, &self.fa, Some(&round2), 10_000)
                    .unwrap_err();
                from_merr(err.error)
            }
            "discount_unlevered_rate_levered_flow" => {
                let flows = vec![DatedCash {
                    amount: self.money(10_000, &self.usd_v1, self.nom_pre_lev),
                    settlement_at: self.t1,
                }];
                let rate = self.rate(self.nom_pre_unlev);
                let err = discount(&flows, &rate, &self.book, &self.fa, Some(&round2), 10_000)
                    .unwrap_err();
                from_merr(err.error)
            }
            "discount_real_base1_rate_real_base2_flow" => {
                let flows = vec![DatedCash {
                    amount: self.money(10_000, &self.usd_v1, self.real26_pre_unlev),
                    settlement_at: self.t1,
                }];
                let rate = self.rate(self.real25_pre_unlev);
                let err = discount(&flows, &rate, &self.book, &self.fa, Some(&round2), 10_000)
                    .unwrap_err();
                from_merr(err.error)
            }
            "money_sub_nominal_real" => {
                let a = self.money(1000, &self.usd_v1, self.nom_pre_unlev);
                let b = self.money(1000, &self.usd_v1, self.real25_pre_unlev);
                from_merr(a.checked_sub(&b, &self.book, &self.fa).unwrap_err())
            }
            "money_cmp_nominal_real" => {
                let a = self.money(1000, &self.usd_v1, self.nom_pre_unlev);
                let b = self.money(1000, &self.usd_v1, self.real25_pre_unlev);
                from_merr(a.cmp_value(&b, &self.book, &self.fa).unwrap_err())
            }
            "money_cmp_real_diff_base" => {
                let a = self.money(1000, &self.usd_v1, self.real25_pre_unlev);
                let b = self.money(1000, &self.usd_v1, self.real26_pre_unlev);
                from_merr(a.cmp_value(&b, &self.book, &self.fa).unwrap_err())
            }
            "convert_exact_tc_without_edition" => {
                let err = self
                    .reg
                    .convert_exact(
                        ExactQty::new(3, 0, MeasUnit(19)),
                        &BasisSet::new(),
                        "tc-to-tco2e",
                        0,
                        None,
                    )
                    .unwrap_err();
                from_uerr(err)
            }
            "convert_exact_inexact_without_rounding" => {
                let err = self
                    .reg
                    .convert_exact(
                        ExactQty::new(1, 0, MeasUnit(7)),
                        &BasisSet::new(),
                        "in-to-ft",
                        4,
                        None,
                    )
                    .unwrap_err();
                from_uerr(err)
            }
            "money_from_fraction_without_rounding" => {
                let mut work = WorkBudget::new(10_000).unwrap();
                let third = WideFrac::new(
                    WideInt::from_i128(1),
                    WideInt::from_u128(3),
                    &mut work,
                )
                .unwrap();
                let err = Money::from_fraction(
                    &third,
                    self.usd_v1.clone(),
                    self.nom_pre_unlev,
                    None,
                    &self.book,
                    &self.fa,
                    &mut work,
                )
                .unwrap_err();
                from_merr(err)
            }
            other => panic!("unknown planted case `{other}`"),
        }
    }
}

struct PlantedSummary {
    total: usize,
    passed: usize,
    by_category: BTreeMap<String, usize>,
    by_code: BTreeMap<u16, usize>,
    controls: Vec<Value>,
}

fn run_b_planted_refusals() -> PlantedSummary {
    let val = canonical::decode(PLANTED_JSON).expect("planted.json is canonical P-8");
    let Value::Array(rows) = val else {
        panic!("planted.json root must be array");
    };
    assert!(rows.len() >= 50, "need >= 50 planted cases, got {}", rows.len());

    let env = PlantedEnv::new();
    let mut by_category: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_code: BTreeMap<u16, usize> = BTreeMap::new();
    let mut controls = Vec::with_capacity(rows.len());
    let mut passed = 0usize;

    for row in &rows {
        let Some(Value::Str(id)) = row.get("id") else {
            panic!("missing id");
        };
        let Some(Value::Str(category)) = row.get("category") else {
            panic!("missing category");
        };
        let Some(Value::Int(exp_code_i)) = row.get("expected_code") else {
            panic!("missing expected_code");
        };
        let Some(Value::Int(exp_exit_i)) = row.get("expected_exit") else {
            panic!("missing expected_exit");
        };
        let exp_code = u16::try_from(*exp_code_i).unwrap();
        let exp_exit = u8::try_from(*exp_exit_i).unwrap();
        assert_eq!(
            exp_exit,
            registry_exit_for_code(exp_code),
            "planted.json exit mismatch with registries/refusals.toml for {id}"
        );

        let (obs_code, obs_exit, msg) = env.execute_planted(id);
        assert_eq!(
            (obs_code, obs_exit),
            (exp_code, exp_exit),
            "planted case `{id}` ({category}) expected ({exp_code}, exit {exp_exit}), observed ({obs_code}, exit {obs_exit}): {msg}"
        );
        passed += 1;
        *by_category.entry(category.clone()).or_insert(0) += 1;
        *by_code.entry(obs_code).or_insert(0) += 1;
        controls.push(Value::Array(vec![
            Value::Str(format!("planted.json#{id}")),
            Value::Int(i128::from(exp_code)),
            Value::Int(i128::from(obs_code)),
            Value::Int(i128::from(obs_exit)),
            Value::Str(plain_b3_hex(msg.as_bytes())),
        ]));
    }

    assert_eq!(passed, rows.len());
    PlantedSummary {
        total: rows.len(),
        passed,
        by_category,
        by_code,
        controls,
    }
}

fn run_c_renderers() -> String {
    assert!(
        OPEN_UNIT_1_MD.contains("default governs (not decided)"),
        "expected OPEN-UNIT-1 Branch B default in docs/delivery/OPEN-UNIT-1.md"
    );
    let label_reg = label_only_registry();
    let dims = LogDims {
        small_end_diameter_in: ExactQty::new(16, 0, MeasUnit(7)),
        length_ft: ExactQty::new(16, 0, MeasUnit(6)),
    };

    let ed_doyle = RuleEditionId("fixture-doyle-v1".into());
    let ed_scrib = RuleEditionId("fixture-scribner-v1".into());
    let ed_intl = RuleEditionId("fixture-intl-quarter-v1".into());
    assert_eq!(renderer_status(&ed_doyle, &label_reg), RendererStatus::Unpinned);
    assert_eq!(renderer_status(&ed_scrib, &label_reg), RendererStatus::Unpinned);
    assert_eq!(renderer_status(&ed_intl, &label_reg), RendererStatus::Unpinned);

    let e1 = render_log_rule::<Doyle>(
        &ed_doyle,
        &MerchSpecId("fixture-merch-v1".into()),
        &dims,
        &label_reg,
    )
    .expect_err("unpinned Doyle must refuse 109");
    assert_eq!((e1.code(), e1.exit()), (REF_109, ExitCode(3)));

    let e2 = render_log_rule::<ScribnerDecimalC>(
        &ed_scrib,
        &MerchSpecId("fixture-merch-scribner-v1".into()),
        &dims,
        &label_reg,
    )
    .expect_err("unpinned Scribner must refuse 109");
    assert_eq!((e2.code(), e2.exit()), (REF_109, ExitCode(3)));

    let e3 = render_log_rule::<InternationalQuarterInch>(
        &ed_intl,
        &MerchSpecId("fixture-merch-intl-v1".into()),
        &dims,
        &label_reg,
    )
    .expect_err("unpinned International 1/4 must refuse 109");
    assert_eq!((e3.code(), e3.exit()), (REF_109, ExitCode(3)));

    // Direct to_physical on log-scale also refuses 109 (recovery card required).
    let ls = LogScaleBoardFeet::<Doyle>::new(
        ExactQty::new(100, 0, MeasUnit(16)),
        ed_doyle,
        MerchSpecId("fixture-merch-v1".into()),
        &label_reg,
    )
    .unwrap();
    assert_eq!(ls.to_physical(&label_reg).unwrap_err().code(), Some(REF_109));

    let env = PlantedEnv::new();
    let (claim, card) = env.doyle_claim_and_card();
    let empty_book = MemCardBook::new();
    let r_raw = map_request(
        &claim,
        &MapRequest::RawFactor(ExactQty::new(5, 3, MeasUnit(21))),
        &empty_book,
    )
    .unwrap_err();
    assert_eq!(r_raw.code(), REF_109);
    let mut book = MemCardBook::new();
    book.insert(card.clone());
    let r_rec = map_with_context(
        &claim,
        &card,
        &book,
        &label_reg,
        None,
        None,
        None,
        None,
        None,
    )
    .unwrap_err();
    assert_eq!(r_rec.code(), REF_109);

    "mode=OPEN-UNIT-1-default (no renderer; 3/3 families + recovery mappings refuse FFOREST-REF-109)".to_owned()
}

struct Philox {
    key: [u32; 2],
    counter: u64,
    buf: [u32; 4],
    idx: usize,
}

impl Philox {
    fn new(tag: &str) -> (Self, String) {
        let h = Digest32::derive("GATE-UNIT-01/seed", tag.as_bytes());
        let k0 = u32::from_le_bytes([h.0[0], h.0[1], h.0[2], h.0[3]]);
        let k1 = u32::from_le_bytes([h.0[4], h.0[5], h.0[6], h.0[7]]);
        (
            Self {
                key: [k0, k1],
                counter: 0,
                buf: [0; 4],
                idx: 4,
            },
            h.to_hex(),
        )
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

fn weighted_mean_exact(pairs: &[(i128, i128)], work: &mut WorkBudget) -> WideFrac {
    let mut num = WideInt::from_i128(0);
    let mut den = WideInt::from_i128(0);
    for &(w, val) in pairs {
        let wi = WideInt::from_i128(w);
        let vi = WideInt::from_i128(val);
        let prod = wi.mul(&vi, work).unwrap();
        num = num.add(&prod, work).unwrap();
        den = den.add(&wi, work).unwrap();
    }
    WideFrac::new(num, den, work).unwrap()
}

fn run_d_split_merge_metamorphic() -> (usize, String) {
    let (mut rng, seed_hex) = Philox::new(SPLIT_MERGE_SEED_TAG);
    let trials = 2_000usize;
    for _ in 0..trials {
        let mut work = WorkBudget::new(100_000).unwrap();
        let k = 2 + (rng.next_u32() as usize % 6);
        // Generate k lots with exact integer weights (area cm^2 or mass g) and exact intensive values.
        let mut lots = Vec::with_capacity(k);
        for _ in 0..k {
            let w = i128::from(10 + (rng.next_u32() % 50_000));
            let val = i128::from((rng.next_u32() % 100_000) as i64 - 20_000);
            lots.push((w, val));
        }
        let orig_mean = weighted_mean_exact(&lots, &mut work);

        // Split every lot into 2 or 3 sub-lots whose weights sum to the lot's exact weight.
        let mut split_lots = Vec::new();
        for &(w, val) in &lots {
            let parts = 2 + (rng.next_u32() as usize % 2);
            let mut rem = w;
            for p in 0..parts - 1 {
                let take = 1 + (i128::from(rng.next_u32()) % (rem - (parts - 1 - p) as i128));
                split_lots.push((take, val));
                rem -= take;
            }
            split_lots.push((rem, val));
        }
        let split_mean = weighted_mean_exact(&split_lots, &mut work);
        assert_eq!(orig_mean, split_mean, "INV-UNIT-3 split changed exact weighted mean");

        // Merge arbitrary adjacent pairs into composite lots (exact weight sum & exact weighted value numerator).
        // Verify mass-weighted / area-weighted sum(w_i * v_i) / sum(w_i) stays identically equal!
        let mut merged_num = WideInt::from_i128(0);
        let mut merged_den = WideInt::from_i128(0);
        for chunk in split_lots.chunks(2) {
            let c_mean = weighted_mean_exact(chunk, &mut work);
            let c_w: i128 = chunk.iter().map(|(w, _)| *w).sum();
            let c_w_frac = WideFrac::integer(c_w);
            let contrib = c_mean.mul(&c_w_frac, &mut work).unwrap();
            assert_eq!(contrib.denominator(), &WideInt::from_u128(1));
            merged_num = merged_num.add(contrib.numerator(), &mut work).unwrap();
            merged_den = merged_den.add(&WideInt::from_i128(c_w), &mut work).unwrap();
        }
        let merged_mean = WideFrac::new(merged_num, merged_den, &mut work).unwrap();
        assert_eq!(orig_mean, merged_mean, "INV-UNIT-3 merge changed exact weighted mean");
    }
    (trials, seed_hex)
}

fn run_d_half_cent_kat() {
    let env = PlantedEnv::new();
    let mut work = WorkBudget::new(100_000).unwrap();
    let half_cent = WideFrac::new(WideInt::from_i128(1), WideInt::from_u128(200), &mut work).unwrap();
    let posting = post(
        &[(LegId(0), half_cent.clone()), (LegId(1), half_cent)],
        &env.usd_v1,
        env.nom_pre_unlev,
        RoundingSiteId::new("gate-unit-01.half-cent").unwrap(),
        &env.book,
        &env.fa,
        &mut work,
    )
    .expect("half-cent posting");
    assert_eq!(posting.rounding.output.mantissa, 1);
    assert_eq!(posting.legs[&LegId(0)].mantissa, 1);
    assert_eq!(posting.legs[&LegId(1)].mantissa, 0);
    let sum: i128 = posting.legs.values().map(|m| m.mantissa).sum();
    assert_eq!(sum, posting.rounding.output.mantissa);
}

fn run_d_half_cent_kat_negated() {
    let env = PlantedEnv::new();
    let mut work = WorkBudget::new(100_000).unwrap();
    let neg_half = WideFrac::new(WideInt::from_i128(-1), WideInt::from_u128(200), &mut work).unwrap();
    let posting = post(
        &[(LegId(0), neg_half.clone()), (LegId(1), neg_half)],
        &env.usd_v1,
        env.nom_pre_unlev,
        RoundingSiteId::new("gate-unit-01.half-cent-neg").unwrap(),
        &env.book,
        &env.fa,
        &mut work,
    )
    .expect("negated half-cent posting");
    assert_eq!(posting.rounding.output.mantissa, -1);
    assert_eq!(posting.legs[&LegId(0)].mantissa, -1);
    assert_eq!(posting.legs[&LegId(1)].mantissa, 0);
    let sum: i128 = posting.legs.values().map(|m| m.mantissa).sum();
    assert_eq!(sum, posting.rounding.output.mantissa);
}

fn run_d_leg_floor_ceiling_and_reorder() -> (usize, String) {
    let env = PlantedEnv::new();
    let (mut rng, seed_hex) = Philox::new(POSTING_SEED_TAG);
    let site = RoundingSiteId::new("gate-unit-01.prop").unwrap();
    let hundred = WideFrac::integer(100);
    let trials = 500usize;

    for _ in 0..trials {
        let mut work = WorkBudget::new(100_000).unwrap();
        let n_legs = 2 + (rng.next_u32() as usize % 8);
        let mut legs = Vec::with_capacity(n_legs);
        for i in 0..n_legs {
            let num = (rng.next_u32() % 4_001) as i128 - 2_000;
            let den = [2u128, 3, 4, 6, 7, 8, 200, 300][rng.next_u32() as usize % 8];
            let frac = WideFrac::new(WideInt::from_i128(num), WideInt::from_u128(den), &mut work)
                .unwrap();
            legs.push((LegId(i as u32), frac));
        }

        let p = post(
            &legs,
            &env.usd_v1,
            env.nom_pre_unlev,
            site.clone(),
            &env.book,
            &env.fa,
            &mut work,
        )
        .unwrap();

        let sum: i128 = p.legs.values().map(|m| m.mantissa).sum();
        assert_eq!(sum, p.rounding.output.mantissa);

        // Compute R = total - sum(truncated legs toward zero) and verify each leg's exact bound & sign rule.
        let mut truncs = BTreeMap::new();
        let mut rem_signs = BTreeMap::new();
        let mut trunc_sum = 0i128;
        for (id, exact) in &legs {
            let minor = exact.mul(&hundred, &mut work).unwrap();
            let (whole, rem) = minor
                .numerator()
                .div_rem(minor.denominator(), &mut work)
                .unwrap();
            let w = whole.to_i128().unwrap();
            trunc_sum += w;
            truncs.insert(*id, w);
            let r_sign = if rem.is_zero() {
                0i8
            } else if rem.is_negative() {
                -1i8
            } else {
                1i8
            };
            rem_signs.insert(*id, r_sign);
        }
        let residual = p.rounding.output.mantissa - trunc_sum;
        let r_dir = residual.signum() as i8;

        for (id, money) in &p.legs {
            let tr = truncs[id];
            let delta = money.mantissa - tr;
            assert!(
                delta == 0 || delta == i128::from(r_dir),
                "leg {id:?} delta {delta} violates floor/ceiling rule (R={residual})"
            );
            if delta != 0 {
                assert_eq!(
                    rem_signs[id], r_dir,
                    "leg {id:?} received unit despite opposite/zero remainder sign"
                );
            }
        }

        // Negation symmetry: negating every leg negates every posted leg identically.
        let neg_legs: Vec<(LegId, WideFrac)> = legs
            .iter()
            .map(|(id, f)| (*id, f.negated()))
            .collect();
        let p_neg = post(
            &neg_legs,
            &env.usd_v1,
            env.nom_pre_unlev,
            site.clone(),
            &env.book,
            &env.fa,
            &mut work,
        )
        .unwrap();
        for (id, m) in &p.legs {
            assert_eq!(p_neg.legs[id].mantissa, -m.mantissa);
        }

        // Reorder invariance: reversing/permuting input leg slice yields identical per-leg allocation.
        let mut rev_legs = legs.clone();
        rev_legs.reverse();
        let p_rev = post(
            &rev_legs,
            &env.usd_v1,
            env.nom_pre_unlev,
            site.clone(),
            &env.book,
            &env.fa,
            &mut work,
        )
        .unwrap();
        assert_eq!(p.legs, p_rev.legs);
    }

    (trials, seed_hex)
}

fn run_d_overflow_111() -> (u16, u8, String) {
    let env = PlantedEnv::new();
    let max_m = env.money(i128::MAX, &env.usd_v1, env.nom_pre_unlev);
    let one_m = env.money(1, &env.usd_v1, env.nom_pre_unlev);
    let e_add = max_m
        .checked_add(&one_m, &env.book, &env.fa)
        .expect_err("i128::MAX + 1 must refuse 111");
    assert_eq!(e_add.code(), REF_111);
    assert_eq!(e_add.refusal.exit(), ExitCode(3));

    let min_m = env.money(i128::MIN, &env.usd_v1, env.nom_pre_unlev);
    let e_sub = min_m
        .checked_sub(&one_m, &env.book, &env.fa)
        .expect_err("i128::MIN - 1 must refuse 111");
    assert_eq!(e_sub.code(), REF_111);
    let e_neg = min_m
        .checked_neg(&env.book, &env.fa)
        .expect_err("-i128::MIN must refuse 111");
    assert_eq!(e_neg.code(), REF_111);

    let mut work = WorkBudget::new(100_000).unwrap();
    let huge = WideFrac::integer(i128::MAX);
    let e_post = post(
        &[(LegId(0), huge)],
        &env.usd_v1,
        env.nom_pre_unlev,
        RoundingSiteId::new("gate-unit-01.overflow").unwrap(),
        &env.book,
        &env.fa,
        &mut work,
    )
    .expect_err("i128::MAX major USD at scale 2 overflows i128 minor units -> 111");
    let fforest_core::money::post::PostingError::Money(me) = e_post else {
        panic!("expected MoneyError(111)");
    };
    assert_eq!(me.code(), REF_111);
    assert_eq!(me.refusal.exit(), ExitCode(3));

    (e_add.code().0, e_add.refusal.exit().0, e_add.to_string())
}

fn check_gate_row_present() {
    assert!(
        GATES_TOML.contains("id = \"GATE-UNIT-01\""),
        "GATE-UNIT-01 row missing from registries/gates.toml"
    );
    assert!(
        GATES_TOML.contains(
            "threshold = \"Constants, planted refusals, log-rule and rounding KATs (M0)\""
        )
    );
}

mod gate_unit_01 {
    use super::*;

    #[test]
    #[ignore]
    fn a_constants_roundtrip() {
        let checked = run_a_constants_roundtrip();
        assert!(checked >= 20);
    }

    #[test]
    #[ignore]
    fn a_44_12_requires_edition() {
        run_a_44_12_requires_edition();
    }

    #[test]
    #[ignore]
    fn b_planted_refusals() {
        let summary = run_b_planted_refusals();
        assert!(summary.total >= 50);
        assert_eq!(summary.passed, summary.total);
    }

    #[test]
    #[ignore]
    fn c_renderers() {
        let summary = run_c_renderers();
        assert!(summary.contains("OPEN-UNIT-1-default"));
    }

    #[test]
    #[ignore]
    fn d_split_merge_metamorphic() {
        let (trials, _) = run_d_split_merge_metamorphic();
        assert_eq!(trials, 2_000);
    }

    #[test]
    #[ignore]
    fn d_half_cent_kat() {
        run_d_half_cent_kat();
    }

    #[test]
    #[ignore]
    fn d_half_cent_kat_negated() {
        run_d_half_cent_kat_negated();
    }

    #[test]
    #[ignore]
    fn d_leg_floor_or_ceiling() {
        let (trials, _) = run_d_leg_floor_ceiling_and_reorder();
        assert_eq!(trials, 500);
    }

    #[test]
    #[ignore]
    fn d_overflow_111() {
        let (code, exit, _) = run_d_overflow_111();
        assert_eq!((code, exit), (111, 3));
    }

    #[test]
    #[ignore]
    fn gate_unit_01_record() {
        check_gate_row_present();
        let const_checked = run_a_constants_roundtrip();
        run_a_44_12_requires_edition();
        let mut planted = run_b_planted_refusals();
        let renderer_summary = run_c_renderers();
        let (sm_trials, sm_seed) = run_d_split_merge_metamorphic();
        run_d_half_cent_kat();
        run_d_half_cent_kat_negated();
        let (post_trials, post_seed) = run_d_leg_floor_ceiling_and_reorder();
        let (ov_code, ov_exit, ov_msg) = run_d_overflow_111();

        planted.controls.push(Value::Array(vec![
            Value::Str("money_overflow#i128_max_plus_1".to_owned()),
            Value::Int(111),
            Value::Int(i128::from(ov_code)),
            Value::Int(i128::from(ov_exit)),
            Value::Str(plain_b3_hex(ov_msg.as_bytes())),
        ]));

        let cats: Vec<String> = planted
            .by_category
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect();
        let codes: Vec<String> = planted
            .by_code
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect();

        let inputs = vec![
            "crates/fforest-claim/tests/fixtures/gate_unit_01/planted.json".to_owned(),
            "docs/delivery/OPEN-UNIT-1.md".to_owned(),
            "docs/delivery/OPEN-UNIT-2.md".to_owned(),
            "registries/refusals.toml".to_owned(),
            "registries/units.toml".to_owned(),
        ];
        let thresholds = vec![
            ("a_constants_roundtrip", "every [[constant]] row & ADR-UNIT-02/03 identity within 1 unit of scale; 44/12 requires edition"),
            ("b_planted_refusals", ">= 50 planted cross-basis, cross-rule, cross-currency, price-base cases refuse 100% with exact code & exit"),
            ("c_renderers", "pinned tables match 100%, or OPEN-UNIT-1 default (no renderer; 100% 109 refusal)"),
            ("d_split_merge_rounding_overflow", "INV-UNIT-3 exact split/merge, {1c,0c}/{-1c,0c} half-cent KATs, leg floor/ceiling + reorder, overflow -> 111"),
        ];
        let results = vec![
            (
                "a_constants_roundtrip",
                format!("checked={const_checked} identities=[ft-m,lb-kg,mbf-bf,144in3,44/12] 44_12_requires_edition=pass"),
                const_checked >= 20,
            ),
            (
                "b_planted_refusals",
                format!(
                    "passed={}/{} categories=[{}] codes=[{}]",
                    planted.passed,
                    planted.total,
                    cats.join(","),
                    codes.join(",")
                ),
                planted.total >= 50 && planted.passed == planted.total,
            ),
            ("c_renderers", renderer_summary, true),
            (
                "d_split_merge_metamorphic",
                format!("trials={sm_trials} seed_tag={SPLIT_MERGE_SEED_TAG} seed={sm_seed} mismatches=0"),
                sm_trials == 2_000,
            ),
            (
                "d_half_cent_and_posting",
                format!("kat_pos={{1c,0c}} kat_neg={{-1c,0c}} trials={post_trials} seed_tag={POSTING_SEED_TAG} seed={post_seed} overflow_111=pass"),
                post_trials == 500 && ov_code == 111 && ov_exit == 3,
            ),
        ];

        assert!(results.iter().all(|(_, _, ok)| *ok));
        let total_n = (const_checked + planted.total + sm_trials + post_trials + 6) as i128;

        let doc = Value::Object(vec![
            ("controls".to_owned(), Value::Array(planted.controls)),
            (
                "inputs".to_owned(),
                Value::Array(inputs.into_iter().map(Value::Str).collect()),
            ),
            ("n".to_owned(), Value::Int(total_n)),
            ("n_eff".to_owned(), Value::Null),
            (
                "results".to_owned(),
                Value::Array(
                    results
                        .into_iter()
                        .map(|(name, val, met)| {
                            Value::Array(vec![
                                Value::Str(name.to_owned()),
                                Value::Str(val),
                                Value::Bool(met),
                            ])
                        })
                        .collect(),
                ),
            ),
            ("synthetic".to_owned(), Value::Bool(true)),
            (
                "thresholds".to_owned(),
                Value::Array(
                    thresholds
                        .into_iter()
                        .map(|(k, v)| {
                            Value::Array(vec![Value::Str(k.to_owned()), Value::Str(v.to_owned())])
                        })
                        .collect(),
                ),
            ),
        ]);
        let bytes = canonical::encode(&doc).expect("MeasureDoc P-8");
        let json = String::from_utf8(bytes).expect("UTF-8");
        println!("GATE_MEASURE_JSON:{json}");
    }
}

#[test]
fn gate_row_written_before_run() {
    check_gate_row_present();
}
