//! K0 `LandbaseView` site wiring (`B3D-WP-05a-66`, `B3D-WP-05a-100`) and S0 `TreeMapStandPrior`
//! admission, digest verification, and exact area-weighted component sampling (`B3D-WP-05a-65`,
//! `FFOREST-REF-254`, `255`, `256`).
//!
//! Strictly pure K1 (`INV-CX-1`, `INV-LB-6`): operates exclusively through `&dyn LandbaseView`
//! and caller-supplied P-8 bytes without coordinates, filesystem access, or silent zero-fill of
//! `Known::Unknown`.

use super::draws::{SiteIndexClaim, draw_site_index, identity_key};
use super::measurements::clean_segment;
use crate::families::AxisMember;
use crate::state::SiteDraw;
use fforest_core::data_contract::obs_guard::{
    ObservationClaim, admits_measured_field, admits_stand_prior,
};
use fforest_core::data_contract::{
    EvidenceMethod, FvsSnEcoUnit, ProductRecord, SpeciesCode, TreeMapStandPrior,
};
use fforest_core::ids::{
    AoaId, ClaimRef, CoverageRef, RealizationIdx, SpecHash, StandId, WorldKind,
};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::rand;
use fforest_core::refusal::{REF_218, REF_254, REF_256, REF_700, Refusal};
use fforest_core::units::{EvidenceClass, Known, MeasurandId, UnknownWhy};
use fforest_landbase::{EcoCrosswalk, LandbaseView};

/// One drawn TreeMap FIA plot-list component: `(tm_id, &[(species, dbh_class_1in, tpa)])`.
pub type TreeMapListSlice<'a> = (u32, &'a [(SpeciesCode, u8, f32)]);

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

/// Borrowed inputs for constructing a stand's [`SiteDraw`] from `&dyn LandbaseView`.
pub struct SiteLoadInputs<'a> {
    pub landbase: &'a dyn LandbaseView,
    pub crosswalk: &'a EcoCrosswalk,
    pub world: &'a WorldKind,
    pub stand: &'a StandId,
    pub site_index_ref: ClaimRef,
    pub site_index_claim: &'a Known<SiteIndexClaim>,
    pub spec: SpecHash,
    pub r: RealizationIdx,
    pub kernel_word: u32,
}

/// Read terrain slope/aspect and `eco_unit` directly from [`LandbaseView::stand_site`], resolve
/// `fvs_sn_eco_unit` via [`LandbaseView::fvs_sn_eco_unit`] (discarding its `EvidenceClass` tag per
/// `B3D-WP-05a-100`), and draw `site_index_ft` via [`draw_site_index`] (`B3D-WP-05a-66`).
///
/// Any `Known::Unknown(why)` returned by Landbase or the site-index claim propagates verbatim and
/// is never coerced to zero.
#[allow(clippy::result_large_err)]
pub fn site_draw_from_landbase(inputs: &SiteLoadInputs<'_>) -> Result<Known<SiteDraw>, Refusal> {
    let site = match inputs.landbase.stand_site(inputs.stand.clone()) {
        Known::Unknown(why) => return Ok(Known::Unknown(why)),
        Known::Is(site) => site,
    };
    let fvs_sn_eco_unit = match inputs.landbase.fvs_sn_eco_unit(
        inputs.stand.clone(),
        inputs.crosswalk,
        inputs.world,
    ) {
        Known::Is((unit, _evidence_class)) => Known::Is(unit),
        Known::Unknown(why) => Known::Unknown(why),
    };
    let site_index_ft = draw_site_index(
        inputs.spec,
        inputs.r,
        inputs.stand,
        inputs.site_index_claim,
        inputs.kernel_word,
    )?;
    Ok(Known::Is(SiteDraw {
        site_index: inputs.site_index_ref,
        site_index_ft,
        slope_permille: site.slope_permille,
        slope_cos_aspect_permille: site.slope_cos_aspect_permille,
        slope_sin_aspect_permille: site.slope_sin_aspect_permille,
        eco_unit: site.eco_unit,
        fvs_sn_eco_unit,
    }))
}

/// Require a resolved `FvsSnEcoUnit` for a variant member that consumes it (`B3D-WP-05a-100`),
/// refusing `FFOREST-REF-700` (exit 3) rather than defaulting on `Known::Unknown`.
#[allow(clippy::result_large_err)]
pub fn require_fvs_sn_eco_unit(site: &SiteDraw) -> Result<&FvsSnEcoUnit, Refusal> {
    match &site.fvs_sn_eco_unit {
        Known::Is(unit) => Ok(unit),
        Known::Unknown(_) => Err(
            Refusal::at(REF_700, "growth.site.fvs_sn_eco_unit_unknown")
                .expect("registered REF_700"),
        ),
    }
}

/// Partition of one axis's [`AxisMember`] slice against a stand's [`SiteDraw`] (`B3D-WP-05a-66`).
#[derive(Clone, Debug)]
pub struct AxisSiteEligibility<'a> {
    pub eligible: Vec<&'a AxisMember>,
    pub skipped: Vec<(&'a AxisMember, Refusal)>,
}

/// Check each [`AxisMember`] against `site` using [`AxisMember::inputs_known`]. Members that read
/// an `Unknown` `site_index_ft` or `eco_unit` are placed in `skipped` with their `FFOREST-REF-700`
/// refusal; if zero eligible members remain on the axis, returns `Err(FFOREST-REF-700)` (exit 3).
#[allow(clippy::result_large_err)]
pub fn check_axis_members_for_site<'a>(
    members: &'a [AxisMember],
    site: &SiteDraw,
) -> Result<AxisSiteEligibility<'a>, Refusal> {
    let mut eligible = Vec::new();
    let mut skipped = Vec::new();
    for member in members {
        match member.inputs_known(site) {
            Ok(()) => eligible.push(member),
            Err(refusal) => skipped.push((member, refusal)),
        }
    }
    if eligible.is_empty() {
        let refusal = skipped
            .into_iter()
            .next()
            .map(|(_, r)| r)
            .unwrap_or_else(|| {
                Refusal::at(REF_700, "growth.site.axis_no_eligible_members")
                    .expect("registered REF_700")
            });
        return Err(refusal);
    }
    Ok(AxisSiteEligibility { eligible, skipped })
}

/// Verify plain BLAKE3 `hash_bytes(bytes) == expected.0` and decode a canonical P-8
/// [`TreeMapStandPrior`] (`B3D-WP-05a-65`). Refuses `FFOREST-REF-218` (exit 8) on digest mismatch,
/// unsorted/duplicate `tm_id` arrays, or non-finite `tpa`.
#[allow(clippy::result_large_err)]
pub fn decode_treemap_prior(
    expected: CoverageRef,
    bytes: &[u8],
) -> Result<TreeMapStandPrior, Refusal> {
    if hash_bytes(bytes).0 != expected.0.0 {
        return Err(ref_218("growth.site.treemap.digest_mismatch"));
    }
    TreeMapStandPrior::from_p8(bytes)
}

/// Enforce G-DATA-OBS rules (`FFOREST-REF-255` before `256`, exit 3) on a TreeMap product claim
/// (`B3D-WP-05a-65`). A TreeMap polygon aggregate is admitted solely as
/// `EvidenceClass::Transferred { aoa }`, never as `EvidenceClass::Measured` and never as single-
/// pixel stand truth.
#[allow(clippy::result_large_err)]
pub fn admit_treemap_claim(
    product: &ProductRecord,
    as_measured: bool,
    single_pixel: bool,
    field: &str,
    measurand: &MeasurandId,
    aoa: AoaId,
) -> Result<EvidenceClass, Refusal> {
    if product.method != EvidenceMethod::Imputation || !product.fields.iter().any(|f| f == field) {
        return Err(ref_218("growth.site.treemap.product_mismatch"));
    }
    if as_measured {
        let claim = ObservationClaim {
            measurand,
            single_pixel_stand_truth: single_pixel,
            evalid: None,
            multiple_evalids: false,
        };
        admits_measured_field(product, field, &claim)?;
        return Err(Refusal::at(
            REF_256,
            format!(
                "growth.site.treemap.never_measured.{}",
                clean_segment(&product.product_id)
            ),
        )
        .expect("registered REF_256"));
    }
    admits_stand_prior(product, single_pixel)?;
    Ok(EvidenceClass::Transferred { aoa })
}

/// Construct the canonical `FFOREST-REF-254` (exit 3) refusal when absent observation/prior cells
/// are offered coerced to zero instead of `Known::Unknown`.
pub fn refuse_absence_coerced_to_zero(locator: &str) -> Refusal {
    Refusal::at(
        REF_254,
        format!("growth.inventory.absence_zero.{}", clean_segment(locator)),
    )
    .expect("registered REF_254")
}

/// Exact area-weighted selection of one `(tm_id, tree_list)` component from a validated
/// [`TreeMapStandPrior`], keyed on `(spec, r, "growth.treemap", "tm", prior.stand.as_str())` at
/// counter block `u64::from(particle_v)` (`B3D-WP-05a-65`).
///
/// An empty or zero-total-area mixture returns `Ok(Known::Unknown(UnknownWhy::NoEvidence))`.
/// Uses exact `u128` cross-multiplication (`u64` uniform in `[0, 2^64)`) with zero floating-point
/// rounding and zero modulo bias.
#[allow(clippy::result_large_err)]
pub fn draw_treemap_component(
    prior: &TreeMapStandPrior,
    spec: SpecHash,
    r: RealizationIdx,
    particle_v: u8,
    kernel_word: u32,
) -> Result<Known<TreeMapListSlice<'_>>, Refusal> {
    TreeMapMixture::new(prior)?.draw(spec, r, particle_v, kernel_word)
}

/// Validate all reachable components once. Every particle then uses the same
/// cumulative areas, independent of which component it happens to select.
pub(super) struct TreeMapMixture<'a> {
    stand: &'a StandId,
    components: Vec<(u64, TreeMapListSlice<'a>)>,
}

impl<'a> TreeMapMixture<'a> {
    #[allow(clippy::result_large_err)]
    pub(super) fn new(prior: &'a TreeMapStandPrior) -> Result<Self, Refusal> {
        prior
            .validate()
            .map_err(|_| ref_218("growth.site.treemap.invalid_prior"))?;
        let mut total = 0u64;
        let mut components = Vec::with_capacity(prior.mix.len());
        for &(tm_id, area_cm2) in &prior.mix {
            if area_cm2 == 0 {
                continue;
            }
            let idx = prior
                .lists
                .binary_search_by_key(&tm_id, |(id, _)| *id)
                .map_err(|_| ref_218(&format!("growth.site.treemap.missing_list_{tm_id}")))?;
            let rows = prior.lists[idx].1.as_slice();
            if rows.iter().any(|&(_, _, tpa)| tpa < 0.0) {
                return Err(ref_218("growth.site.treemap.negative_tpa"));
            }
            total = total
                .checked_add(u64::from(area_cm2))
                .ok_or_else(|| ref_218("growth.site.treemap.area_overflow"))?;
            components.push((total, (tm_id, rows)));
        }
        Ok(Self {
            stand: &prior.stand,
            components,
        })
    }

    #[allow(clippy::result_large_err)]
    pub(super) fn draw(
        &self,
        spec: SpecHash,
        r: RealizationIdx,
        particle_v: u8,
        kernel_word: u32,
    ) -> Result<Known<TreeMapListSlice<'a>>, Refusal> {
        let Some(&(total, _)) = self.components.last() else {
            return Ok(Known::Unknown(UnknownWhy::NoEvidence));
        };
        let key = identity_key(
            spec,
            r,
            "growth.treemap",
            "tm",
            self.stand.as_str(),
            kernel_word,
        )?;
        let w = rand::draw_u64(&key, u64::from(particle_v));
        let target = u128::from(w) * u128::from(total);
        let idx = self
            .components
            .partition_point(|&(end, _)| (u128::from(end) << 64) <= target);
        self.components
            .get(idx)
            .map(|&(_, component)| Known::Is(component))
            .ok_or_else(|| ref_218("growth.site.treemap.selection_empty"))
    }
}

/// Midpoint in inches for a 1-inch TreeMap DBH class (`0` maps to `0.5` in; `c >= 1` maps to `c`).
#[must_use]
pub fn dbh_class_midpoint_in(class: u8) -> f32 {
    if class == 0 { 0.5 } else { f32::from(class) }
}
