//! The plan's supplied haul-saving capture example; no authenticated contract.
#[allow(dead_code)]
#[path = "contract_cash_probe.rs"]
mod fixture;
use fforest_core::{
    data_contract::{CaptureCosts, CaptureParty},
    ids::{ClaimId, ClaimRef, EvidenceRef, RoundingSiteId, ScenarioDrawId, SupportRef},
    money::{Rounding, RoundingRule, wide::DEFAULT_WORK_LIMIT},
    units::{EvidenceClass, Ratio},
};
use fforest_market::{
    market::MarketContext,
    value::{CashBasis, capture::*},
};
use fixture::{Fixture, at, id};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let f = Fixture::new();
    let world = f.terms().world;
    let quantity = f.quantity(100_000);
    let per = f.quantity(1);
    let improvement = f.money(3);
    let source = CaptureSource {
        reference: EvidenceRef { digest: id(800) },
        class: EvidenceClass::Assumed,
        available_at: at(0),
    };
    let basis = CashBasis {
        support: SupportRef(id(801)),
        per: None,
    };
    let rounding = Rounding {
        rule: RoundingRule::HalfEven,
        scale: 2,
        site: RoundingSiteId::new("owner-capture-probe")?,
    };
    let context = MarketContext {
        quantities: &f.quantities,
        money_bases: &f.bases,
        currency_units: &f.currencies,
    };
    for (rule, owner, cost) in [
        (
            CaptureRule::FixedStumpage {
                beneficiary: CaptureParty::Hauler,
            },
            0,
            0,
        ),
        (
            CaptureRule::Share {
                owner_share: Ratio::new(1, 2)?,
                remainder_party: CaptureParty::Hauler,
            },
            150_000,
            75_000,
        ),
        (CaptureRule::DeliveredSale, 300_000, 75_000),
    ] {
        let cash = f.money(owner);
        let costs = CaptureCosts {
            implementation: f.money(cost),
            transaction: f.money(0),
            working_capital: f.money(0),
            financing: f.money(0),
            inventory_exposure: f.money(0),
            counterparty_risk: f.money(0),
        };
        let report = capture_value(
            &CaptureRequest {
                baseline: id(802),
                physical: ClaimRef {
                    id: ClaimId(id(803)),
                    assessment: None,
                },
                world: &world,
                cash_basis: &basis,
                through: at(365),
                as_known_at: at(365),
                surplus: CaptureSurplus::Physical {
                    unit_change: &improvement,
                    quantity: &quantity,
                    per: &per,
                },
                rule,
                cash: OwnerCash::Scenario {
                    draw: ScenarioDrawId(id(804)),
                    amount: &cash,
                    source: &source,
                },
                costs: &costs,
                physical_source: &source,
                capture_source: &source,
                cost_source: &source,
            },
            &context,
            &rounding,
            DEFAULT_WORK_LIMIT,
        )?;
        println!("{}", std::str::from_utf8(report.p8_bytes())?);
    }
    Ok(())
}
