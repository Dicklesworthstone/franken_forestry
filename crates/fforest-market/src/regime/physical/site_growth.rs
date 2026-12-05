//! Apply a single site-conditioned parameter draw throughout the physical trajectory.

use super::*;
use fforest_core::canonical::{Value, obj};
use fforest_growth::families::{SiteGrowthModel, SpeciesGrowth, TreeEquation};

#[derive(Clone, Debug)]
pub struct SiteGrowthDraw {
    pub member: MemberId,
    pub species: Vec<SpeciesGrowth>,
    pub source: PhysicalSource,
}

/// Bind the supplied site equations to the actual opening of each interval.
/// Planting, harvest, obligations, work limits, staged commits and valuation
/// use the same trajectory compiler as the supplied-per-record entry.
pub fn compile_site_regime(
    slab: &WorldTreeSlab,
    spec: &PhysicalRegimeSpec,
    survival: Option<SuppliedSurvival<'_>>,
    ctl: &KernelCtl<'_>,
    draw: &SiteGrowthDraw,
) -> Result<CompiledPhysicalRegime, PhysicalCompileError> {
    available(&draw.source, ctl.now)?;
    if draw.species.len() > 1024 {
        return Err(PhysicalCompileError::ResourceLimit(
            "site-model species rows",
        ));
    }
    let mut rows = draw.species.clone();
    rows.sort_unstable_by_key(|r| r.species);
    let input = obj([
        ("member", draw.member.to_value()),
        ("source", audit::source_value(&draw.source)),
        (
            "species",
            Value::Array(rows.iter().map(species_value).collect()),
        ),
    ]);
    let model = SiteGrowthModel::new(draw.member.clone(), rows)
        .map_err(PhysicalCompileError::SiteGrowth)?;
    let source = PhysicalSource {
        class: evidence::meet(&draw.source.class, &EvidenceClass::ModelledUncalibrated),
        ..draw.source.clone()
    };
    compile_with_growth(slab, spec, survival, ctl, Some(input), |query, staged| {
        let bound = model
            .bind(staged, query.context)
            .map_err(PhysicalCompileError::SiteGrowth)?;
        Ok((bound, GrowthInput::Site(source.clone())))
    })
}

fn equation(eq: TreeEquation) -> Value {
    obj([
        ("intercept", eq.intercept.to_value()),
        ("log_dbh", eq.log_dbh.to_value()),
        ("dbh_squared", eq.dbh_squared.to_value()),
        ("log_crown_fraction", eq.log_crown_fraction.to_value()),
        ("relative_height", eq.relative_height.to_value()),
        ("basal_area", eq.basal_area.to_value()),
        ("larger_basal_area", eq.larger_basal_area.to_value()),
    ])
}

fn species_value(row: &SpeciesGrowth) -> Value {
    obj([
        ("species", row.species.to_value()),
        ("bark_ratio", f64::from(row.bark_ratio).to_value()),
        (
            "dbh_in",
            Value::Array(
                row.dbh_in
                    .iter()
                    .map(|v| f64::from(*v).to_value())
                    .collect(),
            ),
        ),
        (
            "stand_ba_ft2_ac",
            Value::Array(
                row.stand_ba_ft2_ac
                    .iter()
                    .map(Canonical::to_value)
                    .collect(),
            ),
        ),
        ("log_dds", equation(row.log_dds)),
        ("log_annual_hazard", equation(row.log_annual_hazard)),
        ("height_b0", row.height_b0.to_value()),
        ("height_b1", row.height_b1.to_value()),
    ])
}
