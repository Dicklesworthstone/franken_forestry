use super::*;
use fforest_core::{
    ids::CodeId,
    money::wide::WorkBudget,
    units::{AxisValue, BoxPoint},
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
enum Value {
    Scalar(Scalar),
    Effect,
}
impl Value {
    fn scalar(self) -> Result<Scalar, Signal> {
        match self {
            Self::Scalar(value) => Ok(value),
            Self::Effect => Err(Signal::Error(invalid("dag", "scalar operand required"))),
        }
    }
    fn boolean(self) -> Result<bool, Signal> {
        match self {
            Self::Scalar(Scalar::Bool(value)) => Ok(value),
            _ => Err(Signal::Error(invalid("dag", "Bool operand required"))),
        }
    }
}
enum Signal {
    Refuse(RefusalCode),
    Error(PolicyError),
}
impl From<PolicyError> for Signal {
    fn from(error: PolicyError) -> Self {
        Self::Error(error)
    }
}

struct Evaluation<'a> {
    policy: &'a CheckedPolicy,
    observations: BTreeMap<ChannelId, &'a ActorObservation>,
    state: PolicyState,
    // Values and decoded effects are computed at most once per epoch. Every
    // invocation still traverses the actual expanded path and debits a visit.
    memo: Vec<Option<Value>>,
    action_memo: Vec<Option<TierAction>>,
    committed: BTreeSet<u32>,
    pending_actions: Vec<EmittedAction>,
    pending_action_nodes: BTreeSet<u32>,
    pending_writes: BTreeMap<u32, (u16, Scalar)>,
    actions: Vec<EmittedAction>,
    handled: Vec<(DecisionTier, RefusalCode)>,
    tier: DecisionTier,
    steps: u32,
    work: WorkBudget,
}
impl Evaluation<'_> {
    fn debit(&mut self) -> Result<(), Signal> {
        if self.steps == self.policy.program.limits.steps_per_epoch {
            return Err(Signal::Error(exhausted(
                "steps",
                "tree-expanded evaluation budget exhausted",
            )));
        }
        self.steps += 1;
        Ok(())
    }
    fn cached(&mut self, i: usize, value: Value) -> Value {
        self.memo[i].get_or_insert(value).clone()
    }
    fn eval(&mut self, index: u32) -> Result<Value, Signal> {
        self.debit()?;
        let i = index as usize;
        // Cloning a bounded node avoids holding a borrow of the checked
        // artifact while walking child nodes with mutable evaluation state.
        let node = self.policy.program.dag[i].clone();
        let value = match node {
            Node::Const(value) => self.cached(i, Value::Scalar(value)),
            Node::Obs(channel) => {
                if let Some(value) = &self.memo[i] {
                    return Ok(value.clone());
                }
                let value = self
                    .observations
                    .get(&channel)
                    .and_then(|o| o.value.as_ref())
                    .cloned()
                    .ok_or(Signal::Refuse(RefusalCode(605)))?;
                self.cached(i, Value::Scalar(value))
            }
            Node::State(slot) => {
                if let Some(value) = &self.memo[i] {
                    return Ok(value.clone());
                }
                self.cached(
                    i,
                    Value::Scalar(self.state.slots[usize::from(slot)].clone()),
                )
            }
            Node::Cmp(op, a, b) => {
                let a = self.eval(a)?.scalar()?;
                let b = self.eval(b)?.scalar()?;
                if let Some(value) = &self.memo[i] {
                    return Ok(value.clone());
                }
                let result = arithmetic::compare(self.policy, op, &a, &b)?;
                self.cached(i, Value::Scalar(Scalar::Bool(result)))
            }
            Node::And(a, b) | Node::Or(a, b) => {
                // Only Select is a lazy opcode in semantics version 1.
                let a = self.eval(a)?.boolean()?;
                let b = self.eval(b)?.boolean()?;
                if let Some(value) = &self.memo[i] {
                    return Ok(value.clone());
                }
                let result = if matches!(self.policy.program.dag[i], Node::And(..)) {
                    a && b
                } else {
                    a || b
                };
                self.cached(i, Value::Scalar(Scalar::Bool(result)))
            }
            Node::Not(a) => {
                let a = self.eval(a)?.boolean()?;
                if let Some(value) = &self.memo[i] {
                    return Ok(value.clone());
                }
                self.cached(i, Value::Scalar(Scalar::Bool(!a)))
            }
            Node::Add(a, b) | Node::Sub(a, b) => {
                let a = self.eval(a)?.scalar()?;
                let b = self.eval(b)?.scalar()?;
                if let Some(value) = &self.memo[i] {
                    return Ok(value.clone());
                }
                let subtract = matches!(self.policy.program.dag[i], Node::Sub(..));
                let value = arithmetic::add_sub(self.policy, &a, &b, subtract)?;
                self.cached(i, Value::Scalar(value))
            }
            Node::Mul(a, b) | Node::Div(a, b) => {
                let a = self.eval(a)?.scalar()?;
                let b = self.eval(b)?.scalar()?;
                if let Some(value) = &self.memo[i] {
                    return Ok(value.clone());
                }
                let value = if matches!(self.policy.program.dag[i], Node::Mul(..)) {
                    arithmetic::multiply(self.policy, &a, &b, &mut self.work)?
                } else {
                    arithmetic::divide(self.policy, &a, &b, &mut self.work)?
                };
                self.cached(i, Value::Scalar(value))
            }
            Node::Select(condition, yes, no) => {
                let condition = self.eval(condition)?.boolean()?;
                let selected = self.eval(if condition { yes } else { no })?;
                self.cached(i, selected)
            }
            Node::Emit { action: kind, args } => {
                let mut values = Vec::with_capacity(args.len());
                for arg in args {
                    values.push(self.eval(arg)?.scalar()?);
                }
                let action = match &self.action_memo[i] {
                    Some(action) => action.clone(),
                    None => {
                        let shape = self.policy.shapes[i]
                            .as_ref()
                            .expect("opaque checked Emit shape");
                        let action = actions::decode(shape, &values)?;
                        self.action_memo[i] = Some(action.clone());
                        action
                    }
                };
                if !self.committed.contains(&index) && self.pending_action_nodes.insert(index) {
                    self.pending_actions.push(EmittedAction {
                        tier: self.tier,
                        node: index,
                        kind,
                        action,
                        args: values,
                    });
                }
                self.cached(i, Value::Effect)
            }
            Node::Refuse(code) => return Err(Signal::Refuse(code)),
            Node::SetState(slot, value) => {
                let value = self.eval(value)?.scalar()?;
                if !self.committed.contains(&index) {
                    self.pending_writes.entry(index).or_insert((slot, value));
                }
                self.cached(i, Value::Effect)
            }
            Node::Seq(args) => {
                let mut value = Value::Effect;
                for arg in args {
                    value = self.eval(arg)?;
                }
                self.cached(i, value)
            }
        };
        Ok(value)
    }
    fn rollback_entry(&mut self) {
        self.pending_actions.clear();
        self.pending_action_nodes.clear();
        self.pending_writes.clear();
    }
    fn commit_entry(&mut self) -> Result<(), PolicyError> {
        // Node order, not evaluation order, determines simultaneous writes.
        for (&node, (slot, value)) in &self.pending_writes {
            self.state.slots[usize::from(*slot)] = value.clone();
            self.committed.insert(node);
        }
        self.policy.state_fits(&self.state.slots)?;
        self.pending_writes.clear();
        self.committed.append(&mut self.pending_action_nodes);
        self.actions.append(&mut self.pending_actions);
        Ok(())
    }
    fn entry(&mut self, start: Result<u32, RefusalCode>) -> Result<(), PolicyError> {
        let mut next = start;
        let mut visited_hooks = BTreeSet::new();
        loop {
            let result = match next {
                Ok(index) => self.eval(index),
                Err(code) => Err(Signal::Refuse(code)),
            };
            match result {
                Ok(_) => return self.commit_entry(),
                Err(Signal::Error(error)) => return Err(error.ineligible()),
                Err(Signal::Refuse(code)) => {
                    // No partial original-entry effect survives its refusal.
                    // Memoized values/decoded intents may be reused by a hook;
                    // only successful effects enter the epoch-wide once set.
                    self.rollback_entry();
                    let hook = self.policy.program.hooks.iter().find(|h| h.trigger == code);
                    let Some(hook) = hook else {
                        return Err(PolicyError {
                            code,
                            kind: FailureKind::UnsupportedAction,
                            field: "refusal",
                            detail: "no declared exception hook handles this refusal",
                        });
                    };
                    if !visited_hooks.insert(code) {
                        return Err(exhausted("hooks", "exception hook cycle").ineligible());
                    }
                    self.handled.push((self.tier, code));
                    next = Ok(hook.entry);
                }
            }
        }
    }
}

pub(super) fn admit_observations<'a>(
    policy: &CheckedPolicy,
    frame: &'a ActorFrame,
) -> Result<(BTreeMap<ChannelId, &'a ActorObservation>, BoxPoint), PolicyError> {
    if frame.rung < policy.program.rung_min {
        return Err(invalid(
            "rung",
            "observation rung is below the policy minimum",
        ));
    }
    if frame.observations.len() > MAX_CHANNELS {
        return Err(exhausted(
            "observations",
            "actor frame exceeds the channel bound",
        ));
    }
    let mut observations = BTreeMap::new();
    let mut point = BoxPoint::new();
    for observation in &frame.observations {
        let spec = policy
            .channels
            .get(&observation.channel)
            .ok_or_else(|| invalid("observations", "unknown extra observation channel"))?;
        if spec.access != AccessClass::Actor {
            return Err(error(
                601,
                "observations",
                "actor frames cannot contain hidden channels",
            ));
        }
        if observations
            .insert(observation.channel.clone(), observation)
            .is_some()
        {
            return Err(invalid("observations", "duplicate observation channel"));
        }
        if observation.available_at > frame.at {
            return Err(error(
                108,
                "observations",
                "observation was not available at the decision epoch",
            ));
        }
        canonical::to_bytes(&observation.claim)
            .map_err(|_| invalid("observations", "invalid claim reference"))?;
        if let Some(value) = &observation.value {
            policy.admit_scalar(value)?;
            if value.kind() != spec.kind {
                return Err(invalid(
                    "observations",
                    "observation kind or coordinates differ from the checked channel",
                ));
            }
            if let Some(axis) = &spec.axis {
                let value = match value {
                    Scalar::Qty(q) => AxisValue::Quantity(*q),
                    Scalar::Id(id) => AxisValue::Code(
                        CodeId::new(id)
                            .map_err(|_| invalid("observations", "invalid code axis value"))?,
                    ),
                    _ => return Err(invalid("domain", "invalid domain channel kind")),
                };
                point.insert(axis.clone(), value);
            }
        }
    }
    Ok((observations, point))
}

pub(super) fn decide(
    policy: &CheckedPolicy,
    state: &mut PolicyState,
    frame: &ActorFrame,
    due: &[DecisionTier],
) -> Result<DecisionBatch, PolicyError> {
    decide_inner(policy, state, frame, due).map_err(|error| {
        if error.kind == FailureKind::UnsupportedAction {
            error
        } else {
            error.ineligible()
        }
    })
}
fn decide_inner(
    policy: &CheckedPolicy,
    state: &mut PolicyState,
    frame: &ActorFrame,
    due: &[DecisionTier],
) -> Result<DecisionBatch, PolicyError> {
    if state.policy != policy.digest {
        return Err(invalid(
            "state.policy",
            "state is bound to a different checked policy",
        ));
    }
    if state
        .last_epoch
        .is_some_and(|previous| frame.at <= previous)
    {
        return Err(invalid(
            "epoch",
            "duplicate or reordered logical decision epoch",
        ));
    }
    if frame.rung < policy.program.rung_min {
        return Err(invalid(
            "rung",
            "observation rung is below the policy minimum",
        ));
    }
    if due.is_empty() || due.len() > 3 {
        return Err(invalid(
            "tiers",
            "supply one to three distinct declared due tiers",
        ));
    }
    let tiers: BTreeSet<_> = due.iter().copied().collect();
    if tiers.len() != due.len()
        || tiers
            .iter()
            .any(|tier| !policy.program.tiers.iter().any(|entry| &entry.tier == tier))
    {
        return Err(invalid("tiers", "duplicate or undeclared due tier"));
    }
    let (observations, point) = admit_observations(policy, frame)?;
    let inside = policy
        .program
        .domain
        .boxes
        .iter()
        .any(|domain| domain.check(&point).is_ok());
    let before = policy.state_digest(state)?;
    let mut evaluation = Evaluation {
        policy,
        observations,
        state: state.clone(),
        memo: vec![None; policy.program.dag.len()],
        action_memo: vec![None; policy.program.dag.len()],
        committed: BTreeSet::new(),
        pending_actions: Vec::new(),
        pending_action_nodes: BTreeSet::new(),
        pending_writes: BTreeMap::new(),
        actions: Vec::new(),
        handled: Vec::new(),
        tier: DecisionTier::Company,
        steps: 0,
        work: WorkBudget::new(arithmetic::WIDE_WORK_LIMIT).map_err(arithmetic::wide)?,
    };
    let mut steps = Vec::new();
    for tier in tiers {
        evaluation.tier = tier;
        evaluation.steps = 0;
        let entry = policy
            .program
            .tiers
            .iter()
            .find(|entry| entry.tier == tier)
            .expect("checked due tier")
            .entry;
        evaluation.entry(if inside {
            Ok(entry)
        } else {
            Err(RefusalCode(605))
        })?;
        steps.push((tier, evaluation.steps));
    }
    evaluation.state.last_epoch = Some(frame.at);
    policy.state_fits(&evaluation.state.slots)?;
    let after = policy.state_digest(&evaluation.state)?;
    let mut batch = DecisionBatch {
        policy: policy.digest,
        at: frame.at,
        before,
        after,
        actions: evaluation.actions,
        steps,
        handled: evaluation.handled,
        digest: Digest32::default(),
        bytes: Vec::new(),
    };
    batch.bytes = record::decision(&batch, frame)?;
    batch.digest = Digest32::derive("FFOREST-SUPPLIED-POLICY-1/decision", &batch.bytes);
    // The only externally visible mutation, after every tier, hook, integer
    // operation, state bound and receipt encoding has succeeded.
    *state = evaluation.state;
    Ok(batch)
}
