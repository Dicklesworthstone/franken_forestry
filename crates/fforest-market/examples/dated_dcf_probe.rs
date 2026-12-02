//! Synthetic actual-cash timing, not an authenticated contract or appraisal.
#[allow(dead_code)]
#[path = "contract_cash_probe.rs"]
mod fixture;

use fforest_core::{
    ids::{EvidenceRef, RightsBundleRef, RoundingSiteId, SupportRef},
    money::{
        Compounding, DayCount, RateClaim, RateSource, Rounding, RoundingRule,
        wide::DEFAULT_WORK_LIMIT,
    },
    units::{EvidenceClass, Ratio},
};
use fforest_market::{
    contracts::ContractAction,
    value::{CashBasis, dcf::*},
};
use fixture::{Fixture, at, id};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let f = Fixture::new();
    let rate = RateClaim {
        value: Ratio::new(1, 20)?,
        basis: f.basis,
        valuation_at: at(0),
        compounding: Compounding::Annual,
        day_count: DayCount::Act365Fixed,
        source: RateSource::Assumed,
    };
    let rate_source = ValueSource {
        reference: EvidenceRef { digest: id(800) },
        class: EvidenceClass::Assumed,
    };
    let rounding = Rounding {
        rule: RoundingRule::HalfEven,
        scale: 2,
        site: RoundingSiteId::new("dated-dcf-probe")?,
    };
    for day in [0, 60] {
        let report = f.replay(
            &f.terms(),
            &[
                f.invoice(1, 0, 101, 1000, 0),
                f.event(
                    2,
                    day,
                    ContractAction::Payment {
                        invoice: id(101),
                        principal: f.money(100_000),
                        holdback_release: f.money(0),
                    },
                ),
            ],
        )?;
        let cash = CashSet::from_contract(
            &report,
            CashBasis {
                support: SupportRef(id(801)),
                per: None,
            },
            &f.bases,
            &f.currencies,
        )?;
        let value = discounted_cash_flow(
            &DcfRequest {
                cash: &cash,
                rights: &[RightsBundleRef(id(802))],
                terminal: &[],
                carry: CarryTreatment::Excluded,
                rate: &rate,
                rate_source: &rate_source,
                rate_available_at: at(0),
                horizon_end: at(365),
                as_known_at: at(365),
                require_complete: false,
            },
            &f.bases,
            &f.currencies,
            &rounding,
            DEFAULT_WORK_LIMIT,
        )?;
        println!("{}", std::str::from_utf8(value.p8_bytes())?);
    }
    Ok(())
}
