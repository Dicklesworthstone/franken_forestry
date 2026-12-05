//! Supplied synthetic custody replay: physical stock cannot vanish at a gate.
use fforest_core::{
    ids::{
        Digest32, EvidenceRef, FamilyDigest, HostId, LotId, MethodEditionId, NodeRef,
        ScaleTicketRef, TruthCommitment, WorldId, WorldKind,
    },
    money::wide::{DEFAULT_WORK_LIMIT, WideFrac},
    time::ForestTime,
    units::{
        BasisTag, EvidenceClass, MeasUnit, MeasurandId, MeasuredQty, QuantityKind, UnitRegistry,
    },
};
use fforest_market::woodflow::*;

pub fn digest(n: u64) -> Digest32 {
    Digest32::derive("custody-probe", &n.to_le_bytes())
}
pub fn id(n: u64) -> LotId {
    LotId(digest(n))
}
pub fn day(n: i64) -> ForestTime {
    ForestTime::EPOCH.checked_add_days(n).unwrap()
}
pub fn source(n: u64) -> HaulEvidence {
    HaulEvidence {
        source: EvidenceRef { digest: digest(n) },
        class: EvidenceClass::Assumed,
    }
}
pub fn location(node: &str, stage: CustodyStage) -> CustodyLocation {
    CustodyLocation {
        node: NodeRef::new(node).unwrap(),
        stage,
    }
}
pub struct Fixture {
    pub registry: UnitRegistry,
    pub world: WorldKind,
    pub method: MeasurandId,
}
impl Fixture {
    pub fn new() -> Self {
        Self {
            registry: UnitRegistry::embedded().unwrap(),
            world: WorldKind::Sim {
                world: WorldId(digest(900)),
                truth: TruthCommitment::new(
                    FamilyDigest(digest(901)),
                    digest(902),
                    vec![],
                    HostId::new("custody-probe").unwrap(),
                )
                .unwrap(),
            },
            method: MeasurandId::new(
                QuantityKind::Mass,
                MethodEditionId::new("custody.green-mass.v1").unwrap(),
                [BasisTag::Green].into_iter().collect(),
            )
            .unwrap(),
        }
    }
    pub fn q(&self, n: i128) -> MeasuredQty {
        self.fraction(WideFrac::integer(n))
    }
    pub fn fraction(&self, value: WideFrac) -> MeasuredQty {
        MeasuredQty::from_fraction(value, MeasUnit(3), self.method.clone(), &self.registry).unwrap()
    }
    pub fn context(&self) -> CustodyContext {
        CustodyContext::new(
            self.world.clone(),
            MeasUnit(3),
            self.method.clone(),
            &self.registry,
        )
        .unwrap()
    }
    pub fn lot(&self, key: u64, quantity: i128, cut: i64) -> CustodyLot {
        CustodyLot::new(
            CutLotInput {
                id: id(key),
                world: self.world.clone(),
                product: digest(800),
                quantity: self.q(quantity),
                location: location("landing", CustodyStage::Landing),
                cut_at: day(cut),
                created_at: day(cut + 1),
                available_at: day(cut + 1),
                source: source(key + 1000),
            },
            &self.registry,
        )
        .unwrap()
    }
    pub fn state(&self, lots: &[CustodyLot], at: i64) -> CustodyState {
        CustodyState::new(
            self.context(),
            day(at),
            day(at),
            lots,
            &self.registry,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
    }
    pub fn route(&self, from: &str, to: &str, key: u64) -> CustodyRoute {
        CustodyRoute {
            digest: digest(key),
            from: NodeRef::new(from).unwrap(),
            to: NodeRef::new(to).unwrap(),
            evidence: source(key),
        }
    }
    pub fn event(&self, key: u64, at: i64, action: CustodyAction) -> CustodyEvent {
        CustodyEvent {
            id: digest(key),
            world: self.world.clone(),
            at: day(at),
            available_at: day(at),
            evidence: source(key),
            action,
        }
    }
    pub fn batch(&self, through: i64, events: Vec<CustodyEvent>) -> CustodyBatch {
        CustodyBatch {
            world: self.world.clone(),
            through: day(through),
            as_of: day(through),
            events,
        }
    }
    pub fn replay(
        &self,
        state: &CustodyState,
        through: i64,
        events: Vec<CustodyEvent>,
    ) -> Result<CustodyTransition, HaulError> {
        replay_custody(
            state,
            &self.batch(through, events),
            &self.registry,
            DEFAULT_WORK_LIMIT,
        )
    }
}

impl Default for Fixture {
    fn default() -> Self {
        Self::new()
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let f = Fixture::new();
    let opening = f.state(&[f.lot(1, 1000, 0)], 1);
    let result = f.replay(
        &opening,
        3,
        vec![
            f.event(
                100,
                2,
                CustodyAction::Split {
                    lot: id(1),
                    children: vec![
                        LotShare::new(id(2), f.q(600)),
                        LotShare::new(id(3), f.q(400)),
                    ],
                },
            ),
            f.event(
                101,
                2,
                CustodyAction::Reject {
                    lot: id(3),
                    reason: CustodyRejectReason::GateClosed,
                },
            ),
            f.event(
                102,
                3,
                CustodyAction::Scale {
                    lot: id(3),
                    ticket: ScaleTicketRef::new("ticket-400").unwrap(),
                },
            ),
            f.event(
                103,
                3,
                CustodyAction::AcceptedDelivery {
                    lot: id(2),
                    route: f.route("landing", "mill", 500),
                    acceptance: source(501),
                },
            ),
        ],
    )?;
    assert_eq!(
        result.opening_quantity().fraction(),
        &WideFrac::integer(1000)
    );
    assert_eq!(result.delivered().fraction(), &WideFrac::integer(600));
    assert_eq!(
        result.closing_quantity().fraction(),
        &WideFrac::integer(400)
    );
    let retained = result.next_state().lot(id(3)).unwrap();
    assert_eq!(retained.cohorts()[0].cut_at(), day(0));
    assert_eq!(retained.tickets().len(), 1);
    let aged = f.replay(result.next_state(), 100, vec![])?;
    assert_eq!(aged.closing_quantity().fraction(), &WideFrac::integer(400));
    let vanished =
        check_custody_closing(aged.next_state(), &[], &f.registry, DEFAULT_WORK_LIMIT).unwrap_err();
    assert_eq!(vanished.code().0, 167);
    println!(
        "Synthetic Sim custody: 1,000 green short tons = 600 delivered + 400 still at landing."
    );
    println!("Gate rejection and scale ticket preserve the 400 tons and original day-0 cut clock.");
    println!("At day 100 the physical stock still exists; quality expiry cannot delete it.");
    println!(
        "An unexplained empty closing inventory refuses {}.",
        vanished.code()
    );
    println!("Custody replay: {}", result.digest()?);
    println!(
        "Supplied evidence only; no ownership, route, acceptance or disposal authority is inferred."
    );
    Ok(())
}
