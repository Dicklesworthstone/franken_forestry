//! A synthetic, single-realization opening shared with the forest CLI process tests.
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{
    Digest32, FamilyDigest, SourceRef, StandId, SupportRef, TruthCommitment, WorldId, WorldKind,
};
use fforest_core::time::{CivilDate, ForestTime};
use fforest_core::units::{EvidenceClass, Interval, RuleEditionId};
use fforest_growth::cards::{
    CardLineage, ClimateClassSet, GrowthValidity, InteractionRule, RegimeClassSet, ReleaseSupport,
    ResponseCard, ResponseCardEnvelope, ResponseForm, ResponseTarget, TreatmentKind,
};
use fforest_growth::inventory::contrast::PhysicalCurrency;
use fforest_market::regime::{
    Action, AgeWindow, RegenMethod, RegimeCurrency, RegimeSpec, SIM_EDITION_DEFAULT, ThinKind,
    ThinTarget, Trigger, WastePolicy,
};
use std::{collections::BTreeSet, fs, path::Path};

pub const SIM_HEX: &str = "1111111111111111111111111111111111111111111111111111111111111111";
pub const SIM_WORLD: &str =
    "sim:W-1111111111111111111111111111111111111111111111111111111111111111";

pub fn setup_store(base: &Path) -> std::io::Result<()> {
    let forest = base.join("forest");
    fs::create_dir_all(forest.join("stands"))?;
    fs::write(
        forest.join("landbase_id.txt"),
        include_bytes!("../../../fforest-landbase/tests/golden/fmt_lb1/lb1_min.root.hex"),
    )?;
    fs::write(
        forest.join("landbase.lb1"),
        include_bytes!("../../../fforest-landbase/tests/golden/fmt_lb1/lb1_min.bin"),
    )?;
    fs::write(
        forest.join("world.json"),
        canonical::to_bytes(&sim_world_obj()).unwrap(),
    )
}

pub fn stand(cut: &Value, class: &str, dbh: f64, horizon: u16) -> Value {
    mapped_stand("S1", cut, class, dbh, horizon)
}

pub fn mapped_stand(id: &str, cut: &Value, class: &str, dbh: f64, horizon: u16) -> Value {
    use fforest_core::data_contract::{DbhProtocol, EcoUnitCode, FvsSnEcoUnit};
    use fforest_core::ids::{ClaimId, ClaimRef, RegionId};
    use fforest_core::time::{DayOfYear, GrowthCalendar};
    use fforest_core::units::Known;
    use fforest_growth::state::{SiteDraw, StandMeta, TreatmentHistory};
    let meta = StandMeta {
        stand: StandId::new(id).unwrap(),
        at: ForestTime::from_civil(CivilDate::new(2026, 1, 1).unwrap(), 0).unwrap(),
        site: SiteDraw {
            site_index: ClaimRef {
                id: ClaimId(Digest32([77; 32])),
                assessment: None,
            },
            site_index_ft: Known::Is(70.0),
            slope_permille: 20,
            slope_cos_aspect_permille: 1000,
            slope_sin_aspect_permille: 0,
            eco_unit: Known::Is(EcoUnitCode("232F".into())),
            fvs_sn_eco_unit: Known::Is(FvsSnEcoUnit("232".into())),
        },
        dbh_protocol: DbhProtocol::FiaBreastHeight4_5Ft,
        history: TreatmentHistory::default(),
    };
    let calendar = GrowthCalendar::new(
        DayOfYear::new(1, 1).unwrap(),
        RegionId::new("gulf-south-utc").unwrap(),
    )
    .unwrap();
    let row = obj([
        (
            "rec_id",
            fforest_growth::regen::record_id_for(2011, 0)
                .unwrap()
                .to_value(),
        ),
        ("species", Value::Int(131)),
        ("origin", Value::str("Planted")),
        ("cohort_year", Value::Int(2011)),
        ("dbh_in", Value::Float(dbh)),
        ("ht_ft", Value::Float(58.0)),
        ("tpa", Value::Float(220.0)),
        ("defect", Value::Int(0)),
        ("damage", Value::Int(0)),
        ("cr_pct", Value::Int(48)),
    ]);
    let rates = obj([
        ("dds_in2_5y", Value::Float(12.0)),
        ("bark_ratio", Value::Float(0.9)),
        ("height_increment_ft_5y", Value::Float(6.0)),
        ("mortality_probability_5y", Value::Float(0.02)),
    ]);
    let survival = obj([
        ("group", Value::str("131")),
        ("site_prep", Value::str("None")),
        ("first_year_survival", Value::Float(0.90)),
        ("stock_dbh_in", Value::Float(0.6)),
        ("stock_ht_ft", Value::Float(3.5)),
        ("stock_cr_pct", Value::Int(75)),
    ]);
    obj([
        ("world", sim_world_obj().to_value()),
        ("cut", cut.clone()),
        ("meta", meta.to_value()),
        ("calendar", calendar.to_value()),
        ("climate_class", Value::str("gulf-south")),
        ("class_key", Value::str(class)),
        ("horizon_y", horizon.to_value()),
        ("member", Value::str("m-fvs-sn-v1")),
        ("supports_counterfactual_covariates", Value::Bool(true)),
        ("rates", rates),
        ("trees", Value::Array(vec![row])),
        ("survival", Value::Array(vec![survival])),
        (
            "validity",
            sample_thin_card_envelope(class).body.validity.to_value(),
        ),
    ])
}

pub fn in_currency(spec: RegimeSpec, currency: PhysicalCurrency) -> RegimeSpec {
    RegimeSpec::new(
        spec.steps,
        spec.edition,
        RegimeCurrency::Physical(currency),
        spec.continuation,
    )
    .expect("physical regime")
}

/// Invented factors for exercising units and product selection only. The
/// referenced bytes are the complete synthetic factor schedule in hundredths.
pub fn supply_conversions(root: &Path, stand: &mut Value) -> std::io::Result<()> {
    use fforest_core::data_contract::LicenceTier;
    use fforest_core::ids::{CardId, CodeClassId, CodeId, MethodEditionId, RegionId, Url};
    use fforest_core::snapshot::DocRef;
    use fforest_core::time::SeasonMask;
    use fforest_core::units::{
        AxisBound, AxisKey, BasisTag, CardForm, CardSupport, ConversionCard, ExactQty, MeasUnit,
        MeasurandId, QuantityKind, ValidityBox,
    };
    use fforest_growth::{inventory::production::STEM_VOLUME_METHOD, state::PRODUCTS};
    let dir = root.join("cards");
    fs::create_dir_all(&dir)?;
    let input = MeasurandId::new(
        QuantityKind::Volume,
        MethodEditionId::new(STEM_VOLUME_METHOD).unwrap(),
        BTreeSet::from([BasisTag::Solid]),
    )
    .unwrap();
    let mut sets = Vec::new();
    for (kind, quantity, bases, factors) in [
        (
            PhysicalCurrency::GreenTons,
            QuantityKind::Mass,
            BTreeSet::from([BasisTag::Green]),
            [70u8, 75, 80, 85, 90, 95],
        ),
        (
            PhysicalCurrency::BiomassCarbonStock,
            QuantityKind::Carbon,
            BTreeSet::new(),
            [10, 11, 12, 13, 14, 15],
        ),
    ] {
        let name = kind.as_str();
        let output = MeasurandId::new(
            quantity,
            MethodEditionId::new(format!("synthetic-{name}-v1")).unwrap(),
            bases,
        )
        .unwrap();
        let mut refs = Vec::new();
        for (i, product) in PRODUCTS.into_iter().enumerate() {
            let id = format!("synthetic-{name}-{i}");
            let card = ConversionCard::new(
                CardId(id.clone()),
                input.clone(),
                output.clone(),
                CardSupport {
                    species_group: CodeId("131".into()),
                    product: Some(product),
                    region: RegionId("gulf-south-utc".into()),
                    diameter_class: None,
                    season: SeasonMask::ALL_YEAR,
                    mill: None,
                },
                CardForm::Constant(ExactQty::new(factors[i].into(), 2, MeasUnit(21))),
                None,
                EvidenceClass::Assumed,
                ValidityBox::new(vec![(
                    AxisKey::Code(CodeClassId("species".into())),
                    AxisBound::Codes(BTreeSet::from([CodeId("131".into())])),
                )])
                .unwrap(),
                DocRef::ReferenceOnly {
                    sha256: fforest_core::sha256::sha256(&factors),
                    locator: Url::parse(&format!("urn:fixture:forest-stand:{name}")).unwrap(),
                    licence: LicenceTier::T1PublicDomain,
                },
            )
            .unwrap();
            refs.push(card.card_ref().to_value());
            fs::write(dir.join(format!("{id}.json")), card.p8_bytes())?;
        }
        sets.push((name, Value::Array(refs)));
    }
    let Value::Object(fields) = stand else {
        panic!("fixture stand")
    };
    fields.push(("production_cards".into(), obj(sets)));
    Ok(())
}

pub fn legal_sim_thin_regime() -> RegimeSpec {
    let edition = RuleEditionId(SIM_EDITION_DEFAULT.into());
    RegimeSpec::new(
        vec![
            (
                Trigger::Age(0),
                Action::Plant {
                    species: fforest_core::data_contract::SpeciesCode(131),
                    tpa: 600,
                    stock: fforest_growth::state::StockClass::BareRootCmc,
                },
            ),
            (
                Trigger::Age(15),
                Action::Thin {
                    kind: ThinKind::FromBelow,
                    target: ThinTarget::ResidualBaFt2Ac(80),
                    window: AgeWindow::new(12, 22).unwrap(),
                },
            ),
            (
                Trigger::Age(30),
                Action::FinalHarvest {
                    window: AgeWindow::new(25, 45).unwrap(),
                    waste: Some(WastePolicy::LopAndScatter),
                },
            ),
            (
                Trigger::Age(31),
                Action::Regenerate {
                    method: RegenMethod::Plant,
                    within_d: 365,
                },
            ),
            (
                Trigger::Age(45),
                Action::Defer {
                    until: Trigger::Age(50),
                },
            ),
        ],
        edition,
        RegimeCurrency::Physical(PhysicalCurrency::Cubic),
        Digest32([0x99; 32]),
    )
    .expect("valid regime spec")
}

/// Hold through the comparison horizon with the same later rotation.
pub fn unthinned_regime() -> RegimeSpec {
    let mut spec = legal_sim_thin_regime();
    spec.steps
        .retain(|(_, action)| !matches!(action, Action::Thin { .. }));
    RegimeSpec::new(spec.steps, spec.edition, spec.currency, spec.continuation)
        .expect("valid unthinned regime")
}

pub const ROTATION_YEARS: u16 = 49;

/// Same opening and first harvest as the short run. At each declaration
/// supply the actual loblolly dose. The next cut uses the new cohort's age.
pub fn rotations(mut spec: RegimeSpec) -> RegimeSpec {
    let plant = |tpa| Action::Plant {
        species: fforest_core::data_contract::SpeciesCode(131),
        tpa,
        stock: fforest_growth::state::StockClass::BareRootCmc,
    };
    let defer = spec.steps.pop().expect("terminal hold");
    spec.steps.extend([
        (Trigger::Age(31), plant(500)),
        (
            Trigger::Age(31),
            Action::FinalHarvest {
                window: AgeWindow::new(25, 45).unwrap(),
                waste: Some(WastePolicy::LopAndScatter),
            },
        ),
        (
            Trigger::Age(32),
            Action::Regenerate {
                method: RegenMethod::Plant,
                within_d: 365,
            },
        ),
        (Trigger::Age(32), plant(600)),
        defer,
    ]);
    RegimeSpec::new(spec.steps, spec.edition, spec.currency, spec.continuation)
        .expect("valid successor rotations")
}

pub fn sample_thin_card_envelope(class_key: &str) -> ResponseCardEnvelope {
    let mut regimes = BTreeSet::new();
    regimes.insert(class_key.to_owned());
    let mut climate = BTreeSet::new();
    climate.insert("gulf-south".to_owned());
    let validity = GrowthValidity {
        site_index: Interval::new(50.0, 95.0).unwrap(),
        age_y: Interval::new(10.0, 35.0).unwrap(),
        dbh_in_max: 24.0,
        ba_ft2_ac: Interval::new(40.0, 220.0).unwrap(),
        sdi_max: 450.0,
        release: ReleaseSupport {
            bins: (0..=150).map(|d| (d, 0)).collect(),
            fit: Digest32([0x78; 32]),
        },
        regimes: RegimeClassSet(regimes),
        climate: ClimateClassSet(climate),
        support: SupportRef(Digest32([0x22; 32])),
    };
    let card = ResponseCard::new(
        TreatmentKind::Thin,
        ResponseTarget::ResidualOverReference {
            ref_model: fforest_core::ids::MemberId::new("m-fvs-sn-v1").unwrap(),
        },
        None,
        InteractionRule::AdditiveBand,
        ResponseForm::DdsMultiplierPath(vec![(0, 1.12), (5, 1.06)]),
        Interval::new(1.02, 1.22).unwrap(),
        10,
        None,
        validity,
        SourceRef(Digest32([0x33; 32])),
        EvidenceClass::Assumed,
        None,
    )
    .expect("valid ResponseCard");
    ResponseCardEnvelope::new(card, CardLineage::Assumed, Vec::new()).unwrap()
}

pub fn sim_world_obj() -> WorldKind {
    WorldKind::Sim {
        world: WorldId(Digest32::from_hex_full(SIM_HEX).unwrap()),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([0x12; 32])),
            Digest32([0x34; 32]),
            vec![],
            fforest_core::ids::HostId::new("forest-test").unwrap(),
        )
        .unwrap(),
    }
}
