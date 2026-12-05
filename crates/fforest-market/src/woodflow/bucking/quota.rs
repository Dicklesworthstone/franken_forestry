//! Bounded exact destination-capacity fallback for caller-supplied stem graphs.
//! Each state's key is the exact vector of consumed capacities. At the same
//! station and usage vector only the most valuable complete suffix can matter.
//! The next stem's start frontier is the preceding stem's terminal frontier.
use super::*;
use fforest_core::canonical::{Value, obj};

const MAX_QUOTAS: usize = 8;
const MAX_STATES: usize = 8_192;
const MAX_TRANSITIONS: usize = 262_144;
const MAX_OUTPUT_BYTES: usize = 32 * 1024 * 1024;
// A reduced fraction stores two sign/length-prefixed integers. Reserve their
// full admitted limb extent, since exact sums may grow beyond the input size.
const MAX_FRACTION_BYTES: usize = 2 * (3 + 4 * fforest_core::money::wide::MAX_LIMBS);

fn charge_output(bytes: &mut usize, size: usize, copies: usize) -> Result<(), HaulError> {
    *bytes = size
        .checked_mul(copies)
        .and_then(|size| bytes.checked_add(size))
        .filter(|size| *size <= MAX_OUTPUT_BYTES)
        .ok_or_else(|| {
            HaulError::new(
                242,
                "bucking.quotas.output",
                "repeated quota and pattern output exceeds its byte bound",
            )
        })?;
    Ok(())
}

/// Bound retained payloads before either solver branch can clone them. This is
/// conservative: it charges all possible selected arcs and feasible usage rows,
/// even when the eventual solution selects fewer arcs or proves infeasibility.
fn preflight_output(roster: &AdmittedRoster<'_>, quota_bytes: usize) -> Result<(), HaulError> {
    let mut bytes = 0;
    let draws = roster.ordered.chunk_by(|a, b| a.draw == b.draw).count();
    charge_output(&mut bytes, quota_bytes, draws)?;
    for group in roster.ordered.chunk_by(|a, b| a.draw == b.draw) {
        // Draw value context and fixed draw fields; the source arc record is a
        // conservative bound on its complete money/evidence context.
        charge_output(&mut bytes, group[0].arcs[0].input_bytes.len(), 1)?;
        charge_output(&mut bytes, MAX_FRACTION_BYTES + 512, 1)?;
    }
    for stem in &roster.ordered {
        charge_output(&mut bytes, stem.arcs[0].input_bytes.len(), 1)?;
        charge_output(&mut bytes, MAX_FRACTION_BYTES + 512, 1)?;
        for arc in &stem.arcs {
            // A BuckedArc keeps its measured quantity, the zero admission
            // anchor and definition bytes, plus money/destination/evidence.
            // Three complete source encodings bound that repeated metadata.
            charge_output(&mut bytes, arc.input_bytes.len(), 3)?;
            charge_output(&mut bytes, 2 * MAX_FRACTION_BYTES + 512, 1)?;
        }
    }
    Ok(())
}

/// An upper limit on weighted quantity for one exact (outlet, product) pair,
/// applied independently to each draw. Unlisted destinations are unrestricted.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuckQuota {
    pub destination: BuckDestination,
    pub capacity: MeasuredQty,
    pub evidence: HaulEvidence,
}

/// Complete exact optimum or proved infeasibility. Resource exhaustion is a
/// separate error. The usage vector follows the returned canonical quota order.
#[derive(Clone, Debug, Eq, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum QuotaOutcome {
    Optimal {
        patterns: Vec<BuckPattern>,
        value: ExactBuckingValue,
        used: Vec<MeasuredQty>,
    },
    Infeasible,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuotaDraw {
    pub condition: WorldConditionId,
    pub draw: u32,
    pub inputs: Digest32,
    pub quotas: Vec<BuckQuota>,
    pub evidence: EvidenceClass,
    pub outcome: QuotaOutcome,
}

struct State {
    used: Vec<WideFrac>,
    value: WideFrac,
    link: Option<usize>,
}

struct Graph<'a> {
    stem: &'a SuppliedStem,
    digest: Digest32,
    arcs: Vec<PreparedArc>,
    outgoing: Vec<Vec<usize>>,
}

struct Link {
    arc: usize,
    next: Option<usize>,
}

struct Candidate {
    state: State,
    arc: usize,
    // Order of (first arc, complete suffix) inside this vertex.
    order: (usize, usize),
}

fn extend(
    graph: &Graph<'_>,
    terminal: Vec<State>,
    quotas: &[BuckQuota],
    links: &mut Vec<Link>,
    transitions: &mut usize,
    work: &mut WorkBudget,
) -> Result<Vec<State>, HaulError> {
    let top = graph.outgoing.len() - 1;
    let mut rows: Vec<Vec<State>> = (0..=top).map(|_| Vec::new()).collect();
    rows[top] = terminal;
    for vertex in (0..top).rev() {
        let mut best = BTreeMap::<Vec<u8>, Candidate>::new();
        for (arc_rank, &arc_index) in graph.outgoing[vertex].iter().enumerate() {
            let arc = &graph.arcs[arc_index];
            let quota = arc
                .key
                .destination
                .as_ref()
                .and_then(|d| quotas.binary_search_by(|q| q.destination.cmp(d)).ok());
            for (suffix_rank, suffix) in rows[arc.to].iter().enumerate() {
                *transitions += 1;
                if *transitions > MAX_TRANSITIONS {
                    return Err(HaulError::new(
                        242,
                        "bucking.quotas.transitions",
                        "exact quota search exceeded its transition budget",
                    ));
                }
                let mut used = suffix.used.clone();
                if let Some(i) = quota {
                    used[i] = used[i].add(arc.quantity.fraction(), work)?;
                    if used[i].cmp(quotas[i].capacity.fraction(), work)? == Ordering::Greater {
                        continue;
                    }
                }
                let value = arc.value.add(&suffix.value, work)?;
                // WideFrac's canonical, self-delimiting binary encoding makes
                // byte equality exactly rational equality without rounding.
                let key = used.iter().flat_map(WideFrac::to_bytes).collect::<Vec<_>>();
                if let Some(previous) = best.get(&key) {
                    if value.cmp(&previous.state.value, work)? != Ordering::Greater {
                        continue; // equal value: first path is lexicographically smallest
                    }
                } else if links.len() + best.len() >= MAX_STATES {
                    return Err(HaulError::new(
                        242,
                        "bucking.quotas.states",
                        "exact quota search exceeded its state budget",
                    ));
                }
                best.insert(
                    key,
                    Candidate {
                        state: State {
                            used,
                            value,
                            link: suffix.link,
                        },
                        arc: arc_index,
                        order: (arc_rank, suffix_rank),
                    },
                );
            }
        }
        let mut retained: Vec<_> = best.into_values().collect();
        retained.sort_unstable_by_key(|candidate| candidate.order);
        rows[vertex] = retained
            .into_iter()
            .map(|candidate| {
                let mut state = candidate.state;
                let index = links.len();
                links.push(Link {
                    arc: candidate.arc,
                    next: state.link,
                });
                state.link = Some(index);
                state
            })
            .collect();
    }
    Ok(std::mem::take(&mut rows[0]))
}

fn optimum(
    patterns: Vec<BuckPattern>,
    total: WideFrac,
    usage: Vec<WideFrac>,
    quotas: &[BuckQuota],
    money: &MoneyContext,
    context: &BuckingContext<'_>,
) -> Result<QuotaOutcome, HaulError> {
    let used = usage
        .into_iter()
        .zip(quotas)
        .map(|(fraction, quota)| {
            MeasuredQty::from_fraction(
                fraction,
                quota.capacity.unit(),
                quota.capacity.measurand().clone(),
                context.quantities,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(QuotaOutcome::Optimal {
        patterns,
        value: ExactBuckingValue {
            money: money.clone(),
            value: total,
        },
        used,
    })
}

/// Dropping every capacity constraint gives an upper bound on joint value.
/// If this particular canonical maximizer fits, it is also the first feasible
/// maximizer under the joint tie rule (stem order, then full arc-key path).
fn independent_optimum_if_feasible(
    graphs: &[Graph<'_>],
    quotas: &[BuckQuota],
    context: &BuckingContext<'_>,
    class: &EvidenceClass,
    money: &MoneyContext,
    work: &mut WorkBudget,
) -> Result<Option<QuotaOutcome>, HaulError> {
    let mut patterns = Vec::with_capacity(graphs.len());
    let mut usage = vec![WideFrac::integer(0); quotas.len()];
    let mut total = WideFrac::integer(0);
    for graph in graphs {
        let choices = solve(&graph.arcs, &graph.outgoing, false, work)?;
        let pattern = replay(
            graph.stem,
            context.condition,
            graph.digest,
            &graph.arcs,
            &choices,
            class,
            money,
            work,
        )?;
        for arc in pattern.arcs() {
            if let Some(i) = arc.destination().and_then(|destination| {
                quotas
                    .binary_search_by(|q| q.destination.cmp(destination))
                    .ok()
            }) {
                usage[i] = usage[i].add(arc.quantity().fraction(), work)?;
                if usage[i].cmp(quotas[i].capacity.fraction(), work)? == Ordering::Greater {
                    return Ok(None);
                }
            }
        }
        total = total.add(pattern.value().fraction(), work)?;
        patterns.push(pattern);
    }
    optimum(patterns, total, usage, quotas, money, context).map(Some)
}

fn solve_draw(
    graphs: &[Graph<'_>],
    quotas: &[BuckQuota],
    context: &BuckingContext<'_>,
    class: &EvidenceClass,
    money: &MoneyContext,
    transitions: &mut usize,
    work: &mut WorkBudget,
) -> Result<QuotaOutcome, HaulError> {
    if let Some(optimum) =
        independent_optimum_if_feasible(graphs, quotas, context, class, money, work)?
    {
        return Ok(optimum);
    }
    let zero_usage = vec![WideFrac::integer(0); quotas.len()];
    let mut frontier = vec![State {
        used: zero_usage.clone(),
        value: WideFrac::integer(0),
        link: None,
    }];
    let mut links = Vec::new();
    for graph in graphs.iter().rev() {
        frontier = extend(graph, frontier, quotas, &mut links, transitions, work)?;
        if frontier.is_empty() {
            return Ok(QuotaOutcome::Infeasible);
        }
    }
    let mut states = frontier.into_iter();
    let mut winner = states.next().expect("nonempty frontier");
    for state in states {
        if state.value.cmp(&winner.value, work)? == Ordering::Greater {
            winner = state;
        }
    }
    let mut next = winner.link;
    let mut patterns = Vec::with_capacity(graphs.len());
    let mut total = WideFrac::integer(0);
    let mut usage = zero_usage;
    for graph in graphs {
        let top = graph.outgoing.len() - 1;
        let mut choices = vec![None; top + 1];
        let mut vertex = 0;
        let mut value = WideFrac::integer(0);
        while vertex != top {
            let link = &links[next.expect("complete path link")];
            let arc = &graph.arcs[link.arc];
            debug_assert_eq!(arc.from, vertex);
            choices[vertex] = Some(Choice {
                next: Some(link.arc),
                value: WideFrac::integer(0),
            });
            value = value.add(&arc.value, work)?;
            if let Some(i) = arc
                .key
                .destination
                .as_ref()
                .and_then(|d| quotas.binary_search_by(|q| q.destination.cmp(d)).ok())
            {
                usage[i] = usage[i].add(arc.quantity.fraction(), work)?;
            }
            vertex = arc.to;
            next = link.next;
        }
        choices[0].as_mut().expect("nonempty path").value = value;
        let pattern = replay(
            graph.stem,
            context.condition,
            graph.digest,
            &graph.arcs,
            &choices,
            class,
            money,
            work,
        )?;
        total = total.add(pattern.value().fraction(), work)?;
        patterns.push(pattern);
    }
    if next.is_some() || usage != winner.used || total != winner.value {
        return Err(HaulError::new(
            218,
            "bucking.quotas.replay",
            "selected paths disagree with exact quota optimum",
        ));
    }
    optimum(patterns, total, usage, quotas, money, context)
}

/// Jointly optimize complete, indivisible weighted-stem patterns under up to
/// eight exact caps. Alternative draws start with fresh capacities. Uses a
/// bounded sparse DP and returns no partial optimum if a budget is exhausted.
pub fn optimize_bucking_with_quotas(
    stems: &[SuppliedStem],
    quotas: &[BuckQuota],
    context: &BuckingContext<'_>,
    work_limit: u64,
) -> Result<Vec<QuotaDraw>, HaulError> {
    if quotas.is_empty() || quotas.len() > MAX_QUOTAS {
        return Err(HaulError::new(
            if quotas.is_empty() { 110 } else { 242 },
            "bucking.quotas",
            "supply one to eight destination quotas",
        ));
    }
    let mut work = WorkBudget::new(work_limit)?;
    let roster = admit(stems, context)?;
    let units = &roster.ordered[0].arcs[0].quantity;
    let mut sorted: Vec<_> = quotas.iter().collect();
    sorted.sort_by(|a, b| a.destination.cmp(&b.destination));
    if sorted
        .windows(2)
        .any(|p| p[0].destination == p[1].destination)
    {
        return Err(HaulError::new(
            110,
            "bucking.quotas.destination",
            "duplicate outlet/product quota",
        ));
    }
    let mut quota_class = EvidenceClass::Derived;
    let mut rows = Vec::with_capacity(sorted.len());
    let mut quota_bytes = 0;
    for quota in &sorted {
        if quota.destination.outlet.as_str().len() > MAX_FIELD_BYTES {
            return Err(HaulError::new(
                242,
                "bucking.quotas.destination",
                "outlet label exceeds its bound",
            ));
        }
        MarketNodeId::new(quota.destination.outlet.as_str()).map_err(|_| {
            HaulError::new(
                218,
                "bucking.quotas.destination",
                "invalid outlet identifier",
            )
        })?;
        let evidence_bytes = canonical::to_bytes(&quota.evidence.class)?;
        let coordinate = QuantityContext::admit(&quota.capacity, context.quantities)?;
        units.compatible(&coordinate)?;
        // Every draw returns the capacity and, if feasible, another quantity
        // with this full immutable coordinate. Charge both before cloning.
        charge_output(&mut quota_bytes, coordinate.definition.len(), 2)?;
        charge_output(
            &mut quota_bytes,
            canonical::to_bytes(quota.capacity.measurand())?.len(),
            2,
        )?;
        charge_output(&mut quota_bytes, MAX_FRACTION_BYTES, 2)?;
        charge_output(&mut quota_bytes, quota.destination.outlet.as_str().len(), 1)?;
        charge_output(&mut quota_bytes, evidence_bytes.len() + 512, 1)?;
        quota_class = evidence::meet(&quota_class, &quota.evidence.class);
        rows.push(obj([
            ("outlet", quota.destination.outlet.to_value()),
            ("product", quota.destination.product.to_value()),
            (
                "capacity",
                canonical::hex_bytes(&quota.capacity.fraction().to_bytes()),
            ),
            ("source", quota.evidence.source.digest.to_value()),
            ("class", quota.evidence.class.to_value()),
        ]));
    }
    preflight_output(&roster, quota_bytes)?;
    let sorted: Vec<_> = sorted.into_iter().cloned().collect();
    let input_bytes = record::inputs(&roster.ordered, context.condition)?;
    let inputs = Digest32::derive(
        "fforest-market/woodflow/supplied-quota-bucking-v1",
        &canonical::encode(&obj([
            (
                "graphs",
                Digest32::derive(
                    "fforest-market/woodflow/supplied-bucking-inputs-v1",
                    &input_bytes,
                )
                .to_value(),
            ),
            ("quotas", Value::Array(rows)),
        ]))?,
    );
    let mut draws = Vec::new();
    let mut start = 0;
    let mut transitions = 0;
    for group in roster.ordered.chunk_by(|a, b| a.draw == b.draw) {
        let mut class = quota_class.clone();
        let mut graphs = Vec::with_capacity(group.len());
        for (stem, evidence_class) in group.iter().zip(&roster.classes[start..]) {
            class = evidence::meet(&class, evidence_class);
            let (arcs, mut outgoing) = prepare(stem, context, &roster.money, &mut work)?;
            // A disconnected graph is a malformed input even when another
            // stem already makes a quota infeasible.
            let top = outgoing.len() - 1;
            let mut complete = vec![false; top + 1];
            complete[top] = true;
            for vertex in (0..top).rev() {
                complete[vertex] = outgoing[vertex].iter().any(|&i| complete[arcs[i].to]);
            }
            if !complete[0] {
                return Err(HaulError::new(
                    110,
                    "bucking.path",
                    "no complete path from declared stump to terminal",
                ));
            }
            for edges in &mut outgoing {
                edges.sort_unstable_by(|&a, &b| arcs[a].key.cmp(&arcs[b].key));
            }
            graphs.push(Graph {
                stem,
                arcs,
                outgoing,
                digest: record::stem_digest(stem, context.condition)?,
            });
        }
        let outcome = solve_draw(
            &graphs,
            &sorted,
            context,
            &class,
            &roster.money,
            &mut transitions,
            &mut work,
        )?;
        draws.push(QuotaDraw {
            condition: context.condition,
            draw: group[0].draw,
            inputs,
            quotas: sorted.clone(),
            evidence: class,
            outcome,
        });
        start += group.len();
    }
    Ok(draws)
}
