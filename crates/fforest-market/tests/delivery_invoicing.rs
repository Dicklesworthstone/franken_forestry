#[allow(dead_code)]
#[path = "../examples/contract_cash_probe.rs"]
mod fixture;

use fforest_core::{
    canonical,
    ids::{EvidenceRef, LotId, MethodEditionId, NodeRef, TenantId, WorldKind},
    money::{
        FaUnitRef, Money,
        wide::{DEFAULT_WORK_LIMIT, WideFrac},
    },
    units::{EvidenceClass, MeasUnit, MeasurandId, MeasuredQty, Ratio},
};
use fforest_market::{contracts::*, woodflow::*};
use fixture::{Fixture, at, id, proof};

#[derive(Clone, Copy)]
enum Second {
    Rejected,
    Delivered,
    Disposed,
}

fn haul(n: u32) -> HaulEvidence {
    HaulEvidence {
        source: EvidenceRef { digest: id(n) },
        class: EvidenceClass::Assumed,
    }
}
fn route(to: &str) -> CustodyRoute {
    CustodyRoute {
        digest: id(800),
        from: NodeRef::new("landing").unwrap(),
        to: NodeRef::new(to).unwrap(),
        evidence: haul(801),
    }
}
fn custody(f: &Fixture, second: Second) -> CustodyState {
    custody_with(f, second, f.measure.clone(), EvidenceClass::Assumed)
}
fn custody_with(
    f: &Fixture,
    second: Second,
    measure: MeasurandId,
    class: EvidenceClass,
) -> CustodyState {
    let world = f.terms().world;
    let q = |n| {
        MeasuredQty::from_fraction(
            WideFrac::integer(n),
            MeasUnit(4),
            measure.clone(),
            &f.quantities,
        )
        .unwrap()
    };
    let lot = CustodyLot::new(
        CutLotInput {
            id: LotId(id(900)),
            world: world.clone(),
            product: f.product,
            quantity: q(1000),
            location: CustodyLocation {
                node: NodeRef::new("landing").unwrap(),
                stage: CustodyStage::Landing,
            },
            cut_at: at(0),
            created_at: at(0),
            available_at: at(0),
            source: HaulEvidence { class, ..haul(901) },
        },
        &f.quantities,
    )
    .unwrap();
    let opening = CustodyState::new(
        CustodyContext::new(world.clone(), MeasUnit(4), measure.clone(), &f.quantities).unwrap(),
        at(0),
        at(0),
        &[lot],
        &f.quantities,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let events = vec![
        CustodyEvent {
            id: id(500),
            world: world.clone(),
            at: at(1),
            available_at: at(1),
            evidence: haul(500),
            action: CustodyAction::Split {
                lot: LotId(id(900)),
                children: vec![
                    LotShare::new(LotId(id(901)), q(600)),
                    LotShare::new(LotId(id(902)), q(400)),
                ],
            },
        },
        CustodyEvent {
            id: id(501),
            world: world.clone(),
            at: at(2),
            available_at: at(3),
            evidence: haul(501),
            action: CustodyAction::AcceptedDelivery {
                lot: LotId(id(901)),
                route: route("mill"),
                acceptance: haul(601),
            },
        },
        CustodyEvent {
            id: id(502),
            world: world.clone(),
            at: at(2),
            available_at: at(2),
            evidence: haul(502),
            action: match second {
                Second::Rejected => CustodyAction::Reject {
                    lot: LotId(id(902)),
                    reason: CustodyRejectReason::SpecMismatch,
                },
                Second::Delivered => CustodyAction::AcceptedDelivery {
                    lot: LotId(id(902)),
                    route: route("mill"),
                    acceptance: haul(602),
                },
                Second::Disposed => CustodyAction::Dispose {
                    lot: LotId(id(902)),
                    kind: CustodyDisposalKind::Casualty,
                    route: route("site"),
                },
            },
        },
    ];
    replay_custody(
        &opening,
        &CustodyBatch {
            world,
            through: at(3),
            as_of: at(3),
            events,
        },
        &f.quantities,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
    .into_next_state()
}
fn instruction(f: &Fixture, n: u32, delivery: u32) -> DeliveryInvoiceInstruction {
    DeliveryInvoiceInstruction {
        delivery_event: id(delivery),
        invoice: id(10_000 + n),
        event: id(20_000 + n),
        issued_at: at(5),
        available_at: at(5),
        advance_offset: f.money(0),
        evidence: proof(30_000 + n),
    }
}
fn bill(
    f: &Fixture,
    state: &CustodyState,
    terms: &ContractTerms,
    instructions: &[DeliveryInvoiceInstruction],
    prior: &[ContractEvent],
) -> Result<DeliveryInvoicingReport, HaulError> {
    invoice_deliveries(
        &DeliveryInvoicingRequest {
            custody: state,
            terms,
            outlet: &NodeRef::new("mill").unwrap(),
            outlet_evidence: &proof(700),
            prior_events: prior,
            invoices: instructions,
            through: at(10),
            as_of: at(10),
        },
        &f.context(),
        DEFAULT_WORK_LIMIT,
    )
}

fn reconcile(
    f: &Fixture,
    state: &CustodyState,
    terms: &ContractTerms,
    prior: &[ContractEvent],
) -> Result<DeliveryInvoicingReport, HaulError> {
    reconcile_delivery_contract(
        &DeliveryInvoicingRequest {
            custody: state,
            terms,
            outlet: &NodeRef::new("mill").unwrap(),
            outlet_evidence: &proof(700),
            prior_events: prior,
            invoices: &[],
            through: at(10),
            as_of: at(10),
        },
        &f.context(),
        DEFAULT_WORK_LIMIT,
    )
}

fn empty_custody(f: &Fixture) -> CustodyState {
    CustodyState::new(
        CustodyContext::new(
            f.terms().world,
            MeasUnit(4),
            f.measure.clone(),
            &f.quantities,
        )
        .unwrap(),
        at(0),
        at(0),
        &[],
        &f.quantities,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
}

#[test]
fn accepted_custody_drives_exact_invoice_with_no_retyped_quantity_or_cash() {
    let f = Fixture::new();
    let state = custody(&f, Second::Rejected);
    let before = state.digest().unwrap();
    let instructions = [instruction(&f, 1, 501)];
    let report = bill(&f, &state, &f.terms(), &instructions, &[]).unwrap();
    assert_eq!(report.custody(), before);
    assert_eq!(state.digest().unwrap(), before);
    assert_eq!(
        state.lot(LotId(id(902))).unwrap().quantity(),
        &f.quantity(400)
    );
    assert_eq!(report.generated_events().len(), 1);
    let event = &report.generated_events()[0];
    assert_eq!(event.source_id, id(501));
    let ContractAction::IssueInvoice { basis, .. } = &event.action else {
        panic!("invoice-only adapter");
    };
    assert_eq!(
        basis,
        &InvoiceBasis::Measured {
            kind: MeasurementSource::AcceptedDelivery,
            product: f.product,
            at: at(2),
            quantity: f.quantity(600),
            lots: vec![LotId(id(901))],
        }
    );
    let link = &report.links()[0];
    assert_eq!(link.accepted_at(), at(2));
    assert_eq!(link.source_available_at(), at(3));
    assert_eq!(link.lot(), LotId(id(901)));
    assert_eq!(event.evidence.source.digest, link.digest());
    let cash = report.cash_report();
    assert_eq!(cash.invoices()[0].gross(), &f.money(60_000));
    assert_eq!(cash.invoices()[0].issued_at(), at(5));
    assert_eq!(cash.invoices()[0].due_at(), at(65));
    assert_eq!(cash.invoices()[0].operational_source(), id(501));
    assert_eq!(cash.totals().open_principal, f.money(60_000));
    assert_eq!(cash.totals().actual_cash.mantissa, 0);
    assert!(cash.cashflows().is_empty());
    assert!(cash.receipts().is_empty());
    assert!(cash.recognitions().is_empty());
    canonical::decode(link.p8_bytes()).unwrap();
    canonical::decode(report.inputs_p8()).unwrap();
    canonical::decode(report.p8_bytes()).unwrap();
}

#[test]
fn supplied_advance_offsets_and_holdbacks_flow_through_existing_cash_replay() {
    let f = Fixture::new();
    let state = custody(&f, Second::Rejected);
    let mut terms = f.terms();
    terms.payment.holdback = Ratio::new(1, 10).unwrap();
    let prior = [f.event(
        1,
        0,
        ContractAction::Advance {
            cash: f.money(1000),
        },
    )];
    let mut new = instruction(&f, 1, 501);
    new.advance_offset = f.money(400);
    let report = bill(&f, &state, &terms, &[new], &prior).unwrap();
    let cash = report.cash_report();
    assert_eq!(cash.totals().invoiced_gross, f.money(60_000));
    assert_eq!(cash.totals().held, f.money(6000));
    assert_eq!(cash.totals().advances_applied, f.money(400));
    assert_eq!(cash.totals().unapplied_advance, f.money(600));
    assert_eq!(cash.totals().open_principal, f.money(53_600));
    assert_eq!(cash.cashflows().len(), 1);
    assert_eq!(cash.cashflows()[0].settlement_at, at(0));
    assert_eq!(cash.cashflows()[0].amount, f.money(1000));
    assert!(cash.recognitions().is_empty());
}

#[test]
fn prior_verified_invoice_and_distinct_delivery_replay_without_double_counting() {
    let f = Fixture::new();
    let state = custody(&f, Second::Delivered);
    let first = bill(&f, &state, &f.terms(), &[instruction(&f, 1, 501)], &[]).unwrap();
    let mut prior = first.generated_events().to_vec();
    prior.push(f.event(
        9,
        6,
        ContractAction::Payment {
            invoice: id(10_001),
            principal: f.money(1000),
            holdback_release: f.money(0),
        },
    ));
    let mut second = instruction(&f, 2, 502);
    second.issued_at = at(7);
    second.available_at = at(7);
    let report = bill(&f, &state, &f.terms(), &[second], &prior).unwrap();
    assert_eq!(report.generated_events().len(), 1);
    assert_eq!(report.cash_report().invoices().len(), 2);
    assert_eq!(
        report.cash_report().totals().invoiced_gross,
        f.money(100_000)
    );
    assert_eq!(
        report.cash_report().totals().open_principal,
        f.money(99_000)
    );
    assert_eq!(report.cash_report().cashflows().len(), 1);
    assert_eq!(report.cash_report().cashflows()[0].settlement_at, at(6));
    assert_eq!(report.cash_report().cashflows()[0].amount, f.money(1000));
}

#[test]
fn two_deliveries_reconcile_cash_and_reject_rebilling() {
    let f = Fixture::new();
    let state = custody(&f, Second::Delivered);
    let original = state.digest().unwrap();
    let mut terms = f.terms();
    terms.payment.holdback = Ratio::new(1, 10).unwrap();
    let mut first = instruction(&f, 1, 501);
    first.advance_offset = f.money(4000);
    let mut history = vec![f.event(
        30,
        0,
        ContractAction::Advance {
            cash: f.money(4000),
        },
    )];
    let initial = bill(&f, &state, &terms, &[first], &history).unwrap();
    history.extend_from_slice(initial.generated_events());
    history.push(f.event(
        31,
        6,
        ContractAction::Payment {
            invoice: id(10_001),
            principal: f.money(25_000),
            holdback_release: f.money(1500),
        },
    ));
    let issue = |delivery| {
        let mut next = instruction(&f, 2, delivery);
        next.issued_at = at(7);
        next.available_at = at(7);
        bill(&f, &state, &terms, &[next], &history)
    };
    assert_eq!(issue(501).unwrap_err().code().0, 218);
    let next = issue(502).unwrap();
    let report = next.cash_report();
    let amounts = report.totals();
    assert_eq!(amounts.invoiced_gross, f.money(100_000));
    assert_eq!(amounts.open_principal, f.money(61_000));
    assert_eq!(amounts.held, f.money(8500));
    assert_eq!(amounts.actual_cash, f.money(30_500));
    assert_eq!(amounts.unapplied_advance, f.money(0));
    assert_eq!(amounts.advances_applied, f.money(4000));
    assert_eq!(report.invoices().len(), 2);
    let original_invoice = report
        .invoices()
        .iter()
        .find(|i| i.invoice() == id(10_001))
        .unwrap();
    assert_eq!(original_invoice.open_principal(), &f.money(25_000));
    assert_eq!(original_invoice.held(), &f.money(4500));
    let flows = report.cashflows();
    assert_eq!(flows.len(), 2);
    assert_eq!(
        (flows[0].settlement_at, &flows[0].amount),
        (at(0), &f.money(4000))
    );
    assert_eq!(
        (flows[1].settlement_at, &flows[1].amount),
        (at(6), &f.money(26_500))
    );
    assert_eq!(state.digest().unwrap(), original);
    assert_eq!(issue(502).unwrap().p8_bytes(), next.p8_bytes());
}

#[test]
fn duplicate_sources_remain_duplicates_after_a_snapshot_or_invoice_identity_changes() {
    let f = Fixture::new();
    let state = custody(&f, Second::Delivered);
    let first = bill(&f, &state, &f.terms(), &[instruction(&f, 1, 501)], &[]).unwrap();
    let advanced = replay_custody(
        &state,
        &CustodyBatch {
            world: f.terms().world,
            through: at(9),
            as_of: at(9),
            events: vec![],
        },
        &f.quantities,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
    .into_next_state();
    assert_ne!(advanced.digest().unwrap(), state.digest().unwrap());
    let again = instruction(&f, 2, 501);
    assert_eq!(
        bill(
            &f,
            &advanced,
            &f.terms(),
            std::slice::from_ref(&again),
            first.generated_events()
        )
        .unwrap_err()
        .code()
        .0,
        218
    );
    assert_eq!(
        bill(
            &f,
            &state,
            &f.terms(),
            &[instruction(&f, 1, 501), again],
            &[]
        )
        .unwrap_err()
        .code()
        .0,
        218
    );
    let repeated_without_history =
        bill(&f, &advanced, &f.terms(), &[instruction(&f, 3, 501)], &[]).unwrap();
    assert_eq!(
        first.generated_events()[0].source_id,
        repeated_without_history.generated_events()[0].source_id
    );
    assert_ne!(
        first.links()[0].digest(),
        repeated_without_history.links()[0].digest()
    );
}

#[test]
fn renamed_ancestor_aggregate_and_changed_prior_invoice_sources_are_refused() {
    let f = Fixture::new();
    let state = custody(&f, Second::Delivered);
    let first = bill(&f, &state, &f.terms(), &[instruction(&f, 1, 501)], &[]).unwrap();
    let second = instruction(&f, 2, 502);
    let mut renamed = first.generated_events()[0].clone();
    renamed.source_id = id(999_999);
    assert!(
        bill(
            &f,
            &state,
            &f.terms(),
            std::slice::from_ref(&second),
            &[renamed]
        )
        .is_err()
    );
    for change in 0..4 {
        let mut bad = first.generated_events()[0].clone();
        let ContractAction::IssueInvoice {
            basis:
                InvoiceBasis::Measured {
                    lots,
                    quantity,
                    at: accepted,
                    ..
                },
            ..
        } = &mut bad.action
        else {
            unreachable!();
        };
        match change {
            // The 1,000-ton origin was split, never accepted. It cannot be
            // invoiced first and then billed again through accepted children.
            0 => {
                *lots = vec![LotId(id(900))];
                *quantity = f.quantity(1000);
            }
            1 => {
                lots.push(LotId(id(902)));
                *quantity = f.quantity(1000);
            }
            2 => {
                *quantity = f.quantity(601);
            }
            _ => {
                *accepted = at(1);
            }
        }
        assert_eq!(
            bill(
                &f,
                &state,
                &f.terms(),
                std::slice::from_ref(&second),
                &[bad]
            )
            .unwrap_err()
            .code()
            .0,
            218
        );
    }
    let mut forged = f.invoice(5, 5, 500, 1000, 0);
    forged.source_id = id(500); // split occurrence, not an accepted delivery
    assert!(bill(&f, &state, &f.terms(), &[second], &[forged]).is_err());
}

#[test]
fn active_rejected_and_disposed_wood_cannot_generate_delivery_invoices() {
    let f = Fixture::new();
    for second in [Second::Rejected, Second::Disposed] {
        let state = custody(&f, second);
        let before = state.digest().unwrap();
        for occurrence in [500, 502] {
            assert_eq!(
                bill(
                    &f,
                    &state,
                    &f.terms(),
                    &[instruction(&f, 1, occurrence)],
                    &[]
                )
                .unwrap_err()
                .code()
                .0,
                210
            );
        }
        assert_eq!(state.digest().unwrap(), before);
    }
}

#[test]
fn original_source_and_snapshot_availability_are_enforced() {
    let f = Fixture::new();
    let state = custody(&f, Second::Rejected);
    let terms = f.terms();
    let mut early = instruction(&f, 1, 501);
    early.issued_at = at(2);
    early.available_at = at(5);
    // Physical acceptance was day2, but its evidence became available on day3.
    assert_eq!(
        bill(&f, &state, &terms, &[early], &[])
            .unwrap_err()
            .code()
            .0,
        108
    );
    let instructions = [instruction(&f, 1, 501)];
    for (through, as_of) in [(at(2), at(10)), (at(10), at(2))] {
        let result = invoice_deliveries(
            &DeliveryInvoicingRequest {
                custody: &state,
                terms: &terms,
                outlet: &NodeRef::new("mill").unwrap(),
                outlet_evidence: &proof(700),
                prior_events: &[],
                invoices: &instructions,
                through,
                as_of,
            },
            &f.context(),
            DEFAULT_WORK_LIMIT,
        );
        assert_eq!(result.unwrap_err().code().0, 108);
    }
}

#[test]
fn wrong_world_destination_product_or_sale_form_is_refused() {
    let f = Fixture::new();
    let state = custody(&f, Second::Rejected);
    let instructions = [instruction(&f, 1, 501)];
    let mut terms = f.terms();
    terms.world = WorldKind::Shadow {
        tenant: TenantId::new("foreign").unwrap(),
    };
    assert_eq!(
        bill(&f, &state, &terms, &instructions, &[])
            .unwrap_err()
            .code()
            .0,
        114
    );
    terms = f.terms();
    terms.form = SaleForm::PayAsCut;
    assert_eq!(
        bill(&f, &state, &terms, &instructions, &[])
            .unwrap_err()
            .code()
            .0,
        160
    );
    terms = f.terms();
    let error = invoice_deliveries(
        &DeliveryInvoicingRequest {
            custody: &state,
            terms: &terms,
            outlet: &NodeRef::new("other-mill").unwrap(),
            outlet_evidence: &proof(700),
            prior_events: &[],
            invoices: &instructions,
            through: at(10),
            as_of: at(10),
        },
        &f.context(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap_err();
    assert_eq!(error.code().0, 210);
    // A different valid product ID is not silently relabelled. The contract
    // replay may reject the unregistered price identity even earlier.
    if let ContractPrice::Measured { product, .. } = &mut terms.price {
        *product = id(999);
    }
    assert!(bill(&f, &state, &terms, &instructions, &[]).is_err());
}

#[test]
fn actual_measurement_method_and_complete_money_coordinate_are_preserved() {
    let f = Fixture::new();
    let mut method = f.measure.clone();
    method.method = MethodEditionId::new("other-scale-v1").unwrap();
    let state = custody_with(&f, Second::Rejected, method, EvidenceClass::Assumed);
    assert_eq!(
        bill(&f, &state, &f.terms(), &[instruction(&f, 1, 501)], &[])
            .unwrap_err()
            .code()
            .0,
        113
    );
    let state = custody(&f, Second::Rejected);
    let mut new = instruction(&f, 1, 501);
    new.advance_offset = Money::from_minor_units(
        0,
        FaUnitRef {
            code: "USD".into(),
            version: 1,
        },
        f.basis,
        &f.bases,
        &f.currencies,
    )
    .unwrap();
    assert_eq!(
        bill(&f, &state, &f.terms(), &[new], &[])
            .unwrap_err()
            .code()
            .0,
        115
    );
}

#[test]
fn source_declarations_and_weak_physical_evidence_remain_bound() {
    let f = Fixture::new();
    let state = custody_with(
        &f,
        Second::Rejected,
        f.measure.clone(),
        EvidenceClass::Assertion,
    );
    let a = instruction(&f, 1, 501);
    let mut b = a.clone();
    b.evidence.source.digest = id(123_456);
    let first = bill(&f, &state, &f.terms(), &[a], &[]).unwrap();
    let second = bill(&f, &state, &f.terms(), &[b], &[]).unwrap();
    assert_eq!(first.cash_report().totals(), second.cash_report().totals());
    assert_ne!(first.inputs(), second.inputs());
    assert_ne!(first.links()[0].digest(), second.links()[0].digest());
    assert_eq!(first.links()[0].evidence(), &EvidenceClass::Assertion);
    assert_eq!(first.cash_report().evidence(), &EvidenceClass::Assertion);
}

#[test]
fn resource_limits_precede_history_copies_and_budget_is_shared() {
    let f = Fixture::new();
    let state = custody(&f, Second::Delivered);
    let terms = f.terms();
    let one = instruction(&f, 1, 501);
    let instructions = vec![one.clone(); MAX_CONTRACT_INVOICES + 1];
    assert_eq!(
        bill(&f, &state, &terms, &instructions, &[])
            .unwrap_err()
            .code()
            .0,
        242
    );
    let mut large = f.invoice(1, 5, 100, 1000, 0);
    if let ContractAction::IssueInvoice {
        basis: InvoiceBasis::Measured { lots, .. },
        ..
    } = &mut large.action
    {
        *lots = vec![LotId(id(901)); MAX_INVOICE_LOTS + 1];
    }
    assert_eq!(
        bill(&f, &state, &terms, std::slice::from_ref(&one), &[large])
            .unwrap_err()
            .code()
            .0,
        242
    );
    let good = bill(&f, &state, &terms, std::slice::from_ref(&one), &[]).unwrap();
    assert!(good.work_used() > good.cash_report().work_used());
    let error = invoice_deliveries(
        &DeliveryInvoicingRequest {
            custody: &state,
            terms: &terms,
            outlet: &NodeRef::new("mill").unwrap(),
            outlet_evidence: &proof(700),
            prior_events: &[],
            invoices: std::slice::from_ref(&one),
            through: at(10),
            as_of: at(10),
        },
        &f.context(),
        good.work_used() - 1,
    )
    .unwrap_err();
    assert_eq!(error.code().0, 242);
    let mut oversized_money = one;
    oversized_money.advance_offset.unit.code = "X".repeat(1025);
    assert_eq!(
        bill(&f, &state, &terms, &[oversized_money], &[])
            .unwrap_err()
            .code()
            .0,
        242
    );
    assert_eq!(
        bill(&f, &state, &terms, &[], &[]).unwrap_err().code().0,
        110
    );
}

#[test]
fn later_invoice_failure_returns_no_partial_result_and_preserves_custody() {
    let f = Fixture::new();
    let state = custody(&f, Second::Delivered);
    let before = state.digest().unwrap();
    let first = instruction(&f, 1, 501);
    let mut second = instruction(&f, 2, 502);
    second.advance_offset = f.money(1); // no actual advance was supplied
    assert!(bill(&f, &state, &f.terms(), &[first, second], &[]).is_err());
    assert_eq!(state.digest().unwrap(), before);
}

#[test]
fn advance_only_history_binds_empty_custody_without_inventing_an_invoice_or_delivery() {
    let f = Fixture::new();
    let state = empty_custody(&f);
    let terms = f.terms();
    let prior = [f.event(
        1,
        0,
        ContractAction::Advance {
            cash: f.money(1000),
        },
    )];
    let report = reconcile_delivery_contract(
        &DeliveryInvoicingRequest {
            custody: &state,
            terms: &terms,
            outlet: &NodeRef::new("mill").unwrap(),
            // No invoice depends on this future outlet association yet.
            outlet_evidence: &ContractEvidence {
                class: EvidenceClass::Assertion,
                ..proof(700)
            },
            prior_events: &prior,
            invoices: &[],
            through: at(10),
            as_of: at(10),
        },
        &f.context(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(report.custody(), state.digest().unwrap());
    assert!(report.generated_events().is_empty());
    assert!(report.links().is_empty());
    assert!(report.cash_report().invoices().is_empty());
    assert!(state.active_lots().is_empty() && state.exits().is_empty());
    let cash = report.cash_report();
    assert_eq!(cash.evidence(), &EvidenceClass::Assumed);
    assert_eq!(cash.totals().actual_cash, f.money(1000));
    assert_eq!(cash.totals().unapplied_advance, f.money(1000));
    assert_eq!(cash.totals().advances_applied, f.money(0));
    assert_eq!(cash.receipts().len(), 1);
    assert_eq!(cash.receipts()[0].kind(), CashReceiptKind::Advance);
    assert!(cash.receipts()[0].invoice().is_none());
    assert!(cash.receipts()[0].operational_source().is_none());
    assert_eq!(cash.cashflows()[0].settlement_at, at(0));
    let direct = replay_contract_cash(
        &CashReplayRequest {
            terms: &terms,
            events: &prior,
            through: at(10),
            as_of: at(10),
        },
        &f.context(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(cash.p8_bytes(), direct.p8_bytes());
    assert_eq!(cash.inputs_p8(), direct.inputs_p8());
    assert_eq!(
        bill(&f, &state, &terms, &[], &prior).unwrap_err().code().0,
        110
    );
}

#[test]
fn reconciled_advance_remains_one_cash_receipt_when_later_consumed_by_an_invoice() {
    let f = Fixture::new();
    let terms = f.terms();
    let prior = [f.event(
        1,
        0,
        ContractAction::Advance {
            cash: f.money(1000),
        },
    )];
    let opening = reconcile(&f, &empty_custody(&f), &terms, &prior).unwrap();
    let state = custody(&f, Second::Rejected);
    let mut new = instruction(&f, 1, 501);
    new.advance_offset = f.money(1000);
    let billed = bill(&f, &state, &terms, &[new], &prior).unwrap();
    let mut events = prior.to_vec();
    events.extend_from_slice(billed.generated_events());
    let checked = reconcile(&f, &state, &terms, &events).unwrap();
    assert_eq!(
        checked.cash_report().cashflows(),
        opening.cash_report().cashflows()
    );
    assert_eq!(checked.cash_report().totals().actual_cash, f.money(1000));
    assert_eq!(
        checked.cash_report().totals().advances_applied,
        f.money(1000)
    );
    assert_eq!(checked.cash_report().totals().unapplied_advance, f.money(0));
    assert_eq!(
        checked.cash_report().totals().open_principal,
        f.money(59_000)
    );
    assert_eq!(
        checked.cash_report().p8_bytes(),
        billed.cash_report().p8_bytes()
    );
    assert!(checked.generated_events().is_empty() && checked.links().is_empty());
}

#[test]
fn existing_invoices_and_payments_reconcile_without_regenerating_their_events() {
    let f = Fixture::new();
    let state = custody(&f, Second::Delivered);
    let terms = f.terms();
    let billed = bill(&f, &state, &terms, &[instruction(&f, 1, 501)], &[]).unwrap();
    let mut events = billed.generated_events().to_vec();
    events.push(f.event(
        2,
        6,
        ContractAction::Payment {
            invoice: id(10_001),
            principal: f.money(60_000),
            holdback_release: f.money(0),
        },
    ));
    let report = reconcile(&f, &state, &terms, &events).unwrap();
    assert!(report.generated_events().is_empty() && report.links().is_empty());
    assert_eq!(report.cash_report().invoices().len(), 1);
    assert_eq!(report.cash_report().receipts().len(), 1);
    assert_eq!(report.cash_report().totals().open_principal, f.money(0));
    let direct = replay_contract_cash(
        &CashReplayRequest {
            terms: &terms,
            events: &events,
            through: at(10),
            as_of: at(10),
        },
        &f.context(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(report.cash_report(), &direct);
}

#[test]
fn rebind_to_a_later_custody_snapshot_adds_no_cash_or_financial_events() {
    let f = Fixture::new();
    let state = empty_custody(&f);
    let terms = f.terms();
    let prior = [f.event(
        1,
        0,
        ContractAction::Advance {
            cash: f.money(1000),
        },
    )];
    let original = reconcile(&f, &state, &terms, &prior).unwrap();
    let later = replay_custody(
        &state,
        &CustodyBatch {
            world: terms.world.clone(),
            through: at(20),
            as_of: at(20),
            events: vec![],
        },
        &f.quantities,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
    .into_next_state();
    let rebound = reconcile_delivery_contract(
        &DeliveryInvoicingRequest {
            custody: &later,
            terms: &terms,
            outlet: &NodeRef::new("mill").unwrap(),
            outlet_evidence: &proof(700),
            prior_events: &prior,
            invoices: &[],
            through: at(20),
            as_of: at(20),
        },
        &f.context(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_ne!(rebound.custody(), original.custody());
    assert_ne!(rebound.digest(), original.digest());
    assert_eq!(
        rebound.cash_report().receipts(),
        original.cash_report().receipts()
    );
    assert_eq!(
        rebound.cash_report().cashflows(),
        original.cash_report().cashflows()
    );
    assert_eq!(
        rebound.cash_report().totals(),
        original.cash_report().totals()
    );
    assert!(rebound.generated_events().is_empty() && rebound.links().is_empty());
    rebound
        .cash_report()
        .check_continuation_extension(original.cash_report(), DEFAULT_WORK_LIMIT)
        .unwrap();
}

#[test]
fn reconciliation_rechecks_every_prior_invoice_against_exact_retained_delivery() {
    let f = Fixture::new();
    let state = custody(&f, Second::Delivered);
    let terms = f.terms();
    let billed = bill(&f, &state, &terms, &[instruction(&f, 1, 501)], &[]).unwrap();
    for mutation in 0..3 {
        let mut prior = billed.generated_events().to_vec();
        if mutation == 0 {
            prior[0].source_id = id(999);
        } else if let ContractAction::IssueInvoice {
            basis: InvoiceBasis::Measured { quantity, kind, .. },
            ..
        } = &mut prior[0].action
        {
            if mutation == 1 {
                *quantity = f.quantity(601);
            } else {
                *kind = MeasurementSource::Scale;
            }
        }
        assert_eq!(
            reconcile(&f, &state, &terms, &prior).unwrap_err().code().0,
            [210, 218, 160][mutation]
        );
    }
    let second = bill(&f, &state, &terms, &[instruction(&f, 2, 502)], &[]).unwrap();
    assert_eq!(
        reconcile(
            &f,
            &custody(&f, Second::Rejected),
            &terms,
            second.generated_events()
        )
        .unwrap_err()
        .code()
        .0,
        210
    );
}

#[test]
fn reconciliation_keeps_world_price_form_snapshot_and_context_guards_without_invoices() {
    let f = Fixture::new();
    let state = empty_custody(&f);
    let prior = [f.event(
        1,
        0,
        ContractAction::Advance {
            cash: f.money(1000),
        },
    )];
    let mut terms = f.terms();
    terms.world = WorldKind::Shadow {
        tenant: TenantId::new("foreign").unwrap(),
    };
    assert_eq!(
        reconcile(&f, &state, &terms, &prior).unwrap_err().code().0,
        114
    );
    terms = f.terms();
    terms.form = SaleForm::PayAsCut;
    assert_eq!(
        reconcile(&f, &state, &terms, &prior).unwrap_err().code().0,
        160
    );
    terms = f.terms();
    terms.price = ContractPrice::LumpSum {
        amount: f.money(1000),
    };
    assert_eq!(
        reconcile(&f, &state, &terms, &prior).unwrap_err().code().0,
        160
    );
    terms = f.terms();
    terms.available_at = at(11);
    assert_eq!(
        reconcile(&f, &state, &terms, &prior).unwrap_err().code().0,
        108
    );
    let terms = f.terms();
    let closed = custody(&f, Second::Delivered);
    for (through, as_of) in [(at(2), at(10)), (at(10), at(2))] {
        assert_eq!(
            reconcile_delivery_contract(
                &DeliveryInvoicingRequest {
                    custody: &closed,
                    terms: &terms,
                    outlet: &NodeRef::new("mill").unwrap(),
                    outlet_evidence: &proof(700),
                    prior_events: &prior,
                    invoices: &[],
                    through,
                    as_of,
                },
                &f.context(),
                DEFAULT_WORK_LIMIT
            )
            .unwrap_err()
            .code()
            .0,
            108
        );
    }
    let wrong_money = [f.event(
        1,
        0,
        ContractAction::Advance {
            cash: Money::from_minor_units(
                1000,
                FaUnitRef {
                    code: "CAD".into(),
                    version: 0,
                },
                f.basis,
                &f.bases,
                &f.currencies,
            )
            .unwrap(),
        },
    )];
    assert!(reconcile(&f, &state, &terms, &wrong_money).is_err());
}

#[test]
fn reconciliation_refuses_new_invoice_instructions_and_exhausted_work_atomically() {
    let f = Fixture::new();
    let state = custody(&f, Second::Delivered);
    let terms = f.terms();
    let before = state.digest().unwrap();
    let invoices = [instruction(&f, 1, 501)];
    assert_eq!(
        reconcile_delivery_contract(
            &DeliveryInvoicingRequest {
                custody: &state,
                terms: &terms,
                outlet: &NodeRef::new("mill").unwrap(),
                outlet_evidence: &proof(700),
                prior_events: &[],
                invoices: &invoices,
                through: at(10),
                as_of: at(10),
            },
            &f.context(),
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        110
    );
    let billed = bill(&f, &state, &terms, &invoices, &[]).unwrap();
    let checked = reconcile(&f, &state, &terms, billed.generated_events()).unwrap();
    assert_eq!(
        reconcile_delivery_contract(
            &DeliveryInvoicingRequest {
                custody: &state,
                terms: &terms,
                outlet: &NodeRef::new("mill").unwrap(),
                outlet_evidence: &proof(700),
                prior_events: billed.generated_events(),
                invoices: &[],
                through: at(10),
                as_of: at(10),
            },
            &f.context(),
            checked.work_used() - 1
        )
        .unwrap_err()
        .code()
        .0,
        242
    );
    assert_eq!(state.digest().unwrap(), before);
    let again = bill(&f, &state, &terms, &invoices, &[]).unwrap();
    assert_eq!(again.p8_bytes(), billed.p8_bytes());
    assert_eq!(again.inputs_p8(), billed.inputs_p8());
}

#[test]
fn reconciliation_preserves_financial_prefix_or_refuses_overstated_delivery_evidence() {
    let f = Fixture::new();
    let state = custody_with(
        &f,
        Second::Delivered,
        f.measure.clone(),
        EvidenceClass::Assertion,
    );
    let terms = f.terms();
    let billed = bill(&f, &state, &terms, &[instruction(&f, 1, 501)], &[]).unwrap();
    let checked = reconcile(&f, &state, &terms, billed.generated_events()).unwrap();
    assert_eq!(checked.cash_report().evidence(), &EvidenceClass::Assertion);
    assert_eq!(
        checked.cash_report().inputs_p8(),
        billed.cash_report().inputs_p8()
    );
    let mut overstated = billed.generated_events().to_vec();
    overstated[0].evidence.class = EvidenceClass::Assumed;
    assert_eq!(
        reconcile(&f, &state, &terms, &overstated)
            .unwrap_err()
            .code()
            .0,
        214
    );
    // The existing append-invoice path still carries its physical ceiling in
    // its new generated event, preserving its established behavior and bytes.
    let appended = bill(&f, &state, &terms, &[instruction(&f, 2, 502)], &overstated).unwrap();
    assert_eq!(appended.cash_report().evidence(), &EvidenceClass::Assertion);
}
