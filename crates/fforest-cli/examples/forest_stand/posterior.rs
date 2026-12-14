//! Synthetic Sim cruise near the 12-inch sawlog threshold.
use super::{Canonical, Value, fixture, obj};
use fforest_core::ids::{
    ClaimId, ClaimRef, Digest32, GrowthFamilyId, MemberId, ParamVecRef, RealizationIdx,
};
use fforest_growth::families::{AxisSelection, CoherenceMode, FluxAxis, WorldDraw};
use fforest_growth::state::{Design, ObsBiasDraw};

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

fn realization(i: u32) -> Value {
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
    let (height, density) = if i.is_multiple_of(2) {
        (60, 40)
    } else {
        (80, 50)
    };
    let lists = (0..8).map(|j| {
        let dbh: f64 = if j < 4 { 11.875 } else { 12.0 };
        Value::Array(vec![obj([
            ("rec_id", Value::Int(1)),
            ("species", Value::Int(131)),
            ("origin", Value::str("Planted")),
            ("cohort_year", Value::Int(2010)),
            ("dbh_in", dbh.to_value()),
            ("ht_ft", Value::Int(height)),
            ("tpa", Value::Int(density)),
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
    with_selection(cut, ("record", record.clone()))
}

pub fn sequence(cut: &Value, records: &[Value]) -> Value {
    with_selection(cut, ("records", Value::Array(records.to_vec())))
}

fn with_selection(cut: &Value, selection: (&str, Value)) -> Value {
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
        ("draws", Value::Array((0..64).map(realization).collect())),
    ]);
    obj([
        ("world", fixture::sim_world_obj().to_value()),
        ("stand", Value::str("S1")),
        ("cut", cut.clone()),
        ("posterior", posterior),
    ])
}
