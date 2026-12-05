#[allow(dead_code)]
#[path = "../examples/contract_cash_probe.rs"]
mod contract_fixture;
#[allow(dead_code)]
#[path = "../examples/physical_cash_probe.rs"]
mod physical_cash_fixture;

use contract_fixture::{Fixture, at, id};
use fforest_core::{
    canonical::{self, Canonical},
    ids::{
        ContinuationDigest, ContractId, EvidenceRef, RightsBundleRef, RoundingSiteId,
        ScenarioDrawId, SupportRef, TenantId, TruthCommitment, WorldKind,
    },
    money::{
        Compounding, DatedCash, DayCount, FaUnitScales, Financing, MoneyBasis, PriceLevel,
        RateClaim, RateSource, Rounding, RoundingRule, TaxBasis, wide::DEFAULT_WORK_LIMIT,
    },
    units::{EvidenceClass, Ratio},
};
use fforest_market::{
    contracts::ContractAction,
    value::{CashBasis, dcf::*},
};

struct Case {
    f: Fixture,
}
impl Case {
    fn new() -> Self {
        Self { f: Fixture::new() }
    }
    fn basis(&self) -> DcfBasis {
        DcfBasis {
            world: self.f.terms().world,
            cash: CashBasis {
                support: SupportRef(id(700)),
                per: None,
            },
            unit: self.f.usd.clone(),
            money: self.f.basis,
        }
    }
    fn source(&self, n: u32, class: EvidenceClass) -> ValueSource {
        ValueSource {
            reference: EvidenceRef { digest: id(n) },
            class,
        }
    }
    fn draw(&self) -> ScenarioDrawId {
        ScenarioDrawId(id(701))
    }
    fn line(&self, contribution: u32, cents: i128) -> CashLine {
        CashLine {
            cash: DatedCash {
                amount: self.f.minor(cents),
                settlement_at: at(30),
            },
            available_at: at(0),
            source: self.source(contribution, EvidenceClass::Derived),
            tag: CashTag::Scenario { draw: self.draw() },
            purpose: CashPurpose::Operating,
        }
    }
    fn costs(&self, declaration: u32, lines: Vec<CashLine>) -> CashSet {
        CashSet::scenario_costs(
            self.basis(),
            self.draw(),
            lines,
            self.source(declaration, EvidenceClass::Derived),
            at(0),
            &self.f.bases,
            &self.f.currencies,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
    }
    fn empty(&self, declaration: u32, day: i64, class: EvidenceClass) -> CashSet {
        CashSet::empty_scenario(
            self.basis(),
            self.draw(),
            self.source(declaration, class),
            at(day),
            &self.f.bases,
            &self.f.currencies,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
    }
    fn contract(&self, name: &str, event: u32, cents: Option<i128>) -> CashSet {
        let mut terms = self.f.terms();
        terms.contract = ContractId::new(name).unwrap();
        let events: Vec<_> = cents
            .map(|cash| {
                self.f.event(
                    event,
                    30,
                    ContractAction::Advance {
                        cash: self.f.minor(cash),
                    },
                )
            })
            .into_iter()
            .collect();
        let report = self.f.replay(&terms, &events).unwrap();
        CashSet::from_contract(
            &report,
            self.basis().cash,
            &self.f.bases,
            &self.f.currencies,
        )
        .unwrap()
    }
    fn merge(&self, parents: &[&CashSet]) -> Result<CashSet, DcfError> {
        CashSet::merge_checked(
            parents,
            &self.f.bases,
            &self.f.currencies,
            DEFAULT_WORK_LIMIT,
        )
    }
    fn value(
        &self,
        cash: &CashSet,
        known_day: i64,
        complete: bool,
        terminal: &[TerminalMark],
        units: &FaUnitScales,
    ) -> Result<DcfValuation, DcfError> {
        let rate = RateClaim {
            value: Ratio::ZERO,
            basis: self.f.basis,
            valuation_at: at(0),
            compounding: Compounding::Annual,
            day_count: DayCount::Act365Fixed,
            source: RateSource::OwnerHurdle,
        };
        discounted_cash_flow(
            &DcfRequest {
                cash,
                rights: &[RightsBundleRef(id(702))],
                terminal,
                carry: CarryTreatment::Excluded,
                rate: &rate,
                rate_source: &self.source(703, EvidenceClass::Derived),
                rate_available_at: at(0),
                horizon_end: at(365),
                as_known_at: at(known_day),
                require_complete: complete,
            },
            &self.f.bases,
            units,
            &Rounding {
                rule: RoundingRule::HalfEven,
                scale: 2,
                site: RoundingSiteId::new("cash-merge-test").unwrap(),
            },
            DEFAULT_WORK_LIMIT,
        )
    }
}

#[test]
fn owner_receipts_and_expenses_reach_one_partial_value_with_all_sources_retained() {
    let c = Case::new();
    let a = c.contract("first-owner-sale", 1, Some(1000));
    let b = c.contract("second-owner-sale", 2, Some(1000));
    let costs = c.costs(710, vec![c.line(711, -125), c.line(712, -125)]);
    let cash = c.merge(&[&a, &b, &costs]).unwrap();
    assert_eq!(cash.lines().len(), 4);
    assert_eq!(
        cash.lines()
            .iter()
            .map(|l| l.cash.amount.mantissa)
            .sum::<i128>(),
        1750
    );
    assert_eq!(cash.replay(), None);
    assert_eq!(cash.scenario_projection(), None);
    assert_eq!(cash.admitted_currency_scale(), Some(2));
    assert_eq!(cash.admitted_scenario_draw(), Some(c.draw()));
    let proof = cash.merge_proof().unwrap();
    assert_eq!(proof.parents().len(), 3);
    assert!(
        proof
            .parents()
            .iter()
            .any(|p| Some(p.reference()) == a.replay())
    );
    assert!(
        proof
            .parents()
            .iter()
            .any(|p| Some(p.reference()) == b.replay())
    );
    assert!(
        proof
            .parents()
            .iter()
            .any(|p| p.kind() == CashAdmissionKind::ScenarioCosts
                && p.declaration().unwrap().reference.digest == id(710))
    );
    assert_eq!(proof.available_at(), at(365));
    let value = c.value(&cash, 365, false, &[], &c.f.currencies).unwrap();
    assert_eq!(value.total().amount.mantissa, 1750);
    assert!(matches!(
        value.coverage(),
        ValueCoverage::PartialValue { .. }
    ));
    let input = canonical::decode(value.inputs_p8()).unwrap();
    assert_eq!(
        input.get("method"),
        Some(&canonical::Value::str("dated-cash-dcf-v3"))
    );
    assert_eq!(
        input.get("cash_merge").unwrap().get("digest"),
        Some(&proof.digest().to_value())
    );
}

#[test]
fn original_leaf_provenance_and_bytes_do_not_depend_on_order_or_union_grouping() {
    let c = Case::new();
    let a = c.contract("a", 1, Some(1000));
    let b = c.costs(720, vec![c.line(721, -5)]);
    let d = c.empty(722, 400, EvidenceClass::Assertion);
    let direct = c.merge(&[&a, &b, &d]).unwrap();
    let ab = c.merge(&[&b, &a]).unwrap();
    let nested = c.merge(&[&d, &ab]).unwrap();
    assert_eq!(direct, nested);
    let proof = direct.merge_proof().unwrap();
    assert_eq!(proof.parents().len(), 3);
    assert_eq!(proof.evidence(), &EvidenceClass::Assertion);
    assert_eq!(proof.available_at(), at(400));
    assert_eq!(
        canonical::encode(&canonical::decode(proof.p8_bytes()).unwrap()).unwrap(),
        proof.p8_bytes()
    );
    assert_eq!(
        c.value(&direct, 399, false, &[], &c.f.currencies)
            .unwrap_err()
            .code()
            .0,
        108
    );
    assert_eq!(
        c.value(&direct, 400, false, &[], &c.f.currencies)
            .unwrap()
            .evidence(),
        &EvidenceClass::Assertion
    );
}

#[test]
fn duplicate_parent_and_any_nested_leaf_overlap_refuse_instead_of_adding_cash() {
    let c = Case::new();
    let a = c.costs(730, vec![c.line(731, -5)]);
    let b = c.costs(732, vec![c.line(733, -5)]);
    let d = c.empty(734, 0, EvidenceClass::Assumed);
    let ab = c.merge(&[&a, &b]).unwrap();
    let bd = c.merge(&[&b, &d]).unwrap();
    for parents in [vec![&a, &a], vec![&ab, &a], vec![&ab, &bd], vec![&d, &d]] {
        assert_eq!(c.merge(&parents).unwrap_err().code().0, 218);
    }
}

#[test]
fn cumulative_contract_snapshots_conflict_even_with_different_replay_ids_or_no_receipts() {
    let c = Case::new();
    let a = c.contract("cumulative", 1, None);
    let b = c.contract("cumulative", 2, Some(1000));
    assert_ne!(a.replay(), b.replay());
    assert!(a.lines().is_empty());
    assert_eq!(c.merge(&[&a, &b]).unwrap_err().code().0, 218);
    let mut terms = c.f.terms();
    terms.contract = ContractId::new("cumulative").unwrap();
    let report =
        c.f.replay(&terms, &[c.f.invoice(8, 0, 200, 10, 0)])
            .unwrap();
    let invoice_only =
        CashSet::from_contract(&report, c.basis().cash, &c.f.bases, &c.f.currencies).unwrap();
    assert!(invoice_only.lines().is_empty());
    assert_eq!(c.merge(&[&a, &invoice_only]).unwrap_err().code().0, 218);
}

#[test]
fn one_actual_receipt_cannot_be_relabelled_under_two_contracts() {
    let c = Case::new();
    let a = c.contract("original", 1, Some(1000));
    let b = c.contract("relabelled", 1, Some(1000));
    assert_ne!(a.replay(), b.replay());
    assert_eq!(c.merge(&[&a, &b]).unwrap_err().code().0, 218);
}

#[test]
fn revised_aggregate_sources_cannot_reintroduce_the_same_cost_contribution() {
    let c = Case::new();
    let a = c.costs(740, vec![c.line(741, -10)]);
    let same_cost = c.costs(742, vec![c.line(741, -20)]);
    let same_declaration = c.costs(740, vec![c.line(743, -20)]);
    assert_ne!(a.scenario_projection(), same_cost.scenario_projection());
    assert_eq!(c.merge(&[&a, &same_cost]).unwrap_err().code().0, 218);
    assert_eq!(c.merge(&[&a, &same_declaration]).unwrap_err().code().0, 218);
}

#[test]
fn zero_cut_hold_has_real_provenance_and_remains_incomplete_inventory_value() {
    let c = Case::new();
    let empty = c.empty(750, 40, EvidenceClass::Assertion);
    let cash = c.merge(&[&empty]).unwrap();
    assert!(cash.lines().is_empty());
    assert_eq!(cash.admitted_scenario_draw(), Some(c.draw()));
    let parent = &cash.merge_proof().unwrap().parents()[0];
    assert_eq!(parent.rows(), 0);
    assert_eq!(parent.declaration().unwrap().reference.digest, id(750));
    assert_eq!(
        c.value(&cash, 39, false, &[], &c.f.currencies)
            .unwrap_err()
            .code()
            .0,
        108
    );
    let value = c.value(&cash, 40, false, &[], &c.f.currencies).unwrap();
    assert_eq!(value.total().amount.mantissa, 0);
    assert_eq!(value.evidence(), &EvidenceClass::Assertion);
    assert!(matches!(
        value.coverage(),
        ValueCoverage::PartialValue { .. }
    ));
    assert_eq!(
        c.value(&cash, 40, true, &[], &c.f.currencies)
            .unwrap_err()
            .code()
            .0,
        190
    );
}

#[test]
fn even_empty_scenarios_cannot_mix_draws_or_accept_an_unrelated_terminal_draw() {
    let c = Case::new();
    let a = c.empty(760, 0, EvidenceClass::Assumed);
    let b = CashSet::empty_scenario(
        c.basis(),
        ScenarioDrawId(id(761)),
        c.source(762, EvidenceClass::Assumed),
        at(0),
        &c.f.bases,
        &c.f.currencies,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(c.merge(&[&a, &b]).unwrap_err().code().0, 123);
    let mark = TerminalMark {
        rights: vec![RightsBundleRef(id(702))],
        at: at(365),
        amount: c.f.minor(0),
        continuation: ContinuationDigest(id(763)),
        draw: Some(ScenarioDrawId(id(761))),
        carry: CarryTreatment::Excluded,
        available_at: at(0),
        source: c.source(764, EvidenceClass::Assumed),
    };
    assert_eq!(
        c.value(&a, 0, true, std::slice::from_ref(&mark), &c.f.currencies)
            .unwrap_err()
            .code()
            .0,
        123
    );
    let merged = c.merge(&[&a]).unwrap();
    assert_eq!(
        c.value(&merged, 0, true, &[mark], &c.f.currencies)
            .unwrap_err()
            .code()
            .0,
        123
    );
}

#[test]
fn total_support_world_truth_unit_and_economic_basis_are_never_implicitly_converted() {
    let mut c = Case::new();
    let a = c.empty(770, 0, EvidenceClass::Assumed);
    let different_money =
        c.f.bases
            .intern(MoneyBasis {
                level: PriceLevel::Nominal,
                tax: TaxBasis::PreTax,
                financing: Financing::Levered,
            })
            .unwrap();
    for change in 0..4 {
        let mut basis = c.basis();
        match change {
            0 => basis.cash.support = SupportRef(id(771)),
            1 => {
                if let WorldKind::Sim { truth, .. } = &mut basis.world {
                    *truth = TruthCommitment::new(
                        truth.family(),
                        id(772),
                        truth.sealed_classes().to_vec(),
                        truth.sealer().clone(),
                    )
                    .unwrap();
                }
            }
            2 => basis.unit.version = 1,
            _ => basis.money = different_money,
        }
        let b = CashSet::empty_scenario(
            basis,
            c.draw(),
            c.source(773 + change, EvidenceClass::Assumed),
            at(0),
            &c.f.bases,
            &c.f.currencies,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        assert_eq!(c.merge(&[&a, &b]).unwrap_err().code().0, 102);
    }
}

#[test]
fn frozen_scale_survives_both_empty_and_nested_merges() {
    let c = Case::new();
    let a = c.empty(780, 0, EvidenceClass::Assumed);
    let changed = FaUnitScales::from_rows([(c.f.usd.clone(), 3)]).unwrap();
    let b = CashSet::empty_scenario(
        c.basis(),
        c.draw(),
        c.source(781, EvidenceClass::Assumed),
        at(0),
        &c.f.bases,
        &changed,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_eq!(c.merge(&[&a, &b]).unwrap_err().code().0, 115);
    assert_eq!(
        CashSet::merge_checked(&[&a, &b], &c.f.bases, &changed, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        115
    );
    let merged = c.merge(&[&a]).unwrap();
    assert_eq!(
        c.value(&merged, 0, false, &[], &changed)
            .unwrap_err()
            .code()
            .0,
        115
    );
}

#[test]
fn unchecked_supplied_cash_and_empty_parent_rosters_cannot_acquire_checked_lineage() {
    let c = Case::new();
    let raw = CashSet::supplied(c.basis(), vec![]);
    assert_eq!(c.merge(&[&raw]).unwrap_err().code().0, 218);
    assert_eq!(c.merge(&[]).unwrap_err().code().0, 218);
    let a = c.empty(790, 0, EvidenceClass::Assumed);
    assert!(c.merge(&vec![&a; MAX_CASH_MERGE_PARENTS + 1]).is_err());
}

#[test]
fn supplied_expense_admission_refuses_income_realized_tags_duplicate_sources_and_future_evidence() {
    let c = Case::new();
    for case in 0..7 {
        let mut rows = vec![c.line(800, -5)];
        let mut basis = c.basis();
        match case {
            0 => rows[0].cash.amount.mantissa = 1,
            1 => {
                rows[0].tag = CashTag::Realized {
                    occurrence: id(801),
                }
            }
            2 => {
                rows[0].tag = CashTag::Scenario {
                    draw: ScenarioDrawId(id(802)),
                }
            }
            3 => rows.push(rows[0].clone()),
            4 => rows[0].available_at = at(1),
            5 => {
                rows[0].purpose = CashPurpose::Disposal {
                    rights: vec![RightsBundleRef(id(702))],
                }
            }
            _ => {
                basis.world = WorldKind::Real {
                    tenant: TenantId::new("actual-owner").unwrap(),
                }
            }
        }
        assert!(
            CashSet::scenario_costs(
                basis,
                c.draw(),
                rows,
                c.source(803, EvidenceClass::Derived),
                at(0),
                &c.f.bases,
                &c.f.currencies,
                DEFAULT_WORK_LIMIT
            )
            .is_err()
        );
    }
    let cash = c.costs(804, vec![c.line(805, 0)]);
    assert_eq!(
        c.value(&cash, 0, false, &[], &c.f.currencies)
            .unwrap()
            .evidence(),
        &EvidenceClass::Assumed
    );
}

#[test]
fn explicit_carry_costs_survive_merge_and_require_the_existing_dcf_carry_choice() {
    let c = Case::new();
    let mut row = c.line(810, -10);
    row.purpose = CashPurpose::Carry;
    let costs = c.costs(811, vec![row]);
    let cash = c.merge(&[&costs]).unwrap();
    assert_eq!(cash.lines()[0].purpose, CashPurpose::Carry);
    assert_eq!(
        c.value(&cash, 0, false, &[], &c.f.currencies)
            .unwrap_err()
            .code()
            .0,
        110
    );
}

#[test]
fn same_physical_wood_cannot_be_added_twice_under_alternative_owner_prices() {
    let mut f = physical_cash_fixture::Fixture::new();
    let original = f.project().unwrap();
    f.sales[0].prices[0].amount = f.market.money(2_000);
    let repriced = f.project().unwrap();
    assert_ne!(original.inputs(), repriced.inputs());
    assert_eq!(
        CashSet::merge_checked(
            &[original.cash(), repriced.cash()],
            &f.market.bases,
            &f.market.currencies,
            DEFAULT_WORK_LIMIT
        )
        .unwrap_err()
        .code()
        .0,
        218
    );
}

#[test]
fn projected_sale_and_actual_contract_receipts_cannot_double_count_across_lanes() {
    let f = physical_cash_fixture::Fixture::new();
    let projected = f.project().unwrap();
    let contract = Fixture::new();
    let mut terms = contract.terms();
    terms.world = projected.cash().basis().world.clone();
    let report = contract
        .replay(
            &terms,
            &[contract.event(
                1,
                30,
                ContractAction::Advance {
                    cash: contract.minor(1000),
                },
            )],
        )
        .unwrap();
    let actual = CashSet::from_contract(
        &report,
        projected.cash().basis().cash.clone(),
        &contract.bases,
        &contract.currencies,
    )
    .unwrap();
    assert_eq!(actual.basis(), projected.cash().basis());
    let nested = CashSet::merge_checked(
        &[projected.cash()],
        &f.market.bases,
        &f.market.currencies,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    for forecast in [projected.cash(), &nested] {
        let error = CashSet::merge_checked(
            &[forecast, &actual],
            &f.market.bases,
            &f.market.currencies,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap_err();
        assert_eq!(error.code().0, 218);
        assert!(error.to_string().contains("disjoint-contribution proof"));
    }
}

#[test]
fn bounded_merge_is_all_or_none_and_its_exact_admission_budget_replays() {
    let c = Case::new();
    let a = c.costs(820, vec![c.line(821, -5)]);
    let b = c.empty(822, 0, EvidenceClass::Assumed);
    let merged = c.merge(&[&a, &b]).unwrap();
    let used = merged.merge_proof().unwrap().work_used();
    assert_eq!(
        CashSet::merge_checked(&[&a, &b], &c.f.bases, &c.f.currencies, used).unwrap(),
        merged
    );
    assert_eq!(
        CashSet::merge_checked(&[&a, &b], &c.f.bases, &c.f.currencies, used - 1)
            .unwrap_err()
            .code()
            .0,
        242
    );
    assert_eq!(
        CashSet::empty_scenario(
            c.basis(),
            c.draw(),
            c.source(823, EvidenceClass::Assumed),
            at(0),
            &c.f.bases,
            &c.f.currencies,
            0
        )
        .unwrap_err()
        .code()
        .0,
        242
    );
    assert_eq!(a.lines().len(), 1);
    assert!(b.lines().is_empty());
}
