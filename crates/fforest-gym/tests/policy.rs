use fforest_core::{
    ids::{
        BaselineId, ClaimId, ClaimRef, CodeClassId, CodeId, Digest32, MethodEditionId, Principal,
    },
    money::{
        FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis, MoneyBasisBook, PriceLevel, TaxBasis,
    },
    refusal,
    time::ForestTime,
    units::{
        AxisBound, AxisKey, ExactQty, MeasUnit, MeasurandId, QuantityKind, Ratio, UnitRegistry,
        ValidityBox,
    },
};
use fforest_gym::{
    policy::{self, CheckContext, CheckedPolicy, FailureKind, PolicyError},
    wire::*,
};
use std::collections::BTreeSet;

struct Context {
    units: UnitRegistry,
    money: MoneyBasisBook,
    fa: FaUnitScales,
    channels: Vec<ChannelSpec>,
    quantities: Vec<QuantityBinding>,
}
impl Context {
    fn new() -> Self {
        Self {
            units: UnitRegistry::embedded().unwrap(),
            money: MoneyBasisBook::default(),
            fa: FaUnitScales::from_rows(vec![]).unwrap(),
            channels: vec![],
            quantities: vec![],
        }
    }
    fn check(&self, p: PolicyProgram) -> Result<CheckedPolicy, PolicyError> {
        policy::check(
            p,
            CheckContext {
                channels: &self.channels,
                quantities: &self.quantities,
                units: &self.units,
                money: &self.money,
                fa: &self.fa,
            },
        )
    }
    fn length(&mut self) -> (MeasUnit, MeasurandId) {
        let row = self
            .units
            .units()
            .find(|r| r.dimension == QuantityKind::Length && r.bases.is_empty())
            .expect("embedded exact length unit");
        let unit = row.id;
        let measurand = MeasurandId::new(
            QuantityKind::Length,
            MethodEditionId::new("supplied-length-v1").unwrap(),
            row.bases.clone(),
        )
        .unwrap();
        self.quantities.push(QuantityBinding {
            unit,
            measurand: measurand.clone(),
        });
        (unit, measurand)
    }
    fn money(&mut self, amount: i128) -> Money {
        let basis = self
            .money
            .intern(MoneyBasis {
                level: PriceLevel::Nominal,
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            })
            .unwrap();
        let unit = FaUnitRef {
            code: "USD".into(),
            version: 1,
        };
        self.fa = FaUnitScales::from_rows(vec![(unit.clone(), 2)]).unwrap();
        Money::from_minor_units(amount, unit, basis, &self.money, &self.fa).unwrap()
    }
    fn channel(&mut self, name: &str, kind: ScalarType) {
        self.channels.push(ChannelSpec {
            id: ChannelId(name.into()),
            access: AccessClass::Actor,
            kind,
            axis: None,
        });
    }
}
fn rat(n: i64, d: i64) -> Scalar {
    Scalar::Ratio(Ratio::new(n, d).unwrap())
}
fn id(s: &str) -> Scalar {
    Scalar::Id(s.into())
}
fn con(value: Scalar) -> Node {
    Node::Const(value)
}
fn program(dag: Vec<Node>, entry: u32, slots: Vec<Scalar>) -> PolicyProgram {
    PolicyProgram {
        author: Principal::Baseline {
            id: BaselineId::new("supplied-policy-test").unwrap(),
        },
        tiers: vec![TierPolicy {
            tier: DecisionTier::Stand,
            entry,
        }],
        domain: DeclaredDomain {
            boxes: vec![ValidityBox::new(vec![]).unwrap()],
        },
        state: BoundedState::new(65536, slots).unwrap(),
        hooks: vec![],
        limits: InterpreterLimits::default(),
        rung_min: Rung::StandTable,
        dag,
    }
}
fn frame(t: i64) -> ActorFrame {
    ActorFrame {
        at: ForestTime::from_micros(t),
        rung: Rung::StandTable,
        observations: vec![],
    }
}
fn obs(name: &str, value: Option<Scalar>, at: i64) -> ActorObservation {
    ActorObservation {
        channel: ChannelId(name.into()),
        claim: ClaimRef {
            id: ClaimId(Digest32([7; 32])),
            assessment: None,
        },
        available_at: ForestTime::from_micros(at),
        value,
    }
}
fn abstain_nodes() -> Vec<Node> {
    vec![
        con(id("FFOREST-REF-605")),
        con(Scalar::Bool(false)),
        Node::Emit {
            action: TierActionKind::Abstain,
            args: vec![0, 1],
        },
    ]
}
fn run_scalar(
    c: &Context,
    a: Scalar,
    b: Scalar,
    op: Node,
    initial: Scalar,
) -> Result<Scalar, PolicyError> {
    let p = c.check(program(
        vec![con(a), con(b), op, Node::SetState(0, 2)],
        3,
        vec![initial],
    ))?;
    let mut state = p.bind();
    p.decide(&mut state, &frame(1), &[DecisionTier::Stand])?;
    Ok(state.slots()[0].clone())
}

#[test]
fn lazy_select_does_not_execute_arithmetic_or_effects_in_untaken_branch() {
    let c = Context::new();
    let dag = vec![
        con(Scalar::Bool(true)),
        con(rat(1, 1)),
        con(rat(0, 1)),
        Node::Div(1, 2),
        Node::SetState(0, 1),
        Node::SetState(0, 3),
        Node::Select(0, 4, 5),
    ];
    let p = c.check(program(dag.clone(), 6, vec![rat(0, 1)])).unwrap();
    let mut state = p.bind();
    let result = p
        .decide(&mut state, &frame(1), &[DecisionTier::Stand])
        .unwrap();
    assert_eq!(state.slots(), &[rat(1, 1)]);
    assert_eq!(result.steps(), &[(DecisionTier::Stand, 4)]);
    assert!(result.actions().is_empty());
    let mut false_dag = dag;
    false_dag[0] = con(Scalar::Bool(false));
    let p = c.check(program(false_dag, 6, vec![rat(0, 1)])).unwrap();
    let mut state = p.bind();
    let before = state.clone();
    assert_eq!(
        p.decide(&mut state, &frame(1), &[DecisionTier::Stand])
            .unwrap_err()
            .code()
            .0,
        612
    );
    assert_eq!(state, before);
}

#[test]
fn shared_dag_is_charged_as_a_tree_without_recomputing_effects() {
    let c = Context::new();
    let mut dag = abstain_nodes();
    dag.push(Node::Seq(vec![2, 2]));
    let mut input = program(dag, 3, vec![]);
    input.limits.steps_per_epoch = 7;
    let p = c.check(input.clone()).unwrap();
    assert_eq!(p.entry_bound(DecisionTier::Stand), Some((7, 3)));
    let mut state = p.bind();
    let batch = p
        .decide(&mut state, &frame(1), &[DecisionTier::Stand])
        .unwrap();
    assert_eq!(batch.actions().len(), 1);
    assert_eq!(batch.steps(), &[(DecisionTier::Stand, 7)]);
    input.limits.steps_per_epoch = 6;
    let p = c.check(input).unwrap();
    let mut state = p.bind();
    let before = state.clone();
    let error = p
        .decide(&mut state, &frame(1), &[DecisionTier::Stand])
        .unwrap_err();
    assert_eq!(error.code().0, 624);
    assert_eq!(error.kind(), FailureKind::Ineligible);
    assert_eq!(state, before);
}

#[test]
fn tree_expansion_and_depth_are_checked_independently_of_stored_nodes() {
    let c = Context::new();
    let mut p = program(
        vec![
            con(rat(1, 1)),
            Node::Add(0, 0),
            Node::Add(1, 1),
            Node::SetState(0, 2),
        ],
        3,
        vec![rat(0, 1)],
    );
    p.limits.dag_nodes = 7;
    assert_eq!(c.check(p.clone()).unwrap_err().code().0, 624);
    p.limits.dag_nodes = 8;
    p.limits.depth = 3;
    assert_eq!(c.check(p.clone()).unwrap_err().code().0, 624);
    p.limits.depth = 4;
    let checked = c.check(p).unwrap();
    assert_eq!(checked.entry_bound(DecisionTier::Stand), Some((8, 4)));
    let mut state = checked.bind();
    let result = checked
        .decide(&mut state, &frame(1), &[DecisionTier::Stand])
        .unwrap();
    assert_eq!(state.slots(), &[rat(4, 1)]);
    assert_eq!(result.steps(), &[(DecisionTier::Stand, 8)]);
}

#[test]
fn same_date_retry_and_backwards_epoch_never_repeat_paid_intent() {
    let c = Context::new();
    let p = c.check(program(abstain_nodes(), 2, vec![])).unwrap();
    let mut state = p.bind();
    assert_eq!(
        p.decide(&mut state, &frame(10), &[DecisionTier::Stand])
            .unwrap()
            .actions()
            .len(),
        1
    );
    let after = state.clone();
    for t in [10, 9] {
        assert_eq!(
            p.decide(&mut state, &frame(t), &[DecisionTier::Stand])
                .unwrap_err()
                .code()
                .0,
            612
        );
        assert_eq!(state, after);
    }
}

#[test]
fn one_shot_policy_state_suppresses_later_action() {
    let c = Context::new();
    let mut dag = abstain_nodes(); // 2 is the one paid/physical intent stand-in.
    dag.extend([
        Node::State(0),
        con(Scalar::Bool(true)),
        Node::SetState(0, 4),
        Node::Seq(vec![2, 5]),
        Node::Seq(vec![]),
        Node::Select(3, 7, 6),
    ]);
    let p = c.check(program(dag, 8, vec![Scalar::Bool(false)])).unwrap();
    let mut state = p.bind();
    assert_eq!(
        p.decide(&mut state, &frame(1), &[DecisionTier::Stand])
            .unwrap()
            .actions()
            .len(),
        1
    );
    assert_eq!(state.slots(), &[Scalar::Bool(true)]);
    assert!(
        p.decide(&mut state, &frame(2), &[DecisionTier::Stand])
            .unwrap()
            .actions()
            .is_empty()
    );
}

#[test]
fn state_is_opaque_and_bound_to_checked_content() {
    let c = Context::new();
    let mut input = program(abstain_nodes(), 2, vec![]);
    let a = c.check(input.clone()).unwrap();
    input.limits.steps_per_epoch -= 1;
    let b = c.check(input).unwrap();
    assert_ne!(a.digest(), b.digest());
    let mut state = a.bind();
    let before = state.clone();
    assert_eq!(
        b.decide(&mut state, &frame(1), &[DecisionTier::Stand])
            .unwrap_err()
            .code()
            .0,
        612
    );
    assert_eq!(state, before);
    assert!(b.state_digest(&state).is_err());
}

#[test]
fn simultaneous_writes_use_node_order_and_read_pre_entry_state() {
    let c = Context::new();
    let input = program(
        vec![
            con(rat(1, 1)),
            con(rat(2, 1)),
            Node::SetState(0, 0),
            Node::SetState(0, 1),
            Node::State(0),
            Node::SetState(1, 4),
            Node::Seq(vec![3, 2, 5]),
        ],
        6,
        vec![rat(9, 1), rat(0, 1)],
    );
    let p = c.check(input).unwrap();
    let mut state = p.bind();
    p.decide(&mut state, &frame(1), &[DecisionTier::Stand])
        .unwrap();
    assert_eq!(state.slots(), &[rat(2, 1), rat(9, 1)]);
}

#[test]
fn a_late_tier_failure_rolls_back_earlier_successful_tiers() {
    let c = Context::new();
    let mut input = program(
        vec![
            con(rat(2, 1)),
            Node::SetState(0, 0),
            Node::Refuse(refusal::RefusalCode(605)),
        ],
        2,
        vec![rat(0, 1)],
    );
    input.tiers.push(TierPolicy {
        tier: DecisionTier::Company,
        entry: 1,
    });
    let p = c.check(input).unwrap();
    let mut state = p.bind();
    let before = state.clone();
    let error = p
        .decide(
            &mut state,
            &frame(1),
            &[DecisionTier::Stand, DecisionTier::Company],
        )
        .unwrap_err();
    assert_eq!(error.code().0, 605);
    assert_eq!(error.kind(), FailureKind::UnsupportedAction);
    assert_eq!(state, before);
}

#[test]
fn tier_order_is_canonical_and_each_shared_effect_commits_once_per_epoch() {
    let c = Context::new();
    let mut input = program(abstain_nodes(), 2, vec![]);
    input.tiers.extend([
        TierPolicy {
            tier: DecisionTier::Ownership,
            entry: 2,
        },
        TierPolicy {
            tier: DecisionTier::Company,
            entry: 2,
        },
    ]);
    let p = c.check(input).unwrap();
    let mut state = p.bind();
    let batch = p
        .decide(
            &mut state,
            &frame(1),
            &[
                DecisionTier::Stand,
                DecisionTier::Company,
                DecisionTier::Ownership,
            ],
        )
        .unwrap();
    assert_eq!(batch.actions().len(), 1);
    assert_eq!(batch.actions()[0].tier(), DecisionTier::Company);
    assert_eq!(
        batch.steps(),
        &[
            (DecisionTier::Company, 3),
            (DecisionTier::Ownership, 3),
            (DecisionTier::Stand, 3)
        ]
    );
}

#[test]
fn refusal_discards_partial_entry_effects_before_running_hook() {
    let c = Context::new();
    let mut dag = abstain_nodes();
    dag.extend([
        con(rat(9, 1)),
        Node::SetState(0, 3),
        Node::Refuse(refusal::RefusalCode(605)),
        Node::Seq(vec![2, 4, 5]),
        con(rat(4, 1)),
        Node::SetState(0, 7),
    ]);
    let mut input = program(dag, 6, vec![rat(0, 1)]);
    input.hooks.push(ExceptionHook {
        trigger: refusal::RefusalCode(605),
        entry: 8,
    });
    let p = c.check(input).unwrap();
    let mut state = p.bind();
    let batch = p
        .decide(&mut state, &frame(1), &[DecisionTier::Stand])
        .unwrap();
    assert!(batch.actions().is_empty());
    assert_eq!(state.slots(), &[rat(4, 1)]);
    assert_eq!(
        batch.handled_refusals(),
        &[(DecisionTier::Stand, refusal::RefusalCode(605))]
    );
    assert_eq!(batch.steps(), &[(DecisionTier::Stand, 9)]); // 7 entry visits + 2 hook visits.
}

#[test]
fn hook_may_reuse_rolled_back_memoized_intent_and_pays_all_visits() {
    let c = Context::new();
    let mut dag = abstain_nodes();
    dag.extend([
        Node::Refuse(refusal::RefusalCode(605)),
        Node::Seq(vec![2, 3]),
        Node::Seq(vec![2, 2]),
    ]);
    let mut input = program(dag, 4, vec![]);
    input.hooks.push(ExceptionHook {
        trigger: refusal::RefusalCode(605),
        entry: 5,
    });
    let p = c.check(input.clone()).unwrap();
    let mut state = p.bind();
    let batch = p
        .decide(&mut state, &frame(1), &[DecisionTier::Stand])
        .unwrap();
    assert_eq!(batch.actions().len(), 1);
    assert_eq!(batch.steps(), &[(DecisionTier::Stand, 12)]); // failed entry5 + hook7
    input.limits.steps_per_epoch = 11;
    let p = c.check(input).unwrap();
    let mut state = p.bind();
    let before = state.clone();
    assert_eq!(
        p.decide(&mut state, &frame(1), &[DecisionTier::Stand])
            .unwrap_err()
            .code()
            .0,
        624
    );
    assert_eq!(state, before);
}

#[test]
fn hook_cycles_refuse_with_unchanged_state() {
    let c = Context::new();
    let mut input = program(
        vec![
            Node::Refuse(refusal::RefusalCode(605)),
            Node::Refuse(refusal::RefusalCode(612)),
        ],
        0,
        vec![],
    );
    input.hooks = vec![
        ExceptionHook {
            trigger: refusal::RefusalCode(605),
            entry: 1,
        },
        ExceptionHook {
            trigger: refusal::RefusalCode(612),
            entry: 0,
        },
    ];
    let p = c.check(input).unwrap();
    let mut state = p.bind();
    let before = state.clone();
    assert_eq!(
        p.decide(&mut state, &frame(1), &[DecisionTier::Stand])
            .unwrap_err()
            .code()
            .0,
        624
    );
    assert_eq!(state, before);
}

#[test]
fn unknown_hidden_duplicate_future_and_wrong_kind_observations_are_rejected() {
    let mut c = Context::new();
    c.channel("actor", ScalarType::Ratio);
    c.channels.push(ChannelSpec {
        id: ChannelId("critic".into()),
        access: AccessClass::CriticOnly,
        kind: ScalarType::Ratio,
        axis: None,
    });
    let p = c.check(program(abstain_nodes(), 2, vec![])).unwrap();
    for (observations, code) in [
        (vec![obs("unknown", Some(rat(1, 1)), 0)], 612),
        (vec![obs("critic", Some(rat(1, 1)), 0)], 601),
        (
            vec![
                obs("actor", Some(rat(1, 1)), 0),
                obs("actor", Some(rat(1, 1)), 0),
            ],
            612,
        ),
        (vec![obs("actor", Some(rat(1, 1)), 2)], 108),
        (vec![obs("actor", Some(Scalar::Bool(true)), 0)], 612),
    ] {
        let mut f = frame(1);
        f.observations = observations;
        let mut state = p.bind();
        let before = state.clone();
        assert_eq!(
            p.decide(&mut state, &f, &[DecisionTier::Stand])
                .unwrap_err()
                .code()
                .0,
            code
        );
        assert_eq!(state, before);
    }
}

#[test]
fn static_actor_only_reads_and_hidden_metadata_noninterference() {
    let mut c = Context::new();
    c.channels.push(ChannelSpec {
        id: ChannelId("critic".into()),
        access: AccessClass::CriticOnly,
        kind: ScalarType::Ratio,
        axis: None,
    });
    assert_eq!(
        c.check(program(
            vec![Node::Obs(ChannelId("critic".into())), Node::SetState(0, 0)],
            1,
            vec![rat(0, 1)]
        ))
        .unwrap_err()
        .code()
        .0,
        601
    );
    let a = c.check(program(abstain_nodes(), 2, vec![])).unwrap();
    c.channels[0].kind = ScalarType::Qty {
        unit: MeasUnit(u32::MAX),
    };
    c.channels[0].axis = Some(AxisKey::Code(CodeClassId::new("hidden-class").unwrap()));
    let b = c.check(program(abstain_nodes(), 2, vec![])).unwrap();
    assert_eq!(a.digest(), b.digest());
    let aa = a
        .decide(&mut a.bind(), &frame(1), &[DecisionTier::Stand])
        .unwrap();
    let bb = b
        .decide(&mut b.bind(), &frame(1), &[DecisionTier::Stand])
        .unwrap();
    assert_eq!(aa, bb);
}

#[test]
fn missing_actor_value_invokes_hook_without_substituting_zero() {
    let mut c = Context::new();
    c.channel("actor", ScalarType::Ratio);
    let mut dag = abstain_nodes();
    dag.extend([Node::Obs(ChannelId("actor".into())), Node::SetState(0, 3)]);
    let mut input = program(dag, 4, vec![rat(7, 1)]);
    input.hooks.push(ExceptionHook {
        trigger: refusal::RefusalCode(605),
        entry: 2,
    });
    let p = c.check(input).unwrap();
    for missing in [vec![], vec![obs("actor", None, 0)]] {
        let mut f = frame(1);
        f.observations = missing;
        let mut state = p.bind();
        let batch = p.decide(&mut state, &f, &[DecisionTier::Stand]).unwrap();
        assert_eq!(state.slots(), &[rat(7, 1)]);
        assert_eq!(batch.actions().len(), 1);
        assert_eq!(
            batch.handled_refusals(),
            &[(DecisionTier::Stand, refusal::RefusalCode(605))]
        );
    }
}

#[test]
fn unused_missing_observation_in_lazy_branch_does_not_refuse() {
    let mut c = Context::new();
    c.channel("missing", ScalarType::Ratio);
    let input = program(
        vec![
            con(Scalar::Bool(true)),
            con(rat(4, 1)),
            Node::Obs(ChannelId("missing".into())),
            Node::Select(0, 1, 2),
            Node::SetState(0, 3),
        ],
        4,
        vec![rat(0, 1)],
    );
    let p = c.check(input).unwrap();
    let mut state = p.bind();
    p.decide(&mut state, &frame(1), &[DecisionTier::Stand])
        .unwrap();
    assert_eq!(state.slots(), &[rat(4, 1)]);
}

#[test]
fn scalar_types_topology_slot_schema_and_entry_types_fail_at_check() {
    let c = Context::new();
    for p in [
        program(vec![Node::Not(0)], 0, vec![]),
        program(
            vec![con(rat(1, 1)), Node::Add(0, 2), Node::Seq(vec![])],
            2,
            vec![],
        ),
        program(
            vec![Node::State(1), Node::SetState(0, 0)],
            1,
            vec![rat(0, 1)],
        ),
        program(
            vec![con(Scalar::Bool(true)), Node::Add(0, 0), Node::Seq(vec![])],
            2,
            vec![],
        ),
        program(
            vec![con(Scalar::Bool(true)), Node::SetState(0, 0)],
            1,
            vec![rat(0, 1)],
        ),
        program(vec![con(rat(1, 1))], 0, vec![]),
        program(
            vec![
                Node::Obs(ChannelId("unregistered".into())),
                Node::Seq(vec![]),
            ],
            1,
            vec![],
        ),
    ] {
        assert_eq!(c.check(p).unwrap_err().code().0, 612);
    }
    let mut p = program(vec![Node::Seq(vec![])], 0, vec![]);
    p.state.schema = fforest_core::ids::SchemaId::new("wrong").unwrap();
    assert_eq!(c.check(p).unwrap_err().code().0, 612);
}

#[test]
fn higher_limits_and_oversized_unreachable_nodes_are_rejected() {
    let c = Context::new();
    for limits in [
        InterpreterLimits {
            dag_nodes: 4097,
            ..InterpreterLimits::default()
        },
        InterpreterLimits {
            depth: 65,
            ..InterpreterLimits::default()
        },
        InterpreterLimits {
            steps_per_epoch: 16385,
            ..InterpreterLimits::default()
        },
        InterpreterLimits {
            state_bytes: 65537,
            ..InterpreterLimits::default()
        },
    ] {
        let mut p = program(vec![Node::Seq(vec![])], 0, vec![]);
        p.limits = limits;
        assert_eq!(c.check(p).unwrap_err().code().0, 624);
    }
    let huge = program(vec![Node::Seq(vec![]), Node::Seq(vec![0; 4097])], 0, vec![]);
    assert_eq!(c.check(huge).unwrap_err().code().0, 624);
    let huge_id = program(
        vec![Node::Seq(vec![]), con(Scalar::Id("x".repeat(1025)))],
        0,
        vec![],
    );
    assert_eq!(c.check(huge_id).unwrap_err().code().0, 612);
}

#[test]
fn bounded_state_is_rechecked_after_execution_before_any_mutation() {
    let c = Context::new();
    let mut input = program(
        vec![con(Scalar::Id("x".repeat(1024))), Node::SetState(0, 0)],
        1,
        vec![id("small")],
    );
    input.state.max_bytes = 256;
    let p = c.check(input).unwrap();
    let mut state = p.bind();
    let before = state.clone();
    assert_eq!(
        p.decide(&mut state, &frame(1), &[DecisionTier::Stand])
            .unwrap_err()
            .code()
            .0,
        624
    );
    assert_eq!(state, before);
}

#[test]
fn a_failure_after_a_staged_intent_or_write_returns_no_partial_batch() {
    let c = Context::new();
    let mut dag = abstain_nodes();
    dag.extend([
        con(rat(1, 1)),
        con(rat(0, 1)),
        Node::SetState(0, 3),
        Node::Div(3, 4),
        Node::SetState(0, 6),
        Node::Seq(vec![2, 5, 7]),
    ]);
    let p = c.check(program(dag, 8, vec![rat(0, 1)])).unwrap();
    let mut state = p.bind();
    let before = state.clone();
    assert_eq!(
        p.decide(&mut state, &frame(1), &[DecisionTier::Stand])
            .unwrap_err()
            .code()
            .0,
        612
    );
    assert_eq!(state, before);
    assert_eq!(state.last_epoch(), None);
}

#[test]
fn numeric_domain_requires_actor_binding_and_routes_outside_or_missing_to_hook() {
    let mut c = Context::new();
    let (unit, measurand) = c.length();
    let axis = AxisKey::Measurand(measurand.clone());
    c.channels.push(ChannelSpec {
        id: ChannelId("height".into()),
        access: AccessClass::Actor,
        kind: ScalarType::Qty { unit },
        axis: Some(axis.clone()),
    });
    let mut dag = abstain_nodes();
    dag.push(Node::Seq(vec![]));
    let mut input = program(dag, 3, vec![]);
    input.domain.boxes = vec![
        ValidityBox::new(vec![(
            axis.clone(),
            AxisBound::Range {
                lo: ExactQty::new(10, 0, unit),
                hi: ExactQty::new(20, 0, unit),
            },
        )])
        .unwrap(),
    ];
    input.hooks = vec![ExceptionHook {
        trigger: refusal::RefusalCode(605),
        entry: 2,
    }];
    let p = c.check(input.clone()).unwrap();
    for (value, abstains) in [
        (Some(15), false),
        (Some(9), true),
        (Some(21), true),
        (None, true),
    ] {
        let mut f = frame(1);
        f.observations = vec![obs(
            "height",
            value.map(|v| Scalar::Qty(ExactQty::new(v, 0, unit))),
            0,
        )];
        let batch = p.decide(&mut p.bind(), &f, &[DecisionTier::Stand]).unwrap();
        assert_eq!(!batch.actions().is_empty(), abstains);
    }
    c.channels[0].access = AccessClass::EvaluationOnly;
    assert_eq!(c.check(input).unwrap_err().code().0, 612);
}

#[test]
fn code_domains_are_explicit_and_empty_domain_list_is_not_unrestricted() {
    let mut c = Context::new();
    let class = CodeClassId::new("access-class").unwrap();
    c.channels.push(ChannelSpec {
        id: ChannelId("access".into()),
        access: AccessClass::Actor,
        kind: ScalarType::Id,
        axis: Some(AxisKey::Code(class.clone())),
    });
    let mut input = program(vec![Node::Seq(vec![])], 0, vec![]);
    input.domain.boxes = vec![
        ValidityBox::new(vec![(
            AxisKey::Code(class),
            AxisBound::Codes(BTreeSet::from([CodeId::new("Open").unwrap()])),
        )])
        .unwrap(),
    ];
    let p = c.check(input.clone()).unwrap();
    let mut f = frame(1);
    f.observations = vec![obs("access", Some(id("Open")), 0)];
    assert!(p.decide(&mut p.bind(), &f, &[DecisionTier::Stand]).is_ok());
    f.observations[0].value = Some(id("Closed"));
    assert_eq!(
        p.decide(&mut p.bind(), &f, &[DecisionTier::Stand])
            .unwrap_err()
            .code()
            .0,
        605
    );
    input.domain.boxes.clear();
    let p = c.check(input).unwrap();
    assert_eq!(
        p.decide(&mut p.bind(), &frame(1), &[DecisionTier::Stand])
            .unwrap_err()
            .code()
            .0,
        605
    );
}

#[test]
fn duplicate_domain_axes_and_unadmitted_quantity_coordinates_refuse() {
    let mut c = Context::new();
    let (unit, measurand) = c.length();
    let channel = ChannelSpec {
        id: ChannelId("a".into()),
        access: AccessClass::Actor,
        kind: ScalarType::Qty { unit },
        axis: Some(AxisKey::Measurand(measurand.clone())),
    };
    c.channels = vec![
        channel.clone(),
        ChannelSpec {
            id: ChannelId("b".into()),
            ..channel
        },
    ];
    assert_eq!(
        c.check(program(vec![Node::Seq(vec![])], 0, vec![]))
            .unwrap_err()
            .code()
            .0,
        612
    );
    c.channels.clear();
    c.quantities.push(QuantityBinding { unit, measurand });
    assert_eq!(
        c.check(program(vec![Node::Seq(vec![])], 0, vec![]))
            .unwrap_err()
            .code()
            .0,
        612
    );
    c.quantities.clear();
    assert_eq!(
        c.check(program(
            vec![
                con(Scalar::Qty(ExactQty::new(0, 0, unit))),
                Node::SetState(0, 0)
            ],
            1,
            vec![Scalar::Qty(ExactQty::new(0, 0, unit))]
        ))
        .unwrap_err()
        .code()
        .0,
        612
    );
}

#[test]
fn exact_quantity_scaling_supports_new_decimal_places_and_refuses_rounding() {
    let mut c = Context::new();
    let (unit, _) = c.length();
    let zero = Scalar::Qty(ExactQty::new(0, 0, unit));
    assert_eq!(
        run_scalar(
            &c,
            rat(1, 2),
            Scalar::Qty(ExactQty::new(1, 0, unit)),
            Node::Mul(0, 1),
            zero.clone()
        )
        .unwrap(),
        Scalar::Qty(ExactQty::new(5, 1, unit))
    );
    assert_eq!(
        run_scalar(
            &c,
            rat(-3, 2),
            Scalar::Qty(ExactQty::new(2, 0, unit)),
            Node::Mul(0, 1),
            zero.clone()
        )
        .unwrap(),
        Scalar::Qty(ExactQty::new(-3, 0, unit))
    );
    assert_eq!(
        run_scalar(
            &c,
            rat(1, 3),
            Scalar::Qty(ExactQty::new(1, 0, unit)),
            Node::Mul(0, 1),
            zero.clone()
        )
        .unwrap_err()
        .code()
        .0,
        612
    );
    assert_eq!(
        run_scalar(
            &c,
            Scalar::Qty(ExactQty::new(1, 0, unit)),
            rat(3, 1),
            Node::Div(0, 1),
            zero
        )
        .unwrap_err()
        .code()
        .0,
        612
    );
}

#[test]
fn decimal_scaling_matches_independent_thousandths_oracles() {
    let mut c = Context::new();
    let (unit, measurand) = c.length();
    for denominator in [1, 2, 4, 5, 8, 10, 20, 25, 40, 50, 100] {
        for numerator in [-3, -1, 0, 1, 3] {
            let result = run_scalar(
                &c,
                rat(numerator, denominator),
                Scalar::Qty(ExactQty::new(1, 0, unit)),
                Node::Mul(0, 1),
                Scalar::Qty(ExactQty::new(0, 0, unit)),
            )
            .unwrap();
            let Scalar::Qty(result) = result else {
                panic!("quantity expected")
            };
            let exact = ExactQty::new(i128::from(numerator * (1000 / denominator)), 3, unit);
            let left = c.units.bind_exact(result, measurand.bases.clone()).unwrap();
            let right = c.units.bind_exact(exact, measurand.bases.clone()).unwrap();
            assert_eq!(left.cmp_value(&right).unwrap(), std::cmp::Ordering::Equal);
        }
    }
}

#[test]
fn same_kind_division_returns_reduced_ratio_even_at_maximum_decimal_scale() {
    let mut c = Context::new();
    let (unit, _) = c.length();
    let a = Scalar::Qty(ExactQty::new(1, 255, unit));
    assert_eq!(
        run_scalar(&c, a.clone(), a, Node::Div(0, 1), rat(0, 1)).unwrap(),
        rat(1, 1)
    );
    assert_eq!(
        run_scalar(
            &c,
            Scalar::Qty(ExactQty::new(30, 1, unit)),
            Scalar::Qty(ExactQty::new(2, 0, unit)),
            Node::Div(0, 1),
            rat(0, 1)
        )
        .unwrap(),
        rat(3, 2)
    );
}

#[test]
fn money_arithmetic_keeps_unit_basis_and_never_rounds_minor_units() {
    let mut c = Context::new();
    let two = c.money(2);
    let zero = Money {
        mantissa: 0,
        ..two.clone()
    };
    assert_eq!(
        run_scalar(
            &c,
            Scalar::Money(two.clone()),
            rat(2, 1),
            Node::Div(0, 1),
            Scalar::Money(zero.clone())
        )
        .unwrap(),
        Scalar::Money(Money {
            mantissa: 1,
            ..two.clone()
        })
    );
    let odd = Money {
        mantissa: 101,
        ..two.clone()
    };
    assert_eq!(
        run_scalar(
            &c,
            rat(1, 2),
            Scalar::Money(odd),
            Node::Mul(0, 1),
            Scalar::Money(zero.clone())
        )
        .unwrap_err()
        .code()
        .0,
        612
    );
    assert_eq!(
        run_scalar(
            &c,
            Scalar::Money(Money {
                mantissa: 3,
                ..two.clone()
            }),
            Scalar::Money(two.clone()),
            Node::Div(0, 1),
            rat(0, 1)
        )
        .unwrap(),
        rat(3, 2)
    );
    assert_eq!(
        run_scalar(
            &c,
            Scalar::Money(Money {
                mantissa: i128::MAX,
                ..two.clone()
            }),
            Scalar::Money(Money { mantissa: 1, ..two }),
            Node::Add(0, 1),
            Scalar::Money(zero)
        )
        .unwrap_err()
        .code()
        .0,
        612
    );
}

#[test]
fn money_basis_and_registry_scale_are_part_of_checked_identity() {
    let mut c = Context::new();
    let cash = c.money(4);
    let input = program(
        vec![con(Scalar::Money(cash.clone())), Node::SetState(0, 0)],
        1,
        vec![Scalar::Money(cash.clone())],
    );
    let a = c.check(input.clone()).unwrap();
    c.fa = FaUnitScales::from_rows(vec![(cash.unit.clone(), 3)]).unwrap();
    let b = c.check(input).unwrap();
    assert_ne!(a.digest(), b.digest());
    let other = c
        .money
        .intern(MoneyBasis {
            level: PriceLevel::Nominal,
            tax: TaxBasis::PreTax,
            financing: Financing::Levered,
        })
        .unwrap();
    let different = Money {
        basis: other,
        ..cash.clone()
    };
    assert_eq!(
        run_scalar(
            &c,
            Scalar::Money(cash.clone()),
            Scalar::Money(different),
            Node::Add(0, 1),
            Scalar::Money(cash)
        )
        .unwrap_err()
        .code()
        .0,
        612
    );
}

#[test]
fn ratio_overflow_zero_division_and_reversed_multiplication_are_checked() {
    let mut c = Context::new();
    let cash = c.money(1);
    assert_eq!(
        run_scalar(&c, rat(i64::MAX, 1), rat(1, 1), Node::Add(0, 1), rat(0, 1))
            .unwrap_err()
            .code()
            .0,
        612
    );
    assert_eq!(
        run_scalar(&c, rat(1, 1), rat(0, 1), Node::Div(0, 1), rat(0, 1))
            .unwrap_err()
            .code()
            .0,
        612
    );
    assert_eq!(
        run_scalar(
            &c,
            Scalar::Money(cash.clone()),
            rat(2, 1),
            Node::Mul(0, 1),
            Scalar::Money(cash)
        )
        .unwrap_err()
        .code()
        .0,
        612
    );
}

#[test]
fn deterministic_digest_binds_actor_claims_times_and_state_but_not_input_order() {
    let mut c = Context::new();
    c.channel("a", ScalarType::Ratio);
    c.channel("b", ScalarType::Ratio);
    let input = program(abstain_nodes(), 2, vec![]);
    let p = c.check(input.clone()).unwrap();
    c.channels.reverse();
    let q = c.check(input).unwrap();
    assert_eq!(p.digest(), q.digest());
    let mut f = frame(10);
    f.observations = vec![obs("a", Some(rat(1, 1)), 3), obs("b", Some(rat(2, 1)), 4)];
    let a = p.decide(&mut p.bind(), &f, &[DecisionTier::Stand]).unwrap();
    f.observations.reverse();
    let b = q.decide(&mut q.bind(), &f, &[DecisionTier::Stand]).unwrap();
    assert_eq!(a, b);
    f.observations[0].claim.id = ClaimId(Digest32([8; 32]));
    let changed = p.decide(&mut p.bind(), &f, &[DecisionTier::Stand]).unwrap();
    assert_eq!(a.actions(), changed.actions());
    assert_eq!(a.state_after(), changed.state_after());
    assert_ne!(a.digest(), changed.digest());
    let different_time = p
        .decide(&mut p.bind(), &frame(11), &[DecisionTier::Stand])
        .unwrap();
    assert_ne!(a.state_after(), different_time.state_after());
    assert_ne!(a.digest(), different_time.digest());
    assert!(!a.supplied_bytes().is_empty());
}

#[test]
fn duplicate_unknown_or_empty_due_tiers_and_insufficient_rung_leave_state_unchanged() {
    let c = Context::new();
    let p = c.check(program(abstain_nodes(), 2, vec![])).unwrap();
    for due in [
        vec![],
        vec![DecisionTier::Stand, DecisionTier::Stand],
        vec![DecisionTier::Company],
    ] {
        let mut state = p.bind();
        let before = state.clone();
        assert_eq!(
            p.decide(&mut state, &frame(1), &due).unwrap_err().code().0,
            612
        );
        assert_eq!(state, before);
    }
    let mut input = program(abstain_nodes(), 2, vec![]);
    input.rung_min = Rung::TreeList;
    let p = c.check(input).unwrap();
    let mut state = p.bind();
    assert_eq!(
        p.decide(&mut state, &frame(1), &[DecisionTier::Stand])
            .unwrap_err()
            .code()
            .0,
        612
    );
    assert_eq!(state.last_epoch(), None);
}

#[test]
fn higher_tier_writes_bind_lower_tiers_but_shared_state_nodes_remain_memoized() {
    let c = Context::new();
    let mut input = program(
        vec![
            Node::State(0),
            con(rat(10, 1)),
            Node::SetState(0, 1),
            Node::Seq(vec![0, 2]),
            Node::State(0),
            Node::SetState(1, 4),
            Node::SetState(2, 0),
        ],
        6,
        vec![rat(0, 1), rat(0, 1), rat(99, 1)],
    );
    input.tiers.extend([
        TierPolicy {
            tier: DecisionTier::Ownership,
            entry: 5,
        },
        TierPolicy {
            tier: DecisionTier::Company,
            entry: 3,
        },
    ]);
    let p = c.check(input).unwrap();
    let mut state = p.bind();
    let batch = p
        .decide(
            &mut state,
            &frame(1),
            &[
                DecisionTier::Stand,
                DecisionTier::Ownership,
                DecisionTier::Company,
            ],
        )
        .unwrap();
    assert_eq!(state.slots(), &[rat(10, 1), rat(10, 1), rat(0, 1)]);
    assert_eq!(
        batch.steps(),
        &[
            (DecisionTier::Company, 4),
            (DecisionTier::Ownership, 2),
            (DecisionTier::Stand, 2)
        ]
    );
}

fn emit(c: &Context, action: TierActionKind, args: Vec<Scalar>) -> Result<TierAction, PolicyError> {
    let count = args.len();
    let mut dag: Vec<_> = args.into_iter().map(con).collect();
    dag.push(Node::Emit {
        action,
        args: (0..count as u32).collect(),
    });
    let p = c.check(program(dag, count as u32, vec![]))?;
    let batch = p.decide(&mut p.bind(), &frame(1), &[DecisionTier::Stand])?;
    Ok(batch.actions()[0].action().clone())
}

#[test]
fn all_supported_physical_action_fields_decode_in_declaration_order() {
    let c = Context::new();
    let stand = fforest_core::ids::StandId::new("A").unwrap();
    let at = ForestTime::from_micros(123);
    let cases = vec![
        (
            vec![id("A"), id("SitePrep"), id("MechanicalBed")],
            Action::SitePrep {
                kind: SitePrepKind::MechanicalBed,
            },
        ),
        (
            vec![
                id("A"),
                id("Plant"),
                id("131"),
                rat(435, 1),
                id("ContainerizedVarietal"),
            ],
            Action::Plant {
                species: SpeciesCode(131),
                tpa: 435,
                stock: StockClass::ContainerizedVarietal,
            },
        ),
        (
            vec![id("A"), id("Herbicide"), id("WoodyRelease")],
            Action::Herbicide {
                kind: HerbicideKind::WoodyRelease,
            },
        ),
        (
            vec![id("A"), id("Fertilize"), rat(100, 1), rat(20, 1)],
            Action::Fertilize {
                n_lb_ac: 100,
                p_lb_ac: 20,
            },
        ),
        (
            vec![
                id("A"),
                id("Thin"),
                id("FromBelow"),
                id("ResidualBaFt2Ac"),
                rat(80, 1),
                rat(20, 1),
                rat(30, 1),
            ],
            Action::Thin {
                kind: ThinKind::FromBelow,
                target: ThinTarget::ResidualBaFt2Ac(80),
                window: AgeWindow {
                    min_y: 20,
                    max_y: 30,
                },
            },
        ),
        (
            vec![id("A"), id("Prune"), rat(12, 1)],
            Action::Prune { lift_ft: 12 },
        ),
        (
            vec![id("A"), id("Defer"), id("Age"), rat(22, 1)],
            Action::Defer {
                until: Trigger::Age(22),
            },
        ),
        (
            vec![
                id("A"),
                id("Defer"),
                id("Date"),
                id(&at.to_canonical_micros()),
            ],
            Action::Defer {
                until: Trigger::Date(at),
            },
        ),
        (
            vec![
                id("A"),
                id("FinalHarvest"),
                rat(25, 1),
                rat(35, 1),
                id("BiomassChip"),
            ],
            Action::FinalHarvest {
                window: AgeWindow {
                    min_y: 25,
                    max_y: 35,
                },
                waste: WastePolicy::BiomassChip,
            },
        ),
        (
            vec![
                id("A"),
                id("Regenerate"),
                id("NaturalSeedTree"),
                rat(365, 1),
            ],
            Action::Regenerate {
                method: RegenMethod::NaturalSeedTree,
                within_d: 365,
            },
        ),
        (
            vec![id("A"), id("Retain"), rat(100, 1), id("RipSmzBuffer")],
            Action::Retain {
                share_permille: 100,
                kind: RetentionKind::RipSmzBuffer,
            },
        ),
    ];
    for (args, action) in cases {
        assert_eq!(
            emit(&c, TierActionKind::Stand, args).unwrap(),
            TierAction::Stand {
                stand: stand.clone(),
                action
            }
        );
    }
}

#[test]
fn sell_measure_reserve_and_abstain_decode_exact_nested_fields() {
    let mut c = Context::new();
    let cash = c.money(1000);
    let stands = vec![
        fforest_core::ids::StandId::new("A").unwrap(),
        fforest_core::ids::StandId::new("B").unwrap(),
    ];
    for (tag, contract) in [
        ("LumpSumStanding", ContractForm::LumpSumStanding),
        ("PayAsCut", ContractForm::PayAsCut),
        ("Delivered", ContractForm::Delivered),
        ("Negotiated", ContractForm::Negotiated),
    ] {
        assert_eq!(
            emit(
                &c,
                TierActionKind::Sell,
                vec![rat(2, 1), id("A"), id("B"), id(tag)]
            )
            .unwrap(),
            TierAction::Sell {
                stands: stands.clone(),
                contract
            }
        );
    }
    assert_eq!(
        emit(
            &c,
            TierActionKind::Sell,
            vec![
                rat(2, 1),
                id("A"),
                id("B"),
                id("Auction"),
                id("SealedBidFirstPrice")
            ]
        )
        .unwrap(),
        TierAction::Sell {
            stands: stands.clone(),
            contract: ContractForm::Auction(AuctionKind::SealedBidFirstPrice)
        }
    );
    let from = ForestTime::from_micros(2);
    let until = ForestTime::from_micros(4);
    assert_eq!(
        emit(
            &c,
            TierActionKind::Sell,
            vec![
                rat(2, 1),
                id("A"),
                id("B"),
                id("LongTermSupply"),
                id(&from.to_canonical_micros()),
                id(&until.to_canonical_micros())
            ]
        )
        .unwrap(),
        TierAction::Sell {
            stands: stands.clone(),
            contract: ContractForm::LongTermSupply {
                term: fforest_core::units::Interval::new(from, until).unwrap()
            }
        }
    );
    for present in [false, true] {
        let mut args = vec![
            rat(2, 1),
            id("A"),
            id("B"),
            id("CostPlusProposed"),
            rat(1, 10),
            Scalar::Bool(present),
        ];
        if present {
            args.push(Scalar::Money(cash.clone()));
        }
        assert_eq!(
            emit(&c, TierActionKind::Sell, args).unwrap(),
            TierAction::Sell {
                stands: stands.clone(),
                contract: ContractForm::CostPlusProposed {
                    fee_rate: Ratio::new(1, 10).unwrap(),
                    cost_cap: if present { Some(cash.clone()) } else { None }
                }
            }
        );
    }
    let measurement = fforest_core::ids::MeasurementId::new("cruise-v1").unwrap();
    assert_eq!(
        emit(
            &c,
            TierActionKind::Measure,
            vec![id("cruise-v1"), rat(2, 1), id("A"), id("B")]
        )
        .unwrap(),
        TierAction::Measure {
            measurement: measurement.clone(),
            stands
        }
    );
    assert_eq!(
        emit(
            &c,
            TierActionKind::Abstain,
            vec![id("FFOREST-REF-605"), Scalar::Bool(true), id("cruise-v1")]
        )
        .unwrap(),
        TierAction::Abstain {
            code: refusal::RefusalCode(605),
            separating: Some(measurement)
        }
    );
    let row = c
        .units
        .units()
        .find(|r| r.dimension == QuantityKind::Volume)
        .unwrap();
    let unit = row.id;
    let mut bases = row.bases.clone();
    bases.insert(fforest_core::units::BasisTag::Solid);
    let measurand = MeasurandId::new(
        QuantityKind::Volume,
        MethodEditionId::new("supplied-volume-v1").unwrap(),
        bases,
    )
    .unwrap();
    c.quantities.push(QuantityBinding { unit, measurand });
    let volume = ExactQty::new(125, 1, unit);
    assert_eq!(
        emit(
            &c,
            TierActionKind::Reserve,
            vec![id("mill-a"), id("Sawlog"), Scalar::Qty(volume)]
        )
        .unwrap(),
        TierAction::Reserve {
            node: fforest_core::ids::MarketNodeId::new("mill-a").unwrap(),
            product: fforest_core::units::ProductClass::Sawlog,
            volume
        }
    );
}

#[test]
fn action_shapes_reject_extra_missing_unsupported_or_wrong_kind_arguments() {
    let c = Context::new();
    for (action, args) in [
        (TierActionKind::Abstain, vec![id("FFOREST-REF-605")]),
        (
            TierActionKind::Abstain,
            vec![id("FFOREST-REF-605"), Scalar::Bool(false), id("extra")],
        ),
        (
            TierActionKind::Stand,
            vec![id("A"), id("Defer"), id("Observed")],
        ),
        (
            TierActionKind::Stand,
            vec![id("A"), id("Defer"), id("PriceBand")],
        ),
        (TierActionKind::Stand, vec![id("A"), id("UnknownAction")]),
        (TierActionKind::Stand, vec![id("A"), id("Prune"), id("12")]),
        (TierActionKind::Sell, vec![rat(0, 1), id("Delivered")]),
        (
            TierActionKind::Sell,
            vec![rat(1, 1), id("A"), id("UnknownContract")],
        ),
    ] {
        let count = args.len();
        let mut dag: Vec<_> = args.into_iter().map(con).collect();
        dag.push(Node::Emit {
            action,
            args: (0..count as u32).collect(),
        });
        assert_eq!(
            c.check(program(dag, count as u32, vec![]))
                .unwrap_err()
                .code()
                .0,
            612
        );
    }
}

#[test]
fn structural_tags_vector_lengths_and_option_flags_are_not_runtime_schemas() {
    let mut c = Context::new();
    c.channel("tag", ScalarType::Id);
    c.channel("flag", ScalarType::Bool);
    let p = program(
        vec![
            con(id("A")),
            Node::Obs(ChannelId("tag".into())),
            Node::Emit {
                action: TierActionKind::Stand,
                args: vec![0, 1],
            },
        ],
        2,
        vec![],
    );
    assert_eq!(c.check(p).unwrap_err().code().0, 612);
    let p = program(
        vec![
            con(rat(1, 1)),
            con(rat(1, 1)),
            Node::Add(0, 1),
            con(id("A")),
            con(id("B")),
            con(id("Delivered")),
            Node::Emit {
                action: TierActionKind::Sell,
                args: vec![2, 3, 4, 5],
            },
        ],
        6,
        vec![],
    );
    assert_eq!(c.check(p).unwrap_err().code().0, 612);
    let p = program(
        vec![
            con(id("FFOREST-REF-605")),
            Node::Obs(ChannelId("flag".into())),
            Node::Emit {
                action: TierActionKind::Abstain,
                args: vec![0, 1],
            },
        ],
        2,
        vec![],
    );
    assert_eq!(c.check(p).unwrap_err().code().0, 612);
}

#[test]
fn action_numeric_bounds_duplicate_stands_and_invalid_refusal_values_fail_transactionally() {
    let c = Context::new();
    for (action, args) in [
        (
            TierActionKind::Stand,
            vec![id("A"), id("Prune"), rat(256, 1)],
        ),
        (TierActionKind::Stand, vec![id("A"), id("Prune"), rat(1, 2)]),
        (
            TierActionKind::Stand,
            vec![
                id("A"),
                id("FinalHarvest"),
                rat(40, 1),
                rat(30, 1),
                id("LeaveOnSite"),
            ],
        ),
        (
            TierActionKind::Stand,
            vec![id("A"), id("Retain"), rat(1001, 1), id("Dispersed")],
        ),
        (
            TierActionKind::Sell,
            vec![rat(2, 1), id("A"), id("A"), id("Delivered")],
        ),
        (
            TierActionKind::Abstain,
            vec![id("FFOREST-REF-999"), Scalar::Bool(false)],
        ),
    ] {
        assert_eq!(emit(&c, action, args).unwrap_err().code().0, 612);
    }
}

#[test]
fn schema_identity_uses_the_plan_slot_kind_list_not_values() {
    let slots = vec![Scalar::Bool(true), rat(1, 2), id("A")];
    let expected =
        Digest32::derive("FMT-POLICY-1/state-schema", br#"["Bool","Ratio","Id"]"#).to_hex();
    assert_eq!(policy::state_schema(&slots).unwrap().as_str(), expected);
    assert_eq!(
        policy::state_schema(&slots).unwrap(),
        policy::state_schema(&[Scalar::Bool(false), rat(7, 9), id("B")]).unwrap()
    );
}

#[test]
fn last_tier_resource_failure_restores_the_complete_opening_state_digest() {
    let c = Context::new();
    let mut input = program(
        vec![
            con(rat(1, 1)),
            Node::SetState(0, 0),
            Node::Seq(vec![]),
            Node::Seq(vec![2, 2, 2]),
        ],
        3,
        vec![rat(0, 1)],
    );
    input.tiers.push(TierPolicy {
        tier: DecisionTier::Company,
        entry: 1,
    });
    input.limits.steps_per_epoch = 3;
    let p = c.check(input).unwrap();
    let mut state = p.bind();
    let before = state.clone();
    let digest = p.state_digest(&state).unwrap();
    assert_eq!(
        p.decide(
            &mut state,
            &frame(1),
            &[DecisionTier::Stand, DecisionTier::Company]
        )
        .unwrap_err()
        .code()
        .0,
        624
    );
    assert_eq!(state, before);
    assert_eq!(p.state_digest(&state).unwrap(), digest);
}

#[test]
fn comparisons_and_boolean_opcodes_drive_exact_actor_decisions() {
    let mut c = Context::new();
    c.channel("fraction", ScalarType::Ratio);
    let input = program(
        vec![
            Node::Obs(ChannelId("fraction".into())),
            con(rat(2, 5)),
            Node::Cmp(CmpOp::Lt, 0, 1),
            con(Scalar::Bool(false)),
            Node::And(2, 3),
            Node::Or(2, 3),
            Node::Not(2),
            Node::SetState(0, 2),
            Node::SetState(1, 4),
            Node::SetState(2, 5),
            Node::SetState(3, 6),
            Node::Seq(vec![7, 8, 9, 10]),
        ],
        11,
        vec![Scalar::Bool(false); 4],
    );
    let p = c.check(input).unwrap();
    let mut state = p.bind();
    let mut f = frame(1);
    f.observations = vec![obs("fraction", Some(rat(1, 3)), 0)];
    p.decide(&mut state, &f, &[DecisionTier::Stand]).unwrap();
    assert_eq!(
        state.slots(),
        &[
            Scalar::Bool(true),
            Scalar::Bool(false),
            Scalar::Bool(true),
            Scalar::Bool(false)
        ]
    );
}

#[test]
fn missing_domain_hook_does_not_consume_or_commit_the_normal_entry() {
    let mut c = Context::new();
    c.channel("unused", ScalarType::Ratio);
    let mut input = program(
        vec![con(rat(8, 1)), Node::SetState(0, 0), Node::Seq(vec![])],
        1,
        vec![rat(0, 1)],
    );
    input.domain.boxes.clear();
    input.hooks.push(ExceptionHook {
        trigger: refusal::RefusalCode(605),
        entry: 2,
    });
    let p = c.check(input).unwrap();
    let mut state = p.bind();
    let batch = p
        .decide(&mut state, &frame(1), &[DecisionTier::Stand])
        .unwrap();
    assert_eq!(state.slots(), &[rat(0, 1)]);
    assert_eq!(batch.steps(), &[(DecisionTier::Stand, 1)]);
    assert_eq!(
        batch.handled_refusals(),
        &[(DecisionTier::Stand, refusal::RefusalCode(605))]
    );
}

#[test]
fn entry_collections_are_bounded_before_sorting_or_duplicate_checks() {
    let c = Context::new();
    let mut input = program(vec![Node::Seq(vec![])], 0, vec![]);
    input.tiers = vec![
        TierPolicy {
            tier: DecisionTier::Stand,
            entry: 0
        };
        4
    ];
    assert_eq!(c.check(input).unwrap_err().code().0, 624);
    let mut input = program(vec![Node::Seq(vec![])], 0, vec![]);
    input.hooks = vec![
        ExceptionHook {
            trigger: refusal::RefusalCode(605),
            entry: 0
        };
        4097
    ];
    assert_eq!(c.check(input).unwrap_err().code().0, 624);
}

#[test]
fn raw_money_text_is_bounded_before_type_clones_and_frame_comparison() {
    let mut c = Context::new();
    let cash = c.money(1);
    let huge = Money {
        unit: FaUnitRef {
            code: "U".repeat(1025),
            version: 1,
        },
        ..cash.clone()
    };
    let initial = program(
        vec![Node::Seq(vec![])],
        0,
        vec![Scalar::Money(huge.clone())],
    );
    assert_eq!(c.check(initial).unwrap_err().code().0, 624);
    let unused = program(
        vec![Node::Seq(vec![]), con(Scalar::Money(huge.clone()))],
        0,
        vec![],
    );
    assert_eq!(c.check(unused).unwrap_err().code().0, 624);
    c.channel(
        "money",
        ScalarType::Money {
            unit: cash.unit.clone(),
            basis: cash.basis,
        },
    );
    let p = c
        .check(program(vec![Node::Seq(vec![])], 0, vec![]))
        .unwrap();
    let mut f = frame(1);
    f.observations = vec![obs("money", Some(Scalar::Money(huge)), 0)];
    let mut state = p.bind();
    let before = state.clone();
    assert_eq!(
        p.decide(&mut state, &f, &[DecisionTier::Stand])
            .unwrap_err()
            .code()
            .0,
        624
    );
    assert_eq!(state, before);
    assert_eq!(
        policy::state_schema(&vec![Scalar::Bool(false); 4097])
            .unwrap_err()
            .code()
            .0,
        624
    );
}
