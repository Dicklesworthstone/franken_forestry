//! One shared synthetic star or one verified oracle network for every replay.
//! The truck-day bound deliberately holds the cycle constant across mills.
use super::{Bid, Result, UNIT, proof};
use crate::fixture::market::Fixture;
use crate::oracle_roads::OracleRoads;
use fforest_core::{
    canonical::{Canonical, Value, obj},
    ids::{AoaId, CellId, EdgeId, MethodEditionId, NodeId, RoundingSiteId, TileId, UnitId},
    money::{Rounding, RoundingRule, wide::DEFAULT_WORK_LIMIT},
    time::SeasonMask,
    units::{BasisSet, BoxPoint, ExactQty, MeasUnit, MeasurandId, QuantityKind, ValidityBox},
};
use fforest_landbase::{
    DistanceBasis, MarketAttach, NetworkEdge, NodeCell, RoadClass, RoadNetwork, RouteEvidence,
    RouteInputs, RouteTables, UnitAccess, compile_routes,
};
use fforest_market::woodflow::*;

pub(super) struct Source {
    path: String,
    roads: OracleRoads,
}

impl Source {
    pub(super) fn parse(args: &[String]) -> Option<Self> {
        let [path, root, unit, rest @ ..] = args else {
            return None;
        };
        Some(Self {
            path: path.clone(),
            roads: OracleRoads::parse(root, unit, rest).ok()?,
        })
    }
}

pub(super) struct Network {
    pub unit: UnitId,
    origin: Option<NodeId>,
    basis: DistanceBasis,
    tables: RouteTables,
}

impl Network {
    pub(super) fn load(source: Option<&Source>, bids: &[Bid], season: SeasonMask) -> Result<Self> {
        let Some(source) = source else {
            return Ok(Self {
                unit: UNIT,
                origin: None,
                basis: DistanceBasis::LocalTangentGround,
                tables: compile(bids, season)?,
            });
        };
        let (tables, origin) = source.roads.load(&std::fs::read(&source.path)?)?;
        Ok(Self {
            unit: source.roads.unit,
            origin,
            basis: source.roads.basis,
            tables,
        })
    }

    pub(super) fn binding(&self, source: &Source, month: u8, quotes: &[Quote]) -> Result<Value> {
        let paths = quotes.iter().map(Quote::path).collect::<Result<Vec<_>>>()?;
        Ok(obj([
            ("landbase", source.roads.id.0.to_value()),
            ("unit", self.unit.to_value()),
            (
                "access_node",
                self.origin
                    .as_ref()
                    .map_or(Value::Null, |n| Value::str(n.as_str())),
            ),
            ("month", month.to_value()),
            ("network", self.tables.network_id().to_value()),
            ("route_inputs", self.tables.inputs_id().to_value()),
            ("paths", Value::Array(paths)),
            (
                "scope",
                Value::str(
                    "Sim cut assumed at this unit's access node. Transferred roads confer no access, capacity or dispatch rights. Exact eligibility precedes half-even USD cents per tonne.",
                ),
            ),
        ]))
    }
}

fn compile(bids: &[Bid], season: SeasonMask) -> Result<RouteTables> {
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
            length_mm: u64::from(bid.km.ok_or("missing synthetic distance")?) * 1_000_000,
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
    pub net: Option<i128>,
}

impl Quote {
    // Zero after rounding can mean a loss on a mapped road. Keep the same
    // exact screen as allocate_fixed for alternate funding and timing plans.
    pub(super) fn eligible_price(&self) -> Option<i128> {
        let [MonthlyHaul::Priced { cost, .. }] = self.assessment.months() else {
            return None;
        };
        self.net.filter(|_| {
            cost.reach() == EconomicReach::WithinRadius
                && !cost.remaining_margin().fraction().is_negative()
        })
    }

    pub(super) fn invoice(&self, tonnes: i128) -> Result<i128> {
        if tonnes == 0 {
            return Ok(0);
        }
        let price = self.eligible_price().ok_or("load on an ineligible route")?;
        Ok(tonnes.checked_mul(price).ok_or("invoice overflow")?)
    }

    fn path(&self) -> Result<Value> {
        let mut row = vec![
            ("mill", self.assessment.node().to_value()),
            ("route", self.assessment.digest()?.to_value()),
            ("eligible", Value::Bool(self.eligible_price().is_some())),
        ];
        match self.assessment.months() {
            [
                MonthlyHaul::Priced {
                    route,
                    provenance,
                    cost,
                    ..
                },
            ] => row.extend([
                ("distance_mm", route.distance.mantissa.to_value()),
                ("basis", Value::str(format!("{:?}", route.distance_basis))),
                ("edges", provenance.edges.to_value()),
                ("off_property_mm", provenance.off_property_mm.to_value()),
                ("route_evidence", provenance.evidence.to_value()),
                ("reach", Value::str(format!("{:?}", cost.reach()))),
            ]),
            [MonthlyHaul::Gap { gap, .. }] => {
                row.push(("gap", Value::str(format!("{:?}", gap.reason))))
            }
            _ => return Err("missing shift route".into()),
        }
        Ok(obj(row))
    }
}

pub(super) fn assess(
    bid: &Bid,
    freight: u32,
    f: &Fixture,
    scope: &AllocationScope,
    season: SeasonMask,
    network: &Network,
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
            distance_basis: network.basis,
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
        &network.tables,
        network.unit,
        season,
        &f.units,
        DEFAULT_WORK_LIMIT,
    )?;
    let net = match assessment.months() {
        [MonthlyHaul::Gap { .. }] if bid.km.is_none() => None,
        [MonthlyHaul::Priced { cost, .. }] => Some(
            cost.remaining_margin()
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
                .mantissa,
        ),
        _ => return Err("unit or buyer outside the route roster".into()),
    };
    if let Some(km) = bid.km
        && net != Some(i128::from(bid.price) - i128::from(km) * i128::from(freight))
    {
        return Err("route does not reconcile to whole cents per tonne".into());
    }
    Ok(Quote {
        economics,
        assessment,
        net,
    })
}
