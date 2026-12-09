//! Area-weighted terrain summaries over conserved Landbase faces (§13.4, `BD-123`, `BD-126`).
mod trig;

use crate::coverage::Coverage;
use crate::manifest::LandbaseTypeError;
use crate::{CoverageIndex, UnitRef};
use fforest_core::data_contract::{EcoUnitCode, FvsSnEcoUnit, TerrainThresholds};
use fforest_core::ids::{CellId, Digest32, PersonId, StandId, TileId, WorldKind, valid_key};
use fforest_core::refusal::{REF_218, Refusal, RefusalCode};
use fforest_core::time::CivilDate;
use fforest_core::units::{EvidenceClass, Known, Ratio, UnknownWhy};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Caller-admitted terrain for one analysis cell. Slope is rise/run × 1,000.
/// The resolution describes the source actually used for that cell.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CellSlope {
    pub slope_permille: u16,
    pub source: TerrainSource,
}

/// DEM sources for the M0 grid.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TerrainSource {
    Dem30,
    Dem10Sparse,
    NativeFine { res_dm: u16 },
}

impl TerrainSource {
    // The second field breaks ties consistently when two source kinds claim
    // the same native spacing. Do not treat an unspecified spacing as fine.
    fn spacing(self) -> (u16, u8) {
        match self {
            Self::Dem30 => (300, 2),
            Self::Dem10Sparse => (100, 1),
            Self::NativeFine { res_dm: 0 } => (u16::MAX, 0),
            Self::NativeFine { res_dm } => (res_dm, 0),
        }
    }

    pub(crate) fn meets_subgrid(self, need_m: u16) -> bool {
        match self {
            Self::Dem30 => false,
            Self::Dem10Sparse => need_m >= 10,
            Self::NativeFine { res_dm } => {
                res_dm > 0 && u32::from(res_dm) <= u32::from(need_m) * 10
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TerrainClass {
    Ground,
    GroundSteep,
    CableCandidate,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TerrainProfile {
    pub slope_p50_permille: u16,
    pub slope_p90_permille: u16,
    pub source: TerrainSource,
}

pub const SIM_THRESHOLDS: [u16; 3] = [350, 500, 700];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TerrainRead {
    Class(TerrainClass),
    Indeterminate,
}

fn slope_class(p90: u16, [ground, steep, cable]: [u16; 3]) -> TerrainClass {
    if p90 <= ground {
        TerrainClass::Ground
    } else if p90 <= steep {
        TerrainClass::GroundSteep
    } else if p90 <= cable {
        TerrainClass::CableCandidate
    } else {
        TerrainClass::Unknown
    }
}

impl TerrainProfile {
    /// Nominal storage class for the M0 Sim default. Use the decision-time
    /// read for scheduling, where thresholds and their error band matter.
    pub fn nominal_sim_class(&self) -> TerrainClass {
        slope_class(self.slope_p90_permille, SIM_THRESHOLDS)
    }
}

pub(crate) fn valid_bounds(
    world: &WorldKind,
    approved: Option<&TerrainThresholds>,
) -> Option<[u16; 3]> {
    match approved {
        Some(t)
            if !t.region.trim().is_empty()
                && !t.edition.trim().is_empty()
                && t.max_slope_permille
                    .windows(2)
                    .all(|pair| pair[0] < pair[1]) =>
        {
            Some(t.max_slope_permille)
        }
        None if matches!(world, WorldKind::Sim { .. }) => Some(SIM_THRESHOLDS),
        _ => None,
    }
}

/// Returns `true` iff a unit's compiled terrain source and manifest subgrid spacing satisfy a
/// rule edition's required subgrid resolution `need_m` (in metres; `B3D-WP-04-29`, `B3D-WP-15a-04`).
///
/// `Dem10Sparse` satisfies `need_m >= 10`; `NativeFine { res_dm }` satisfies `0 < res_dm <= need_m * 10`.
pub fn unit_meets_subgrid(
    manifest_subgrid_m: Option<u16>,
    source: TerrainSource,
    need_m: u16,
) -> bool {
    need_m > 0 && manifest_subgrid_m == Some(need_m) && source.meets_subgrid(need_m)
}

/// Construct a deterministic `FFOREST-REF-138` (`TerrainSubgridMissing`, exit 3) refusal for
/// `unit`, naming every unique sorted missing `TileId` (`BD-123`, `B3D-WP-04-28`, `-29`).
pub fn refuse_138(
    lb: &crate::manifest::Landbase,
    unit: &UnitRef,
    tiles: &[TileId],
) -> fforest_core::refusal::Refusal {
    let mut unique = BTreeSet::new();
    for &t in tiles {
        unique.insert((t.y, t.x));
    }
    let tile_seg = if unique.is_empty() {
        "none".to_owned()
    } else {
        unique
            .into_iter()
            .map(|(y, x)| format!("{y},{x}"))
            .collect::<Vec<_>>()
            .join(";")
    };
    let u_tok = crate::manifest::sanitize_token(&crate::manifest::unit_ref_label(unit));
    let loc = format!("landbase.138/{}/{u_tok}/tiles={tile_seg}", lb.id().0.to_hex());
    fforest_core::refusal::Refusal::at(fforest_core::refusal::REF_138, loc)
        .expect("registered REF_138 with sanitized landbase.138 locator")
}

fn classify(
    p90: Known<u16>,
    err_permille: u16,
    world: &WorldKind,
    approved: Option<&TerrainThresholds>,
) -> Known<TerrainRead> {
    let Known::Is(p90) = p90 else {
        return Known::Unknown(UnknownWhy::NoEvidence);
    };
    let Some(bounds) = valid_bounds(world, approved) else {
        return Known::Unknown(UnknownWhy::NoEvidence);
    };
    let nominal = slope_class(p90, bounds);
    if nominal != TerrainClass::Unknown && bounds.iter().any(|&b| p90.abs_diff(b) <= err_permille) {
        Known::Is(TerrainRead::Indeterminate)
    } else {
        Known::Is(TerrainRead::Class(nominal))
    }
}

/// Classify an area-weighted p90 with an admitted slope-error bound, in ‰.
/// Approval and geographic applicability of the supplied edition are upstream.
pub fn terrain_class(
    p90: Known<u16>,
    err_permille: u16,
    world: &WorldKind,
    approved: Option<&TerrainThresholds>,
) -> Known<TerrainRead> {
    match classify(p90, err_permille, world, approved) {
        Known::Is(TerrainRead::Class(TerrainClass::Unknown)) => {
            Known::Unknown(UnknownWhy::NoEvidence)
        }
        read => read,
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TerrainBlock {
    MissingEvidence,
    Indeterminate,
    MissingSubgrid { tiles: Vec<TileId> },
}

impl TerrainBlock {
    pub fn code(&self) -> RefusalCode {
        match self {
            Self::MissingEvidence | Self::Indeterminate => RefusalCode(136),
            Self::MissingSubgrid { .. } => RefusalCode(138),
        }
    }
}

/// Inputs from the manifest and the applicable operation edition.
#[derive(Clone, Copy, Debug)]
pub struct TerrainRule<'a> {
    pub world: &'a WorldKind,
    pub approved: Option<&'a TerrainThresholds>,
    pub slope_err_permille: u16,
    pub manifest_subgrid_m: Option<u16>,
    pub cable_subgrid_m: Option<u16>,
}

impl CoverageIndex<'_> {
    /// Read a stand or the coverage union of a harvest unit's stands. A known
    /// slope above the edition's ceiling gives TerrainClass::Unknown so the
    /// scheduler can distinguish an over-ceiling unit from missing evidence.
    pub fn require_terrain_class(
        &self,
        units: &[UnitRef],
        mut lookup: impl FnMut(CellId) -> Known<CellSlope>,
        rule: TerrainRule<'_>,
    ) -> Result<TerrainClass, TerrainBlock> {
        let mut missing_tiles = BTreeSet::new();
        let profile = self.terrain_profile(units, |cell| {
            let slope = lookup(cell);
            if let (Known::Is(s), Some(need)) = (&slope, rule.cable_subgrid_m)
                && (need == 0
                    || rule.manifest_subgrid_m != Some(need)
                    || !s.source.meets_subgrid(need))
            {
                missing_tiles.insert(cell.tile);
            }
            slope
        });
        let Known::Is(profile) = profile else {
            return Err(TerrainBlock::MissingEvidence);
        };
        match classify(
            Known::Is(profile.slope_p90_permille),
            rule.slope_err_permille,
            rule.world,
            rule.approved,
        ) {
            Known::Unknown(_) => Err(TerrainBlock::MissingEvidence),
            Known::Is(TerrainRead::Indeterminate) => Err(TerrainBlock::Indeterminate),
            Known::Is(TerrainRead::Class(TerrainClass::CableCandidate))
                if !missing_tiles.is_empty() =>
            {
                Err(TerrainBlock::MissingSubgrid {
                    tiles: missing_tiles.into_iter().collect(),
                })
            }
            Known::Is(TerrainRead::Class(class)) => Ok(class),
        }
    }
}

impl CoverageIndex<'_> {
    /// Compute a stand, SMZ or harvest-unit profile. For a harvest unit pass
    /// its stands together. Their covered faces form one area union before
    /// the quantiles are evaluated.
    pub fn terrain_profile(
        &self,
        units: &[UnitRef],
        mut lookup: impl FnMut(CellId) -> Known<CellSlope>,
    ) -> Known<TerrainProfile> {
        let cells = match self.union_coverage(units) {
            Known::Is(cells) if !cells.is_empty() => cells,
            Known::Is(_) => return Known::Unknown(UnknownWhy::NoEvidence),
            Known::Unknown(why) => return Known::Unknown(why),
        };
        let mut weights = BTreeMap::<u16, u128>::new();
        let mut total = 0_u128;
        let mut source: Option<TerrainSource> = None;
        for covered in cells {
            let slope = match lookup(covered.cell) {
                Known::Is(slope) => slope,
                Known::Unknown(why) => return Known::Unknown(why),
            };
            if source.is_none_or(|coarsest| slope.source.spacing() > coarsest.spacing()) {
                source = Some(slope.source);
            }
            let area = u128::from(covered.area_cm2);
            *weights.entry(slope.slope_permille).or_default() += area;
            total += area;
        }
        // Ties by CellId all return the same slope: summing an entire tie
        // group gives the same nearest rank without sorting its cells again.
        let median_rank = total.div_ceil(2);
        let upper_rank = (9 * total).div_ceil(10);
        let mut cumulative = 0;
        let mut median = None;
        for (slope, area) in weights {
            cumulative += area;
            if cumulative >= median_rank {
                median.get_or_insert(slope);
            }
            if cumulative >= upper_rank {
                return Known::Is(TerrainProfile {
                    slope_p50_permille: median.expect("positive median rank is at most p90 rank"),
                    slope_p90_permille: slope,
                    source: source.expect("positive area has a terrain source"),
                });
            }
        }
        unreachable!("positive cell weights sum to the final rank")
    }
}

/// Per-process native resolution certificate (`FS-02`, §13.4).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolutionCertificate {
    pub process: String,
    pub source_product: String,
    pub native_support_dm: u16,
    pub analysis_cell_m: u16,
    pub positional_err_mm: u32,
    pub aggregation_err: Ratio,
    pub decision_sensitive: bool,
}

/// Per-cell compiled terrain record (§13.4).
///
/// Flat cells (`slope_permille == 0`) carry `aspect_ddeg == None`; sloped cells
/// (`slope_permille > 0`) carry `aspect_ddeg == Some(a)` with `a < 3600` decidegrees.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CellTerrain {
    pub cell: CellId,
    pub elev_dm: i32,
    pub slope_permille: u16,
    pub aspect_ddeg: Option<u16>,
}

impl CellTerrain {
    pub fn new(
        cell: CellId,
        elev_dm: i32,
        slope_permille: u16,
        aspect_ddeg: Option<u16>,
    ) -> Result<Self, LandbaseTypeError> {
        match (slope_permille, aspect_ddeg) {
            (0, None) => Ok(Self {
                cell,
                elev_dm,
                slope_permille,
                aspect_ddeg,
            }),
            (0, Some(a)) => Err(LandbaseTypeError::FlatCellHasAspect(a)),
            (s, None) => Err(LandbaseTypeError::SlopedCellMissingAspect(s)),
            (_, Some(a)) if a >= 3600 => Err(LandbaseTypeError::AngleOutOfRange(a)),
            (_, Some(_)) => Ok(Self {
                cell,
                elev_dm,
                slope_permille,
                aspect_ddeg,
            }),
        }
    }
}

/// Per-unit compiled terrain summary (§13.4). Never implements `Default` (`INV-LB-7`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnitTerrain {
    pub unit: UnitRef,
    pub slope_p50_permille: u16,
    pub slope_p90_permille: u16,
    pub class: TerrainClass,
    pub source: TerrainSource,
}

/// Area-weighted stand site inputs consumed by growth families (§13.4, §14, `ADR-LB-04`).
///
/// Carries sine/cosine slope-aspect components (never a scalar mean aspect) and the raw
/// ECOMAP07 subsection symbol (`Known<EcoUnitCode>`, `B3D-WP-04-03`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StandSite {
    pub stand: StandId,
    pub slope_permille: u16,
    pub slope_cos_aspect_permille: i16,
    pub slope_sin_aspect_permille: i16,
    pub aspect_ddeg: Option<u16>,
    pub eco_unit: Known<EcoUnitCode>,
    pub elev_dm: i32,
}

// ---------------------------------------------------------------------------
// BD-126: Pure libm-free StandSite, UnitTerrain, HarvestUnit terrain & OPEN-LB-6 crosswalk
// ---------------------------------------------------------------------------

/// Maximum representable cell slope in permille (`i16::MAX`, ~88.3°; `BD-126`).
pub const MAX_SITE_SLOPE_PERMILLE: u16 = i16::MAX as u16;
/// Pinned FVS-SN revision suffix required in `registries/ecounit_crosswalk.toml` (`B3D-WP-04-96`).
pub const ECO_CROSSWALK_FVS_REV: &str = "5315d09e";
/// Inclusive first Fortran line of `sn/dgf.f` eco-unit table (`B3D-WP-04-96`).
pub const ECO_CROSSWALK_MIN_LINE: u32 = 1039;
/// Inclusive last Fortran line of `sn/dgf.f` eco-unit table (`B3D-WP-04-96`).
pub const ECO_CROSSWALK_MAX_LINE: u32 = 1112;
/// Key prefix for recording the optional synthetic-only `Assumed` FVS-SN eco-unit default inside
/// a stage-8 (`openings`) `StageReceipt.outputs` entry (`B3D-WP-04-33`, `BD-132`).
pub const SIM_ECO_DEFAULT_OUTPUT_PREFIX: &str = "sim_assumed_fvs_sn_eco_unit:";
/// BLAKE3 `derive_key` domain for the digest accompanying [`SIM_ECO_DEFAULT_OUTPUT_PREFIX`].
pub const SIM_ECO_DEFAULT_DOMAIN: &str = "FMT-LB-1/sim-eco-default";

/// Pure derivation failure for [`stand_site`] (`BD-126`, `INV-LB-7`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SiteError {
    /// No positive-area coverage rows were supplied (`Σ w == 0`).
    NoCoverage,
    /// A covered cell has no [`CellTerrain`] row (never defaults to flat ground).
    MissingTerrain { cell: CellId },
    /// A covered cell carries `slope_permille > 32_767` (never saturates `i16`).
    SlopeOutOfRange { cell: CellId },
    /// A cell's `(slope_permille, aspect_ddeg)` violates flat/sloped or `0..3600` invariants.
    InvalidAspect {
        cell: CellId,
        aspect_ddeg: Option<u16>,
    },
}

impl fmt::Display for SiteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoCoverage => write!(f, "stand has no positive coverage area"),
            Self::MissingTerrain { cell } => write!(
                f,
                "covered cell ({},{},{},{}) lacks CellTerrain",
                cell.tile.y, cell.tile.x, cell.row, cell.col
            ),
            Self::SlopeOutOfRange { cell } => write!(
                f,
                "cell ({},{},{},{}) slope exceeds {}‰ (i16::MAX)",
                cell.tile.y, cell.tile.x, cell.row, cell.col, MAX_SITE_SLOPE_PERMILLE
            ),
            Self::InvalidAspect { cell, aspect_ddeg } => write!(
                f,
                "cell ({},{},{},{}) has invalid aspect {aspect_ddeg:?}",
                cell.tile.y, cell.tile.x, cell.row, cell.col
            ),
        }
    }
}

impl std::error::Error for SiteError {}

/// Derive one stand's site inputs from exact coverage weights, true-north cell terrain, and
/// admitted ECOMAP07 subsection coverage pairs (`BD-126`, `ADR-LB-04`, `B3D-WP-04-03`, `-33`,
/// `-35`, `-75`).
///
/// Pure, total, producer-free, and strictly libm-free:
/// - `slope_permille` = exact rational `Σ(w * s) / Σ w`, rounded half away from zero;
/// - `slope_cos_aspect_permille` and `slope_sin_aspect_permille` use the 3,600-entry `i32`
///   `2^30`-scaled trig table accumulated in `i128`, rounded half away from zero;
/// - flat cells (`slope_permille == 0`, `aspect_ddeg == None`) contribute `(0, 0)` to the
///   directional sums while retaining their weight in `Σ w`;
/// - `aspect_ddeg` is `None` iff both exact pre-rounding sums `Σ w*s*cos` and `Σ w*s*sin` are `0`,
///   otherwise clockwise from true north in `0..=3599` via table search (`3600` wraps to `0`);
/// - `elev_dm` is the area-weighted mean rounded half away from zero;
/// - `eco_unit` is the admitted subsection with largest coverage cm² (ties by symbol byte order),
///   or `Known::Unknown(UnknownWhy::NoEvidence)` when none covers positive area.
pub fn stand_site(
    stand: &StandId,
    cover: &[Coverage],
    terrain: &impl Fn(&CellId) -> Option<CellTerrain>,
    subsections: &[(EcoUnitCode, u64)],
) -> Result<StandSite, SiteError> {
    let mut sum_w: u128 = 0;
    let mut sum_s: u128 = 0;
    let mut sum_cx: i128 = 0;
    let mut sum_sy: i128 = 0;
    let mut sum_elev: i128 = 0;

    for row in cover {
        if row.area_cm2 == 0 {
            continue;
        }
        let ct = terrain(&row.cell).ok_or(SiteError::MissingTerrain { cell: row.cell })?;
        if ct.slope_permille > MAX_SITE_SLOPE_PERMILLE {
            return Err(SiteError::SlopeOutOfRange { cell: row.cell });
        }
        let w = u128::from(row.area_cm2);
        let s = u128::from(ct.slope_permille);
        sum_w += w;
        sum_s += w * s;
        sum_elev += (w as i128) * i128::from(ct.elev_dm);

        match (ct.slope_permille, ct.aspect_ddeg) {
            (0, None) => {}
            (0, Some(a)) => {
                return Err(SiteError::InvalidAspect {
                    cell: row.cell,
                    aspect_ddeg: Some(a),
                });
            }
            (_, Some(a)) if a < 3600 => {
                let (c, sn) = trig::cos_sin(a);
                let ws = (w * s) as i128;
                sum_cx += ws * i128::from(c);
                sum_sy += ws * i128::from(sn);
            }
            (_, other) => {
                return Err(SiteError::InvalidAspect {
                    cell: row.cell,
                    aspect_ddeg: other,
                });
            }
        }
    }

    if sum_w == 0 {
        return Err(SiteError::NoCoverage);
    }

    let slope_permille = trig::div_round_half_away_u128(sum_s, sum_w) as u16;
    let trig_den = sum_w * trig::SCALE;
    let slope_cos_aspect_permille =
        i16::try_from(trig::div_round_half_away_i128(sum_cx, trig_den))
            .expect("cell slopes <= i16::MAX keep |Cx| <= i16::MAX");
    let slope_sin_aspect_permille =
        i16::try_from(trig::div_round_half_away_i128(sum_sy, trig_den))
            .expect("cell slopes <= i16::MAX keep |Sy| <= i16::MAX");
    let aspect_ddeg = trig::atan2_ddeg(sum_sy, sum_cx);
    let elev_dm = i32::try_from(trig::div_round_half_away_i128(sum_elev, sum_w))
        .expect("area-weighted mean of i32 fits in i32");

    let eco_unit = dominant_subsection(subsections);

    Ok(StandSite {
        stand: stand.clone(),
        slope_permille,
        slope_cos_aspect_permille,
        slope_sin_aspect_permille,
        aspect_ddeg,
        eco_unit,
        elev_dm,
    })
}

fn dominant_subsection(subsections: &[(EcoUnitCode, u64)]) -> Known<EcoUnitCode> {
    let mut totals = BTreeMap::<&[u8], (&str, u128)>::new();
    for (code, area_cm2) in subsections {
        if *area_cm2 == 0 {
            continue;
        }
        totals
            .entry(code.0.as_bytes())
            .and_modify(|(_, sum)| *sum += u128::from(*area_cm2))
            .or_insert((code.0.as_str(), u128::from(*area_cm2)));
    }
    let mut best: Option<(&str, u128)> = None;
    for (_, (sym, area)) in totals {
        // BTreeMap iterates ascending by symbol bytes, so strict `>` breaks ties by byte order.
        if best.is_none_or(|(_, best_area)| area > best_area) {
            best = Some((sym, area));
        }
    }
    match best {
        Some((sym, _)) => Known::Is(EcoUnitCode(sym.to_owned())),
        None => Known::Unknown(UnknownWhy::NoEvidence),
    }
}

fn derive_quantiles_and_source(
    cover: &[Coverage],
    terrain: &impl Fn(&CellId) -> Option<CellTerrain>,
    subgrid: &impl Fn(&CellId) -> bool,
) -> Option<(u16, u16, TerrainClass, TerrainSource)> {
    // Aggregate area per CellId so split rows or multi-stand cell unions share one deterministic
    // nearest-rank entry keyed by (slope_permille, CellId).
    let mut per_cell = BTreeMap::<CellId, u128>::new();
    let mut total: u128 = 0;
    for row in cover {
        if row.area_cm2 == 0 {
            continue;
        }
        let area = u128::from(row.area_cm2);
        *per_cell.entry(row.cell).or_default() += area;
        total += area;
    }
    if total == 0 {
        return None;
    }

    let mut cells = Vec::<(u16, CellId, u128)>::with_capacity(per_cell.len());
    let mut all_subgrid = true;
    for (cell, area) in per_cell {
        let ct = terrain(&cell)?;
        if !subgrid(&cell) {
            all_subgrid = false;
        }
        cells.push((ct.slope_permille, cell, area));
    }
    cells.sort_by_key(|&(slope, cell, _)| (slope, cell));

    let p50_rank = total.div_ceil(2);
    let p90_rank = (9 * total).div_ceil(10);
    let mut cumulative: u128 = 0;
    let mut p50: Option<u16> = None;
    let mut p90: Option<u16> = None;
    for (slope, _, area) in cells {
        cumulative += area;
        if p50.is_none() && cumulative >= p50_rank {
            p50 = Some(slope);
        }
        if cumulative >= p90_rank {
            p90 = Some(slope);
            break;
        }
    }
    let slope_p50 = p50.expect("positive total reaches p50 rank");
    let slope_p90 = p90.expect("positive total reaches p90 rank");
    let class = slope_class(slope_p90, SIM_THRESHOLDS);
    let source = if all_subgrid {
        TerrainSource::Dem10Sparse
    } else {
        TerrainSource::Dem30
    };
    Some((slope_p50, slope_p90, class, source))
}

/// Derive one unit's area-weighted nearest-rank `p50`/`p90`, nominal Sim-default class (inclusive
/// upper bounds from [`SIM_THRESHOLDS`], `Unknown` above 700‰), and DEM source (`Dem10Sparse` iff
/// every covered cell uses a 10 m subgrid tile; `BD-126`, `B3D-WP-04-29`, `-34`, `-69`).
///
/// Returns `None` when the unit has zero covered area or any covered cell lacks [`CellTerrain`].
pub fn unit_terrain(
    unit: &UnitRef,
    cover: &[Coverage],
    terrain: &impl Fn(&CellId) -> Option<CellTerrain>,
    subgrid: &impl Fn(&CellId) -> bool,
) -> Option<UnitTerrain> {
    let (slope_p50_permille, slope_p90_permille, class, source) =
        derive_quantiles_and_source(cover, terrain, subgrid)?;
    Some(UnitTerrain {
        unit: unit.clone(),
        slope_p50_permille,
        slope_p90_permille,
        class,
        source,
    })
}

/// Stage helper emitting one [`UnitTerrain`] row for every [`UnitRef::Stand`] and [`UnitRef::Smz`]
/// whose covered cells all have terrain, skipping `Parcel`, `Soil`, `Road`, and `ExternalOpening`
/// (`BD-126`, `B3D-WP-04-34 (4)`). Returned rows are sorted by [`UnitRef`].
pub fn unit_terrain_rows_for_stand_and_smz(
    all_cover: &[Coverage],
    terrain: &impl Fn(&CellId) -> Option<CellTerrain>,
    subgrid: &impl Fn(&CellId) -> bool,
) -> Vec<UnitTerrain> {
    let mut grouped = BTreeMap::<UnitRef, Vec<Coverage>>::new();
    for row in all_cover {
        if matches!(row.unit, UnitRef::Stand(_) | UnitRef::Smz(_)) {
            grouped.entry(row.unit.clone()).or_default().push(row.clone());
        }
    }
    let mut out = Vec::with_capacity(grouped.len());
    for (unit, rows) in grouped {
        if let Some(ut) = unit_terrain(&unit, &rows, terrain, subgrid) {
            out.push(ut);
        }
    }
    out
}

/// Derive a `HarvestUnit`'s `(p50, p90, nominal_sim_class, source)` over the union of its stands'
/// coverage rows — never the maximum of stand classes (`BD-126`, `B3D-WP-04-34 (5)`, `-103`).
///
/// When calling over an artifact whose stands can overlap on a shared atom, pass deduplicated
/// union coverage per cell (as `LandbaseView::harvest_unit_class` does).
pub fn harvest_unit_terrain(
    stands_cover: &[Coverage],
    terrain: &impl Fn(&CellId) -> Option<CellTerrain>,
    subgrid: &impl Fn(&CellId) -> bool,
) -> Option<(u16, u16, TerrainClass, TerrainSource)> {
    derive_quantiles_and_source(stands_cover, terrain, subgrid)
}

/// One `[[row]]` of `registries/ecounit_crosswalk.toml` (`OPEN-LB-6`, §13.4, `B3D-WP-04-33`,
/// `-91`, `-96`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EcoCrosswalkRow {
    pub symbol: EcoUnitCode,
    pub fvs_sn: FvsSnEcoUnit,
    pub source: String,
    pub admitted: bool,
    pub evidence: String,
}

/// Parsed, verified `OPEN-LB-6` ECOMAP07-to-FVS-SN crosswalk held sorted by `symbol` bytes
/// (`BD-126`, `B3D-WP-04-03`, `-33`, `-91`, `-96`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EcoCrosswalk {
    rows: Vec<EcoCrosswalkRow>,
}

fn ref218_eco(reason: &str) -> Refusal {
    let tok = crate::manifest::sanitize_token(reason);
    Refusal::at(REF_218, format!("landbase.ecocrosswalk.{tok}"))
        .expect("registered REF_218 with sanitized locator")
}

/// Strip `#` comment outside single/double-quoted TOML strings.
pub(crate) fn strip_toml_comment(line: &str) -> Result<&str, &'static str> {
    let bytes = line.as_bytes();
    let mut i = 0usize;
    let mut in_double = false;
    let mut in_single = false;
    while i < bytes.len() {
        let b = bytes[i];
        if in_double {
            if b == b'\\' {
                if i + 1 >= bytes.len() {
                    return Err("unterminated_escape");
                }
                i += 2;
                continue;
            }
            if b == b'"' {
                in_double = false;
            }
        } else if in_single {
            if b == b'\'' {
                in_single = false;
            }
        } else if b == b'"' {
            in_double = true;
        } else if b == b'\'' {
            in_single = true;
        } else if b == b'#' {
            return Ok(&line[..i]);
        }
        i += 1;
    }
    if in_double || in_single {
        return Err("unterminated_string");
    }
    Ok(line)
}

/// Parse a strict single-line TOML string literal (double-quoted basic or single-quoted literal).
pub(crate) fn parse_toml_string(raw: &str) -> Result<String, &'static str> {
    let s = raw.trim();
    if let Some(inner) = s.strip_prefix('\'').and_then(|t| t.strip_suffix('\'')) {
        if inner.contains('\'') || inner.chars().any(|c| c.is_control() && c != '\t') {
            return Err("bad_literal_string");
        }
        return Ok(inner.to_owned());
    }
    let Some(inner) = s.strip_prefix('"').and_then(|t| t.strip_suffix('"')) else {
        return Err("expected_string");
    };
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                _ => return Err("unsupported_escape"),
            }
        } else if ch == '"' || (ch.is_control() && ch != '\t') {
            return Err("bad_basic_string");
        } else {
            out.push(ch);
        }
    }
    Ok(out)
}

pub(crate) fn parse_toml_bool(raw: &str) -> Result<bool, &'static str> {
    match raw.trim() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err("expected_bool"),
    }
}

fn parse_positive_u32_strict(s: &str) -> Option<u32> {
    if s.is_empty() || s.starts_with('0') || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse::<u32>().ok()
}

fn validate_crosswalk_source(source: &str) -> bool {
    let Some(rest) = source.strip_prefix("sn/dgf.f:") else {
        return false;
    };
    let Some((range, rev)) = rest.split_once('@') else {
        return false;
    };
    if rev != ECO_CROSSWALK_FVS_REV {
        return false;
    }
    let Some((first_s, last_s)) = range.split_once('-') else {
        return false;
    };
    let (Some(first), Some(last)) = (
        parse_positive_u32_strict(first_s),
        parse_positive_u32_strict(last_s),
    ) else {
        return false;
    };
    first <= last && (ECO_CROSSWALK_MIN_LINE..=ECO_CROSSWALK_MAX_LINE).contains(&first)
        && (ECO_CROSSWALK_MIN_LINE..=ECO_CROSSWALK_MAX_LINE).contains(&last)
}

fn is_rfc3339_utc_second_z(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 20 {
        return false;
    }
    if b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[13] != b':' || b[16] != b':' || b[19] != b'Z' {
        return false;
    }
    let digits = |r: std::ops::Range<usize>| -> Option<u32> {
        let slice = &s[r];
        if slice.bytes().all(|c| c.is_ascii_digit()) {
            slice.parse().ok()
        } else {
            None
        }
    };
    let (Some(year), Some(month), Some(day), Some(hh), Some(mm), Some(ss)) = (
        digits(0..4),
        digits(5..7),
        digits(8..10),
        digits(11..13),
        digits(14..16),
        digits(17..19),
    ) else {
        return false;
    };
    if hh > 23 || mm > 59 || ss > 59 {
        return false;
    }
    CivilDate::new(year as i32, month as u8, day as u8).is_ok()
}

fn validate_crosswalk_evidence(admitted: bool, evidence: &str) -> bool {
    if !admitted {
        return evidence.is_empty();
    }
    let Some((person_s, ts_s)) = evidence.rsplit_once(' ') else {
        return false;
    };
    PersonId::new(person_s).is_ok() && is_rfc3339_utc_second_z(ts_s)
}

#[derive(Default)]
struct PendingRow {
    symbol: Option<String>,
    fvs_sn: Option<String>,
    source: Option<String>,
    admitted: Option<bool>,
    evidence: Option<String>,
}

impl PendingRow {
    fn finish(self) -> Result<EcoCrosswalkRow, Refusal> {
        let symbol = self.symbol.ok_or_else(|| ref218_eco("missing_symbol"))?;
        let fvs_sn = self.fvs_sn.ok_or_else(|| ref218_eco("missing_fvs_sn"))?;
        let source = self.source.ok_or_else(|| ref218_eco("missing_source"))?;
        let admitted = self
            .admitted
            .ok_or_else(|| ref218_eco("missing_admitted"))?;
        let evidence = self
            .evidence
            .ok_or_else(|| ref218_eco("missing_evidence"))?;
        if !valid_key(&symbol) {
            return Err(ref218_eco("invalid_symbol"));
        }
        if !valid_key(&fvs_sn) {
            return Err(ref218_eco("invalid_fvs_sn"));
        }
        if !validate_crosswalk_source(&source) {
            return Err(ref218_eco("invalid_source"));
        }
        if !validate_crosswalk_evidence(admitted, &evidence) {
            return Err(ref218_eco("invalid_evidence"));
        }
        Ok(EcoCrosswalkRow {
            symbol: EcoUnitCode(symbol),
            fvs_sn: FvsSnEcoUnit(fvs_sn),
            source,
            admitted,
            evidence,
        })
    }
}

impl EcoCrosswalk {
    /// Parse `registries/ecounit_crosswalk.toml` bytes (`OPEN-LB-6`, `B3D-WP-04-33`, `-96`).
    ///
    /// Pure over bytes (K0 reads no files). Refuses `FFOREST-REF-218` (exit 8) on any syntax
    /// error, unknown/missing/duplicate/mistyped key, malformed `source` range or revision,
    /// malformed or inconsistent `evidence`, or duplicate `symbol`.
    pub fn parse(bytes: &[u8]) -> Result<EcoCrosswalk, Refusal> {
        let text = std::str::from_utf8(bytes).map_err(|_| ref218_eco("invalid_utf8"))?;
        let mut rows = Vec::<EcoCrosswalkRow>::new();
        let mut current: Option<PendingRow> = None;

        for raw_line in text.lines() {
            let line = strip_toml_comment(raw_line)
                .map_err(ref218_eco)?
                .trim();
            if line.is_empty() {
                continue;
            }
            if line == "[[row]]" {
                if let Some(prev) = current.take() {
                    rows.push(prev.finish()?);
                }
                current = Some(PendingRow::default());
                continue;
            }
            if line.starts_with('[') {
                return Err(ref218_eco("unexpected_table_header"));
            }
            let Some(pending) = current.as_mut() else {
                return Err(ref218_eco("key_outside_row"));
            };
            let Some((raw_key, raw_val)) = line.split_once('=') else {
                return Err(ref218_eco("missing_equals"));
            };
            let key = raw_key.trim();
            match key {
                "symbol" => {
                    if pending.symbol.is_some() {
                        return Err(ref218_eco("duplicate_key_symbol"));
                    }
                    pending.symbol = Some(parse_toml_string(raw_val).map_err(ref218_eco)?);
                }
                "fvs_sn" => {
                    if pending.fvs_sn.is_some() {
                        return Err(ref218_eco("duplicate_key_fvs_sn"));
                    }
                    pending.fvs_sn = Some(parse_toml_string(raw_val).map_err(ref218_eco)?);
                }
                "source" => {
                    if pending.source.is_some() {
                        return Err(ref218_eco("duplicate_key_source"));
                    }
                    pending.source = Some(parse_toml_string(raw_val).map_err(ref218_eco)?);
                }
                "admitted" => {
                    if pending.admitted.is_some() {
                        return Err(ref218_eco("duplicate_key_admitted"));
                    }
                    pending.admitted = Some(parse_toml_bool(raw_val).map_err(ref218_eco)?);
                }
                "evidence" => {
                    if pending.evidence.is_some() {
                        return Err(ref218_eco("duplicate_key_evidence"));
                    }
                    pending.evidence = Some(parse_toml_string(raw_val).map_err(ref218_eco)?);
                }
                _ => return Err(ref218_eco("unknown_key")),
            }
        }
        if let Some(last) = current.take() {
            rows.push(last.finish()?);
        }

        rows.sort_by(|a, b| a.symbol.0.as_bytes().cmp(b.symbol.0.as_bytes()));
        if rows.windows(2).any(|w| w[0].symbol == w[1].symbol) {
            return Err(ref218_eco("duplicate_symbol"));
        }
        Ok(Self { rows })
    }

    /// Look up the checked FVS-SN eco-unit key for an ECOMAP07 subsection symbol.
    ///
    /// Returns `Known::Unknown(UnknownWhy::NoCrosswalkRow)` whenever no row exists or
    /// `admitted == false` (`B3D-WP-04-03`, `-33`).
    pub fn fvs_sn(&self, code: &EcoUnitCode) -> Known<FvsSnEcoUnit> {
        let needle = code.0.as_bytes();
        match self
            .rows
            .binary_search_by(|row| row.symbol.0.as_bytes().cmp(needle))
        {
            Ok(idx) if self.rows[idx].admitted => Known::Is(self.rows[idx].fvs_sn.clone()),
            _ => Known::Unknown(UnknownWhy::NoCrosswalkRow),
        }
    }

    /// Parsed crosswalk rows sorted ascending by `symbol` byte order.
    pub fn rows(&self) -> &[EcoCrosswalkRow] {
        &self.rows
    }
}

/// Declared `Assumed` FVS-SN eco-unit default permitted strictly in synthetic Sim wedges
/// (`OPEN-LB-6`, `B3D-WP-04-33`). Evidence class is always `EvidenceClass::Assumed`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SimEcoDefault {
    pub key: FvsSnEcoUnit,
}

/// Validate the `FMT-LBSRC-1` `sim_assumed_fvs_sn_eco_unit` key: permitted only when
/// `synthetic == true`, otherwise refuses `FFOREST-REF-218` (exit 8; `B3D-WP-04-33`).
pub fn sim_eco_default(key: Option<&str>, synthetic: bool) -> Result<Option<SimEcoDefault>, Refusal> {
    let Some(raw) = key else {
        return Ok(None);
    };
    if !synthetic {
        return Err(ref218_eco("sim_default_requires_synthetic"));
    }
    if !valid_key(raw) {
        return Err(ref218_eco("invalid_sim_default_key"));
    }
    Ok(Some(SimEcoDefault {
        key: FvsSnEcoUnit(raw.to_owned()),
    }))
}

/// Canonical `(output_key, digest)` entry encoding a [`SimEcoDefault`] inside a stage-8
/// (`openings`) `StageReceipt.outputs` list (`B3D-WP-04-33`, `BD-132`).
pub fn sim_eco_default_receipt_entry(default: &SimEcoDefault) -> (String, Digest32) {
    (
        format!("{SIM_ECO_DEFAULT_OUTPUT_PREFIX}{}", default.key.0),
        Digest32::derive(SIM_ECO_DEFAULT_DOMAIN, default.key.0.as_bytes()),
    )
}

/// Resolve one stand's FVS-SN eco-unit key and evidence class (`BD-126`, `B3D-WP-04-33`,
/// `ADR-GROW-11`, wrapped by `LandbaseView::fvs_sn_eco_unit`).
///
/// - When `site.eco_unit` maps to an admitted row in `x`, returns `Is((key, cover_class))`
///   (the Sim default never overrides an admitted row).
/// - Otherwise returns `Is((default.key, EvidenceClass::Assumed))` **only** when `world` is
///   `WorldKind::Sim { .. }` and `default` is `Some`.
/// - In `Replay`, `Shadow`, or `Real` (or when `default` is `None`), returns the exact `Unknown`
///   reason (`UnknownWhy::NoCrosswalkRow` for a missing/unadmitted symbol, or `site.eco_unit`'s
///   own `UnknownWhy`).
pub fn fvs_sn_for_stand(
    site: &StandSite,
    x: &EcoCrosswalk,
    world: &WorldKind,
    default: Option<&SimEcoDefault>,
    cover_class: EvidenceClass,
) -> Known<(FvsSnEcoUnit, EvidenceClass)> {
    let why = match &site.eco_unit {
        Known::Is(code) => match x.fvs_sn(code) {
            Known::Is(key) => return Known::Is((key, cover_class)),
            Known::Unknown(w) => w,
        },
        Known::Unknown(w) => *w,
    };
    if matches!(world, WorldKind::Sim { .. })
        && let Some(d) = default
    {
        Known::Is((d.key.clone(), EvidenceClass::Assumed))
    } else {
        Known::Unknown(why)
    }
}

#[cfg(test)]
mod trig_tests {
    use super::trig;

    #[test]
    fn trig_table_matches_f64_within_half_ulp_and_preserves_symmetry() {
        let scale = (1u64 << 30) as f64;
        assert_eq!(trig::cos_sin(0), (1 << 30, 0));
        assert_eq!(trig::cos_sin(900), (0, 1 << 30));
        assert_eq!(trig::cos_sin(1800), (-(1 << 30), 0));
        assert_eq!(trig::cos_sin(2700), (0, -(1 << 30)));
        for k in 0..3600u16 {
            let (c, s) = trig::cos_sin(k);
            let rad = (f64::from(k) / 10.0).to_radians();
            let dc = (f64::from(c) - rad.cos() * scale).abs();
            let ds = (f64::from(s) - rad.sin() * scale).abs();
            assert!(dc <= 0.51, "k={k} cos err={dc}");
            assert!(ds <= 0.51, "k={k} sin err={ds}");
            let (cn, sn) = trig::cos_sin((3600 - k) % 3600);
            assert_eq!((cn, sn), (c, -s), "north symmetry k={k}");
            let (cr, sr) = trig::cos_sin((k + 900) % 3600);
            assert_eq!((cr, sr), (-s, c), "+90deg symmetry k={k}");
            let (co, so) = trig::cos_sin((k + 1800) % 3600);
            assert_eq!((co, so), (-c, -s), "opposite symmetry k={k}");
        }
    }
}
