//! Shared `BD-146` (`BET-LB-1` 30-year event replay, §13.8, `B3D-WP-04-50/-60/-87/-88/-89/-112/-116`,
//! `B3D-WP-06b-01`) replay harness, counting rules, exact stand-area denominator, latency
//! accounting, CAS P-8 evidence object builder, and `docs/adr/BET-LB-1.md` renderer.
//!
//! Designed to be callable unchanged by `BD-470` (M3 FS-2 trial) with BC Cutblocks and NBAC
//! polygon event feeds added. Zero `unsafe`, zero `#[allow]`.

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::canonical::{self, Value, obj};
use fforest_core::cas;
use fforest_core::evidence_outcome::EvidenceOutcome;
use fforest_core::ids::{
    CellId, Digest32, EvidenceRef, FamilyDigest, HostId, LandbaseId, SmzId, StandId, TileId,
    TruthCommitment, WorldId, WorldKind,
};
use fforest_core::time::ForestTime;
use fforest_core::units::{EvidenceClass, ExactQty, Known, UnknownWhy};
use fforest_geo::raster::{LcmsPatchRecord, LcmsTileGrid, lcms_fast_loss_patches_detailed};
use fforest_geo::vector::PolygonMm;
use fforest_landbase::{
    AmendOp, AreaGis, AreaRow, Coverage, CoverageAtom, CrsCode, FaceId, FootprintRow, Knownness,
    Landbase, LandbaseAmendment, LandbaseArtifact, LandbaseManifest, LocalMetricSpec, OpeningKind,
    OpeningRecord, Producer, Sealed, SplitChoice, StageReceipt, Tables, TileAtomGroup, TileSumRow,
    UNIT_SQUARE_METRE, UnitRef, VerticalRef, apply, area_bound, choose_split, compute_table_digests,
    encode, load,
};

/// Exact international acre in thousandths of a cm² (`1 ac = 40,468,564.224 cm² = 40,468,564,224 / 1,000 cm²`).
pub const ACRE_CM2_X1000: u128 = 40_468_564_224;
pub const BET_WINDOW_YEARS: usize = 30;
pub const BET_LATENCY_LIMIT_MS: u64 = 60_000;
pub const BET_FALLBACK_TEXT: &str =
    "incremental per-tile recompilation behind the same LandbaseId supersession rule";

/// Source event layer kind (`BD-146` LCMS + MTBS; `BD-470` adds BC Cutblocks + NBAC unchanged).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum EventLayerKind {
    LcmsFastLoss,
    MtbsFire,
    BcCutblock,
    NbacFire,
}

impl EventLayerKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LcmsFastLoss => "lcms_fast_loss",
            Self::MtbsFire => "mtbs_fire",
            Self::BcCutblock => "bc_cutblock",
            Self::NbacFire => "nbac_fire",
        }
    }

    /// Within-year ordering priority: LCMS patches (`0`) precede polygon layers (`1`, `B3D-WP-04-88`).
    pub const fn year_order_group(self) -> u8 {
        match self {
            Self::LcmsFastLoss => 0,
            Self::MtbsFire | Self::BcCutblock | Self::NbacFire => 1,
        }
    }
}

/// One source disturbance event (one LCMS >=5-px patch OR one MTBS/Cutblock/NBAC polygon).
/// Never batched across events (`one_event_one_amendment_never_batched`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReplayEvent {
    pub year: u16,
    pub layer: EventLayerKind,
    pub record_key: String,
    /// First pixel `(row, col)` or first vertex `(y_mm, x_mm)` in row-major order for tie-breaking.
    pub first_pos: (i64, i64),
    pub inside_basket: bool,
    pub in_adjacency_band: bool,
    pub covers_whole_existing_atoms: bool,
    pub exact_area_cm2: u64,
    pub envelope_area_cm2: u64,
    pub tile: TileId,
    /// Optional explicit op override (e.g., `MergeStands` or `SplitStand` test cases).
    pub explicit_op: Option<ExplicitEventOp>,
    /// Simulated or measured warm per-tile recompile+reseal latency in ms (excluding admission & load).
    pub recompile_reseal_ms: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExplicitEventOp {
    MergeStands,
    SplitStand,
    ReclassifyOpening,
    AddTerrainTile,
    ReplaceSource,
}

/// Spatial placement and envelope parameters for a single disturbance event.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EventPlacement {
    pub inside_basket: bool,
    pub in_adjacency_band: bool,
    pub covers_whole_existing_atoms: bool,
    pub envelope_area_cm2: u64,
    pub tile: TileId,
    pub recompile_reseal_ms: u64,
}

/// Convert one `LcmsPatchRecord` into a [`ReplayEvent`] preserving `LcmsFastLossInferred`.
pub fn event_from_lcms_patch(patch: &LcmsPatchRecord, place: EventPlacement) -> ReplayEvent {
    let exact_area_cm2 = (patch.area_mm2 / 100) as u64;
    ReplayEvent {
        year: patch.year,
        layer: EventLayerKind::LcmsFastLoss,
        record_key: patch.record_key.clone(),
        first_pos: patch.first_pixel,
        inside_basket: place.inside_basket,
        in_adjacency_band: place.in_adjacency_band,
        covers_whole_existing_atoms: place.covers_whole_existing_atoms,
        exact_area_cm2,
        envelope_area_cm2: place.envelope_area_cm2.max(exact_area_cm2),
        tile: place.tile,
        explicit_op: None,
        recompile_reseal_ms: place.recompile_reseal_ms,
    }
}

/// Convert one MTBS (or Cutblocks/NBAC) polygon into a single [`ReplayEvent`] (`mtbs_polygon_is_one_record`).
pub fn event_from_polygon(
    year: u16,
    layer: EventLayerKind,
    record_key: impl Into<String>,
    poly: &PolygonMm,
    place: EventPlacement,
) -> ReplayEvent {
    let first_v = poly.exterior.0.first().copied().unwrap_or([0, 0]);
    let mut area2 = 0i128;
    for w in poly.exterior.0.windows(2) {
        area2 += i128::from(w[0][0]) * i128::from(w[1][1])
            - i128::from(w[1][0]) * i128::from(w[0][1]);
    }
    let exact_cm2 = (area2.unsigned_abs() / 200) as u64;
    ReplayEvent {
        year,
        layer,
        record_key: record_key.into(),
        first_pos: (first_v[1], first_v[0]),
        inside_basket: place.inside_basket,
        in_adjacency_band: place.in_adjacency_band,
        covers_whole_existing_atoms: place.covers_whole_existing_atoms,
        exact_area_cm2: exact_cm2,
        envelope_area_cm2: place.envelope_area_cm2.max(exact_cm2),
        tile: place.tile,
        explicit_op: None,
        recompile_reseal_ms: place.recompile_reseal_ms,
    }
}

/// Classification of one event under §13.8 / `B3D-WP-04-88`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EventDisposition {
    Outside,
    AppendAddOpening,
    AppendReclassifyOpening,
    AppendEnvelope { area_slack_cm2: u64 },
    AppendExternalOpening,
    RecompileRefineFace,
    RecompileSplitStand,
    RecompileMergeStands,
    RecompileAddTerrainTile,
    RecompileReplaceSource,
}

impl EventDisposition {
    pub const fn is_recompiling(self) -> bool {
        matches!(
            self,
            Self::RecompileRefineFace
                | Self::RecompileSplitStand
                | Self::RecompileMergeStands
                | Self::RecompileAddTerrainTile
                | Self::RecompileReplaceSource
        )
    }

    pub const fn is_append(self) -> bool {
        matches!(
            self,
            Self::AppendAddOpening
                | Self::AppendReclassifyOpening
                | Self::AppendEnvelope { .. }
                | Self::AppendExternalOpening
        )
    }
}

/// Canonical `B3D-WP-04-88` predicate over actual `fforest_landbase::AmendOp`:
/// counts as recompiling iff `RefineFace`, `SplitStand`, `MergeStands`, `AddTerrainTile`,
/// or `ReplaceSource`. `AddOpening` and `ReclassifyOpening` are appends.
pub fn is_recompiling_amend_op(op: &AmendOp) -> bool {
    matches!(
        op,
        AmendOp::RefineFace { .. }
            | AmendOp::SplitStand { .. }
            | AmendOp::MergeStands(_)
            | AmendOp::AddTerrainTile(_)
            | AmendOp::ReplaceSource(_)
    )
}

/// Classify a single [`ReplayEvent`] using `fforest_landbase::choose_split` (`<= 1%` slack ->
/// envelope append; `> 1%` -> `RefineFace` recompile).
pub fn classify_event(ev: &ReplayEvent) -> EventDisposition {
    if let Some(ref exp) = ev.explicit_op {
        return match exp {
            ExplicitEventOp::MergeStands => EventDisposition::RecompileMergeStands,
            ExplicitEventOp::SplitStand => EventDisposition::RecompileSplitStand,
            ExplicitEventOp::ReclassifyOpening => EventDisposition::AppendReclassifyOpening,
            ExplicitEventOp::AddTerrainTile => EventDisposition::RecompileAddTerrainTile,
            ExplicitEventOp::ReplaceSource => EventDisposition::RecompileReplaceSource,
        };
    }
    if !ev.inside_basket {
        if ev.in_adjacency_band {
            return EventDisposition::AppendExternalOpening;
        }
        return EventDisposition::Outside;
    }
    if ev.covers_whole_existing_atoms {
        return EventDisposition::AppendAddOpening;
    }
    match choose_split(ev.exact_area_cm2, ev.envelope_area_cm2) {
        Ok(SplitChoice::Envelope { area_slack_cm2 }) => {
            EventDisposition::AppendEnvelope { area_slack_cm2 }
        }
        Ok(SplitChoice::RefineFace) | Err(_) => EventDisposition::RecompileRefineFace,
    }
}

/// Sort events in strict `B3D-WP-04-88` replay order:
/// ascending `year`, then LCMS patches before polygon layers, then `(record_key, first_pos)`.
pub fn order_events_for_replay(events: &mut [ReplayEvent]) {
    events.sort_by(|a, b| {
        (
            a.year,
            a.layer.year_order_group(),
            a.record_key.as_str(),
            a.first_pos,
        )
            .cmp(&(
                b.year,
                b.layer.year_order_group(),
                b.record_key.as_str(),
                b.first_pos,
            ))
    });
}

/// Select the 30 most recent complete calendar years present in BOTH mirrored event layers
/// (`B3D-WP-04-88`). Returns `None` (`Pending`) when fewer than 30 common years exist.
pub fn select_30_year_window(
    layer_a_years: &[u16],
    layer_b_years: &[u16],
) -> Option<Vec<u16>> {
    let set_a: BTreeSet<u16> = layer_a_years.iter().copied().collect();
    let set_b: BTreeSet<u16> = layer_b_years.iter().copied().collect();
    let common: Vec<u16> = set_a.intersection(&set_b).copied().collect();
    if common.len() < BET_WINDOW_YEARS {
        return None;
    }
    Some(common[common.len() - BET_WINDOW_YEARS..].to_vec())
}

/// Exact stand-slot area denominator in integer cm²: Σ `area_cm2` of atoms whose stand slot
/// (`slots[0]`) is non-zero (`B3D-WP-04-88`). Non-stand atoms (e.g. SMZ-only or no-data) are excluded!
pub fn stand_slot_area_cm2(lb: &Landbase) -> u128 {
    lb.tables()
        .atoms
        .iter()
        .flat_map(|g| g.atoms.iter())
        .filter(|a| a.slots[0] != 0)
        .map(|a| u128::from(a.area_cm2))
        .sum()
}

/// Exact rational amendment rate `recompiling / (30 * area_ac / 10_000)` represented as a
/// reduced [`Ratio`] (or `None` if `stand_area_cm2 == 0`).
///
/// Algebra:
/// `area_ac = stand_area_cm2 * 1_000 / 40_468_564_224`
/// `denom_units = 30 * area_ac / 10_000 = 3 * stand_area_cm2 / 40_468_564_224`
/// `rate = recompiling * 40_468_564_224 / (3 * stand_area_cm2)`.
pub fn exact_amendment_rate(recompiling: u64, stand_area_cm2: u128) -> Option<(u128, u128)> {
    if stand_area_cm2 == 0 {
        return None;
    }
    let num = u128::from(recompiling).checked_mul(ACRE_CM2_X1000)?;
    let den = stand_area_cm2.checked_mul(3)?;
    let g = gcd_u128(num, den);
    Some((num / g, den / g))
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a.max(1)
}

/// Exact `rate > 1` falsifier check (`num > den`, zero float rounding!).
pub fn rate_exceeds_one(recompiling: u64, stand_area_cm2: u128) -> bool {
    match exact_amendment_rate(recompiling, stand_area_cm2) {
        Some((num, den)) => num > den,
        None => true,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BetOutcome {
    NotFalsified,
    Falsified,
    Pending,
}

impl BetOutcome {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NotFalsified => "not_falsified",
            Self::Falsified => "falsified",
            Self::Pending => "pending",
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct YearTally {
    pub year: u16,
    pub lcms_kept: u64,
    pub lcms_dropped: u64,
    pub mtbs_polygons: u64,
    pub outside: u64,
    pub appends: u64,
    pub recompiling: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BetLb1Report {
    pub base_landbase_id: LandbaseId,
    pub corpus_root: Digest32,
    pub sources_digest: Digest32,
    pub host_id: String,
    pub kill_geo_1_outcome: EvidenceOutcome,
    pub frozen_producer_research: bool,
    pub window_years: Vec<u16>,
    pub per_year: Vec<YearTally>,
    pub total_appends: u64,
    pub total_recompiling: u64,
    pub total_outside: u64,
    pub stand_area_cm2: u128,
    pub rate_num: u128,
    pub rate_den: u128,
    pub max_latency_ms: u64,
    pub max_latency_tile: Option<TileId>,
    pub outcome: BetOutcome,
    pub evidence_bytes: Vec<u8>,
    pub evidence_cas_root: Digest32,
    pub adr_markdown: String,
}

impl BetLb1Report {
    /// Self-check consistency of all summary fields and rendered evidence/ADR outputs.
    pub fn is_consistent(&self) -> bool {
        let kill_flag = self.kill_geo_1_outcome != EvidenceOutcome::ConfirmedUseful;
        self.frozen_producer_research == kill_flag
            && !self.host_id.is_empty()
            && !self.evidence_bytes.is_empty()
            && self.adr_markdown.contains(&self.evidence_cas_root.to_hex())
            && self.adr_markdown.contains(&self.base_landbase_id.0.to_hex())
            && self.adr_markdown.contains(&self.corpus_root.to_hex())
            && self.adr_markdown.contains(&self.sources_digest.to_hex())
            && self.window_years.len() == self.per_year.len()
            && self.total_outside == self.per_year.iter().map(|y| y.outside).sum::<u64>()
            && self.stand_area_cm2 > 0
            && (self.total_recompiling == 0 || self.max_latency_tile.is_some())
    }
}

/// Parameters for one `BET-LB-1` 30-year replay run (`BD-146`, reusable unchanged by `BD-470`).
pub struct ReplayInputs<'a> {
    pub base_landbase_id: LandbaseId,
    pub corpus_root: Digest32,
    pub sources_digest: Digest32,
    pub host_id: &'a str,
    pub kill_geo_1_outcome: EvidenceOutcome,
    pub lcms_years_complete: &'a [u16],
    pub mtbs_years_complete: &'a [u16],
    pub lcms_dropped_by_year: &'a BTreeMap<u16, u64>,
    pub stand_area_cm2: u128,
    pub raw_events: &'a [ReplayEvent],
}

struct EvidenceSummary<'a> {
    base_landbase_id: LandbaseId,
    corpus_root: Digest32,
    sources_digest: Digest32,
    host_id: &'a str,
    frozen_producer_research: bool,
    window_years: &'a [u16],
    per_year: &'a [YearTally],
    total_appends: u64,
    total_recompiling: u64,
    total_outside: u64,
    stand_area_cm2: u128,
    rate: (u128, u128),
    max_latency_ms: u64,
    max_latency_tile: Option<TileId>,
    outcome: BetOutcome,
}

/// Execute the `BET-LB-1` 30-year replay over ordered per-event inputs, returning the complete
/// report, canonical P-8 CAS evidence object, and `docs/adr/BET-LB-1.md` text (`B3D-WP-04-88`,
/// `B3D-WP-04-112`, `B3D-WP-06b-01`).
pub fn run_bet_lb_1_replay(inp: &ReplayInputs<'_>) -> BetLb1Report {
    let frozen_producer_research = inp.kill_geo_1_outcome != EvidenceOutcome::ConfirmedUseful;
    let Some(window_years) =
        select_30_year_window(inp.lcms_years_complete, inp.mtbs_years_complete)
    else {
        return build_pending_report(inp, frozen_producer_research);
    };

    let window_set: BTreeSet<u16> = window_years.iter().copied().collect();
    let mut events: Vec<ReplayEvent> = inp
        .raw_events
        .iter()
        .filter(|e| window_set.contains(&e.year))
        .cloned()
        .collect();
    order_events_for_replay(&mut events);

    let mut tallies: BTreeMap<u16, YearTally> = window_years
        .iter()
        .map(|&y| {
            (
                y,
                YearTally {
                    year: y,
                    lcms_dropped: inp.lcms_dropped_by_year.get(&y).copied().unwrap_or(0),
                    ..YearTally::default()
                },
            )
        })
        .collect();

    let mut total_appends = 0u64;
    let mut total_recompiling = 0u64;
    let mut total_outside = 0u64;
    let mut max_latency_ms = 0u64;
    let mut max_latency_tile = None;

    for ev in &events {
        let entry = tallies.get_mut(&ev.year).expect("year in window");
        match ev.layer {
            EventLayerKind::LcmsFastLoss => entry.lcms_kept += 1,
            EventLayerKind::MtbsFire | EventLayerKind::BcCutblock | EventLayerKind::NbacFire => {
                entry.mtbs_polygons += 1;
            }
        }
        let disp = classify_event(ev);
        if disp == EventDisposition::Outside {
            entry.outside += 1;
            total_outside += 1;
        } else if disp.is_append() {
            entry.appends += 1;
            total_appends += 1;
        } else if disp.is_recompiling() {
            entry.recompiling += 1;
            total_recompiling += 1;
            if ev.recompile_reseal_ms >= max_latency_ms {
                max_latency_ms = ev.recompile_reseal_ms;
                max_latency_tile = Some(ev.tile);
            }
        }
    }

    let (rate_num, rate_den) =
        exact_amendment_rate(total_recompiling, inp.stand_area_cm2).unwrap_or((1, 0));
    let falsified = rate_exceeds_one(total_recompiling, inp.stand_area_cm2)
        || max_latency_ms > BET_LATENCY_LIMIT_MS;
    let outcome = if falsified {
        BetOutcome::Falsified
    } else {
        BetOutcome::NotFalsified
    };

    let per_year: Vec<YearTally> = tallies.into_values().collect();
    let (evidence_bytes, evidence_cas_root, adr_markdown) = build_evidence_and_adr(&EvidenceSummary {
        base_landbase_id: inp.base_landbase_id,
        corpus_root: inp.corpus_root,
        sources_digest: inp.sources_digest,
        host_id: inp.host_id,
        frozen_producer_research,
        window_years: &window_years,
        per_year: &per_year,
        total_appends,
        total_recompiling,
        total_outside,
        stand_area_cm2: inp.stand_area_cm2,
        rate: (rate_num, rate_den),
        max_latency_ms,
        max_latency_tile,
        outcome,
    });

    BetLb1Report {
        base_landbase_id: inp.base_landbase_id,
        corpus_root: inp.corpus_root,
        sources_digest: inp.sources_digest,
        host_id: inp.host_id.to_owned(),
        kill_geo_1_outcome: inp.kill_geo_1_outcome,
        frozen_producer_research,
        window_years,
        per_year,
        total_appends,
        total_recompiling,
        total_outside,
        stand_area_cm2: inp.stand_area_cm2,
        rate_num,
        rate_den,
        max_latency_ms,
        max_latency_tile,
        outcome,
        evidence_bytes,
        evidence_cas_root,
        adr_markdown,
    }
}

fn build_pending_report(inp: &ReplayInputs<'_>, frozen_producer_research: bool) -> BetLb1Report {
    let (evidence_bytes, evidence_cas_root, adr_markdown) = build_evidence_and_adr(&EvidenceSummary {
        base_landbase_id: inp.base_landbase_id,
        corpus_root: inp.corpus_root,
        sources_digest: inp.sources_digest,
        host_id: inp.host_id,
        frozen_producer_research,
        window_years: &[],
        per_year: &[],
        total_appends: 0,
        total_recompiling: 0,
        total_outside: 0,
        stand_area_cm2: inp.stand_area_cm2,
        rate: (0, 1),
        max_latency_ms: 0,
        max_latency_tile: None,
        outcome: BetOutcome::Pending,
    });
    BetLb1Report {
        base_landbase_id: inp.base_landbase_id,
        corpus_root: inp.corpus_root,
        sources_digest: inp.sources_digest,
        host_id: inp.host_id.to_owned(),
        kill_geo_1_outcome: inp.kill_geo_1_outcome,
        frozen_producer_research,
        window_years: Vec::new(),
        per_year: Vec::new(),
        total_appends: 0,
        total_recompiling: 0,
        total_outside: 0,
        stand_area_cm2: inp.stand_area_cm2,
        rate_num: 0,
        rate_den: 1,
        max_latency_ms: 0,
        max_latency_tile: None,
        outcome: BetOutcome::Pending,
        evidence_bytes,
        evidence_cas_root,
        adr_markdown,
    }
}

fn build_evidence_and_adr(s: &EvidenceSummary<'_>) -> (Vec<u8>, Digest32, String) {
    let mut input_digests = vec![
        s.base_landbase_id.0.to_hex(),
        s.corpus_root.to_hex(),
        s.sources_digest.to_hex(),
    ];
    input_digests.sort();
    input_digests.dedup();

    let year_vals: Vec<Value> = s
        .per_year
        .iter()
        .map(|y| {
            obj([
                ("appends", Value::Int(i128::from(y.appends))),
                ("lcms_dropped", Value::Int(i128::from(y.lcms_dropped))),
                ("lcms_kept", Value::Int(i128::from(y.lcms_kept))),
                ("mtbs_polygons", Value::Int(i128::from(y.mtbs_polygons))),
                ("outside", Value::Int(i128::from(y.outside))),
                ("recompiling", Value::Int(i128::from(y.recompiling))),
                ("year", Value::Int(i128::from(y.year))),
            ])
        })
        .collect();

    let tile_val = s
        .max_latency_tile
        .map_or(Value::Null, |t| Value::str(format!("{},{}", t.y, t.x)));
    let ev_doc = obj([
        ("base_landbase_id", Value::str(s.base_landbase_id.0.to_hex())),
        ("bet", Value::str("BET-LB-1")),
        ("corpus_root", Value::str(s.corpus_root.to_hex())),
        (
            "fallback",
            if s.outcome == BetOutcome::Falsified {
                Value::str(BET_FALLBACK_TEXT)
            } else {
                Value::Null
            },
        ),
        (
            "frozen_producer_research",
            Value::Bool(s.frozen_producer_research),
        ),
        ("host_id", Value::str(s.host_id)),
        (
            "inputs",
            Value::Array(input_digests.iter().map(Value::str).collect()),
        ),
        ("max_latency_ms", Value::Int(i128::from(s.max_latency_ms))),
        ("max_latency_tile", tile_val),
        ("outcome", Value::str(s.outcome.as_str())),
        ("per_year", Value::Array(year_vals)),
        ("rate", Value::str(format!("{}/{}", s.rate.0, s.rate.1))),
        ("sources_digest", Value::str(s.sources_digest.to_hex())),
        ("stand_area_cm2", Value::Int(s.stand_area_cm2 as i128)),
        ("total_appends", Value::Int(i128::from(s.total_appends))),
        ("total_outside", Value::Int(i128::from(s.total_outside))),
        ("total_recompiling", Value::Int(i128::from(s.total_recompiling))),
        (
            "window_years",
            Value::Array(
                s.window_years
                    .iter()
                    .map(|&y| Value::Int(i128::from(y)))
                    .collect(),
            ),
        ),
    ]);
    let evidence_bytes = canonical::encode(&ev_doc).expect("BET-LB-1 P-8 evidence");
    let evidence_cas_root = cas::root(&evidence_bytes).expect("BET-LB-1 CAS root");

    let status_banner = if s.frozen_producer_research {
        "frozen-producer research (KILL-GEO-1 active; cannot clear the kill)"
    } else {
        "active fforest-geo producer"
    };
    let adr_markdown = format!(
        "# BET-LB-1: Compile-once Landbase replay (FS-1)\n\n\
         - Outcome: `{}`\n\
         - Producer status: {}\n\
         - CAS evidence digest: `{}`\n\
         - Base LandbaseId: `{}`\n\
         - Corpus root: `{}`\n\
         - Sources digest: `{}`\n\
         - HostId: `{}`\n\
         - Recompiling amendments: `{}` (appends: `{}`, outside: `{}`)\n\
         - Rate: `{}/{}`\n\
         - Max per-tile latency: `{} ms`\n\
         - Fallback if falsified: {}\n",
        s.outcome.as_str(),
        status_banner,
        evidence_cas_root.to_hex(),
        s.base_landbase_id.0.to_hex(),
        s.corpus_root.to_hex(),
        s.sources_digest.to_hex(),
        s.host_id,
        s.total_recompiling,
        s.total_appends,
        s.total_outside,
        s.rate.0,
        s.rate.1,
        s.max_latency_ms,
        BET_FALLBACK_TEXT
    );

    (evidence_bytes, evidence_cas_root, adr_markdown)
}

/// Build a valid sealed two-stand (`S1`, `S2`) `Landbase` for real `fforest_landbase::apply`
/// amendment-chaining, `MergeStands`, and `INV-LB-10` tests (includes a third non-stand cell
/// atom to verify `stand_slot_area_cm2` counts ONLY stand-slot atoms!).
pub fn build_two_stand_landbase() -> (Sealed, Landbase) {
    let tile = TileId { y: 0, x: 0 };
    let c0 = CellId { tile, row: 0, col: 0 };
    let c1 = CellId { tile, row: 0, col: 1 };
    let c2 = CellId { tile, row: 1, col: 0 };
    let s1 = StandId::new("S1").expect("S1");
    let s2 = StandId::new("S2").expect("S2");
    let smz1 = SmzId::new("SMZ1").expect("SMZ1");
    let horizon = ForestTime::from_micros(441_763_200_000_000);
    let tolerances = [10u32, 5, 100, 250];

    let manifest = LandbaseManifest {
        crs: CrsCode("EPSG:5070".to_owned()),
        vertical_ref: VerticalRef {
            datum: "NAVD88".to_owned(),
            units: "m".to_owned(),
            epoch: None,
        },
        metric: LocalMetricSpec {
            max_scale_anisotropy_ppm: 100,
            max_tile_convergence_var_ddeg: 5,
            slope_err_permille: 10,
        },
        cell_m: 30,
        tile_cells: 2,
        terrain_subgrid_m: None,
        convergence: vec![(tile, 0)],
        inputs: Vec::new(),
        producer: Producer::FforestGeo {
            version: "0.0.0-bet-lb-1".to_owned(),
        },
        grid_origin_mm: [0, 0],
        transforms: Vec::new(),
        tolerances,
        horizon_start: horizon,
    };

    let atoms_vec = vec![
        CoverageAtom {
            cell: c0,
            idx: 0,
            slots: [1, 0, 0, 0, 0, 0],
            area_cm2: 9_000_000,
        },
        CoverageAtom {
            cell: c1,
            idx: 0,
            slots: [2, 0, 0, 0, 0, 0],
            area_cm2: 9_000_000,
        },
        // Non-stand SMZ-only cell (slots[0] == 0): MUST be excluded from stand_slot_area_cm2!
        CoverageAtom {
            cell: c2,
            idx: 0,
            slots: [0, 0, 1, 0, 0, 0],
            area_cm2: 9_000_000,
        },
    ];
    let f0 = FaceId::new(c0, 0).expect("f0");
    let f1 = FaceId::new(c1, 0).expect("f1");
    let f2 = FaceId::new(c2, 0).expect("f2");
    let fp_s1 = FootprintRow::exact(vec![(c0, 0)], vec![f0]);
    let fp_s2 = FootprintRow::exact(vec![(c1, 0)], vec![f1]);
    let fp_smz = FootprintRow::exact(vec![(c2, 0)], vec![f2]);
    let q_cell = ExactQty::new(9_000_000, 4, UNIT_SQUARE_METRE);
    let b_cell = area_bound(&q_cell, tolerances[2]);

    let mut tables = Tables::empty();
    tables.dict_stand = vec![vec![], vec![s1.clone()], vec![s2.clone()]];
    tables.dict_smz = vec![vec![], vec![smz1.clone()]];
    tables.atoms = vec![TileAtomGroup {
        tile,
        atoms: atoms_vec,
    }];
    tables.tile_sums = vec![TileSumRow {
        tile,
        area_cm2: 27_000_000,
    }];
    tables.coverage = vec![
        Coverage {
            cell: c0,
            unit: UnitRef::Stand(s1.clone()),
            area_cm2: 9_000_000,
        },
        Coverage {
            cell: c1,
            unit: UnitRef::Stand(s2.clone()),
            area_cm2: 9_000_000,
        },
        Coverage {
            cell: c2,
            unit: UnitRef::Smz(smz1.clone()),
            area_cm2: 9_000_000,
        },
    ];
    tables.footprints = vec![fp_s1, fp_s2, fp_smz];
    tables.footprints.sort_by_key(|f| f.atoms);
    // FMT-LB-1 C3 retains whole-landbase totals in `tables.areas` only for Stand and Parcel units.
    tables.areas = vec![
        AreaRow {
            unit: UnitRef::Stand(s1.clone()),
            area: AreaGis {
                area: q_cell,
                bound: b_cell,
                class: EvidenceClass::Derived,
            },
        },
        AreaRow {
            unit: UnitRef::Stand(s2.clone()),
            area: AreaGis {
                area: q_cell,
                bound: b_cell,
                class: EvidenceClass::Derived,
            },
        },
    ];
    tables.knownness = vec![
        Knownness {
            unit: UnitRef::Stand(s1),
            terrain: Known::Is(()),
            openings: Known::Is(()),
            topology: Known::Is(()),
            openings_known_from: horizon,
        },
        Knownness {
            unit: UnitRef::Stand(s2),
            terrain: Known::Is(()),
            openings: Known::Is(()),
            topology: Known::Is(()),
            openings_known_from: horizon,
        },
        Knownness {
            unit: UnitRef::Smz(smz1),
            terrain: Known::Is(()),
            openings: Known::Is(()),
            topology: Known::Is(()),
            openings_known_from: horizon,
        },
    ];

    let mut artifact = LandbaseArtifact {
        manifest,
        tables,
        amendment: None,
    };
    let digests = compute_table_digests(&artifact).expect("digests");
    let non_receipt: Vec<(String, Digest32)> = digests
        .into_iter()
        .filter(|(k, _)| *k != "receipts")
        .map(|(k, d)| (k.to_owned(), d))
        .collect();
    artifact.tables.receipts = vec![
        StageReceipt {
            stage: 1,
            name: "admit".to_owned(),
            inputs: Vec::new(),
            outputs: Vec::new(),
            counts: vec![("inputs".to_owned(), 0)],
            tolerances,
        },
        StageReceipt {
            stage: 5,
            name: "overlay".to_owned(),
            inputs: Vec::new(),
            outputs: Vec::new(),
            counts: vec![("atoms".to_owned(), 3), ("cells".to_owned(), 3)],
            tolerances,
        },
        StageReceipt {
            stage: 10,
            name: "seal".to_owned(),
            inputs: Vec::new(),
            outputs: non_receipt,
            counts: vec![("tables".to_owned(), 34)],
            tolerances,
        },
    ];

    let sealed = encode(&artifact).expect("seal");
    let loaded = load(&sealed.bytes, &sealed.id).expect("load");
    (sealed, loaded)
}

pub fn sim_world() -> WorldKind {
    WorldKind::Sim {
        world: WorldId(Digest32([0x46; 32])),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([0x10; 32])),
            Digest32([0x20; 32]),
            Vec::new(),
            HostId("bet-lb-1".to_owned()),
        )
        .expect("truth"),
    }
}

/// Measure in-process `MergeStands` amend + reseal latency via caller-supplied monotonic clock
/// `clock_ms`, strictly excluding prior admission and `load` (`B3D-WP-04-116`,
/// `latency_excludes_admission_and_load`).
pub fn run_timed_merge_stands(
    base: &Landbase,
    index: &[LandbaseAmendment],
    clock_ms: &mut impl FnMut() -> u64,
) -> (LandbaseAmendment, Sealed, u64) {
    let op = AmendOp::MergeStands(vec![
        StandId::new("S1").expect("S1"),
        StandId::new("S2").expect("S2"),
    ]);
    let world = sim_world();
    let t0 = clock_ms();
    let amended = apply(base, &[op], index, None, &world).expect("merge stands apply");
    let t1 = clock_ms();
    let elapsed_ms = t1.saturating_sub(t0);
    (amended.amendment, amended.sealed, elapsed_ms)
}

/// Run an LCMS patch extraction probe on a planted 2-tile raster (`examples/bet_lb_1.rs`).
pub fn run_planted_lcms_probe() -> (usize, u64, u64, u64) {
    let mut left = vec![false; 4 * 4];
    left[0] = true;
    left[1] = true; // 2-px blob -> dropped
    left[4 + 3] = true;
    left[2 * 4 + 2] = true;
    left[2 * 4 + 3] = true; // crosses boundary into right tile!
    let mut right = vec![false; 4 * 4];
    right[4] = true;
    right[2 * 4] = true;
    right[2 * 4 + 1] = true; // 6-px total cross-tile kept record!

    let origin = [0, 1_000_000];
    let pix = [30_000, 30_000];
    let ext = lcms_fast_loss_patches_detailed(
        &[
            LcmsTileGrid {
                tile_row_offset: 0,
                tile_col_offset: 0,
                width: 4,
                height: 4,
                grid_origin_mm: origin,
                pixel_mm: pix,
                fast_loss: left,
            },
            LcmsTileGrid {
                tile_row_offset: 0,
                tile_col_offset: 4,
                width: 4,
                height: 4,
                grid_origin_mm: origin,
                pixel_mm: pix,
                fast_loss: right,
            },
        ],
        2024,
    )
    .expect("planted lcms");
    (
        ext.records.len(),
        ext.dropped_components,
        ext.kept_pixels,
        ext.dropped_pixels,
    )
}

pub fn make_lcms_opening_record(base: &Landbase, idx: u8) -> OpeningRecord {
    let tile = TileId { y: 0, x: 0 };
    let c0 = CellId { tile, row: 0, col: 0 };
    let f0 = FaceId::new(c0, 0).expect("f0");
    let fp = FootprintRow::exact(vec![(c0, 0)], vec![f0]).to_ref(*base.id());
    OpeningRecord {
        unit: UnitRef::Stand(StandId::new("S1").expect("S1")),
        footprint: fp,
        opened_at: Known::Unknown(UnknownWhy::Unrecorded),
        kind: OpeningKind::LcmsFastLossInferred,
        evidence: EvidenceRef {
            digest: Digest32([idx; 32]),
        },
    }
}
