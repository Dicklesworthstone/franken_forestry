//! Area-weighted terrain summaries over conserved Landbase faces (§13.4).
use crate::manifest::LandbaseTypeError;
use crate::{CoverageIndex, UnitRef};
use fforest_core::data_contract::{EcoUnitCode, TerrainThresholds};
use fforest_core::ids::{CellId, StandId, TileId, WorldKind};
use fforest_core::refusal::RefusalCode;
use fforest_core::units::{Known, Ratio, UnknownWhy};
use std::collections::{BTreeMap, BTreeSet};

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
