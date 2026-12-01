//! Area-weighted terrain summaries over conserved Landbase faces (§13.4).
use crate::{CoverageIndex, UnitRef};
use fforest_core::ids::CellId;
use fforest_core::units::{Known, UnknownWhy};
use std::collections::BTreeMap;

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

impl TerrainProfile {
    /// Nominal storage class for the M0 Sim default. A decision-time rule
    /// must use its approved edition and the tile's slope uncertainty.
    pub fn nominal_sim_class(&self) -> TerrainClass {
        match self.slope_p90_permille {
            0..=350 => TerrainClass::Ground,
            351..=500 => TerrainClass::GroundSteep,
            501..=700 => TerrainClass::CableCandidate,
            _ => TerrainClass::Unknown,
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
        let mut source = TerrainSource::Dem10Sparse;
        for covered in cells {
            let slope = match lookup(covered.cell) {
                Known::Is(slope) => slope,
                Known::Unknown(why) => return Known::Unknown(why),
            };
            if slope.source == TerrainSource::Dem30 {
                source = TerrainSource::Dem30;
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
                    source,
                });
            }
        }
        unreachable!("positive cell weights sum to the final rank")
    }
}
