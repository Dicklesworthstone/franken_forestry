//! Run with: cargo run -p fforest-gym --example policy_probe
//! Supplied actor observations produce a one-shot final-harvest intent.
//! The caller still owns evidence admission and physical action feasibility.
use fforest_core::{
    ids::{BaselineId, ClaimId, ClaimRef, Digest32, Principal},
    money::{FaUnitScales, MoneyBasisBook},
    time::{CivilDate, ForestTime},
    units::{Ratio, UnitRegistry, ValidityBox},
};
use fforest_gym::{
    policy::{CheckContext, check},
    wire::*,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let units = UnitRegistry::embedded()?;
    let money = MoneyBasisBook::default();
    let fa = FaUnitScales::from_rows(vec![])?;
    let channels = vec![ChannelSpec {
        id: ChannelId("age_years".into()),
        access: AccessClass::Actor,
        kind: ScalarType::Ratio,
        axis: None,
    }];
    let integer = |n| Node::Const(Scalar::Ratio(Ratio::new(n, 1).unwrap()));
    let label = |s: &str| Node::Const(Scalar::Id(s.into()));
    let program = PolicyProgram {
        author: Principal::Baseline {
            id: BaselineId::new("policy-probe")?,
        },
        tiers: vec![TierPolicy {
            tier: DecisionTier::Stand,
            entry: 15,
        }],
        domain: DeclaredDomain {
            boxes: vec![ValidityBox::new(vec![])?],
        },
        state: BoundedState::new(65536, vec![Scalar::Bool(false)])?,
        hooks: vec![],
        limits: InterpreterLimits::default(),
        rung_min: Rung::StandTable,
        dag: vec![
            Node::State(0),                           // 0 harvested?
            Node::Obs(ChannelId("age_years".into())), // 1 actor age
            integer(30),                              // 2 threshold
            Node::Cmp(CmpOp::Ge, 1, 2),               // 3 ready?
            label("stand-a"),
            label("FinalHarvest"), // 4, 5
            integer(30),
            integer(40),
            label("LeaveOnSite"), // 6, 7, 8
            Node::Emit {
                action: TierActionKind::Stand,
                args: vec![4, 5, 6, 7, 8],
            }, // 9
            Node::Const(Scalar::Bool(true)), // 10
            Node::SetState(0, 10), // 11
            Node::Seq(vec![9, 11]), // 12 harvest + remember
            Node::Seq(vec![]),    // 13 no action
            Node::Select(3, 12, 13), // 14 wait for age
            Node::Select(0, 13, 14), // 15 only once
        ],
    };
    let policy = check(
        program,
        CheckContext {
            channels: &channels,
            quantities: &[],
            units: &units,
            money: &money,
            fa: &fa,
        },
    )?;
    let mut state = policy.bind();
    for (year, age) in [(2026, 29), (2027, 30), (2028, 31)] {
        let at =
            ForestTime::from_civil(CivilDate::new(year, 1, 1)?, 0).ok_or("invalid fixture date")?;
        let claim = ClaimRef {
            id: ClaimId(Digest32::derive(
                "FFOREST-SUPPLIED-POLICY-PROBE/observation",
                &year.to_le_bytes(),
            )),
            assessment: None,
        };
        let frame = ActorFrame {
            at,
            rung: Rung::StandTable,
            observations: vec![ActorObservation {
                channel: ChannelId("age_years".into()),
                claim,
                available_at: at,
                value: Some(Scalar::Ratio(Ratio::new(age, 1)?)),
            }],
        };
        let decision = policy.decide(&mut state, &frame, &[DecisionTier::Stand])?;
        let Scalar::Bool(harvested) = state.slots()[0] else {
            unreachable!("checked slot kind")
        };
        println!(
            "{year}: actions={}, harvested={harvested}",
            decision.actions().len()
        );
        for intent in decision.actions() {
            if let TierAction::Stand {
                stand,
                action: Action::FinalHarvest { window, .. },
            } = intent.action()
            {
                println!(
                    "  FinalHarvest intent: {}, age window {}..={}",
                    stand.as_str(),
                    window.min_y,
                    window.max_y
                );
            }
        }
    }
    Ok(())
}
