//! Shared `BD-144` (`GATE-GEO-03`, §13.8, `B3D-WP-04-82`) exact-integer per-stand producer
//! parity engine, `FFOREST_GATE_MEASURE` P-8 builder (`B3D-WP-00-12`), and regression replay.
//!
//! Reads sealed per-stand `Coverage` rows strictly through `fforest_landbase::load` and
//! `LandbaseView` (never recomputes geometry; never calls `require_certifiable` on the
//! `ExternalOracle` comparison input per `B3D-WP-04-44`).

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{CellId, Digest32, LandbaseId, StandId, TileId};
use fforest_core::units::Known;
use fforest_landbase::{Landbase, LandbaseView, Producer, UnitRef};

/// Exact numerator/denominator ratio bound for `GATE-GEO-03`: `r <= 1 / 1_000_000` (`1e-6`).
pub const PARITY_DENOMINATOR: u128 = 1_000_000;

/// Overall gate verdict for one `GATE-GEO-03` comparison.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParityVerdict {
    Pass,
    Fail,
    Pending,
}

impl ParityVerdict {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "Pass",
            Self::Fail => "Fail",
            Self::Pending => "Pending",
        }
    }
}

/// Reason a stand failed `GATE-GEO-03` (`B3D-WP-04-82`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StandFailureKind {
    MissingInGeo,
    MissingInOracle,
    UnknownInGeo,
    UnknownInOracle,
    ZeroInGeoOnly { oracle_cm2: u64 },
    ZeroInOracleOnly { geo_cm2: u64 },
    ExceedsRelativeBound { geo_cm2: u64, oracle_cm2: u64 },
}

impl StandFailureKind {
    pub fn describe(&self) -> String {
        match self {
            Self::MissingInGeo => "missing_in_geo".to_owned(),
            Self::MissingInOracle => "missing_in_oracle".to_owned(),
            Self::UnknownInGeo => "unknown_in_geo".to_owned(),
            Self::UnknownInOracle => "unknown_in_oracle".to_owned(),
            Self::ZeroInGeoOnly { oracle_cm2 } => format!("zero_in_geo(oracle={oracle_cm2})"),
            Self::ZeroInOracleOnly { geo_cm2 } => format!("zero_in_oracle(geo={geo_cm2})"),
            Self::ExceedsRelativeBound { geo_cm2, oracle_cm2 } => {
                format!("exceeds_1e6(geo={geo_cm2},oracle={oracle_cm2})")
            }
        }
    }
}

/// One per-stand comparison row, holding exact integer areas (`cm²`) and rational ratio string.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StandParityRow {
    pub stand: StandId,
    pub geo_cm2: Option<u64>,
    pub oracle_cm2: Option<u64>,
    pub abs_diff_cm2: u64,
    /// Exact rational `|a_geo - a_ora| / a_ora` formatted as `"num/den"` (or `"inf"` / `"unknown"`).
    pub ratio_str: String,
    pub failure: Option<StandFailureKind>,
}

/// Non-verdict diagnostic row for per-cell and per-tile discrepancy pinpointing.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CellDiffDiag {
    pub stand: StandId,
    pub cell: CellId,
    pub geo_cm2: u64,
    pub oracle_cm2: u64,
    pub abs_diff_cm2: u64,
}

/// Complete deterministic `GATE-GEO-03` comparison report between two sealed `FMT-LB-1` artifacts.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParityReport {
    pub verdict: ParityVerdict,
    pub geo_id: LandbaseId,
    pub oracle_id: LandbaseId,
    pub producers_valid: bool,
    pub inputs_equal: bool,
    pub lbsrc_digest_equal: bool,
    pub stand_sets_equal: bool,
    pub pending_reasons: Vec<String>,
    pub stand_count: usize,
    pub failed_stands: Vec<StandParityRow>,
    pub worst_20: Vec<StandParityRow>,
    pub max_ratio_num: u128,
    pub max_ratio_den: u128,
    pub cell_diffs: Vec<CellDiffDiag>,
    pub tile_diff_cm2: BTreeMap<TileId, u64>,
}

impl ParityReport {
    /// Canonical P-8 diagnostic blob listing the 20 worst stands, per-cell diffs, per-tile sums,
    /// and any pending preconditions (`BD-144` Scope §§3–4).
    pub fn diagnostic_blob_p8(&self) -> Vec<u8> {
        let worst: Vec<Value> = self
            .worst_20
            .iter()
            .map(|r| {
                obj([
                    ("abs_diff_cm2", Value::Int(i128::from(r.abs_diff_cm2))),
                    (
                        "failure",
                        r.failure
                            .as_ref()
                            .map_or(Value::Null, |f| Value::str(f.describe())),
                    ),
                    (
                        "geo_cm2",
                        r.geo_cm2
                            .map_or(Value::Null, |v| Value::Int(i128::from(v))),
                    ),
                    (
                        "oracle_cm2",
                        r.oracle_cm2
                            .map_or(Value::Null, |v| Value::Int(i128::from(v))),
                    ),
                    ("ratio", Value::str(&r.ratio_str)),
                    ("stand", Value::str(r.stand.as_str())),
                ])
            })
            .collect();
        let cells: Vec<Value> = self
            .cell_diffs
            .iter()
            .map(|d| {
                obj([
                    ("abs_diff_cm2", Value::Int(i128::from(d.abs_diff_cm2))),
                    ("col", Value::Int(i128::from(d.cell.col))),
                    ("geo_cm2", Value::Int(i128::from(d.geo_cm2))),
                    ("oracle_cm2", Value::Int(i128::from(d.oracle_cm2))),
                    ("row", Value::Int(i128::from(d.cell.row))),
                    ("stand", Value::str(d.stand.as_str())),
                    ("tile_x", Value::Int(i128::from(d.cell.tile.x))),
                    ("tile_y", Value::Int(i128::from(d.cell.tile.y))),
                ])
            })
            .collect();
        let tiles: Vec<Value> = self
            .tile_diff_cm2
            .iter()
            .map(|(t, &sum)| {
                obj([
                    ("diff_cm2", Value::Int(i128::from(sum))),
                    ("tile_x", Value::Int(i128::from(t.x))),
                    ("tile_y", Value::Int(i128::from(t.y))),
                ])
            })
            .collect();
        let doc = obj([
            ("cell_diffs", Value::Array(cells)),
            (
                "pending_reasons",
                Value::Array(self.pending_reasons.iter().map(Value::str).collect()),
            ),
            ("tile_diffs", Value::Array(tiles)),
            ("verdict", Value::str(self.verdict.as_str())),
            ("worst_20", Value::Array(worst)),
        ]);
        canonical::encode(&doc).expect("ParityReport diagnostic P-8")
    }
}

/// Exact integer `u128` relative-difference test (`B3D-WP-04-82`, zero floats):
/// - Both zero (`0`, `0`) -> `true`.
/// - Exactly one zero -> `false`.
/// - Otherwise `|a_geo - a_ora| * 1_000_000 <= a_ora` (inclusive `<= 1e-6`).
#[must_use]
pub const fn stand_within_1e6(a_geo: u64, a_ora: u64) -> bool {
    if a_geo == 0 && a_ora == 0 {
        return true;
    }
    if a_geo == 0 || a_ora == 0 {
        return false;
    }
    let diff = a_geo.abs_diff(a_ora) as u128;
    diff * PARITY_DENOMINATOR <= (a_ora as u128)
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn format_reduced_ratio(num: u128, den: u128) -> String {
    if den == 0 {
        return "inf".to_owned();
    }
    if num == 0 {
        return "0/1".to_owned();
    }
    let g = gcd_u128(num, den);
    format!("{}/{}", num / g, den / g)
}

/// Collect the declared stand set from `dict_stand` (excluding empty slot `0`) plus any stand
/// appearing in `coverage`.
fn stand_id_set(lb: &Landbase) -> BTreeSet<StandId> {
    let mut set = BTreeSet::new();
    for entry in &lb.tables().dict_stand {
        for s in entry {
            set.insert(s.clone());
        }
    }
    for cov in &lb.tables().coverage {
        if let UnitRef::Stand(s) = &cov.unit {
            set.insert(s.clone());
        }
    }
    set
}

/// Sum sealed per-stand coverage rows strictly via `LandbaseView::coverage` (`BD-132`, `INV-LB-1`).
///
/// Distinguishes an explicitly compiled 0 cm² sliver stand (present in sealed `tables.atoms` with
/// `area_cm2 == 0`, which `INV-LB-1` C2/C3 excludes from `tables.coverage` and `tables.areas`)
/// from a stand with NO coverage atoms at all, which strictly returns `Known::Unknown(_)` and is
/// never coerced to `0`.
fn sealed_stand_area_cm2(lb: &Landbase, stand: &StandId) -> Known<(u64, BTreeMap<CellId, u64>)> {
    match lb.coverage(UnitRef::Stand(stand.clone())) {
        Known::Is(rows) => {
            let mut sum = 0u64;
            let mut by_cell: BTreeMap<CellId, u64> = BTreeMap::new();
            for r in rows {
                sum = sum.saturating_add(u64::from(r.area_cm2));
                *by_cell.entry(r.cell).or_default() += u64::from(r.area_cm2);
            }
            Known::Is((sum, by_cell))
        }
        Known::Unknown(why) => {
            let has_zero_cm2_atom = lb.tables().atoms.iter().flat_map(|g| g.atoms.iter()).any(|a| {
                a.area_cm2 == 0
                    && lb
                        .tables()
                        .dict_stand
                        .get(a.slots[0] as usize)
                        .is_some_and(|list| list.contains(stand))
            });
            if has_zero_cm2_atom {
                Known::Is((0, BTreeMap::new()))
            } else {
                Known::Unknown(why)
            }
        }
    }
}

/// Compare two sealed `FMT-LB-1` Landbases (`geo` vs `oracle`) with their `FMT-LBSRC-1` digests
/// under `B3D-WP-04-82`.
///
/// - Never calls `require_certifiable` on the oracle artifact (`B3D-WP-04-44`).
/// - If `manifest.inputs` or `FMT-LBSRC-1` digests differ, returns `ParityVerdict::Pending` naming
///   the differing inputs with ZERO stands compared.
pub fn compare_producers(
    geo: &Landbase,
    oracle: &Landbase,
    geo_lbsrc_digest: Digest32,
    oracle_lbsrc_digest: Digest32,
) -> ParityReport {
    let geo_ok = matches!(geo.manifest().producer, Producer::FforestGeo { .. });
    let ora_ok = matches!(oracle.manifest().producer, Producer::ExternalOracle { .. });
    let producers_valid = geo_ok && ora_ok;

    let inputs_equal = geo.manifest().inputs == oracle.manifest().inputs;
    let lbsrc_digest_equal = geo_lbsrc_digest == oracle_lbsrc_digest;

    let mut pending_reasons = Vec::new();
    if !inputs_equal {
        let g_set: BTreeSet<String> = geo
            .manifest()
            .inputs
            .iter()
            .map(|i| {
                format!(
                    "{}:{}:{}:{}",
                    i.source.0.to_hex(),
                    i.sha256,
                    i.vintage.year,
                    i.vintage.edition
                )
            })
            .collect();
        let o_set: BTreeSet<String> = oracle
            .manifest()
            .inputs
            .iter()
            .map(|i| {
                format!(
                    "{}:{}:{}:{}",
                    i.source.0.to_hex(),
                    i.sha256,
                    i.vintage.year,
                    i.vintage.edition
                )
            })
            .collect();
        let diffs: Vec<String> = g_set.symmetric_difference(&o_set).cloned().collect();
        pending_reasons.push(format!("manifest.inputs differ: {}", diffs.join(", ")));
    }
    if !lbsrc_digest_equal {
        pending_reasons.push(format!(
            "FMT-LBSRC-1 digest differs: geo={} vs oracle={}",
            geo_lbsrc_digest.to_hex(),
            oracle_lbsrc_digest.to_hex()
        ));
    }

    // Unequal manifest inputs or FMT-LBSRC-1 digests => Pending, ZERO stands compared!
    if !pending_reasons.is_empty() {
        return ParityReport {
            verdict: ParityVerdict::Pending,
            geo_id: *geo.id(),
            oracle_id: *oracle.id(),
            producers_valid,
            inputs_equal,
            lbsrc_digest_equal,
            stand_sets_equal: false,
            pending_reasons,
            stand_count: 0,
            failed_stands: Vec::new(),
            worst_20: Vec::new(),
            max_ratio_num: 0,
            max_ratio_den: 1,
            cell_diffs: Vec::new(),
            tile_diff_cm2: BTreeMap::new(),
        };
    }

    let geo_stands = stand_id_set(geo);
    let ora_stands = stand_id_set(oracle);
    let stand_sets_equal = geo_stands == ora_stands;
    let all_stands: BTreeSet<StandId> = geo_stands.union(&ora_stands).cloned().collect();

    let mut rows: Vec<StandParityRow> = Vec::with_capacity(all_stands.len());
    let mut cell_diffs = Vec::new();
    let mut tile_diff_cm2: BTreeMap<TileId, u64> = BTreeMap::new();
    let mut max_num = 0u128;
    let mut max_den = 1u128;

    for stand in &all_stands {
        let in_geo = geo_stands.contains(stand);
        let in_ora = ora_stands.contains(stand);
        if !in_geo {
            let o_val = match sealed_stand_area_cm2(oracle, stand) {
                Known::Is((s, _)) => Some(s),
                Known::Unknown(_) => None,
            };
            rows.push(StandParityRow {
                stand: stand.clone(),
                geo_cm2: None,
                oracle_cm2: o_val,
                abs_diff_cm2: o_val.unwrap_or(0),
                ratio_str: "missing_in_geo".to_owned(),
                failure: Some(StandFailureKind::MissingInGeo),
            });
            continue;
        }
        if !in_ora {
            let g_val = match sealed_stand_area_cm2(geo, stand) {
                Known::Is((s, _)) => Some(s),
                Known::Unknown(_) => None,
            };
            rows.push(StandParityRow {
                stand: stand.clone(),
                geo_cm2: g_val,
                oracle_cm2: None,
                abs_diff_cm2: g_val.unwrap_or(0),
                ratio_str: "missing_in_oracle".to_owned(),
                failure: Some(StandFailureKind::MissingInOracle),
            });
            continue;
        }

        let g_cov = sealed_stand_area_cm2(geo, stand);
        let o_cov = sealed_stand_area_cm2(oracle, stand);

        match (g_cov, o_cov) {
            (Known::Unknown(_), Known::Is((o_sum, _))) => {
                rows.push(StandParityRow {
                    stand: stand.clone(),
                    geo_cm2: None,
                    oracle_cm2: Some(o_sum),
                    abs_diff_cm2: o_sum,
                    ratio_str: "unknown_in_geo".to_owned(),
                    failure: Some(StandFailureKind::UnknownInGeo),
                });
            }
            (Known::Is((g_sum, _)), Known::Unknown(_)) => {
                rows.push(StandParityRow {
                    stand: stand.clone(),
                    geo_cm2: Some(g_sum),
                    oracle_cm2: None,
                    abs_diff_cm2: g_sum,
                    ratio_str: "unknown_in_oracle".to_owned(),
                    failure: Some(StandFailureKind::UnknownInOracle),
                });
            }
            (Known::Unknown(_), Known::Unknown(_)) => {
                rows.push(StandParityRow {
                    stand: stand.clone(),
                    geo_cm2: None,
                    oracle_cm2: None,
                    abs_diff_cm2: 0,
                    ratio_str: "unknown_in_both".to_owned(),
                    failure: Some(StandFailureKind::UnknownInGeo),
                });
            }
            (Known::Is((g_sum, g_cells)), Known::Is((o_sum, o_cells))) => {
                let diff = g_sum.abs_diff(o_sum);
                // Record per-cell and per-tile diagnostics when any cell differs.
                if g_cells != o_cells {
                    let all_cells: BTreeSet<CellId> =
                        g_cells.keys().chain(o_cells.keys()).copied().collect();
                    for cell in all_cells {
                        let gc = g_cells.get(&cell).copied().unwrap_or(0);
                        let oc = o_cells.get(&cell).copied().unwrap_or(0);
                        let cd = gc.abs_diff(oc);
                        if cd > 0 {
                            cell_diffs.push(CellDiffDiag {
                                stand: stand.clone(),
                                cell,
                                geo_cm2: gc,
                                oracle_cm2: oc,
                                abs_diff_cm2: cd,
                            });
                            *tile_diff_cm2.entry(cell.tile).or_default() += cd;
                        }
                    }
                }

                let (ratio_str, failure) = if g_sum == 0 && o_sum == 0 {
                    ("0/1".to_owned(), None)
                } else if g_sum == 0 {
                    (
                        "1/1".to_owned(),
                        Some(StandFailureKind::ZeroInGeoOnly { oracle_cm2: o_sum }),
                    )
                } else if o_sum == 0 {
                    (
                        "inf".to_owned(),
                        Some(StandFailureKind::ZeroInOracleOnly { geo_cm2: g_sum }),
                    )
                } else {
                    let num = u128::from(diff);
                    let den = u128::from(o_sum);
                    if num * max_den > max_num * den {
                        max_num = num;
                        max_den = den;
                    }
                    let rs = format_reduced_ratio(num, den);
                    if stand_within_1e6(g_sum, o_sum) {
                        (rs, None)
                    } else {
                        (
                            rs,
                            Some(StandFailureKind::ExceedsRelativeBound {
                                geo_cm2: g_sum,
                                oracle_cm2: o_sum,
                            }),
                        )
                    }
                };
                rows.push(StandParityRow {
                    stand: stand.clone(),
                    geo_cm2: Some(g_sum),
                    oracle_cm2: Some(o_sum),
                    abs_diff_cm2: diff,
                    ratio_str,
                    failure,
                });
            }
        }
    }

    let failed_stands: Vec<StandParityRow> =
        rows.iter().filter(|r| r.failure.is_some()).cloned().collect();

    // Sort descending by severity: failures first, then larger ratio (diff / oracle_cm2), then stand id.
    let mut ranked = rows;
    ranked.sort_by(|a, b| {
        let af = a.failure.is_some();
        let bf = b.failure.is_some();
        bf.cmp(&af)
            .then_with(|| {
                let an = u128::from(a.abs_diff_cm2);
                let ad = u128::from(a.oracle_cm2.unwrap_or(0));
                let bn = u128::from(b.abs_diff_cm2);
                let bd = u128::from(b.oracle_cm2.unwrap_or(0));
                match (ad == 0, bd == 0) {
                    (true, false) => std::cmp::Ordering::Less,
                    (false, true) => std::cmp::Ordering::Greater,
                    (true, true) => bn.cmp(&an),
                    (false, false) => (bn * ad).cmp(&(an * bd)),
                }
            })
            .then_with(|| a.stand.as_str().cmp(b.stand.as_str()))
    });
    ranked.truncate(20);

    let verdict = if producers_valid && stand_sets_equal && failed_stands.is_empty() {
        ParityVerdict::Pass
    } else {
        ParityVerdict::Fail
    };

    ParityReport {
        verdict,
        geo_id: *geo.id(),
        oracle_id: *oracle.id(),
        producers_valid,
        inputs_equal,
        lbsrc_digest_equal,
        stand_sets_equal,
        pending_reasons,
        stand_count: all_stands.len(),
        failed_stands,
        worst_20: ranked,
        max_ratio_num: max_num,
        max_ratio_den: max_den,
        cell_diffs,
        tile_diff_cm2,
    }
}

/// Control record matching `crates/xtask/src/gates.rs::Control` (`[fixture, expected, observed, exit, digest]`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GateControlRow {
    pub fixture: String,
    pub expected_code: i64,
    pub observed_code: Option<i64>,
    pub exit: i64,
    pub output_digest: Digest32,
}

/// Encode a canonical P-8 `FFOREST_GATE_MEASURE` document compatible with `xtask gate record`
/// (`B3D-WP-00-12`, `B3D-WP-04-82`).
pub fn encode_gate_geo_03_measure_doc(
    inputs: &[String],
    report: Option<&ParityReport>,
    oracle_receipt_digest: Option<Digest32>,
    controls: &[GateControlRow],
    pending_reason: Option<&str>,
) -> Vec<u8> {
    let mut results = Vec::new();
    let n: u64;
    let lowered_pending: bool;

    if let Some(rep) = report {
        n = rep.stand_count as u64;
        lowered_pending = rep.verdict == ParityVerdict::Pending || pending_reason.is_some();
        results.push(Value::Array(vec![
            Value::str("fs1_geo_landbase_id"),
            Value::str(rep.geo_id.0.to_hex()),
            Value::Bool(true),
        ]));
        results.push(Value::Array(vec![
            Value::str("fs1_oracle_landbase_id"),
            Value::str(rep.oracle_id.0.to_hex()),
            Value::Bool(true),
        ]));
        results.push(Value::Array(vec![
            Value::str("producers"),
            Value::str("FforestGeo vs ExternalOracle"),
            Value::Bool(rep.producers_valid),
        ]));
        results.push(Value::Array(vec![
            Value::str("inputs_equal"),
            Value::str(rep.inputs_equal.to_string()),
            Value::Bool(rep.inputs_equal),
        ]));
        results.push(Value::Array(vec![
            Value::str("lbsrc_digest_equal"),
            Value::str(rep.lbsrc_digest_equal.to_string()),
            Value::Bool(rep.lbsrc_digest_equal),
        ]));
        results.push(Value::Array(vec![
            Value::str("stand_sets_equal"),
            Value::str(format!("n={}", rep.stand_count)),
            Value::Bool(rep.stand_sets_equal),
        ]));
        results.push(Value::Array(vec![
            Value::str("max_r"),
            Value::str(format_reduced_ratio(rep.max_ratio_num, rep.max_ratio_den)),
            Value::Bool(rep.verdict == ParityVerdict::Pass),
        ]));
        if let Some(rec) = oracle_receipt_digest {
            results.push(Value::Array(vec![
                Value::str("oracle_receipt_digest"),
                Value::str(rec.to_hex()),
                Value::Bool(true),
            ]));
        }
        for fail in &rep.failed_stands {
            results.push(Value::Array(vec![
                Value::str(format!("stand_fail:{}", fail.stand.as_str())),
                Value::str(&fail.ratio_str),
                Value::Bool(false),
            ]));
        }
    } else {
        n = 0;
        lowered_pending = true;
        results.push(Value::Array(vec![
            Value::str("pending_reason"),
            Value::str(pending_reason.unwrap_or("missing FS-1 LandbaseId input")),
            Value::Bool(false),
        ]));
    }

    let ctrl_vals: Vec<Value> = controls
        .iter()
        .map(|c| {
            Value::Array(vec![
                Value::str(&c.fixture),
                Value::Int(i128::from(c.expected_code)),
                c.observed_code
                    .map_or(Value::Null, |o| Value::Int(i128::from(o))),
                Value::Int(i128::from(c.exit)),
                c.output_digest.to_value(),
            ])
        })
        .collect();

    let thresholds = vec![
        Value::Array(vec![
            Value::str("max_rel_diff"),
            Value::str("1/1000000"),
        ]),
        Value::Array(vec![
            Value::str("denominator"),
            Value::str("oracle_area_cm2"),
        ]),
        Value::Array(vec![
            Value::str("stand_sets"),
            Value::str("exact_equality"),
        ]),
    ];

    let mut pairs: Vec<(&str, Value)> = vec![
        ("controls", Value::Array(ctrl_vals)),
        (
            "inputs",
            Value::Array(inputs.iter().map(Value::str).collect()),
        ),
        ("n", Value::Int(i128::from(n))),
        ("n_eff", Value::Null),
        ("results", Value::Array(results)),
        ("synthetic", Value::Bool(true)),
        ("thresholds", Value::Array(thresholds)),
    ];
    if lowered_pending {
        pairs.push(("verdict", Value::str("Pending")));
    }

    let doc = obj(pairs);
    canonical::encode(&doc).expect("GATE-GEO-03 measure doc P-8 encode")
}
