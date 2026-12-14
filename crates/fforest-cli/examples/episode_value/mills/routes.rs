//! One shared star network. Road distance changes the freight deduction.
//! The truck-day bound deliberately holds the cycle constant across mills.
use super::{Bid, Result, UNIT, proof};
use crate::fixture::market::Fixture;
use fforest_core::{
    ids::{AoaId, CellId, EdgeId, MethodEditionId, NodeId, RoundingSiteId, TileId},
    money::{Rounding, RoundingRule, wide::DEFAULT_WORK_LIMIT},
    time::SeasonMask,
    units::{BasisSet, BoxPoint, ExactQty, MeasUnit, MeasurandId, QuantityKind, ValidityBox},
};
use fforest_landbase::{
    DistanceBasis, MarketAttach, NetworkEdge, NodeCell, RoadClass, RoadNetwork, RouteEvidence,
    RouteInputs, RouteTables, UnitAccess, compile_routes,
};
use fforest_market::woodflow::*;

pub(super) fn compile(bids: &[Bid], season: SeasonMask) -> Result<RouteTables> {
    let landing = NodeId::new("landing")?;
    let cell = |col| CellId {
        tile: TileId { y: 0, x: 0 },
        row: 0,
        col,
    };
    let mut nodes = vec![NodeCell {
        node: landing.clone(),
        cell: cell(0),
    }];
    let mut roads = Vec::new();
    let mut attach = Vec::new();
    let mut market_cells = Vec::new();
    for (index, bid) in bids.iter().enumerate() {
        let gate = NodeId::new(format!("gate-{}", bid.node.as_str()))?;
        let cell = cell(u16::try_from(index + 1)?);
        roads.push(NetworkEdge {
            id: EdgeId::new(format!("road-{}", bid.node.as_str()))?,
            from: landing.clone(),
            to: gate.clone(),
            length_mm: u64::from(bid.km) * 1_000_000,
            distance_basis: DistanceBasis::LocalTangentGround,
            class: RoadClass::AllWeather,
            grade_permille: 0,
            season,
        });
        nodes.push(NodeCell {
            node: gate.clone(),
            cell,
        });
        attach.push(MarketAttach {
            node: bid.node.clone(),
            at: gate,
        });
        market_cells.push((bid.node.clone(), cell));
    }
    Ok(compile_routes(
        &RoadNetwork::new(&roads, &[], &[])?,
        RouteInputs {
            units: &[UNIT],
            access: &[UnitAccess {
                unit: UNIT,
                node: landing,
            }],
            attach: &attach,
            node_cells: &nodes,
            market_cells: &market_cells,
            evidence: RouteEvidence {
                oracle_lane: false,
                transfer_aoa: AoaId(proof("synthetic-roads").source.digest),
            },
        },
    )?)
}

pub(super) struct Quote {
    pub economics: HaulEconomics,
    pub assessment: RouteAssessment,
    pub net: i128,
}

pub(super) fn assess(
    bid: &Bid,
    freight: u32,
    f: &Fixture,
    scope: &AllocationScope,
    season: SeasonMask,
    tables: &RouteTables,
) -> Result<Quote> {
    let length = MeasurandId::new(
        QuantityKind::Length,
        MethodEditionId::new("episode-road-km-v1")?,
        BasisSet::new(),
    )?;
    let km = HaulDenominator::new(
        length.clone(),
        f.units
            .bind_exact(ExactQty::new(1000, 0, MeasUnit(5)), BasisSet::new())?,
    )?;
    let rate = |amount: u32, label: &str| QuantityRate {
        amount: f.money(i128::from(amount)),
        per: scope.per.clone(),
        evidence: proof(label),
    };
    let input = NetbackInputs {
        scope: HaulScope {
            node: bid.node.clone(),
            product: scope.product,
            season,
            per: scope.per.clone(),
            distance_method: length,
            distance_basis: DistanceBasis::LocalTangentGround,
            domain: ValidityBox::new(vec![])?,
            applicability: BoxPoint::new(),
        },
        mill: rate(bid.price, "buyer-bid"),
        // Fixed cut and planting costs already flow through action expenses.
        stumpage: rate(0, "stumpage"),
        logging: rate(0, "logging"),
        handling: rate(0, "handling"),
        margin: rate(0, "margin"),
        legs: vec![HaulLeg {
            kind: HaulLegKind::Loaded,
            rate: rate(freight, "buyer-freight"),
            distance: Some(km),
        }],
    };
    let economics = evaluate_haul(
        &input,
        &f.units,
        &f.bases,
        &f.currencies,
        DEFAULT_WORK_LIMIT,
    )?;
    let assessment = assess_routes(
        &economics,
        tables,
        UNIT,
        season,
        &f.units,
        DEFAULT_WORK_LIMIT,
    )?;
    let [MonthlyHaul::Priced { cost, .. }] = assessment.months() else {
        return Err("expected one priced road in the shift month".into());
    };
    let net = cost
        .remaining_margin()
        .round(
            &Rounding {
                rule: RoundingRule::HalfEven,
                scale: 2,
                site: RoundingSiteId::new("episode.mill-netback")?,
            },
            &f.bases,
            &f.currencies,
            DEFAULT_WORK_LIMIT,
        )?
        .0
        .mantissa;
    if net != i128::from(bid.price) - i128::from(bid.km) * i128::from(freight) {
        return Err("route does not reconcile to whole cents per tonne".into());
    }
    Ok(Quote {
        economics,
        assessment,
        net,
    })
}
