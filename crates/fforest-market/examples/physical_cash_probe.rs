//! A supplied synthetic rotation, merchandising, owner cash and dated value.
//! Prices, growth, costs, settlement and terminal mark are assumptions.
//! Merchandising netback is deliberately different from the owner's price.

#[allow(dead_code)]
#[path = "harvest_bucking_probe/fixture.rs"]
pub mod market_fixture;
#[allow(dead_code)]
#[path = "physical_rotation.rs"]
pub mod physical_fixture;

use fforest_core::{
    ids::{
        ContinuationDigest, Digest32, EvidenceRef, RightsBundleRef, RoundingSiteId, ScenarioDrawId,
        SupportRef,
    },
    money::{
        Compounding, DayCount, FaUnitScales, Money, RateClaim, RateSource, Rounding, RoundingRule,
        wide::DEFAULT_WORK_LIMIT,
    },
    units::{EvidenceClass, MeasuredQty, Ratio},
};
use fforest_market::{
    market::MarketContext,
    regime::physical::{CompiledPhysicalRegime, PhysicalEvent},
    value::{CashBasis, ValuationError, dcf::*, physical_cash::*},
    woodflow::harvest_bucking::{
        HarvestBuckingReport, HarvestProfileBatch, buck_committed_harvest,
    },
};
pub use physical_fixture::{at, id};

pub fn source(n: u8) -> ProjectionSource {
    ProjectionSource {
        reference: EvidenceRef { digest: id(n) },
        class: EvidenceClass::Assumed,
        available_at: at(2029),
    }
}
pub fn rounding() -> Rounding {
    Rounding {
        rule: RoundingRule::HalfEven,
        scale: 2,
        site: RoundingSiteId::new("physical-cash-probe").unwrap(),
    }
}

pub struct SuppliedCut {
    pub event: Digest32,
    pub harvest: HarvestBuckingReport,
    pub prices: Vec<ProductOwnerPrice>,
    pub payments: Vec<PaymentShare>,
    pub source: ProjectionSource,
}
pub struct Fixture {
    pub market: market_fixture::Fixture,
    pub physical: CompiledPhysicalRegime,
    pub sales: Vec<SuppliedCut>,
    pub costs: Vec<ActionCost>,
    pub carry: Vec<IntervalCarry>,
    pub source: ProjectionSource,
    pub area: MeasuredQty,
    pub basis: CashBasis,
    pub template: Money,
}
impl Fixture {
    pub fn new() -> Self {
        let physical = physical_fixture::Fixture::new().compile().unwrap();
        Self::from_physical(physical)
    }
    pub fn from_physical(physical: CompiledPhysicalRegime) -> Self {
        let market = market_fixture::Fixture::new();
        let area = market.area(20);
        let template = market.money(0);
        let mut sales = Vec::new();
        for event in physical.events() {
            if let PhysicalEvent::Harvest { action, report } = event {
                if report.report().removals.is_empty() {
                    continue;
                }
                let harvest = merchandise(&physical, &market, action.event, 20, false);
                sales.push(SuppliedCut {
                    event: action.event,
                    harvest,
                    prices: vec![ProductOwnerPrice {
                        product: market.products.named("saw").unwrap().id(),
                        amount: market.money(1_000),
                        per: market.quantity(1),
                        source: source(80),
                    }],
                    payments: vec![
                        PaymentShare {
                            at: action.at,
                            share: Ratio::new(1, 2).unwrap(),
                        },
                        PaymentShare {
                            at: action.at.checked_add_days(30).unwrap(),
                            share: Ratio::new(1, 2).unwrap(),
                        },
                    ],
                    source: source(81),
                });
            }
        }
        let costs = physical
            .spec()
            .actions
            .iter()
            .map(|a| ActionCost {
                event: a.event,
                at: a.at,
                amount: market.money(100_000),
                source: source(82),
            })
            .collect();
        let carry = physical
            .spec()
            .boundaries
            .windows(2)
            .map(|p| IntervalCarry {
                from: p[0].at,
                to: p[1].at,
                amount: market.money(10_000),
                source: source(83),
            })
            .collect();
        Self {
            market,
            physical,
            sales,
            costs,
            carry,
            source: source(84),
            area,
            template,
            basis: CashBasis {
                support: SupportRef(id(85)),
                per: None,
            },
        }
    }
    pub fn context(&self) -> MarketContext<'_> {
        MarketContext {
            quantities: &self.market.units,
            money_bases: &self.market.bases,
            currency_units: &self.market.currencies,
        }
    }
    pub fn cuts(&self) -> Vec<CutSale<'_>> {
        self.sales
            .iter()
            .map(|sale| CutSale {
                event: sale.event,
                harvest: &sale.harvest,
                owner_prices: &sale.prices,
                settlements: &sale.payments,
                source: &sale.source,
            })
            .collect()
    }
    pub fn request<'a>(&'a self, cuts: &'a [CutSale<'a>]) -> PhysicalCashRequest<'a> {
        PhysicalCashRequest {
            regime: &self.physical,
            cuts,
            cash_basis: &self.basis,
            money_template: &self.template,
            stand_acres: &self.area,
            condition: self.market.economics().condition,
            draw: ScenarioDrawId(id(86)),
            action_costs: &self.costs,
            carry: PhysicalCarry::Included(&self.carry),
            source: &self.source,
            as_known_at: at(2029),
            horizon_end: at(2033),
        }
    }
    pub fn project(&self) -> Result<PhysicalCashProjection, ValuationError> {
        let cuts = self.cuts();
        project_regime_cash(
            &self.request(&cuts),
            &self.market.products,
            &self.context(),
            &rounding(),
            DEFAULT_WORK_LIMIT,
        )
    }
    /// The terminal mark explicitly covers the caller's whole residual-rights
    /// roster. Ordinary thinning/final-cut operating cash consumes no rights.
    pub fn value(
        &self,
        cash: &PhysicalCashProjection,
        units: &FaUnitScales,
        rate: Ratio,
    ) -> Result<DcfValuation, DcfError> {
        let rights = [RightsBundleRef(id(87))];
        let terms = RateClaim {
            value: rate,
            basis: self.market.basis,
            valuation_at: at(2029),
            compounding: Compounding::Annual,
            day_count: DayCount::Thirty360,
            source: RateSource::Assumed,
        };
        let source = ValueSource {
            reference: EvidenceRef { digest: id(88) },
            class: EvidenceClass::Assumed,
        };
        let terminal = [TerminalMark {
            rights: rights.to_vec(),
            at: at(2033),
            amount: self.market.money(500_000),
            continuation: ContinuationDigest(id(89)),
            draw: Some(ScenarioDrawId(id(86))),
            carry: cash.carry(),
            available_at: at(2029),
            source: source.clone(),
        }];
        discounted_cash_flow(
            &DcfRequest {
                cash: cash.cash(),
                rights: &rights,
                terminal: &terminal,
                carry: cash.carry(),
                rate: &terms,
                rate_source: &source,
                rate_available_at: at(2029),
                horizon_end: at(2033),
                as_known_at: at(2029),
                require_complete: true,
            },
            &self.market.bases,
            units,
            &rounding(),
            DEFAULT_WORK_LIMIT,
        )
    }
}

impl Default for Fixture {
    fn default() -> Self {
        Self::new()
    }
}

/// Reconstruct merchandising only from the immutable original cut. The
/// supplied candidates use two sale logs per represented stem, plus waste.
pub fn merchandise(
    physical: &CompiledPhysicalRegime,
    market: &market_fixture::Fixture,
    event_id: Digest32,
    acres: i128,
    all_waste: bool,
) -> HarvestBuckingReport {
    let cut = physical
        .events()
        .iter()
        .find_map(|event| match event {
            PhysicalEvent::Harvest { action, report } if action.event == event_id => Some(report),
            _ => None,
        })
        .unwrap();
    let report = cut.report();
    let profiles = report
        .removals
        .iter()
        .map(|removed| {
            let mut profile = market.profile(removed.opening);
            // A foot is 1524 fifths of a millimetre. The widening f32
            // product is exact; integer division gives the required floor.
            let fifths = f64::from(removed.opening.ht_ft) * 1524.0;
            assert!(fifths >= 0.0 && fifths < 5.0 * (f64::from(u32::MAX) + 1.0));
            let top = (fifths as u64 / 5) as u32;
            profile.stations.last_mut().unwrap().height_mm = top;
            profile.waste[0].to_mm = top;
            if all_waste {
                profile.logs.clear();
                profile.prices.clear();
                profile.waste[0].from_mm = 0;
            }
            profile
        })
        .collect();
    buck_committed_harvest(
        cut,
        &report.context,
        HarvestProfileBatch {
            context: report.context.clone(),
            opening: report.opening,
            stand_acres: market.area(acres),
            evidence: market_fixture::proof(6),
            profiles,
        },
        &market.products,
        &market.economics(),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = Fixture::new();
    let projection = fixture.project()?;
    println!("Supplied synthetic 20-acre rotation; all model inputs and owner prices are assumed.");
    println!("Physical cuts: thin 20 trees/ac, final cut about 64.8 trees/ac, then replant.");
    for cut in projection.cuts() {
        println!(
            "Cut {}: owner proceeds {} cents across {} dated payments",
            cut.event(),
            cut.gross().mantissa,
            cut.payments().len()
        );
    }
    println!(
        "Projected operating/carry cash: {} cents",
        projection
            .cash()
            .lines()
            .iter()
            .map(|line| line.cash.amount.mantissa)
            .sum::<i128>()
    );
    for rate in [Ratio::ZERO, Ratio::new(1, 20)?] {
        let value = fixture.value(&projection, &fixture.market.currencies, rate)?;
        println!(
            "DCF at {rate:?}, including explicit $5,000 residual-rights mark: {} cents ({:?})",
            value.total().amount.mantissa,
            value.coverage()
        );
    }
    println!(
        "Only supplied scenario proceeds: no invoice, actual receipt or owner-price inference from netbacks."
    );
    let site = physical_fixture::Fixture::new().compile_site(&physical_fixture::site_draw())?;
    let site_fixture = Fixture::from_physical(site);
    let site_cash = site_fixture.project()?;
    let rate = Ratio::new(1, 20)?;
    let site_value = site_fixture.value(&site_cash, &site_fixture.market.currencies, rate)?;
    let baseline = fixture.value(&projection, &fixture.market.currencies, rate)?;
    assert_eq!(
        site_cash.cuts()[0].gross().mantissa,
        projection.cuts()[0].gross().mantissa
    );
    assert!(site_cash.cuts()[1].gross().mantissa > projection.cuts()[1].gross().mantissa);
    assert!(site_value.total().amount.mantissa > baseline.total().amount.mantissa);
    println!(
        "With the same prices and actions, site-model survival changes final-cut proceeds from {} to {} cents and 5% DCF from {} to {} cents.",
        projection.cuts()[1].gross().mantissa,
        site_cash.cuts()[1].gross().mantissa,
        baseline.total().amount.mantissa,
        site_value.total().amount.mantissa
    );
    println!("Projection: {}", projection.digest());
    Ok(())
}
