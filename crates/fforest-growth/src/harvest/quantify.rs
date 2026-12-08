//! Exact physical resource use from the cutting kernel's stored endpoints.

use super::{
    CommittedHarvest, HarvestPrescription, HarvestReport, PreparedHarvest, ResidualTarget,
    WasteDisposition,
};
use crate::projection::StepContext;
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{Digest32, WorldKind};
use fforest_core::lift::hash::ContentHash;
use fforest_core::money::wide::{WideError, WideFrac, WideInt, WorkBudget};
use fforest_core::refusal::{self, RefusalCode};
use fforest_core::units::{MeasUnit, MeasuredQty, QuantityKind, UnitRegistry};
use std::fmt;

const MAX_ROWS: usize = 1_000_000;
const MAX_LABEL_BYTES: usize = 1024;
const MAX_CLASSES: usize = 256;
const MAX_PROOF_BYTES: usize = 1024 * 1024;

/// Exact quantities derived only from a constructor-private physical cut.
///
/// `represented_stems` is expected stem count: actual removed trees per acre
/// multiplied by the explicitly supplied stand acres. `treated_stand_acres`
/// charges that whole area once when the cut removes any stock, otherwise zero.
/// It does not estimate a spatial cut footprint, unique acres across treatments,
/// merchantable volume, mass, or product recovery.
///
/// A prepared cut can produce this proof before committing. The proof therefore
/// binds a proposed opening and closing, not proof of execution or permission to
/// apply the same physical removal twice. Drivers own calendar continuity,
/// admission of the supplied area and source, and consumption of resource limits.
/// No caller-edited `HarvestReport` can be promoted to this type.
///
/// ```compile_fail
/// use fforest_growth::harvest::ExactHarvestUse;
/// let forged = ExactHarvestUse { represented_stems: todo!() };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExactHarvestUse {
    context: StepContext,
    source: Digest32,
    opening: ContentHash,
    closing: ContentHash,
    stand_acres: MeasuredQty,
    treated_stand_acres: WideFrac,
    removed_tpa: WideFrac,
    represented_stems: WideFrac,
    removed_rows: usize,
    work_used: u64,
    remaining_work: u64,
    bytes: Vec<u8>,
    digest: Digest32,
}

impl ExactHarvestUse {
    pub fn context(&self) -> &StepContext {
        &self.context
    }
    pub fn source(&self) -> Digest32 {
        self.source
    }
    pub fn opening(&self) -> ContentHash {
        self.opening
    }
    pub fn closing(&self) -> ContentHash {
        self.closing
    }
    pub fn stand_acres(&self) -> &MeasuredQty {
        &self.stand_acres
    }
    pub fn treated_stand_acres(&self) -> &WideFrac {
        &self.treated_stand_acres
    }
    pub fn removed_tpa(&self) -> &WideFrac {
        &self.removed_tpa
    }
    pub fn represented_stems(&self) -> &WideFrac {
        &self.represented_stems
    }
    pub fn removed_rows(&self) -> usize {
        self.removed_rows
    }
    /// Row/encoding allowance plus the exact arithmetic's charged limb work.
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
    pub fn remaining_work(&self) -> u64 {
        self.remaining_work
    }
    /// Local canonical audit bytes, independent of the caller's work allowance.
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HarvestUseError {
    /// Only an unqualified Area quantity in the registered acre coordinate fits TPA.
    AreaCoordinate,
    /// Stand area must be strictly positive, including for a no-op cut.
    NonPositiveArea,
    /// A floating-origin area needs the caller's explicit logged quantization first.
    BinaryArea,
    /// The supplied registry or retained area changes the embedded acre definition.
    AreaDefinition,
    ResourceLimit(&'static str),
    InvalidRemoval,
    Arithmetic(WideError),
    Encoding,
}

impl HarvestUseError {
    pub const fn code(&self) -> RefusalCode {
        match self {
            Self::AreaCoordinate => refusal::code(107),
            Self::NonPositiveArea => refusal::code(110),
            Self::BinaryArea => refusal::code(121),
            Self::AreaDefinition => refusal::code(109),
            Self::ResourceLimit(_) => refusal::code(242),
            Self::InvalidRemoval => refusal::code(701),
            Self::Arithmetic(error) => error.code(),
            Self::Encoding => refusal::code(218),
        }
    }
}

impl fmt::Display for HarvestUseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {self:?}", self.code())
    }
}
impl std::error::Error for HarvestUseError {}
impl From<WideError> for HarvestUseError {
    fn from(error: WideError) -> Self {
        Self::Arithmetic(error)
    }
}

impl PreparedHarvest {
    /// Quantify a proposed cut without changing or consuming the prepared cut.
    /// Stored f32 opening/residual densities are interpreted as exact binary
    /// fractions; neither rounded f64 summaries nor requested removals enter.
    pub fn exact_use(
        &self,
        stand_acres: &MeasuredQty,
        registry: &UnitRegistry,
        work_limit: u64,
    ) -> Result<ExactHarvestUse, HarvestUseError> {
        quantify(&self.report, stand_acres, registry, work_limit)
    }
}

impl CommittedHarvest {
    /// Quantify this already committed cut without cutting the residual stand again.
    pub fn exact_use(
        &self,
        stand_acres: &MeasuredQty,
        registry: &UnitRegistry,
        work_limit: u64,
    ) -> Result<ExactHarvestUse, HarvestUseError> {
        quantify(&self.report, stand_acres, registry, work_limit)
    }
}

fn encoding_allowance(context: &StepContext, area: &MeasuredQty) -> Result<usize, HarvestUseError> {
    let mut labels = 0usize;
    let mut bounded = |text: &str| -> Result<(), HarvestUseError> {
        if text.len() > MAX_LABEL_BYTES {
            return Err(HarvestUseError::ResourceLimit("context or method label"));
        }
        labels += text.len();
        Ok(())
    };
    bounded(context.list.stand.as_str())?;
    bounded(context.calendar.region().as_str())?;
    bounded(area.measurand().method.as_str())?;
    let classes = match &context.world {
        WorldKind::Sim { truth, .. } => {
            if truth.sealed_classes().len() > MAX_CLASSES {
                return Err(HarvestUseError::ResourceLimit("world class roster"));
            }
            bounded(truth.sealer().as_str())?;
            for class in truth.sealed_classes() {
                bounded(class.id())?;
            }
            truth.sealed_classes().len()
        }
        WorldKind::Shadow { tenant } | WorldKind::Real { tenant } => {
            bounded(tenant.as_str())?;
            0
        }
        WorldKind::Replay { .. } => 0,
    };
    // Four fractions have at most 128 limbs per component; their hex encodings
    // fit in 8,240 bytes. The remainder covers fixed context/unit/prescription
    // fields, all eight possible Replay anchor rows, and JSON escaping of labels.
    // Reserve before cloning/encoding; this is a logical allowance, not elapsed time.
    let bytes = 16_384 + 6 * labels + 128 * classes;
    if bytes > MAX_PROOF_BYTES {
        return Err(HarvestUseError::ResourceLimit("canonical proof bytes"));
    }
    Ok(bytes)
}

fn quantify(
    report: &HarvestReport,
    stand_acres: &MeasuredQty,
    registry: &UnitRegistry,
    work_limit: u64,
) -> Result<ExactHarvestUse, HarvestUseError> {
    WorkBudget::new(work_limit)?;
    if report.removals.len() > MAX_ROWS {
        return Err(HarvestUseError::ResourceLimit("removed record roster"));
    }
    if stand_acres.unit() != MeasUnit(9)
        || stand_acres.measurand().kind != QuantityKind::Area
        || !stand_acres.measurand().bases.is_empty()
    {
        return Err(HarvestUseError::AreaCoordinate);
    }
    if stand_acres.has_binary64_origin() {
        return Err(HarvestUseError::BinaryArea);
    }
    if stand_acres.fraction().is_zero() || stand_acres.fraction().is_negative() {
        return Err(HarvestUseError::NonPositiveArea);
    }
    let bytes_bound = encoding_allowance(&report.context, stand_acres)?;
    let reserved = (bytes_bound + report.removals.len()) as u64;
    let mut work = WorkBudget::new(work_limit.checked_sub(reserved).ok_or(
        HarvestUseError::ResourceLimit("row and encoding work allowance"),
    )?)?;
    let embedded = UnitRegistry::embedded().map_err(|_| HarvestUseError::AreaDefinition)?;
    let acre = embedded
        .row(MeasUnit(9))
        .ok_or(HarvestUseError::AreaDefinition)?;
    if registry.row(MeasUnit(9)) != Some(acre) || stand_acres.unit_definition() != acre {
        return Err(HarvestUseError::AreaDefinition);
    }

    let mut removed_tpa = WideFrac::integer(0);
    for row in &report.removals {
        let opening = exact32(row.opening.tpa, &mut work)?;
        let residual = exact32(row.residual_tpa, &mut work)?;
        let removed = opening.sub(&residual, &mut work)?;
        if removed.is_zero() || removed.is_negative() {
            return Err(HarvestUseError::InvalidRemoval);
        }
        removed_tpa = removed_tpa.add(&removed, &mut work)?;
    }
    let represented_stems = removed_tpa.mul(stand_acres.fraction(), &mut work)?;
    let treated_stand_acres = if removed_tpa.is_zero() {
        WideFrac::integer(0)
    } else {
        stand_acres.fraction().clone()
    };
    let bytes = canonical::encode(&obj([
        ("version", 1_u32.to_value()),
        ("context", context_value(&report.context)),
        ("source", report.source.to_value()),
        ("opening", Digest32(report.opening.0).to_value()),
        ("closing", Digest32(report.closing.0).to_value()),
        ("prescription", prescription_value(report.prescription)),
        (
            "waste",
            Value::str(match report.waste {
                WasteDisposition::LeaveOnSite => "LeaveOnSite",
                WasteDisposition::LopAndScatter => "LopAndScatter",
                WasteDisposition::PileAndBurn => "PileAndBurn",
                WasteDisposition::BiomassChip => "BiomassChip",
            }),
        ),
        (
            "stand_acres",
            obj([
                ("measurand", stand_acres.measurand().to_value()),
                ("unit", acre.id.to_value()),
                ("dimension", acre.dimension.to_value()),
                ("si", acre.si.to_value()),
                ("bases", acre.bases.to_value()),
                (
                    "fraction",
                    canonical::hex_bytes(&stand_acres.fraction().to_bytes()),
                ),
            ]),
        ),
        (
            "treated_stand_acres",
            canonical::hex_bytes(&treated_stand_acres.to_bytes()),
        ),
        ("removed_tpa", canonical::hex_bytes(&removed_tpa.to_bytes())),
        (
            "represented_stems",
            canonical::hex_bytes(&represented_stems.to_bytes()),
        ),
        ("removed_rows", (report.removals.len() as u64).to_value()),
    ]))
    .map_err(|_| HarvestUseError::Encoding)?;
    if bytes.len() > bytes_bound {
        return Err(HarvestUseError::ResourceLimit("canonical proof bytes"));
    }
    let digest = Digest32::derive("FFOREST-HARVEST-USE-1", &bytes);
    let work_used = reserved + work.used();
    Ok(ExactHarvestUse {
        context: report.context.clone(),
        source: report.source,
        opening: report.opening,
        closing: report.closing,
        stand_acres: stand_acres.clone(),
        treated_stand_acres,
        removed_tpa,
        represented_stems,
        removed_rows: report.removals.len(),
        work_used,
        remaining_work: work_limit - work_used,
        bytes,
        digest,
    })
}

fn exact32(value: f32, work: &mut WorkBudget) -> Result<WideFrac, HarvestUseError> {
    if !value.is_finite() || value < 0.0 {
        return Err(HarvestUseError::InvalidRemoval);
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

fn context_value(context: &StepContext) -> Value {
    obj([
        ("world", context.world.to_value()),
        ("landbase", context.landbase.to_value()),
        ("calendar", context.calendar.to_value()),
        ("from", context.from.to_value()),
        ("stand", context.list.stand.to_value()),
        ("realization", context.list.realization.to_value()),
        ("particle", context.list.particle.to_value()),
    ])
}

fn prescription_value(prescription: HarvestPrescription) -> Value {
    match prescription {
        HarvestPrescription::FromBelow { target } => {
            let (name, value) = match target {
                ResidualTarget::TreesPerAcre(value) => ("TreesPerAcre", value),
                ResidualTarget::BasalAreaFt2Ac(value) => ("BasalAreaFt2Ac", value),
            };
            obj([("FromBelow", obj([(name, value.to_value())]))])
        }
        HarvestPrescription::Proportional { removal_permille } => {
            obj([("Proportional", removal_permille.to_value())])
        }
        HarvestPrescription::FinalHarvest { retention_permille } => {
            obj([("FinalHarvest", retention_permille.to_value())])
        }
    }
}
