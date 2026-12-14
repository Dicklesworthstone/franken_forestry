//! Physical surplus, contract allocation and owner cash (§20.3, BD-700/203).
//! A cost reduction can create surplus without paying the landowner. This
//! boundary keeps those amounts separate and retains their different evidence.
//! One invocation concerns one supplied lever against one named baseline; it
//! does not establish that multiple levers have nonoverlapping headroom.

use super::{CashBasis, ValuationError, evidence, record};
mod deliveries;
use crate::{
    contracts::{CashReport, ContractError},
    market::{
        MarketContext,
        products::{ProductError, quantity_record, same_coordinate},
    },
};
use fforest_core::{
    canonical::{self, Canonical, Value, obj, variant},
    data_contract::{CaptureCosts, CaptureMechanism, CaptureParty, ValueBridge, ValueBridgeInput},
    ids::{ClaimRef, Digest32, EvidenceRef, ScenarioDrawId, WorldKind},
    money::{
        Money, MoneyRoundingRecord, Rounding, RoundingRule,
        wide::{WideFrac, WideInt, WorkBudget},
    },
    refusal,
    time::ForestTime,
    units::{EvidenceClass, MeasuredQty, Ratio},
};

const MAX_RECORD_BYTES: usize = 1_048_576;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaptureSource {
    pub reference: EvidenceRef,
    pub class: EvidenceClass,
    pub available_at: ForestTime,
}

#[derive(Clone, Copy, Debug)]
pub enum CaptureSurplus<'a> {
    Supplied(&'a Money),
    /// Unit improvement times an exact quantity, with an explicit quoted
    /// denominator. A negative improvement is a loss; quantities cannot be
    /// negative. Only the aggregate surplus is rounded to accounting units.
    Physical {
        unit_change: &'a Money,
        quantity: &'a MeasuredQty,
        per: &'a MeasuredQty,
    },
}

#[derive(Clone, Copy, Debug)]
pub enum CaptureRule<'a> {
    /// This operational improvement has no pass-through under the declared
    /// fixed contract. The named non-owner receives the incremental surplus.
    FixedStumpage {
        beneficiary: CaptureParty,
    },
    DeliveredSale,
    Share {
        owner_share: Ratio,
        remainder_party: CaptureParty,
    },
    /// Explicit supplied allocation for other contract mechanisms. Neither
    /// this enum nor the numerical result authenticates the underlying terms.
    Declared {
        mechanism: CaptureMechanism,
        parties: &'a [(CaptureParty, Money)],
    },
}

#[derive(Clone, Copy, Debug)]
pub enum OwnerCash<'a> {
    /// Expected owner receipt must be declared separately from the allocation.
    Scenario {
        draw: ScenarioDrawId,
        amount: &'a Money,
        source: &'a CaptureSource,
    },
    /// Actual cash difference on two complete supplied contract histories.
    /// Invoices and recognition never enter this difference. Both histories
    /// must cover the same through date and full world/money context.
    ContractDifference {
        baseline: &'a CashReport,
        alternative: &'a CashReport,
    },
    /// Same delivered sales under two sets of terms, one accepted-delivery
    /// invoice per contract. Match by contract, never by array position.
    /// Both histories may be empty only when the physical surplus is zero.
    /// The caller supplies the complete roster and physical claim.
    MatchedDeliveries {
        baseline: &'a [CashReport],
        alternative: &'a [CashReport],
    },
}

pub struct CaptureRequest<'a> {
    pub baseline: Digest32,
    pub physical: ClaimRef,
    pub world: &'a WorldKind,
    pub cash_basis: &'a CashBasis,
    pub through: ForestTime,
    pub as_known_at: ForestTime,
    pub surplus: CaptureSurplus<'a>,
    pub rule: CaptureRule<'a>,
    pub cash: OwnerCash<'a>,
    pub costs: &'a CaptureCosts,
    pub physical_source: &'a CaptureSource,
    pub capture_source: &'a CaptureSource,
    pub cost_source: &'a CaptureSource,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaptureReport {
    bridge: ValueBridge,
    evidence: EvidenceClass,
    inputs: Digest32,
    bytes: Vec<u8>,
    digest: Digest32,
    rounding: Vec<MoneyRoundingRecord>,
    work_used: u64,
}
impl CaptureReport {
    pub fn bridge(&self) -> &ValueBridge {
        &self.bridge
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn inputs(&self) -> Digest32 {
        self.inputs
    }
    pub fn p8_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn digest(&self) -> Digest32 {
        self.digest
    }
    pub fn rounding(&self) -> &[MoneyRoundingRecord] {
        &self.rounding
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
}

fn error(n: u16, field: &str, detail: impl Into<String>) -> ValuationError {
    ValuationError::new(refusal::code(n), field, detail)
}
fn product_error(e: ProductError) -> ValuationError {
    ValuationError::new(e.code(), "capture.quantity", e.detail())
}
fn contract_error(e: ContractError) -> ValuationError {
    ValuationError {
        refusal: e.refusal,
        detail: e.detail,
    }
}
fn source(s: &CaptureSource, known: ForestTime) -> Result<Value, ValuationError> {
    if s.available_at > known {
        return Err(error(
            108,
            "capture.source.available_at",
            "capture input was unavailable at the knowledge date",
        ));
    }
    Ok(obj([
        ("reference", s.reference.to_value()),
        ("class", s.class.to_value()),
        ("available_at", s.available_at.to_value()),
    ]))
}
fn minor(n: i128, template: &Money, ctx: &MarketContext<'_>) -> Result<Money, ValuationError> {
    Ok(Money::from_minor_units(
        n,
        template.unit.clone(),
        template.basis,
        ctx.money_bases,
        ctx.currency_units,
    )?)
}
fn major(m: &Money, scale: u8, work: &mut WorkBudget) -> Result<WideFrac, ValuationError> {
    Ok(WideFrac::new(
        WideInt::from_i128(m.mantissa),
        WideInt::from_u128(10).pow(u128::from(scale), work)?,
        work,
    )?)
}
fn export(
    f: &WideFrac,
    template: &Money,
    ctx: &MarketContext<'_>,
    rounding: &Rounding,
    work: &mut WorkBudget,
    records: &mut Vec<MoneyRoundingRecord>,
) -> Result<Money, ValuationError> {
    let (amount, record) = Money::from_fraction(
        f,
        template.unit.clone(),
        template.basis,
        Some(rounding),
        ctx.money_bases,
        ctx.currency_units,
        work,
    )?;
    records.push(record);
    Ok(amount)
}
fn admit(m: &Money, template: &Money, ctx: &MarketContext<'_>) -> Result<(), ValuationError> {
    template.cmp_value(m, ctx.money_bases, ctx.currency_units)?;
    Ok(())
}
fn admit_history(
    req: &CaptureRequest<'_>,
    report: &CashReport,
    template: &Money,
    ctx: &MarketContext<'_>,
) -> Result<(), ValuationError> {
    if req.cash_basis.per.is_some() {
        return Err(error(
            102,
            "capture.cash_basis",
            "contract totals cannot be relabeled per acre or per another denominator",
        ));
    }

    report
        .check_money_context(ctx.money_bases, ctx.currency_units)
        .map_err(contract_error)?;
    if report.world() != req.world {
        return Err(error(
            115,
            "capture.cash.world",
            "contract replay and capture world differ",
        ));
    }
    if report.through() != req.through {
        return Err(error(
            118,
            "capture.cash.through",
            "both actual cash histories must end on the declared common through date",
        ));
    }
    if report.as_of() > req.as_known_at {
        return Err(error(
            108,
            "capture.cash.as_of",
            "contract replay was unavailable at the knowledge date",
        ));
    }
    admit(&report.totals().actual_cash, template, ctx)?;

    Ok(())
}

fn bounded(value: &Value) -> Result<Vec<u8>, ValuationError> {
    let bytes = canonical::encode(value)?;
    if bytes.len() > MAX_RECORD_BYTES {
        return Err(error(
            242,
            "capture.record",
            "capture record exceeds byte bound",
        ));
    }
    Ok(bytes)
}

/// Compute one complete, auditable owner-capture bridge. A fixed contract's
/// allocation is not a receipt: supplied scenario cash or actual contract cash
/// is mandatory even when all amounts are zero. All declarations are retained.
pub fn capture_value(
    req: &CaptureRequest<'_>,
    ctx: &MarketContext<'_>,
    rounding: &Rounding,
    work_limit: u64,
) -> Result<CaptureReport, ValuationError> {
    let mut work = WorkBudget::new(work_limit)?;
    if work_limit == 0 {
        return Err(error(
            242,
            "capture.work",
            "capture work budget is exhausted",
        ));
    }
    let template = match req.surplus {
        CaptureSurplus::Supplied(m) => m,
        CaptureSurplus::Physical { unit_change, .. } => unit_change,
    };
    admit(template, template, ctx)?;
    let scale = ctx.currency_units.scale(&template.unit)?;
    if rounding.rule != RoundingRule::HalfEven
        || rounding.scale != scale
        || rounding.validate().is_err()
    {
        return Err(error(
            121,
            "capture.rounding",
            "capture exports require an explicit HalfEven site and admitted currency scale",
        ));
    }
    crate::contracts::check_world(req.world).map_err(contract_error)?;
    if let Some(per) = &req.cash_basis.per {
        per.measurand()
            .validate()
            .map_err(|e| error(107, "capture.cash_basis", e.to_string()))?;
    }
    let physical_source = source(req.physical_source, req.as_known_at)?;
    let capture_source = source(req.capture_source, req.as_known_at)?;
    let cost_source = source(req.cost_source, req.as_known_at)?;
    for amount in req.costs.amounts() {
        admit(amount, template, ctx)?;
    }
    let mut rounding_records = Vec::new();
    let (surplus, surplus_input) = match req.surplus {
        CaptureSurplus::Supplied(m) => (m.clone(), variant("Supplied", m.to_value())),
        CaptureSurplus::Physical {
            unit_change,
            quantity,
            per,
        } => {
            if req.cash_basis.per.is_some() {
                return Err(error(
                    102,
                    "capture.cash_basis",
                    "aggregate physical surplus needs an explicit normalization before a per-denominator value",
                ));
            }
            same_coordinate(quantity, per, ctx.quantities).map_err(product_error)?;
            if per.fraction().is_zero() {
                return Err(error(
                    210,
                    "capture.price.per",
                    "price denominator must be positive",
                ));
            }
            let count = quantity.fraction().div(per.fraction(), &mut work)?;
            let exact = major(unit_change, scale, &mut work)?.mul(&count, &mut work)?;
            let amount = export(
                &exact,
                template,
                ctx,
                rounding,
                &mut work,
                &mut rounding_records,
            )?;
            (
                amount,
                variant(
                    "Physical",
                    obj([
                        ("unit_change", unit_change.to_value()),
                        (
                            "quantity",
                            quantity_record(quantity, ctx.quantities).map_err(product_error)?,
                        ),
                        (
                            "per",
                            quantity_record(per, ctx.quantities).map_err(product_error)?,
                        ),
                        (
                            "exact_major_surplus",
                            canonical::hex_bytes(&exact.to_bytes()),
                        ),
                    ]),
                ),
            )
        }
    };
    let zero = minor(0, template, ctx)?;
    let (mechanism, parties, rule_input) = match req.rule {
        CaptureRule::FixedStumpage { beneficiary } => {
            if beneficiary == CaptureParty::Landowner {
                return Err(error(
                    110,
                    "capture.fixed_stumpage",
                    "zero-pass-through beneficiary must be a non-owner party",
                ));
            }
            (
                CaptureMechanism::FixedStumpage,
                vec![(beneficiary, surplus.clone())],
                variant(
                    "FixedStumpage",
                    obj([("beneficiary", beneficiary.to_value())]),
                ),
            )
        }
        CaptureRule::DeliveredSale => (
            CaptureMechanism::DeliveredSale,
            vec![(CaptureParty::Landowner, surplus.clone())],
            Value::str("DeliveredSale"),
        ),
        CaptureRule::Share {
            owner_share,
            remainder_party,
        } => {
            if owner_share.num() < 0
                || (owner_share.num() as u64) > owner_share.den()
                || remainder_party == CaptureParty::Landowner
            {
                return Err(error(
                    110,
                    "capture.share",
                    "owner share must lie in [0,1] and remainder needs a distinct party",
                ));
            }
            let exact = major(&surplus, scale, &mut work)?
                .mul(&WideFrac::from_ratio(owner_share), &mut work)?;
            let owner = export(
                &exact,
                template,
                ctx,
                rounding,
                &mut work,
                &mut rounding_records,
            )?;
            // Assign the exact residual after the one declared owner rounding.
            // Independently rounding both parties can create or destroy cents.
            let other = surplus.checked_sub(&owner, ctx.money_bases, ctx.currency_units)?;
            (
                CaptureMechanism::SharingContract,
                vec![(CaptureParty::Landowner, owner), (remainder_party, other)],
                variant(
                    "Share",
                    obj([
                        ("owner_share", owner_share.to_value()),
                        ("remainder_party", remainder_party.to_value()),
                    ]),
                ),
            )
        }
        CaptureRule::Declared { mechanism, parties } => {
            if parties.len() > 5 {
                return Err(error(
                    101,
                    "capture.parties",
                    "a capture party may appear only once",
                ));
            }
            for (_, m) in parties {
                admit(m, template, ctx)?;
            }
            let mut sorted = parties.to_vec();
            sorted.sort_by_key(|(p, _)| *p);
            let wire = Value::Array(
                sorted
                    .iter()
                    .map(|(p, m)| Value::Array(vec![p.to_value(), m.to_value()]))
                    .collect(),
            );
            (
                mechanism,
                sorted,
                variant(
                    "Declared",
                    obj([("mechanism", mechanism.to_value()), ("parties", wire)]),
                ),
            )
        }
    };
    let owner_allocation = parties
        .iter()
        .find(|(p, _)| *p == CaptureParty::Landowner)
        .map_or_else(|| zero.clone(), |(_, m)| m.clone());
    let (owner_cash, cash_class, cash_input) = match req.cash {
        OwnerCash::Scenario {
            draw,
            amount,
            source: s,
        } => {
            admit(amount, template, ctx)?;
            let source = source(s, req.as_known_at)?;
            (
                amount.clone(),
                s.class.clone(),
                variant(
                    "Scenario",
                    obj([
                        ("draw", draw.to_value()),
                        ("amount", amount.to_value()),
                        ("source", source),
                    ]),
                ),
            )
        }
        OwnerCash::MatchedDeliveries {
            baseline,
            alternative,
        } => deliveries::difference(req, baseline, alternative, &surplus, ctx, &mut work)?,
        OwnerCash::ContractDifference {
            baseline,
            alternative,
        } => {
            admit_history(req, baseline, template, ctx)?;
            admit_history(req, alternative, template, ctx)?;
            let amount = alternative.totals().actual_cash.checked_sub(
                &baseline.totals().actual_cash,
                ctx.money_bases,
                ctx.currency_units,
            )?;
            (
                amount,
                evidence::meet(baseline.evidence(), alternative.evidence()),
                variant(
                    "ContractDifference",
                    obj([
                        ("baseline", baseline.digest().to_value()),
                        ("alternative", alternative.digest().to_value()),
                        ("baseline_available_at", baseline.as_of().to_value()),
                        ("alternative_available_at", alternative.as_of().to_value()),
                        ("baseline_cash", baseline.totals().actual_cash.to_value()),
                        (
                            "alternative_cash",
                            alternative.totals().actual_cash.to_value(),
                        ),
                    ]),
                ),
            )
        }
    };
    let mut costs = WideInt::from_i128(0);
    for cost in req.costs.amounts() {
        costs = costs.add(&WideInt::from_i128(cost.mantissa), &mut work)?;
    }
    let net = WideInt::from_i128(owner_cash.mantissa)
        .sub(&costs, &mut work)?
        .to_i128()?;
    let capture_class = evidence::meet(
        &evidence::meet(
            &evidence::meet(&EvidenceClass::Derived, &req.capture_source.class),
            &req.cost_source.class,
        ),
        &cash_class,
    );
    let class = evidence::meet(&capture_class, &req.physical_source.class);
    let bridge = ValueBridge::new(ValueBridgeInput {
        baseline: req.baseline,
        mechanism,
        physical: req.physical,
        total_surplus: surplus,
        owner_allocation,
        owner_cash,
        costs_and_risk: req.costs.clone(),
        net_after_costs_and_risk: minor(net, template, ctx)?,
        party_splits: parties,
        capture_evidence: capture_class,
    })
    .map_err(|r| ValuationError {
        detail: r.to_string(),
        refusal: r,
    })?;
    let inputs_value = obj([
        ("method", Value::str("owner-capture-v1")),
        ("baseline", req.baseline.to_value()),
        ("physical", req.physical.to_value()),
        ("world", req.world.to_value()),
        ("support", req.cash_basis.support.to_value()),
        ("per", record::denominator(&req.cash_basis.per)),
        ("through", req.through.to_value()),
        ("as_known_at", req.as_known_at.to_value()),
        ("surplus", surplus_input),
        ("rule", rule_input),
        ("cash", cash_input),
        ("costs_and_risk", req.costs.to_value()),
        ("physical_source", physical_source),
        ("capture_source", capture_source),
        ("cost_source", cost_source),
        (
            "money_basis",
            ctx.money_bases.get(template.basis)?.to_value(),
        ),
        ("currency_scale", scale.to_value()),
        ("rounding", rounding.to_value()),
    ]);
    let input_bytes = bounded(&inputs_value)?;
    let inputs = Digest32::derive("fforest-market/value/capture-input-v1", &input_bytes);
    let bytes = bounded(&obj([
        ("method", Value::str("owner-capture-v1")),
        (
            "label",
            Value::str("conditional owner capture; no payment or contract authority"),
        ),
        ("inputs", inputs.to_value()),
        ("input_data", inputs_value),
        ("bridge", bridge.to_value()),
        ("evidence", class.to_value()),
        ("rounding", rounding_records.to_value()),
        ("work_limit", work_limit.to_value()),
        ("work_used", work.used().to_value()),
    ]))?;
    let digest = Digest32::derive("fforest-market/value/capture-result-v1", &bytes);
    Ok(CaptureReport {
        bridge,
        evidence: class,
        inputs,
        bytes,
        digest,
        rounding: rounding_records,
        work_used: work.used(),
    })
}
