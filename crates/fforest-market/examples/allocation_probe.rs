//! Synthetic fixed-price allocation joined to a real monthly road compilation.
//! Fixture values are supplied scenarios, not forestry defaults or dispatch grants.
use fforest_core::{
    ids::{
        AoaId, CellId, Digest32, EdgeId, EvidenceRef, MarketNodeId, MethodEditionId, NodeId,
        NodeRef, RoundingSiteId, TileId, UnitId,
    },
    money::{
        FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis, MoneyBasisBook, MoneyBasisId,
        PriceLevel, Rounding, RoundingRule, TaxBasis,
        wide::{DEFAULT_WORK_LIMIT, WideFrac},
    },
    time::{CivilDate, ForestTime, SeasonMask},
    units::{
        BasisSet, BasisTag, BoxPoint, EvidenceClass, ExactQty, MeasUnit, MeasurandId, MeasuredQty,
        QuantityKind, UnitRegistry, ValidityBox,
    },
};
use fforest_landbase::{
    DistanceBasis, MarketAttach, NetworkEdge, NodeCell, RoadClass, RoadNetwork, RouteEvidence,
    RouteInputs, RouteTables, UnitAccess, compile_routes,
};
use fforest_market::woodflow::*;

pub fn date(month: u8, day: u8) -> CivilDate {
    CivilDate::new(2026, month, day).unwrap()
}
pub fn midnight(month: u8, day: u8) -> ForestTime {
    ForestTime::from_civil(date(month, day), 0).unwrap()
}
pub fn source(label: &str) -> HaulEvidence {
    HaulEvidence {
        source: EvidenceRef {
            digest: Digest32::derive("allocation-probe", label.as_bytes()),
        },
        class: EvidenceClass::Assumed,
    }
}
pub struct Scenario {
    pub registry: UnitRegistry,
    pub bases: MoneyBasisBook,
    pub basis: MoneyBasisId,
    pub currencies: FaUnitScales,
    pub usd: FaUnitRef,
    pub mass: MeasurandId,
    pub length: MeasurandId,
    pub scope: AllocationScope,
    pub stocks: Vec<AllocationStock>,
    pub outlets: Vec<OutletHeadroom>,
    pub tables: RouteTables,
    pub pairs: Vec<(HaulEconomics, RouteAssessment)>,
}
impl Scenario {
    pub fn new() -> Self {
        Self::with_road(1_609_344, SeasonMask(0x0fff))
    }
    pub fn with_road(distance_mm: u64, season: SeasonMask) -> Self {
        let registry = UnitRegistry::embedded().unwrap();
        let usd = FaUnitRef {
            code: "USD".into(),
            version: 0,
        };
        let currencies = FaUnitScales::from_rows([
            (usd.clone(), 2),
            (
                FaUnitRef {
                    code: "CAD".into(),
                    version: 0,
                },
                2,
            ),
            (
                FaUnitRef {
                    code: "USD".into(),
                    version: 1,
                },
                2,
            ),
        ])
        .unwrap();
        let mut bases = MoneyBasisBook::default();
        let basis = bases
            .intern(MoneyBasis {
                level: PriceLevel::Nominal,
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            })
            .unwrap();
        let mass = MeasurandId::new(
            QuantityKind::Mass,
            MethodEditionId::new("probe-green-mass-v1").unwrap(),
            [BasisTag::Green].into_iter().collect(),
        )
        .unwrap();
        let length = MeasurandId::new(
            QuantityKind::Length,
            MethodEditionId::new("probe-road-distance-v1").unwrap(),
            BasisSet::new(),
        )
        .unwrap();
        let per = HaulDenominator::new(
            mass.clone(),
            registry
                .bind_exact(ExactQty::new(1, 0, MeasUnit(3)), mass.bases.clone())
                .unwrap(),
        )
        .unwrap();
        let scope = AllocationScope {
            product: Digest32::derive("allocation-probe", b"explicit-green-product"),
            period: AllocationPeriod::new(date(6, 1), date(7, 1)).unwrap(),
            as_of: midnight(6, 1),
            per,
            quantity_rounding: Rounding {
                rule: RoundingRule::HalfEven,
                scale: 2,
                site: RoundingSiteId::new("allocation-probe.headroom").unwrap(),
            },
        };
        let origin = NodeId::new("landing").unwrap();
        let cell = |col| CellId {
            tile: TileId { y: 0, x: 0 },
            row: 0,
            col,
        };
        let mut nodes = vec![NodeCell {
            node: origin.clone(),
            cell: cell(0),
        }];
        let mut roads = Vec::new();
        let mut attach = Vec::new();
        let mut market_cells = Vec::new();
        for (i, name) in ["A", "B", "C"].iter().enumerate() {
            let gate = NodeId::new(format!("gate-{name}")).unwrap();
            let market = MarketNodeId::new(*name).unwrap();
            roads.push(NetworkEdge {
                id: EdgeId::new(format!("road-{name}")).unwrap(),
                from: origin.clone(),
                to: gate.clone(),
                length_mm: distance_mm,
                distance_basis: DistanceBasis::LocalTangentGround,
                class: RoadClass::AllWeather,
                grade_permille: 0,
                season,
            });
            nodes.push(NodeCell {
                node: gate.clone(),
                cell: cell(i as u16 + 1),
            });
            attach.push(MarketAttach {
                node: market.clone(),
                at: gate,
            });
            market_cells.push((market, cell(i as u16 + 1)));
        }
        let units = [UnitId(1), UnitId(2), UnitId(3)];
        let access: Vec<_> = units
            .iter()
            .map(|unit| UnitAccess {
                unit: *unit,
                node: origin.clone(),
            })
            .collect();
        let tables = compile_routes(
            &RoadNetwork::new(&roads, &[], &[]).unwrap(),
            RouteInputs {
                units: &units,
                access: &access,
                attach: &attach,
                node_cells: &nodes,
                market_cells: &market_cells,
                evidence: RouteEvidence {
                    oracle_lane: false,
                    transfer_aoa: AoaId(Digest32::derive("allocation-probe", b"synthetic-network")),
                },
            },
        )
        .unwrap();
        let mut result = Self {
            registry,
            bases,
            basis,
            currencies,
            usd,
            mass,
            length,
            scope,
            stocks: Vec::new(),
            outlets: Vec::new(),
            tables,
            pairs: Vec::new(),
        };
        result.stocks.push(result.cut(1, 1000));
        result.outlets = vec![
            result.outlet("A", 600),
            result.outlet("B", 300),
            result.outlet("C", 1000),
        ];
        result.outlets[0].running_shifts = 2;
        result.outlets[0].adjustments.push(OutletAdjustment {
            available_at: midnight(5, 30),
            effect: OutletEffect::Curtailment {
                start: date(6, 21),
                end_exclusive: date(7, 1),
                shifts: 1,
            },
            evidence: source("A-half-shifts-last-ten-days"),
        });
        result.outlets[1].adjustments.push(OutletAdjustment {
            available_at: midnight(5, 30),
            effect: OutletEffect::Closure { from: date(6, 11) },
            evidence: source("B-close-day-eleven"),
        });
        result.pairs = [("A", 1300), ("B", 1000), ("C", 0)]
            .into_iter()
            .map(|(node, price)| result.pair(1, result.input(node, price, 1)))
            .collect();
        result
    }
    pub fn quantity(&self, value: i128) -> MeasuredQty {
        self.fraction(WideFrac::integer(value))
    }
    pub fn fraction(&self, value: WideFrac) -> MeasuredQty {
        MeasuredQty::from_fraction(value, MeasUnit(3), self.mass.clone(), &self.registry).unwrap()
    }
    pub fn cut(&self, unit: u32, value: i128) -> AllocationStock {
        AllocationStock::RealizedCut {
            unit: UnitId(unit),
            landing: NodeRef::new("landing").unwrap(),
            cut_at: midnight(5, 31),
            available_at: midnight(5, 31),
            quantity: self.quantity(value),
            evidence: source("realized-cut"),
        }
    }
    pub fn outlet(&self, node: &str, value: i128) -> OutletHeadroom {
        OutletHeadroom {
            node: MarketNodeId::new(node).unwrap(),
            product: self.scope.product,
            period: self.scope.period,
            quantity: self.quantity(value),
            running_shifts: 1,
            adjustments: Vec::new(),
            evidence: source(&format!("{node}-supplied-period-feed")),
        }
    }
    pub fn input(&self, node: &str, price: i128, per: i128) -> NetbackInputs {
        let denominator = HaulDenominator::new(
            self.mass.clone(),
            self.registry
                .bind_exact(ExactQty::new(per, 0, MeasUnit(3)), self.mass.bases.clone())
                .unwrap(),
        )
        .unwrap();
        let rate = |cents, label| QuantityRate {
            amount: Money::from_minor_units(
                cents,
                self.usd.clone(),
                self.basis,
                &self.bases,
                &self.currencies,
            )
            .unwrap(),
            per: denominator.clone(),
            evidence: source(label),
        };
        NetbackInputs {
            scope: HaulScope {
                node: MarketNodeId::new(node).unwrap(),
                product: self.scope.product,
                season: SeasonMask(0x0fff),
                per: denominator.clone(),
                distance_method: self.length.clone(),
                distance_basis: DistanceBasis::LocalTangentGround,
                domain: ValidityBox::new(vec![]).unwrap(),
                applicability: BoxPoint::new(),
            },
            mill: rate(price, "mill-price"),
            stumpage: rate(0, "stumpage"),
            logging: rate(0, "logging"),
            handling: rate(0, "handling"),
            margin: rate(0, "required-margin"),
            legs: vec![HaulLeg {
                kind: HaulLegKind::Loaded,
                rate: rate(100 * per, "one-dollar-per-ton-mile"),
                distance: Some(
                    HaulDenominator::new(
                        self.length.clone(),
                        self.registry
                            .bind_exact(ExactQty::new(1_609_344, 3, MeasUnit(5)), BasisSet::new())
                            .unwrap(),
                    )
                    .unwrap(),
                ),
            }],
        }
    }
    pub fn pair(&self, unit: u32, input: NetbackInputs) -> (HaulEconomics, RouteAssessment) {
        let economics = evaluate_haul(
            &input,
            &self.registry,
            &self.bases,
            &self.currencies,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        let assessment = assess_routes(
            &economics,
            &self.tables,
            UnitId(unit),
            SeasonMask(0x0fff),
            &self.registry,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        (economics, assessment)
    }
    pub fn allocate(&self) -> Result<AllocationReport, HaulError> {
        self.allocate_with_budget(DEFAULT_WORK_LIMIT)
    }
    pub fn allocate_with_budget(&self, work: u64) -> Result<AllocationReport, HaulError> {
        let routes: Vec<_> = self
            .pairs
            .iter()
            .map(|(economics, assessment)| AllocationRoute {
                economics,
                assessment,
            })
            .collect();
        allocate_fixed(
            &AllocationRequest {
                scope: &self.scope,
                stocks: &self.stocks,
                outlets: &self.outlets,
                routes: &routes,
            },
            &self.registry,
            &self.bases,
            &self.currencies,
            work,
        )
    }
}

impl Default for Scenario {
    fn default() -> Self {
        Self::new()
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let scenario = Scenario::new();
    let report = scenario.allocate()?;
    println!(
        "Supplied scenario: June 2026; USD per green short ton; actual one-mile monthly graph routes."
    );
    println!(
        "Known capacity adjustments: A runs half shifts for the last ten days; B closes on day 11."
    );
    for headroom in report.headrooms() {
        println!(
            "outlet={}; headroom={}/100 ton; allocated={}/100 ton; remaining={}/100 ton",
            headroom.node.as_str(),
            headroom.rounded_headroom.value().mantissa,
            headroom.allocated.value().mantissa,
            headroom.remaining.value().mantissa
        );
    }
    assert_eq!(report.total_cut().value().mantissa, 100_000);
    assert_eq!(report.total_allocated().value().mantissa, 60_000);
    assert_eq!(report.total_stranded().value().mantissa, 40_000);
    println!("1,000 ton realized cut = A 500 + B 100 + C 0 + 400 stranded at the landing.");
    println!(
        "C has negative exact netback and cannot receive stock; deferred standing is separate."
    );
    println!(
        "Diagnostic only: {:?}; no custody, outlet acceptance or dispatch authority.",
        report.certification()
    );
    println!("allocation result: {}", report.digest()?);
    Ok(())
}
