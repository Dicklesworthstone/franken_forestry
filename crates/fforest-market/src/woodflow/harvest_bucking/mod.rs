//! Atomic physical harvest to supplied-profile merchandising and exact bucking.
//!
//! Profiles describe the exact opening tree records; they do not evaluate a
//! biological taper law. The bridge derives cohort weights from the prepared
//! cut, checks the entire supplied profile roster, compiles/optimizes the logs,
//! and only then commits the physical removal. Alternatively, an immutable
//! committed-removal receipt can be merchandised after an annual cycle without
//! cutting again. No failed call debits the slab.

mod record;

use super::{
    HaulError,
    bucking::{
        BuckingContext, BuckingReport, MAX_BUCKING_ARCS, MAX_BUCKING_ARCS_PER_STEM,
        MAX_BUCKING_STEMS, MAX_BUCKING_VERTICES,
        merchandising::{
            CandidatePrice, LogCandidate, MerchandisingReport, MerchandisingStem, WasteCut,
            compile_merchandising,
        },
        optimize_bucking,
    },
};
use crate::market::products::{ProductEvidence, ProductRegistry, quantity_record};
use fforest_claim::claim::evidence;
use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    ids::{Digest32, EvidenceRef, SpeciesId},
    lift::hash::ContentHash,
    money::{
        RoundingRule,
        wide::{WideFrac, WideInt, WorkBudget},
    },
    units::{EvidenceClass, MeasUnit, MeasuredQty, QuantityKind, Ratio, UnitRegistry},
};
use fforest_growth::{
    harvest::{CommittedHarvest, HarvestError, HarvestReport, PreparedHarvest},
    projection::StepContext,
    state::{TreeRecord, WorldTreeSlab},
};
use std::collections::BTreeMap;

pub const MAX_HARVEST_PROFILE_STATIONS: usize = 16_384;
pub const MAX_HARVEST_BUCKING_BYTES: usize = 32 * 1024 * 1024;

/// Caller-supplied inside-bark diameter at an exact integer-millimetre height.
/// No interpolation or taper equation is implicit in this station table.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HarvestProfileStation {
    pub height_mm: u32,
    pub diameter_inside_bark_mm: u16,
}

/// One weight-one physical profile for a removed cohort. `opening` must equal
/// the exact packed opening record, including species, geometry and density.
/// The species-name mapping and profile are supplied under `evidence`.
///
/// Stations span ground (0) through Floor(full tree height in mm). Every log's
/// start and usable end must be stations, with matching inside-bark diameters.
/// Quantities, trim/kerf consumption, prices and waste are explicit; quantities
/// are never inferred from taper. Only zero packed defect/damage is supported.
#[derive(Clone, Debug, PartialEq)]
pub struct HarvestStemProfile {
    pub opening: TreeRecord,
    pub species: SpeciesId,
    pub stations: Vec<HarvestProfileStation>,
    pub logs: Vec<LogCandidate>,
    pub prices: Vec<CandidatePrice>,
    pub waste: Vec<WasteCut>,
    pub evidence: ProductEvidence,
}

/// Bound to one prepared cut, with exactly one profile per nonzero removal.
/// Area must be an exact positive admitted acre quantity (FMT-UNITS-1 unit 9).
/// This mapping is supplied provenance, not a land-title or area survey claim.
#[derive(Clone, Debug, PartialEq)]
pub struct HarvestProfileBatch {
    pub context: StepContext,
    pub opening: ContentHash,
    pub stand_acres: MeasuredQty,
    pub evidence: ProductEvidence,
    pub profiles: Vec<HarvestStemProfile>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HarvestStemLineage {
    record: u32,
    stem: Digest32,
    profile: Digest32,
    removed_tpa: WideFrac,
    represented_stems: Ratio,
}
impl HarvestStemLineage {
    pub fn record(&self) -> u32 {
        self.record
    }
    pub fn stem(&self) -> Digest32 {
        self.stem
    }
    pub fn profile(&self) -> Digest32 {
        self.profile
    }
    /// Exact opening f32 density minus exact stored residual f32 density.
    pub fn removed_tpa(&self) -> &WideFrac {
        &self.removed_tpa
    }
    pub fn represented_stems(&self) -> Ratio {
        self.represented_stems
    }
}

/// Returned only after the prepared removal commits successfully. The physical
/// report and its selected logs cannot be substituted after construction.
#[derive(Debug)]
pub struct HarvestBuckingReport {
    harvest: HarvestReport,
    merchandising: MerchandisingReport,
    bucking: BuckingReport,
    lineage: Vec<HarvestStemLineage>,
    inputs: Digest32,
    input_bytes: Vec<u8>,
    digest: Digest32,
    work_used: u64,
}
impl HarvestBuckingReport {
    pub fn harvest(&self) -> &HarvestReport {
        &self.harvest
    }
    pub fn merchandising(&self) -> &MerchandisingReport {
        &self.merchandising
    }
    pub fn bucking(&self) -> &BuckingReport {
        &self.bucking
    }
    pub fn lineage(&self) -> &[HarvestStemLineage] {
        &self.lineage
    }
    pub fn inputs(&self) -> Digest32 {
        self.inputs
    }
    pub fn inputs_p8(&self) -> &[u8] {
        &self.input_bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn evidence(&self) -> &EvidenceClass {
        self.bucking.evidence()
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
}

fn error(code: u16, field: &str, detail: impl Into<String>) -> HaulError {
    HaulError::new(code, field, detail)
}

fn exact32(value: f32, work: &mut WorkBudget) -> Result<WideFrac, HaulError> {
    if !value.is_finite() || value < 0.0 {
        return Err(error(
            218,
            "harvest.bucking.density",
            "invalid packed f32 quantity",
        ));
    }
    if value == 0.0 {
        return Ok(WideFrac::integer(0));
    }
    let bits = value.to_bits();
    let exponent = ((bits >> 23) & 255) as i32;
    let significand = (bits & 0x7f_ffff) | if exponent == 0 { 0 } else { 1 << 23 };
    let shift = if exponent == 0 { -149 } else { exponent - 150 };
    let n = WideInt::from_u128(u128::from(significand));
    let one = WideInt::from_u128(1);
    Ok(if shift < 0 {
        WideFrac::new(n, one.shl((-shift) as usize, work)?, work)?
    } else {
        WideFrac::new(n.shl(shift as usize, work)?, one, work)?
    })
}

fn ratio(value: &WideFrac, record: u32) -> Result<Ratio, HaulError> {
    let components = value
        .numerator()
        .to_i128()
        .ok()
        .zip(value.denominator().to_i128().ok())
        .and_then(|(n, d)| i64::try_from(n).ok().zip(u64::try_from(d).ok()));
    components.and_then(|(n, d)| Ratio::from_parts(n, d).ok()).ok_or_else(|| error(
        218, "harvest.bucking.weight", format!("record {record} exact density times area exceeds Ratio; no rounding is permitted")))
}

/// Packed growth fields have a fixed imperial convention. Check registered
/// boundary definitions and constants before interpreting those fields.
fn geometry_factors(registry: &UnitRegistry) -> Result<(Ratio, Ratio), HaulError> {
    let reference =
        UnitRegistry::embedded().map_err(|e| error(218, "harvest.bucking.units", e.to_string()))?;
    for unit in [5, 6, 7, 9] {
        if registry.row(MeasUnit(unit)) != reference.row(MeasUnit(unit)) {
            return Err(error(
                109,
                "harvest.bucking.units",
                format!(
                    "registered unit {unit} is absent or differs from the packed-growth convention"
                ),
            ));
        }
    }
    for name in ["ft-to-m", "in-to-ft"] {
        if registry.constant(name) != reference.constant(name) {
            return Err(error(
                109,
                "harvest.bucking.units",
                format!("registered conversion {name} is absent or changed"),
            ));
        }
    }
    Ok((
        registry
            .constant("ft-to-m")
            .expect("checked constant")
            .factor,
        registry
            .constant("in-to-ft")
            .expect("checked constant")
            .factor,
    ))
}

fn millimetres(value: f32, to_m: Ratio, work: &mut WorkBudget) -> Result<WideFrac, HaulError> {
    // Public stations use integer millimetres (1000 ticks per SI metre).
    // The imperial conversion comes only from the checked registry.
    Ok(exact32(value, work)?
        .mul(&WideFrac::from_ratio(to_m), work)?
        .mul(&WideFrac::integer(1000), work)?)
}

fn check_profile(
    profile: &HarvestStemProfile,
    ft_to_m: Ratio,
    in_to_ft: Ratio,
    work: &mut WorkBudget,
) -> Result<u32, HaulError> {
    let row = profile.opening;
    if row.damage != 0 || row.defect != 0 {
        return Err(error(
            210,
            "harvest.bucking.profile.damage_defect",
            format!(
                "record {} requires a packed damage/defect decoder; only both-zero codes are supported",
                row.rec_id
            ),
        ));
    }
    if !(row.ht_ft > 0.0 && row.dbh_in > 0.0) {
        return Err(error(
            210,
            "harvest.bucking.profile.geometry",
            format!(
                "record {} has no positive measured height/diameter",
                row.rec_id
            ),
        ));
    }
    let top = millimetres(row.ht_ft, ft_to_m, work)?.round(RoundingRule::Floor, work)?;
    let top = u32::try_from(top).ok().filter(|h| *h > 0).ok_or_else(|| {
        error(
            210,
            "harvest.bucking.profile.height",
            "packed height is outside the positive u32 station grid",
        )
    })?;
    if profile.stations.first().map(|s| s.height_mm) != Some(0)
        || profile.stations.last().map(|s| s.height_mm) != Some(top)
        || profile.stations.windows(2).any(|p| {
            p[0].height_mm >= p[1].height_mm
                || p[0].diameter_inside_bark_mm < p[1].diameter_inside_bark_mm
        })
    {
        return Err(error(
            210,
            "harvest.bucking.profile.stations",
            format!(
                "record {} needs increasing stations from 0 to {top} mm with non-increasing supplied diameter",
                row.rec_id
            ),
        ));
    }
    let inch_to_m = in_to_ft.checked_mul(ft_to_m).ok_or_else(|| {
        error(
            109,
            "harvest.bucking.units",
            "registered inch conversion overflows",
        )
    })?;
    let dbh = millimetres(row.dbh_in, inch_to_m, work)?.round(RoundingRule::Floor, work)?;
    let breast_height = millimetres(4.5, ft_to_m, work)?.round(RoundingRule::Ceiling, work)?;
    // Above the DBH measurement height a non-increasing inside-bark profile
    // cannot exceed the packed outside-bark measurement.
    if profile.stations.iter().any(|s| {
        i128::from(s.height_mm) >= breast_height && i128::from(s.diameter_inside_bark_mm) > dbh
    }) {
        return Err(error(
            210,
            "harvest.bucking.profile.dbh",
            format!(
                "record {} profile exceeds its packed DBH above breast height",
                row.rec_id
            ),
        ));
    }
    let stations: BTreeMap<_, _> = profile
        .stations
        .iter()
        .map(|s| (s.height_mm, s.diameter_inside_bark_mm))
        .collect();
    for log in &profile.logs {
        let end = log.from_mm.checked_add(log.facts.len_mm);
        if log.facts.species != profile.species
            || stations.get(&log.from_mm).copied() != Some(log.facts.butt_dib_mm)
            || end.and_then(|h| stations.get(&h).copied()) != Some(log.facts.sed_mm)
        {
            return Err(error(
                210,
                "harvest.bucking.profile.log",
                format!(
                    "record {} log {} species or usable endpoint diameters differ from its bound profile",
                    row.rec_id, log.id
                ),
            ));
        }
        if log.facts.defect_fraction.is_some_and(|v| v != Ratio::ZERO) {
            return Err(error(
                210,
                "harvest.bucking.profile.defect",
                "zero-defect profile cannot supply nonzero log defect",
            ));
        }
    }
    Ok(top)
}

fn harvest_error(value: HarvestError) -> HaulError {
    let code = match value {
        HarvestError::OpeningChanged | HarvestError::ContextMismatch => 214,
        HarvestError::UnknownStand => 217,
        HarvestError::ResourceLimit { .. } => 242,
        _ => 218,
    };
    error(
        code,
        "harvest.bucking.commit",
        format!("prepared harvest did not commit: {value:?}"),
    )
}

/// Compile and optimize one prepared cut before atomically debiting it.
/// `context` identifies the actual slab boundary; batch bindings must match it.
/// The work limit is shared by weight/geometry arithmetic, merchandising and
/// the existing DP. No quota, authority or biological-calibration claim follows.
pub fn buck_harvest(
    slab: &mut WorldTreeSlab,
    harvest: PreparedHarvest,
    context: &StepContext,
    batch: HarvestProfileBatch,
    products: &ProductRegistry,
    economics: &BuckingContext<'_>,
    work_limit: u64,
) -> Result<HarvestBuckingReport, HaulError> {
    let compiled = compile_harvest(
        harvest.preview(), context, batch, products, economics, work_limit,
    )?;
    // First mutation, last fallible operation. PreparedHarvest checks the actual
    // opening records again before writing any slab column.
    let harvest = harvest.commit(slab, context).map_err(harvest_error)?;
    Ok(compiled.finish(harvest))
}

/// Merchandise a previously committed physical removal without cutting again.
///
/// The constructor-private receipt can come from a boundary cut or an atomic
/// annual cycle. Profiles still bind its original context and opening records,
/// even if the living stand has since grown or been replanted. The same compile
/// and optimization path as `buck_harvest` preserves its exact identities.
///
/// Borrowing the receipt permits retries and comparison of supplied profiles.
/// Only a successful result contains saleable output. This method does not
/// create custody stock; custody admission must fence reuse of the physical
/// removal independently of the chosen profile or price alternative.
pub fn buck_committed_harvest(
    harvest: &CommittedHarvest,
    context: &StepContext,
    batch: HarvestProfileBatch,
    products: &ProductRegistry,
    economics: &BuckingContext<'_>,
    work_limit: u64,
) -> Result<HarvestBuckingReport, HaulError> {
    let compiled = compile_harvest(
        harvest.report(), context, batch, products, economics, work_limit,
    )?;
    Ok(compiled.finish(harvest.report().clone()))
}

struct CompiledHarvest {
    merchandising: MerchandisingReport,
    bucking: BuckingReport,
    lineage: Vec<HarvestStemLineage>,
    inputs: Digest32,
    input_bytes: Vec<u8>,
    digest: Digest32,
    work_used: u64,
}

impl CompiledHarvest {
    fn finish(self, harvest: HarvestReport) -> HarvestBuckingReport {
        HarvestBuckingReport {
            harvest,
            merchandising: self.merchandising,
            bucking: self.bucking,
            lineage: self.lineage,
            inputs: self.inputs,
            input_bytes: self.input_bytes,
            digest: self.digest,
            work_used: self.work_used,
        }
    }
}

fn compile_harvest(
    preview: &HarvestReport,
    context: &StepContext,
    batch: HarvestProfileBatch,
    products: &ProductRegistry,
    economics: &BuckingContext<'_>,
    work_limit: u64,
) -> Result<CompiledHarvest, HaulError> {
    record::check_context(context)?;
    record::check_context(&batch.context)?;
    if context.world != preview.context.world || batch.context.world != context.world {
        return Err(error(
            308,
            "harvest.bucking.world",
            "profile, prepared harvest and actual boundary must identify the complete same world",
        ));
    }
    if context != &preview.context || &batch.context != context || batch.opening != preview.opening
    {
        return Err(error(
            214,
            "harvest.bucking.binding",
            "profiles must bind the prepared cut's exact opening, stand, particle, date, Landbase and calendar",
        ));
    }
    if preview.removals.is_empty() {
        return Err(error(
            110,
            "harvest.bucking.roster",
            "the prepared cut removes no trees; there are no stems to buck",
        ));
    }
    if preview.removals.len() > MAX_BUCKING_STEMS || batch.profiles.len() != preview.removals.len()
    {
        return Err(error(
            if preview.removals.len() > MAX_BUCKING_STEMS
                || batch.profiles.len() > MAX_BUCKING_STEMS
            {
                242
            } else {
                218
            },
            "harvest.bucking.roster",
            "supply exactly one profile per nonzero removed record (1..=256)",
        ));
    }
    let mut shape = batch.profiles.len();
    let mut station_count = 0usize;
    let mut arc_count = 0usize;
    for p in &batch.profiles {
        if !(2..=MAX_BUCKING_VERTICES).contains(&p.stations.len())
            || p.logs.len() > MAX_BUCKING_ARCS_PER_STEM
            || p.prices.len() > MAX_BUCKING_ARCS_PER_STEM
            || p.waste.len() > MAX_BUCKING_ARCS_PER_STEM
            || p.species.as_str().len() > 1024
        {
            return Err(error(
                242,
                "harvest.bucking.profile",
                "profile station, candidate, price, waste or species metadata exceeds its implementation bound",
            ));
        }
        station_count += p.stations.len();
        arc_count += p.logs.len() + p.prices.len() + p.waste.len();
    }
    if station_count > MAX_HARVEST_PROFILE_STATIONS || arc_count > MAX_BUCKING_ARCS {
        return Err(error(
            242,
            "harvest.bucking.profiles",
            "complete profile roster exceeds its station or candidate bound",
        ));
    }
    shape += station_count + arc_count;
    let remaining = work_limit.checked_sub(shape as u64).ok_or_else(|| {
        error(
            242,
            "harvest.bucking.work",
            "work limit exhausted by profile roster",
        )
    })?;
    WorkBudget::new(work_limit)?;
    let mut work = WorkBudget::new(remaining)?;
    if batch.stand_acres.unit() != MeasUnit(9)
        || batch.stand_acres.measurand().kind != QuantityKind::Area
        || !batch.stand_acres.measurand().bases.is_empty()
        || batch.stand_acres.fraction().is_zero()
    {
        return Err(error(
            107,
            "harvest.bucking.area",
            "supply a positive exact acre quantity with no foreign basis tags",
        ));
    }
    let area = quantity_record(&batch.stand_acres, economics.quantities)
        .map_err(|e| error(e.code().0, e.field(), e.detail()))?;
    let (ft_to_m, in_to_ft) = geometry_factors(economics.quantities)?;
    let binding = record::binding(preview, &batch, area, ft_to_m, in_to_ft)?;
    let mut by_record = BTreeMap::new();
    for profile in batch.profiles {
        if by_record.insert(profile.opening.rec_id, profile).is_some() {
            return Err(error(
                160,
                "harvest.bucking.roster",
                "duplicate removed-record profile",
            ));
        }
    }
    if preview
        .removals
        .iter()
        .map(|r| r.opening.rec_id)
        .ne(by_record.keys().copied())
    {
        return Err(error(
            218,
            "harvest.bucking.roster",
            "profile roster must cover every and only the removed records",
        ));
    }
    let mut profile_records = Vec::with_capacity(by_record.len());
    let mut lineage = Vec::with_capacity(by_record.len());
    let mut stems = Vec::with_capacity(by_record.len());
    for removed in &preview.removals {
        let profile = by_record
            .remove(&removed.opening.rec_id)
            .expect("checked complete roster");
        if profile.opening != removed.opening {
            return Err(error(
                214,
                "harvest.bucking.profile.opening",
                format!(
                    "record {} profile was supplied for different packed tree data",
                    removed.opening.rec_id
                ),
            ));
        }
        let top = check_profile(&profile, ft_to_m, in_to_ft, &mut work)?;
        let removed_tpa = exact32(removed.opening.tpa, &mut work)?
            .sub(&exact32(removed.residual_tpa, &mut work)?, &mut work)?;
        let represented_stems = ratio(
            &removed_tpa.mul(batch.stand_acres.fraction(), &mut work)?,
            removed.opening.rec_id,
        )?;
        if represented_stems.num() <= 0 {
            return Err(error(
                218,
                "harvest.bucking.weight",
                "a removed record must represent a positive exact quantity of stems",
            ));
        }
        let description = record::profile(
            &profile,
            removed.residual_tpa,
            &removed_tpa,
            represented_stems,
        );
        let bytes = canonical::encode(&description)?;
        let profile_id = Digest32::derive("FFOREST-SUPPLIED-HARVEST-PROFILE-1", &bytes);
        let stem = Digest32::derive(
            "FFOREST-HARVEST-STEM-1",
            &canonical::encode(&obj([
                ("binding", binding.0.to_value()),
                ("profile", profile_id.to_value()),
            ]))?,
        );
        let class = evidence::meet(
            &EvidenceClass::Derived,
            &evidence::meet(&batch.evidence.class, &profile.evidence.class),
        );
        stems.push(MerchandisingStem {
            stem,
            draw: context.list.realization,
            weight: represented_stems,
            start_mm: 0,
            terminal_mm: top,
            logs: profile.logs,
            prices: profile.prices,
            waste: profile.waste,
            evidence: ProductEvidence {
                source: EvidenceRef { digest: profile_id },
                class,
            },
        });
        profile_records.push(description);
        lineage.push(HarvestStemLineage {
            record: removed.opening.rec_id,
            stem,
            profile: profile_id,
            removed_tpa,
            represented_stems,
        });
    }
    let remaining = remaining.checked_sub(work.used()).ok_or_else(|| {
        error(
            242,
            "harvest.bucking.work",
            "work limit exhausted by profile arithmetic",
        )
    })?;
    let merchandising = compile_merchandising(&stems, products, economics, remaining)?;
    let remaining = remaining
        .checked_sub(merchandising.work_used())
        .ok_or_else(|| {
            error(
                242,
                "harvest.bucking.work",
                "work limit exhausted by merchandising",
            )
        })?;
    let bucking = optimize_bucking(merchandising.stems(), economics, remaining)?;
    let work_used = shape as u64 + work.used() + merchandising.work_used() + bucking.work_used();
    let input_bytes = canonical::encode(&obj([
        ("format", Value::str("supplied-harvest-bucking-v1")),
        ("binding", canonical::decode(&binding.1)?),
        ("profiles", Value::Array(profile_records)),
        (
            "merchandising",
            canonical::decode(merchandising.inputs_p8())?,
        ),
        ("bucking_inputs", bucking.inputs().to_value()),
    ]))?;
    if input_bytes.len() > MAX_HARVEST_BUCKING_BYTES {
        return Err(error(
            242,
            "harvest.bucking.receipt",
            "complete bridge input record exceeds 32 MiB",
        ));
    }
    let inputs = Digest32::derive("FFOREST-HARVEST-BUCKING-INPUT-1", &input_bytes);
    let digest = record::result(inputs, &bucking)?;
    Ok(CompiledHarvest {
        merchandising,
        bucking,
        lineage,
        inputs,
        input_bytes,
        digest,
        work_used,
    })
}
