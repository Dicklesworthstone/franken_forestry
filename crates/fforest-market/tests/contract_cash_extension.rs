#[allow(dead_code)]
#[path = "../examples/contract_cash_probe.rs"]
mod fixture;

use fforest_core::{
    canonical::{self, Canonical, Value},
    ids::{ContractId, EvidenceRef, RightsBundleRef, RoundingSiteId, ScenarioDrawId, SupportRef},
    money::{
        Compounding, DayCount, FaUnitRef, FaUnitScales, RateClaim, RateSource, Rounding,
        RoundingRule, wide::DEFAULT_WORK_LIMIT,
    },
    units::{EvidenceClass, Ratio},
};
use fforest_market::{
    contracts::*,
    value::{CashBasis, dcf::*},
};
use fixture::{Fixture, at, id};

fn replay(
    f: &Fixture,
    terms: &ContractTerms,
    events: &[ContractEvent],
    through: i64,
    known: i64,
) -> CashReport {
    replay_contract_cash(
        &CashReplayRequest {
            terms,
            events,
            through: at(through),
            as_of: at(known),
        },
        &f.context(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
}

fn cash_basis() -> CashBasis {
    CashBasis {
        support: SupportRef(id(80_000)),
        per: None,
    }
}
fn payment(f: &Fixture, event: u32, day: i64, principal: i128, holdback: i128) -> ContractEvent {
    f.event(
        event,
        day,
        ContractAction::Payment {
            invoice: id(101),
            principal: f.minor(principal),
            holdback_release: f.minor(holdback),
        },
    )
}
fn events(f: &Fixture) -> Vec<ContractEvent> {
    vec![
        f.invoice(1, 0, 101, 10, 0),
        payment(f, 2, 30, 30_000, 0),
        payment(f, 3, 90, 20_000, 0),
        payment(f, 4, 150, 50_000, 0),
    ]
}
fn reports(f: &Fixture) -> (CashReport, CashReport) {
    let terms = f.terms();
    let events = events(f);
    (
        replay(f, &terms, &events[..2], 60, 60),
        replay(f, &terms, &events, 180, 180),
    )
}
fn extension(f: &Fixture, previous: &CashReport, later: &CashReport) -> Result<CashSet, DcfError> {
    CashSet::from_contract_extension(
        previous,
        later,
        cash_basis(),
        &f.bases,
        &f.currencies,
        DEFAULT_WORK_LIMIT,
    )
}
fn empty_costs(f: &Fixture, n: u32) -> CashSet {
    CashSet::empty_scenario(
        DcfBasis {
            world: f.terms().world,
            cash: cash_basis(),
            unit: f.usd.clone(),
            money: f.basis,
        },
        ScenarioDrawId(id(80_001)),
        ValueSource {
            reference: EvidenceRef { digest: id(n) },
            class: EvidenceClass::Assumed,
        },
        at(0),
        &f.bases,
        &f.currencies,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
}
fn value(
    f: &Fixture,
    cash: &CashSet,
    known: i64,
    units: &FaUnitScales,
) -> Result<DcfValuation, DcfError> {
    discounted_cash_flow(
        &DcfRequest {
            cash,
            rights: &[RightsBundleRef(id(80_002))],
            terminal: &[],
            carry: CarryTreatment::Excluded,
            rate: &RateClaim {
                value: Ratio::ZERO,
                basis: f.basis,
                valuation_at: at(0),
                compounding: Compounding::Annual,
                day_count: DayCount::Act365Fixed,
                source: RateSource::OwnerHurdle,
            },
            rate_source: &ValueSource {
                reference: EvidenceRef { digest: id(80_003) },
                class: EvidenceClass::Derived,
            },
            rate_available_at: at(0),
            horizon_end: at(500),
            as_known_at: at(known),
            require_complete: false,
        },
        &f.bases,
        units,
        &Rounding {
            rule: RoundingRule::HalfEven,
            scale: 2,
            site: RoundingSiteId::new("contract-extension-test").unwrap(),
        },
        DEFAULT_WORK_LIMIT,
    )
}

#[test]
fn genuine_future_installments_enter_once_with_original_occurrence_ids_and_dates() {
    let f = Fixture::new();
    let (previous, later) = reports(&f);
    later.check_replay_extension(&previous).unwrap();
    let cash = extension(&f, &previous, &later).unwrap();
    assert_eq!(previous.totals().actual_cash.mantissa, 30_000);
    assert_eq!(later.totals().actual_cash.mantissa, 100_000);
    assert_eq!(cash.lines().len(), 2);
    assert_eq!(
        cash.lines()
            .iter()
            .map(|line| line.cash.amount.mantissa)
            .sum::<i128>(),
        70_000
    );
    assert_eq!(cash.lines()[0].cash.settlement_at, at(90));
    assert_eq!(cash.lines()[1].cash.settlement_at, at(150));
    for (line, receipt) in cash.lines().iter().zip(&later.receipts()[1..]) {
        assert_eq!(
            line.tag,
            CashTag::Realized {
                occurrence: receipt.source_id()
            }
        );
        assert_eq!(&line.cash, receipt.cash());
    }
    assert_eq!(later.receipts()[0], previous.receipts()[0]);
    let proof = cash.contract_extension().unwrap();
    assert_eq!(proof.previous_replay(), previous.digest());
    assert_eq!(proof.later_replay(), later.digest());
    assert_eq!(proof.cutoff(), at(60));
    assert_eq!(proof.through(), at(180));
    assert_eq!(proof.retained_receipts(), 1);
    assert_eq!(proof.occurrences().len(), 2);
    assert_eq!(
        canonical::encode(&canonical::decode(proof.p8_bytes()).unwrap()).unwrap(),
        proof.p8_bytes()
    );
}

#[test]
fn original_handoff_payment_is_excluded_while_later_actual_payment_is_retained() {
    let f = Fixture::new();
    let terms = f.terms();
    let events = vec![
        f.invoice(1, 0, 101, 10, 0),
        payment(&f, 2, 60, 30_000, 0),
        payment(&f, 3, 90, 70_000, 0),
    ];
    let previous = replay(&f, &terms, &events[..2], 60, 60);
    let later = replay(&f, &terms, &events, 180, 180);
    let cash = extension(&f, &previous, &later).unwrap();
    assert_eq!(cash.lines().len(), 1);
    assert_eq!(cash.lines()[0].cash.amount.mantissa, 70_000);
    assert_eq!(cash.lines()[0].cash.settlement_at, at(90));
}

#[test]
fn newly_introduced_backdated_or_exact_cutoff_receipts_cannot_be_tail_revenue() {
    let f = Fixture::new();
    let terms = f.terms();
    let invoice = f.invoice(1, 0, 101, 10, 0);
    let previous = replay(&f, &terms, std::slice::from_ref(&invoice), 60, 60);
    for day in [30, 60] {
        let later = replay(
            &f,
            &terms,
            &[invoice.clone(), payment(&f, 2, day, 100_000, 0)],
            180,
            180,
        );
        later.check_replay_extension(&previous).unwrap();
        assert_eq!(extension(&f, &previous, &later).unwrap_err().code().0, 108);
    }
}

#[test]
fn partial_principal_and_holdback_releases_conserve_every_receipt() {
    let f = Fixture::new();
    let mut terms = f.terms();
    terms.payment.holdback = Ratio::new(1, 10).unwrap();
    let events = vec![
        f.invoice(1, 0, 101, 10, 0),
        payment(&f, 2, 30, 30_000, 0),
        payment(&f, 3, 90, 60_000, 5_000),
        payment(&f, 4, 150, 0, 5_000),
    ];
    let previous = replay(&f, &terms, &events[..2], 60, 60);
    let later = replay(&f, &terms, &events, 180, 180);
    assert_eq!(previous.totals().open_principal.mantissa, 60_000);
    assert_eq!(previous.totals().held.mantissa, 10_000);
    assert_eq!(later.totals().open_principal.mantissa, 0);
    assert_eq!(later.totals().held.mantissa, 0);
    let cash = extension(&f, &previous, &later).unwrap();
    assert_eq!(
        cash.lines()
            .iter()
            .map(|line| line.cash.amount.mantissa)
            .collect::<Vec<_>>(),
        vec![65_000, 5_000]
    );
}

#[test]
fn a_late_payment_uses_actual_settlement_after_the_contract_operational_window() {
    let f = Fixture::new();
    let terms = f.terms();
    let invoice = f.invoice(1, 0, 101, 10, 0);
    let previous = replay(&f, &terms, std::slice::from_ref(&invoice), 60, 60);
    let later = replay(
        &f,
        &terms,
        &[invoice, payment(&f, 2, 450, 100_000, 0)],
        500,
        500,
    );
    assert_eq!(later.invoices()[0].due_at(), at(60));
    let cash = extension(&f, &previous, &later).unwrap();
    assert_eq!(cash.lines()[0].cash.settlement_at, at(450));
    assert_eq!(
        value(&f, &cash, 500, &f.currencies)
            .unwrap()
            .total()
            .amount
            .mantissa,
        100_000
    );
}

#[test]
fn changed_or_omitted_old_events_are_not_a_replay_extension() {
    let f = Fixture::new();
    let terms = f.terms();
    let original = events(&f);
    let previous = replay(&f, &terms, &original[..2], 60, 60);
    let omitted = vec![original[0].clone(), payment(&f, 3, 90, 70_000, 0)];
    let changed = vec![
        original[0].clone(),
        payment(&f, 2, 30, 40_000, 0),
        payment(&f, 3, 90, 60_000, 0),
    ];
    let mut renamed = original.clone();
    renamed[1].source_id = id(81_000);
    for events in [omitted, changed, renamed] {
        let later = replay(&f, &terms, &events, 180, 180);
        assert_eq!(
            later
                .check_replay_extension(&previous)
                .unwrap_err()
                .code()
                .0,
            214
        );
        assert_eq!(extension(&f, &previous, &later).unwrap_err().code().0, 214);
    }
}

#[test]
fn changed_old_evidence_or_same_time_event_order_also_breaks_the_exact_prefix() {
    let f = Fixture::new();
    let terms = f.terms();
    let events = vec![
        f.event(1, 10, ContractAction::Advance { cash: f.minor(100) }),
        f.event(2, 10, ContractAction::Advance { cash: f.minor(200) }),
    ];
    let previous = replay(&f, &terms, &events, 60, 60);
    let mut changed = events.clone();
    changed[0].evidence.source = EvidenceRef { digest: id(81_001) };
    let reordered = vec![events[1].clone(), events[0].clone()];
    for events in [changed, reordered] {
        let later = replay(&f, &terms, &events, 180, 180);
        assert_eq!(
            later
                .check_replay_extension(&previous)
                .unwrap_err()
                .code()
                .0,
            214
        );
    }
}

#[test]
fn a_new_replay_cannot_replace_original_terms_or_contract_identity() {
    let f = Fixture::new();
    let (previous, _) = reports(&f);
    let mut changed_terms = f.terms();
    changed_terms.payment.net_days = 61;
    let mut changed_contract = f.terms();
    changed_contract.contract = ContractId::new("foreign-contract").unwrap();
    for terms in [changed_terms, changed_contract] {
        let later = replay(&f, &terms, &events(&f), 180, 180);
        assert_eq!(
            later
                .check_replay_extension(&previous)
                .unwrap_err()
                .code()
                .0,
            214
        );
    }
}

#[test]
fn even_unused_product_registry_declarations_cannot_change_across_the_prefix() {
    let f = Fixture::new();
    let mut terms = f.terms();
    terms.form = SaleForm::LumpSumStanding;
    terms.price = ContractPrice::LumpSum {
        amount: f.minor(100_000),
    };
    let event = f.event(
        1,
        0,
        ContractAction::IssueInvoice {
            invoice: id(101),
            basis: InvoiceBasis::Closing { at: at(0) },
            advance_offset: f.minor(0),
        },
    );
    let mut context = f.context();
    context.products = None;
    let previous = replay_contract_cash(
        &CashReplayRequest {
            terms: &terms,
            events: std::slice::from_ref(&event),
            through: at(60),
            as_of: at(60),
        },
        &context,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    let later = replay(&f, &terms, &[event], 180, 180);
    assert_eq!(
        later
            .check_replay_extension(&previous)
            .unwrap_err()
            .code()
            .0,
        214
    );
}

#[test]
fn cumulative_through_and_knowledge_times_must_both_be_monotone() {
    let f = Fixture::new();
    let terms = f.terms();
    let events = vec![f.invoice(1, 0, 101, 10, 0)];
    let previous = replay(&f, &terms, &events, 60, 120);
    for (through, known) in [(30, 180), (90, 90)] {
        let later = replay(&f, &terms, &events, through, known);
        assert_eq!(
            later
                .check_replay_extension(&previous)
                .unwrap_err()
                .code()
                .0,
            108
        );
    }
    previous.check_replay_extension(&previous).unwrap();
}

#[test]
fn distinct_receipts_can_share_documentary_evidence_and_equal_amounts() {
    let f = Fixture::new();
    let terms = f.terms();
    let mut events = vec![
        f.invoice(1, 0, 101, 10, 0),
        payment(&f, 2, 90, 50_000, 0),
        payment(&f, 3, 150, 50_000, 0),
    ];
    let shared = EvidenceRef { digest: id(81_002) };
    events[1].evidence.source = shared;
    events[2].evidence.source = shared;
    let previous = replay(&f, &terms, &events[..1], 60, 60);
    let later = replay(&f, &terms, &events, 180, 180);
    let cash = extension(&f, &previous, &later).unwrap();
    assert_eq!(cash.lines().len(), 2);
    assert_eq!(
        cash.lines()[0].source.reference,
        cash.lines()[1].source.reference
    );
    assert_ne!(cash.lines()[0].tag, cash.lines()[1].tag);
    let merged =
        CashSet::merge_checked(&[&cash], &f.bases, &f.currencies, DEFAULT_WORK_LIMIT).unwrap();
    assert_eq!(
        value(&f, &merged, 180, &f.currencies)
            .unwrap()
            .total()
            .amount
            .mantissa,
        100_000
    );
}

#[test]
fn a_duplicate_source_occurrence_never_becomes_a_checked_later_report() {
    let f = Fixture::new();
    let terms = f.terms();
    let mut events = events(&f);
    events[2].source_id = events[1].source_id;
    let error = replay_contract_cash(
        &CashReplayRequest {
            terms: &terms,
            events: &events,
            through: at(180),
            as_of: at(180),
        },
        &f.context(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap_err();
    assert_eq!(error.code().0, 218);
}

#[test]
fn an_empty_extension_retains_later_knowledge_and_weakest_replay_evidence() {
    let f = Fixture::new();
    let terms = f.terms();
    let invoice = f.invoice(1, 0, 101, 10, 0);
    let previous = replay(&f, &terms, std::slice::from_ref(&invoice), 60, 60);
    let mut recognition = f.event(
        2,
        90,
        ContractAction::Recognize {
            invoice: id(101),
            amount: f.minor(100_000),
        },
    );
    recognition.evidence.class = EvidenceClass::Assertion;
    let later = replay(&f, &terms, &[invoice, recognition], 180, 180);
    let cash = extension(&f, &previous, &later).unwrap();
    assert!(cash.lines().is_empty());
    assert!(cash.contract_extension().unwrap().occurrences().is_empty());
    assert_eq!(
        value(&f, &cash, 179, &f.currencies).unwrap_err().code().0,
        108
    );
    assert_eq!(
        value(&f, &cash, 180, &f.currencies).unwrap().evidence(),
        &EvidenceClass::Assertion
    );
}

#[test]
fn identical_replay_extension_has_zero_rows_and_retains_its_explicit_ancestry() {
    let f = Fixture::new();
    let (previous, _) = reports(&f);
    let cash = extension(&f, &previous, &previous).unwrap();
    assert!(cash.lines().is_empty());
    let proof = cash.contract_extension().unwrap();
    assert_eq!(proof.previous_replay(), proof.later_replay());
    assert_eq!(proof.retained_receipts(), previous.receipts().len());
    assert_eq!(proof.cutoff(), proof.through());
    assert_eq!(
        value(&f, &cash, 60, &f.currencies)
            .unwrap()
            .total()
            .amount
            .mantissa,
        0
    );
}

#[test]
fn extension_provenance_survives_nested_flattening_and_direct_dcf() {
    let f = Fixture::new();
    let (previous, later) = reports(&f);
    let cash = extension(&f, &previous, &later).unwrap();
    let one = empty_costs(&f, 81_010);
    let two = empty_costs(&f, 81_011);
    let merge = |parents: &[&CashSet]| {
        CashSet::merge_checked(parents, &f.bases, &f.currencies, DEFAULT_WORK_LIMIT).unwrap()
    };
    let direct = merge(&[&cash, &one, &two]);
    let prefix = merge(&[&one, &cash]);
    let nested = merge(&[&two, &prefix]);
    assert_eq!(direct, nested);
    let admission = direct
        .merge_proof()
        .unwrap()
        .parents()
        .iter()
        .find(|p| p.kind() == CashAdmissionKind::ContractReplay)
        .unwrap();
    assert_eq!(admission.contract_extension(), cash.contract_extension());
    let proof = cash.contract_extension().unwrap();
    let valuation = value(&f, &cash, 180, &f.currencies).unwrap();
    let input = canonical::decode(valuation.inputs_p8()).unwrap();
    assert_eq!(
        input.get("method").and_then(Value::as_str),
        Some("dated-cash-dcf-v3")
    );
    assert_eq!(
        input.get("contract_cash_extension").unwrap().get("digest"),
        Some(&proof.digest().to_value())
    );
    let merged_value = value(&f, &direct, 180, &f.currencies).unwrap();
    let input = canonical::decode(merged_value.inputs_p8()).unwrap();
    let Some(Value::Array(parents)) = input
        .get("cash_merge")
        .unwrap()
        .get("provenance")
        .unwrap()
        .get("parents")
    else {
        panic!("merged parents")
    };
    assert_eq!(
        parents
            .iter()
            .filter(|parent| parent.get("contract_cash_extension").is_some())
            .count(),
        1
    );
    assert_eq!(merged_value.total().amount.mantissa, 70_000);
}

#[test]
fn original_full_replay_and_any_same_contract_extension_remain_exclusive() {
    let f = Fixture::new();
    let (previous, later) = reports(&f);
    let original =
        CashSet::from_contract(&previous, cash_basis(), &f.bases, &f.currencies).unwrap();
    let full = CashSet::from_contract(&later, cash_basis(), &f.bases, &f.currencies).unwrap();
    let cash = extension(&f, &previous, &later).unwrap();
    let nested =
        CashSet::merge_checked(&[&cash], &f.bases, &f.currencies, DEFAULT_WORK_LIMIT).unwrap();
    for parents in [
        vec![&original, &cash],
        vec![&full, &cash],
        vec![&cash, &cash],
        vec![&nested, &cash],
    ] {
        assert_eq!(
            CashSet::merge_checked(&parents, &f.bases, &f.currencies, DEFAULT_WORK_LIMIT)
                .unwrap_err()
                .code()
                .0,
            218
        );
    }
}

#[test]
fn changed_currency_scales_are_refused_at_construction_merge_and_dcf() {
    let f = Fixture::new();
    let (previous, later) = reports(&f);
    let changed = FaUnitScales::from_rows([(f.usd.clone(), 3)]).unwrap();
    assert_eq!(
        CashSet::from_contract_extension(
            &previous,
            &later,
            cash_basis(),
            &f.bases,
            &changed,
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        115
    );
    let cash = extension(&f, &previous, &later).unwrap();
    assert_eq!(
        CashSet::merge_checked(&[&cash], &f.bases, &changed, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        115
    );
    assert_eq!(value(&f, &cash, 180, &changed).unwrap_err().code().0, 115);
}

#[test]
fn a_replayed_currency_change_cannot_extend_the_original_report() {
    let f = Fixture::new();
    let (previous, _) = reports(&f);
    let mut terms = f.terms();
    let cad = FaUnitRef {
        code: "CAD".into(),
        version: 0,
    };
    if let ContractPrice::Measured { amount, .. } = &mut terms.price {
        amount.unit = cad.clone();
    }
    let mut events = events(&f);
    for event in &mut events {
        match &mut event.action {
            ContractAction::IssueInvoice { advance_offset, .. } => {
                advance_offset.unit = cad.clone()
            }
            ContractAction::Payment {
                principal,
                holdback_release,
                ..
            } => {
                principal.unit = cad.clone();
                holdback_release.unit = cad.clone();
            }
            _ => unreachable!("fixture invoice/payment only"),
        }
    }
    let later = replay(&f, &terms, &events, 180, 180);
    assert_eq!(
        later
            .check_replay_extension(&previous)
            .unwrap_err()
            .code()
            .0,
        115
    );
    assert_eq!(extension(&f, &previous, &later).unwrap_err().code().0, 115);
}

#[test]
fn extension_admission_budget_accounts_for_input_and_proof_bytes_exactly() {
    let f = Fixture::new();
    let (previous, later) = reports(&f);
    let cash = extension(&f, &previous, &later).unwrap();
    let used = cash.contract_extension().unwrap().work_used();
    let bounded = |limit| {
        CashSet::from_contract_extension(
            &previous,
            &later,
            cash_basis(),
            &f.bases,
            &f.currencies,
            limit,
        )
    };
    assert_eq!(bounded(used - 1).unwrap_err().code().0, 242);
    assert_eq!(bounded(used).unwrap(), cash);
    let merged =
        CashSet::merge_checked(&[&cash], &f.bases, &f.currencies, DEFAULT_WORK_LIMIT).unwrap();
    let used = merged.merge_proof().unwrap().work_used();
    assert_eq!(
        CashSet::merge_checked(&[&cash], &f.bases, &f.currencies, used - 1)
            .unwrap_err()
            .code()
            .0,
        242
    );
    assert_eq!(
        CashSet::merge_checked(&[&cash], &f.bases, &f.currencies, used).unwrap(),
        merged
    );
}

#[test]
fn ordinary_unextended_replays_and_merges_retain_their_original_record_shape() {
    let f = Fixture::new();
    let (previous, _) = reports(&f);
    let ordinary =
        CashSet::from_contract(&previous, cash_basis(), &f.bases, &f.currencies).unwrap();
    assert!(ordinary.contract_extension().is_none());
    let valuation = value(&f, &ordinary, 60, &f.currencies).unwrap();
    let input = canonical::decode(valuation.inputs_p8()).unwrap();
    assert_eq!(
        input.get("method").and_then(Value::as_str),
        Some("dated-cash-dcf-v1")
    );
    assert!(input.get("contract_cash_extension").is_none());
    let merged =
        CashSet::merge_checked(&[&ordinary], &f.bases, &f.currencies, DEFAULT_WORK_LIMIT).unwrap();
    assert!(
        merged.merge_proof().unwrap().parents()[0]
            .contract_extension()
            .is_none()
    );
    let input = canonical::decode(merged.merge_proof().unwrap().p8_bytes()).unwrap();
    let Some(Value::Array(parents)) = input.get("admissions").unwrap().get("parents") else {
        panic!("ordinary parents")
    };
    assert!(
        parents
            .iter()
            .all(|p| p.get("contract_cash_extension").is_none())
    );
}
