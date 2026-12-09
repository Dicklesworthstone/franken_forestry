//! Harvest units, topology editions, `FaceIncidence` active-face connectivity, true-north
//! bearings, and `INV-LB-10` opening-history rule helpers (`BD-127`; §13.4–§13.5, `INV-LB-3`,
//! `INV-LB-7`, `INV-LB-10`, `B3D-WP-04-10`, `-23`, `-24`, `-27`, `-36`, `-39`, `-48`, `-68`,
//! `-69`, `-73`, `-99`, `-104`, `-106`, `-113`, `B3D-WP-15a-04`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

use fforest_core::ids::{CellId, Digest32, StandId, TileId, UnitId, valid_key};
use fforest_core::refusal::{REF_218, Refusal};
use fforest_core::time::{CivilDate, ForestTime};
use fforest_core::units::{Known, RuleEditionId, UnknownWhy};

use crate::amend::{AmendOp, AmendmentFaceMap};
use crate::coverage::{
    CoverageAtom, FaceId, FaceIncidence, HarvestUnit, OpeningKind, OpeningRecord, UnitRef,
};
use crate::manifest::{
    FootprintRow, Formation, LandbaseManifest, StageReceipt, UnitFormation, sanitize_token,
};
use crate::terrain::{parse_toml_bool, parse_toml_string, strip_toml_comment};

/// Default `fragmented-unit` threshold (`perimeter_mm² > 50 * 100 * area_cm2`; `INV-LB-3`,
/// `B3D-WP-04-10`, `-36`). A square has ratio `16`.
pub const DEFAULT_FRAGMENTED_BOUND: u32 = 50;

/// M0 Sim-only Assumed wedge rule edition identifier (`B3D-WP-04-10`).
pub const WEDGE_EDITION_ID: &str = "wedge-txla-assumed-v1";

// ---------------------------------------------------------------------------
// 1. Harvest units & shape (INV-LB-3, B3D-WP-04-36)
// ---------------------------------------------------------------------------

/// Validation failure for [`validate_units`] (`BD-127`, `INV-LB-3`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UnitError {
    EmptyStands { unit: UnitId },
    UnsortedOrDuplicateStand { unit: UnitId, stand: StandId },
    UnknownStand { unit: UnitId, stand: StandId },
    DuplicateStandAssignment { stand: StandId },
    MissingStand { stand: StandId },
    KernelFormedUnion { unit: UnitId },
    InvalidSingleStandFormation { unit: UnitId },
    MissingFormation { unit: UnitId },
    DuplicateFormation { unit: UnitId },
    ExtraFormation { unit: UnitId },
    NonCanonicalUnitIdOrder { expected: UnitId, found: UnitId },
    UnsortedUnits { unit: UnitId },
}

impl fmt::Display for UnitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid harvest-unit table: {self:?}")
    }
}

impl std::error::Error for UnitError {}

/// Default harvest-unit formation: one stand per unit, sorted ascending by `StandId` bytes, each
/// marked [`Formation::SingleStand`] (`INV-LB-3`, `B3D-WP-04-36`).
pub fn default_units(stands: &[StandId]) -> Vec<(Vec<StandId>, Formation)> {
    let mut sorted = stands.to_vec();
    sorted.sort_by(|a, b| a.as_str().as_bytes().cmp(b.as_str().as_bytes()));
    sorted.dedup();
    sorted
        .into_iter()
        .map(|s| (vec![s], Formation::SingleStand))
        .collect()
}

fn cmp_stand_list(a: &[StandId], b: &[StandId]) -> std::cmp::Ordering {
    for (x, y) in a.iter().zip(b.iter()) {
        let ord = x.as_str().as_bytes().cmp(y.as_str().as_bytes());
        if ord != std::cmp::Ordering::Equal {
            return ord;
        }
    }
    a.len().cmp(&b.len())
}

/// Validate a compiled `harvest_units` + `unit_formation` partition against `all_stands`
/// (`BD-127`, `INV-LB-3`, `B3D-WP-04-36`).
///
/// Enforces:
/// - `UnitId`s are canonical 0-based ordinals sorted lexicographically by sorted `stands` byte slices;
/// - every `stands` list is non-empty, strictly ascending, and duplicate-free;
/// - exact partition of `all_stands` (every stand in exactly one unit, no unknown stands);
/// - exact 1-to-1 `UnitFormation` table;
/// - multi-stand units carry `OwnerLayer` or `MergeStands` (`SingleStand` → `KernelFormedUnion`);
/// - single-stand units carry `SingleStand` or `OwnerLayer`.
pub fn validate_units(
    units: &[HarvestUnit],
    formation: &[UnitFormation],
    all_stands: &[StandId],
) -> Result<(), UnitError> {
    let universe: BTreeSet<&str> = all_stands.iter().map(StandId::as_str).collect();
    let mut form_map = BTreeMap::<UnitId, Formation>::new();
    for row in formation {
        if form_map.insert(row.unit, row.source).is_some() {
            return Err(UnitError::DuplicateFormation { unit: row.unit });
        }
    }

    let mut assigned = BTreeSet::<&str>::new();
    for (idx, unit) in units.iter().enumerate() {
        let expected_id = UnitId(u32::try_from(idx).expect("unit count fits in u32"));
        if unit.id != expected_id {
            return Err(UnitError::NonCanonicalUnitIdOrder {
                expected: expected_id,
                found: unit.id,
            });
        }
        if unit.stands.is_empty() {
            return Err(UnitError::EmptyStands { unit: unit.id });
        }
        for pair in unit.stands.windows(2) {
            if pair[0].as_str().as_bytes() >= pair[1].as_str().as_bytes() {
                return Err(UnitError::UnsortedOrDuplicateStand {
                    unit: unit.id,
                    stand: pair[1].clone(),
                });
            }
        }
        if idx > 0 && cmp_stand_list(&units[idx - 1].stands, &unit.stands) != std::cmp::Ordering::Less {
            return Err(UnitError::UnsortedUnits { unit: unit.id });
        }
        let Some(src) = form_map.remove(&unit.id) else {
            return Err(UnitError::MissingFormation { unit: unit.id });
        };
        if unit.stands.len() > 1 {
            if matches!(src, Formation::SingleStand) {
                return Err(UnitError::KernelFormedUnion { unit: unit.id });
            }
        } else if matches!(src, Formation::MergeStands { .. }) {
            return Err(UnitError::InvalidSingleStandFormation { unit: unit.id });
        }
        for s in &unit.stands {
            if !universe.contains(s.as_str()) {
                return Err(UnitError::UnknownStand {
                    unit: unit.id,
                    stand: s.clone(),
                });
            }
            if !assigned.insert(s.as_str()) {
                return Err(UnitError::DuplicateStandAssignment { stand: s.clone() });
            }
        }
    }

    if let Some((&extra_id, _)) = form_map.iter().next() {
        return Err(UnitError::ExtraFormation { unit: extra_id });
    }

    for &s in &universe {
        if !assigned.contains(s) {
            return Err(UnitError::MissingStand {
                stand: StandId(s.to_owned()),
            });
        }
    }
    Ok(())
}

/// Exact integer `u128` `fragmented-unit` test (`INV-LB-3`, `B3D-WP-04-36`):
/// `true` iff `perimeter_mm² > bound * 100 * area_cm2` (strictly above).
///
/// Since `1 cm² = 100 mm²`, `P² / A_mm² = P² / (100 * A_cm²)`. A 30 m square has
/// `P = 120_000 mm`, `A = 9_000_000 cm²`, ratio `16`.
#[inline]
pub fn is_fragmented(perimeter_mm: u64, area_cm2: u64, bound: u32) -> bool {
    let p = u128::from(perimeter_mm);
    let lhs = p * p;
    let rhs = u128::from(bound) * 100u128 * u128::from(area_cm2);
    lhs > rhs
}

// ---------------------------------------------------------------------------
// 2. Opening kinds, TopologyEdition, adjacency, bearings, connectivity
// ---------------------------------------------------------------------------

/// Payload-free discriminant of [`OpeningKind`] in §12 declaration order (`B3D-WP-04-08`, `-39`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum KindTag {
    VerifiedClearcut,
    VerifiedPartialCut,
    VerifiedSalvage,
    NaturalDisturbance,
    LcmsFastLossInferred,
    LandfireDisturbanceInferred,
}

impl KindTag {
    pub const ALL_CAUSE: [Self; 4] = [
        Self::VerifiedClearcut,
        Self::VerifiedPartialCut,
        Self::VerifiedSalvage,
        Self::NaturalDisturbance,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::VerifiedClearcut => "VerifiedClearcut",
            Self::VerifiedPartialCut => "VerifiedPartialCut",
            Self::VerifiedSalvage => "VerifiedSalvage",
            Self::NaturalDisturbance => "NaturalDisturbance",
            Self::LcmsFastLossInferred => "LcmsFastLossInferred",
            Self::LandfireDisturbanceInferred => "LandfireDisturbanceInferred",
        }
    }
}

impl FromStr for KindTag {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "VerifiedClearcut" => Ok(Self::VerifiedClearcut),
            "VerifiedPartialCut" => Ok(Self::VerifiedPartialCut),
            "VerifiedSalvage" => Ok(Self::VerifiedSalvage),
            "NaturalDisturbance" => Ok(Self::NaturalDisturbance),
            "LcmsFastLossInferred" => Ok(Self::LcmsFastLossInferred),
            "LandfireDisturbanceInferred" => Ok(Self::LandfireDisturbanceInferred),
            _ => Err("unknown_kind_tag"),
        }
    }
}

impl OpeningKind {
    /// Return the payload-free [`KindTag`] matching this variant.
    #[inline]
    pub const fn tag(&self) -> KindTag {
        match self {
            Self::VerifiedClearcut => KindTag::VerifiedClearcut,
            Self::VerifiedPartialCut => KindTag::VerifiedPartialCut,
            Self::VerifiedSalvage => KindTag::VerifiedSalvage,
            Self::NaturalDisturbance { .. } => KindTag::NaturalDisturbance,
            Self::LcmsFastLossInferred => KindTag::LcmsFastLossInferred,
            Self::LandfireDisturbanceInferred => KindTag::LandfireDisturbanceInferred,
        }
    }
}

/// Returns `true` iff `kind` is one of the two remote-sensed inferred loss variants (`INV-LB-10`).
#[inline]
pub const fn is_inferred(kind: &OpeningKind) -> bool {
    matches!(
        kind,
        OpeningKind::LcmsFastLossInferred | OpeningKind::LandfireDisturbanceInferred
    )
}

/// Pure rule-edition topology specification built from an `FMT-LBSRC-1` `[[edition]]` row
/// (`BD-127`, `B3D-WP-04-10`, `-39`, `-69`, `-99`, `B3D-WP-15a-04`).
///
/// Carries only topology keys (`MaxOpening` limit and window live on §16 `SharedRow::MaxOpening`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TopologyEdition {
    pub id: RuleEditionId,
    pub gap_mm: u64,
    pub corner_contact: bool,
    pub counted: Option<Vec<KindTag>>,
    pub fragmented_bound: u32,
    pub min_positional_accuracy_mm: Option<u32>,
    pub cable_subgrid_m: Option<u16>,
}

fn ref218_edition(reason: &str) -> Refusal {
    let tok = sanitize_token(reason);
    Refusal::at(REF_218, format!("landbase.topology_edition.{tok}"))
        .expect("registered REF_218 with sanitized locator")
}

fn parse_toml_u64(raw: &str) -> Result<u64, &'static str> {
    let cleaned: String = raw.trim().chars().filter(|&c| c != '_').collect();
    if cleaned.is_empty() || !cleaned.bytes().all(|b| b.is_ascii_digit()) {
        return Err("expected_u64");
    }
    cleaned.parse::<u64>().map_err(|_| "u64_overflow")
}

fn parse_toml_kind_array(raw: &str) -> Result<Vec<KindTag>, &'static str> {
    let s = raw.trim();
    let Some(inner) = s.strip_prefix('[').and_then(|t| t.strip_suffix(']')) else {
        return Err("expected_array");
    };
    let inner = inner.trim();
    if inner.is_empty() {
        return Ok(Vec::new());
    }
    let inner = inner.strip_suffix(',').unwrap_or(inner).trim();
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for part in inner.split(',') {
        let p = part.trim();
        if p.is_empty() {
            return Err("empty_array_element");
        }
        let name = parse_toml_string(p)?;
        let tag = KindTag::from_str(&name)?;
        if !seen.insert(tag) {
            return Err("duplicate_kind_tag");
        }
        out.push(tag);
    }
    Ok(out)
}

impl TopologyEdition {
    /// M0 Sim-only Assumed wedge edition (`wedge-txla-assumed-v1`, `B3D-WP-04-10`).
    /// No compliance claim; inferred openings are `Indeterminate` and block with `136`.
    pub fn wedge_txla_assumed_v1() -> Self {
        Self {
            id: RuleEditionId(WEDGE_EDITION_ID.to_owned()),
            gap_mm: 91_440,
            corner_contact: true,
            counted: Some(vec![KindTag::VerifiedClearcut, KindTag::VerifiedSalvage]),
            fragmented_bound: DEFAULT_FRAGMENTED_BOUND,
            min_positional_accuracy_mm: None,
            cable_subgrid_m: None,
        }
    }

    /// FS-2 Oregon coast Sim-only Assumed edition (`fs2-or-coast-assumed-v1`).
    pub fn fs2_or_coast_assumed_v1() -> Self {
        Self {
            id: RuleEditionId("fs2-or-coast-assumed-v1".to_owned()),
            gap_mm: 91_440,
            corner_contact: true,
            counted: Some(vec![KindTag::VerifiedClearcut, KindTag::VerifiedSalvage]),
            fragmented_bound: DEFAULT_FRAGMENTED_BOUND,
            min_positional_accuracy_mm: None,
            cable_subgrid_m: Some(10),
        }
    }

    /// FS-2 BC Crown Sim-only Assumed edition (`fs2-bc-crown-assumed-v1`).
    pub fn fs2_bc_crown_assumed_v1() -> Self {
        Self {
            id: RuleEditionId("fs2-bc-crown-assumed-v1".to_owned()),
            gap_mm: 100_000,
            corner_contact: true,
            counted: Some(vec![
                KindTag::VerifiedClearcut,
                KindTag::VerifiedSalvage,
                KindTag::NaturalDisturbance,
            ]),
            fragmented_bound: DEFAULT_FRAGMENTED_BOUND,
            min_positional_accuracy_mm: None,
            cable_subgrid_m: Some(10),
        }
    }

    /// Parse a single `FMT-LBSRC-1` `[[edition]]` TOML table (`B3D-WP-04-39`, `-99`,
    /// `B3D-WP-15a-04`). Refuses `FFOREST-REF-218` (exit 8) on any unknown key (including
    /// `MaxOpening` / `limit` / `window_y`), missing required key, duplicate key, or mistyped value.
    pub fn parse_toml_row(bytes: &[u8]) -> Result<Self, Refusal> {
        let text = std::str::from_utf8(bytes).map_err(|_| ref218_edition("invalid_utf8"))?;
        let mut saw_header = false;
        let mut id: Option<String> = None;
        let mut gap_mm: Option<u64> = None;
        let mut corner_contact: Option<bool> = None;
        let mut counted: Option<Vec<KindTag>> = None;
        let mut fragmented_bound: Option<u32> = None;
        let mut min_pos: Option<u32> = None;
        let mut cable_subgrid_m: Option<u16> = None;

        for raw_line in text.lines() {
            let line = strip_toml_comment(raw_line)
                .map_err(ref218_edition)?
                .trim();
            if line.is_empty() {
                continue;
            }
            if line == "[[edition]]" {
                if saw_header {
                    return Err(ref218_edition("multiple_edition_rows"));
                }
                saw_header = true;
                continue;
            }
            if line.starts_with('[') {
                return Err(ref218_edition("unexpected_table_header"));
            }
            if !saw_header {
                return Err(ref218_edition("key_outside_edition"));
            }
            let Some((raw_k, raw_v)) = line.split_once('=') else {
                return Err(ref218_edition("missing_equals"));
            };
            match raw_k.trim() {
                "id" => {
                    if id.is_some() {
                        return Err(ref218_edition("duplicate_id"));
                    }
                    let s = parse_toml_string(raw_v).map_err(ref218_edition)?;
                    if !valid_key(&s) {
                        return Err(ref218_edition("invalid_id"));
                    }
                    id = Some(s);
                }
                "gap_mm" => {
                    if gap_mm.is_some() {
                        return Err(ref218_edition("duplicate_gap_mm"));
                    }
                    gap_mm = Some(parse_toml_u64(raw_v).map_err(ref218_edition)?);
                }
                "corner_contact" => {
                    if corner_contact.is_some() {
                        return Err(ref218_edition("duplicate_corner_contact"));
                    }
                    corner_contact = Some(parse_toml_bool(raw_v).map_err(ref218_edition)?);
                }
                "counted" => {
                    if counted.is_some() {
                        return Err(ref218_edition("duplicate_counted"));
                    }
                    counted = Some(parse_toml_kind_array(raw_v).map_err(ref218_edition)?);
                }
                "fragmented_bound" => {
                    if fragmented_bound.is_some() {
                        return Err(ref218_edition("duplicate_fragmented_bound"));
                    }
                    let v = parse_toml_u64(raw_v).map_err(ref218_edition)?;
                    fragmented_bound = Some(
                        u32::try_from(v).map_err(|_| ref218_edition("fragmented_bound_overflow"))?,
                    );
                }
                "min_positional_accuracy_mm" => {
                    if min_pos.is_some() {
                        return Err(ref218_edition("duplicate_min_positional_accuracy_mm"));
                    }
                    let v = parse_toml_u64(raw_v).map_err(ref218_edition)?;
                    min_pos = Some(
                        u32::try_from(v)
                            .map_err(|_| ref218_edition("min_positional_accuracy_overflow"))?,
                    );
                }
                "cable_subgrid_m" => {
                    if cable_subgrid_m.is_some() {
                        return Err(ref218_edition("duplicate_cable_subgrid_m"));
                    }
                    let v = parse_toml_u64(raw_v).map_err(ref218_edition)?;
                    let m = u16::try_from(v)
                        .map_err(|_| ref218_edition("cable_subgrid_m_overflow"))?;
                    if m == 0 {
                        return Err(ref218_edition("cable_subgrid_m_zero"));
                    }
                    cable_subgrid_m = Some(m);
                }
                _ => return Err(ref218_edition("unknown_key")),
            }
        }
        if !saw_header {
            return Err(ref218_edition("missing_edition_header"));
        }
        Ok(Self {
            id: RuleEditionId(id.ok_or_else(|| ref218_edition("missing_id"))?),
            gap_mm: gap_mm.ok_or_else(|| ref218_edition("missing_gap_mm"))?,
            corner_contact: corner_contact
                .ok_or_else(|| ref218_edition("missing_corner_contact"))?,
            counted,
            fragmented_bound: fragmented_bound
                .ok_or_else(|| ref218_edition("missing_fragmented_bound"))?,
            min_positional_accuracy_mm: min_pos,
            cable_subgrid_m,
        })
    }
}

/// Evaluate whether an adjacency / face-incidence pair is adjacent under `e` (`B3D-WP-04-39`).
///
/// Three mutually exclusive contact regimes:
/// - shared edge (`shared_edge_mm > 0`): always `true`;
/// - corner-only touch (`shared_edge_mm == 0 && corner_contact`): `e.corner_contact` (so a
///   vertex-touch pair `(0, true, 0)` is **not** adjacent when `e.corner_contact == false`);
/// - disjoint gap (`shared_edge_mm == 0 && !corner_contact`): `gap_mm <= e.gap_mm` (inclusive).
#[inline]
pub fn adjacent_under(
    e: &TopologyEdition,
    shared_edge_mm: u64,
    corner_contact: bool,
    gap_mm: u64,
) -> bool {
    if shared_edge_mm > 0 {
        true
    } else if corner_contact {
        e.corner_contact
    } else {
        gap_mm <= e.gap_mm
    }
}

/// Topology / face-refinement / opening-evidence validation error (`BD-127`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TopologyError {
    NoConvergence { tile: TileId },
    TooFewChildren { parent: FaceId, count: usize },
    DuplicateChild { parent: FaceId, child: FaceId },
    ChildEqualsParent { parent: FaceId },
    ChildWrongCell { parent: FaceId, child: FaceId },
    AreaMismatch {
        parent: FaceId,
        parent_area_cm2: u64,
        children_area_cm2: u64,
    },
    RefineParentMismatch { op_face: FaceId, map_parent: FaceId },
    ExpectedRefineFaceOp,
    MissingStage8Receipt,
    MissingOpeningEvidence { unit: UnitRef, digest: Digest32 },
}

impl fmt::Display for TopologyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "topology error: {self:?}")
    }
}

impl std::error::Error for TopologyError {}

/// Convert a compiled grid bearing (`10⁻⁴` deg clockwise from grid north) in `tile` into a
/// true-north decidegree bearing (`0..=3599`) using `manifest.convergence` (`true = grid - c`,
/// rounded half-to-even, reduced mod `3600`; `BD-127`, `B3D-WP-04-36`).
pub fn true_bearing_ddeg(
    grid_bearing_e4: i64,
    tile: &TileId,
    manifest: &LandbaseManifest,
) -> Result<u16, TopologyError> {
    let Some(&(_, conv_e4)) = manifest.convergence.iter().find(|(t, _)| t == tile) else {
        return Err(TopologyError::NoConvergence { tile: *tile });
    };
    let raw = i128::from(grid_bearing_e4) - i128::from(conv_e4);
    let q = raw.div_euclid(1_000);
    let r = raw.rem_euclid(1_000);
    let rounded = if r < 500 {
        q
    } else if r > 500 {
        q + 1
    } else if (q & 1) == 0 {
        q
    } else {
        q + 1
    };
    Ok(rounded.rem_euclid(3_600) as u16)
}

/// Connected components of `active` faces over `incidence` rows belonging to `e.id` whose contact
/// satisfies [`adjacent_under`] (`BD-127`, `FS-01`, `GATE-SCHED-CHECK-01`).
///
/// Components are returned sorted by their smallest [`FaceId`], with each face's area summed once.
pub fn opening_components(
    active: &BTreeSet<FaceId>,
    incidence: &[FaceIncidence],
    e: &TopologyEdition,
    face_area_cm2: &impl Fn(FaceId) -> u64,
) -> Vec<(BTreeSet<FaceId>, u64)> {
    if active.is_empty() {
        return Vec::new();
    }
    let faces: Vec<FaceId> = active.iter().copied().collect();
    let idx_of: BTreeMap<FaceId, usize> = faces
        .iter()
        .enumerate()
        .map(|(i, &f)| (f, i))
        .collect();
    let mut parent: Vec<usize> = (0..faces.len()).collect();

    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }

    for inc in incidence {
        if inc.edition != e.id {
            continue;
        }
        if !adjacent_under(e, inc.shared_edge_mm, inc.corner_contact, inc.gap_mm) {
            continue;
        }
        let (Some(&ia), Some(&ib)) = (idx_of.get(&inc.a), idx_of.get(&inc.b)) else {
            continue;
        };
        let ra = find(&mut parent, ia);
        let rb = find(&mut parent, ib);
        if ra != rb {
            if ra < rb {
                parent[rb] = ra;
            } else {
                parent[ra] = rb;
            }
        }
    }

    let mut groups = BTreeMap::<usize, (BTreeSet<FaceId>, u64)>::new();
    for (i, &face) in faces.iter().enumerate() {
        let root = find(&mut parent, i);
        let entry = groups.entry(root).or_insert_with(|| (BTreeSet::new(), 0));
        if entry.0.insert(face) {
            entry.1 = entry
                .1
                .checked_add(face_area_cm2(face))
                .expect("component union cm² fits in u64");
        }
    }
    let mut out: Vec<(BTreeSet<FaceId>, u64)> = groups.into_values().collect();
    out.sort_by_key(|(set, _)| *set.iter().next().expect("non-empty component"));
    out
}

// ---------------------------------------------------------------------------
// 3. Opening history rules (INV-LB-10, OPEN-LB-7, B3D-WP-04-39/-48/-68/-106)
// ---------------------------------------------------------------------------

/// Ephemeral rule-evaluation result for whether an [`OpeningKind`] counts under a
/// [`TopologyEdition`]. Never stored in `FMT-LB-1` (`B3D-WP-04-39 (5)`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Counted {
    Counted,
    NotCounted,
    Indeterminate,
}

/// Evaluate whether `kind` counts toward an opening rule under `e` (`OPEN-LB-7`, `INV-LB-10`,
/// `B3D-WP-04-39 (3)`).
///
/// - `e.counted == None` → `Counted` for every kind (`OPEN-LB-7`).
/// - Verified / natural kinds: `Counted` iff listed, else `NotCounted`.
/// - Inferred kinds: `Counted` iff that inferred tag is listed OR all four cause kinds
///   (`VerifiedClearcut`, `VerifiedPartialCut`, `VerifiedSalvage`, `NaturalDisturbance`) are
///   listed; `NotCounted` iff zero of the four cause kinds are listed; otherwise `Indeterminate`
///   (callers must block via `refuse_136(lb, unit, UnknownCause::InferredUnderHarvestOnly)`).
pub fn counts(e: &TopologyEdition, kind: &OpeningKind) -> Counted {
    let Some(list) = e.counted.as_deref() else {
        return Counted::Counted;
    };
    let tag = kind.tag();
    if !is_inferred(kind) {
        return if list.contains(&tag) {
            Counted::Counted
        } else {
            Counted::NotCounted
        };
    }
    if list.contains(&tag) {
        return Counted::Counted;
    }
    let cause_hits = KindTag::ALL_CAUSE
        .iter()
        .filter(|c| list.contains(c))
        .count();
    match cause_hits {
        4 => Counted::Counted,
        0 => Counted::NotCounted,
        _ => Counted::Indeterminate,
    }
}

/// `FMT-LBSRC-1` source role referenced by stage-8 opening receipts (`B3D-WP-04-39 (4)`, `-48`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SourceRole {
    OpeningOwner,
    OpeningHarvestNotice,
    OpeningLcms,
    OpeningLandfire,
    Other(String),
}

impl SourceRole {
    pub fn as_str(&self) -> &str {
        match self {
            Self::OpeningOwner => "opening_owner",
            Self::OpeningHarvestNotice => "opening_harvest_notice",
            Self::OpeningLcms => "opening_lcms",
            Self::OpeningLandfire => "opening_landfire",
            Self::Other(s) => s.as_str(),
        }
    }

    pub fn from_role_str(s: &str) -> Self {
        match s {
            "opening_owner" => Self::OpeningOwner,
            "opening_harvest_notice" => Self::OpeningHarvestNotice,
            "opening_lcms" => Self::OpeningLcms,
            "opening_landfire" => Self::OpeningLandfire,
            other => Self::Other(other.to_owned()),
        }
    }
}

/// Decision returned by [`reclassify_check`] for `AmendOp::ReclassifyOpening` (`INV-LB-10`,
/// `B3D-WP-04-39 (4)`, `-48`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReclassifyCheck {
    Allowed,
    NeedsOwnerEvidence,
    InferredTarget,
}

/// Gate `AmendOp::ReclassifyOpening` transitions on target kind and evidence source role
/// (`B3D-WP-04-39 (4)`, `-48`):
/// - target `*Inferred` is always `InferredTarget` (`BD-140` raises `218`);
/// - target `Verified*` or `NaturalDisturbance` is `Allowed` iff `evidence_role` is
///   `Some(OpeningOwner | OpeningHarvestNotice)`, else `NeedsOwnerEvidence` (`BD-140` raises `256`).
pub fn reclassify_check(to: &OpeningKind, evidence_role: Option<SourceRole>) -> ReclassifyCheck {
    if is_inferred(to) {
        return ReclassifyCheck::InferredTarget;
    }
    match evidence_role {
        Some(SourceRole::OpeningOwner | SourceRole::OpeningHarvestNotice) => {
            ReclassifyCheck::Allowed
        }
        _ => ReclassifyCheck::NeedsOwnerEvidence,
    }
}

/// Opening date source before end-of-period conversion (`B3D-WP-04-68`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DateSource {
    /// LCMS annual loss year `y` → `y+1`-01-01T00:00:00Z.
    LcmsYear(i32),
    /// LANDFIRE fiscal year `y` → `y`-10-01T00:00:00Z.
    LandfireFiscalYear(i32),
    /// Dated owner record → `year-month-day`T00:00:00Z.
    OwnerDate { year: i32, month: u8, day: u8 },
}

/// Fallible version of [`opened_at_from`].
pub fn try_opened_at_from(src: DateSource) -> Option<ForestTime> {
    let date = match src {
        DateSource::LcmsYear(y) => CivilDate::new(y.checked_add(1)?, 1, 1).ok()?,
        DateSource::LandfireFiscalYear(y) => CivilDate::new(y, 10, 1).ok()?,
        DateSource::OwnerDate { year, month, day } => CivilDate::new(year, month, day).ok()?,
    };
    ForestTime::from_civil(date, 0)
}

/// Convert a disturbance period or owner date into canonical end-of-period UTC `ForestTime`
/// (`B3D-WP-04-68`).
///
/// # Panics
/// Panics only if `src` names an invalid civil calendar date or overflows `ForestTime`.
pub fn opened_at_from(src: DateSource) -> ForestTime {
    try_opened_at_from(src).expect("valid DateSource calendar date within ForestTime range")
}

/// Exclude records with `Known::Is(t)` at or after `horizon_start` from a base compile, returning
/// `(kept, excluded_count)` (`B3D-WP-04-68`). Undated (`Known::Unknown(_)`) records are retained.
pub fn filter_pre_horizon(
    records: Vec<OpeningRecord>,
    horizon_start: ForestTime,
) -> (Vec<OpeningRecord>, u64) {
    let mut kept = Vec::with_capacity(records.len());
    let mut excluded: u64 = 0;
    for rec in records {
        match rec.opened_at {
            Known::Is(t) if t >= horizon_start => excluded += 1,
            _ => kept.push(rec),
        }
    }
    (kept, excluded)
}

/// Compute a unit's `knownness.topology` tag from whether stage 7 compiled adjacency and whether
/// the underlying source's `positional_accuracy_mm` meets `min_positional_accuracy_mm`
/// (`B3D-WP-04-27`, `-69`, `-104`).
pub fn topology_knownness_for_source(
    compiled: bool,
    source_positional_accuracy_mm: Option<u32>,
    min_positional_accuracy_mm: Option<u32>,
) -> Known<()> {
    if !compiled {
        return Known::Unknown(UnknownWhy::NoEvidence);
    }
    if let Some(min_mm) = min_positional_accuracy_mm
        && !source_positional_accuracy_mm.is_some_and(|acc| acc <= min_mm)
    {
        return Known::Unknown(UnknownWhy::NoEvidence);
    }
    Known::Is(())
}

/// Build one `ExactFaces` [`FootprintRow`] per [`StandId`] having positive-area atoms, keyed by
/// its canonical `FMT-LB-1/footprint-atoms` digest (`BD-127`, `B3D-WP-04-24`, `-106`).
pub fn stand_footprints(
    atoms: &[CoverageAtom],
    dict_stand: &[Vec<StandId>],
) -> Vec<(StandId, FootprintRow)> {
    let mut by_stand = BTreeMap::<StandId, (Vec<(CellId, u16)>, Vec<FaceId>)>::new();
    for atom in atoms {
        if atom.area_cm2 == 0 {
            continue;
        }
        let Some(stands) = dict_stand.get(atom.slots[0] as usize) else {
            continue;
        };
        if stands.is_empty() {
            continue;
        }
        let Ok(face) = FaceId::new(atom.cell, atom.idx) else {
            continue;
        };
        for s in stands {
            let entry = by_stand.entry(s.clone()).or_default();
            entry.0.push((atom.cell, atom.idx));
            entry.1.push(face);
        }
    }
    by_stand
        .into_iter()
        .map(|(s, (keys, faces))| (s, FootprintRow::exact(keys, faces)))
        .collect()
}

/// Check that every [`OpeningRecord`]'s `evidence.digest` resolves to a digest recorded in the
/// stage-8 (`openings`) receipt (`inputs` or `outputs` values; `BD-127`).
pub fn validate_opening_evidence(
    openings: &[OpeningRecord],
    receipts: &[StageReceipt],
) -> Result<(), TopologyError> {
    if openings.is_empty() {
        return Ok(());
    }
    let Some(stage8) = receipts.iter().find(|r| r.stage == 8) else {
        return Err(TopologyError::MissingStage8Receipt);
    };
    let mut known = BTreeSet::<Digest32>::new();
    for &d in &stage8.inputs {
        known.insert(d);
    }
    for (_, d) in &stage8.outputs {
        known.insert(*d);
    }
    for rec in openings {
        if !known.contains(&rec.evidence.digest) {
            return Err(TopologyError::MissingOpeningEvidence {
                unit: rec.unit.clone(),
                digest: rec.evidence.digest,
            });
        }
    }
    Ok(())
}

/// Validate an [`AmendmentFaceMap`] emitted by `AmendOp::RefineFace` (`BD-127`, `FS-01`,
/// `INV-LB-1`, `B3D-WP-04-23`).
///
/// Requires:
/// - at least 2 children;
/// - all children distinct and none equal to `map.parent`;
/// - every child in the exact same `(tile, row, col)` cell as `map.parent`;
/// - integer cm² sum of child areas equals `parent_area_cm2`.
pub fn validate_face_map(
    map: &AmendmentFaceMap,
    parent_area_cm2: u64,
    child_area_cm2: &impl Fn(FaceId) -> u64,
) -> Result<(), TopologyError> {
    if map.children.len() < 2 {
        return Err(TopologyError::TooFewChildren {
            parent: map.parent,
            count: map.children.len(),
        });
    }
    let (parent_cell, _) = map.parent.key();
    let mut seen = BTreeSet::<FaceId>::new();
    let mut sum: u64 = 0;
    for &child in &map.children {
        if child == map.parent {
            return Err(TopologyError::ChildEqualsParent { parent: map.parent });
        }
        if !seen.insert(child) {
            return Err(TopologyError::DuplicateChild {
                parent: map.parent,
                child,
            });
        }
        let (child_cell, _) = child.key();
        if child_cell != parent_cell {
            return Err(TopologyError::ChildWrongCell {
                parent: map.parent,
                child,
            });
        }
        sum = sum
            .checked_add(child_area_cm2(child))
            .ok_or(TopologyError::AreaMismatch {
                parent: map.parent,
                parent_area_cm2,
                children_area_cm2: u64::MAX,
            })?;
    }
    if sum != parent_area_cm2 {
        return Err(TopologyError::AreaMismatch {
            parent: map.parent,
            parent_area_cm2,
            children_area_cm2: sum,
        });
    }
    Ok(())
}

/// Validate an [`AmendOp::RefineFace`] op including `map.parent == face` (`BD-127`).
pub fn validate_refine_face_op(
    op: &AmendOp,
    parent_area_cm2: u64,
    child_area_cm2: &impl Fn(FaceId) -> u64,
) -> Result<(), TopologyError> {
    let AmendOp::RefineFace { face, map, .. } = op else {
        return Err(TopologyError::ExpectedRefineFaceOp);
    };
    if map.parent != *face {
        return Err(TopologyError::RefineParentMismatch {
            op_face: *face,
            map_parent: map.parent,
        });
    }
    validate_face_map(map, parent_area_cm2, child_area_cm2)
}
