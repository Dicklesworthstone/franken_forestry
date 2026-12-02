#[allow(dead_code)]
#[path = "../examples/allocation_probe.rs"]
mod fixture;

use fforest_core::{
    canonical,
    ids::{
        AoaId, CellId, Digest32, EdgeId, EvidenceRef, MarketNodeId, MethodEditionId,
        NodeId, TileId, UnitId,
    },
    money::wide::{DEFAULT_WORK_LIMIT, WideError, WideFrac, WideInt, WorkBudget},
    time::{ForestTime, SeasonMask, TimeInterval},
    units::{CardApplyError, EvidenceClass, MeasUnit, MeasuredQty, Ratio},
};
use fforest_landbase::{
    DistanceBasis, MarketAttach, NetworkEdge, NodeCell, RoadClass, RoadNetwork,
    RouteEvidence, RouteInputs, UnitAccess, compile_routes,
};
use fforest_market::market::{MarketError, basket::*};
use fixture::{Scenario, midnight};

fn id(label: &str) -> Digest32 {
    Digest32::derive("basket-tests", label.as_bytes())
}

fn proof(label: &str) -> BasketEvidence {
    BasketEvidence {
        source: EvidenceRef { digest: id(label) },
        class: EvidenceClass::Assumed,
    }
}

fn ratio(n: i128, d: i128) -> WideFrac {
    WideFrac::new(
        WideInt::from_i128(n),
        WideInt::from_i128(d),
        &mut WorkBudget::default(),
    ).unwrap()
}

/// A supplied star network: every mill is one mile away, with positive netback.
/// Uses the existing road compiler and haul calculation, not fake statuses.
fn scenario(names: &[&str]) -> Scenario {
    scenario_with_attachment(names, None)
}

fn scenario_with_attachment(names: &[&str], omitted: Option<&str>) -> Scenario {
    let mut s = Scenario::new();
    let origin = NodeId::new("landing").unwrap();
    let cell = |col| CellId {
        tile: TileId { y: 0, x: 0 },
        row: 0,
        col,
    };
    let mut nodes = vec![NodeCell { node: origin.clone(), cell: cell(0) }];
    let mut edges = Vec::new();
    let mut attachments = Vec::new();
    let mut markets = Vec::new();
    for (i, name) in names.iter().enumerate() {
        let gate = NodeId::new(format!("gate-{name}")).unwrap();
        let market = MarketNodeId::new(*name).unwrap();
        edges.push(NetworkEdge {
            id: EdgeId::new(format!("road-{name}")).unwrap(),
            from: origin.clone(),
            to: gate.clone(),
            length_mm: 1_609_344,
            distance_basis: DistanceBasis::LocalTangentGround,
            class: RoadClass::AllWeather,
            grade_permille: 0,
            season: SeasonMask::ALL_YEAR,
        });
        nodes.push(NodeCell { node: gate.clone(), cell: cell(i as u16 + 1) });
        if omitted != Some(*name) {
            attachments.push(MarketAttach { node: market.clone(), at: gate });
        }
        markets.push((market, cell(i as u16 + 1)));
    }
    s.tables = compile_routes(
        &RoadNetwork::new(&edges, &[], &[]).unwrap(),
        RouteInputs {
            units: &[UnitId(1)],
            access: &[UnitAccess { unit: UnitId(1), node: origin }],
            attach: &attachments,
            node_cells: &nodes,
            market_cells: &markets,
            evidence: RouteEvidence {
                oracle_lane: false,
                transfer_aoa: AoaId(id("network")),
            },
        },
    ).unwrap();
    s.pairs = names.iter().map(|node| s.pair(1, s.input(node, 1300, 1))).collect();
    s
}

struct Model {
    s: Scenario,
    scope: BasketScope,
    source: BasketEvidence,
    outlets: Vec<BasketOutlet>,
    events: Vec<BasketEvent>,
    fringe: Option<FringeReceipts>,
    route_available: ForestTime,
}

impl Model {
    fn new(names: &[&str]) -> Self {
        let s = scenario(names);
        let period = TimeInterval::new(
            midnight(1, 1).checked_add_days(-365).unwrap(),
            midnight(1, 1),
        ).unwrap();
        let scope = BasketScope {
            unit: UnitId(1),
            product: s.scope.product,
            role: BasketProductRole::Primary,
            at: midnight(6, 1),
            as_of: midnight(6, 1),
            receipt_period: period,
            quantity_unit: MeasUnit(3),
            measurand: s.mass.clone(),
        };
        let outlets = names.iter().map(|node| BasketOutlet {
            node: MarketNodeId::new(*node).unwrap(),
            facility_group: id(node),
            available_at: midnight(1, 1),
            opened_at: period.start(),
            receipts: Some(ReceiptObservation {
                product: scope.product,
                quantity: s.quantity(100),
                period,
                available_at: midnight(1, 1),
                evidence: proof(node),
            }),
            evidence: proof("supplied-roster"),
        }).collect();
        let fringe = Some(FringeReceipts {
            unit: scope.unit,
            product: scope.product,
            quantity: s.quantity(0),
            cap_per_facility: s.quantity(100),
            period,
            available_at: midnight(1, 1),
            evidence: proof("explicit-no-omitted-mass"),
        });
        Self {
            s,
            scope,
            source: proof("basket-inputs"),
            outlets,
            events: Vec::new(),
            fringe,
            route_available: midnight(1, 1),
        }
    }

    fn run(&self) -> Result<BasketReport, MarketError> {
        self.budget(DEFAULT_WORK_LIMIT)
    }

    fn budget(&self, budget: u64) -> Result<BasketReport, MarketError> {
        let routes: Vec<_> = self.s.pairs.iter().map(|(economics, assessment)| BasketRoute {
            economics,
            assessment,
            available_at: self.route_available,
            evidence: proof("route-known-at"),
        }).collect();
        analyze_basket(
            &BasketRequest {
                scope: &self.scope,
                source: &self.source,
                outlets: &self.outlets,
                routes: &routes,
                events: &self.events,
                fringe: self.fringe.as_ref(),
            },
            &self.s.registry,
            budget,
        )
    }

    fn event(
        &self,
        label: &str,
        node: &str,
        effect: BasketEffect,
        effective: ForestTime,
        available: ForestTime,
    ) -> BasketEvent {
        BasketEvent {
            id: id(label),
            node: MarketNodeId::new(node).unwrap(),
            available_at: available,
            effective_at: effective,
            supersedes: None,
            effect,
            evidence: proof(label),
        }
    }
}

fn bounds(snapshot: &BasketSnapshot) -> &HhiBounds {
    let ReceiptConcentration::Bounded(bounds) = snapshot.concentration() else {
        panic!("expected bounded concentration: {:?}", snapshot.concentration());
    };
    bounds
}

fn reachable(snapshot: &BasketSnapshot) -> Vec<&str> {
    snapshot.reachable().map(MarketNodeId::as_str).collect()
}

fn code(result: Result<BasketReport, MarketError>) -> u16 {
    result.unwrap_err().code().unwrap().0
}

#[test]
fn plan_five_retained_plus_capped_fringe_keeps_mass_and_exact_bounds() {
    let mut m = Model::new(&["A", "B", "C", "D", "E"]);
    m.fringe.as_mut().unwrap().quantity = m.s.quantity(150);
    let report = m.run().unwrap();
    let h = bounds(report.snapshot());
    assert_eq!(h.truncated_retained(), Some(&WideFrac::integer(2000)));
    assert_eq!(h.lower(), &ratio(200_000, 169));
    assert_eq!(h.upper(), &ratio(250_000, 169));
    assert_eq!(h.retained_mass().fraction(), &WideFrac::integer(500));
    assert_eq!(h.fringe_mass().fraction(), &WideFrac::integer(150));
    assert_eq!(report.share_basis(), "receipts");
    assert_eq!(h.retained_facilities(), 5);

    let mut full = Model::new(&["A", "B", "C", "D", "E", "F", "G", "H"]);
    for outlet in &mut full.outlets[5..] {
        outlet.receipts.as_mut().unwrap().quantity = full.s.quantity(50);
    }
    let full = full.run().unwrap();
    let exact = bounds(full.snapshot());
    assert_eq!(exact.lower(), &ratio(230_000, 169));
    assert_eq!(exact.lower(), exact.upper());
    let mut work = WorkBudget::default();
    assert!(h.lower().cmp(exact.lower(), &mut work).unwrap().is_lt());
    assert!(h.upper().cmp(exact.upper(), &mut work).unwrap().is_gt());
    canonical::decode(&report.p8_bytes().unwrap()).unwrap();
}

#[test]
fn shared_facilities_are_grouped_before_squaring() {
    let mut m = Model::new(&["A", "B", "C", "D", "E"]);
    m.outlets[1].facility_group = m.outlets[0].facility_group;
    let report = m.run().unwrap();
    assert_eq!(bounds(report.snapshot()).lower(), &WideFrac::integer(2800));
    assert_eq!(bounds(report.snapshot()).retained_facilities(), 4);
}

#[test]
fn closure_shock_has_fixed_prices_and_does_not_mutate_baseline() {
    let m = Model::new(&["A", "B"]);
    let baseline = m.run().unwrap();
    let bytes = baseline.p8_bytes().unwrap();
    let shock = stress_layer_one(
        &baseline,
        LayerOneShock::MillClosure(MarketNodeId::new("A").unwrap()),
        &m.s.registry,
        DEFAULT_WORK_LIMIT,
    ).unwrap();
    assert_eq!(bounds(shock.before()).lower(), &WideFrac::integer(5000));
    assert_eq!(bounds(shock.after()).lower(), &WideFrac::integer(10000));
    assert_eq!(reachable(shock.after()), ["B"]);
    assert_eq!(
        shock.after().outlets()[0].receipts().unwrap().fraction(),
        &WideFrac::integer(100),
    );
    assert_eq!(shock.pricing_layer(), 1);
    assert_eq!(shock.baseline(), baseline.inputs());
    assert_eq!(baseline.p8_bytes().unwrap(), bytes);
    canonical::decode(shock.p8_bytes()).unwrap();
}

#[test]
fn unavailable_closure_is_filtered_before_effective_date() {
    let mut m = Model::new(&["A", "B"]);
    m.scope.at = midnight(1, 15);
    m.scope.as_of = midnight(1, 15);
    m.events.push(m.event(
        "closure", "A", BasketEffect::Close, midnight(1, 1), midnight(2, 1),
    ));
    let early = m.run().unwrap();
    assert_eq!(reachable(early.snapshot()), ["A", "B"]);
    assert_eq!(bounds(early.snapshot()).lower(), &WideFrac::integer(5000));
    m.scope.as_of = midnight(2, 1);
    let known = m.run().unwrap();
    assert_eq!(reachable(known.snapshot()), ["B"]);
    assert_eq!(bounds(known.snapshot()).lower(), &WideFrac::integer(10000));
}

#[test]
fn known_revision_replaces_date_without_future_revision_leakage() {
    let mut m = Model::new(&["A", "B"]);
    m.scope.at = midnight(1, 15);
    m.scope.as_of = midnight(1, 15);
    let first = m.event(
        "first-close", "A", BasketEffect::Close, midnight(1, 1), midnight(1, 2),
    );
    let mut revision = m.event(
        "corrected-date", "A", BasketEffect::Close, midnight(3, 1), midnight(2, 1),
    );
    revision.supersedes = Some(first.id);
    m.events = vec![revision.clone(), first];
    assert_eq!(reachable(m.run().unwrap().snapshot()), ["B"]);
    m.scope.as_of = midnight(2, 2);
    m.scope.at = midnight(2, 2);
    assert_eq!(reachable(m.run().unwrap().snapshot()), ["A", "B"]);
    m.scope.at = midnight(3, 1);
    let at_close = m.run().unwrap();
    assert_eq!(reachable(at_close.snapshot()), ["B"]);
    assert_eq!(at_close.snapshot().outlets()[0].applied_events(), &[revision.id]);
}

#[test]
fn partial_curtailment_keeps_receipts_and_zero_removes_outlet() {
    let mut m = Model::new(&["A", "B"]);
    m.events.push(m.event(
        "half-shifts", "A",
        BasketEffect::Curtail {
            end_exclusive: midnight(7, 1),
            factor: Ratio::new(1, 2).unwrap(),
        },
        midnight(6, 1), midnight(5, 1),
    ));
    let half = m.run().unwrap();
    assert_eq!(
        half.snapshot().outlets()[0].operating_factor(),
        Ratio::new(1, 2).unwrap(),
    );
    assert_eq!(
        half.snapshot().outlets()[0].receipts().unwrap().fraction(),
        &WideFrac::integer(100),
    );
    assert_eq!(bounds(half.snapshot()).lower(), &WideFrac::integer(5000));
    m.events[0].effect = BasketEffect::Curtail {
        end_exclusive: midnight(7, 1),
        factor: Ratio::ZERO,
    };
    assert_eq!(reachable(m.run().unwrap().snapshot()), ["B"]);
    m.scope.at = midnight(7, 1);
    assert_eq!(reachable(m.run().unwrap().snapshot()), ["A", "B"]);
}

#[test]
fn residue_loss_is_separate_from_primary_operations_and_reopening() {
    let mut m = Model::new(&["A", "B"]);
    m.events.push(m.event(
        "lost-residue", "A", BasketEffect::ResidueLoss, midnight(2, 1), midnight(1, 20),
    ));
    m.events.push(m.event(
        "open-again", "A", BasketEffect::Open, midnight(3, 1), midnight(2, 20),
    ));
    let primary = m.run().unwrap();
    assert_eq!(reachable(primary.snapshot()), ["A", "B"]);
    let shock = stress_layer_one(
        &primary,
        LayerOneShock::ResidueLoss(MarketNodeId::new("A").unwrap()),
        &m.s.registry,
        DEFAULT_WORK_LIMIT,
    ).unwrap();
    assert_eq!(reachable(shock.after()), ["A", "B"]);
    m.scope.role = BasketProductRole::Residue;
    assert_eq!(reachable(m.run().unwrap().snapshot()), ["B"]);
}

#[test]
fn missing_unavailable_and_zero_receipts_are_different() {
    let mut m = Model::new(&["A", "B"]);
    m.outlets[0].receipts = None;
    assert!(matches!(
        m.run().unwrap().snapshot().concentration(),
        ReceiptConcentration::MissingReceipts { nodes }
            if nodes.len() == 1 && nodes[0].as_str() == "A"
    ));
    m.outlets[0].receipts = m.outlets[1].receipts.clone();
    m.outlets[0].receipts.as_mut().unwrap().available_at = midnight(7, 1);
    assert!(matches!(
        m.run().unwrap().snapshot().concentration(),
        ReceiptConcentration::MissingReceipts { .. }
    ));
    m.outlets[0].receipts.as_mut().unwrap().available_at = midnight(1, 1);
    for outlet in &mut m.outlets {
        outlet.receipts.as_mut().unwrap().quantity = m.s.quantity(0);
    }
    assert_eq!(
        m.run().unwrap().snapshot().concentration(),
        &ReceiptConcentration::NoPositiveMass,
    );
}

#[test]
fn unknown_fringe_is_not_zero_even_if_retained_outlets_are_closed() {
    let mut m = Model::new(&["A", "B"]);
    m.fringe = None;
    assert_eq!(
        m.run().unwrap().snapshot().concentration(),
        &ReceiptConcentration::UnknownFringe {
            truncated_retained: Some(WideFrac::integer(5000)),
        },
    );
    for node in ["A", "B"] {
        m.events.push(m.event(
            node, node, BasketEffect::Close, midnight(2, 1), midnight(1, 15),
        ));
    }
    assert_eq!(
        m.run().unwrap().snapshot().concentration(),
        &ReceiptConcentration::UnknownFringe { truncated_retained: None },
    );
    let mut declared = Model::new(&["A", "B"]);
    declared.fringe.as_mut().unwrap().available_at = midnight(7, 1);
    assert!(matches!(
        declared.run().unwrap().snapshot().concentration(),
        ReceiptConcentration::UnknownFringe { .. }
    ));
}

#[test]
fn route_economics_availability_and_unknown_nodes_control_reachability() {
    let mut m = Model::new(&["A", "B"]);
    m.s.pairs[0] = m.s.pair(1, m.s.input("A", 0, 1));
    let report = m.run().unwrap();
    assert_eq!(reachable(report.snapshot()), ["B"]);
    assert_eq!(
        report.snapshot().outlets()[0].reachability(),
        BasketReachability::UneconomicRoute,
    );
    m.route_available = midnight(7, 1);
    assert_eq!(reachable(m.run().unwrap().snapshot()), Vec::<&str>::new());
    m.outlets[1].available_at = midnight(7, 1);
    assert_eq!(m.run().unwrap().snapshot().outlets().len(), 1);
}

#[test]
fn seasonal_network_gaps_remain_explicit() {
    let mut m = Model::new(&["A", "B", "C"]);
    m.s = Scenario::with_road(1_609_344, SeasonMask(1 << 5));
    m.scope.at = midnight(1, 15);
    let report = m.run().unwrap();
    assert!(report.snapshot().outlets().iter()
        .all(|outlet| outlet.reachability() == BasketReachability::RouteGap));
    assert_eq!(report.snapshot().concentration(), &ReceiptConcentration::NoPositiveMass);
}

#[test]
fn permutations_keep_canonical_receipts_and_shocks_identical() {
    let mut m = Model::new(&["A", "B", "C"]);
    m.events = vec![
        m.event("a-close", "A", BasketEffect::Close, midnight(2, 1), midnight(1, 15)),
        m.event("a-open", "A", BasketEffect::Open, midnight(3, 1), midnight(2, 15)),
    ];
    let one = m.run().unwrap();
    m.events.reverse();
    m.outlets.reverse();
    m.s.pairs.reverse();
    let two = m.run().unwrap();
    assert_eq!(one.inputs(), two.inputs());
    assert_eq!(one.p8_bytes().unwrap(), two.p8_bytes().unwrap());
    let shock = LayerOneShock::MillClosure(MarketNodeId::new("C").unwrap());
    assert_eq!(
        stress_layer_one(&one, shock.clone(), &m.s.registry, DEFAULT_WORK_LIMIT)
            .unwrap().p8_bytes(),
        stress_layer_one(&two, shock, &m.s.registry, DEFAULT_WORK_LIMIT)
            .unwrap().p8_bytes(),
    );
}

#[test]
fn common_mass_scaling_leaves_concentration_unchanged() {
    let mut m = Model::new(&["A", "B", "C"]);
    m.fringe.as_mut().unwrap().quantity = m.s.quantity(150);
    let before = m.run().unwrap();
    for outlet in &mut m.outlets {
        outlet.receipts.as_mut().unwrap().quantity = m.s.quantity(700);
    }
    m.fringe.as_mut().unwrap().quantity = m.s.quantity(1050);
    m.fringe.as_mut().unwrap().cap_per_facility = m.s.quantity(700);
    let after = m.run().unwrap();
    assert_eq!(bounds(before.snapshot()).lower(), bounds(after.snapshot()).lower());
    assert_eq!(bounds(before.snapshot()).upper(), bounds(after.snapshot()).upper());
}

#[test]
fn full_quantity_definition_product_and_receipt_window_are_required() {
    let mut m = Model::new(&["A", "B"]);
    let mut other = m.s.mass.clone();
    other.method = MethodEditionId::new("different-receipt-edition").unwrap();
    m.outlets[0].receipts.as_mut().unwrap().quantity = MeasuredQty::from_fraction(
        WideFrac::integer(100), MeasUnit(3), other, &m.s.registry,
    ).unwrap();
    assert_eq!(code(m.run()), 113);
    m.outlets[0].receipts.as_mut().unwrap().quantity = m.s.quantity(100);
    m.outlets[0].receipts.as_mut().unwrap().product = id("different-product");
    assert_eq!(code(m.run()), 102);
    m.outlets[0].receipts.as_mut().unwrap().product = m.scope.product;
    m.outlets[0].receipts.as_mut().unwrap().period =
        TimeInterval::new(midnight(1, 1), midnight(2, 1)).unwrap();
    assert_eq!(code(m.run()), 102);
}

#[test]
fn structural_failures_are_not_hidden_by_unavailable_rows() {
    let mut m = Model::new(&["A", "B"]);
    m.fringe.as_mut().unwrap().quantity = m.s.quantity(1);
    m.fringe.as_mut().unwrap().cap_per_facility = m.s.quantity(0);
    m.fringe.as_mut().unwrap().available_at = midnight(7, 1);
    assert_eq!(code(m.run()), 110);
    m.fringe.as_mut().unwrap().cap_per_facility = m.s.quantity(100);
    m.fringe.as_mut().unwrap().unit = UnitId(999);
    assert_eq!(code(m.run()), 102);
    m.fringe = None;
    let mut duplicate = m.outlets[0].clone();
    duplicate.available_at = midnight(7, 1);
    m.outlets.push(duplicate);
    assert_eq!(code(m.run()), 218);
}

#[test]
fn event_forks_cycles_unknown_targets_and_ambiguous_order_refuse() {
    let mut m = Model::new(&["A", "B"]);
    let base = m.event(
        "base", "A", BasketEffect::Close, midnight(2, 1), midnight(1, 10),
    );
    let mut revision = m.event(
        "revision", "A", BasketEffect::Open, midnight(3, 1), midnight(1, 10),
    );
    revision.supersedes = Some(base.id);
    let mut other = revision.clone();
    other.id = id("other");
    m.events = vec![base.clone(), revision.clone(), other];
    assert_eq!(code(m.run()), 218);
    let mut cyclic = base.clone();
    cyclic.supersedes = Some(revision.id);
    m.events = vec![cyclic, revision];
    assert_eq!(code(m.run()), 218);
    m.events = vec![
        m.event("ghost", "UNKNOWN", BasketEffect::Close, midnight(2, 1), midnight(1, 10)),
    ];
    assert_eq!(code(m.run()), 218);
    m.events = vec![
        base,
        m.event("ambiguous", "A", BasketEffect::Open, midnight(2, 1), midnight(1, 15)),
    ];
    assert_eq!(code(m.run()), 218);
}

#[test]
fn route_and_economics_pair_cannot_be_relabelled() {
    let mut m = Model::new(&["A", "B"]);
    m.s.pairs[0].0 = m.s.pairs[1].0.clone();
    assert_eq!(code(m.run()), 102);
}

#[test]
fn exact_work_budget_does_not_return_partial_concentration() {
    let m = Model::new(&["A", "B"]);
    // Physical quantity admission deliberately retains typed arithmetic
    // failures instead of adopting the money engine's refusal-code mapping.
    assert!(matches!(
        m.budget(0),
        Err(MarketError::Quantity(CardApplyError::Arithmetic(
            WideError::WorkLimit { limit: 0, .. }
        )))
    ));
    assert_eq!(code(m.budget(DEFAULT_WORK_LIMIT + 1)), 242);
}

#[test]
fn unseen_outlet_cannot_be_targeted_by_counterfactual_shock() {
    let m = Model::new(&["A", "B"]);
    let baseline = m.run().unwrap();
    let error = stress_layer_one(
        &baseline,
        LayerOneShock::MillClosure(MarketNodeId::new("UNKNOWN").unwrap()),
        &m.s.registry,
        DEFAULT_WORK_LIMIT,
    ).unwrap_err();
    assert_eq!(error.code().unwrap().0, 218);
}

#[test]
fn unknown_reachability_cannot_manufacture_monopoly_concentration() {
    let mut m = Model::new(&["A", "B"]);
    m.s.pairs.pop();
    let report = m.run().unwrap();
    assert_eq!(reachable(report.snapshot()), ["A"]);
    assert_eq!(
        report.snapshot().concentration(),
        &ReceiptConcentration::UnknownReachability {
            nodes: vec![MarketNodeId::new("B").unwrap()],
        },
    );
    m.outlets[1].receipts = None;
    assert!(matches!(
        m.run().unwrap().snapshot().concentration(),
        ReceiptConcentration::UnknownReachability { .. }
    ));
    m.events.push(m.event(
        "known-closed", "B", BasketEffect::Close, midnight(2, 1), midnight(1, 15),
    ));
    assert_eq!(bounds(m.run().unwrap().snapshot()).lower(), &WideFrac::integer(10000));
}

#[test]
fn unattached_outlet_and_outside_roster_are_unknown_not_closed() {
    let mut m = Model::new(&["A", "B"]);
    m.s = scenario_with_attachment(&["A", "B"], Some("B"));
    let unattached = m.run().unwrap();
    assert_eq!(
        unattached.snapshot().outlets()[1].reachability(),
        BasketReachability::RouteUnattached,
    );
    assert!(matches!(
        unattached.snapshot().concentration(),
        ReceiptConcentration::UnknownReachability { .. }
    ));
    m.s = scenario(&["A"]);
    m.s.pairs.push(m.s.pair(1, m.s.input("B", 1300, 1)));
    let outside = m.run().unwrap();
    assert_eq!(
        outside.snapshot().outlets()[1].reachability(),
        BasketReachability::RouteOutsideRoster,
    );
    assert!(matches!(
        outside.snapshot().concentration(),
        ReceiptConcentration::UnknownReachability { .. }
    ));
}

#[test]
fn explicit_zero_receipt_mass_does_not_change_hhi_with_unknown_route() {
    let mut m = Model::new(&["A", "B"]);
    m.outlets[1].receipts.as_mut().unwrap().quantity = m.s.quantity(0);
    m.s.pairs.pop();
    let report = m.run().unwrap();
    assert_eq!(bounds(report.snapshot()).lower(), &WideFrac::integer(10000));
    assert_eq!(report.snapshot().outlets()[1].reachability(), BasketReachability::RouteUnknown);
}

#[test]
fn facility_closure_applies_to_every_alias_for_events_and_shocks() {
    let mut m = Model::new(&["A", "B", "C"]);
    m.outlets[1].facility_group = m.outlets[0].facility_group;
    let baseline = m.run().unwrap();
    let shock = stress_layer_one(
        &baseline,
        LayerOneShock::MillClosure(MarketNodeId::new("A").unwrap()),
        &m.s.registry,
        DEFAULT_WORK_LIMIT,
    ).unwrap();
    assert_eq!(reachable(shock.after()), ["C"]);
    assert_eq!(bounds(shock.after()).lower(), &WideFrac::integer(10000));
    assert_eq!(shock.after().outlets()[1].reachability(), BasketReachability::ShockClosed);
    let close = m.event(
        "whole-mill-close", "A", BasketEffect::Close, midnight(2, 1), midnight(1, 15),
    );
    m.events.push(close.clone());
    let observed = m.run().unwrap();
    assert_eq!(reachable(observed.snapshot()), ["C"]);
    assert_eq!(observed.snapshot().outlets()[1].applied_events(), &[close.id]);
    m.events.push(m.event(
        "whole-mill-reopen", "B", BasketEffect::Open, midnight(3, 1), midnight(2, 15),
    ));
    assert_eq!(reachable(m.run().unwrap().snapshot()), ["A", "B", "C"]);
}

#[test]
fn conflicting_facility_openings_and_preopening_operations_refuse() {
    let mut m = Model::new(&["A", "B"]);
    m.outlets[1].facility_group = m.outlets[0].facility_group;
    m.outlets[1].opened_at = midnight(1, 1);
    assert_eq!(code(m.run()), 218);
    m.outlets[1].opened_at = m.outlets[0].opened_at;
    let before_opening = m.outlets[0].opened_at.checked_add_days(-1).unwrap();
    m.events.push(m.event(
        "impossible-close", "A", BasketEffect::Close, before_opening, midnight(1, 15),
    ));
    assert_eq!(code(m.run()), 110);
}

#[test]
fn receipt_window_cannot_follow_the_operational_instant() {
    let mut m = Model::new(&["A", "B"]);
    m.scope.at = m.scope.receipt_period.end().checked_add_days(-1).unwrap();
    assert_eq!(code(m.run()), 108);
}

#[test]
fn same_time_corroborating_facility_events_preserve_both_sources() {
    let mut m = Model::new(&["A", "B"]);
    m.outlets[1].facility_group = m.outlets[0].facility_group;
    m.events = vec![
        m.event("close-source-a", "A", BasketEffect::Close, midnight(2, 1), midnight(1, 15)),
        m.event("close-source-b", "B", BasketEffect::Close, midnight(2, 1), midnight(1, 16)),
    ];
    let report = m.run().unwrap();
    assert!(report.snapshot().reachable().next().is_none());
    assert_eq!(report.snapshot().outlets()[0].applied_events().len(), 2);
    assert_eq!(report.snapshot().outlets()[1].applied_events().len(), 2);
}

#[test]
fn unknown_alias_mapping_cannot_apply_an_event_to_a_known_facility() {
    let mut m = Model::new(&["A", "B"]);
    m.outlets[1].facility_group = m.outlets[0].facility_group;
    m.outlets[1].available_at = midnight(7, 1);
    m.events.push(m.event(
        "unknown-alias-close", "B", BasketEffect::Close, midnight(5, 1), midnight(5, 1),
    ));
    let early = m.run().unwrap();
    assert_eq!(reachable(early.snapshot()), ["A"]);
    assert!(early.snapshot().outlets()[0].applied_events().is_empty());
    m.scope.as_of = midnight(7, 1);
    let known = m.run().unwrap();
    assert!(known.snapshot().reachable().next().is_none());
    assert_eq!(known.snapshot().outlets()[0].reachability(), BasketReachability::Closed);
    assert_eq!(known.snapshot().outlets()[0].applied_events(), &[id("unknown-alias-close")]);
}
