//! Bounded exact joint choice among explicitly supplied complete-pattern slates.
//! Quotas are finite scenario constraints, reset independently for each draw.
//! Optimality is only over the supplied slates, never all possible graph paths.

#[path = "slate_quota_record.rs"]
mod record;

use super::*;
use fforest_core::money::wide::DEFAULT_WORK_LIMIT;

pub const MAX_BUCKING_QUOTAS: usize = 128;
pub const MAX_PATTERNS_PER_SLATE: usize = 256;
pub const MAX_QUOTA_PATTERNS: usize = 4096;
pub const MAX_QUOTA_PATH_ITEMS: usize = 65_536;
pub const MAX_QUOTA_SEARCH_NODES: u64 = 1_048_576;
pub const MAX_QUOTA_RESULT_BYTES: usize = 32 * 1024 * 1024;

/// Each path is an ordered list of arc IDs in this exact supplied graph.
/// The slate itself is evidence: restricting alternatives can affect the choice.
#[derive(Clone, Debug)]
pub struct PatternSlate<'a> {
    pub stem: &'a SuppliedStem,
    pub paths: Vec<Vec<Digest32>>,
    pub evidence: HaulEvidence,
}

/// One finite bucket for an explicit outlet/product. The same declared capacity
/// applies separately to each alternative draw; it is never shared across draws.
/// Every commercial destination in every supplied path must have exactly one row.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuckingQuota {
    pub destination: BuckDestination,
    pub capacity: MeasuredQty,
    pub evidence: HaulEvidence,
}

pub struct QuotaRequest<'a> {
    pub slates: &'a [PatternSlate<'a>],
    pub quotas: &'a [BuckingQuota],
}

/// Both limits cover the whole request, including all draws. A search node is
/// an examined candidate extension, including infeasible and pruned extensions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct QuotaLimits {
    pub work_limit: u64,
    pub search_nodes: u64,
}
impl Default for QuotaLimits {
    fn default() -> Self {
        Self {
            work_limit: DEFAULT_WORK_LIMIT,
            search_nodes: 262_144,
        }
    }
}

/// The pattern is selected under this complete quota request and this slate.
/// Its underlying graph pattern alone does not establish joint feasibility.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuotaSelectedPattern {
    selection_inputs: Digest32,
    slate_inputs: Digest32,
    pattern: BuckPattern,
}
impl QuotaSelectedPattern {
    pub fn selection_inputs(&self) -> Digest32 {
        self.selection_inputs
    }
    pub fn slate_inputs(&self) -> Digest32 {
        self.slate_inputs
    }
    pub fn pattern(&self) -> &BuckPattern {
        &self.pattern
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuckingQuotaUse {
    destination: BuckDestination,
    capacity: MeasuredQty,
    allocated: MeasuredQty,
    remaining: MeasuredQty,
    admission: QuantityContext,
    evidence: EvidenceClass,
}
impl BuckingQuotaUse {
    pub fn destination(&self) -> &BuckDestination {
        &self.destination
    }
    pub fn capacity(&self) -> &MeasuredQty {
        &self.capacity
    }
    pub fn allocated(&self) -> &MeasuredQty {
        &self.allocated
    }
    pub fn remaining(&self) -> &MeasuredQty {
        &self.remaining
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuotaDrawResult {
    draw: u32,
    selected: Vec<QuotaSelectedPattern>,
    quotas: Vec<BuckingQuotaUse>,
    value: ExactBuckingValue,
    evidence: EvidenceClass,
}
impl QuotaDrawResult {
    pub fn draw(&self) -> u32 {
        self.draw
    }
    pub fn selected(&self) -> &[QuotaSelectedPattern] {
        &self.selected
    }
    pub fn quotas(&self) -> &[BuckingQuotaUse] {
        &self.quotas
    }
    pub fn value(&self) -> &ExactBuckingValue {
        &self.value
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuotaBuckingReport {
    condition: WorldConditionId,
    inputs: Digest32,
    input_bytes: Vec<u8>,
    draws: Vec<QuotaDrawResult>,
    evidence: EvidenceClass,
    work_used: u64,
    search_nodes: u64,
    result_bytes: Vec<u8>,
}
impl QuotaBuckingReport {
    pub fn condition(&self) -> WorldConditionId {
        self.condition
    }
    pub fn inputs(&self) -> Digest32 {
        self.inputs
    }
    pub fn inputs_p8(&self) -> &[u8] {
        &self.input_bytes
    }
    pub fn by_draw(&self) -> &[QuotaDrawResult] {
        &self.draws
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
    pub fn search_nodes(&self) -> u64 {
        self.search_nodes
    }
}

struct AdmittedQuota<'a> {
    input: &'a BuckingQuota,
    admission: QuantityContext,
    input_bytes: Vec<u8>,
}
struct WeightedArc<'a> {
    arc: &'a BuckArc,
    quantity: MeasuredQty,
    value: WideFrac,
}
struct Candidate {
    path: Vec<usize>,
    value: WideFrac,
    uses: Vec<(usize, WideFrac)>,
}
struct PreparedSlate<'a> {
    stem: &'a SuppliedStem,
    graph_inputs: Digest32,
    slate_inputs: Digest32,
    arcs: Vec<WeightedArc<'a>>,
    candidates: Vec<Candidate>,
    source: HaulEvidence,
    evidence: EvidenceClass,
}

fn charge_bytes(used: &mut usize, amount: usize) -> Result<(), HaulError> {
    *used = used
        .checked_add(amount)
        .filter(|n| *n <= MAX_BUCKING_INPUT_BYTES)
        .ok_or_else(|| {
            HaulError::new(
                242,
                "bucking.quota.inputs",
                "canonical scenario input exceeds its byte bound",
            )
        })?;
    Ok(())
}
fn charge_result(used: &mut usize, amount: usize) -> Result<(), HaulError> {
    *used = used
        .checked_add(amount)
        .filter(|n| *n <= MAX_QUOTA_RESULT_BYTES)
        .ok_or_else(|| {
            HaulError::new(
                242,
                "bucking.quota.result",
                "joint replay exceeds its result byte bound",
            )
        })?;
    Ok(())
}
fn preflight_result(
    slates: &[PreparedSlate<'_>],
    quotas: &[AdmittedQuota<'_>],
    input_bytes: usize,
) -> Result<(), HaulError> {
    let mut bytes = input_bytes;
    charge_result(&mut bytes, 8192)?;
    let draws = slates
        .iter()
        .map(|slate| slate.stem.draw)
        .collect::<BTreeSet<_>>()
        .len();
    // Replay retains three quantity values per quota and repeats them for each
    // draw. Charge the full immutable admission before making those clones.
    for quota in quotas {
        let repeated = quota
            .input_bytes
            .len()
            .checked_mul(3)
            .and_then(|n| n.checked_mul(draws))
            .ok_or_else(|| {
                HaulError::new(
                    242,
                    "bucking.quota.result",
                    "repeated quota metadata size overflow",
                )
            })?;
        charge_result(&mut bytes, repeated)?;
    }
    for slate in slates {
        // Every selected path is a subset of its strict-forward graph. Charging
        // every arc bounds selection metadata even before the optimum is known.
        charge_result(&mut bytes, slate.arcs[0].arc.input_bytes.len() + 2048)?;
        for arc in &slate.arcs {
            charge_result(&mut bytes, arc.arc.input_bytes.len() + 256)?;
            charge_result(&mut bytes, 2 * arc.quantity.fraction().to_bytes().len())?;
            charge_result(&mut bytes, 2 * arc.value.to_bytes().len())?;
        }
    }
    Ok(())
}
fn preflight(request: &QuotaRequest<'_>) -> Result<usize, HaulError> {
    if request.slates.is_empty() || request.slates.len() > MAX_BUCKING_STEMS {
        return Err(HaulError::new(
            if request.slates.is_empty() { 110 } else { 242 },
            "bucking.quota.slates",
            "supply a nonempty bounded slate roster",
        ));
    }
    if request.quotas.len() > MAX_BUCKING_QUOTAS {
        return Err(HaulError::new(
            242,
            "bucking.quota.buckets",
            "quota count exceeds its bound",
        ));
    }
    let mut bytes = 0usize;
    let mut arcs = 0usize;
    let mut patterns = 0usize;
    let mut items = 0usize;
    for slate in request.slates {
        if slate.stem.arcs.len() > MAX_BUCKING_ARCS_PER_STEM
            || slate.paths.len() > MAX_PATTERNS_PER_SLATE
        {
            return Err(HaulError::new(
                242,
                "bucking.quota.slate",
                "stem arcs or supplied pattern count exceeds its bound",
            ));
        }
        arcs = arcs
            .checked_add(slate.stem.arcs.len())
            .ok_or_else(|| HaulError::new(242, "bucking.quota.arcs", "arc count overflow"))?;
        patterns = patterns
            .checked_add(slate.paths.len())
            .ok_or_else(|| HaulError::new(242, "bucking.quota.paths", "path count overflow"))?;
        // Charge each borrowed occurrence before decoding nested records.
        for arc in &slate.stem.arcs {
            charge_bytes(&mut bytes, arc.input_bytes.len())?;
        }
        for path in &slate.paths {
            if path.len() >= MAX_BUCKING_VERTICES {
                return Err(HaulError::new(
                    242,
                    "bucking.quota.path",
                    "path length exceeds the vertex bound",
                ));
            }
            items = items.checked_add(path.len()).ok_or_else(|| {
                HaulError::new(242, "bucking.quota.paths", "path item count overflow")
            })?;
            // A digest string occupies 66 bytes; each item also has a delimiter.
            charge_bytes(
                &mut bytes,
                path.len()
                    .checked_mul(67)
                    .and_then(|n| n.checked_add(2))
                    .ok_or_else(|| {
                        HaulError::new(242, "bucking.quota.paths", "path byte count overflow")
                    })?,
            )?;
        }
    }
    if arcs > MAX_BUCKING_ARCS || patterns > MAX_QUOTA_PATTERNS || items > MAX_QUOTA_PATH_ITEMS {
        return Err(HaulError::new(
            242,
            "bucking.quota.inputs",
            "total graph or candidate path roster exceeds its bound",
        ));
    }
    Ok(bytes)
}

fn validate_graph(
    stem: &SuppliedStem,
    context: &BuckingContext<'_>,
    money: &mut Option<MoneyContext>,
    quantity: &mut Option<QuantityContext>,
) -> Result<EvidenceClass, HaulError> {
    if stem.start_mm >= stem.terminal_mm || stem.weight.num() <= 0 || stem.arcs.is_empty() {
        return Err(HaulError::new(
            110,
            "bucking.quota.stem",
            "supply an increasing interval, positive exact weight and explicit arcs",
        ));
    }
    canonical::to_bytes(&stem.evidence.class)?;
    let mut class = evidence::meet(&EvidenceClass::Derived, &stem.evidence.class);
    let mut ids = BTreeSet::new();
    let mut vertices = BTreeSet::from([stem.start_mm, stem.terminal_mm]);
    for arc in &stem.arcs {
        arc.check(context)?;
        if arc.input.from_mm < stem.start_mm || arc.input.to_mm > stem.terminal_mm {
            return Err(HaulError::new(
                110,
                "bucking.quota.arc.interval",
                "every supplied arc must lie inside the declared stem interval",
            ));
        }
        if !ids.insert(arc.id()) {
            return Err(HaulError::new(
                218,
                "bucking.quota.arc.id",
                "arc IDs must be unique within a graph",
            ));
        }
        vertices.insert(arc.input.from_mm);
        vertices.insert(arc.input.to_mm);
        if let Some(anchor) = money {
            anchor.compatible(&arc.money)?;
        } else {
            *money = Some(arc.money.clone());
        }
        if let Some(anchor) = quantity {
            anchor.compatible(&arc.quantity)?;
        } else {
            *quantity = Some(arc.quantity.clone());
        }
        class = evidence::meet(&class, &arc.input.evidence.class);
    }
    if vertices.len() > MAX_BUCKING_VERTICES {
        return Err(HaulError::new(
            242,
            "bucking.quota.vertices",
            "stem vertex count exceeds its bound",
        ));
    }
    Ok(class)
}

fn compare_paths(a: &[usize], b: &[usize], arcs: &[WeightedArc<'_>]) -> Ordering {
    let key = |index: &usize| {
        let arc = arcs[*index].arc;
        (arc.input.to_mm, &arc.input.destination, arc.id())
    };
    a.iter().map(key).cmp(b.iter().map(key))
}

fn candidate(
    stem: &SuppliedStem,
    path: Vec<usize>,
    arcs: &[WeightedArc<'_>],
    buckets: &BTreeMap<BuckDestination, usize>,
    work: &mut WorkBudget,
) -> Result<Candidate, HaulError> {
    if path.is_empty() {
        return Err(HaulError::new(
            110,
            "bucking.quota.path",
            "a supplied pattern must be a complete nonempty path",
        ));
    }
    let mut at = stem.start_mm;
    let mut value = WideFrac::integer(0);
    let mut uses = BTreeMap::new();
    for &index in &path {
        let arc = &arcs[index];
        if arc.arc.input.from_mm != at {
            return Err(HaulError::new(
                110,
                "bucking.quota.path",
                "a supplied pattern skips, repeats or overlaps a cut interval",
            ));
        }
        at = arc.arc.input.to_mm;
        value = value.add(&arc.value, work)?;
        if let Some(destination) = &arc.arc.input.destination {
            let bucket = *buckets.get(destination).ok_or_else(|| HaulError::new(110, "bucking.quota.destination", "every commercial destination in a supplied path requires an explicit finite quota"))?;
            let amount = uses.entry(bucket).or_insert_with(|| WideFrac::integer(0));
            *amount = amount.add(arc.quantity.fraction(), work)?;
        }
    }
    if at != stem.terminal_mm {
        return Err(HaulError::new(
            110,
            "bucking.quota.path",
            "a supplied pattern does not reach the declared terminal",
        ));
    }
    Ok(Candidate {
        path,
        value,
        uses: uses.into_iter().collect(),
    })
}

fn prepare_slate<'a>(
    input: &PatternSlate<'a>,
    context: &BuckingContext<'_>,
    money: &MoneyContext,
    class: EvidenceClass,
    buckets: &BTreeMap<BuckDestination, usize>,
    work: &mut WorkBudget,
) -> Result<PreparedSlate<'a>, HaulError> {
    if input.paths.is_empty() {
        return Err(HaulError::new(
            110,
            "bucking.quota.slate",
            "every stem requires at least one supplied complete pattern",
        ));
    }
    canonical::to_bytes(&input.evidence.class)?;
    let weight = WideFrac::from_ratio(input.stem.weight);
    let lookup: BTreeMap<_, _> = input
        .stem
        .arcs
        .iter()
        .enumerate()
        .map(|(i, arc)| (arc.id(), i))
        .collect();
    let mut arcs = Vec::with_capacity(input.stem.arcs.len());
    for arc in &input.stem.arcs {
        arcs.push(WeightedArc {
            arc,
            value: fraction(&arc.input.netback, money, work)?.mul(&weight, work)?,
            quantity: MeasuredQty::from_fraction(
                arc.input.quantity.fraction().mul(&weight, work)?,
                arc.input.quantity.unit(),
                arc.input.quantity.measurand().clone(),
                context.quantities,
            )?,
        });
    }
    let mut candidates = Vec::with_capacity(input.paths.len());
    for path in &input.paths {
        let indices = path
            .iter()
            .map(|id| {
                lookup.get(id).copied().ok_or_else(|| {
                    HaulError::new(
                        218,
                        "bucking.quota.path.arc",
                        "a supplied path names an arc absent from its graph",
                    )
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        candidates.push(candidate(input.stem, indices, &arcs, buckets, work)?);
    }
    candidates.sort_by(|a, b| compare_paths(&a.path, &b.path, &arcs));
    if candidates
        .windows(2)
        .any(|pair| pair[0].path == pair[1].path)
    {
        return Err(HaulError::new(
            218,
            "bucking.quota.slate",
            "duplicate supplied paths are not distinct alternatives",
        ));
    }
    let mut prepared = PreparedSlate {
        stem: input.stem,
        graph_inputs: super::record::stem_digest(input.stem, context.condition)?,
        slate_inputs: Digest32([0; 32]),
        arcs,
        candidates,
        source: input.evidence.clone(),
        evidence: evidence::meet(&class, &input.evidence.class),
    };
    prepared.slate_inputs = record::slate_digest(&prepared)?;
    Ok(prepared)
}

struct SearchBudget {
    used: u64,
    limit: u64,
}
impl SearchBudget {
    fn visit(&mut self) -> Result<(), HaulError> {
        self.used = self
            .used
            .checked_add(1)
            .filter(|n| *n <= self.limit)
            .ok_or_else(|| {
                HaulError::new(
                    242,
                    "bucking.quota.search",
                    "exact joint search exhausted its declared node budget; no optimum returned",
                )
            })?;
        Ok(())
    }
}
struct Solution {
    picks: Vec<usize>,
    value: WideFrac,
}
struct Search<'a, 'g, 'w> {
    slates: &'a [PreparedSlate<'g>],
    capacities: &'a [AdmittedQuota<'a>],
    suffix: Vec<WideFrac>,
    work: &'w mut WorkBudget,
    nodes: &'w mut SearchBudget,
    best: Option<Solution>,
}
impl Search<'_, '_, '_> {
    fn visit(
        &mut self,
        depth: usize,
        picks: &mut Vec<usize>,
        used: &mut [WideFrac],
        value: &WideFrac,
    ) -> Result<(), HaulError> {
        if depth == self.slates.len() {
            let replace = if let Some(best) = &self.best {
                let order = value.cmp(&best.value, self.work)?;
                order == Ordering::Greater
                    || (order == Ordering::Equal && picks.as_slice() < best.picks.as_slice())
            } else {
                true
            };
            if replace {
                self.best = Some(Solution {
                    picks: picks.clone(),
                    value: value.clone(),
                });
            }
            return Ok(());
        }
        for choice in 0..self.slates[depth].candidates.len() {
            self.nodes.visit()?;
            let candidate = &self.slates[depth].candidates[choice];
            let next_value = value.add(&candidate.value, self.work)?;
            if let Some(best) = &self.best {
                let upper = next_value.add(&self.suffix[depth + 1], self.work)?;
                // Equal bounds remain searchable: a later branch may win the
                // canonical full-path tie even when its value cannot improve.
                if upper.cmp(&best.value, self.work)? == Ordering::Less {
                    continue;
                }
            }
            let mut updates = Vec::with_capacity(candidate.uses.len());
            let mut fits = true;
            for (bucket, amount) in &candidate.uses {
                let next = used[*bucket].add(amount, self.work)?;
                if next.cmp(
                    self.capacities[*bucket].input.capacity.fraction(),
                    self.work,
                )? == Ordering::Greater
                {
                    fits = false;
                    break;
                }
                updates.push((*bucket, next));
            }
            if !fits {
                continue;
            }
            for (bucket, previous) in &mut updates {
                std::mem::swap(&mut used[*bucket], previous);
            }
            picks.push(choice);
            self.visit(depth + 1, picks, used, &next_value)?;
            picks.pop();
            for (bucket, previous) in updates {
                used[bucket] = previous;
            }
        }
        Ok(())
    }
}

fn solve_joint(
    slates: &[PreparedSlate<'_>],
    quotas: &[AdmittedQuota<'_>],
    work: &mut WorkBudget,
    nodes: &mut SearchBudget,
) -> Result<Solution, HaulError> {
    let mut suffix = vec![WideFrac::integer(0); slates.len() + 1];
    for index in (0..slates.len()).rev() {
        let mut best = &slates[index].candidates[0].value;
        for option in &slates[index].candidates[1..] {
            if option.value.cmp(best, work)? == Ordering::Greater {
                best = &option.value;
            }
        }
        suffix[index] = best.add(&suffix[index + 1], work)?;
    }
    let mut search = Search {
        slates,
        capacities: quotas,
        suffix,
        work,
        nodes,
        best: None,
    };
    search.visit(
        0,
        &mut Vec::with_capacity(slates.len()),
        &mut vec![WideFrac::integer(0); quotas.len()],
        &WideFrac::integer(0),
    )?;
    search.best.ok_or_else(|| {
        HaulError::new(
            110,
            "bucking.quota.infeasible",
            "no feasible combination selects one complete supplied pattern for every stem",
        )
    })
}

#[allow(clippy::too_many_arguments)]
fn replay_joint(
    slates: &[PreparedSlate<'_>],
    quotas: &[AdmittedQuota<'_>],
    buckets: &BTreeMap<BuckDestination, usize>,
    solution: Solution,
    inputs: Digest32,
    class: &EvidenceClass,
    money: &MoneyContext,
    context: &BuckingContext<'_>,
    work: &mut WorkBudget,
) -> Result<QuotaDrawResult, HaulError> {
    let mut value = WideFrac::integer(0);
    let mut used = vec![WideFrac::integer(0); quotas.len()];
    let mut selected = Vec::with_capacity(slates.len());
    for (slate, &choice) in slates.iter().zip(&solution.picks) {
        let chosen = &slate.candidates[choice];
        let replayed = candidate(slate.stem, chosen.path.clone(), &slate.arcs, buckets, work)?;
        if replayed.value != chosen.value || replayed.uses != chosen.uses {
            return Err(HaulError::new(
                218,
                "bucking.quota.replay",
                "selected pattern does not reproduce its admitted value and quota use",
            ));
        }
        let mut arcs = Vec::with_capacity(chosen.path.len());
        for &index in &chosen.path {
            let weighted = &slate.arcs[index];
            let arc = weighted.arc;
            arcs.push(BuckedArc {
                source: arc.id(),
                from_mm: arc.input.from_mm,
                to_mm: arc.input.to_mm,
                destination: arc.input.destination.clone(),
                quantity: weighted.quantity.clone(),
                quantity_context: arc.quantity.clone(),
                value: ExactBuckingValue {
                    money: money.clone(),
                    value: weighted.value.clone(),
                },
                evidence: class.clone(),
            });
        }
        for (bucket, amount) in replayed.uses {
            used[bucket] = used[bucket].add(&amount, work)?;
        }
        value = value.add(&replayed.value, work)?;
        selected.push(QuotaSelectedPattern {
            selection_inputs: inputs,
            slate_inputs: slate.slate_inputs,
            pattern: BuckPattern {
                condition: context.condition,
                graph_inputs: slate.graph_inputs,
                stem: slate.stem.stem,
                draw: slate.stem.draw,
                weight: slate.stem.weight,
                start_mm: slate.stem.start_mm,
                terminal_mm: slate.stem.terminal_mm,
                arcs,
                value: ExactBuckingValue {
                    money: money.clone(),
                    value: replayed.value,
                },
                evidence: class.clone(),
            },
        });
    }
    if selected.len() != slates.len()
        || solution.picks.len() != slates.len()
        || value != solution.value
    {
        return Err(HaulError::new(
            218,
            "bucking.quota.replay",
            "joint replay lost a stem or changed the exact objective",
        ));
    }
    let mut uses = Vec::with_capacity(quotas.len());
    for (quota, used) in quotas.iter().zip(used) {
        if used.cmp(quota.input.capacity.fraction(), work)? == Ordering::Greater {
            return Err(HaulError::new(
                218,
                "bucking.quota.replay",
                "joint replay exceeds a shared quota",
            ));
        }
        let remainder = quota.input.capacity.fraction().sub(&used, work)?;
        let q = |amount| {
            MeasuredQty::from_fraction(
                amount,
                quota.input.capacity.unit(),
                quota.input.capacity.measurand().clone(),
                context.quantities,
            )
        };
        uses.push(BuckingQuotaUse {
            destination: quota.input.destination.clone(),
            capacity: quota.input.capacity.clone(),
            allocated: q(used)?,
            remaining: q(remainder)?,
            admission: quota.admission.clone(),
            evidence: class.clone(),
        });
    }
    Ok(QuotaDrawResult {
        draw: slates[0].stem.draw,
        selected,
        quotas: uses,
        value: ExactBuckingValue {
            money: money.clone(),
            value,
        },
        evidence: class.clone(),
    })
}

/// Exact joint optimum over the supplied complete paths. No paths are generated,
/// no stem is silently deferred, and no optimality outside these slates is implied.
/// All graphs, paths, quotas and evidence are admitted before any search begins.
pub fn optimize_bucking_quotas(
    request: &QuotaRequest<'_>,
    context: &BuckingContext<'_>,
    limits: QuotaLimits,
) -> Result<QuotaBuckingReport, HaulError> {
    let mut bytes = preflight(request)?;
    if limits.search_nodes > MAX_QUOTA_SEARCH_NODES {
        return Err(HaulError::new(
            242,
            "bucking.quota.search",
            "requested search budget exceeds the implementation limit",
        ));
    }
    let mut work = WorkBudget::new(limits.work_limit)?;
    let mut ordered: Vec<_> = request.slates.iter().collect();
    ordered.sort_by_key(|slate| (slate.stem.draw, slate.stem.stem));
    let mut identities = BTreeSet::new();
    let mut money = None;
    let mut quantity = None;
    let mut classes = Vec::new();
    for slate in &ordered {
        if !identities.insert((slate.stem.stem, slate.stem.draw)) {
            return Err(HaulError::new(
                160,
                "bucking.quota.stem.draw",
                "one stem may have only one supplied slate in each draw",
            ));
        }
        classes.push(validate_graph(
            slate.stem,
            context,
            &mut money,
            &mut quantity,
        )?);
    }
    let money = money.expect("validated nonempty graphs");
    let quantity = quantity.expect("validated graph quantity");
    let mut ordered_quotas: Vec<_> = request.quotas.iter().collect();
    ordered_quotas.sort_by(|a, b| a.destination.cmp(&b.destination));
    let mut quotas = Vec::with_capacity(ordered_quotas.len());
    let mut buckets = BTreeMap::new();
    let mut quota_evidence = EvidenceClass::Derived;
    for input in ordered_quotas {
        if input.destination.outlet.as_str().len() > MAX_FIELD_BYTES {
            return Err(HaulError::new(
                242,
                "bucking.quota.destination",
                "destination label exceeds its bound",
            ));
        }
        MarketNodeId::new(input.destination.outlet.as_str()).map_err(|_| {
            HaulError::new(
                218,
                "bucking.quota.destination",
                "invalid destination identifier",
            )
        })?;
        canonical::to_bytes(&input.evidence.class)?;
        let admission = QuantityContext::admit(&input.capacity, context.quantities)?;
        quantity.compatible(&admission)?;
        if buckets
            .insert(input.destination.clone(), quotas.len())
            .is_some()
        {
            return Err(HaulError::new(
                218,
                "bucking.quota.destination",
                "duplicate outlet/product quota bucket",
            ));
        }
        let input_bytes = record::quota_input(input, &admission)?;
        charge_bytes(&mut bytes, input_bytes.len())?;
        quota_evidence = evidence::meet(&quota_evidence, &input.evidence.class);
        quotas.push(AdmittedQuota {
            input,
            admission,
            input_bytes,
        });
    }
    let mut prepared = Vec::with_capacity(ordered.len());
    for (input, class) in ordered.iter().zip(classes) {
        prepared.push(prepare_slate(
            input, context, &money, class, &buckets, &mut work,
        )?);
    }
    let input_bytes = record::inputs(&prepared, &quotas, context.condition)?;
    preflight_result(&prepared, &quotas, input_bytes.len())?;
    let inputs = Digest32::derive(
        "fforest-market/woodflow/supplied-bucking-quotas-inputs-v1",
        &input_bytes,
    );
    let mut nodes = SearchBudget {
        used: 0,
        limit: limits.search_nodes,
    };
    let mut draws = Vec::new();
    let mut start = 0;
    let mut overall = EvidenceClass::Derived;
    while start < prepared.len() {
        let mut end = start + 1;
        while end < prepared.len() && prepared[end].stem.draw == prepared[start].stem.draw {
            end += 1;
        }
        let group = &prepared[start..end];
        let class = group.iter().fold(quota_evidence.clone(), |class, slate| {
            evidence::meet(&class, &slate.evidence)
        });
        let solution = solve_joint(group, &quotas, &mut work, &mut nodes)?;
        draws.push(replay_joint(
            group, &quotas, &buckets, solution, inputs, &class, &money, context, &mut work,
        )?);
        overall = evidence::meet(&overall, &class);
        start = end;
    }
    let mut report = QuotaBuckingReport {
        condition: context.condition,
        inputs,
        input_bytes,
        draws,
        evidence: overall,
        work_used: work.used(),
        search_nodes: nodes.used,
        result_bytes: Vec::new(),
    };
    report.result_bytes = record::result(&report)?;
    Ok(report)
}
