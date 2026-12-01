//! Supplied OwnImpact scenarios, with every assumed elasticity kept visible.
//!
//! The input called flow is total flow. The baseline is subtracted exactly
//! once before division by basket volume. No elasticity is fitted here.

use super::{
    ExactPrice, MarketContext, MarketError, MonetaryContext, NotCalibrated, PriceBasis,
    WorldConditionId,
};
use fforest_core::{
    money::{
        Money,
        wide::{WideFrac, WorkBudget},
    },
    refusal,
    units::{ExactQty, MeasuredQty, Ratio},
};

pub const MAX_IMPACT_MEMBERS: usize = 4_096;

/// An explicit roster of assumed scenario elasticities. There is no fitted
/// scalar constructor, default grid, or selected central member. Input order
/// and duplicates are retained, so the caller can account for every scenario.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImpactElasticityFamily {
    members: Vec<Ratio>,
}

impl ImpactElasticityFamily {
    pub fn assumed(members: Vec<Ratio>) -> Result<Self, MarketError> {
        if members.len() > MAX_IMPACT_MEMBERS {
            return Err(MarketError::at(
                refusal::code(242),
                "market.impact.members",
                "elasticity roster exceeds its bounded member count",
            ));
        }
        if members.is_empty() || members.iter().any(|eta| *eta < Ratio::ZERO) {
            return Err(MarketError::at(
                refusal::code(210),
                "market.impact.members",
                "supply at least one explicit nonnegative assumed elasticity",
            ));
        }
        Ok(Self { members })
    }

    pub fn members(&self) -> &[Ratio] {
        &self.members
    }
    pub fn calibration(&self) -> NotCalibrated {
        NotCalibrated
    }
}

/// Checked price and flow assumptions for p = max(0, p0*(1-eta*delta_share)).
/// All flows use the basis's exact physical coordinate and method edition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnImpact {
    basis: PriceBasis,
    p0: Money,
    money: MonetaryContext,
    family: ImpactElasticityFamily,
    baseline_flow: MeasuredQty,
    basket_volume: MeasuredQty,
}

impl OwnImpact {
    pub fn new(
        basis: PriceBasis,
        p0: Money,
        family: ImpactElasticityFamily,
        baseline_flow: ExactQty,
        basket_volume: ExactQty,
        context: &MarketContext<'_>,
        work_limit: u64,
    ) -> Result<Self, MarketError> {
        basis.check_registry(context.quantities)?;
        let money = MonetaryContext::new(&p0, context)?;
        if p0.mantissa < 0 || baseline_flow.mantissa < 0 || basket_volume.mantissa <= 0 {
            return Err(MarketError::at(
                refusal::code(210),
                "market.impact.domain",
                "baseline price/flow must be nonnegative and basket volume positive",
            ));
        }
        let mut work = WorkBudget::new(work_limit)?;
        let baseline_flow = basis.quantity(baseline_flow, context.quantities, &mut work)?;
        let basket_volume = basis.quantity(basket_volume, context.quantities, &mut work)?;
        Ok(Self {
            basis,
            p0,
            money,
            family,
            baseline_flow,
            basket_volume,
        })
    }

    pub fn price_basis(&self) -> &PriceBasis {
        &self.basis
    }
    pub fn baseline_price(&self) -> &Money {
        &self.p0
    }
    pub fn family(&self) -> &ImpactElasticityFamily {
        &self.family
    }
    pub fn baseline_flow(&self) -> &MeasuredQty {
        &self.baseline_flow
    }
    pub fn basket_volume(&self) -> &MeasuredQty {
        &self.basket_volume
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImpactPrice {
    eta: Ratio,
    price: ExactPrice,
}

impl ImpactPrice {
    pub fn eta(&self) -> Ratio {
        self.eta
    }
    pub fn price(&self) -> &ExactPrice {
        &self.price
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImpactResult {
    condition: WorldConditionId,
    calibration: NotCalibrated,
    model: OwnImpact,
    flow: MeasuredQty,
    delta_share: WideFrac,
    members: Vec<ImpactPrice>,
    work_used: u64,
}

impl ImpactResult {
    pub fn world_condition(&self) -> WorldConditionId {
        self.condition
    }
    pub fn calibration(&self) -> &NotCalibrated {
        &self.calibration
    }
    pub fn model(&self) -> &OwnImpact {
        &self.model
    }
    pub fn flow(&self) -> &MeasuredQty {
        &self.flow
    }
    pub fn delta_share(&self) -> &WideFrac {
        &self.delta_share
    }
    pub fn members(&self) -> &[ImpactPrice] {
        &self.members
    }
    pub fn work_used(&self) -> u64 {
        self.work_used
    }
}

/// Evaluate every supplied member without selecting or averaging them. Lower
/// total flow may increase a scenario price; the only clamp is the prescribed
/// floor at zero. Admission and bounded arithmetic precede the final result.
pub fn own_impact(
    model: &OwnImpact,
    flow: ExactQty,
    condition: WorldConditionId,
    context: &MarketContext<'_>,
    work_limit: u64,
) -> Result<ImpactResult, MarketError> {
    model.basis.check_registry(context.quantities)?;
    model.money.check_current(context)?;
    if flow.mantissa < 0 {
        return Err(MarketError::at(
            refusal::code(210),
            "market.impact.flow",
            "total supplied flow must be nonnegative",
        ));
    }
    let mut work = WorkBudget::new(work_limit)?;
    let flow = model.basis.quantity(flow, context.quantities, &mut work)?;
    let delta_share = flow
        .fraction()
        .sub(model.baseline_flow.fraction(), &mut work)?
        .div(model.basket_volume.fraction(), &mut work)?;
    let p0 = model.money.major_units(&model.p0, &mut work)?;
    let mut members = Vec::with_capacity(model.family.members.len());
    for &eta in &model.family.members {
        let multiplier = WideFrac::integer(1).sub(
            &WideFrac::from_ratio(eta).mul(&delta_share, &mut work)?,
            &mut work,
        )?;
        let candidate = p0.mul(&multiplier, &mut work)?;
        let value = if candidate.is_negative() {
            WideFrac::integer(0)
        } else {
            candidate
        };
        members.push(ImpactPrice {
            eta,
            price: ExactPrice {
                condition,
                calibration: NotCalibrated,
                price_basis: model.basis.clone(),
                money: model.money.clone(),
                value,
            },
        });
    }
    Ok(ImpactResult {
        condition,
        calibration: NotCalibrated,
        model: model.clone(),
        flow,
        delta_share,
        members,
        work_used: work.used(),
    })
}
