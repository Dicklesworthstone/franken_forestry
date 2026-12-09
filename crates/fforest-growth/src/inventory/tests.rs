use super::*;
use fforest_core::ids::{MethodEditionId, RegionId, TenantId};
use fforest_core::money::wide::{WideInt, WorkBudget};
use fforest_core::time::{CivilDate, DayOfYear};
use fforest_core::units::{BasisSet, BasisTag, ExactQty, MeasUnit, MeasurandId, Ratio};

fn digest(value: u64) -> Digest32 {
    let mut bytes = [0; 32];
    bytes[..8].copy_from_slice(&value.to_le_bytes());
    Digest32(bytes)
}
fn context() -> InventoryContext {
    InventoryContext {
        world: WorldKind::Shadow {
            tenant: TenantId::new("inventory-fixture").unwrap(),
        },
        landbase: LandbaseId(digest(1)),
        calendar: GrowthCalendar::new(
            DayOfYear::new(1, 1).unwrap(),
            RegionId::new("gulf-south").unwrap(),
        )
        .unwrap(),
    }
}
fn cell(stand: &str, age: u8, product: ProductClass) -> AgeProductCell {
    AgeProductCell::new(StandId::new(stand).unwrap(), age, product).unwrap()
}
fn measurand() -> MeasurandId {
    MeasurandId::new(
        QuantityKind::Volume,
        MethodEditionId::new("inventory.cubic.v1").unwrap(),
        [BasisTag::Solid].into_iter().collect(),
    )
    .unwrap()
}
fn q(registry: &UnitRegistry, value: i128) -> MeasuredQty {
    MeasuredQty::from_fraction(
        WideFrac::integer(value),
        MeasUnit(11),
        measurand(),
        registry,
    )
    .unwrap()
}
fn fraction(registry: &UnitRegistry, num: i64, den: u64) -> MeasuredQty {
    MeasuredQty::from_ratio(
        Ratio::from_parts(num, den).unwrap(),
        MeasUnit(11),
        measurand(),
        registry,
    )
    .unwrap()
}
fn amount(quantity: &MeasuredQty, expected: i128) {
    assert_eq!(quantity.fraction(), &WideFrac::integer(expected));
}

#[test]
fn extensive_inventory_requires_a_positive_physical_unit_definition() {
    for factor in ["", "si = \"0/1\"", "si = \"-1/1\""] {
        let source = format!(
            "{}\n[[unit]]\nid = 100\ndimension = \"Volume\"\n{factor}\nbases = [\"Solid\"]\n",
            include_str!("../../../../registries/units.toml"),
        );
        let admitted = UnitRegistry::parse(source.as_bytes());
        if !factor.is_empty() {
            // Nonpositive definitions are already refused at registry admission.
            assert!(admitted.is_err());
            continue;
        }
        let registry = admitted.unwrap();
        let quantity =
            MeasuredQty::from_fraction(WideFrac::integer(1), MeasUnit(100), measurand(), &registry)
                .unwrap();
        let stocks = [InventoryStock {
            cell: cell("north", 4, ProductClass::Pulpwood),
            quantity,
        }];
        assert!(matches!(
            InventoryState::new(
                context(),
                ForestTime::EPOCH,
                &stocks,
                &registry,
                InventoryLimits::default()
            ),
            Err(InventoryError::UnsupportedQuantity(QuantityKind::Volume))
        ));
    }
}

struct Fixture {
    registry: UnitRegistry,
    state: InventoryState,
    batch: InventoryBatch,
}
impl Fixture {
    fn new(stocks: &[(&str, u8, ProductClass, i128)]) -> Self {
        let registry = UnitRegistry::embedded().unwrap();
        Self::with_registry(stocks, registry)
    }
    fn with_registry(stocks: &[(&str, u8, ProductClass, i128)], registry: UnitRegistry) -> Self {
        let context = context();
        let initial: Vec<_> = stocks
            .iter()
            .map(|(stand, age, product, value)| InventoryStock {
                cell: cell(stand, *age, *product),
                quantity: q(&registry, *value),
            })
            .collect();
        let state = InventoryState::new(
            context.clone(),
            ForestTime::EPOCH,
            &initial,
            &registry,
            InventoryLimits::default(),
        )
        .unwrap();
        let batch = InventoryBatch {
            period: InventoryPeriod::new(
                context.calendar.clone(),
                ForestTime::EPOCH,
                ForestTime::from_micros(100),
            )
            .unwrap(),
            context,
            cells: initial
                .into_iter()
                .map(|entry| CellChange {
                    cell: entry.cell,
                    growth: q(&registry, 0),
                    mortality: q(&registry, 0),
                    remeasurement: None,
                    closing: entry.quantity,
                })
                .collect(),
            harvest: vec![],
            reclassifications: vec![],
        };
        Self {
            registry,
            state,
            batch,
        }
    }
    fn single() -> Self {
        Self::new(&[("north", 4, ProductClass::Pulpwood, 100)])
    }
    fn booking(&self, id: u64, value: i128) -> HarvestBooking {
        HarvestBooking {
            id: digest(id),
            cell: self.batch.cells[0].cell.clone(),
            at: ForestTime::from_micros(20),
            quantity: q(&self.registry, value),
            source: digest(900),
            supersedes: None,
        }
    }
    fn run(&self) -> Result<InventoryTransition, InventoryError> {
        advance_inventory(
            &self.state,
            &self.batch,
            &self.registry,
            InventoryLimits::default(),
            &mut WorkBudget::default(),
        )
    }
}

fn assert_711(result: Result<InventoryTransition, InventoryError>) {
    let error = result.unwrap_err();
    assert_eq!(
        error.refusal().unwrap().code(),
        RefusalCode(711),
        "{error:?}"
    );
    assert_eq!(error.refusal().unwrap().exit().0, 3);
}

#[test]
fn independently_derived_multicell_rollforward_and_drain_by_age_product() {
    let mut f = Fixture::new(&[
        ("north", 4, ProductClass::Pulpwood, 100),
        ("north", 5, ProductClass::Sawlog, 40),
        ("south", 4, ProductClass::Pulpwood, 10),
    ]);
    // North pulp: 100 + 12 - 3 - 20 - 2 - 10 = 77.
    f.batch.cells[0].growth = q(&f.registry, 12);
    f.batch.cells[0].mortality = q(&f.registry, 3);
    f.batch.cells[0].remeasurement = Some(Remeasurement {
        at: ForestTime::from_micros(30),
        quantity: q(&f.registry, -2),
        source: digest(40),
    });
    f.batch.cells[0].closing = q(&f.registry, 77);
    // North sawlog: 40 + 5 - 1 + 10 = 54.
    f.batch.cells[1].growth = q(&f.registry, 5);
    f.batch.cells[1].mortality = q(&f.registry, 1);
    f.batch.cells[1].closing = q(&f.registry, 54);
    f.batch.harvest.push(f.booking(1, 20));
    f.batch.reclassifications.push(Reclassification {
        id: digest(3),
        from: f.batch.cells[0].cell.clone(),
        to: f.batch.cells[1].cell.clone(),
        at: ForestTime::from_micros(50),
        quantity: q(&f.registry, 10),
        source: digest(41),
    });
    let result = f.run().unwrap();
    assert_eq!(result.rows().len(), 3);
    amount(&result.rows()[0].closing, 77);
    amount(&result.rows()[1].closing, 54);
    amount(&result.rows()[0].reclass_out, 10);
    amount(&result.rows()[1].reclass_in, 10);
    amount(&result.rows()[0].remeasurement, -2);
    let drain = result.drain_by_age_product();
    assert_eq!(drain.len(), 3);
    amount(&drain[0].total_drain, 20);
    amount(&drain[0].mortality, 3);
    assert_eq!(
        drain[0].growth_to_drain,
        GrowthToDrain::Ratio(WideFrac::from_ratio(Ratio::from_parts(3, 5).unwrap()))
    );
    assert_eq!(drain[1].growth_to_drain, GrowthToDrain::NoDrain);
    amount(&drain[1].mortality, 1);
    assert_eq!(drain[2].growth_to_drain, GrowthToDrain::NoDrain);
    assert_eq!(drain[0].cell.age_years(), (20, 25));
    assert_eq!(result.next_state().at(), ForestTime::from_micros(100));
}

#[test]
fn exact_fractional_quantities_reconcile_without_decimal_rounding() {
    let mut f = Fixture::single();
    let key = f.batch.cells[0].cell.clone();
    f.state = InventoryState::new(
        f.state.context().clone(),
        f.state.at(),
        &[InventoryStock {
            cell: key,
            quantity: fraction(&f.registry, 1, 3),
        }],
        &f.registry,
        InventoryLimits::default(),
    )
    .unwrap();
    f.batch.cells[0].growth = fraction(&f.registry, 1, 3);
    f.batch.cells[0].closing = fraction(&f.registry, 2, 3);
    let result = f.run().unwrap();
    assert_eq!(
        result.rows()[0].closing.fraction(),
        fraction(&f.registry, 2, 3).fraction()
    );
    f.batch.cells[0].closing = fraction(&f.registry, 667, 1000);
    assert_711(f.run());
}

#[test]
fn unbooked_harvest_mortality_and_reclassification_refuse() {
    let mut f = Fixture::single();
    f.batch.cells[0].closing = q(&f.registry, 80);
    assert_711(f.run()); // Unbooked harvest of 20.
    f.batch.cells[0].closing = q(&f.registry, 95);
    assert_711(f.run()); // Unbooked mortality of 5.
    let mut f = Fixture::new(&[
        ("north", 4, ProductClass::Pulpwood, 100),
        ("north", 5, ProductClass::Sawlog, 0),
    ]);
    f.batch.cells[0].closing = q(&f.registry, 90);
    f.batch.cells[1].closing = q(&f.registry, 10);
    assert_711(f.run()); // Total unchanged, but the unbooked transfer still fails.
}

#[test]
fn duplicate_ids_are_errors_and_distinct_double_bookings_are_counted() {
    let mut f = Fixture::single();
    f.batch.cells[0].closing = q(&f.registry, 80);
    f.batch.harvest.push(f.booking(1, 20));
    assert!(f.run().is_ok());
    f.batch.harvest.push(f.batch.harvest[0].clone());
    assert_711(f.run()); // No silent deduplication.
    f.batch.harvest[1].id = digest(2);
    assert_711(f.run()); // Both distinct records count despite a shared source.
    f.batch.cells[0].closing = q(&f.registry, 60);
    amount(&f.run().unwrap().rows()[0].harvest, 40);
}

#[test]
fn one_source_may_allocate_distinct_bookings_to_multiple_cells() {
    let mut f = Fixture::new(&[
        ("north", 4, ProductClass::Pulpwood, 100),
        ("north", 4, ProductClass::Sawlog, 100),
    ]);
    let first = f.booking(1, 10);
    let mut second = f.booking(2, 20);
    second.cell = f.batch.cells[1].cell.clone();
    f.batch.harvest = vec![first, second];
    f.batch.cells[0].closing = q(&f.registry, 90);
    f.batch.cells[1].closing = q(&f.registry, 80);
    assert_eq!(f.run().unwrap().live_harvest().len(), 2);
}

#[test]
fn supersession_uses_only_the_live_leaf_and_zero_replacement_cancels() {
    let mut f = Fixture::single();
    let a = f.booking(1, 30);
    let mut b = f.booking(2, 22);
    b.supersedes = Some(a.id);
    let mut c = f.booking(3, 20);
    c.supersedes = Some(b.id);
    f.batch.harvest = vec![c, a, b];
    f.batch.cells[0].closing = q(&f.registry, 80);
    let result = f.run().unwrap();
    assert_eq!(
        result
            .live_harvest()
            .iter()
            .map(|row| row.id)
            .collect::<Vec<_>>(),
        vec![digest(3)]
    );
    amount(&result.rows()[0].harvest, 20);
    f.batch.harvest[0].quantity = q(&f.registry, 0);
    f.batch.cells[0].closing = q(&f.registry, 100);
    amount(&f.run().unwrap().rows()[0].harvest, 0);
}

#[test]
fn missing_predecessors_forks_self_links_and_cycles_refuse() {
    let mut f = Fixture::single();
    let a = f.booking(1, 10);
    let mut b = f.booking(2, 10);
    b.supersedes = Some(digest(999));
    f.batch.harvest = vec![b.clone()];
    assert_711(f.run());
    b.supersedes = Some(a.id);
    let mut c = f.booking(3, 10);
    c.supersedes = Some(a.id);
    f.batch.harvest = vec![a.clone(), b.clone(), c];
    assert_711(f.run());
    let mut cyclic_a = a.clone();
    cyclic_a.supersedes = Some(b.id);
    f.batch.harvest = vec![cyclic_a, b];
    assert_711(f.run());
    let mut self_link = a;
    self_link.supersedes = Some(self_link.id);
    f.batch.harvest = vec![self_link];
    assert_711(f.run());
}

#[test]
fn long_correction_chain_is_iterative_and_order_independent() {
    let mut f = Fixture::single();
    for id in 1..=2_000 {
        let mut row = f.booking(id, 10);
        row.supersedes = (id > 1).then(|| digest(id - 1));
        f.batch.harvest.push(row);
    }
    f.batch.harvest.reverse();
    f.batch.cells[0].closing = q(&f.registry, 90);
    assert_eq!(f.run().unwrap().live_harvest()[0].id, digest(2_000));
}

#[test]
fn harvest_interval_is_half_open_and_resolution_precedes_date_filtering() {
    let mut f = Fixture::single();
    let mut first = f.booking(1, 10);
    first.at = ForestTime::EPOCH;
    let mut end = f.booking(2, 999);
    end.at = f.batch.period.end();
    let mut prior = f.booking(3, 999);
    prior.at = ForestTime::from_micros(-1);
    f.batch.harvest = vec![first, end, prior];
    f.batch.cells[0].closing = q(&f.registry, 90);
    assert_eq!(f.run().unwrap().live_harvest().len(), 1);
    // A replacement moves the cut outside this period. Its predecessor is
    // not revived merely because the replacement is outside the date window.
    f.batch.harvest[1].supersedes = Some(digest(1));
    f.batch.cells[0].closing = q(&f.registry, 100);
    assert!(f.run().unwrap().live_harvest().is_empty());
}

#[test]
fn even_inactive_and_outside_period_bookings_are_validated() {
    let mut f = Fixture::single();
    let mut a = f.booking(1, -1);
    let mut b = f.booking(2, 0);
    b.supersedes = Some(a.id);
    f.batch.harvest = vec![a.clone(), b];
    assert!(matches!(
        f.run(),
        Err(InventoryError::NegativeQuantity {
            field: "harvest",
            ..
        })
    ));
    a.at = f.batch.period.end();
    f.batch.harvest = vec![a];
    assert!(matches!(
        f.run(),
        Err(InventoryError::NegativeQuantity {
            field: "harvest",
            ..
        })
    ));
}

#[test]
fn reclassification_is_paired_within_a_stand_and_has_unique_identity() {
    let mut f = Fixture::new(&[
        ("north", 4, ProductClass::Pulpwood, 100),
        ("north", 5, ProductClass::Sawlog, 0),
        ("south", 5, ProductClass::Sawlog, 0),
    ]);
    let transfer = Reclassification {
        id: digest(1),
        from: f.batch.cells[0].cell.clone(),
        to: f.batch.cells[1].cell.clone(),
        at: ForestTime::from_micros(10),
        quantity: q(&f.registry, 10),
        source: digest(50),
    };
    f.batch.cells[0].closing = q(&f.registry, 90);
    f.batch.cells[1].closing = q(&f.registry, 10);
    f.batch.reclassifications = vec![transfer.clone()];
    assert!(f.run().is_ok());
    f.batch.reclassifications.push(transfer.clone());
    assert_711(f.run());
    f.batch.reclassifications = vec![transfer.clone()];
    f.batch.reclassifications[0].to = f.batch.cells[2].cell.clone();
    assert_711(f.run());
    f.batch.reclassifications[0].to = transfer.from.clone();
    assert_711(f.run());
    f.batch.reclassifications[0] = transfer;
    f.batch.reclassifications[0].at = f.batch.period.end();
    assert_711(f.run());
}

#[test]
fn signed_remeasurement_is_explicit_dated_and_never_an_automatic_plug() {
    let mut f = Fixture::single();
    f.batch.cells[0].closing = q(&f.registry, 97);
    assert_711(f.run());
    f.batch.cells[0].remeasurement = Some(Remeasurement {
        at: ForestTime::EPOCH,
        quantity: q(&f.registry, -3),
        source: digest(3),
    });
    assert!(f.run().is_ok());
    f.batch.cells[0].remeasurement.as_mut().unwrap().at = f.batch.period.end();
    assert_711(f.run());
}

#[test]
fn units_bases_and_method_editions_are_not_implicitly_converted() {
    let mut f = Fixture::single();
    let mut other = measurand();
    other.method = MethodEditionId::new("inventory.cubic.v2").unwrap();
    f.batch.cells[0].growth =
        MeasuredQty::from_fraction(WideFrac::integer(0), MeasUnit(11), other, &f.registry).unwrap();
    assert!(matches!(
        f.run(),
        Err(InventoryError::QuantityContext {
            field: "growth",
            ..
        })
    ));
    let mut other = measurand();
    other.bases = [BasisTag::Stacked].into_iter().collect();
    f.batch.cells[0].growth =
        MeasuredQty::from_fraction(WideFrac::integer(0), MeasUnit(11), other, &f.registry).unwrap();
    assert!(matches!(
        f.run(),
        Err(InventoryError::QuantityContext {
            field: "growth",
            ..
        })
    ));
    f.batch.cells[0].growth =
        MeasuredQty::from_fraction(WideFrac::integer(0), MeasUnit(13), measurand(), &f.registry)
            .unwrap();
    assert!(matches!(
        f.run(),
        Err(InventoryError::QuantityContext {
            field: "growth",
            ..
        })
    ));
}

#[test]
fn registry_reuse_of_the_same_unit_id_cannot_change_its_definition() {
    let original = include_str!("../../../../registries/units.toml");
    let modified = original.replacen(
        "id = 11\ndimension = \"Volume\"\nsi = \"1/1\"",
        "id = 11\ndimension = \"Volume\"\nsi = \"2/1\"",
        1,
    );
    let changed = UnitRegistry::parse(modified.as_bytes()).unwrap();
    let f = Fixture::single();
    assert!(matches!(
        advance_inventory(
            &f.state,
            &f.batch,
            &changed,
            InventoryLimits::default(),
            &mut WorkBudget::default()
        ),
        Err(InventoryError::RegistryDefinitionChanged)
    ));
    let other = Fixture::with_registry(&[("north", 4, ProductClass::Pulpwood, 100)], changed);
    assert_ne!(f.state.digest(), other.state.digest());
}

#[test]
fn only_extensive_physical_dimensions_enter_inventory() {
    let f = Fixture::single();
    let dimensionless = MeasuredQty::from_fraction(
        WideFrac::integer(1),
        MeasUnit(21),
        MeasurandId::new(
            QuantityKind::Dimensionless,
            MethodEditionId::new("ratio.v1").unwrap(),
            BasisSet::new(),
        )
        .unwrap(),
        &f.registry,
    )
    .unwrap();
    assert!(matches!(
        InventoryState::new(
            f.state.context().clone(),
            f.state.at(),
            &[InventoryStock {
                cell: f.batch.cells[0].cell.clone(),
                quantity: dimensionless
            }],
            &f.registry,
            InventoryLimits::default(),
        ),
        Err(InventoryError::UnsupportedQuantity(
            QuantityKind::Dimensionless
        ))
    ));
}

#[test]
fn integer_valued_binary64_inputs_require_explicit_logged_quantization() {
    let mut f = Fixture::single();
    f.batch.cells[0].growth = MeasuredQty::from_f64(
        0.0,
        MeasUnit(11),
        measurand(),
        &f.registry,
        &mut WorkBudget::default(),
    )
    .unwrap();
    assert!(matches!(
        f.run(),
        Err(InventoryError::UnquantizedBinary64 { field: "growth" })
    ));
    let rounding = fforest_core::money::Rounding {
        rule: fforest_core::money::RoundingRule::HalfEven,
        scale: 0,
        site: fforest_core::ids::RoundingSiteId::new("inventory-fixture.entry").unwrap(),
    };
    let (quantized, record) = f.batch.cells[0]
        .growth
        .to_exact(0, Some(&rounding), &f.registry, &mut WorkBudget::default())
        .unwrap();
    assert!(record.is_some());
    f.batch.cells[0].growth = MeasuredQty::from_exact(
        quantized.value(),
        measurand(),
        &f.registry,
        &mut WorkBudget::default(),
    )
    .unwrap();
    assert!(f.run().is_ok());
}

#[test]
fn negative_stocks_growth_mortality_and_harvest_are_rejected() {
    for field in 0..3 {
        let mut f = Fixture::single();
        let negative = q(&f.registry, -1);
        match field {
            0 => f.batch.cells[0].growth = negative,
            1 => f.batch.cells[0].mortality = negative,
            _ => f.batch.cells[0].closing = negative,
        }
        assert!(matches!(
            f.run(),
            Err(InventoryError::NegativeQuantity { .. })
        ));
    }
    let f = Fixture::single();
    assert!(matches!(
        InventoryState::new(
            f.state.context().clone(),
            f.state.at(),
            &[InventoryStock {
                cell: f.batch.cells[0].cell.clone(),
                quantity: q(&f.registry, -1)
            }],
            &f.registry,
            InventoryLimits::default(),
        ),
        Err(InventoryError::NegativeQuantity {
            field: "opening",
            ..
        })
    ));
}

#[test]
fn intermediate_balances_may_exceed_i128_and_cancel_exactly() {
    let mut f = Fixture::new(&[("north", 4, ProductClass::Pulpwood, i128::MAX)]);
    f.batch.cells[0].growth = q(&f.registry, i128::MAX);
    f.batch.cells[0].mortality = q(&f.registry, i128::MAX);
    amount(&f.run().unwrap().rows()[0].closing, i128::MAX);
    let larger = WideFrac::new(
        WideInt::from_u128(u128::MAX),
        WideInt::from_u128(3),
        &mut WorkBudget::default(),
    )
    .unwrap();
    f.batch.cells[0].growth =
        MeasuredQty::from_fraction(larger.clone(), MeasUnit(11), measurand(), &f.registry).unwrap();
    f.batch.cells[0].mortality =
        MeasuredQty::from_fraction(larger, MeasUnit(11), measurand(), &f.registry).unwrap();
    assert!(f.run().is_ok());
}

#[test]
fn duplicate_missing_and_unknown_cells_fail_without_mutating_the_opening() {
    let mut f = Fixture::new(&[
        ("a", 4, ProductClass::Pulpwood, 100),
        ("z", 4, ProductClass::Pulpwood, 100),
    ]);
    let original = f.state.clone();
    f.batch.cells[1].closing = q(&f.registry, 99); // The late cell fails.
    assert_711(f.run());
    assert_eq!(f.state, original);
    f.batch.cells.pop();
    assert!(matches!(f.run(), Err(InventoryError::MissingChange(_))));
    f.batch.cells.push(f.batch.cells[0].clone());
    assert!(matches!(f.run(), Err(InventoryError::DuplicateCell(_))));
    f.batch.cells[1].cell.stand = StandId::new("unknown").unwrap();
    assert!(matches!(f.run(), Err(InventoryError::MissingCell(_))));
    assert_eq!(f.state.digest(), original.digest());
}

#[test]
fn context_and_period_discontinuities_are_explicit_errors() {
    let mut f = Fixture::single();
    f.batch.context.world = WorldKind::Real {
        tenant: TenantId::new("inventory-fixture").unwrap(),
    };
    assert_eq!(
        f.run().unwrap_err().refusal().unwrap().code(),
        RefusalCode(114)
    );
    f.batch.context = f.state.context().clone();
    f.batch.context.landbase = LandbaseId(digest(999));
    assert_eq!(
        f.run().unwrap_err().refusal().unwrap().code(),
        RefusalCode(119)
    );
    f.batch.context = f.state.context().clone();
    f.batch.period = InventoryPeriod::new(
        f.batch.context.calendar.clone(),
        ForestTime::from_micros(1),
        ForestTime::from_micros(100),
    )
    .unwrap();
    assert_eq!(
        f.run().unwrap_err().refusal().unwrap().code(),
        RefusalCode(118)
    );
    let other = GrowthCalendar::new(
        DayOfYear::new(3, 1).unwrap(),
        RegionId::new("gulf-south").unwrap(),
    )
    .unwrap();
    f.batch.period =
        InventoryPeriod::new(other, ForestTime::EPOCH, ForestTime::from_micros(100)).unwrap();
    assert_eq!(
        f.run().unwrap_err().refusal().unwrap().code(),
        RefusalCode(118)
    );
    assert!(
        InventoryPeriod::new(
            f.batch.context.calendar.clone(),
            ForestTime::EPOCH,
            ForestTime::EPOCH
        )
        .is_err()
    );
}

#[test]
fn explicit_calendar_instants_preserve_leap_year_and_next_period_continuity() {
    let mut f = Fixture::single();
    let start = ForestTime::from_civil(CivilDate::new(2024, 1, 1).unwrap(), 0).unwrap();
    let end = ForestTime::from_civil(CivilDate::new(2025, 1, 1).unwrap(), 0).unwrap();
    f.state = InventoryState::new(
        f.state.context().clone(),
        start,
        &[InventoryStock {
            cell: f.batch.cells[0].cell.clone(),
            quantity: q(&f.registry, 100),
        }],
        &f.registry,
        InventoryLimits::default(),
    )
    .unwrap();
    f.batch.period = InventoryPeriod::new(f.batch.context.calendar.clone(), start, end).unwrap();
    let next = f.run().unwrap().into_next_state();
    assert_eq!(
        end.micros_since(start),
        366 * i128::from(fforest_core::time::MICROS_PER_DAY)
    );
    f.state = next;
    assert_eq!(
        f.run().unwrap_err().refusal().unwrap().code(),
        RefusalCode(118)
    );
    f.batch.period = InventoryPeriod::new(
        f.batch.context.calendar.clone(),
        end,
        ForestTime::from_civil(CivilDate::new(2026, 1, 1).unwrap(), 0).unwrap(),
    )
    .unwrap();
    assert!(f.run().is_ok());
}

#[test]
fn audit_order_is_canonical_and_complete_context_and_sources_are_bound() {
    let mut f = Fixture::new(&[
        ("north", 4, ProductClass::Pulpwood, 100),
        ("north", 5, ProductClass::Sawlog, 100),
    ]);
    let mut a = f.booking(1, 10);
    a.cell = f.batch.cells[0].cell.clone();
    let mut b = f.booking(2, 10);
    b.cell = f.batch.cells[1].cell.clone();
    f.batch.harvest = vec![a, b];
    for change in &mut f.batch.cells {
        change.closing = q(&f.registry, 90);
    }
    let first = f.run().unwrap();
    f.batch.cells.reverse();
    f.batch.harvest.reverse();
    let permuted = f.run().unwrap();
    assert_eq!(first.digest(), permuted.digest());
    assert_eq!(
        first.audit_bytes().unwrap(),
        permuted.audit_bytes().unwrap()
    );
    f.batch.harvest[0].source = digest(999);
    let changed_source = f.run().unwrap();
    assert_ne!(first.input_digest(), changed_source.input_digest());
    assert_ne!(first.digest(), changed_source.digest());
    assert_eq!(
        first.next_state().digest(),
        changed_source.next_state().digest()
    );
    let mut context = f.state.context().clone();
    context.landbase = LandbaseId(digest(88));
    let stocks: Vec<_> = f
        .state
        .stocks()
        .iter()
        .map(|(key, value)| InventoryStock {
            cell: key.clone(),
            quantity: value.clone(),
        })
        .collect();
    let changed_state = InventoryState::new(
        context,
        f.state.at(),
        &stocks,
        &f.registry,
        InventoryLimits::default(),
    )
    .unwrap();
    assert_ne!(f.state.digest(), changed_state.digest());
}

#[test]
fn count_and_arithmetic_resource_limits_fail_closed() {
    let f = Fixture::single();
    let limits = InventoryLimits {
        max_cells: 0,
        ..InventoryLimits::default()
    };
    assert!(matches!(
        advance_inventory(
            &f.state,
            &f.batch,
            &f.registry,
            limits,
            &mut WorkBudget::default()
        ),
        Err(InventoryError::Limit { .. })
    ));
    assert!(matches!(
        advance_inventory(
            &f.state,
            &f.batch,
            &f.registry,
            InventoryLimits::default(),
            &mut WorkBudget::new(0).unwrap()
        ),
        Err(InventoryError::Arithmetic(WideError::WorkLimit { .. }))
    ));
    let mut f = Fixture::single();
    f.batch.harvest.push(f.booking(1, 0));
    let limits = InventoryLimits {
        max_harvest_bookings: 0,
        ..InventoryLimits::default()
    };
    assert!(matches!(
        advance_inventory(
            &f.state,
            &f.batch,
            &f.registry,
            limits,
            &mut WorkBudget::default()
        ),
        Err(InventoryError::Limit {
            resource: "harvest bookings",
            ..
        })
    ));
}

#[test]
fn rollforward_identity_exact_on_ten_thousand_independent_integer_worlds() {
    let registry = UnitRegistry::embedded().unwrap();
    let mut seed = 0x05ee_d164_u64;
    for _ in 0..10_000 {
        // Synthetic arithmetic inputs only. The independent integer oracle
        // below supplies closing stock; it is not a biological growth law.
        let mut draw = || {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            i128::from((seed >> 32) % 100)
        };
        let opening = 1000 + draw();
        let growth = draw();
        let mortality = draw();
        let harvest = draw();
        let remeasurement = draw() - 50;
        let closing = opening + growth - mortality - harvest + remeasurement;
        let mut f = Fixture::with_registry(
            &[("world", 5, ProductClass::Sawlog, opening)],
            registry.clone(),
        );
        f.batch.cells[0].growth = q(&f.registry, growth);
        f.batch.cells[0].mortality = q(&f.registry, mortality);
        f.batch.cells[0].closing = q(&f.registry, closing);
        f.batch.cells[0].remeasurement = Some(Remeasurement {
            at: ForestTime::from_micros(30),
            quantity: q(&f.registry, remeasurement),
            source: digest(3),
        });
        f.batch.harvest.push(f.booking(1, harvest));
        let result = f.run().unwrap();
        amount(&result.rows()[0].closing, closing);
        amount(&result.drain_by_age_product()[0].total_drain, harvest);
    }
}

#[test]
fn different_decimal_scales_are_numeric_equals_but_a_small_residual_is_not_zero() {
    let mut f = Fixture::single();
    f.batch.cells[0].closing = MeasuredQty::from_exact(
        ExactQty::new(10_000, 2, MeasUnit(11)),
        measurand(),
        &f.registry,
        &mut WorkBudget::default(),
    )
    .unwrap();
    assert!(f.run().is_ok());
    f.batch.cells[0].closing = MeasuredQty::from_exact(
        ExactQty::new(10_001, 2, MeasUnit(11)),
        measurand(),
        &f.registry,
        &mut WorkBudget::default(),
    )
    .unwrap();
    assert_711(f.run());
}

#[test]
fn supersession_crossing_opening_requires_rebuild_and_never_double_depletes() {
    let mut f = Fixture::single();
    let original = f.state.clone();
    let mut a = f.booking(1, 10);
    a.at = ForestTime::from_micros(50);
    f.batch.harvest = vec![a.clone()];
    f.batch.cells[0].closing = q(&f.registry, 90);
    f.state = f.run().unwrap().into_next_state(); // [0, 100) closes at 90.
    f.batch.period = InventoryPeriod::new(
        f.batch.context.calendar.clone(),
        ForestTime::from_micros(100),
        ForestTime::from_micros(200),
    )
    .unwrap();
    let mut b = f.booking(2, 15);
    b.at = ForestTime::from_micros(150);
    b.supersedes = Some(a.id);
    f.batch.harvest = vec![a.clone(), b.clone()];
    f.batch.cells[0].closing = q(&f.registry, 75);
    let error = f.run().unwrap_err(); // 90 - 15 would deplete the old 10 twice.
    assert_eq!(error.refusal().unwrap().code(), REF_711);
    assert!(
        error
            .refusal()
            .unwrap()
            .fix_hint()
            .contains("rebuild from the earliest affected period")
    );
    // Rebuild from before the earliest affected cut: only the replacement 15
    // is live, so independently supplied closing stock is 100 - 15 = 85.
    f.state = original;
    f.batch.period = InventoryPeriod::new(
        f.batch.context.calendar.clone(),
        ForestTime::EPOCH,
        ForestTime::from_micros(200),
    )
    .unwrap();
    f.batch.cells[0].closing = q(&f.registry, 85);
    amount(&f.run().unwrap().rows()[0].closing, 85);
}

#[test]
fn reverse_and_intermediate_opening_crossings_refuse_but_future_moves_are_valid() {
    let mut f = Fixture::single();
    f.state = InventoryState::new(
        f.state.context().clone(),
        ForestTime::from_micros(100),
        &[InventoryStock {
            cell: f.batch.cells[0].cell.clone(),
            quantity: q(&f.registry, 100),
        }],
        &f.registry,
        InventoryLimits::default(),
    )
    .unwrap();
    f.batch.period = InventoryPeriod::new(
        f.batch.context.calendar.clone(),
        ForestTime::from_micros(100),
        ForestTime::from_micros(200),
    )
    .unwrap();
    let mut a = f.booking(1, 10);
    a.at = ForestTime::from_micros(150);
    let mut b = f.booking(2, 10);
    b.at = ForestTime::from_micros(50);
    b.supersedes = Some(a.id);
    f.batch.harvest = vec![a.clone(), b.clone()];
    assert_711(f.run()); // A current cut cannot move before the opening.
    // Both chain endpoints are before the opening, but an intermediate edge
    // crossed it. Looking only at the root and live leaf would miss this.
    a.at = ForestTime::from_micros(50);
    b.at = ForestTime::from_micros(150);
    let mut c = f.booking(3, 10);
    c.at = ForestTime::from_micros(50);
    c.supersedes = Some(b.id);
    f.batch.harvest = vec![a.clone(), b.clone(), c];
    assert_711(f.run());
    // Moving a current cut beyond this interval's end changes no opening
    // stock. Resolve the future replacement, then exclude it by date.
    a.at = ForestTime::from_micros(150);
    b.at = ForestTime::from_micros(250);
    f.batch.harvest = vec![a, b];
    let result = f.run().unwrap();
    assert!(result.live_harvest().is_empty());
    amount(&result.rows()[0].closing, 100);
}

#[test]
fn negbin_kat_mean2_shape4_var3() {
    use crate::inventory::obs::{DispersionShape, MeanRate, negbin_log_pmf, negbin_mean_var};
    use fforest_core::lift::det;
    let mu = MeanRate(2.0);
    let k = DispersionShape(4.0);
    let (mean, var) = negbin_mean_var(mu, k).expect("valid negbin params");
    assert_eq!(mean, 2.0);
    assert_eq!(var, 3.0);
    let mut sum = 0.0_f64;
    let mut m1 = 0.0_f64;
    let mut m2 = 0.0_f64;
    for n in 0..=200u32 {
        let p = det::exp(negbin_log_pmf(n, mu, k).expect("pmf"));
        let nf = f64::from(n);
        sum += p;
        m1 += nf * p;
        m2 += nf * nf * p;
    }
    assert!((sum - 1.0).abs() < 1.0e-12, "sum={sum}");
    assert!((m1 - 2.0).abs() < 1.0e-12, "m1={m1}");
    assert!(((m2 - m1 * m1) - 3.0).abs() < 1.0e-11, "var={}", m2 - m1 * m1);
}
