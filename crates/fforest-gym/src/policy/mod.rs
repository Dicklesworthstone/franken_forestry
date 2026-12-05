//! Bounded, deterministic decisions from a checked supplied policy (§27.4).
//!
//! Check before binding state. Each call consumes an entire logical epoch:
//! due tiers execute in Company/Ownership/Stand order, and an error publishes
//! neither action intents nor state writes. The caller owns the due schedule,
//! admitted actor projection, claim truth, action feasibility and permissions.
//! This library does not execute forestry, payment or reservation effects.

mod actions;
mod arithmetic;
mod environment;
mod record;
mod run;

use crate::wire::*;
use fforest_core::{
    canonical,
    ids::{Digest32, Principal},
    money::{FaUnitScales, Money, MoneyBasisBook},
    refusal::{self, REF_110, REF_111, REF_319, REF_330, Refusal, RefusalCode},
    time::ForestTime,
    units::{
        AxisBound, AxisKey, BasisTag, ExactQty, ExactValue, MeasUnit, MeasurandId, UnitRegistry,
    },
};
pub use record::{interpreter_digest, state_schema};
use std::{collections::BTreeMap, fmt};

const MAX_CHANNELS: usize = 4096;
const MAX_QUANTITY_BINDINGS: usize = 256;
const MAX_TEXT_BYTES: usize = 1024;
const MAX_PROGRAM_BYTES: usize = 4 * 1024 * 1024;
const MAX_STORED_EDGES: usize = 65536;
const MAX_DOMAIN_TERMS: usize = 4096;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FailureKind {
    InvalidPolicy,
    Ineligible,
    UnsupportedAction,
}
/// A supplied-kernel failure with a registered code reference. This is not a
/// completed S0 Refusal envelope: gym teaching/driver rows remain separate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PolicyError {
    code: RefusalCode,
    kind: FailureKind,
    field: &'static str,
    detail: &'static str,
}
impl PolicyError {
    pub fn code(&self) -> RefusalCode {
        self.code
    }
    pub fn kind(&self) -> FailureKind {
        self.kind
    }
    pub fn field(&self) -> &'static str {
        self.field
    }
    pub fn detail(&self) -> &'static str {
        self.detail
    }
    fn ineligible(mut self) -> Self {
        self.kind = FailureKind::Ineligible;
        self
    }

    /// Convert this policy error into a deterministic, catalogue-backed S0
    /// [`Refusal`] with its exact spine exit code (never exit 1). If `self.code`
    /// is already owned in the refusal catalogue, it is emitted directly;
    /// otherwise an owned M0 fallback code is emitted while preserving the
    /// target M2 `refNNN` code in the locator.
    pub fn to_refusal(&self) -> Refusal {
        let seg = sanitize_segment(self.field);
        let where_ = format!("gym.policy.{seg}.ref{:03}", self.code.0);
        if refusal::row(self.code).is_some() && !self.code.is_retired() && self.code != REF_330 {
            return Refusal::at(self.code, where_).expect("owned policy refusal");
        }
        let fallback = if self.code.0 == 624 {
            REF_111
        } else {
            match self.kind {
                FailureKind::Ineligible => REF_319,
                FailureKind::InvalidPolicy | FailureKind::UnsupportedAction => REF_110,
            }
        };
        Refusal::at(fallback, where_).expect("owned M0 policy fallback refusal")
    }
}

fn sanitize_segment(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "field".to_owned()
    } else {
        cleaned
    }
}
impl fmt::Display for PolicyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at {}: {}", self.code, self.field, self.detail)
    }
}
impl std::error::Error for PolicyError {}
fn error(code: u16, field: &'static str, detail: &'static str) -> PolicyError {
    PolicyError {
        code: RefusalCode(code),
        kind: FailureKind::InvalidPolicy,
        field,
        detail,
    }
}
fn invalid(field: &'static str, detail: &'static str) -> PolicyError {
    error(612, field, detail)
}
fn exhausted(field: &'static str, detail: &'static str) -> PolicyError {
    error(624, field, detail)
}
fn text_ok(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_TEXT_BYTES
        && value.trim() == value
        && !value.chars().any(char::is_control)
}

fn measurand_bounded(value: &MeasurandId) -> bool {
    text_ok(value.method.as_str())
        && value.bases.len() <= 32
        && value.bases.iter().all(|b| match b {
            BasisTag::Merch(id) => text_ok(&id.0),
            BasisTag::Rule(id) => text_ok(&id.0),
            _ => true,
        })
}
fn kind_bounded(value: &ScalarType) -> bool {
    match value {
        ScalarType::Money { unit, .. } => text_ok(&unit.code),
        _ => true,
    }
}
fn axis_bounded(value: &AxisKey) -> bool {
    match value {
        AxisKey::Measurand(m) => measurand_bounded(m),
        AxisKey::Code(c) => text_ok(c.as_str()),
    }
}
fn author_bounded(author: &Principal) -> bool {
    match author {
        Principal::Model { id, .. } => text_ok(id.as_str()),
        Principal::Agent {
            program,
            model,
            version,
            session,
        } => [
            program.as_str(),
            model.as_str(),
            version.as_str(),
            session.as_str(),
        ]
        .into_iter()
        .all(text_ok),
        Principal::Human { person, role } => text_ok(person.as_str()) && text_ok(role.as_str()),
        Principal::Reference {
            institution,
            series,
        } => text_ok(institution.as_str()) && text_ok(series.as_str()),
        Principal::Baseline { id } => text_ok(id.as_str()),
    }
}

fn scalar_text(value: &Scalar) -> Result<(), PolicyError> {
    match value {
        Scalar::Money(m) if !text_ok(&m.unit.code) => Err(exhausted(
            "scalar",
            "money coordinate text exceeds its bound",
        )),
        Scalar::Id(s) if !text_ok(s) => Err(invalid(
            "scalar",
            "Id must be nonempty bounded text without controls",
        )),
        _ => Ok(()),
    }
}

/// Registry snapshots and scalar coordinate declarations supplied by the
/// caller. Registry admission is not an authority grant. Hidden channel
/// declarations can identify forbidden reads, but their values are not inputs.
pub struct CheckContext<'a> {
    pub channels: &'a [ChannelSpec],
    pub quantities: &'a [QuantityBinding],
    pub units: &'a UnitRegistry,
    pub money: &'a MoneyBasisBook,
    pub fa: &'a FaUnitScales,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum NodeType {
    Scalar(ScalarType),
    Effect,
    Never,
}
impl NodeType {
    fn numeric(&self) -> bool {
        matches!(
            self,
            Self::Scalar(ScalarType::Ratio | ScalarType::Money { .. } | ScalarType::Qty { .. })
        )
    }
}
#[derive(Clone, Debug)]
pub struct CheckedPolicy {
    program: PolicyProgram,
    channels: BTreeMap<ChannelId, ChannelSpec>,
    quantities: BTreeMap<MeasUnit, QuantityBinding>,
    units: UnitRegistry,
    money: MoneyBasisBook,
    fa: FaUnitScales,
    types: Vec<NodeType>,
    slot_types: Vec<ScalarType>,
    shapes: Vec<Option<actions::ActionShape>>,
    expanded: Vec<u32>,
    depths: Vec<u32>,
    digest: Digest32,
    bytes: Vec<u8>,
}
/// No public fields or unchecked restore path: slots and epoch stay bound to
/// one checked artifact. Clone intentionally forks a local simulation branch.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PolicyState {
    policy: Digest32,
    slots: Vec<Scalar>,
    last_epoch: Option<ForestTime>,
}
impl PolicyState {
    pub fn policy(&self) -> Digest32 {
        self.policy
    }
    pub fn slots(&self) -> &[Scalar] {
        &self.slots
    }
    pub fn last_epoch(&self) -> Option<ForestTime> {
        self.last_epoch
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EmittedAction {
    tier: DecisionTier,
    node: u32,
    kind: TierActionKind,
    action: TierAction,
    args: Vec<Scalar>,
}
impl EmittedAction {
    pub fn tier(&self) -> DecisionTier {
        self.tier
    }
    pub fn node(&self) -> u32 {
        self.node
    }
    pub fn action(&self) -> &TierAction {
        &self.action
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DecisionBatch {
    policy: Digest32,
    at: ForestTime,
    before: Digest32,
    after: Digest32,
    actions: Vec<EmittedAction>,
    steps: Vec<(DecisionTier, u32)>,
    handled: Vec<(DecisionTier, RefusalCode)>,
    digest: Digest32,
    bytes: Vec<u8>,
}
impl DecisionBatch {
    pub fn policy(&self) -> Digest32 {
        self.policy
    }
    pub fn at(&self) -> ForestTime {
        self.at
    }
    pub fn actions(&self) -> &[EmittedAction] {
        &self.actions
    }
    pub fn steps(&self) -> &[(DecisionTier, u32)] {
        &self.steps
    }
    pub fn handled_refusals(&self) -> &[(DecisionTier, RefusalCode)] {
        &self.handled
    }
    pub fn state_before(&self) -> Digest32 {
        self.before
    }
    pub fn state_after(&self) -> Digest32 {
        self.after
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn supplied_bytes(&self) -> &[u8] {
        &self.bytes
    }
}
impl BoundedState {
    pub fn new(max_bytes: u32, slots: Vec<Scalar>) -> Result<Self, PolicyError> {
        let schema = state_schema(&slots)?;
        Ok(Self {
            max_bytes,
            schema,
            slots,
        })
    }
}

impl CheckedPolicy {
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    /// Canonical supplied-kernel identity bytes, not FMT-POLICY-1.
    pub fn supplied_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn limits(&self) -> InterpreterLimits {
        self.program.limits
    }
    pub fn bind(&self) -> PolicyState {
        PolicyState {
            policy: self.digest,
            slots: self.program.state.slots.clone(),
            last_epoch: None,
        }
    }
    pub fn entry_bound(&self, tier: DecisionTier) -> Option<(u32, u32)> {
        self.program.tiers.iter().find(|t| t.tier == tier).map(|t| {
            (
                self.expanded[t.entry as usize],
                self.depths[t.entry as usize],
            )
        })
    }
    pub fn state_digest(&self, state: &PolicyState) -> Result<Digest32, PolicyError> {
        if state.policy != self.digest {
            return Err(invalid(
                "state.policy",
                "state is bound to a different checked policy",
            ));
        }
        let bytes = record::runtime_state(state, &self.program.state)?;
        Ok(Digest32::derive("FFOREST-SUPPLIED-POLICY-1/state", &bytes))
    }
    /// Evaluate every supplied due tier exactly once in canonical tier order.
    /// An immediate retry or older epoch refuses without changing state.
    pub fn decide(
        &self,
        state: &mut PolicyState,
        frame: &ActorFrame,
        due: &[DecisionTier],
    ) -> Result<DecisionBatch, PolicyError> {
        run::decide(self, state, frame, due)
    }
    fn bind_qty(&self, value: ExactQty) -> Result<ExactValue, PolicyError> {
        let coordinate = self
            .quantities
            .get(&value.unit)
            .ok_or_else(|| invalid("quantity", "unit has no explicit measurand binding"))?;
        self.units
            .bind_exact(value, coordinate.measurand.bases.clone())
            .map_err(|_| invalid("quantity", "quantity unit or bases are not admitted"))
    }
    fn admit_kind(&self, kind: &ScalarType) -> Result<(), PolicyError> {
        if !kind_bounded(kind) {
            return Err(exhausted(
                "scalar",
                "scalar coordinate text exceeds its bound",
            ));
        }
        match kind {
            ScalarType::Qty { unit } => {
                self.bind_qty(ExactQty::new(0, 0, *unit))?;
            }
            ScalarType::Money { unit, basis } => {
                let value = Money::from_minor_units(0, unit.clone(), *basis, &self.money, &self.fa)
                    .map_err(|_| invalid("money", "money unit or basis is not admitted"))?;
                canonical::to_bytes(&value)
                    .map_err(|_| invalid("money", "invalid money coordinate"))?;
            }
            _ => {}
        }
        Ok(())
    }
    fn admit_scalar(&self, value: &Scalar) -> Result<(), PolicyError> {
        scalar_text(value)?;
        self.admit_kind(&value.kind())?;
        canonical::encode(&record::scalar(value))
            .map_err(|_| invalid("scalar", "noncanonical scalar"))?;
        Ok(())
    }
    fn state_fits(&self, slots: &[Scalar]) -> Result<(), PolicyError> {
        if slots.len() != self.slot_types.len()
            || slots
                .iter()
                .zip(&self.slot_types)
                .any(|(s, k)| s.kind() != *k)
        {
            return Err(invalid("state", "state slot kinds changed"));
        }
        let len = record::state_bytes(&self.program.state, slots)?.len();
        let limit = self
            .program
            .limits
            .state_bytes
            .min(self.program.state.max_bytes)
            .min(65536);
        if len > limit as usize {
            return Err(exhausted(
                "state",
                "canonical BoundedState exceeds its declared byte limit",
            ));
        }
        Ok(())
    }
}

/// Static check only: arithmetic nodes are never evaluated here, including
/// constant expressions in untaken branches. Structural action tags, vector
/// lengths and Option-presence flags must be literal constant nodes.
pub fn check(
    mut program: PolicyProgram,
    context: CheckContext<'_>,
) -> Result<CheckedPolicy, PolicyError> {
    let limits = program.limits;
    let ceilings = InterpreterLimits::default();
    if limits.dag_nodes == 0
        || limits.depth == 0
        || limits.steps_per_epoch == 0
        || limits.dag_nodes > ceilings.dag_nodes
        || limits.depth > ceilings.depth
        || limits.steps_per_epoch > ceilings.steps_per_epoch
        || limits.state_bytes > ceilings.state_bytes
        || program.state.max_bytes > ceilings.state_bytes
    {
        return Err(exhausted(
            "limits",
            "limits may lower the registered ceilings, never raise them",
        ));
    }
    if program.dag.is_empty()
        || program.dag.len() > limits.dag_nodes as usize
        || context.channels.len() > MAX_CHANNELS
        || context.quantities.len() > MAX_QUANTITY_BINDINGS
        || program.state.slots.len() > 4096
        || program.domain.boxes.len() > 4096
        || program.tiers.len() > 3
        || program.hooks.len() > 4096
    {
        return Err(exhausted(
            "program",
            "supplied policy collection exceeds its bound",
        ));
    }
    for value in program
        .state
        .slots
        .iter()
        .chain(program.dag.iter().filter_map(|node| {
            if let Node::Const(value) = node {
                Some(value)
            } else {
                None
            }
        }))
    {
        scalar_text(value)?;
    }
    if !author_bounded(&program.author) {
        return Err(exhausted("author", "principal text exceeds its bound"));
    }
    canonical::to_bytes(&program.author).map_err(|_| invalid("author", "invalid principal"))?;
    if program.state.schema != state_schema(&program.state.slots)? {
        return Err(invalid(
            "state.schema",
            "state schema does not match the P-8 list of slot kinds",
        ));
    }
    program.tiers.sort_by_key(|t| t.tier);
    program.hooks.sort_by_key(|h| h.trigger);
    if program.tiers.is_empty()
        || program.tiers.len() > 3
        || program.tiers.windows(2).any(|w| w[0].tier == w[1].tier)
        || program.hooks.len() > 4096
        || program
            .hooks
            .windows(2)
            .any(|w| w[0].trigger == w[1].trigger)
    {
        return Err(invalid(
            "entries",
            "empty or duplicate tier entries, or duplicate hooks",
        ));
    }
    let mut channels = BTreeMap::new();
    for channel in context.channels {
        if !text_ok(&channel.id.0) || channels.contains_key(&channel.id) {
            return Err(invalid("channels", "invalid or duplicate channel ID"));
        }
        let frozen = if channel.access == AccessClass::Actor {
            if !kind_bounded(&channel.kind)
                || channel.axis.as_ref().is_some_and(|a| !axis_bounded(a))
            {
                return Err(exhausted(
                    "channels",
                    "actor channel metadata exceeds its text bound",
                ));
            }
            channel.clone()
        } else {
            // Do not inspect, copy or hash critic/evaluation metadata.
            ChannelSpec {
                id: channel.id.clone(),
                access: channel.access,
                kind: ScalarType::Bool,
                axis: None,
            }
        };
        channels.insert(channel.id.clone(), frozen);
    }
    let mut quantities = BTreeMap::new();
    for binding in context.quantities {
        if !measurand_bounded(&binding.measurand) {
            return Err(exhausted(
                "quantity",
                "measurand metadata exceeds its bound",
            ));
        }
        binding
            .measurand
            .validate()
            .map_err(|_| invalid("quantity", "invalid measurand identity"))?;
        let row = context
            .units
            .row(binding.unit)
            .ok_or_else(|| invalid("quantity", "unit definition is absent"))?;
        if row.dimension != binding.measurand.kind
            || context
                .units
                .bind_exact(
                    ExactQty::new(0, 0, binding.unit),
                    binding.measurand.bases.clone(),
                )
                .is_err()
            || quantities.insert(binding.unit, binding.clone()).is_some()
        {
            return Err(invalid(
                "quantity",
                "duplicate unit binding or mismatched measurand/bases",
            ));
        }
    }
    let slot_types = program.state.slots.iter().map(Scalar::kind).collect();
    let mut checked = CheckedPolicy {
        program,
        channels,
        quantities,
        units: context.units.clone(),
        money: context.money.clone(),
        fa: context.fa.clone(),
        types: Vec::new(),
        slot_types,
        shapes: Vec::new(),
        expanded: Vec::new(),
        depths: Vec::new(),
        digest: Digest32::default(),
        bytes: Vec::new(),
    };
    for slot in &checked.program.state.slots {
        checked.admit_scalar(slot)?;
    }
    checked.state_fits(&checked.program.state.slots)?;
    let mut axes = BTreeMap::new();
    for channel in checked.channels.values() {
        if channel.access != AccessClass::Actor {
            continue;
        }
        checked.admit_kind(&channel.kind)?;
        if let Some(axis) = &channel.axis {
            canonical::to_bytes(axis).map_err(|_| invalid("domain", "invalid channel axis"))?;
            match (axis, &channel.kind) {
                (AxisKey::Measurand(measurand), ScalarType::Qty { unit })
                    if checked
                        .quantities
                        .get(unit)
                        .is_some_and(|q| &q.measurand == measurand) => {}
                (AxisKey::Code(_), ScalarType::Id) => {}
                _ => {
                    return Err(invalid(
                        "domain",
                        "actor channel kind does not match its domain axis",
                    ));
                }
            }
            if axes.insert(axis.clone(), &channel.kind).is_some() {
                return Err(invalid(
                    "domain",
                    "domain axis has multiple actor channel bindings",
                ));
            }
        }
    }
    // An empty list means no admissible domain; use one empty ValidityBox for
    // an unconstrained domain. Every declared axis needs an actor channel.
    let mut domain_terms = 0_usize;
    for domain in &checked.program.domain.boxes {
        domain_terms = domain_terms.saturating_add(domain.axes().len());
        for (axis, bound) in domain.axes() {
            if !axis_bounded(axis) {
                return Err(exhausted(
                    "domain",
                    "domain metadata exceeds its text bound",
                ));
            }
            if let AxisBound::Codes(codes) = bound {
                domain_terms = domain_terms.saturating_add(codes.len());
                if codes.iter().any(|c| !text_ok(c.as_str())) {
                    return Err(exhausted("domain", "code axis text exceeds its bound"));
                }
            }
        }
        if domain_terms > MAX_DOMAIN_TERMS {
            return Err(exhausted(
                "domain",
                "domain axes and code sets exceed their aggregate bound",
            ));
        }
        canonical::to_bytes(domain).map_err(|_| invalid("domain", "invalid validity box"))?;
        for (axis, bound) in domain.axes() {
            let kind = axes
                .get(axis)
                .ok_or_else(|| invalid("domain", "domain axis has no actor channel"))?;
            match (bound, *kind) {
                (AxisBound::Range { lo, hi }, ScalarType::Qty { unit })
                    if lo.unit == *unit && hi.unit == *unit =>
                {
                    checked.bind_qty(*lo)?;
                    checked.bind_qty(*hi)?;
                }
                (AxisBound::Codes(_), ScalarType::Id) => {}
                _ => {
                    return Err(invalid(
                        "domain",
                        "domain bound coordinates differ from actor channel",
                    ));
                }
            }
        }
    }
    let mut stored_edges = 0_usize;
    for i in 0..checked.program.dag.len() {
        let node = &checked.program.dag[i];
        if let Node::Emit { args, .. } | Node::Seq(args) = node
            && args.len() > limits.dag_nodes as usize
        {
            return Err(exhausted(
                "dag",
                "node argument list exceeds the declared node limit",
            ));
        }
        let children = children(node);
        stored_edges = stored_edges.saturating_add(children.len());
        if stored_edges > MAX_STORED_EDGES {
            return Err(exhausted(
                "dag",
                "stored DAG edges exceed the supplied-kernel bound",
            ));
        }
        if children.len() > limits.dag_nodes as usize {
            return Err(exhausted(
                "dag",
                "node argument list exceeds the declared node limit",
            ));
        }
        if children.iter().any(|&child| child as usize >= i) {
            return Err(invalid(
                "dag",
                "operands must refer strictly to earlier nodes",
            ));
        }
        let expanded = children.iter().fold(1_u32, |n, &c| {
            n.saturating_add(checked.expanded[c as usize])
                .min(limits.dag_nodes + 1)
        });
        let depth = 1 + children
            .iter()
            .map(|&c| checked.depths[c as usize])
            .max()
            .unwrap_or(0);
        let kind = infer(&checked, node)?;
        let shape = if let Node::Emit { action, args } = node {
            Some(actions::check(
                *action,
                args,
                &checked.program.dag,
                &checked.types,
            )?)
        } else {
            None
        };
        checked.types.push(kind);
        checked.shapes.push(shape);
        checked.expanded.push(expanded);
        checked.depths.push(depth);
    }
    for entry in checked
        .program
        .tiers
        .iter()
        .map(|t| t.entry)
        .chain(checked.program.hooks.iter().map(|h| h.entry))
    {
        let i = entry as usize;
        if !matches!(
            checked.types.get(i),
            Some(NodeType::Effect | NodeType::Never)
        ) {
            return Err(invalid(
                "entry",
                "tier and hook entries must be effects or refusal nodes",
            ));
        }
        if checked.expanded[i] > limits.dag_nodes || checked.depths[i] > u32::from(limits.depth) {
            return Err(exhausted(
                "entry",
                "tree-expanded entry size or depth exceeds its limit",
            ));
        }
    }
    for hook in &checked.program.hooks {
        actions::live_code(hook.trigger)?;
    }
    checked.bytes = record::program(&checked)?;
    if checked.bytes.len() > MAX_PROGRAM_BYTES {
        return Err(exhausted(
            "program",
            "canonical supplied policy exceeds the byte ceiling",
        ));
    }
    checked.digest = Digest32::derive("FFOREST-SUPPLIED-POLICY-1", &checked.bytes);
    Ok(checked)
}
fn children(node: &Node) -> Vec<u32> {
    match node {
        Node::Cmp(_, a, b)
        | Node::And(a, b)
        | Node::Or(a, b)
        | Node::Add(a, b)
        | Node::Sub(a, b)
        | Node::Mul(a, b)
        | Node::Div(a, b) => vec![*a, *b],
        Node::Not(a) | Node::SetState(_, a) => vec![*a],
        Node::Select(a, b, c) => vec![*a, *b, *c],
        Node::Emit { args, .. } | Node::Seq(args) => args.clone(),
        _ => vec![],
    }
}
fn infer(policy: &CheckedPolicy, node: &Node) -> Result<NodeType, PolicyError> {
    let ty = |i: u32| &policy.types[i as usize];
    let bool_type = NodeType::Scalar(ScalarType::Bool);
    let ratio_type = NodeType::Scalar(ScalarType::Ratio);
    let require_bool = |i: u32| {
        if ty(i) == &bool_type {
            Ok(())
        } else {
            Err(invalid("dag", "Bool operand required"))
        }
    };
    Ok(match node {
        Node::Const(value) => {
            policy.admit_scalar(value)?;
            NodeType::Scalar(value.kind())
        }
        Node::Obs(id) => {
            let channel = policy
                .channels
                .get(id)
                .ok_or_else(|| invalid("channel", "unknown observation channel"))?;
            if channel.access != AccessClass::Actor {
                return Err(error(601, "channel", "policy may read only actor channels"));
            }
            NodeType::Scalar(channel.kind.clone())
        }
        Node::State(slot) => NodeType::Scalar(
            policy
                .slot_types
                .get(usize::from(*slot))
                .cloned()
                .ok_or_else(|| invalid("state", "state slot index is out of range"))?,
        ),
        Node::Cmp(_, a, b) => {
            if ty(*a) != ty(*b) || !matches!(ty(*a), NodeType::Scalar(_)) {
                return Err(invalid(
                    "dag",
                    "comparison requires identical scalar kinds and coordinates",
                ));
            }
            bool_type
        }
        Node::And(a, b) | Node::Or(a, b) => {
            require_bool(*a)?;
            require_bool(*b)?;
            bool_type
        }
        Node::Not(a) => {
            require_bool(*a)?;
            bool_type
        }
        Node::Add(a, b) | Node::Sub(a, b) => {
            if ty(*a) != ty(*b) || !ty(*a).numeric() {
                return Err(invalid(
                    "dag",
                    "addition/subtraction requires identical numeric coordinates",
                ));
            }
            ty(*a).clone()
        }
        Node::Mul(a, b) => {
            if ty(*a) != &ratio_type || !ty(*b).numeric() {
                return Err(invalid(
                    "dag",
                    "multiplication requires Ratio times a numeric scalar",
                ));
            }
            ty(*b).clone()
        }
        Node::Div(a, b) => {
            if !ty(*a).numeric() || !ty(*b).numeric() {
                return Err(invalid("dag", "division requires numeric scalars"));
            }
            if ty(*b) == &ratio_type {
                ty(*a).clone()
            } else if ty(*a) == ty(*b) {
                ratio_type
            } else {
                return Err(invalid(
                    "dag",
                    "division requires a Ratio divisor or identical coordinates",
                ));
            }
        }
        Node::Select(condition, yes, no) => {
            require_bool(*condition)?;
            if ty(*yes) == ty(*no) {
                ty(*yes).clone()
            } else if ty(*yes) == &NodeType::Never {
                ty(*no).clone()
            } else if ty(*no) == &NodeType::Never {
                ty(*yes).clone()
            } else {
                return Err(invalid("dag", "Select branches have different kinds"));
            }
        }
        Node::Emit { .. } => NodeType::Effect,
        Node::Refuse(code) => {
            actions::live_code(*code)?;
            NodeType::Never
        }
        Node::SetState(slot, value) => {
            let target = policy
                .slot_types
                .get(usize::from(*slot))
                .ok_or_else(|| invalid("state", "state slot index is out of range"))?;
            if ty(*value) != &NodeType::Scalar(target.clone()) {
                return Err(invalid(
                    "state",
                    "SetState would change the slot kind or coordinates",
                ));
            }
            NodeType::Effect
        }
        Node::Seq(args) => args
            .last()
            .map(|i| ty(*i).clone())
            .unwrap_or(NodeType::Effect),
    })
}

#[cfg(test)]
mod refusal_adapter_tests {
    use super::*;

    #[test]
    fn policy_error_maps_to_owned_refusal() {
        let cases = [
            invalid("program", "invalid policy"),
            exhausted("budget", "step limit"),
            error(612, "tier", "ineligible").ineligible(),
            PolicyError {
                code: RefusalCode(615),
                kind: FailureKind::UnsupportedAction,
                field: "action.kind",
                detail: "unsupported",
            },
            error(108, "channel", "lookahead"),
        ];
        for err in cases {
            let r = err.to_refusal();
            let entry = refusal::row(r.code()).expect("catalogue row exists");
            assert_eq!(r.exit(), entry.exit);
            assert_ne!(r.exit().0, 1);
            assert!(!r.code().is_retired());
            assert!(r.where_().as_str().contains(&format!("ref{:03}", err.code().0)));
        }
    }
}
