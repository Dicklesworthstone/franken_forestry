//! Compile supplied, measured log alternatives into qualified cut arcs.
//!
//! Geometry, log quantities and whole-log price components are explicit. This
//! adapter checks trim/kerf consumption, product eligibility, current standard
//! editions and all money/quantity admissions before constructing any result.
//! It neither generates taper nor renders a log rule or a rate-valued matrix.

use super::{
    BuckArc, BuckArcInput, BuckDestination, BuckingContext, HaulError, HaulEvidence,
    MAX_BUCKING_ARCS, MAX_BUCKING_ARCS_PER_STEM, MAX_BUCKING_INPUT_BYTES, MAX_BUCKING_STEMS,
    MAX_BUCKING_VERTICES, MoneyContext, QuantityContext, SuppliedStem,
};
use crate::market::products::{
    LogFacts, ProductError, ProductEvidence, ProductRegistry, UnmetRequirement, digest,
    proof_record, quantity_record, same_coordinate,
};
use fforest_claim::claim::evidence;
use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    ids::{Digest32, EvidenceRef, MarketNodeId},
    money::{Money, wide::WorkBudget},
    units::{EvidenceClass, MeasuredQty, Ratio},
};
use std::collections::{BTreeMap, BTreeSet};

/// One explicitly supplied segment, at weight one. `to_mm` includes both trim
/// and kerf; `facts.len_mm` is the usable commercial length. The quantity is a
/// supplied per-log scale, not geometry converted using an invented density.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LogCandidate {
    pub id: Digest32,
    pub from_mm: u32,
    pub to_mm: u32,
    pub trim_mm: u32,
    pub kerf_mm: u32,
    pub facts: LogFacts,
    pub quantity: MeasuredQty,
}

/// Each amount prices the entire weight-one candidate, already expressed at
/// the admitted accounting scale. Netback is gross minus haul minus processing.
/// This avoids silently rounding fractional price-times-volume intermediates.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CandidatePrice {
    pub candidate: Digest32,
    pub product: Digest32,
    pub outlet: MarketNodeId,
    pub gross: Money,
    pub haul: Money,
    pub processing: Money,
    pub evidence: ProductEvidence,
}

/// Waste remains explicit, measured, and costed. A compiler never invents a
/// free path around an unqualified log or a missing destination price.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WasteCut {
    pub id: Digest32,
    pub from_mm: u32,
    pub to_mm: u32,
    pub quantity: MeasuredQty,
    pub netback: Money,
    pub evidence: ProductEvidence,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MerchandisingStem {
    pub stem: Digest32,
    pub draw: u32,
    pub weight: Ratio,
    pub start_mm: u32,
    pub terminal_mm: u32,
    pub logs: Vec<LogCandidate>,
    pub prices: Vec<CandidatePrice>,
    pub waste: Vec<WasteCut>,
    pub evidence: ProductEvidence,
}

/// An ineligible alternative is retained with its specific failed tests. It
/// is not an offer acceptance. `require_qualification` is the separate REF-161
/// guard for actually offering a supplied log against one named specification.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CandidateDecision {
    stem: Digest32,
    draw: u32,
    candidate: Digest32,
    product: Digest32,
    outlet: MarketNodeId,
    qualification_inputs: Digest32,
    unmet: Vec<UnmetRequirement>,
    arc: Option<Digest32>,
    evidence: EvidenceClass,
}
impl CandidateDecision {
    pub fn stem(&self) -> Digest32 {
        self.stem
    }
    pub fn draw(&self) -> u32 {
        self.draw
    }
    pub fn candidate(&self) -> Digest32 {
        self.candidate
    }
    pub fn product(&self) -> Digest32 {
        self.product
    }
    pub fn outlet(&self) -> &MarketNodeId {
        &self.outlet
    }
    pub fn qualification_inputs(&self) -> Digest32 {
        self.qualification_inputs
    }
    pub fn unmet(&self) -> &[UnmetRequirement] {
        &self.unmet
    }
    pub fn arc(&self) -> Option<Digest32> {
        self.arc
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MerchandisingReport {
    inputs: Digest32,
    bytes: Vec<u8>,
    stems: Vec<SuppliedStem>,
    decisions: Vec<CandidateDecision>,
    evidence: EvidenceClass,
    work_used: u64,
}
impl MerchandisingReport {
    pub fn inputs(&self) -> Digest32 {
        self.inputs
    }
    pub fn inputs_p8(&self) -> &[u8] {
        &self.bytes
    }
    pub fn stems(&self) -> &[SuppliedStem] {
        &self.stems
    }
    pub fn decisions(&self) -> &[CandidateDecision] {
        &self.decisions
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
}

fn product_error(error: ProductError) -> HaulError {
    HaulError::new(error.code().0, error.field(), error.detail())
}
fn geometry(from: u32, to: u32, stem: &MerchandisingStem) -> Result<(), HaulError> {
    if from < stem.start_mm || from >= to || to > stem.terminal_mm {
        return Err(HaulError::new(
            110,
            "merchandising.geometry",
            "every candidate must move upward within the supplied stem interval",
        ));
    }
    Ok(())
}
fn quantity_context(
    q: &MeasuredQty,
    shared: &mut Option<QuantityContext>,
    context: &BuckingContext<'_>,
) -> Result<(), HaulError> {
    let next = QuantityContext::admit(q, context.quantities)?;
    if let Some(previous) = shared {
        previous.compatible(&next)?;
    } else {
        *shared = Some(next);
    }
    Ok(())
}
fn money_context(
    m: &Money,
    shared: &mut Option<MoneyContext>,
    context: &BuckingContext<'_>,
) -> Result<(), HaulError> {
    let next = MoneyContext::admit(m, context)?;
    if let Some(previous) = shared {
        previous.compatible(&next)?;
    } else {
        *shared = Some(next);
    }
    Ok(())
}
fn add_record(records: &mut Vec<Value>, value: Value, bytes: &mut usize) -> Result<(), HaulError> {
    let encoded = canonical::encode(&value)?;
    if encoded.len() > super::MAX_BUCKING_ARC_BYTES {
        return Err(HaulError::new(
            242,
            "merchandising.record",
            "a candidate, price or waste record exceeds 64 KiB",
        ));
    }
    *bytes = bytes
        .checked_add(encoded.len())
        .ok_or_else(|| HaulError::new(242, "merchandising.inputs", "input byte count overflow"))?;
    if *bytes > MAX_BUCKING_INPUT_BYTES {
        return Err(HaulError::new(
            242,
            "merchandising.inputs",
            "complete merchandising inputs exceed 16 MiB",
        ));
    }
    records.push(value);
    Ok(())
}
fn arc_id(
    inputs: Digest32,
    stem: &MerchandisingStem,
    detail: Value,
) -> Result<Digest32, HaulError> {
    Ok(digest(
        "FFOREST-MERCHANDISING-ARC-1",
        &canonical::encode(&obj([
            ("inputs", inputs.to_value()),
            ("stem", stem.stem.to_value()),
            ("draw", stem.draw.to_value()),
            ("detail", detail),
        ]))?,
    ))
}
fn price_key(price: &CandidatePrice) -> (Digest32, MarketNodeId, Digest32) {
    (price.candidate, price.outlet.clone(), price.product)
}

/// Build admitted graphs for the existing exact unconstrained or shared-quota
/// bucking solvers. A complete path is required after qualification; missing
/// paths refuse instead of manufacturing saleable volume or free waste.
/// All supplied rows, including unused candidates and rejected alternatives,
/// are validated and included in the immutable input receipt.
pub fn compile_merchandising(
    stems: &[MerchandisingStem],
    products: &ProductRegistry,
    context: &BuckingContext<'_>,
    work_limit: u64,
) -> Result<MerchandisingReport, HaulError> {
    if stems.is_empty() || stems.len() > MAX_BUCKING_STEMS {
        return Err(HaulError::new(
            242,
            "merchandising.stems",
            "supply 1..=256 stems",
        ));
    }
    let mut count = stems.len();
    let mut arcs_bound = 0usize;
    let mut candidates = 0usize;
    for stem in stems {
        if stem.logs.len() > MAX_BUCKING_ARCS_PER_STEM
            || stem.prices.len() + stem.waste.len() > MAX_BUCKING_ARCS_PER_STEM
        {
            return Err(HaulError::new(
                242,
                "merchandising.stem",
                "candidate or arc count exceeds its bound",
            ));
        }
        count += stem.logs.len() + stem.prices.len() + stem.waste.len();
        arcs_bound += stem.prices.len() + stem.waste.len();
        candidates += stem.logs.len();
    }
    if arcs_bound > MAX_BUCKING_ARCS || candidates > MAX_BUCKING_ARCS || count as u64 > work_limit {
        return Err(HaulError::new(
            242,
            "merchandising.work",
            "input count or operation budget exhausted",
        ));
    }
    // Charge one validation visit per supplied row, then share the remaining
    // explicit arithmetic budget among all quality comparisons.
    WorkBudget::new(work_limit)?;
    let mut work = WorkBudget::new(work_limit - count as u64)?;
    products
        .check_context(context.quantities)
        .map_err(product_error)?;
    let mut ordered: Vec<_> = stems.iter().collect();
    ordered.sort_by_key(|s| (s.draw, s.stem));
    if ordered
        .windows(2)
        .any(|w| (w[0].draw, w[0].stem) == (w[1].draw, w[1].stem))
    {
        return Err(HaulError::new(
            160,
            "merchandising.stem",
            "one stem can have only one graph in a draw",
        ));
    }
    let mut common_q = None;
    let mut common_money = None;
    let mut input_bytes = products.inputs_p8().len();
    let mut input_stems = Vec::new();
    let mut total_evidence = EvidenceClass::Derived;
    let mut admitted = Vec::new();
    for stem in &ordered {
        if stem.start_mm >= stem.terminal_mm || stem.weight <= Ratio::ZERO {
            return Err(HaulError::new(
                110,
                "merchandising.stem",
                "stem interval and exact expansion weight must be positive",
            ));
        }
        let mut class = evidence::meet(&EvidenceClass::Derived, &stem.evidence.class);
        let mut logs = BTreeMap::new();
        for log in &stem.logs {
            if logs.insert(log.id, log).is_some() {
                return Err(HaulError::new(
                    218,
                    "merchandising.candidate",
                    "duplicate candidate id within a stem",
                ));
            }
        }
        let mut log_records = Vec::new();
        let mut checked_facts = BTreeMap::new();
        for log in logs.values() {
            geometry(log.from_mm, log.to_mm, stem)?;
            if log
                .from_mm
                .checked_add(log.facts.len_mm)
                .and_then(|x| x.checked_add(log.trim_mm))
                .and_then(|x| x.checked_add(log.kerf_mm))
                != Some(log.to_mm)
            {
                return Err(HaulError::new(
                    110,
                    "merchandising.trim_kerf",
                    "usable length plus explicit trim and kerf must equal consumed stem length",
                ));
            }
            quantity_context(&log.quantity, &mut common_q, context)?;
            if log.quantity.fraction().is_zero() {
                return Err(HaulError::new(
                    110,
                    "merchandising.quantity",
                    "commercial log quantity must be positive",
                ));
            }
            class = evidence::meet(&class, &log.facts.evidence.class);
            let facts = products
                .check_facts(&log.facts, context.quantities)
                .map_err(product_error)?;
            add_record(
                &mut log_records,
                obj([
                    ("id", log.id.to_value()),
                    ("from_mm", log.from_mm.to_value()),
                    ("to_mm", log.to_mm.to_value()),
                    ("trim_mm", log.trim_mm.to_value()),
                    ("kerf_mm", log.kerf_mm.to_value()),
                    ("facts", facts.record().clone()),
                    (
                        "quantity",
                        quantity_record(&log.quantity, context.quantities)
                            .map_err(product_error)?,
                    ),
                ]),
                &mut input_bytes,
            )?;
            checked_facts.insert(log.id, facts);
        }
        let mut prices: Vec<_> = stem.prices.iter().collect();
        for price in &prices {
            if price.outlet.as_str().len() > super::MAX_FIELD_BYTES {
                return Err(HaulError::new(
                    242,
                    "merchandising.outlet",
                    "outlet label exceeds its bound",
                ));
            }
            canonical::to_bytes(&price.outlet)?;
        }
        prices.sort_by_key(|p| price_key(p));
        if prices
            .windows(2)
            .any(|w| price_key(w[0]) == price_key(w[1]))
        {
            return Err(HaulError::new(
                218,
                "merchandising.price",
                "duplicate price for candidate, outlet and product",
            ));
        }
        let mut priced = Vec::new();
        let mut price_records = Vec::new();
        for price in prices {
            let log = logs.get(&price.candidate).ok_or_else(|| {
                HaulError::new(
                    218,
                    "merchandising.price.candidate",
                    "price references a missing log candidate",
                )
            })?;
            let product = products
                .spec_current(price.product)
                .map_err(product_error)?;
            same_coordinate(product.coordinate(), &log.quantity, context.quantities)
                .map_err(product_error)?;
            for money in [&price.gross, &price.haul, &price.processing] {
                money_context(money, &mut common_money, context)?;
            }
            if price.haul.mantissa < 0 || price.processing.mantissa < 0 {
                return Err(HaulError::new(
                    110,
                    "merchandising.cost",
                    "haul and processing costs must be nonnegative magnitudes",
                ));
            }
            let netback = price
                .gross
                .checked_sub(&price.haul, context.money_bases, context.currency_units)?
                .checked_sub(
                    &price.processing,
                    context.money_bases,
                    context.currency_units,
                )?;
            let qualification = products
                .qualify_after_context_check(
                    &checked_facts[&price.candidate],
                    price.product,
                    &mut work,
                )
                .map_err(product_error)?;
            let proof = evidence::meet(qualification.evidence(), &price.evidence.class);
            class = evidence::meet(&class, &proof);
            add_record(
                &mut price_records,
                obj([
                    ("candidate", price.candidate.to_value()),
                    ("product", price.product.to_value()),
                    ("outlet", price.outlet.to_value()),
                    ("gross", price.gross.to_value()),
                    ("haul", price.haul.to_value()),
                    ("processing", price.processing.to_value()),
                    (
                        "evidence",
                        proof_record(&price.evidence).map_err(product_error)?,
                    ),
                ]),
                &mut input_bytes,
            )?;
            priced.push((
                price,
                netback,
                qualification.inputs(),
                qualification.unmet().to_vec(),
                proof,
            ));
        }
        let mut waste = BTreeMap::new();
        for cut in &stem.waste {
            if waste.insert(cut.id, cut).is_some() {
                return Err(HaulError::new(
                    218,
                    "merchandising.waste",
                    "duplicate waste id",
                ));
            }
        }
        let mut waste_records = Vec::new();
        for cut in waste.values() {
            geometry(cut.from_mm, cut.to_mm, stem)?;
            quantity_context(&cut.quantity, &mut common_q, context)?;
            money_context(&cut.netback, &mut common_money, context)?;
            class = evidence::meet(&class, &cut.evidence.class);
            add_record(
                &mut waste_records,
                obj([
                    ("id", cut.id.to_value()),
                    ("from_mm", cut.from_mm.to_value()),
                    ("to_mm", cut.to_mm.to_value()),
                    (
                        "quantity",
                        quantity_record(&cut.quantity, context.quantities)
                            .map_err(product_error)?,
                    ),
                    ("netback", cut.netback.to_value()),
                    (
                        "evidence",
                        proof_record(&cut.evidence).map_err(product_error)?,
                    ),
                ]),
                &mut input_bytes,
            )?;
        }
        input_stems.push(obj([
            ("stem", stem.stem.to_value()),
            ("draw", stem.draw.to_value()),
            ("weight", stem.weight.to_value()),
            ("start_mm", stem.start_mm.to_value()),
            ("terminal_mm", stem.terminal_mm.to_value()),
            ("logs", Value::Array(log_records)),
            ("prices", Value::Array(price_records)),
            ("waste", Value::Array(waste_records)),
            (
                "evidence",
                proof_record(&stem.evidence).map_err(product_error)?,
            ),
        ]));
        total_evidence = evidence::meet(&total_evidence, &class);
        admitted.push((*stem, logs, priced, waste, class));
    }
    let money = common_money.ok_or_else(|| {
        HaulError::new(
            110,
            "merchandising.prices",
            "supply priced or explicit waste arcs",
        )
    })?;
    let bytes = canonical::encode(&obj([
        ("version", 1u32.to_value()),
        ("condition", context.condition.0.to_value()),
        ("products", canonical::decode(products.inputs_p8())?),
        ("stems", Value::Array(input_stems)),
        (
            "money",
            obj([
                ("unit", money.unit.to_value()),
                ("basis", money.basis.to_value()),
                ("definition", money.definition.to_value()),
                ("scale", money.scale.to_value()),
            ]),
        ),
    ]))?;
    if bytes.len() > MAX_BUCKING_INPUT_BYTES {
        return Err(HaulError::new(
            242,
            "merchandising.inputs",
            "complete input receipt exceeds 16 MiB",
        ));
    }
    let inputs = digest("FFOREST-MERCHANDISING-INPUT-1", &bytes);
    let mut compiled = Vec::new();
    let mut decisions = Vec::new();
    let mut arc_bytes = 0usize;
    for (stem, logs, priced, waste, class) in admitted {
        let mut arcs = Vec::new();
        for (price, netback, qualification_inputs, unmet, proof) in priced {
            let log = logs[&price.candidate];
            let mut arc = None;
            if unmet.is_empty() {
                let id = arc_id(
                    inputs,
                    stem,
                    obj([
                        ("candidate", price.candidate.to_value()),
                        ("outlet", price.outlet.to_value()),
                        ("product", price.product.to_value()),
                    ]),
                )?;
                let value = BuckArc::new(
                    BuckArcInput {
                        id,
                        from_mm: log.from_mm,
                        to_mm: log.to_mm,
                        destination: Some(BuckDestination {
                            outlet: price.outlet.clone(),
                            product: price.product,
                        }),
                        quantity: log.quantity.clone(),
                        netback,
                        evidence: HaulEvidence {
                            source: EvidenceRef { digest: id },
                            class: proof.clone(),
                        },
                    },
                    context,
                )?;
                arc_bytes += value.inputs_p8().len();
                if arc_bytes > MAX_BUCKING_INPUT_BYTES {
                    return Err(HaulError::new(
                        242,
                        "merchandising.arcs",
                        "compiled arc admissions exceed 16 MiB",
                    ));
                }
                arcs.push(value);
                arc = Some(id);
            }
            decisions.push(CandidateDecision {
                stem: stem.stem,
                draw: stem.draw,
                candidate: price.candidate,
                product: price.product,
                outlet: price.outlet.clone(),
                qualification_inputs,
                unmet,
                arc,
                evidence: proof,
            });
        }
        for cut in waste.values() {
            let id = arc_id(inputs, stem, obj([("waste", cut.id.to_value())]))?;
            let value = BuckArc::new(
                BuckArcInput {
                    id,
                    from_mm: cut.from_mm,
                    to_mm: cut.to_mm,
                    destination: None,
                    quantity: cut.quantity.clone(),
                    netback: cut.netback.clone(),
                    evidence: HaulEvidence {
                        source: EvidenceRef { digest: id },
                        class: evidence::meet(&EvidenceClass::Derived, &cut.evidence.class),
                    },
                },
                context,
            )?;
            arc_bytes += value.inputs_p8().len();
            if arc_bytes > MAX_BUCKING_INPUT_BYTES {
                return Err(HaulError::new(
                    242,
                    "merchandising.arcs",
                    "compiled arc admissions exceed 16 MiB",
                ));
            }
            arcs.push(value);
        }
        arcs.sort_by_key(|a| (a.input().from_mm, a.input().to_mm, a.id()));
        let mut vertices = BTreeSet::from([stem.start_mm, stem.terminal_mm]);
        let mut reachable = BTreeSet::from([stem.start_mm]);
        for arc in &arcs {
            let a = arc.input();
            vertices.insert(a.from_mm);
            vertices.insert(a.to_mm);
            if reachable.contains(&a.from_mm) {
                reachable.insert(a.to_mm);
            }
        }
        if vertices.len() > MAX_BUCKING_VERTICES {
            return Err(HaulError::new(
                242,
                "merchandising.vertices",
                "compiled graph exceeds its station bound",
            ));
        }
        if !reachable.contains(&stem.terminal_mm) {
            return Err(HaulError::new(
                110,
                "merchandising.path",
                "qualified arcs and explicit waste do not cover the complete stem",
            ));
        }
        compiled.push(SuppliedStem {
            stem: stem.stem,
            draw: stem.draw,
            weight: stem.weight,
            start_mm: stem.start_mm,
            terminal_mm: stem.terminal_mm,
            arcs,
            evidence: HaulEvidence {
                source: EvidenceRef { digest: inputs },
                class,
            },
        });
    }
    Ok(MerchandisingReport {
        inputs,
        bytes,
        stems: compiled,
        decisions,
        evidence: total_evidence,
        work_used: count as u64 + work.used(),
    })
}
