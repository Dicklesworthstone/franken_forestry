//! Synthetic Sim cruise near the 12-inch sawlog threshold.
use super::{Canonical, Value, fixture, obj};
use fforest_core::ids::{
    ClaimId, ClaimRef, Digest32, GrowthFamilyId, MemberId, ParamVecRef, RealizationIdx,
};
use fforest_growth::families::{AxisSelection, CoherenceMode, FluxAxis, WorldDraw};
use fforest_growth::state::{Design, ObsBiasDraw};

use fforest_core::data_contract::SpeciesCode;
use fforest_core::units::RuleEditionId;
use fforest_growth::inventory::contrast::PhysicalCurrency;
use fforest_growth::state::StockClass;
use fforest_market::regime::{
    Action, AgeWindow, RegenMethod, RegimeCurrency, RegimeSpec, SIM_EDITION_DEFAULT, Trigger,
    WastePolicy,
};

const CLASS: &str = "loblolly:si70:age15:planted";

pub const ASSUMED: &str = r#"[[measurement]]
id = "cruise-plot"
design = "Cruise"
plot_ac = 0.05
points = 1
cost_mantissa = "0"
cost_unit = "USD"
cost_unit_version = 1
cost_basis = "0000000000000000000000000000000000000000000000000000000000000000"
lead_days = 0
confounds_with = []

[[measurement.param]]
key = "dbh_sd_in"
value = "0.15"
unit = "in"

[[measurement.param]]
key = "ht_log_sd"
value = "0.06"
unit = "1"

[[measurement.param]]
key = "nb_shape"
value = "4"
unit = "1"
"#;

pub fn cruise(dbh: &str) -> Value {
    let design = Design::Cruise {
        plot_ac: Some(0.05),
        prism_baf: None,
        points: 1,
    };
    let tree = obj([("species", Value::Int(131)), ("dbh_in", Value::str(dbh))]);
    obj([(
        "CruisePlot",
        obj([
            ("design", design.to_value()),
            ("tally", Value::Array(vec![Value::Array(vec![tree])])),
        ]),
    )])
}

const SPARSE: [u16; 2] = [40, 50];

fn realization(i: u32, cohort_year: i32, tpa: [u16; 2]) -> Value {
    let draw = WorldDraw {
        r: RealizationIdx(5 + 2 * i),
        members: AxisSelection::new(vec![(
            FluxAxis::DiameterGrowth,
            MemberId::new("growth").unwrap(),
        )])
        .unwrap(),
        coherence: CoherenceMode::CoherentJoint,
        params: ParamVecRef(Digest32([i as u8; 32])),
        biases: ObsBiasDraw {
            cruiser: 0.0,
            scale_mc: 0.0,
            lidar: 0.0,
        },
        spatial: None,
    };
    let stratum = (i % 2) as usize;
    let height = [60, 80][stratum];
    let lists = (0..8).map(|j| {
        let dbh: f64 = if j < 4 { 11.875 } else { 12.0 };
        Value::Array(vec![obj([
            ("rec_id", Value::Int(1)),
            ("species", Value::Int(131)),
            ("origin", Value::str("Planted")),
            ("cohort_year", cohort_year.to_value()),
            ("dbh_in", dbh.to_value()),
            ("ht_ft", Value::Int(height)),
            ("tpa", tpa[stratum].to_value()),
            ("cr_pct", Value::Int(50)),
            ("defect", Value::Int(0)),
            ("damage", Value::Int(0)),
        ])])
    });
    obj([
        ("draw", draw.to_value()),
        ("particles", Value::Array(lists.collect())),
    ])
}

pub fn document(cut: &Value, record: &Value) -> Value {
    with_selection(cut, ("record", record.clone()), 2010, SPARSE)
}

pub fn sequence(cut: &Value, records: &[Value]) -> Value {
    with_selection(
        cut,
        ("records", Value::Array(records.to_vec())),
        2010,
        SPARSE,
    )
}

fn with_selection(cut: &Value, selection: (&str, Value), cohort_year: i32, tpa: [u16; 2]) -> Value {
    let site = ClaimRef {
        id: ClaimId(Digest32([77; 32])),
        assessment: None,
    };
    let posterior = obj([
        selection,
        ("assumed_measurements", Value::str(ASSUMED)),
        ("model", Value::str("cruise-plot")),
        ("kernel_word", Value::Int(7)),
        ("family", GrowthFamilyId(Digest32([1; 32])).to_value()),
        ("site_claim", site.to_value()),
        (
            "draws",
            Value::Array((0..64).map(|i| realization(i, cohort_year, tpa)).collect()),
        ),
    ]);
    obj([
        ("world", fixture::sim_world_obj().to_value()),
        ("stand", Value::str("S1")),
        ("cut", cut.clone()),
        ("posterior", posterior),
    ])
}

/// Project the same supplied inventory on both decisions. Keep diameter
/// fixed so both sides of the product threshold remain represented.
pub fn with_projection(
    cut: &Value,
    records: &[Value],
    at: fforest_core::time::ForestTime,
) -> Value {
    with_density(cut, records, at, SPARSE)
}

pub fn with_density(
    cut: &Value,
    records: &[Value],
    at: fforest_core::time::ForestTime,
    tpa: [u16; 2],
) -> Value {
    let selection = match records {
        [one] => ("record", one.clone()),
        many => ("records", Value::Array(many.to_vec())),
    };
    // This Sim prior always represents a sixteen-year-old opening.
    let doc = with_selection(cut, selection, at.to_civil().0.year() - 16, tpa);
    let ordinary = fixture::stand(cut, CLASS, 10.0, 2);
    let mut settings = Vec::new();
    for key in [
        "meta",
        "calendar",
        "class_key",
        "climate_class",
        "supports_counterfactual_covariates",
        "rates",
        "validity",
        "survival",
    ] {
        let mut value = ordinary.get(key).unwrap().clone();
        if key == "meta" {
            let mut meta = fforest_growth::state::StandMeta::from_value(&value).unwrap();
            meta.at = at;
            value = meta.to_value();
        } else if key == "rates" {
            let Value::Object(rates) = &mut value else {
                unreachable!()
            };
            rates.iter_mut().find(|(k, _)| k == "dds_in2_5y").unwrap().1 = Value::Int(0);
        }
        settings.push((key, value));
    }
    settings.push(("member", Value::str("growth")));
    let Value::Object(mut fields) = doc else {
        unreachable!()
    };
    fields.push(("projection".into(), obj(settings)));
    obj(fields)
}

pub fn hold() -> RegimeSpec {
    RegimeSpec::new(
        vec![(
            Trigger::Age(40),
            Action::Defer {
                until: Trigger::Age(41),
            },
        )],
        RuleEditionId(SIM_EDITION_DEFAULT.into()),
        RegimeCurrency::Physical(PhysicalCurrency::Cubic),
        Digest32([91; 32]),
    )
    .unwrap()
}

pub fn harvest() -> RegimeSpec {
    RegimeSpec::new(
        vec![
            (
                Trigger::Age(0),
                Action::Plant {
                    species: SpeciesCode(131),
                    tpa: 500,
                    stock: StockClass::BareRootCmc,
                },
            ),
            (
                Trigger::Age(17),
                Action::Defer {
                    until: Trigger::Age(19),
                },
            ),
            (
                Trigger::Age(18),
                Action::FinalHarvest {
                    window: AgeWindow::new(18, 40).unwrap(),
                    waste: Some(WastePolicy::LeaveOnSite),
                },
            ),
            (
                Trigger::Age(19),
                Action::Regenerate {
                    method: RegenMethod::Plant,
                    within_d: 365,
                },
            ),
        ],
        RuleEditionId(SIM_EDITION_DEFAULT.into()),
        RegimeCurrency::Physical(PhysicalCurrency::Cubic),
        Digest32([92; 32]),
    )
    .unwrap()
}
