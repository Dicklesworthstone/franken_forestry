//! Committed harvest patterns become exact, source-preserving cut stock.
//!
//! Only `HarvestBuckingReport` authorizes this bridge. Its optimal selected arcs
//! already include the exact removed-density expansion; quantities are copied,
//! never multiplied again. A physical-cut identity survives every custody
//! replay and excludes prices, profiles, area and landing declarations, so a
//! second economic interpretation of the same debit cannot add more stock.
//! Cuts on one forest boundary must also form a single opening-to-residual
//! chain: alternative prescriptions cannot spend the same opening twice.
//! This is a pure scenario transition, not a global replay service or proof of
//! a field operation, title, delivery, grade or disposal permission.

mod record;

use super::*;
use crate::woodflow::{
    bucking::{BuckDestination, BuckPattern},
    harvest_bucking::{HarvestBuckingReport, HarvestStemLineage},
};
use fforest_core::{
    canonical::{Value, obj},
    ids::EvidenceRef,
    units::Ratio,
};

/// Supplied landing and source-availability declaration for this physical cut.
/// Cut time itself comes from the committed harvest's `StepContext::from`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HarvestStockRequest {
    pub landing: NodeRef,
    pub created_at: ForestTime,
    pub available_at: ForestTime,
    pub as_of: ForestTime,
    /// Positive cut-to-waste arcs need an explicit physical product identity.
    /// They remain on hand; this identity does not declare a disposal event.
    pub waste_product: Option<Digest32>,
    pub evidence: HaulEvidence,
}

/// One selected arc with its exact weighted quantity and original tree lineage.
/// Zero-quantity waste remains a receipt line and creates no zero-sized lot.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HarvestStockLine {
    record: u32,
    stem: Digest32,
    profile: Digest32,
    pattern: Digest32,
    arc: Digest32,
    from_mm: u32,
    to_mm: u32,
    represented_stems: Ratio,
    destination: Option<BuckDestination>,
    product: Option<Digest32>,
    lot: Option<LotId>,
    quantity: MeasuredQty,
    evidence: EvidenceClass,
    bytes: Vec<u8>,
    digest: Digest32,
}
impl HarvestStockLine {
    pub fn record(&self) -> u32 {
        self.record
    }
    pub fn stem(&self) -> Digest32 {
        self.stem
    }
    pub fn profile(&self) -> Digest32 {
        self.profile
    }
    pub fn pattern(&self) -> Digest32 {
        self.pattern
    }
    pub fn arc(&self) -> Digest32 {
        self.arc
    }
    pub fn from_mm(&self) -> u32 {
        self.from_mm
    }
    pub fn to_mm(&self) -> u32 {
        self.to_mm
    }
    pub fn represented_stems(&self) -> Ratio {
        self.represented_stems
    }
    /// Planned destination, never an assertion that delivery occurred.
    pub fn destination(&self) -> Option<&BuckDestination> {
        self.destination.as_ref()
    }
    pub fn product(&self) -> Option<Digest32> {
        self.product
    }
    pub fn lot(&self) -> Option<LotId> {
        self.lot
    }
    pub fn quantity(&self) -> &MeasuredQty {
        &self.quantity
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

/// Retained in `CustodyState`, including after every source lot has exited.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HarvestStockReceipt {
    physical_cut: Digest32,
    forest_boundary: Digest32,
    opening_records: Digest32,
    closing_records: Digest32,
    harvest: Digest32,
    cut_at: ForestTime,
    created_at: ForestTime,
    available_at: ForestTime,
    lines: Vec<HarvestStockLine>,
    evidence: EvidenceClass,
    bytes: Vec<u8>,
    digest: Digest32,
}
impl HarvestStockReceipt {
    pub fn physical_cut(&self) -> Digest32 {
        self.physical_cut
    }
    /// Complete world/list/calendar/date context, excluding the prescription.
    pub fn forest_boundary(&self) -> Digest32 {
        self.forest_boundary
    }
    pub fn opening_records(&self) -> Digest32 {
        self.opening_records
    }
    pub fn closing_records(&self) -> Digest32 {
        self.closing_records
    }
    pub fn harvest(&self) -> Digest32 {
        self.harvest
    }
    pub fn cut_at(&self) -> ForestTime {
        self.cut_at
    }
    pub fn created_at(&self) -> ForestTime {
        self.created_at
    }
    pub fn available_at(&self) -> ForestTime {
        self.available_at
    }
    pub fn lines(&self) -> &[HarvestStockLine] {
        &self.lines
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HarvestStockBalance {
    pub product: Digest32,
    pub opening: MeasuredQty,
    pub admitted: MeasuredQty,
    pub closing: MeasuredQty,
}

/// All-or-none admission result. The supplied opening state is never mutated.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HarvestStockTransition {
    opening: Digest32,
    physical_cut: Digest32,
    next: CustodyState,
    balances: Vec<HarvestStockBalance>,
    bytes: Vec<u8>,
    digest: Digest32,
    work_used: u64,
}
impl HarvestStockTransition {
    pub fn opening_digest(&self) -> Digest32 {
        self.opening
    }
    pub fn admission(&self) -> &HarvestStockReceipt {
        &self.next.harvest_admissions[&self.physical_cut]
    }
    pub fn next_state(&self) -> &CustodyState {
        &self.next
    }
    pub fn into_next_state(self) -> CustodyState {
        self.next
    }
    pub fn balances(&self) -> &[HarvestStockBalance] {
        &self.balances
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
}

fn fail(code: u16, field: &str, detail: &str) -> HaulError {
    HaulError::new(code, field, detail)
}

/// A physical debit is independent of the economic run, profile, area, source
/// label and landing used to describe its output. The full physical context,
/// including world, realization, date and tree-list boundaries, remains bound.
pub fn physical_cut_identity(harvest: &HarvestBuckingReport) -> Result<Digest32, HaulError> {
    record::physical_cut(harvest)
}

pub(in crate::woodflow) fn forest_boundary_identity(
    harvest: &HarvestBuckingReport,
) -> Result<Digest32, HaulError> {
    record::forest_boundary(harvest)
}

fn check_pattern(
    pattern: &BuckPattern,
    lineage: &HarvestStemLineage,
    draw: u32,
) -> Result<(), HaulError> {
    if pattern.draw() != draw || pattern.weight() != lineage.represented_stems() {
        return Err(fail(
            218,
            "harvest.stock.pattern",
            "selected pattern differs from its committed removed-cohort lineage",
        ));
    }
    let mut cursor = pattern.start_mm();
    for arc in pattern.arcs() {
        if arc.from_mm() != cursor || arc.to_mm() <= cursor {
            return Err(fail(
                218,
                "harvest.stock.path",
                "selected pattern is not a complete ordered path",
            ));
        }
        cursor = arc.to_mm();
    }
    if cursor != pattern.terminal_mm() {
        return Err(fail(
            218,
            "harvest.stock.path",
            "selected pattern omits a terminal segment",
        ));
    }
    Ok(())
}

fn totals<'a>(
    lots: impl Iterator<Item = &'a CustodyLot>,
    work: &mut WorkBudget,
) -> Result<BTreeMap<Digest32, WideFrac>, HaulError> {
    let mut totals = BTreeMap::new();
    for lot in lots {
        let value = totals
            .entry(lot.product())
            .or_insert_with(|| WideFrac::integer(0));
        *value = value.add(lot.quantity().fraction(), work)?;
    }
    Ok(totals)
}

/// Add the entire selected optimal pattern of every removed cohort to custody.
/// Existing stock, retired IDs, source cohorts, event history and exits survive
/// unchanged. All positive waste stays on hand until an explicit later event.
/// Failure yields no next state and cannot consume a cut or create partial lots.
pub fn admit_harvest_stock(
    opening: &CustodyState,
    harvest: &HarvestBuckingReport,
    request: &HarvestStockRequest,
    registry: &UnitRegistry,
    work_limit: u64,
) -> Result<HarvestStockTransition, HaulError> {
    WorkBudget::new(work_limit)?;
    opening.context.validate(registry)?;
    let physical = harvest.harvest();
    if opening.context.world() != &physical.context.world {
        return Err(fail(
            308,
            "harvest.stock.world",
            "custody and committed harvest must identify the complete same world",
        ));
    }
    let physical_cut = physical_cut_identity(harvest)?;
    if opening.harvest_admissions.contains_key(&physical_cut) {
        return Err(fail(
            218,
            "harvest.stock.duplicate",
            "this physical cut was already admitted; economic re-bucking cannot create more stock",
        ));
    }
    let forest_boundary = forest_boundary_identity(harvest)?;
    let opening_records = Digest32(physical.opening.0);
    let closing_records = Digest32(physical.closing.0);
    opening.check_harvest_boundary(forest_boundary, opening_records)?;
    if physical.context.from < opening.at
        || request.created_at < physical.context.from
        || request.available_at < request.created_at
        || request.as_of < request.available_at
        || request.as_of < opening.as_of
    {
        return Err(fail(
            210,
            "harvest.stock.time",
            "require opening time <= cut <= creation <= source availability <= as-of, with nonregressing as-of",
        ));
    }
    if request.landing.as_str().len() > 1024 {
        return Err(limit("harvest.stock.landing"));
    }
    canonical::to_bytes(&request.landing)?;
    source(&request.evidence)?;
    let patterns = harvest.bucking().stems();
    let count: usize = patterns.iter().map(|s| s.optimal().arcs().len()).sum();
    let positives = patterns
        .iter()
        .flat_map(|s| s.optimal().arcs())
        .filter(|a| !a.quantity().fraction().is_zero())
        .count();
    if count == 0
        || count > MAX_CUSTODY_LOTS
        || opening.harvest_ingress_count() >= MAX_CUSTODY_LOTS
        || opening
            .origins
            .len()
            .checked_add(positives)
            .is_none_or(|n| n > MAX_CUSTODY_LOTS)
        || opening
            .seen_lots
            .len()
            .checked_add(positives)
            .is_none_or(|n| n > MAX_CUSTODY_LOTS)
    {
        return Err(limit("harvest.stock.lots"));
    }
    // Refuse large repeated world descriptions before allocating any lot copies.
    let opening_bytes = opening.p8_bytes()?;
    let world_bytes = canonical::to_bytes(&physical.context.world)?;
    if world_bytes
        .len()
        .checked_mul(positives.saturating_mul(2))
        .and_then(|n| n.checked_add(opening_bytes.len()))
        .is_none_or(|n| n > MAX_CUSTODY_RECORD_BYTES)
    {
        return Err(limit("harvest.stock.world_copies"));
    }
    let shape = count
        + patterns.len()
        + opening.origins.len()
        + opening.active.len()
        + opening.exits.len()
        + opening.history.len()
        + opening.harvest_ingress_count();
    let remaining = work_limit
        .checked_sub(shape as u64)
        .ok_or_else(|| limit("harvest.stock.work"))?;
    let mut work = WorkBudget::new(remaining)?;
    events::check_cohorts(opening, registry, &mut work)?;
    let lineage: BTreeMap<_, _> = harvest.lineage().iter().map(|l| (l.stem(), l)).collect();
    if lineage.len() != patterns.len() || lineage.len() != harvest.lineage().len() {
        return Err(fail(
            218,
            "harvest.stock.lineage",
            "every selected pattern needs exactly one removed-record lineage",
        ));
    }
    let class = evidence::meet(
        &EvidenceClass::Derived,
        &evidence::meet(harvest.evidence(), &request.evidence.class),
    );
    let mut lines = Vec::with_capacity(count);
    let mut lots = Vec::with_capacity(positives);
    let mut new_ids = BTreeSet::new();
    let mut line_bytes = 0usize;
    let mut lot_bytes = 0usize;
    for result in patterns {
        let pattern = result.optimal();
        let lineage = lineage.get(&pattern.stem()).ok_or_else(|| {
            fail(
                218,
                "harvest.stock.lineage",
                "selected stem is absent from the removed-record lineage",
            )
        })?;
        check_pattern(pattern, lineage, physical.context.list.realization)?;
        let pattern_id = record::pattern(harvest, pattern)?;
        for arc in pattern.arcs() {
            let positive = !arc.quantity().fraction().is_zero();
            opening
                .context
                .quantity(arc.quantity(), registry, arc.destination().is_some())?;
            let product = arc
                .destination()
                .map(|d| d.product)
                .or(request.waste_product);
            if positive && product.is_none() {
                return Err(fail(
                    218,
                    "harvest.stock.waste_product",
                    "positive waste must retain a supplied physical product identity; it cannot disappear",
                ));
            }
            let lot = positive
                .then(|| record::lot(physical_cut, lineage.record(), arc.from_mm(), arc.to_mm()))
                .transpose()?;
            if lot.is_some_and(|id| opening.seen_lots.contains(&id) || !new_ids.insert(id)) {
                return Err(fail(
                    218,
                    "harvest.stock.lot",
                    "source lot identity is already present or repeats within the selected patterns",
                ));
            }
            let evidence = evidence::meet(&class, arc.evidence());
            let mut line = HarvestStockLine {
                record: lineage.record(),
                stem: pattern.stem(),
                profile: lineage.profile(),
                pattern: pattern_id,
                arc: arc.source(),
                from_mm: arc.from_mm(),
                to_mm: arc.to_mm(),
                represented_stems: lineage.represented_stems(),
                destination: arc.destination().cloned(),
                product,
                lot,
                quantity: arc.quantity().clone(),
                evidence,
                bytes: Vec::new(),
                digest: Digest32([0; 32]),
            };
            line.bytes = record::line(
                physical_cut,
                harvest.digest(),
                &line,
                lineage.removed_tpa(),
                registry,
            )?;
            line_bytes = line_bytes
                .checked_add(line.bytes.len())
                .filter(|n| *n <= MAX_CUSTODY_RECORD_BYTES)
                .ok_or_else(|| limit("harvest.stock.lines"))?;
            line.digest = Digest32::derive("FFOREST-HARVEST-STOCK-LINE-1", &line.bytes);
            if let Some(id) = lot {
                let value = CustodyLot::new(
                    CutLotInput {
                        id,
                        world: physical.context.world.clone(),
                        product: product.expect("positive product checked"),
                        quantity: arc.quantity().clone(),
                        location: CustodyLocation {
                            node: request.landing.clone(),
                            stage: CustodyStage::Landing,
                        },
                        cut_at: physical.context.from,
                        created_at: request.created_at,
                        available_at: request.available_at,
                        source: HaulEvidence {
                            source: EvidenceRef {
                                digest: line.digest,
                            },
                            class: line.evidence.clone(),
                        },
                    },
                    registry,
                )?;
                lot_bytes = lot_bytes
                    .checked_add(value.p8_bytes()?.len())
                    .filter(|n| *n <= MAX_CUSTODY_RECORD_BYTES / 2)
                    .ok_or_else(|| limit("harvest.stock.lots"))?;
                lots.push(value);
            }
            lines.push(line);
        }
    }
    lines.sort_by_key(|line| (line.record, line.from_mm, line.to_mm));
    let receipt_bytes = record::receipt(
        physical_cut,
        forest_boundary,
        harvest,
        request,
        &lines,
        &class,
    )?;
    let receipt = HarvestStockReceipt {
        physical_cut,
        forest_boundary,
        opening_records,
        closing_records,
        harvest: harvest.digest(),
        cut_at: physical.context.from,
        created_at: request.created_at,
        available_at: request.available_at,
        lines,
        evidence: class.clone(),
        digest: Digest32::derive("FFOREST-HARVEST-STOCK-ADMISSION-1", &receipt_bytes),
        bytes: receipt_bytes,
    };
    if opening_bytes
        .len()
        .checked_add(receipt.bytes.len())
        .and_then(|n| lot_bytes.checked_mul(2).and_then(|l| n.checked_add(l)))
        .is_none_or(|n| n > MAX_CUSTODY_RECORD_BYTES)
    {
        return Err(limit("harvest.stock.receipt"));
    }
    let opening_sums = totals(opening.active.values(), &mut work)?;
    let admitted_sums = totals(lots.iter(), &mut work)?;
    let mut next = opening.clone();
    for lot in lots {
        next.seen_lots.insert(lot.id());
        next.origins.insert(lot.id(), lot.clone());
        next.active.insert(lot.id(), lot);
    }
    next.harvest_admissions.insert(physical_cut, receipt);
    next.at = request.created_at;
    next.as_of = request.as_of;
    next.evidence = evidence::meet(&next.evidence, &class);
    events::check_cohorts(&next, registry, &mut work)?;
    let closing_sums = totals(next.active.values(), &mut work)?;
    let products: BTreeSet<_> = opening_sums
        .keys()
        .chain(admitted_sums.keys())
        .copied()
        .collect();
    let zero = WideFrac::integer(0);
    let mut balances = Vec::with_capacity(products.len());
    for product in products {
        let before = opening_sums.get(&product).unwrap_or(&zero);
        let admitted = admitted_sums.get(&product).unwrap_or(&zero);
        let after = closing_sums.get(&product).unwrap_or(&zero);
        if before.add(admitted, &mut work)? != *after {
            return Err(conservation("harvest.stock.balance"));
        }
        balances.push(HarvestStockBalance {
            product,
            opening: next.context.measured(before.clone(), registry)?,
            admitted: next.context.measured(admitted.clone(), registry)?,
            closing: next.context.measured(after.clone(), registry)?,
        });
    }
    let opening_digest = opening.digest()?;
    let work_used = shape as u64 + work.used();
    let bytes = record::transition(
        opening_digest,
        &next,
        physical_cut,
        &balances,
        work_used,
        registry,
    )?;
    Ok(HarvestStockTransition {
        opening: opening_digest,
        physical_cut,
        next,
        balances,
        digest: Digest32::derive("FFOREST-HARVEST-STOCK-TRANSITION-1", &bytes),
        bytes,
        work_used,
    })
}
