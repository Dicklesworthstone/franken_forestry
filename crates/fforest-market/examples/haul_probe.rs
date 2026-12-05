//! Supplied synthetic prices joined to real monthly graph compilation.
//! Neither fixture prices nor graph facts establish lawful access or booking.
use fforest_core::{
    ids::{
        AoaId, CellId, CodeClassId, CodeId, Digest32, EdgeId, EvidenceRef, MarketNodeId,
        MethodEditionId, NodeId, RoundingSiteId, TileId, UnitId,
    },
    money::{
        FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis, MoneyBasisBook, PriceLevel,
        Rounding, RoundingRule, TaxBasis, wide::DEFAULT_WORK_LIMIT,
    },
    time::SeasonMask,
    units::{
        AxisBound, AxisKey, AxisValue, BasisSet, BasisTag, BoxPoint, EvidenceClass, ExactQty,
        MeasUnit, MeasurandId, QuantityKind, Ratio, UnitRegistry, ValidityBox,
    },
};
use fforest_landbase::{
    DistanceBasis, MarketAttach, NetworkEdge, NodeCell, RoadClass, RoadNetwork, RouteEvidence,
    RouteInputs, UnitAccess, compile_routes,
};
use fforest_market::{
    market::{MarketContext, SystemKind},
    woodflow::{
        logging::{LoggingCostInputs, LoggingSystemCard, MachineKind, MachineRate, system_rate},
        *,
    },
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let registry = UnitRegistry::embedded()?;
    let usd = FaUnitRef {
        code: "USD".into(),
        version: 0,
    };
    let currencies = FaUnitScales::from_rows([(usd.clone(), 2)])?;
    let mut bases = MoneyBasisBook::default();
    let basis = bases.intern(MoneyBasis {
        level: PriceLevel::Nominal,
        tax: TaxBasis::PreTax,
        financing: Financing::Unlevered,
    })?;
    let mass = MeasurandId::new(
        QuantityKind::Mass,
        MethodEditionId::new("probe-green-mass-v1")?,
        [BasisTag::Green].into_iter().collect(),
    )?;
    let length = MeasurandId::new(
        QuantityKind::Length,
        MethodEditionId::new("probe-road-distance-v1")?,
        BasisSet::new(),
    )?;
    let ton = HaulDenominator::new(
        mass.clone(),
        registry.bind_exact(ExactQty::new(1, 0, MeasUnit(3)), mass.bases.clone())?,
    )?;
    let mile = HaulDenominator::new(
        length.clone(),
        registry.bind_exact(ExactQty::new(1_609_344, 3, MeasUnit(5)), BasisSet::new())?,
    )?;
    let rate = |cents, name: &str| -> Result<QuantityRate, Box<dyn std::error::Error>> {
        Ok(QuantityRate {
            amount: Money::from_minor_units(cents, usd.clone(), basis, &bases, &currencies)?,
            per: ton.clone(),
            evidence: HaulEvidence {
                source: EvidenceRef {
                    digest: Digest32::derive("haul-probe", name.as_bytes()),
                },
                class: EvidenceClass::Assumed,
            },
        })
    };
    let market = MarketNodeId::new("mill-a")?;
    let input = NetbackInputs {
        scope: HaulScope {
            node: market.clone(),
            product: Digest32::derive("haul-probe", b"supplied-sawlog-spec"),
            season: SeasonMask(0x0fff),
            per: ton.clone(),
            distance_method: length,
            distance_basis: DistanceBasis::LocalTangentGround,
            domain: ValidityBox::new(vec![])?,
            applicability: BoxPoint::new(),
        },
        mill: rate(4000, "mill-price")?,
        stumpage: rate(1500, "stumpage")?,
        logging: rate(1000, "logging")?,
        handling: rate(100, "handling")?,
        margin: rate(100, "required-margin")?,
        legs: [
            (HaulLegKind::Loaded, 20, Some(mile.clone())),
            (HaulLegKind::EmptyReturn, 4, Some(mile.clone())),
            (HaulLegKind::Backhaul, 2, Some(mile)),
            (HaulLegKind::LoadDelay, 100, None),
            (HaulLegKind::Queue, 50, None),
            (HaulLegKind::Unload, 50, None),
        ]
        .into_iter()
        .map(|(kind, cents, distance)| {
            Ok(HaulLeg {
                kind,
                rate: rate(cents, &format!("{kind:?}"))?,
                distance,
            })
        })
        .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?,
    };
    let economics = evaluate_haul(&input, &registry, &bases, &currencies, DEFAULT_WORK_LIMIT)?;
    assert_eq!(economics.radius_mm().unwrap().value().mantissa, 80_467_200);

    let origin = NodeId::new("landing")?;
    let gate = NodeId::new("gate")?;
    let road = |id: &str, miles: u64, season, class| NetworkEdge {
        id: EdgeId::new(id).unwrap(),
        from: origin.clone(),
        to: gate.clone(),
        length_mm: miles * 1_609_344,
        distance_basis: DistanceBasis::LocalTangentGround,
        class,
        grade_permille: 0,
        season: SeasonMask(season),
    };
    let mut roads = vec![
        road("summer-short", 30, 0x003f, RoadClass::DryWeather),
        road("all-year-long", 60, 0x0fff, RoadClass::AllWeather),
    ];
    let nodes = [
        NodeCell {
            node: origin.clone(),
            cell: CellId {
                tile: TileId { y: 0, x: 0 },
                row: 0,
                col: 0,
            },
        },
        NodeCell {
            node: gate.clone(),
            cell: CellId {
                tile: TileId { y: 0, x: 0 },
                row: 0,
                col: 1,
            },
        },
    ];
    let compile = |roads: &[NetworkEdge]| {
        compile_routes(
            &RoadNetwork::new(roads, &[], &[EdgeId::new("all-year-long").unwrap()])?,
            RouteInputs {
                units: &[UnitId(1)],
                access: &[UnitAccess {
                    unit: UnitId(1),
                    node: origin.clone(),
                }],
                attach: &[MarketAttach {
                    node: market.clone(),
                    at: gate.clone(),
                }],
                node_cells: &nodes,
                market_cells: &[(market.clone(), nodes[1].cell)],
                evidence: RouteEvidence {
                    oracle_lane: false,
                    transfer_aoa: AoaId(Digest32::derive("haul-probe", b"synthetic-route-domain")),
                },
            },
        )
    };
    let tables = compile(&roads)?;
    let report = assess_routes(
        &economics,
        &tables,
        UnitId(1),
        SeasonMask(0x0fff),
        &registry,
        DEFAULT_WORK_LIMIT,
    )?;
    assert_eq!(report.feasible_months(), SeasonMask(0x003f));
    let rounding = Rounding {
        rule: RoundingRule::HalfEven,
        scale: 2,
        site: RoundingSiteId::new("haul-probe.cents")?,
    };
    println!("Synthetic supplied-input example; USD per green short ton, not booking authority.");
    println!("Economic radius: 50 road miles = 80,467,200 mm; all six freight legs retained.");
    for index in [0, 6] {
        let MonthlyHaul::Priced {
            month, route, cost, ..
        } = &report.months()[index]
        else {
            panic!("fixture route")
        };
        let freight = cost
            .freight()
            .round(&rounding, &bases, &currencies, DEFAULT_WORK_LIMIT)?
            .0
            .mantissa;
        let margin = cost
            .remaining_margin()
            .round(&rounding, &bases, &currencies, DEFAULT_WORK_LIMIT)?
            .0
            .mantissa;
        println!(
            "month={month}; distance={} mm; freight={freight} cents/ton; remaining={margin} cents/ton; {:?}",
            route.distance.mantissa,
            cost.reach()
        );
        assert_eq!(
            (freight, margin),
            if index == 0 { (860, 440) } else { (1520, -220) }
        );
    }
    roads[1].class = RoadClass::Closed;
    let closed = assess_routes(
        &economics,
        &compile(&roads)?,
        UnitId(1),
        SeasonMask(0x0fff),
        &registry,
        DEFAULT_WORK_LIMIT,
    )?;
    assert!(matches!(&closed.months()[6], MonthlyHaul::Gap { .. }));
    println!(
        "Closing the winter alternative preserves a typed route gap; it supplies no zero-distance haul."
    );
    println!("economic inputs: {}", economics.inputs());
    println!("seasonal route assessment: {}", report.digest()?);
    println!("closed-road assessment: {}", closed.digest()?);
    // Compare the same network and prices with a machine-built logging cost.
    let region = AxisKey::Code(CodeClassId::new("region")?);
    let south = CodeId::new("south")?;
    let context = MarketContext {
        quantities: &registry,
        money_bases: &bases,
        currency_units: &currencies,
    };
    let amount = |cents| Money::from_minor_units(cents, usd.clone(), basis, &bases, &currencies);
    let card = LoggingSystemCard {
        kind: SystemKind::FellerBuncherSkidder,
        domain: ValidityBox::new(vec![(
            region.clone(),
            AxisBound::Codes([south.clone()].into_iter().collect()),
        )])?,
        per: ton.clone(),
        machines: vec![MachineRate {
            machine: MachineKind::FellerBuncher,
            ownership_per_smh: amount(6000)?,
            repair_per_smh: amount(1500)?,
            fuel_us_gallons_per_smh: Ratio::new(5, 1)?,
            crew_hours_per_smh: Ratio::ONE,
            output_per_productive_hour: Ratio::new(25, 1)?,
            utilization: Ratio::new(4, 5)?,
            evidence: rate(0, "machine-rate-scenario")?.evidence,
        }],
    };
    let prices = LoggingCostInputs {
        diesel_per_us_gallon: amount(400)?,
        wage_per_crew_hour: amount(2500)?,
        fringe_share: Ratio::new(2, 5)?,
        evidence: rate(0, "diesel-and-wage-scenario")?.evidence,
    };
    let mut alternative = input;
    alternative
        .scope
        .applicability
        .insert(region, AxisValue::Code(south));
    let cost = system_rate(
        &card,
        &prices,
        &alternative.scope.applicability,
        &context,
        DEFAULT_WORK_LIMIT,
    )?;
    alternative.logging = cost.haul_rate(&context, DEFAULT_WORK_LIMIT)?.0;
    let alternate_haul = evaluate_haul(
        &alternative,
        &registry,
        &bases,
        &currencies,
        DEFAULT_WORK_LIMIT,
    )?;
    let alternate_report = assess_routes(
        &alternate_haul,
        &tables,
        UnitId(1),
        SeasonMask(0x0fff),
        &registry,
        DEFAULT_WORK_LIMIT,
    )?;
    assert_eq!(alternative.logging.amount.mantissa, 650);
    assert_eq!(alternate_report.feasible_months(), SeasonMask(0x0fff));
    let MonthlyHaul::Priced { cost: winter, .. } = &alternate_report.months()[6] else {
        panic!("fixture winter route");
    };
    let winter_margin = winter
        .remaining_margin()
        .round(&rounding, &bases, &currencies, DEFAULT_WORK_LIMIT)?
        .0;
    assert_eq!(winter_margin.mantissa, 130);
    println!(
        "At $6.50/ton logging cost, the 60-mile winter route clears the required margin by $1.30/ton."
    );
    // The now-economic winter route still needs crew time on this ownership.
    use fforest_core::{
        ids::{ContractorId, OwnershipId, ReservationId},
        time::{ForestTime, TimeInterval},
    };
    use fforest_market::woodflow::crew::{
        BookingTable, CrewAvailability, CrewBooking, CrewWindow, Solvency, crew_capacity,
    };
    let contractor = ContractorId::new("probe-crew")?;
    let window = TimeInterval::new(
        ForestTime::EPOCH,
        ForestTime::EPOCH.checked_add_days(1).unwrap(),
    )?;
    let world = Digest32::derive("haul-probe", b"winter-crew-scenario");
    let booking = CrewBooking {
        id: ReservationId::new("west-booking")?,
        contractor: contractor.clone(),
        ownership: OwnershipId::new("west")?,
        window,
        hours: Ratio::new(5, 1)?,
    };
    let request = CrewWindow {
        world,
        contractor,
        ownership: OwnershipId::new("east")?,
        window,
        gross_hours: Ratio::new(8, 1)?,
        solvency: Solvency::Active,
        commitments: [booking.id.clone()].into_iter().collect(),
        evidence: HaulEvidence {
            source: EvidenceRef {
                digest: Digest32::derive("haul-probe", b"crew-schedule"),
            },
            class: EvidenceClass::Assumed,
        },
    };
    let table = BookingTable {
        world,
        bookings: vec![booking],
        evidence: HaulEvidence {
            source: EvidenceRef {
                digest: Digest32::derive("haul-probe", b"regional-bookings"),
            },
            class: EvidenceClass::Assumed,
        },
    };
    let capacity = crew_capacity(&request, &table, &cost, DEFAULT_WORK_LIMIT)?;
    let CrewAvailability::Available {
        max_output: Some(maximum),
        ..
    } = capacity.availability()
    else {
        panic!("fixture requires positive crew capacity")
    };
    assert_eq!(maximum, &fforest_core::money::wide::WideFrac::integer(60));
    println!(
        "With five of eight crew-hours reserved on the west property, the east property can cut at most 60 green short tons."
    );
    Ok(())
}
