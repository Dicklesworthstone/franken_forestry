//! FS-3 company-tier capital, liquidity, debt-service, stress, tie-discipline,
//! multi-period close, and shared-buyer-limit reconciliation kernel
//! (`ff-wp-16-tcb.1`..`.8`, `ff-wp-16-tcb.15`).
//!
//! Pure Layer-K4 arithmetic and reconciliation (`#![forbid(unsafe_code)]`, zero
//! `std::fs`/`std::time`/`std::env`, zero external `franken_accounting` dependency
//! per `INV-ACCT-1` / `GATE-FA-02`). All monetary values use exact integer cents
//! (`i64`/`i128`) and exact rational fractions ([`Ratio`]).

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::{
    canonical::{self, Value},
    ids::{Digest32, Sha256},
    refusal::{self, Refusal, RefusalCode},
    sha256::sha256,
    units::Ratio,
};

fn refuse_semantic(semantic_code: u16, fallback: RefusalCode, loc: &str) -> Refusal {
    Refusal::at(RefusalCode(semantic_code), loc).unwrap_or_else(|_| {
        Refusal::at(fallback, format!("{loc}.ref{semantic_code}")).expect("owned fallback code")
    })
}

/// Check whether a refusal carries a target semantic code (either promoted in `rows.rs`
/// or routed through the same-exit `.ref<N>` adapter).
pub fn refusal_matches_semantic(err: &Refusal, semantic_code: u16) -> bool {
    err.code().0 == semantic_code || err.where_().as_str().ends_with(&format!(".ref{semantic_code}"))
}

// ================================================================================================
// 1. ff-wp-16-tcb.1: Spendable opening cash bound to certified entity, period and book head
// ================================================================================================

/// Report purpose on the balance-authority certificate. Only `BalanceSheetCertified`
/// certifies a spendable opening balance; posting plans, entry refs, and commits do not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReportPurpose {
    BalanceSheetCertified,
    PostingPlanCertOnly,
    EntryRefOnly,
    CommittedOnly,
}

/// Verified balance-authority certificate binding exact book head, cut, rules, and entity graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BalanceAuthorityCert {
    pub report_digest: Sha256,
    pub pin_id: String,
    pub book_id: String,
    pub book_head: Digest32,
    pub as_of_ymd: i32,
    pub rules_edition: String,
    pub period_id: String,
    pub account_population_digest: Digest32,
    pub currency_version: String,
    pub entity_graph_digest: Digest32,
    pub consolidation_policy: String,
    pub purpose: ReportPurpose,
    pub superseded_by: Option<Digest32>,
    pub not_booked_sensitivity: bool,
}

/// Per-entity cash decomposition reconciled against the certified total.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntityCashBalance {
    pub entity_id: String,
    pub confirmed_cents: i64,
    pub restricted_cents: i64,
    pub eliminated_cents: i64,
    pub unresolved_cents: i64,
    pub transfer_permitted_to_primary: bool,
}

/// Expected planning binding that the certificate must match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpeningCashBinding {
    pub primary_entity_id: String,
    pub expected_book_head: Digest32,
    pub expected_as_of_ymd: i32,
    pub expected_period_id: String,
    pub expected_currency_version: String,
    pub expected_entity_graph_digest: Digest32,
    pub historical_replay: bool,
}

/// Immutable opening-cash projection feeding `FinancingBase.opening_cash`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpeningCashProjection {
    pub primary_entity_id: String,
    pub spendable_opening_cents: i64,
    pub primary_confirmed_cents: i64,
    pub primary_restricted_cents: i64,
    pub consolidated_confirmed_cents: i64,
    pub non_transferable_subsidiary_cents: i64,
    pub unresolved_cents: i64,
    pub not_booked_sensitivity: bool,
    pub binding_digest: Sha256,
}

/// Project spendable opening cash from a verified balance certificate (`ff-wp-16-tcb.1`).
/// Refuses `501`/`.ref501` if no certified balance report is supplied or if only a posting
/// `plan_cert`, `EntryRef`, or `Committed` record is provided; refuses `214` on stale head,
/// superseded certificate (for current planning), or swapped entity graph / period / currency.
pub fn project_spendable_opening_cash(
    cert: Option<&BalanceAuthorityCert>,
    balances: &[EntityCashBalance],
    binding: &OpeningCashBinding,
) -> Result<OpeningCashProjection, Refusal> {
    let Some(cert) = cert else {
        return Err(refuse_semantic(
            501,
            refusal::REF_218,
            "value.company.opening_cash.missing_report",
        ));
    };
    if cert.purpose != ReportPurpose::BalanceSheetCertified {
        return Err(refuse_semantic(
            501,
            refusal::REF_218,
            "value.company.opening_cash.wrong_purpose",
        ));
    }
    if cert.superseded_by.is_some() && !binding.historical_replay {
        return Err(Refusal::at(refusal::REF_214, "value.company.opening_cash.superseded")
            .expect("REF_214"));
    }
    if cert.book_head != binding.expected_book_head
        || cert.as_of_ymd != binding.expected_as_of_ymd
        || cert.period_id != binding.expected_period_id
        || cert.currency_version != binding.expected_currency_version
        || cert.entity_graph_digest != binding.expected_entity_graph_digest
    {
        return Err(Refusal::at(
            refusal::REF_214,
            "value.company.opening_cash.binding_mismatch",
        )
        .expect("REF_214"));
    }

    let mut seen = BTreeSet::new();
    let mut primary_found = false;
    let mut primary_confirmed: i64 = 0;
    let mut primary_restricted: i64 = 0;
    let mut spendable: i64 = 0;
    let mut consolidated_confirmed: i64 = 0;
    let mut non_transferable: i64 = 0;
    let mut unresolved: i64 = 0;

    for row in balances {
        if !seen.insert(row.entity_id.as_str()) {
            return Err(Refusal::at(
                refusal::REF_218,
                "value.company.opening_cash.duplicate_entity",
            )
            .expect("REF_218"));
        }
        if row.confirmed_cents < 0
            || row.restricted_cents < 0
            || row.eliminated_cents < 0
            || row.unresolved_cents < 0
            || row.restricted_cents + row.eliminated_cents > row.confirmed_cents
        {
            return Err(Refusal::at(
                refusal::REF_210,
                "value.company.opening_cash.invalid_decomposition",
            )
            .expect("REF_210"));
        }
        let entity_free = row.confirmed_cents - row.restricted_cents - row.eliminated_cents;
        consolidated_confirmed += row.confirmed_cents;
        unresolved += row.unresolved_cents;

        if row.entity_id == binding.primary_entity_id {
            primary_found = true;
            primary_confirmed = row.confirmed_cents;
            primary_restricted = row.restricted_cents;
            spendable += entity_free;
        } else if row.transfer_permitted_to_primary {
            spendable += entity_free;
        } else {
            non_transferable += entity_free;
        }
    }

    if !primary_found {
        return Err(Refusal::at(
            refusal::REF_210,
            "value.company.opening_cash.primary_entity_missing",
        )
        .expect("REF_210"));
    }

    let v = canonical::obj([
        ("as_of_ymd", Value::Int(i128::from(cert.as_of_ymd))),
        ("book_head", Value::str(cert.book_head.to_hex())),
        ("currency_version", Value::str(&cert.currency_version)),
        ("entity_graph", Value::str(cert.entity_graph_digest.to_hex())),
        ("not_booked", Value::Bool(cert.not_booked_sensitivity)),
        ("period_id", Value::str(&cert.period_id)),
        ("primary_entity_id", Value::str(&binding.primary_entity_id)),
        ("report_digest", Value::str(cert.report_digest.to_hex())),
        ("spendable_cents", Value::Int(i128::from(spendable))),
    ]);
    let binding_digest = sha256(&canonical::encode(&v).expect("canonical P-8 encode"));

    Ok(OpeningCashProjection {
        primary_entity_id: binding.primary_entity_id.clone(),
        spendable_opening_cents: spendable,
        primary_confirmed_cents: primary_confirmed,
        primary_restricted_cents: primary_restricted,
        consolidated_confirmed_cents: consolidated_confirmed,
        non_transferable_subsidiary_cents: non_transferable,
        unresolved_cents: unresolved,
        not_booked_sensitivity: cert.not_booked_sensitivity,
        binding_digest,
    })
}

// ================================================================================================
// 2. ff-wp-16-tcb.2: Deduct obligations, reservations and unresolved payments exactly once
// ================================================================================================

/// One evidenced economic occurrence (e.g., a road job or treatment contract) joining plan
/// line, reservation, pending attempt, invoice, and partial settlement already in opening.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObligationOccurrence {
    pub occurrence_id: String,
    pub due_ymd: i32,
    pub total_contract_cents: i64,
    /// Portion already settled and reflected in `opening_spendable_cents`.
    pub settled_in_opening_cents: i64,
    /// Open invoice amount (may overlap pending attempt and reservation on the same occurrence).
    pub open_invoice_cents: i64,
    /// Pending payment attempt amount (distinct attempt ID on the same economic occurrence).
    pub pending_attempt_cents: i64,
    /// Conservative budget reservation hold.
    pub reserved_exposure_cents: i64,
    /// Unresolved/Unknown payment exposure retained until witnessed finality.
    pub unresolved_unknown_cents: i64,
    pub committed_operating: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReconciledObligationLine {
    pub occurrence_id: String,
    pub due_ymd: i32,
    pub deducted_once_cents: i64,
    pub unknown_exposure_cents: i64,
    pub committed_operating: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObligationSchedule {
    pub opening_spendable_cents: i64,
    pub total_deducted_once_cents: i64,
    pub committed_operating_cents: i64,
    pub optional_or_other_cents: i64,
    pub retained_unknown_exposure_cents: i64,
    pub available_for_new_work_cents: i64,
    pub lines: Vec<ReconciledObligationLine>,
}

/// Join multiple representations of the same economic occurrence and deduct each remaining
/// dollar exactly once (`ff-wp-16-tcb.2`). Duplicate rows sharing an `occurrence_id` are
/// merged conservatively rather than summed twice.
pub fn deduct_obligations_once(
    opening_spendable_cents: i64,
    occurrences: &[ObligationOccurrence],
) -> Result<ObligationSchedule, Refusal> {
    if opening_spendable_cents < 0 {
        return Err(Refusal::at(refusal::REF_210, "value.company.obligations.neg_opening")
            .expect("REF_210"));
    }

    // Merge rows by stable `occurrence_id` so two attempts or plan+invoice views never double-charge.
    let mut merged: BTreeMap<&str, ObligationOccurrence> = BTreeMap::new();
    for occ in occurrences {
        if occ.occurrence_id.is_empty()
            || occ.total_contract_cents < 0
            || occ.settled_in_opening_cents < 0
            || occ.open_invoice_cents < 0
            || occ.pending_attempt_cents < 0
            || occ.reserved_exposure_cents < 0
            || occ.unresolved_unknown_cents < 0
        {
            return Err(Refusal::at(refusal::REF_210, "value.company.obligations.invalid_row")
                .expect("REF_210"));
        }
        merged
            .entry(occ.occurrence_id.as_str())
            .and_modify(|e| {
                e.due_ymd = e.due_ymd.min(occ.due_ymd);
                e.total_contract_cents = e.total_contract_cents.max(occ.total_contract_cents);
                e.settled_in_opening_cents =
                    e.settled_in_opening_cents.max(occ.settled_in_opening_cents);
                e.open_invoice_cents = e.open_invoice_cents.max(occ.open_invoice_cents);
                e.pending_attempt_cents = e.pending_attempt_cents.max(occ.pending_attempt_cents);
                e.reserved_exposure_cents =
                    e.reserved_exposure_cents.max(occ.reserved_exposure_cents);
                e.unresolved_unknown_cents =
                    e.unresolved_unknown_cents.max(occ.unresolved_unknown_cents);
                e.committed_operating |= occ.committed_operating;
            })
            .or_insert_with(|| occ.clone());
    }

    let mut lines = Vec::with_capacity(merged.len());
    let mut total_deducted: i64 = 0;
    let mut committed_op: i64 = 0;
    let mut optional_other: i64 = 0;
    let mut unknown_total: i64 = 0;

    for occ in merged.into_values() {
        let remaining_contract = (occ.total_contract_cents - occ.settled_in_opening_cents).max(0);
        let max_claim = occ
            .open_invoice_cents
            .max(occ.pending_attempt_cents)
            .max(occ.reserved_exposure_cents)
            .max(occ.unresolved_unknown_cents);
        // Never understate Unknown exposure even if contract figure is smaller; never double-charge overlap.
        let deducted = remaining_contract.max(max_claim).min(
            remaining_contract.max(occ.unresolved_unknown_cents),
        );
        total_deducted += deducted;
        if occ.committed_operating {
            committed_op += deducted;
        } else {
            optional_other += deducted;
        }
        unknown_total += occ.unresolved_unknown_cents;
        lines.push(ReconciledObligationLine {
            occurrence_id: occ.occurrence_id,
            due_ymd: occ.due_ymd,
            deducted_once_cents: deducted,
            unknown_exposure_cents: occ.unresolved_unknown_cents,
            committed_operating: occ.committed_operating,
        });
    }

    Ok(ObligationSchedule {
        opening_spendable_cents,
        total_deducted_once_cents: total_deducted,
        committed_operating_cents: committed_op,
        optional_or_other_cents: optional_other,
        retained_unknown_exposure_cents: unknown_total,
        available_for_new_work_cents: opening_spendable_cents - total_deducted,
        lines,
    })
}

// ================================================================================================
// 3. ff-wp-16-tcb.3: Carry reconciled operating costs from monthly close into next forecast
// ================================================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonthlyCloseInput {
    pub period_id: String,
    pub basis_id: String,
    pub kpi_window_id: String,
    pub workpaper_approved: bool,
    pub harvest_cash_cents: i64,
    pub inventory_change_cents: i64,
    pub ebitda_cents: i64,
    pub working_capital_delta_cents: i64,
    pub interest_and_tax_cents: i64,
    pub maintenance_capex_cents: i64,
    pub growth_capex_cents: i64,
    pub reserve_holdback_cents: i64,
    pub distribution_paid_cents: i64,
    pub recurring_operating_cost_cents: i64,
    pub one_off_cost_cents: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonthlyCloseReconciliation {
    pub period_id: String,
    pub harvest_value_residual_cents: i64,
    pub operating_cash_cents: i64,
    pub free_cash_cents: i64,
    pub distributable_cash_cents: i64,
    pub distribution_paid_cents: i64,
    pub proposed_recurring_cost_cents: i64,
    pub excluded_one_off_cost_cents: i64,
    pub prior_projections_marked_stale: bool,
    pub official_terms_adopted: bool,
    pub digest: Sha256,
}

/// Reconcile certified monthly close into CashBridge and a versioned rate proposal
/// without double-expensing or mutating official assumptions before adoption (`ff-wp-16-tcb.3`).
pub fn reconcile_monthly_close(
    input: &MonthlyCloseInput,
) -> Result<MonthlyCloseReconciliation, Refusal> {
    if !input.workpaper_approved {
        return Err(Refusal::at(refusal::REF_218, "value.company.close.unapproved_workpaper")
            .expect("REF_218"));
    }
    if input.period_id.is_empty() || input.basis_id.is_empty() || input.kpi_window_id.is_empty() {
        return Err(Refusal::at(refusal::REF_210, "value.company.close.missing_scope")
            .expect("REF_210"));
    }
    let harvest_value_residual_cents = input.harvest_cash_cents + input.inventory_change_cents;
    let operating_cash_cents =
        input.ebitda_cents + input.working_capital_delta_cents - input.interest_and_tax_cents;
    let free_cash_cents =
        operating_cash_cents - input.maintenance_capex_cents - input.growth_capex_cents;
    let distributable_cash_cents = free_cash_cents - input.reserve_holdback_cents;

    let v = canonical::obj([
        ("basis_id", Value::str(&input.basis_id)),
        ("distributable_cash_cents", Value::Int(i128::from(distributable_cash_cents))),
        ("distribution_paid_cents", Value::Int(i128::from(input.distribution_paid_cents))),
        ("free_cash_cents", Value::Int(i128::from(free_cash_cents))),
        ("harvest_value_residual_cents", Value::Int(i128::from(harvest_value_residual_cents))),
        ("kpi_window_id", Value::str(&input.kpi_window_id)),
        ("operating_cash_cents", Value::Int(i128::from(operating_cash_cents))),
        ("period_id", Value::str(&input.period_id)),
        ("proposed_recurring_cents", Value::Int(i128::from(input.recurring_operating_cost_cents))),
    ]);
    Ok(MonthlyCloseReconciliation {
        period_id: input.period_id.clone(),
        harvest_value_residual_cents,
        operating_cash_cents,
        free_cash_cents,
        distributable_cash_cents,
        distribution_paid_cents: input.distribution_paid_cents,
        proposed_recurring_cost_cents: input.recurring_operating_cost_cents,
        excluded_one_off_cost_cents: input.one_off_cost_cents,
        prior_projections_marked_stale: true,
        official_terms_adopted: false,
        digest: sha256(&canonical::encode(&v).expect("canonical P-8 encode")),
    })
}

// ================================================================================================
// 4. ff-wp-16-tcb.4: Project debt service and test cash on actual lender dates across years
// ================================================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebtTranche {
    pub tranche_id: String,
    pub principal_cents: i64,
    pub maturity_ymd: i32,
    pub undrawn_limit_cents: i64,
    pub draw_authorized: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DatedCashFlow {
    pub ymd: i32,
    pub delta_cents: i64,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LenderCovenantTest {
    pub test_id: String,
    pub tranche_id: String,
    pub ymd: i32,
    pub min_cash_cents: i64,
    pub max_debt_to_ebitda: Option<Ratio>,
    pub min_interest_coverage: Option<Ratio>,
    pub period_ebitda_cents: Option<i64>,
    pub period_interest_cents: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CovenantEvaluation {
    pub test_id: String,
    pub tranche_id: String,
    pub ymd: i32,
    pub cash_on_test_date_cents: i64,
    pub cash_headroom_cents: i64,
    pub passed: bool,
    pub breach_reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebtCalendarReport {
    pub opening_cash_cents: i64,
    pub ending_cash_cents: i64,
    pub evaluations: Vec<CovenantEvaluation>,
    pub first_breach_test_id: Option<String>,
}

/// Evaluate dated cash flows and lender covenant tests strictly on each test date (`ff-wp-16-tcb.4`).
/// Refuses `191`/`.ref191` when a covenant references an unknown tranche; unavailable covenant
/// ratios never pass.
pub fn evaluate_lender_calendar(
    opening_cash_cents: i64,
    tranches: &[DebtTranche],
    flows: &[DatedCashFlow],
    tests: &[LenderCovenantTest],
) -> Result<DebtCalendarReport, Refusal> {
    let tranche_map: BTreeMap<&str, &DebtTranche> =
        tranches.iter().map(|t| (t.tranche_id.as_str(), t)).collect();
    for test in tests {
        if !tranche_map.contains_key(test.tranche_id.as_str()) {
            return Err(refuse_semantic(
                191,
                refusal::REF_210,
                "value.company.debt.unknown_tranche",
            ));
        }
    }

    let ending_cash_cents = opening_cash_cents + flows.iter().map(|f| f.delta_cents).sum::<i64>();
    let mut ordered_tests: Vec<&LenderCovenantTest> = tests.iter().collect();
    ordered_tests.sort_by(|a, b| a.ymd.cmp(&b.ymd).then_with(|| a.test_id.cmp(&b.test_id)));

    let mut evaluations = Vec::with_capacity(ordered_tests.len());
    let mut first_breach: Option<String> = None;

    for test in ordered_tests {
        let tranche = tranche_map[test.tranche_id.as_str()];
        let cash_at_date = opening_cash_cents
            + flows
                .iter()
                .filter(|f| f.ymd <= test.ymd)
                .map(|f| f.delta_cents)
                .sum::<i64>();
        let headroom = cash_at_date - test.min_cash_cents;
        let mut passed = headroom >= 0;
        let mut reason = if !passed {
            Some(format!(
                "min_cash_breach:cash={cash_at_date},floor={},shortfall={}",
                test.min_cash_cents, -headroom
            ))
        } else {
            None
        };

        if let Some(max_lev) = test.max_debt_to_ebitda {
            match test.period_ebitda_cents {
                Some(ebitda) if ebitda > 0 => {
                    let actual = Ratio::new(tranche.principal_cents, ebitda)
                        .expect("positive ebitda");
                    if actual > max_lev {
                        passed = false;
                        reason.get_or_insert_with(|| "debt_to_ebitda_breach".to_owned());
                    }
                }
                _ => {
                    passed = false;
                    reason.get_or_insert_with(|| "unavailable_debt_to_ebitda_ratio".to_owned());
                }
            }
        }

        if let Some(min_ic) = test.min_interest_coverage {
            match (test.period_ebitda_cents, test.period_interest_cents) {
                (Some(ebitda), Some(interest)) if interest > 0 => {
                    let actual = Ratio::new(ebitda, interest)
                        .expect("positive interest");
                    if actual < min_ic {
                        passed = false;
                        reason.get_or_insert_with(|| "interest_coverage_breach".to_owned());
                    }
                }
                _ => {
                    passed = false;
                    reason.get_or_insert_with(|| "unavailable_interest_coverage_ratio".to_owned());
                }
            }
        }

        if !passed && first_breach.is_none() {
            first_breach = Some(test.test_id.clone());
        }
        evaluations.push(CovenantEvaluation {
            test_id: test.test_id.clone(),
            tranche_id: test.tranche_id.clone(),
            ymd: test.ymd,
            cash_on_test_date_cents: cash_at_date,
            cash_headroom_cents: headroom,
            passed,
            breach_reason: reason,
        });
    }

    Ok(DebtCalendarReport {
        opening_cash_cents,
        ending_cash_cents,
        evaluations,
        first_breach_test_id: first_breach,
    })
}

// ================================================================================================
// 5. ff-wp-16-tcb.5: Compare harvest, sale, delay & financing alternatives against same cash needs
// ================================================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapitalAlternative {
    pub alt_id: String,
    /// `(stand_id, prescription_id)` pairs; each required stand must appear at most once.
    pub stand_prescriptions: Vec<(String, String)>,
    /// Dated cash flows `(ymd, signed_cents)`.
    pub cash_flows: Vec<(i32, i64)>,
    pub utility_units: i64,
    /// Liability or dilution claim attached to financing proceeds.
    pub financing_liability_or_dilution_cents: i64,
    pub is_financing_only: bool,
    pub qoe_class1_blocked: bool,
    pub encumbered_rights: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvaluatedAlternative {
    pub alt_id: String,
    pub cash_at_due_date_cents: i64,
    pub feasible: bool,
    pub utility_units: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlternativeComparison {
    pub winning_alt_id: Option<String>,
    pub winning_utility_units: Option<i64>,
    pub evaluated: Vec<EvaluatedAlternative>,
}

/// Compare candidate bundles against the same opening budget and due date (`ff-wp-16-tcb.5`).
/// Refuses double-used stands (`185`), encumbered rights (`185`), class-1 QoE blocks (`198`/`.ref198`),
/// and unpriced financing-only proceeds (`191`/`.ref191`).
pub fn compare_capital_alternatives(
    opening_budget_cents: i64,
    due_ymd: i32,
    required_stands: &[&str],
    alternatives: &[CapitalAlternative],
) -> Result<AlternativeComparison, Refusal> {
    let mut evaluated = Vec::with_capacity(alternatives.len());
    let mut best: Option<(&str, i64)> = None;

    for alt in alternatives {
        if alt.qoe_class1_blocked {
            return Err(refuse_semantic(
                198,
                refusal::REF_218,
                "value.company.alternatives.qoe_class1_block",
            ));
        }
        if alt.encumbered_rights {
            return Err(refuse_semantic(
                185,
                refusal::REF_218,
                "value.company.alternatives.encumbered_rights",
            ));
        }
        let mut used_stands = BTreeSet::new();
        for (stand, _) in &alt.stand_prescriptions {
            if !used_stands.insert(stand.as_str()) {
                return Err(refuse_semantic(
                    185,
                    refusal::REF_218,
                    "value.company.alternatives.double_used_stand",
                ));
            }
        }
        for req_stand in required_stands {
            if !used_stands.contains(req_stand) {
                return Err(Refusal::at(
                    refusal::REF_210,
                    "value.company.alternatives.missing_required_stand",
                )
                .expect("REF_210"));
            }
        }
        let total_positive_inflow: i64 = alt
            .cash_flows
            .iter()
            .filter(|(_, c)| *c > 0)
            .map(|(_, c)| *c)
            .sum();
        if alt.is_financing_only
            && total_positive_inflow > 0
            && alt.financing_liability_or_dilution_cents <= 0
        {
            return Err(refuse_semantic(
                191,
                refusal::REF_210,
                "value.company.alternatives.free_financing_proceeds",
            ));
        }

        let cash_at_due = opening_budget_cents
            + alt
                .cash_flows
                .iter()
                .filter(|(d, _)| *d <= due_ymd)
                .map(|(_, c)| *c)
                .sum::<i64>();
        let feasible = cash_at_due >= 0;
        if feasible {
            let replace = match best {
                None => true,
                Some((b_id, b_u)) => {
                    alt.utility_units > b_u
                        || (alt.utility_units == b_u && alt.alt_id.as_str() < b_id)
                }
            };
            if replace {
                best = Some((alt.alt_id.as_str(), alt.utility_units));
            }
        }
        evaluated.push(EvaluatedAlternative {
            alt_id: alt.alt_id.clone(),
            cash_at_due_date_cents: cash_at_due,
            feasible,
            utility_units: alt.utility_units,
        });
    }

    Ok(AlternativeComparison {
        winning_alt_id: best.map(|(id, _)| id.to_owned()),
        winning_utility_units: best.map(|(_, u)| u),
        evaluated,
    })
}

// ================================================================================================
// 6 & 7. ff-wp-16-tcb.6 & .7: Exact static CVaR, joint stress, stability & choice identity on ties
// ================================================================================================

/// Exact Rockafellar-Uryasev static CVaR at confidence `alpha` in `(0, 1)` over discrete
/// scenario losses and strictly positive weights summing to `1`. Explicitly allows negative `zeta`.
pub fn exact_static_cvar(
    losses: &[Ratio],
    weights: &[Ratio],
    alpha: Ratio,
) -> Result<Ratio, Refusal> {
    if losses.is_empty() || losses.len() != weights.len() {
        return Err(Refusal::at(refusal::REF_210, "value.company.cvar.len_mismatch")
            .expect("REF_210"));
    }
    if alpha <= Ratio::ZERO || alpha >= Ratio::ONE {
        return Err(Refusal::at(refusal::REF_210, "value.company.cvar.alpha_domain")
            .expect("REF_210"));
    }
    let mut w_sum = Ratio::ZERO;
    for &w in weights {
        if w <= Ratio::ZERO {
            return Err(Refusal::at(refusal::REF_210, "value.company.cvar.nonpositive_weight")
                .expect("REF_210"));
        }
        w_sum = w_sum
            .checked_add(w)
            .ok_or_else(|| Refusal::at(refusal::REF_210, "value.company.cvar.weight_overflow").expect("REF_210"))?;
    }
    if w_sum != Ratio::ONE {
        return Err(Refusal::at(refusal::REF_210, "value.company.cvar.weights_not_one")
            .expect("REF_210"));
    }

    let one_minus_alpha = Ratio::ONE
        .checked_sub(alpha)
        .ok_or_else(|| Refusal::at(refusal::REF_210, "value.company.cvar.alpha_sub").expect("REF_210"))?;

    let mut best: Option<Ratio> = None;
    for &zeta in losses {
        let mut excess_sum = Ratio::ZERO;
        for (&loss, &w) in losses.iter().zip(weights.iter()) {
            if loss > zeta {
                let diff = loss
                    .checked_sub(zeta)
                    .and_then(|d| d.checked_mul(w))
                    .ok_or_else(|| {
                        Refusal::at(refusal::REF_210, "value.company.cvar.arith").expect("REF_210")
                    })?;
                excess_sum = excess_sum.checked_add(diff).ok_or_else(|| {
                    Refusal::at(refusal::REF_210, "value.company.cvar.arith").expect("REF_210")
                })?;
            }
        }
        let scaled = excess_sum
            .checked_div(one_minus_alpha)
            .and_then(|q| zeta.checked_add(q))
            .ok_or_else(|| Refusal::at(refusal::REF_210, "value.company.cvar.arith").expect("REF_210"))?;
        best = Some(match best {
            None => scaled,
            Some(cur) => {
                if scaled < cur {
                    scaled
                } else {
                    cur
                }
            }
        });
    }
    best.ok_or_else(|| Refusal::at(refusal::REF_210, "value.company.cvar.empty").expect("REF_210"))
}

/// Evaluate single vs joint operating-cost and rate-cost stress against liquidity slack (`ff-wp-16-tcb.6`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JointStressCheck {
    pub slack_cents: i64,
    pub rate_only_headroom_cents: i64,
    pub operating_only_headroom_cents: i64,
    pub joint_headroom_cents: i64,
    pub rate_only_passes: bool,
    pub operating_only_passes: bool,
    pub joint_passes: bool,
}

pub fn evaluate_joint_shock_headroom(
    slack_cents: i64,
    rate_shock_cost_cents: i64,
    operating_shock_cost_cents: i64,
) -> JointStressCheck {
    let rate_only = slack_cents - rate_shock_cost_cents;
    let op_only = slack_cents - operating_shock_cost_cents;
    let joint = slack_cents - rate_shock_cost_cents - operating_shock_cost_cents;
    JointStressCheck {
        slack_cents,
        rate_only_headroom_cents: rate_only,
        operating_only_headroom_cents: op_only,
        joint_headroom_cents: joint,
        rate_only_passes: rate_only >= 0,
        operating_only_passes: op_only >= 0,
        joint_passes: joint >= 0,
    }
}

/// Whole-world resample stability classification (`ff-wp-16-tcb.6`: 799/1000 fragile vs 800/1000 stable).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StabilityBand {
    Stable,
    Fragile,
}

pub fn classify_resample_stability(wins: u32, total_resamples: u32) -> Result<StabilityBand, Refusal> {
    if total_resamples == 0 || wins > total_resamples {
        return Err(Refusal::at(refusal::REF_210, "value.company.stability.invalid_counts")
            .expect("REF_210"));
    }
    // Exact >= 80% threshold (800/1000 stable, 799/1000 fragile).
    if u64::from(wins) * 5 >= u64::from(total_resamples) * 4 {
        Ok(StabilityBand::Stable)
    } else {
        Ok(StabilityBand::Fragile)
    }
}

/// Candidate distribution for `ff-wp-16-tcb.7` exact-tie choice-identity reconciliation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceCandidate {
    pub candidate_id: String,
    pub world_payoffs: Vec<Ratio>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChoiceAlignment {
    Agree,
    DivergentOnTie,
    IncomparableOrNoneFeasible,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceCandidateMetrics {
    pub candidate_id: String,
    pub expected_value: Ratio,
    pub loss_cvar: Ratio,
    pub feasible: bool,
    /// Lower-quantile integral evaluated at cumulative probability breakpoints `(p, integral)`.
    pub lower_quantile_integrals: Vec<(Ratio, Ratio)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceIdentityProjection {
    pub program_winner_id: Option<String>,
    pub decision_card_winner_id: Option<String>,
    pub alignment: ChoiceAlignment,
    pub single_identity_handoff_withheld: bool,
    pub metrics: Vec<ChoiceCandidateMetrics>,
}

/// Exact lower-quantile integral $\int_0^p F^{-1}(u)\,du$ at all cumulative probability
/// breakpoints of the sorted discrete distribution `(payoff, weight)`.
pub fn lower_quantile_integrals(
    payoffs: &[Ratio],
    weights: &[Ratio],
) -> Result<Vec<(Ratio, Ratio)>, Refusal> {
    if payoffs.is_empty() || payoffs.len() != weights.len() {
        return Err(Refusal::at(refusal::REF_210, "value.company.lqi.len").expect("REF_210"));
    }
    let mut pairs: Vec<(Ratio, Ratio)> = payoffs.iter().copied().zip(weights.iter().copied()).collect();
    pairs.sort_by_key(|a| a.0);

    let mut cum_p = Ratio::ZERO;
    let mut cum_int = Ratio::ZERO;
    let mut out = Vec::with_capacity(pairs.len());
    for (val, w) in pairs {
        cum_p = cum_p
            .checked_add(w)
            .ok_or_else(|| Refusal::at(refusal::REF_210, "value.company.lqi.p").expect("REF_210"))?;
        let contrib = val
            .checked_mul(w)
            .ok_or_else(|| Refusal::at(refusal::REF_210, "value.company.lqi.mul").expect("REF_210"))?;
        cum_int = cum_int
            .checked_add(contrib)
            .ok_or_else(|| Refusal::at(refusal::REF_210, "value.company.lqi.add").expect("REF_210"))?;
        out.push((cum_p, cum_int));
    }
    Ok(out)
}

/// Reconcile `CapitalProgram` (candidate-ID tie break) against `DecisionCard`
/// (second-order lower-quantile dominance tie break) on one frozen slate (`ff-wp-16-tcb.7`).
pub fn reconcile_choice_identity(
    candidates: &[ChoiceCandidate],
    weights: &[Ratio],
    do_nothing_mean: Ratio,
    alpha: Ratio,
    risk_ceiling: Ratio,
) -> Result<ChoiceIdentityProjection, Refusal> {
    if candidates.is_empty() {
        return Err(Refusal::at(refusal::REF_210, "value.company.choice.empty").expect("REF_210"));
    }
    let mut metrics = Vec::with_capacity(candidates.len());
    let mut seen_ids = BTreeSet::new();

    for cand in candidates {
        if !seen_ids.insert(cand.candidate_id.as_str()) {
            return Err(Refusal::at(refusal::REF_218, "value.company.choice.dup_id")
                .expect("REF_218"));
        }
        if cand.world_payoffs.len() != weights.len() {
            return Err(Refusal::at(refusal::REF_210, "value.company.choice.world_len")
                .expect("REF_210"));
        }
        let mut ev = Ratio::ZERO;
        let mut losses = Vec::with_capacity(weights.len());
        for (&p, &w) in cand.world_payoffs.iter().zip(weights.iter()) {
            let term = p
                .checked_mul(w)
                .ok_or_else(|| Refusal::at(refusal::REF_210, "value.company.choice.ev").expect("REF_210"))?;
            ev = ev
                .checked_add(term)
                .ok_or_else(|| Refusal::at(refusal::REF_210, "value.company.choice.ev").expect("REF_210"))?;
            let loss = do_nothing_mean
                .checked_sub(p)
                .ok_or_else(|| Refusal::at(refusal::REF_210, "value.company.choice.loss").expect("REF_210"))?;
            losses.push(loss);
        }
        let cvar = exact_static_cvar(&losses, weights, alpha)?;
        let lqi = lower_quantile_integrals(&cand.world_payoffs, weights)?;
        metrics.push(ChoiceCandidateMetrics {
            candidate_id: cand.candidate_id.clone(),
            expected_value: ev,
            loss_cvar: cvar,
            feasible: cvar <= risk_ceiling,
            lower_quantile_integrals: lqi,
        });
    }

    let feasible: Vec<&ChoiceCandidateMetrics> = metrics.iter().filter(|m| m.feasible).collect();
    if feasible.is_empty() {
        return Ok(ChoiceIdentityProjection {
            program_winner_id: None,
            decision_card_winner_id: None,
            alignment: ChoiceAlignment::IncomparableOrNoneFeasible,
            single_identity_handoff_withheld: true,
            metrics,
        });
    }

    // CapitalProgram rule: max EV, tie-break by lowest loss CVaR, then lexicographic candidate_id.
    let mut prog_sorted = feasible.clone();
    prog_sorted.sort_by(|a, b| {
        b.expected_value
            .cmp(&a.expected_value)
            .then_with(|| a.loss_cvar.cmp(&b.loss_cvar))
            .then_with(|| a.candidate_id.cmp(&b.candidate_id))
    });
    let prog_winner = prog_sorted[0].candidate_id.clone();

    // DecisionCard rule: max EV, tie-break by lowest loss CVaR, then second-order lower-quantile
    // integral dominance (higher lower-quantile integral at every breakpoint, compared in order),
    // then lexicographic candidate_id.
    let mut card_sorted = feasible;
    card_sorted.sort_by(|a, b| {
        b.expected_value
            .cmp(&a.expected_value)
            .then_with(|| a.loss_cvar.cmp(&b.loss_cvar))
            .then_with(|| {
                let a_vals: Vec<Ratio> = a.lower_quantile_integrals.iter().map(|(_, v)| *v).collect();
                let b_vals: Vec<Ratio> = b.lower_quantile_integrals.iter().map(|(_, v)| *v).collect();
                b_vals.cmp(&a_vals)
            })
            .then_with(|| a.candidate_id.cmp(&b.candidate_id))
    });
    let card_winner = card_sorted[0].candidate_id.clone();

    let (alignment, withheld) = if prog_winner == card_winner {
        (ChoiceAlignment::Agree, false)
    } else {
        (ChoiceAlignment::DivergentOnTie, true)
    };

    Ok(ChoiceIdentityProjection {
        program_winner_id: Some(prog_winner),
        decision_card_winner_id: Some(card_winner),
        alignment,
        single_identity_handoff_withheld: withheld,
        metrics,
    })
}

// ================================================================================================
// 8. ff-wp-16-tcb.8: Controlled REIT NAV conservation & multi-period restartable close snapshot
// ================================================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReitPeriodInput {
    pub starting_nav_cents: i64,
    pub operating_cash_cents: i64,
    pub distribution_paid_cents: i64,
    /// Fair-price equity issue creates cash + equal new-share claim -> 0 initial-cohort wealth change.
    pub fair_equity_issue_cents: i64,
    /// Share split ratio (>= 1) leaves initial-cohort wealth unchanged.
    pub share_split_factor: u32,
    /// Equal debt borrowing + cash proceeds -> 0 net NAV / wealth change.
    pub debt_proceeds_cents: i64,
    pub debt_liability_added_cents: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReitCohortOutcome {
    pub ending_nav_cents: i64,
    pub distribution_paid_cents: i64,
    pub initial_cohort_total_value_cents: i64,
    pub wealth_created_by_financing_cents: i64,
}

/// Evaluate controlled REIT NAV & initial-cohort value conservation (`ff-wp-16-tcb.8`).
pub fn evaluate_reit_period(input: &ReitPeriodInput) -> Result<ReitCohortOutcome, Refusal> {
    if input.share_split_factor == 0
        || input.distribution_paid_cents < 0
        || input.fair_equity_issue_cents < 0
        || input.debt_proceeds_cents < 0
        || input.debt_liability_added_cents < 0
    {
        return Err(Refusal::at(refusal::REF_210, "value.company.reit.invalid_input")
            .expect("REF_210"));
    }
    let debt_net = input.debt_proceeds_cents - input.debt_liability_added_cents;
    let ending_nav_cents =
        input.starting_nav_cents + input.operating_cash_cents - input.distribution_paid_cents + debt_net;
    let initial_cohort_total_value_cents = ending_nav_cents + input.distribution_paid_cents;
    Ok(ReitCohortOutcome {
        ending_nav_cents,
        distribution_paid_cents: input.distribution_paid_cents,
        initial_cohort_total_value_cents,
        wealth_created_by_financing_cents: debt_net,
    })
}

/// Multi-period FS-3 close snapshot for restart-invariant replay (`ff-wp-16-tcb.8`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompanyCloseSnapshot {
    pub period_id: String,
    pub cut_digest: Sha256,
    pub opening_spendable_cents: i64,
    pub ending_nav_cents: i64,
    pub adopted_correction_cents: i64,
    pub prior_card_digest: Sha256,
}

impl CompanyCloseSnapshot {
    pub fn to_snapshot_bytes(&self) -> (Vec<u8>, Sha256) {
        let v = canonical::obj([
            ("adopted_correction_cents", Value::Int(i128::from(self.adopted_correction_cents))),
            ("cut_digest", Value::str(self.cut_digest.to_hex())),
            ("ending_nav_cents", Value::Int(i128::from(self.ending_nav_cents))),
            ("opening_spendable_cents", Value::Int(i128::from(self.opening_spendable_cents))),
            ("period_id", Value::str(&self.period_id)),
            ("prior_card_digest", Value::str(self.prior_card_digest.to_hex())),
            ("schema", Value::str("FMT-FS3-CLOSE-SNAP-1")),
        ]);
        let bytes = canonical::encode(&v).expect("canonical P-8 encode");
        let d = sha256(&bytes);
        (bytes, d)
    }

    pub fn verify_snapshot_bytes(&self, bytes: &[u8], expected: Sha256) -> Result<(), Refusal> {
        let (mine, actual) = self.to_snapshot_bytes();
        if actual != expected || mine != bytes {
            return Err(Refusal::at(refusal::REF_218, "value.company.snapshot.tampered")
                .expect("REF_218"));
        }
        Ok(())
    }
}

// ================================================================================================
// 9. ff-wp-16-tcb.15: Carry reconciled open invoices into shared buyer limit at next delivery
// ================================================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuyerCreditState {
    pub debtor_id: String,
    pub company_id: String,
    pub shared_limit_cents: i64,
    pub opening_open_invoices_cents: i64,
    pub other_business_exposure_cents: i64,
    pub unresolved_allocation: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuyerReceiptEvent {
    pub occurrence_id: String,
    pub payer_debtor_id: String,
    pub beneficiary_company_id: String,
    pub amount_cents: i64,
    /// `true` once the next certified opening balance already reflects this receipt.
    pub already_in_next_opening: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuyerLimitReconciliation {
    pub debtor_id: String,
    pub credit_headroom_freed_cents: i64,
    pub remaining_credit_headroom_cents: i64,
    pub incremental_cash_added_cents: i64,
    pub single_source_occurrence_id: String,
}

/// Apply one buyer receipt against a shared debtor limit and dated cash calendar (`ff-wp-16-tcb.15`).
/// Refuses unresolved allocations (`218`) and cross-company offsetting without legal claim (`308`).
pub fn reconcile_buyer_receipt(
    state: &BuyerCreditState,
    receipt: &BuyerReceiptEvent,
) -> Result<BuyerLimitReconciliation, Refusal> {
    if state.unresolved_allocation {
        return Err(Refusal::at(
            refusal::REF_218,
            "value.company.buyer_limit.unresolved_allocation",
        )
        .expect("REF_218"));
    }
    if receipt.payer_debtor_id != state.debtor_id
        || receipt.beneficiary_company_id != state.company_id
    {
        return Err(Refusal::at(
            refusal::REF_308,
            "value.company.buyer_limit.cross_company_offset_forbidden",
        )
        .expect("REF_308"));
    }
    if receipt.amount_cents < 0 || state.shared_limit_cents < 0 {
        return Err(Refusal::at(refusal::REF_210, "value.company.buyer_limit.invalid_amount")
            .expect("REF_210"));
    }
    let freed = receipt.amount_cents.min(state.opening_open_invoices_cents);
    let net_exposure =
        (state.opening_open_invoices_cents - freed) + state.other_business_exposure_cents;
    let remaining_headroom = state.shared_limit_cents - net_exposure;
    // Once the next certified opening includes this occurrence, incremental cash is strictly 0.
    let incremental_cash = if receipt.already_in_next_opening {
        0
    } else {
        receipt.amount_cents
    };

    Ok(BuyerLimitReconciliation {
        debtor_id: state.debtor_id.clone(),
        credit_headroom_freed_cents: freed,
        remaining_credit_headroom_cents: remaining_headroom,
        incremental_cash_added_cents: incremental_cash,
        single_source_occurrence_id: receipt.occurrence_id.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wp16_1_and_2_opening_cash_and_exact_once_obligations() {
        let head = Digest32::derive("TEST-BOOK-HEAD", b"head-1");
        let graph = Digest32::derive("TEST-GRAPH", b"graph-1");
        let cert = BalanceAuthorityCert {
            report_digest: sha256(b"fa-report-1"),
            pin_id: "PIN-1".to_owned(),
            book_id: "BOOK-A".to_owned(),
            book_head: head,
            as_of_ymd: 20260131,
            rules_edition: "fa-v1".to_owned(),
            period_id: "2026-01".to_owned(),
            account_population_digest: Digest32::derive("TEST-ACCT", b"pop-1"),
            currency_version: "USD-v1".to_owned(),
            entity_graph_digest: graph,
            consolidation_policy: "strict-transfer".to_owned(),
            purpose: ReportPurpose::BalanceSheetCertified,
            superseded_by: None,
            not_booked_sensitivity: false,
        };
        let binding = OpeningCashBinding {
            primary_entity_id: "ENT-A".to_owned(),
            expected_book_head: head,
            expected_as_of_ymd: 20260131,
            expected_period_id: "2026-01".to_owned(),
            expected_currency_version: "USD-v1".to_owned(),
            expected_entity_graph_digest: graph,
            historical_replay: false,
        };
        let balances = vec![
            EntityCashBalance {
                entity_id: "ENT-A".to_owned(),
                confirmed_cents: 1_000,
                restricted_cents: 200,
                eliminated_cents: 0,
                unresolved_cents: 0,
                transfer_permitted_to_primary: true,
            },
            EntityCashBalance {
                entity_id: "ENT-B".to_owned(),
                confirmed_cents: 400,
                restricted_cents: 0,
                eliminated_cents: 0,
                unresolved_cents: 0,
                transfer_permitted_to_primary: false,
            },
        ];

        // Pinned KA (.1): 1000 - 200 = 800; ENT-B 400 without transfer permission adds 0.
        let proj = project_spendable_opening_cash(Some(&cert), &balances, &binding).unwrap();
        assert_eq!(proj.spendable_opening_cents, 800);
        assert_eq!(proj.non_transferable_subsidiary_cents, 400);

        // Missing report and PostingPlanCertOnly refuse 501/.ref501.
        assert!(refusal_matches_semantic(
            &project_spendable_opening_cash(None, &balances, &binding).unwrap_err(),
            501
        ));
        let mut plan_only = cert.clone();
        plan_only.purpose = ReportPurpose::PostingPlanCertOnly;
        assert!(refusal_matches_semantic(
            &project_spendable_opening_cash(Some(&plan_only), &balances, &binding).unwrap_err(),
            501
        ));

        // Pinned KA (.2): Opening 800 already reflects 40 paid on 100 job -> remaining 60 on
        // pending attempt + invoice deducted ONCE -> 740; second 60 job -> 680.
        let sched = deduct_obligations_once(
            proj.spendable_opening_cents,
            &[
                ObligationOccurrence {
                    occurrence_id: "ROAD-JOB-1".to_owned(),
                    due_ymd: 20260215,
                    total_contract_cents: 100,
                    settled_in_opening_cents: 40,
                    open_invoice_cents: 60,
                    pending_attempt_cents: 60,
                    reserved_exposure_cents: 60,
                    unresolved_unknown_cents: 0,
                    committed_operating: true,
                },
                // Duplicate attempt view on same occurrence_id must not double-charge!
                ObligationOccurrence {
                    occurrence_id: "ROAD-JOB-1".to_owned(),
                    due_ymd: 20260215,
                    total_contract_cents: 100,
                    settled_in_opening_cents: 40,
                    open_invoice_cents: 60,
                    pending_attempt_cents: 60,
                    reserved_exposure_cents: 60,
                    unresolved_unknown_cents: 0,
                    committed_operating: true,
                },
                ObligationOccurrence {
                    occurrence_id: "ROAD-JOB-2".to_owned(),
                    due_ymd: 20260220,
                    total_contract_cents: 60,
                    settled_in_opening_cents: 0,
                    open_invoice_cents: 60,
                    pending_attempt_cents: 0,
                    reserved_exposure_cents: 60,
                    unresolved_unknown_cents: 0,
                    committed_operating: true,
                },
            ],
        )
        .unwrap();
        assert_eq!(sched.total_deducted_once_cents, 120);
        assert_eq!(sched.available_for_new_work_cents, 680);
    }

    #[test]
    fn wp16_3_and_4_monthly_close_and_lender_date_breach() {
        // Pinned KA (.3): +$10 harvest cash & -$10 inventory -> 0 residual;
        // $500k EBITDA -> $440k operating -> $340k free -> $300k distributable.
        let close = reconcile_monthly_close(&MonthlyCloseInput {
            period_id: "2026-01".to_owned(),
            basis_id: "GAAP-TIMBER-V1".to_owned(),
            kpi_window_id: "2026-Q1".to_owned(),
            workpaper_approved: true,
            harvest_cash_cents: 1_000,
            inventory_change_cents: -1_000,
            ebitda_cents: 50_000_000,
            working_capital_delta_cents: -2_000_000,
            interest_and_tax_cents: 4_000_000,
            maintenance_capex_cents: 6_000_000,
            growth_capex_cents: 4_000_000,
            reserve_holdback_cents: 4_000_000,
            distribution_paid_cents: 25_000_000,
            recurring_operating_cost_cents: 12_000_000,
            one_off_cost_cents: 1_500_000,
        })
        .unwrap();
        assert_eq!(close.harvest_value_residual_cents, 0);
        assert_eq!(close.operating_cash_cents, 44_000_000);
        assert_eq!(close.free_cash_cents, 34_000_000);
        assert_eq!(close.distributable_cash_cents, 30_000_000);
        assert_eq!(close.distribution_paid_cents, 25_000_000);

        // Pinned KA (.4): Opening 100, due 80 on day 10, floor 30, receipt 50 on day 11 ->
        // ending 70 masks 10 shortfall on test date day 10!
        let tranches = vec![DebtTranche {
            tranche_id: "TERM-A".to_owned(),
            principal_cents: 500,
            maturity_ymd: 20300101,
            undrawn_limit_cents: 0,
            draw_authorized: false,
        }];
        let test = LenderCovenantTest {
            test_id: "COV-1".to_owned(),
            tranche_id: "TERM-A".to_owned(),
            ymd: 20260310,
            min_cash_cents: 30,
            max_debt_to_ebitda: None,
            min_interest_coverage: None,
            period_ebitda_cents: None,
            period_interest_cents: None,
        };
        let late = evaluate_lender_calendar(
            100,
            &tranches,
            &[
                DatedCashFlow { ymd: 20260310, delta_cents: -80, label: "debt_due".to_owned() },
                DatedCashFlow { ymd: 20260311, delta_cents: 50, label: "later_receipt".to_owned() },
            ],
            std::slice::from_ref(&test),
        )
        .unwrap();
        assert_eq!(late.ending_cash_cents, 70);
        assert_eq!(late.evaluations[0].cash_headroom_cents, -10);
        assert!(!late.evaluations[0].passed);

        // Moving receipt onto test date clears the breach.
        let timely = evaluate_lender_calendar(
            100,
            &tranches,
            &[
                DatedCashFlow { ymd: 20260310, delta_cents: -80, label: "debt_due".to_owned() },
                DatedCashFlow { ymd: 20260310, delta_cents: 50, label: "same_day_receipt".to_owned() },
            ],
            &[test],
        )
        .unwrap();
        assert!(timely.evaluations[0].passed);
        assert_eq!(timely.evaluations[0].cash_headroom_cents, 40);

        // Missing tranche refuses 191/.ref191.
        let bad_ref = evaluate_lender_calendar(
            100,
            &tranches,
            &[],
            &[LenderCovenantTest {
                test_id: "COV-BAD".to_owned(),
                tranche_id: "NO-SUCH-TRANCHE".to_owned(),
                ymd: 20260310,
                min_cash_cents: 0,
                max_debt_to_ebitda: None,
                min_interest_coverage: None,
                period_ebitda_cents: None,
                period_interest_cents: None,
            }],
        )
        .unwrap_err();
        assert!(refusal_matches_semantic(&bad_ref, 191));
    }

    #[test]
    fn wp16_5_6_7_8_15_alternatives_cvar_tie_identity_reit_and_buyer_limit() {
        // Pinned KA (.5): $5m budget, $8m acq (U=10) + timely $4m sale (U=-2) -> U=8; late sale infeasible.
        let timely_cmp = compare_capital_alternatives(
            500_000_000,
            20260630,
            &["STAND-1"],
            &[
                CapitalAlternative {
                    alt_id: "ACQ-ONLY".to_owned(),
                    stand_prescriptions: vec![("STAND-1".to_owned(), "RX-A".to_owned())],
                    cash_flows: vec![(20260630, -800_000_000)],
                    utility_units: 10,
                    financing_liability_or_dilution_cents: 0,
                    is_financing_only: false,
                    qoe_class1_blocked: false,
                    encumbered_rights: false,
                },
                CapitalAlternative {
                    alt_id: "ACQ-PLUS-TIMELY-SALE".to_owned(),
                    stand_prescriptions: vec![("STAND-1".to_owned(), "RX-B".to_owned())],
                    cash_flows: vec![(20260630, -800_000_000), (20260630, 400_000_000)],
                    utility_units: 8,
                    financing_liability_or_dilution_cents: 0,
                    is_financing_only: false,
                    qoe_class1_blocked: false,
                    encumbered_rights: false,
                },
                CapitalAlternative {
                    alt_id: "ACQ-PLUS-LATE-SALE".to_owned(),
                    stand_prescriptions: vec![("STAND-1".to_owned(), "RX-C".to_owned())],
                    cash_flows: vec![(20260630, -800_000_000), (20260701, 400_000_000)],
                    utility_units: 8,
                    financing_liability_or_dilution_cents: 0,
                    is_financing_only: false,
                    qoe_class1_blocked: false,
                    encumbered_rights: false,
                },
            ],
        )
        .unwrap();
        assert_eq!(
            timely_cmp.winning_alt_id.as_deref(),
            Some("ACQ-PLUS-TIMELY-SALE")
        );
        assert_eq!(timely_cmp.winning_utility_units, Some(8));
        assert!(!timely_cmp.evaluated[2].feasible);

        // Pinned KA (.6): 10¢ slack; 6¢ rate or 6¢ op passes alone; together miss by 2¢; 799 fragile vs 800 stable.
        let j = evaluate_joint_shock_headroom(10, 6, 6);
        assert!(j.rate_only_passes && j.operating_only_passes && !j.joint_passes);
        assert_eq!(j.joint_headroom_cents, -2);
        assert_eq!(classify_resample_stability(799, 1000).unwrap(), StabilityBand::Fragile);
        assert_eq!(classify_resample_stability(800, 1000).unwrap(), StabilityBand::Stable);

        // Pinned KA (.7): A=(0,1,3) vs B=(0,2,2), equal weights 1/3, do-nothing=1, alpha=2/3, ceiling=1.
        let third = Ratio::new(1, 3).unwrap();
        let two_thirds = Ratio::new(2, 3).unwrap();
        let proj = reconcile_choice_identity(
            &[
                ChoiceCandidate {
                    candidate_id: "A".to_owned(),
                    world_payoffs: vec![Ratio::ZERO, Ratio::ONE, Ratio::new(3, 1).unwrap()],
                },
                ChoiceCandidate {
                    candidate_id: "B".to_owned(),
                    world_payoffs: vec![
                        Ratio::ZERO,
                        Ratio::new(2, 1).unwrap(),
                        Ratio::new(2, 1).unwrap(),
                    ],
                },
            ],
            &[third, third, third],
            Ratio::ONE,
            two_thirds,
            Ratio::ONE,
        )
        .unwrap();
        assert_eq!(proj.program_winner_id.as_deref(), Some("A"));
        assert_eq!(proj.decision_card_winner_id.as_deref(), Some("B"));
        assert_eq!(proj.alignment, ChoiceAlignment::DivergentOnTie);
        assert!(proj.single_identity_handoff_withheld);
        assert_eq!(proj.metrics[0].expected_value, Ratio::new(4, 3).unwrap());
        assert_eq!(proj.metrics[0].loss_cvar, Ratio::ONE);
        assert_eq!(proj.metrics[0].lower_quantile_integrals[1], (two_thirds, third));
        assert_eq!(proj.metrics[1].lower_quantile_integrals[1], (two_thirds, two_thirds));

        // Pinned KA (.8): REIT $100 NAV + $10 op cash - $9 paid = $101 NAV & $110 total; $0 paid = $110 total.
        let paid9 = evaluate_reit_period(&ReitPeriodInput {
            starting_nav_cents: 10_000,
            operating_cash_cents: 1_000,
            distribution_paid_cents: 900,
            fair_equity_issue_cents: 2_500,
            share_split_factor: 2,
            debt_proceeds_cents: 5_000,
            debt_liability_added_cents: 5_000,
        })
        .unwrap();
        let paid0 = evaluate_reit_period(&ReitPeriodInput {
            starting_nav_cents: 10_000,
            operating_cash_cents: 1_000,
            distribution_paid_cents: 0,
            fair_equity_issue_cents: 0,
            share_split_factor: 1,
            debt_proceeds_cents: 0,
            debt_liability_added_cents: 0,
        })
        .unwrap();
        assert_eq!(paid9.ending_nav_cents, 10_100);
        assert_eq!(paid9.initial_cohort_total_value_cents, 11_000);
        assert_eq!(paid0.initial_cohort_total_value_cents, 11_000);
        assert_eq!(paid9.wealth_created_by_financing_cents, 0);

        // Pinned KA (.15): 480,000¢ receipt frees 480,000¢ credit + adds 480,000¢ cash once;
        // once included in next opening, incremental cash is 0.
        let buyer = BuyerCreditState {
            debtor_id: "PAYER-P".to_owned(),
            company_id: "CO-1".to_owned(),
            shared_limit_cents: 1_000_000,
            opening_open_invoices_cents: 600_000,
            other_business_exposure_cents: 200_000,
            unresolved_allocation: false,
        };
        let first = reconcile_buyer_receipt(
            &buyer,
            &BuyerReceiptEvent {
                occurrence_id: "REC-480K".to_owned(),
                payer_debtor_id: "PAYER-P".to_owned(),
                beneficiary_company_id: "CO-1".to_owned(),
                amount_cents: 480_000,
                already_in_next_opening: false,
            },
        )
        .unwrap();
        assert_eq!(first.credit_headroom_freed_cents, 480_000);
        assert_eq!(first.incremental_cash_added_cents, 480_000);
        assert_eq!(first.remaining_credit_headroom_cents, 680_000);

        let after_open = reconcile_buyer_receipt(
            &buyer,
            &BuyerReceiptEvent {
                occurrence_id: "REC-480K".to_owned(),
                payer_debtor_id: "PAYER-P".to_owned(),
                beneficiary_company_id: "CO-1".to_owned(),
                amount_cents: 480_000,
                already_in_next_opening: true,
            },
        )
        .unwrap();
        assert_eq!(after_open.incremental_cash_added_cents, 0);
    }
}
