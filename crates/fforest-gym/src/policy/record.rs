//! Canonical bytes for supplied-kernel identities, separate from FMT-POLICY-1.
use super::{CheckedPolicy, DecisionBatch, PolicyError, PolicyState, exhausted, invalid};
use crate::wire::*;
use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    ids::{Digest32, InterpreterDigest, SchemaId},
};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn tier(t: DecisionTier) -> &'static str {
    match t {
        DecisionTier::Company => "Company",
        DecisionTier::Ownership => "Ownership",
        DecisionTier::Stand => "Stand",
    }
}
pub(super) fn rung(r: Rung) -> &'static str {
    match r {
        Rung::StandTable => "StandTable",
        Rung::TreeList => "TreeList",
    }
}
fn access(a: AccessClass) -> &'static str {
    match a {
        AccessClass::Actor => "Actor",
        AccessClass::CriticOnly => "CriticOnly",
        AccessClass::EvaluationOnly => "EvaluationOnly",
    }
}
pub(super) fn action(a: TierActionKind) -> &'static str {
    match a {
        TierActionKind::Stand => "Stand",
        TierActionKind::Sell => "Sell",
        TierActionKind::Reserve => "Reserve",
        TierActionKind::Measure => "Measure",
        TierActionKind::Abstain => "Abstain",
    }
}
fn kind_name(t: &ScalarType) -> &'static str {
    match t {
        ScalarType::Bool => "Bool",
        ScalarType::Ratio => "Ratio",
        ScalarType::Money { .. } => "Money",
        ScalarType::Qty { .. } => "Qty",
        ScalarType::Id => "Id",
    }
}
fn scalar_kind_name(s: &Scalar) -> &'static str {
    match s {
        Scalar::Bool(_) => "Bool",
        Scalar::Ratio(_) => "Ratio",
        Scalar::Money(_) => "Money",
        Scalar::Qty(_) => "Qty",
        Scalar::Id(_) => "Id",
    }
}
pub(super) fn scalar(s: &Scalar) -> Value {
    let value = match s {
        Scalar::Bool(v) => v.to_value(),
        Scalar::Ratio(v) => v.to_value(),
        Scalar::Money(v) => v.to_value(),
        Scalar::Qty(v) => v.to_value(),
        Scalar::Id(v) => v.to_value(),
    };
    obj([("kind", Value::str(scalar_kind_name(s))), ("value", value)])
}
fn kind(t: &ScalarType) -> Value {
    match t {
        ScalarType::Money { unit, basis } => obj([
            ("kind", Value::str("Money")),
            ("unit", unit.to_value()),
            ("basis", basis.to_value()),
        ]),
        ScalarType::Qty { unit } => obj([("kind", Value::str("Qty")), ("unit", unit.to_value())]),
        _ => Value::str(kind_name(t)),
    }
}
pub fn state_schema(slots: &[Scalar]) -> Result<SchemaId, PolicyError> {
    if slots.len() > 4096 {
        return Err(exhausted("state.schema", "slot count exceeds its bound"));
    }
    let value = Value::Array(
        slots
            .iter()
            .map(|s| Value::str(scalar_kind_name(s)))
            .collect(),
    );
    let bytes = canonical::encode(&value)
        .map_err(|_| invalid("state.schema", "cannot encode slot kinds"))?;
    SchemaId::new(Digest32::derive("FMT-POLICY-1/state-schema", &bytes).to_hex())
        .map_err(|_| invalid("state.schema", "invalid schema identity"))
}
pub fn interpreter_digest() -> InterpreterDigest {
    InterpreterDigest(Digest32::derive("FMT-POLICY-1/interpreter", &[1, 0, 1, 0]))
}
pub(super) fn state_body(state: &BoundedState, slots: &[Scalar]) -> Value {
    obj([
        ("max_bytes", state.max_bytes.to_value()),
        ("schema", state.schema.to_value()),
        ("slots", Value::Array(slots.iter().map(scalar).collect())),
    ])
}
pub(super) fn state_bytes(state: &BoundedState, slots: &[Scalar]) -> Result<Vec<u8>, PolicyError> {
    canonical::encode(&state_body(state, slots))
        .map_err(|_| invalid("state", "cannot encode bounded state"))
}
pub(super) fn runtime_state(
    state: &PolicyState,
    model: &BoundedState,
) -> Result<Vec<u8>, PolicyError> {
    canonical::encode(&obj([
        ("policy", state.policy.to_value()),
        ("last_epoch", state.last_epoch.to_value()),
        ("state", state_body(model, &state.slots)),
    ]))
    .map_err(|_| invalid("state", "cannot encode policy state"))
}
fn refs(v: &[u32]) -> Value {
    Value::Array(v.iter().map(Canonical::to_value).collect())
}
fn node(n: &Node) -> Value {
    let pair = |tag: &str, a: u32, b: u32| obj([("op", Value::str(tag)), ("args", refs(&[a, b]))]);
    match n {
        Node::Const(v) => obj([("op", Value::str("Const")), ("value", scalar(v))]),
        Node::Obs(id) => obj([("op", Value::str("Obs")), ("channel", Value::str(&id.0))]),
        Node::State(slot) => obj([("op", Value::str("State")), ("slot", slot.to_value())]),
        Node::Cmp(op, a, b) => obj([
            ("op", Value::str("Cmp")),
            (
                "cmp",
                Value::str(match op {
                    CmpOp::Lt => "Lt",
                    CmpOp::Le => "Le",
                    CmpOp::Eq => "Eq",
                    CmpOp::Ne => "Ne",
                    CmpOp::Ge => "Ge",
                    CmpOp::Gt => "Gt",
                }),
            ),
            ("args", refs(&[*a, *b])),
        ]),
        Node::And(a, b) => pair("And", *a, *b),
        Node::Or(a, b) => pair("Or", *a, *b),
        Node::Add(a, b) => pair("Add", *a, *b),
        Node::Sub(a, b) => pair("Sub", *a, *b),
        Node::Mul(a, b) => pair("Mul", *a, *b),
        Node::Div(a, b) => pair("Div", *a, *b),
        Node::Not(a) => obj([("op", Value::str("Not")), ("args", refs(&[*a]))]),
        Node::Select(a, b, c) => obj([("op", Value::str("Select")), ("args", refs(&[*a, *b, *c]))]),
        Node::Emit { action: a, args } => obj([
            ("op", Value::str("Emit")),
            ("action", Value::str(action(*a))),
            ("args", refs(args)),
        ]),
        Node::Refuse(code) => obj([("op", Value::str("Refuse")), ("code", code.to_value())]),
        Node::SetState(slot, value) => obj([
            ("op", Value::str("SetState")),
            ("slot", slot.to_value()),
            ("args", refs(&[*value])),
        ]),
        Node::Seq(args) => obj([("op", Value::str("Seq")), ("args", refs(args))]),
    }
}
pub(super) fn program(p: &CheckedPolicy) -> Result<Vec<u8>, PolicyError> {
    let mut money = BTreeSet::new();
    for kind in p
        .channels
        .values()
        .filter(|c| c.access == AccessClass::Actor)
        .map(|c| &c.kind)
        .chain(p.types.iter().filter_map(|t| {
            if let super::NodeType::Scalar(k) = t {
                Some(k)
            } else {
                None
            }
        }))
        .chain(p.slot_types.iter())
    {
        if let ScalarType::Money { unit, basis } = kind {
            money.insert((unit.clone(), *basis));
        }
    }
    let money: Result<Vec<_>, PolicyError> = money
        .into_iter()
        .map(|(unit, basis)| {
            let definition = p
                .money
                .get(basis)
                .map_err(|_| invalid("context.money", "missing money basis"))?;
            let scale =
                p.fa.scale(&unit)
                    .map_err(|_| invalid("context.money", "missing accounting unit scale"))?;
            Ok(obj([
                ("unit", unit.to_value()),
                ("scale", scale.to_value()),
                ("basis", basis.to_value()),
                ("definition", definition.to_value()),
            ]))
        })
        .collect();
    let quantities: Result<Vec<_>, PolicyError> = p
        .quantities
        .values()
        .map(|q| {
            let row = p
                .units
                .row(q.unit)
                .ok_or_else(|| invalid("context.quantity", "missing unit definition"))?;
            Ok(obj([
                ("unit", q.unit.to_value()),
                ("measurand", q.measurand.to_value()),
                (
                    "definition",
                    obj([
                        ("id", row.id.to_value()),
                        ("dimension", row.dimension.to_value()),
                        ("si", row.si.to_value()),
                        ("bases", row.bases.to_value()),
                    ]),
                ),
            ]))
        })
        .collect();
    let c = &p.program;
    let value = obj([
        ("kernel", Value::str("supplied-policy-v1")),
        ("interpreter", interpreter_digest().to_value()),
        (
            "wide_work_limit",
            super::arithmetic::WIDE_WORK_LIMIT.to_value(),
        ),
        ("author", c.author.to_value()),
        ("rung_min", Value::str(rung(c.rung_min))),
        (
            "tiers",
            Value::Array(
                c.tiers
                    .iter()
                    .map(|t| {
                        obj([
                            ("tier", Value::str(tier(t.tier))),
                            ("entry", t.entry.to_value()),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "hooks",
            Value::Array(
                c.hooks
                    .iter()
                    .map(|h| {
                        obj([
                            ("trigger", h.trigger.to_value()),
                            ("entry", h.entry.to_value()),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "domain",
            Value::Array(c.domain.boxes.iter().map(Canonical::to_value).collect()),
        ),
        ("state", state_body(&c.state, &c.state.slots)),
        (
            "limits",
            obj([
                ("dag_nodes", c.limits.dag_nodes.to_value()),
                ("depth", c.limits.depth.to_value()),
                ("steps_per_epoch", c.limits.steps_per_epoch.to_value()),
                ("state_bytes", c.limits.state_bytes.to_value()),
            ]),
        ),
        ("dag", Value::Array(c.dag.iter().map(node).collect())),
        (
            "channels",
            Value::Array(
                p.channels
                    .values()
                    .map(|c| {
                        if c.access == AccessClass::Actor {
                            obj([
                                ("id", Value::str(&c.id.0)),
                                ("access", Value::str(access(c.access))),
                                ("kind", kind(&c.kind)),
                                ("axis", c.axis.to_value()),
                            ])
                        } else {
                            // Hidden channel values and metadata are outside the actor
                            // projection. Only the forbidden name/class are frozen.
                            obj([
                                ("id", Value::str(&c.id.0)),
                                ("access", Value::str(access(c.access))),
                            ])
                        }
                    })
                    .collect(),
            ),
        ),
        ("quantity_context", Value::Array(quantities?)),
        ("money_context", Value::Array(money?)),
    ]);
    canonical::encode(&value).map_err(|_| invalid("program", "cannot encode supplied policy"))
}
pub(super) fn decision(batch: &DecisionBatch, frame: &ActorFrame) -> Result<Vec<u8>, PolicyError> {
    let observations: BTreeMap<_, _> = frame.observations.iter().map(|o| (&o.channel, o)).collect();
    canonical::encode(&obj([
        ("policy", batch.policy.to_value()),
        ("at", batch.at.to_value()),
        ("rung", Value::str(rung(frame.rung))),
        ("state_before", batch.before.to_value()),
        ("state_after", batch.after.to_value()),
        (
            "observations",
            Value::Array(
                observations
                    .values()
                    .map(|o| {
                        obj([
                            ("channel", Value::str(&o.channel.0)),
                            ("claim", o.claim.to_value()),
                            ("available_at", o.available_at.to_value()),
                            ("value", o.value.as_ref().map(scalar).unwrap_or(Value::Null)),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "steps",
            Value::Array(
                batch
                    .steps
                    .iter()
                    .map(|(t, n)| obj([("tier", Value::str(tier(*t))), ("count", n.to_value())]))
                    .collect(),
            ),
        ),
        (
            "handled_refusals",
            Value::Array(
                batch
                    .handled
                    .iter()
                    .map(|(t, c)| obj([("tier", Value::str(tier(*t))), ("code", c.to_value())]))
                    .collect(),
            ),
        ),
        (
            "actions",
            Value::Array(
                batch
                    .actions
                    .iter()
                    .map(|a| {
                        obj([
                            ("tier", Value::str(tier(a.tier))),
                            ("node", a.node.to_value()),
                            ("kind", Value::str(action(a.kind))),
                            ("args", Value::Array(a.args.iter().map(scalar).collect())),
                        ])
                    })
                    .collect(),
            ),
        ),
    ]))
    .map_err(|_| invalid("decision", "cannot encode supplied decision"))
}
