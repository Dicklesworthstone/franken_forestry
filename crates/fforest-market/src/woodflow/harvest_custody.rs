//! Committed harvest selections enter custody once in a supplied history.
//!
//! Selected quantities have already been weighted by removed trees and area.
//! Commercial outputs become landing lots; explicit waste remains measured
//! residue in the retained ingress receipt, without a product or disposal event.
//! This bridge establishes neither whole-tree fibre balance nor legal authority.

use super::{
    BuckDestination, CustodyHarvestReceipt, CustodyLocation, CustodyLot, CustodyStage,
    CustodyState, CutLotInput, HaulError, HaulEvidence, MAX_CUSTODY_LOTS,
    custody::harvest::forest_boundary_identity,
    harvest_bucking::HarvestBuckingReport,
};
use crate::market::products::{quantity_record, same_coordinate};
use fforest_claim::claim::evidence;
use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    ids::{Digest32, EvidenceRef, LotId, NodeRef},
    money::wide::{WideFrac, WorkBudget},
    time::ForestTime,
    units::{MeasuredQty, UnitRegistry},
};
use fforest_growth::{
    harvest::{HarvestPrescription, HarvestReport, ResidualTarget, WasteDisposition},
    projection::StepContext,
    state::{TreeOrigin, TreeRecord},
};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_HARVEST_CUSTODY_BYTES: usize = 16 * 1024 * 1024;

/// Landing and availability are supplied declarations. Cut time, world, product,
/// physical quantity and selected destination come only from the immutable report.
pub struct HarvestCustodyRequest<'a> {
    pub opening: &'a CustodyState,
    pub harvest: &'a HarvestBuckingReport,
    pub landing: &'a NodeRef,
    pub available_at: ForestTime,
    pub as_of: ForestTime,
    pub evidence: &'a HaulEvidence,
}

/// A positive selected commercial output, still on the landing. A planned
/// destination does not imply a route, acceptance, dispatch or payment.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HarvestCustodyLot {
    lot: LotId,
    record: u32,
    stem: Digest32,
    arc: Digest32,
    destination: BuckDestination,
    quantity: MeasuredQty,
}
impl HarvestCustodyLot {
    pub fn lot(&self) -> LotId { self.lot }
    pub fn record(&self) -> u32 { self.record }
    pub fn stem(&self) -> Digest32 { self.stem }
    pub fn arc(&self) -> Digest32 { self.arc }
    pub fn destination(&self) -> &BuckDestination { &self.destination }
    pub fn quantity(&self) -> &MeasuredQty { &self.quantity }
}

/// A selected explicit waste segment. It is retained separately from sale lots
/// and has no invented SKU. The harvest's disposition is only a declaration;
/// this receipt does not execute removal, burning, loss or biomass sale.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HarvestCustodyWaste {
    record: u32,
    stem: Digest32,
    arc: Digest32,
    from_mm: u32,
    to_mm: u32,
    quantity: MeasuredQty,
}
impl HarvestCustodyWaste {
    pub fn record(&self) -> u32 { self.record }
    pub fn stem(&self) -> Digest32 { self.stem }
    pub fn arc(&self) -> Digest32 { self.arc }
    pub fn from_mm(&self) -> u32 { self.from_mm }
    pub fn to_mm(&self) -> u32 { self.to_mm }
    pub fn quantity(&self) -> &MeasuredQty { &self.quantity }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HarvestCustodyReport {
    opening: Digest32,
    occurrence: Digest32,
    harvest: Digest32,
    bucking: Digest32,
    ingress: Digest32,
    next: CustodyState,
    lots: Vec<HarvestCustodyLot>,
    waste: Vec<HarvestCustodyWaste>,
    commercial: MeasuredQty,
    retained_waste: MeasuredQty,
    selected: MeasuredQty,
    zero_product_arcs: usize,
    bytes: Vec<u8>,
    digest: Digest32,
    work_used: u64,
}
impl HarvestCustodyReport {
    pub fn opening(&self) -> Digest32 { self.opening }
    pub fn occurrence(&self) -> Digest32 { self.occurrence }
    pub fn harvest(&self) -> Digest32 { self.harvest }
    pub fn bucking(&self) -> Digest32 { self.bucking }
    pub fn ingress(&self) -> Digest32 { self.ingress }
    pub fn state(&self) -> &CustodyState { &self.next }
    pub fn into_state(self) -> CustodyState { self.next }
    pub fn lots(&self) -> &[HarvestCustodyLot] { &self.lots }
    pub fn waste(&self) -> &[HarvestCustodyWaste] { &self.waste }
    pub fn commercial_quantity(&self) -> &MeasuredQty { &self.commercial }
    pub fn retained_waste(&self) -> &MeasuredQty { &self.retained_waste }
    pub fn selected_quantity(&self) -> &MeasuredQty { &self.selected }
    /// Zero commercial quantities remain in the ingress receipt but create no lot.
    pub fn zero_product_arcs(&self) -> usize { self.zero_product_arcs }
    pub fn p8_bytes(&self) -> &[u8] { &self.bytes }
    pub fn digest(&self) -> Digest32 { self.digest }
    pub fn work_used(&self) -> u64 { self.work_used }
}

fn error(code: u16, field: &str, detail: &str) -> HaulError {
    HaulError::new(code, field, detail)
}
fn encode(value: Value) -> Result<Vec<u8>, HaulError> {
    let bytes = canonical::encode(&value)?;
    if bytes.len() > MAX_HARVEST_CUSTODY_BYTES {
        return Err(error(242, "harvest.custody.bytes", "ingress receipt exceeds 16 MiB"));
    }
    Ok(bytes)
}
fn quantity(value: &MeasuredQty, registry: &UnitRegistry) -> Result<Value, HaulError> {
    quantity_record(value, registry).map_err(|e| HaulError::new(e.code().0, e.field(), e.detail()))
}
fn context(value: &StepContext) -> Value {
    obj([
        ("world", value.world.to_value()),
        ("landbase", value.landbase.to_value()),
        ("calendar", value.calendar.to_value()),
        ("from", value.from.to_value()),
        ("stand", value.list.stand.to_value()),
        ("realization", value.list.realization.to_value()),
        ("particle", value.list.particle.to_value()),
    ])
}
fn tree(value: TreeRecord) -> Value {
    obj([
        ("record", value.rec_id.to_value()),
        ("species", value.species.to_value()),
        ("origin", Value::str(match value.origin.origin() {
            TreeOrigin::Planted => "Planted",
            TreeOrigin::Natural => "Natural",
            TreeOrigin::Ingrowth => "Ingrowth",
        })),
        ("cohort", value.origin.cohort().to_value()),
        ("dbh_in_f32_bits", value.dbh_in.to_bits().to_value()),
        ("ht_ft_f32_bits", value.ht_ft.to_bits().to_value()),
        ("tpa_f32_bits", value.tpa.to_bits().to_value()),
        ("crown_ratio_percent", value.cr_pct.to_value()),
        ("defect", value.defect.to_value()),
        ("damage", value.damage.to_value()),
    ])
}
fn physical(value: &HarvestReport) -> Value {
    let prescription = match value.prescription {
        HarvestPrescription::FromBelow { target } => {
            let (kind, number) = match target {
                ResidualTarget::TreesPerAcre(n) => ("TreesPerAcre", n),
                ResidualTarget::BasalAreaFt2Ac(n) => ("BasalAreaFt2Ac", n),
            };
            obj([("FromBelow", obj([(kind, number.to_bits().to_value())]))])
        }
        HarvestPrescription::Proportional { removal_permille } =>
            obj([("Proportional", removal_permille.to_value())]),
        HarvestPrescription::FinalHarvest { retention_permille } =>
            obj([("FinalHarvest", retention_permille.to_value())]),
    };
    let s = value.summary;
    obj([
        ("context", context(&value.context)),
        ("opening", Digest32(value.opening.0).to_value()),
        ("closing", Digest32(value.closing.0).to_value()),
        ("source", value.source.to_value()),
        ("prescription", prescription),
        ("waste_disposition", Value::str(match value.waste {
            WasteDisposition::LeaveOnSite => "LeaveOnSite",
            WasteDisposition::LopAndScatter => "LopAndScatter",
            WasteDisposition::PileAndBurn => "PileAndBurn",
            WasteDisposition::BiomassChip => "BiomassChip",
        })),
        ("summary_f64_bits", obj([
            ("opening_tpa", s.opening_tpa.to_bits().to_value()),
            ("removed_tpa", s.removed_tpa.to_bits().to_value()),
            ("residual_tpa", s.residual_tpa.to_bits().to_value()),
            ("opening_ba_ft2_ac", s.opening_ba_ft2_ac.to_bits().to_value()),
            ("removed_ba_ft2_ac", s.removed_ba_ft2_ac.to_bits().to_value()),
            ("residual_ba_ft2_ac", s.residual_ba_ft2_ac.to_bits().to_value()),
            ("tpa_rounding", s.tpa_rounding.to_bits().to_value()),
            ("ba_rounding_ft2_ac", s.ba_rounding_ft2_ac.to_bits().to_value()),
        ])),
        ("removals", Value::Array(value.removals.iter().map(|row| obj([
            ("opening_record", tree(row.opening)),
            ("residual_tpa_f32_bits", row.residual_tpa.to_bits().to_value()),
            ("removed_tpa_f64_bits", row.removed_tpa.to_bits().to_value()),
        ])).collect())),
        ("packing", Value::Array(value.packing.iter().map(|row| obj([
            ("record", row.rec_id.to_value()),
            ("tpa_f64_bits", row.tpa.to_bits().to_value()),
        ])).collect())),
    ])
}

/// Extend an immutable custody history with one completed harvest selection.
/// The opening-context fence survives all ordinary custody transitions and
/// rejects a second selection from the same physical opening, even when prices,
/// profile evidence, product assignment, landing or availability have changed.
/// Durable uniqueness across independent histories remains ledger-owned.
pub fn receive_harvest_custody(
    request: &HarvestCustodyRequest<'_>,
    registry: &UnitRegistry,
    work_limit: u64,
) -> Result<HarvestCustodyReport, HaulError> {
    WorkBudget::new(work_limit)?;
    let h = request.harvest.harvest();
    let cut_at = h.context.from;
    if &h.context.world != request.opening.context().world() {
        return Err(error(114, "harvest.custody.world", "complete harvest and custody worlds differ"));
    }
    if request.landing.as_str().len() > 1024 {
        return Err(error(242, "harvest.custody.landing", "landing label exceeds 1024 bytes"));
    }
    canonical::to_bytes(request.landing)?;
    canonical::to_bytes(&request.evidence.class)?;
    if request.available_at < cut_at {
        return Err(error(210, "harvest.custody.available_at", "cut stock cannot be available before the cut"));
    }
    if request.available_at > request.as_of {
        return Err(error(108, "harvest.custody.available_at", "harvest observation is unavailable at as_of"));
    }
    let patterns = request.harvest.bucking().stems();
    let count = patterns.iter().try_fold(0usize, |n, row| n.checked_add(row.optimal().arcs().len()))
        .ok_or_else(|| error(242, "harvest.custody.rows", "selected row count overflows"))?;
    if count > MAX_CUSTODY_LOTS {
        return Err(error(242, "harvest.custody.rows", "selected outputs exceed 4096 rows"));
    }
    let shape = count + h.removals.len() + request.opening.origin_lots().len()
        + request.opening.harvest_ingress_count();
    let remaining = work_limit.checked_sub(shape as u64)
        .ok_or_else(|| error(242, "harvest.custody.work", "work exhausted by selected roster"))?;
    let mut work = WorkBudget::new(remaining)?;
    let occurrence = Digest32::derive("FFOREST-HARVEST-CUSTODY-OCCURRENCE-1", &encode(obj([
        ("context", context(&h.context)),
        ("opening", Digest32(h.opening.0).to_value()),
    ]))?);
    if request.opening.harvest_receipts().contains_key(&occurrence) {
        return Err(error(218, "harvest.custody.occurrence", "this physical opening has already entered the supplied history"));
    }
    let physical = physical(h);
    let harvest = Digest32::derive("FFOREST-PHYSICAL-HARVEST-1", &encode(physical.clone())?);
    let opening = request.opening.digest()?;
    let class = evidence::meet(request.harvest.evidence(), &request.evidence.class);
    let lineages: BTreeMap<_, _> = request.harvest.lineage().iter().map(|l| (l.stem(), l)).collect();
    if lineages.len() != patterns.len() {
        return Err(error(218, "harvest.custody.lineage", "selected stems and physical lineage differ"));
    }
    let mut seen = BTreeSet::new();
    let mut new_lots = Vec::new();
    let mut links = Vec::new();
    let mut waste = Vec::new();
    let mut selected_rows = Vec::new();
    let mut commercial = WideFrac::integer(0);
    let mut residue = WideFrac::integer(0);
    let mut selected = WideFrac::integer(0);
    let mut zero_product_arcs = 0;
    for result in patterns {
        let pattern = result.optimal();
        let lineage = lineages.get(&pattern.stem())
            .ok_or_else(|| error(218, "harvest.custody.lineage", "selected stem has no physical removal"))?;
        if !seen.insert(pattern.stem())
            || pattern.draw() != h.context.list.realization
            || pattern.weight() != lineage.represented_stems()
        {
            return Err(error(218, "harvest.custody.lineage", "selected draw, weight or stem occurrence differs"));
        }
        for arc in pattern.arcs() {
            let q = arc.quantity();
            same_coordinate(q, request.opening.context().coordinate(), registry)
                .map_err(|e| HaulError::new(e.code().0, e.field(), e.detail()))?;
            let quantity_value = quantity(q, registry)?;
            selected = selected.add(q.fraction(), &mut work)?;
            let mut lot_id = None;
            let destination = if let Some(destination) = arc.destination() {
                commercial = commercial.add(q.fraction(), &mut work)?;
                if q.fraction().is_zero() {
                    zero_product_arcs += 1;
                } else {
                    let id = LotId(Digest32::derive("FFOREST-HARVEST-CUSTODY-LOT-1", &encode(obj([
                        ("occurrence", occurrence.to_value()),
                        ("record", lineage.record().to_value()),
                        ("from_mm", arc.from_mm().to_value()),
                        ("to_mm", arc.to_mm().to_value()),
                    ]))?));
                    let lot = CustodyLot::new(CutLotInput {
                        id,
                        world: h.context.world.clone(),
                        product: destination.product,
                        quantity: q.clone(),
                        location: CustodyLocation { node: request.landing.clone(), stage: CustodyStage::Landing },
                        cut_at,
                        created_at: cut_at,
                        available_at: request.available_at,
                        source: HaulEvidence {
                            source: EvidenceRef { digest: h.source },
                            class: evidence::meet(&class, arc.evidence()),
                        },
                    }, registry)?;
                    links.push(HarvestCustodyLot {
                        lot: id,
                        record: lineage.record(),
                        stem: pattern.stem(),
                        arc: arc.source(),
                        destination: destination.clone(),
                        quantity: q.clone(),
                    });
                    new_lots.push(lot);
                    lot_id = Some(id);
                }
                obj([
                    ("outlet", destination.outlet.to_value()),
                    ("product", destination.product.to_value()),
                ])
            } else {
                residue = residue.add(q.fraction(), &mut work)?;
                waste.push(HarvestCustodyWaste {
                    record: lineage.record(),
                    stem: pattern.stem(),
                    arc: arc.source(),
                    from_mm: arc.from_mm(),
                    to_mm: arc.to_mm(),
                    quantity: q.clone(),
                });
                Value::Null
            };
            selected_rows.push(obj([
                ("record", lineage.record().to_value()),
                ("stem", pattern.stem().to_value()),
                ("profile", lineage.profile().to_value()),
                ("arc", arc.source().to_value()),
                ("from_mm", arc.from_mm().to_value()),
                ("to_mm", arc.to_mm().to_value()),
                ("destination", destination),
                ("lot", lot_id.to_value()),
                ("quantity", quantity_value),
                ("evidence", arc.evidence().to_value()),
            ]));
        }
    }
    if commercial.add(&residue, &mut work)? != selected {
        return Err(error(165, "harvest.custody.balance", "commercial output plus retained waste must equal selected measured output"));
    }
    let measure = |value| MeasuredQty::from_fraction(
        value, request.opening.context().unit(), request.opening.context().measurand().clone(), registry,
    ).map_err(HaulError::from);
    let commercial = measure(commercial)?;
    let retained_waste = measure(residue)?;
    let selected = measure(selected)?;
    let bytes = encode(obj([
        ("method", Value::str("harvest-custody-ingress-v1")),
        ("opening_custody", opening.to_value()),
        ("occurrence", occurrence.to_value()),
        ("harvest", harvest.to_value()),
        ("physical_report", physical),
        ("bucking", request.harvest.digest().to_value()),
        ("bucking_inputs", request.harvest.inputs().to_value()),
        ("landing", request.landing.to_value()),
        ("cut_at", cut_at.to_value()),
        ("available_at", request.available_at.to_value()),
        ("as_of", request.as_of.to_value()),
        ("source", request.evidence.source.digest.to_value()),
        ("evidence", class.to_value()),
        ("selected", Value::Array(selected_rows)),
        ("commercial_quantity", quantity(&commercial, registry)?),
        ("retained_waste", quantity(&retained_waste, registry)?),
        ("selected_quantity", quantity(&selected, registry)?),
        ("zero_product_arcs", (zero_product_arcs as u64).to_value()),
        ("label", Value::str("selected measured outputs only; retained waste is not commercial stock or an executed disposal")),
    ]))?;
    let ingress = Digest32::derive("FFOREST-HARVEST-CUSTODY-INGRESS-1", &bytes);
    let receipt = CustodyHarvestReceipt {
        occurrence,
        forest_boundary: forest_boundary_identity(request.harvest)?,
        opening_records: Digest32(h.opening.0),
        closing_records: Digest32(h.closing.0),
        harvest,
        bucking: request.harvest.digest(),
        cut_at,
        lots: new_lots.iter().map(CustodyLot::id).collect(),
        retained_waste: retained_waste.clone(),
        bytes,
        digest: ingress,
    };
    let next = request.opening.receive_harvest_inner(
        receipt, cut_at, request.as_of, &new_lots, &class, registry, &mut work,
    )?;
    let bytes = encode(obj([
        ("method", Value::str("harvest-custody-report-v1")),
        ("opening", opening.to_value()),
        ("ingress", ingress.to_value()),
        ("closing", next.digest()?.to_value()),
    ]))?;
    let digest = Digest32::derive("FFOREST-HARVEST-CUSTODY-REPORT-1", &bytes);
    Ok(HarvestCustodyReport {
        opening, occurrence, harvest, bucking: request.harvest.digest(), ingress, next,
        lots: links, waste, commercial, retained_waste, selected, zero_product_arcs,
        bytes, digest, work_used: shape as u64 + work.used(),
    })
}
