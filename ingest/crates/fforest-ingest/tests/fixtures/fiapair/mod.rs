//! Fully invented panel for the producer and replay tests. No FIADB rows,
//! real plot identifiers or operational key material are read.

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::authz::{Label, StatutoryFlag};
use fforest_core::data_contract::{
    DbhProtocol, EcoUnitCode, EvalType, FIA_UNIT_FEET, FIA_UNIT_INCHES, FIA_UNIT_TREES_PER_ACRE,
    FiaPairCond, FiaSiteTree, SpeciesCode, StateCode, StemMeasurementProtocol,
};
use fforest_core::ids::Fips;
use fforest_core::sha256::sha256;
use fforest_core::time::CivilDate;
use fforest_core::units::{BasisSet, Known, MeasUnit, QtyValue, Ratio};
use fforest_ingest::compile::daymet::{CountyCell, CountyWeather, DaymetCountyTable, DaymetDay};
use fforest_ingest::compile::fiapair::{
    Condition, Evaluation, FiaCompileSpec, PlotBasis, StatePanel, Stem, StemStatus, Visit,
};
use fforest_ingest::sources::fiadb::FiadbPin;

pub fn test_key() -> [u8; 32] {
    std::array::from_fn(|i| i as u8)
}

pub fn qty(v: f64, unit: MeasUnit) -> QtyValue {
    QtyValue {
        v,
        unit,
        bases: BasisSet::new(),
    }
}

pub fn spec() -> FiaCompileSpec {
    FiaCompileSpec {
        states: BTreeSet::from([StateCode(*b"TX"), StateCode(*b"LA")]),
        train_as_of: "2019-12-31T23:59:59.999999Z".parse().unwrap(),
        as_of: "2026-12-31T23:59:59.999999Z".parse().unwrap(),
        volume_edition: "NSVB-2023".to_owned(),
    }
}

fn tree(plot: &str, previous: Option<&str>, tag: &str, dbh: f64) -> Stem {
    Stem {
        tree_cn: format!("{plot}-stem-{tag}"),
        previous_tree_cn: previous.map(|id| format!("{id}-stem-{tag}")),
        cond_id: 1,
        species: SpeciesCode(131),
        basis: PlotBasis::Subplot,
        tpa: qty(6.018046, FIA_UNIT_TREES_PER_ACRE),
        dbh: Known::Is(qty(dbh, FIA_UNIT_INCHES)),
        ht: Known::Is(qty(65.0, FIA_UNIT_FEET)),
        cr_pct: Known::Is(40),
        status: StemStatus::Live,
        cause_code: Known::Is(0),
        protocol: StemMeasurementProtocol {
            dbh_protocol: DbhProtocol::FiaBreastHeight4_5Ft,
            uphill_leaning_rule: "fia-v9.3".into(),
            bark_basis: "outside-bark".into(),
            age_ref: "bh".into(),
            measured: true,
        },
    }
}

fn visit(plot: &str, previous: Option<&str>, county: &str, year: u16, dbh: f64) -> Visit {
    let mut membership = BTreeSet::new();
    if previous.is_some() {
        let state = county[..2].parse::<u32>().unwrap();
        let base = state * 10_000 + if year > 2019 { 2400 } else { 1800 };
        membership.insert((EvalType::ExpGrow, base + 3));
        membership.insert((EvalType::ExpMort, base + 4));
    }
    Visit {
        plot_cn: plot.into(),
        previous_plot_cn: previous.map(str::to_owned),
        county: Fips::new(county).unwrap(),
        year,
        remper_y: previous.map(|_| Ratio::new(5, 1).unwrap()),
        eco_unit: Known::Is(EcoUnitCode("231Ea".into())),
        membership,
        conditions: vec![Condition {
            row: FiaPairCond {
                cond_id: 1,
                condprop: Ratio::new(1, 2).unwrap(),
                slope_pct: Known::Is(4),
                aspect_deg: Known::Is(180),
                si_ft: Known::Is(qty(70.0, FIA_UNIT_FEET)),
                stdage_y: Known::Is(year - 2000),
                siteclcd: Known::Is(if year < 2018 { 2 } else { 3 }),
                fortypcd: 161,
                stdorgcd: 1,
                trtcd: [0; 3],
                site_trees: vec![FiaSiteTree {
                    species: SpeciesCode(131),
                    dbh: qty(12.0, FIA_UNIT_INCHES),
                    ht: qty(75.0, FIA_UNIT_FEET),
                    age_at_dbh_y: 20,
                }],
            },
            previous_id: previous.map(|_| 1),
            sampled: BTreeMap::from([(PlotBasis::Subplot, Ratio::new(1, 2).unwrap())]),
        }],
        stems: vec![tree(plot, previous, "live", dbh)],
    }
}

fn state(code: &str, fips: u32, visits: Vec<Visit>) -> StatePanel {
    let mut evaluations = Vec::new();
    for (offset, kind) in [
        (1, EvalType::ExpCurr),
        (3, EvalType::ExpGrow),
        (4, EvalType::ExpMort),
        (5, EvalType::ExpRemv),
    ] {
        for (suffix, end_invyr, seen) in [
            (1800, 2018, "2019-12-31T23:59:59.999999Z"),
            (2400, 2024, "2025-07-01T00:00:00.000000Z"),
        ] {
            evaluations.push(Evaluation {
                kind,
                id: fips * 10_000 + suffix + offset,
                end_invyr,
                first_seen: Some(seen.parse().unwrap()),
            });
        }
    }
    let mut label = Label::public();
    label.statutory.insert(StatutoryFlag::FiaTpoProtected);
    StatePanel {
        state: StateCode::new(code).unwrap(),
        pin: FiadbPin {
            source_id: format!("fia.fiadb.{}", code.to_ascii_lowercase()),
            snapshot_sha256: Some(sha256(format!("invented-{code}-snapshot").as_bytes())),
            modified_date: Some("fixture-2025".into()),
            volume_edition: Some("NSVB-2023".into()),
        },
        status_edition: "FIADB-v9.3".into(),
        label,
        evaluations,
        visits,
    }
}

pub fn panels() -> Vec<StatePanel> {
    let tx = state(
        "TX",
        48,
        vec![
            visit("fixture-tx-visit-A", None, "48001", 2013, 10.0),
            visit(
                "fixture-tx-visit-B",
                Some("fixture-tx-visit-A"),
                "48001",
                2018,
                9.5,
            ),
            visit("fixture-chain-A", None, "48003", 2008, 7.0),
            visit(
                "fixture-chain-B",
                Some("fixture-chain-A"),
                "48003",
                2013,
                8.0,
            ),
            visit(
                "fixture-chain-C",
                Some("fixture-chain-B"),
                "48003",
                2018,
                9.0,
            ),
            visit(
                "fixture-chain-D",
                Some("fixture-chain-C"),
                "48003",
                2023,
                10.0,
            ),
        ],
    );
    let mut old = visit("fixture-la-A", None, "22001", 2013, 10.0);
    let mut new = visit("fixture-la-B", Some("fixture-la-A"), "22001", 2018, 10.0);
    for (tag, status) in [
        ("died", StemStatus::Dead { detected: None }),
        (
            "time",
            StemStatus::Removed {
                elapsed_y: Some(Ratio::ONE),
            },
        ),
        ("unsure", StemStatus::Removed { elapsed_y: None }),
    ] {
        old.stems.push(tree("fixture-la-A", None, tag, 11.0));
        let mut last = tree("fixture-la-B", Some("fixture-la-A"), tag, 11.0);
        last.status = status;
        last.dbh = Known::Unknown(fforest_core::units::UnknownWhy::Unrecorded);
        last.ht = Known::Unknown(fforest_core::units::UnknownWhy::Unrecorded);
        new.stems.push(last);
    }
    old.stems.push(tree("fixture-la-A", None, "unmatched", 6.0));
    let mut entrant = tree("fixture-la-B", None, "new", 5.0);
    entrant.status = StemStatus::Ingrowth;
    new.stems.push(entrant);
    new.conditions[0].row.trtcd[0] = 10;
    vec![tx, state("LA", 22, vec![old, new])]
}

pub fn weather() -> DaymetCountyTable {
    let mut table = DaymetCountyTable::default();
    for (county, mm) in [("48001", 1.0), ("48003", 2.0), ("22001", 3.0)] {
        let mut weather = CountyWeather::new(
            Fips::new(county).unwrap(),
            &[CountyCell {
                cell: 1,
                latitude_deg: 31.0,
                fraction: 0.75,
            }],
        )
        .unwrap();
        for year in 2014..=2023 {
            let jan = CivilDate::new(year, 1, 1).unwrap();
            let days: Vec<_> = (0..365)
                .map(|i| DaymetDay {
                    date: jan.checked_add_days(i).unwrap(),
                    prcp_mm: mm,
                    tmin_c: 20.0,
                    tmax_c: if i == 195 { 35.0 } else { 20.0 },
                })
                .collect();
            weather.add_year(year as u16, [(1, days)]).unwrap();
        }
        table.insert(weather).unwrap();
    }
    table
}
