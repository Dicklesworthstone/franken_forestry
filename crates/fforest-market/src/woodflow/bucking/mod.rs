//! Exact prescribed-sort optimization over caller-supplied, qualified cut arcs.
//!
//! The optimizers take explicit arc quantities and total netbacks. The
//! merchandising adapter qualifies supplied log facts and price components
//! before constructing those arcs. Neither path generates taper geometry,
//! renders log rules or authorizes a sale. A selected pattern covers the whole
//! supplied stem interval, with explicit waste. Draws are reported separately.

pub mod merchandising;
mod quota;
mod record;
pub mod slate_quota;

pub use quota::{BuckQuota, QuotaDraw, QuotaOutcome, optimize_bucking_with_quotas};

use super::{HaulError, HaulEvidence};
use crate::market::WorldConditionId;
use fforest_claim::claim::evidence;
use fforest_core::{
    canonical::{self, Canonical},
    ids::{Digest32, MarketNodeId},
    money::{
        FaUnitRef, FaUnitScales, Money, MoneyBasis, MoneyBasisBook, MoneyBasisId,
        MoneyRoundingRecord, Rounding,
        wide::{WideFrac, WideInt, WorkBudget},
    },
    units::{BasisTag, EvidenceClass, MeasuredQty, QuantityKind, Ratio, UnitRegistry},
};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
};

pub const MAX_BUCKING_STEMS: usize = 256;
pub const MAX_BUCKING_ARCS_PER_STEM: usize = 4096;
pub const MAX_BUCKING_ARCS: usize = 16_384;
pub const MAX_BUCKING_VERTICES: usize = 2048;
pub const MAX_BUCKING_INPUT_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_BUCKING_ARC_BYTES: usize = 64 * 1024;
const MAX_FIELD_BYTES: usize = 4096;

/// Immutable caller-admitted quantity, economic-basis and accounting definitions.
#[derive(Clone, Copy, Debug)]
pub struct BuckingContext<'a> {
    /// Supplied scenario identity; a draw index is meaningful only inside it.
    pub condition: WorldConditionId,
    pub quantities: &'a UnitRegistry,
    pub money_bases: &'a MoneyBasisBook,
    pub currency_units: &'a FaUnitScales,
}

/// An explicit destination and caller-owned product identity, not qualification.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct BuckDestination {
    pub outlet: MarketNodeId,
    pub product: Digest32,
}

/// Netback is the total for this weight-one arc, already including every caller
/// supplied cost. It is not a price per quantity. `None` is an explicit waste
/// arc, whose quantity and signed economics are still retained and checked.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuckArcInput {
    pub id: Digest32,
    pub from_mm: u32,
    pub to_mm: u32,
    pub destination: Option<BuckDestination>,
    pub quantity: MeasuredQty,
    pub netback: Money,
    pub evidence: HaulEvidence,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct MoneyContext {
    unit: FaUnitRef,
    basis: MoneyBasisId,
    definition: MoneyBasis,
    scale: u8,
}
impl MoneyContext {
    fn admit(value: &Money, context: &BuckingContext<'_>) -> Result<Self, HaulError> {
        if value.unit.code.len() > MAX_FIELD_BYTES {
            return Err(HaulError::new(
                242,
                "bucking.money.unit",
                "accounting-unit label exceeds its bound",
            ));
        }
        value.cmp_value(value, context.money_bases, context.currency_units)?;
        Ok(Self {
            unit: value.unit.clone(),
            basis: value.basis,
            definition: context.money_bases.get(value.basis)?.clone(),
            scale: value.scale(context.currency_units)?,
        })
    }
    fn current(&self, context: &BuckingContext<'_>) -> Result<(), HaulError> {
        if context.currency_units.scale(&self.unit)? != self.scale
            || context.money_bases.get(self.basis)? != &self.definition
        {
            return Err(HaulError::new(
                115,
                "bucking.money.definition",
                "admitted accounting scale or economic basis changed",
            ));
        }
        Ok(())
    }
    fn compatible(&self, other: &Self) -> Result<(), HaulError> {
        if self.unit.code != other.unit.code {
            return Err(HaulError::new(
                116,
                "bucking.money.currency",
                "arc currencies require an explicit conversion",
            ));
        }
        if self != other {
            return Err(HaulError::new(
                115,
                "bucking.money.context",
                "all arcs require one admitted accounting and economic context",
            ));
        }
        Ok(())
    }
}

/// Full immutable admission, including log-rule and merchandising definitions.
#[derive(Clone, Debug, Eq, PartialEq)]
struct QuantityContext {
    zero: MeasuredQty,
    definition: Vec<u8>,
}
fn check_quantity(value: &MeasuredQty, registry: &UnitRegistry) -> Result<(), HaulError> {
    if value.has_binary64_origin() {
        return Err(HaulError::new(
            121,
            "bucking.quantity",
            "quantize binary64 inputs explicitly before bucking",
        ));
    }
    if !matches!(
        value.measurand().kind,
        QuantityKind::Mass | QuantityKind::Volume | QuantityKind::LogScaleBoardFeet
    ) {
        return Err(HaulError::new(
            107,
            "bucking.quantity",
            "supply admitted mass, physical volume or imported log-scale quantities",
        ));
    }
    if matches!(
        value.measurand().kind,
        QuantityKind::Mass | QuantityKind::Volume
    ) && value
        .unit_definition()
        .si
        .is_none_or(|factor| factor.num() <= 0)
    {
        return Err(HaulError::new(
            107,
            "bucking.quantity",
            "physical quantities require an admitted positive SI definition",
        ));
    }
    if value.fraction().is_negative() {
        return Err(HaulError::new(
            110,
            "bucking.quantity",
            "arc quantities must be nonnegative",
        ));
    }
    if value.measurand().method.as_str().len() > MAX_FIELD_BYTES
        || value.measurand().bases.len() > 16
    {
        return Err(HaulError::new(
            242,
            "bucking.quantity.context",
            "quantity metadata exceeds its bound",
        ));
    }
    // Equal values and exact origin make whole-value equality an admission
    // comparison. Unlike UnitRow equality, this includes private rule/merch rows.
    let current = MeasuredQty::from_fraction(
        value.fraction().clone(),
        value.unit(),
        value.measurand().clone(),
        registry,
    )?;
    if current != *value {
        return Err(HaulError::new(
            109,
            "bucking.quantity.definition",
            "the complete admitted quantity definition changed",
        ));
    }
    Ok(())
}
impl QuantityContext {
    fn admit(value: &MeasuredQty, registry: &UnitRegistry) -> Result<Self, HaulError> {
        check_quantity(value, registry)?;
        let zero = MeasuredQty::from_fraction(
            WideFrac::integer(0),
            value.unit(),
            value.measurand().clone(),
            registry,
        )?;
        let definition = record::quantity_definition(value, registry)?;
        Ok(Self { zero, definition })
    }
    fn compatible(&self, other: &Self) -> Result<(), HaulError> {
        let a = self.zero.measurand();
        let b = other.zero.measurand();
        let rule = |q: &MeasuredQty| {
            q.measurand().bases.iter().find_map(|tag| match tag {
                BasisTag::Rule(id) => Some(id.clone()),
                _ => None,
            })
        };
        if a.kind == QuantityKind::LogScaleBoardFeet
            && b.kind == a.kind
            && rule(&self.zero) != rule(&other.zero)
        {
            return Err(HaulError::new(
                106,
                "bucking.quantity.rule",
                "log-rule editions cannot be mixed",
            ));
        }
        if a.kind != b.kind || a.bases != b.bases {
            return Err(HaulError::new(
                105,
                "bucking.quantity.bases",
                "arc quantities require one complete measurement basis",
            ));
        }
        if a.method != b.method {
            return Err(HaulError::new(
                113,
                "bucking.quantity.method",
                "arc measurement methods require an explicit mapping",
            ));
        }
        if self.zero != other.zero {
            return Err(HaulError::new(
                109,
                "bucking.quantity.definition",
                "arc quantities require one immutable admitted coordinate",
            ));
        }
        Ok(())
    }
}

/// An admitted arc. Private fields prevent context changes after admission.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuckArc {
    input: BuckArcInput,
    money: MoneyContext,
    quantity: QuantityContext,
    input_bytes: Vec<u8>,
}
impl BuckArc {
    pub fn new(input: BuckArcInput, context: &BuckingContext<'_>) -> Result<Self, HaulError> {
        if input.from_mm >= input.to_mm {
            return Err(HaulError::new(
                110,
                "bucking.arc",
                "cut arcs must move strictly upward",
            ));
        }
        if let Some(destination) = &input.destination {
            if destination.outlet.as_str().len() > MAX_FIELD_BYTES {
                return Err(HaulError::new(
                    242,
                    "bucking.arc.outlet",
                    "outlet label exceeds its bound",
                ));
            }
            MarketNodeId::new(destination.outlet.as_str()).map_err(|_| {
                HaulError::new(218, "bucking.arc.outlet", "invalid destination identifier")
            })?;
        }
        canonical::to_bytes(&input.evidence.class)?;
        let money = MoneyContext::admit(&input.netback, context)?;
        let quantity = QuantityContext::admit(&input.quantity, context.quantities)?;
        let input_bytes = record::arc_input(&input, &money, &quantity)?;
        if input_bytes.len() > MAX_BUCKING_ARC_BYTES {
            return Err(HaulError::new(
                242,
                "bucking.arc",
                "canonical arc exceeds its byte bound",
            ));
        }
        Ok(Self {
            input,
            money,
            quantity,
            input_bytes,
        })
    }
    pub fn input(&self) -> &BuckArcInput {
        &self.input
    }
    pub fn id(&self) -> Digest32 {
        self.input.id
    }
    pub fn inputs_p8(&self) -> &[u8] {
        &self.input_bytes
    }
    fn key(&self) -> ArcKey {
        ArcKey {
            to_mm: self.input.to_mm,
            destination: self.input.destination.clone(),
            id: self.input.id,
        }
    }
    fn check(&self, context: &BuckingContext<'_>) -> Result<(), HaulError> {
        self.money.current(context)?;
        check_quantity(&self.input.quantity, context.quantities)
    }
}

/// One already-qualified geometry graph for one stem in one alternative draw.
/// Weight multiplies both quantity and value exactly, without stem expansion.
/// All arcs in a request use one admitted quantity coordinate and money context.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SuppliedStem {
    pub stem: Digest32,
    pub draw: u32,
    pub weight: Ratio,
    pub start_mm: u32,
    pub terminal_mm: u32,
    pub arcs: Vec<BuckArc>,
    pub evidence: HaulEvidence,
}

/// Exact major-currency value. Export is explicit and does not replace this value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExactBuckingValue {
    money: MoneyContext,
    value: WideFrac,
}
impl ExactBuckingValue {
    pub fn fraction(&self) -> &WideFrac {
        &self.value
    }
    pub fn unit(&self) -> &FaUnitRef {
        &self.money.unit
    }
    pub fn basis(&self) -> MoneyBasisId {
        self.money.basis
    }
    pub fn scale(&self) -> u8 {
        self.money.scale
    }
    pub fn to_money(
        &self,
        rounding: &Rounding,
        context: &BuckingContext<'_>,
        work_limit: u64,
    ) -> Result<(Money, MoneyRoundingRecord), HaulError> {
        self.money.current(context)?;
        let mut work = WorkBudget::new(work_limit)?;
        Ok(Money::from_fraction(
            &self.value,
            self.money.unit.clone(),
            self.money.basis,
            Some(rounding),
            context.money_bases,
            context.currency_units,
            &mut work,
        )?)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuckedArc {
    source: Digest32,
    from_mm: u32,
    to_mm: u32,
    destination: Option<BuckDestination>,
    quantity: MeasuredQty,
    quantity_context: QuantityContext,
    value: ExactBuckingValue,
    evidence: EvidenceClass,
}
impl BuckedArc {
    pub fn source(&self) -> Digest32 {
        self.source
    }
    pub fn from_mm(&self) -> u32 {
        self.from_mm
    }
    pub fn to_mm(&self) -> u32 {
        self.to_mm
    }
    pub fn destination(&self) -> Option<&BuckDestination> {
        self.destination.as_ref()
    }
    pub fn quantity(&self) -> &MeasuredQty {
        &self.quantity
    }
    pub fn value(&self) -> &ExactBuckingValue {
        &self.value
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
}

/// One complete, replay-checked path. Its evidence includes losing alternatives
/// because those alternatives influenced selection.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuckPattern {
    condition: WorldConditionId,
    graph_inputs: Digest32,
    stem: Digest32,
    draw: u32,
    weight: Ratio,
    start_mm: u32,
    terminal_mm: u32,
    arcs: Vec<BuckedArc>,
    value: ExactBuckingValue,
    evidence: EvidenceClass,
}
impl BuckPattern {
    pub fn condition(&self) -> WorldConditionId {
        self.condition
    }
    pub fn graph_inputs(&self) -> Digest32 {
        self.graph_inputs
    }
    pub fn stem(&self) -> Digest32 {
        self.stem
    }
    pub fn draw(&self) -> u32 {
        self.draw
    }
    pub fn weight(&self) -> Ratio {
        self.weight
    }
    pub fn arcs(&self) -> &[BuckedArc] {
        &self.arcs
    }
    pub fn value(&self) -> &ExactBuckingValue {
        &self.value
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn start_mm(&self) -> u32 {
        self.start_mm
    }
    pub fn terminal_mm(&self) -> u32 {
        self.terminal_mm
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StemBuckingResult {
    optimal: BuckPattern,
    greedy: BuckPattern,
}
impl StemBuckingResult {
    pub fn optimal(&self) -> &BuckPattern {
        &self.optimal
    }
    /// Diagnostic comparator, never an additional selected pattern. Greedy
    /// maximizes immediate netback among arcs with a complete terminal path.
    pub fn greedy(&self) -> &BuckPattern {
        &self.greedy
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DrawBuckingTotal {
    pub draw: u32,
    pub optimal: ExactBuckingValue,
    pub greedy: ExactBuckingValue,
    pub evidence: EvidenceClass,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuckingReport {
    condition: WorldConditionId,
    input_bytes: Vec<u8>,
    inputs: Digest32,
    stems: Vec<StemBuckingResult>,
    draws: Vec<DrawBuckingTotal>,
    evidence: EvidenceClass,
    work_used: u64,
}
impl BuckingReport {
    pub fn condition(&self) -> WorldConditionId {
        self.condition
    }
    pub fn inputs(&self) -> Digest32 {
        self.inputs
    }
    pub fn inputs_p8(&self) -> &[u8] {
        &self.input_bytes
    }
    pub fn stems(&self) -> &[StemBuckingResult] {
        &self.stems
    }
    pub fn by_draw(&self) -> &[DrawBuckingTotal] {
        &self.draws
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
struct ArcKey {
    to_mm: u32,
    destination: Option<BuckDestination>,
    id: Digest32,
}
struct PreparedArc {
    source: usize,
    from: usize,
    to: usize,
    key: ArcKey,
    value: WideFrac,
    quantity: MeasuredQty,
}
#[derive(Clone)]
struct Choice {
    value: WideFrac,
    next: Option<usize>,
}

fn fraction(
    value: &Money,
    money: &MoneyContext,
    work: &mut WorkBudget,
) -> Result<WideFrac, HaulError> {
    Ok(WideFrac::new(
        WideInt::from_i128(value.mantissa),
        WideInt::from_u128(10).pow(u128::from(money.scale), work)?,
        work,
    )?)
}

/// Lexicographic comparison of complete arc-key paths, not input vector order.
/// `None` sorts before a destination; all other fields use their declared Ord.
fn path_cmp(
    mut left: Option<usize>,
    mut right: Option<usize>,
    arcs: &[PreparedArc],
    choices: &[Option<Choice>],
) -> Ordering {
    loop {
        match (left, right) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(a), Some(b)) => {
                let order = arcs[a].key.cmp(&arcs[b].key);
                if order != Ordering::Equal {
                    return order;
                }
                left = choices[arcs[a].to].as_ref().expect("complete suffix").next;
                right = choices[arcs[b].to].as_ref().expect("complete suffix").next;
            }
        }
    }
}

fn solve(
    arcs: &[PreparedArc],
    outgoing: &[Vec<usize>],
    greedy: bool,
    work: &mut WorkBudget,
) -> Result<Vec<Option<Choice>>, HaulError> {
    let mut choices = vec![None; outgoing.len()];
    let top = outgoing.len() - 1;
    choices[top] = Some(Choice {
        value: WideFrac::integer(0),
        next: None,
    });
    for vertex in (0..top).rev() {
        let mut best: Option<Choice> = None;
        for &index in &outgoing[vertex] {
            let arc = &arcs[index];
            let Some(suffix) = &choices[arc.to] else {
                continue;
            };
            let value = arc.value.add(&suffix.value, work)?;
            let replace = if let Some(previous) = &best {
                let order = if greedy {
                    arc.value.cmp(
                        &arcs[previous.next.expect("nonterminal choice")].value,
                        work,
                    )?
                } else {
                    value.cmp(&previous.value, work)?
                };
                order == Ordering::Greater
                    || (order == Ordering::Equal
                        && path_cmp(Some(index), previous.next, arcs, &choices) == Ordering::Less)
            } else {
                true
            };
            if replace {
                best = Some(Choice {
                    value,
                    next: Some(index),
                });
            }
        }
        choices[vertex] = best;
    }
    Ok(choices)
}

#[allow(clippy::too_many_arguments)]
fn replay(
    stem: &SuppliedStem,
    condition: WorldConditionId,
    graph_inputs: Digest32,
    arcs: &[PreparedArc],
    choices: &[Option<Choice>],
    class: &EvidenceClass,
    money: &MoneyContext,
    work: &mut WorkBudget,
) -> Result<BuckPattern, HaulError> {
    let top = choices.len() - 1;
    let expected = choices[0].as_ref().ok_or_else(|| HaulError::new(110, "bucking.path", "no complete path from declared stump to terminal; supply explicit waste arcs where needed"))?;
    let mut vertex = 0;
    let mut value = WideFrac::integer(0);
    let mut selected = Vec::new();
    while vertex != top {
        let choice = choices[vertex].as_ref().expect("chosen suffix exists");
        let arc = &arcs[choice.next.expect("nonterminal path has an arc")];
        if arc.from != vertex || arc.to <= vertex {
            return Err(HaulError::new(
                218,
                "bucking.replay",
                "selected path does not cover a consecutive forward interval",
            ));
        }
        let source = &stem.arcs[arc.source];
        value = value.add(&arc.value, work)?;
        selected.push(BuckedArc {
            source: source.id(),
            from_mm: source.input.from_mm,
            to_mm: source.input.to_mm,
            destination: source.input.destination.clone(),
            quantity: arc.quantity.clone(),
            quantity_context: source.quantity.clone(),
            value: ExactBuckingValue {
                money: money.clone(),
                value: arc.value.clone(),
            },
            evidence: class.clone(),
        });
        vertex = arc.to;
    }
    if value != expected.value {
        return Err(HaulError::new(
            218,
            "bucking.replay",
            "replayed path value differs from dynamic-program result",
        ));
    }
    Ok(BuckPattern {
        condition,
        graph_inputs,
        stem: stem.stem,
        draw: stem.draw,
        weight: stem.weight,
        start_mm: stem.start_mm,
        terminal_mm: stem.terminal_mm,
        arcs: selected,
        value: ExactBuckingValue {
            money: money.clone(),
            value,
        },
        evidence: class.clone(),
    })
}

struct AdmittedRoster<'a> {
    ordered: Vec<&'a SuppliedStem>,
    classes: Vec<EvidenceClass>,
    money: MoneyContext,
}

fn admit<'a>(
    stems: &'a [SuppliedStem],
    context: &BuckingContext<'_>,
) -> Result<AdmittedRoster<'a>, HaulError> {
    if stems.is_empty() || stems.len() > MAX_BUCKING_STEMS {
        return Err(HaulError::new(
            if stems.is_empty() { 110 } else { 242 },
            "bucking.stems",
            "supply a nonempty bounded stem roster",
        ));
    }
    let mut count = 0usize;
    let mut bytes = 0usize;
    let mut identities = BTreeSet::new();
    for stem in stems {
        if !identities.insert((stem.stem, stem.draw)) {
            return Err(HaulError::new(
                160,
                "bucking.stem.draw",
                "one stem may appear only once in each draw",
            ));
        }
        if stem.arcs.len() > MAX_BUCKING_ARCS_PER_STEM {
            return Err(HaulError::new(
                242,
                "bucking.arcs",
                "stem arc count exceeds its bound",
            ));
        }
        count = count
            .checked_add(stem.arcs.len())
            .ok_or_else(|| HaulError::new(242, "bucking.arcs", "arc count overflow"))?;
        for arc in &stem.arcs {
            bytes = bytes
                .checked_add(arc.input_bytes.len())
                .filter(|n| *n <= MAX_BUCKING_INPUT_BYTES)
                .ok_or_else(|| {
                    HaulError::new(
                        242,
                        "bucking.inputs",
                        "canonical input exceeds its byte bound",
                    )
                })?;
        }
    }
    if count > MAX_BUCKING_ARCS {
        return Err(HaulError::new(
            242,
            "bucking.arcs",
            "request arc count exceeds its bound",
        ));
    }
    let mut ordered: Vec<_> = stems.iter().collect();
    ordered.sort_by_key(|stem| (stem.draw, stem.stem));
    let mut money_anchor: Option<MoneyContext> = None;
    let mut quantity_anchor: Option<QuantityContext> = None;
    let mut classes = Vec::with_capacity(stems.len());
    // Admission is a separate whole-roster phase, not part of a DP shortcut.
    for stem in &ordered {
        if stem.start_mm >= stem.terminal_mm || stem.weight.num() <= 0 || stem.arcs.is_empty() {
            return Err(HaulError::new(
                110,
                "bucking.stem",
                "supply an increasing stem interval, positive exact weight and explicit arcs",
            ));
        }
        canonical::to_bytes(&stem.evidence.class)?;
        let mut class = evidence::meet(&EvidenceClass::Derived, &stem.evidence.class);
        let mut arc_ids = BTreeSet::new();
        let mut vertices = BTreeSet::from([stem.start_mm, stem.terminal_mm]);
        for arc in &stem.arcs {
            arc.check(context)?;
            if arc.input.from_mm < stem.start_mm || arc.input.to_mm > stem.terminal_mm {
                return Err(HaulError::new(
                    110,
                    "bucking.arc.interval",
                    "every arc must lie inside its declared stem interval",
                ));
            }
            if !arc_ids.insert(arc.id()) {
                return Err(HaulError::new(
                    218,
                    "bucking.arc.id",
                    "arc IDs must be unique within a stem graph",
                ));
            }
            vertices.insert(arc.input.from_mm);
            vertices.insert(arc.input.to_mm);
            if let Some(anchor) = &money_anchor {
                anchor.compatible(&arc.money)?;
            } else {
                money_anchor = Some(arc.money.clone());
            }
            if let Some(anchor) = &quantity_anchor {
                anchor.compatible(&arc.quantity)?;
            } else {
                quantity_anchor = Some(arc.quantity.clone());
            }
            class = evidence::meet(&class, &arc.input.evidence.class);
        }
        if vertices.len() > MAX_BUCKING_VERTICES {
            return Err(HaulError::new(
                242,
                "bucking.vertices",
                "stem vertex count exceeds its bound",
            ));
        }
        classes.push(class);
    }
    let money = money_anchor.expect("nonempty admitted arcs");
    Ok(AdmittedRoster {
        ordered,
        classes,
        money,
    })
}

fn prepare(
    stem: &SuppliedStem,
    context: &BuckingContext<'_>,
    money: &MoneyContext,
    work: &mut WorkBudget,
) -> Result<(Vec<PreparedArc>, Vec<Vec<usize>>), HaulError> {
    let vertices: BTreeSet<_> = std::iter::once(stem.start_mm)
        .chain(std::iter::once(stem.terminal_mm))
        .chain(
            stem.arcs
                .iter()
                .flat_map(|a| [a.input.from_mm, a.input.to_mm]),
        )
        .collect();
    let indices: BTreeMap<_, _> = vertices
        .into_iter()
        .enumerate()
        .map(|(i, height)| (height, i))
        .collect();
    let mut outgoing = vec![Vec::new(); indices.len()];
    let weight = WideFrac::from_ratio(stem.weight);
    let mut prepared = Vec::with_capacity(stem.arcs.len());
    for (source, arc) in stem.arcs.iter().enumerate() {
        let from = indices[&arc.input.from_mm];
        let to = indices[&arc.input.to_mm];
        let value = fraction(&arc.input.netback, money, work)?.mul(&weight, work)?;
        let quantity = MeasuredQty::from_fraction(
            arc.input.quantity.fraction().mul(&weight, work)?,
            arc.input.quantity.unit(),
            arc.input.quantity.measurand().clone(),
            context.quantities,
        )?;
        outgoing[from].push(prepared.len());
        prepared.push(PreparedArc {
            source,
            from,
            to,
            key: arc.key(),
            value,
            quantity,
        });
    }
    Ok((prepared, outgoing))
}

/// Optimize every supplied stem independently. No destination quotas are implied.
/// Every input arc is validated before selection, even a disconnected or losing
/// arc. Invalid input produces neither a partial report nor a partial pattern.
pub fn optimize_bucking(
    stems: &[SuppliedStem],
    context: &BuckingContext<'_>,
    work_limit: u64,
) -> Result<BuckingReport, HaulError> {
    let mut work = WorkBudget::new(work_limit)?;
    let AdmittedRoster {
        ordered,
        classes,
        money,
    } = admit(stems, context)?;
    let input_bytes = record::inputs(&ordered, context.condition)?;
    let mut results = Vec::with_capacity(ordered.len());
    let mut totals: BTreeMap<u32, (WideFrac, WideFrac, EvidenceClass)> = BTreeMap::new();
    let mut overall = EvidenceClass::Derived;
    for (stem, class) in ordered.iter().zip(&classes) {
        let graph_inputs = record::stem_digest(stem, context.condition)?;
        let (prepared, outgoing) = prepare(stem, context, &money, &mut work)?;
        let optimal_choices = solve(&prepared, &outgoing, false, &mut work)?;
        let greedy_choices = solve(&prepared, &outgoing, true, &mut work)?;
        let optimal = replay(
            stem,
            context.condition,
            graph_inputs,
            &prepared,
            &optimal_choices,
            class,
            &money,
            &mut work,
        )?;
        let greedy = replay(
            stem,
            context.condition,
            graph_inputs,
            &prepared,
            &greedy_choices,
            class,
            &money,
            &mut work,
        )?;
        if optimal.value.value.cmp(&greedy.value.value, &mut work)? == Ordering::Less {
            return Err(HaulError::new(
                218,
                "bucking.replay",
                "optimal pattern is worse than its complete comparator",
            ));
        }
        let total = totals.entry(stem.draw).or_insert((
            WideFrac::integer(0),
            WideFrac::integer(0),
            EvidenceClass::Derived,
        ));
        total.0 = total.0.add(&optimal.value.value, &mut work)?;
        total.1 = total.1.add(&greedy.value.value, &mut work)?;
        total.2 = evidence::meet(&total.2, class);
        overall = evidence::meet(&overall, class);
        results.push(StemBuckingResult { optimal, greedy });
    }
    let draws = totals
        .into_iter()
        .map(|(draw, (optimal, greedy, evidence))| DrawBuckingTotal {
            draw,
            optimal: ExactBuckingValue {
                money: money.clone(),
                value: optimal,
            },
            greedy: ExactBuckingValue {
                money: money.clone(),
                value: greedy,
            },
            evidence,
        })
        .collect();
    Ok(BuckingReport {
        condition: context.condition,
        inputs: Digest32::derive(
            "fforest-market/woodflow/supplied-bucking-inputs-v1",
            &input_bytes,
        ),
        input_bytes,
        stems: results,
        draws,
        evidence: overall,
        work_used: work.used(),
    })
}
