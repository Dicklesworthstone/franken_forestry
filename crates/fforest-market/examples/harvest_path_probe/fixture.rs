use fforest_claim::EvidenceClass;
use fforest_core::{
    ids::{
        Digest32, EvidenceRef, FamilyDigest, HostId, MethodEditionId, RoundingSiteId, SupportRef,
        TruthCommitment, WorldId, WorldKind,
    },
    money::{
        Compounding, DayCount, FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis,
        MoneyBasisBook, PriceLevel, RateClaim, RateSource, Rounding, RoundingRule, TaxBasis,
        wide::WorkBudget,
    },
    time::ForestTime,
    units::{
        Basis, BasisSet, ExactQty, MassGreen, MeasUnit, MeasurandId, MeasuredQty, QuantityKind,
        Ratio, UnitRegistry,
    },
};
use fforest_market::{
    market::{MarketContext, WorldConditionId},
    value::{
        BareContinuation, Carry, CashBasis, CashDenominator, PriceTransition, TimingBasis,
        TimingPriceState, TimingYear, ValuationEvidence, dcf::ValueSource,
        timing::path::HarvestPathPoint,
    },
};

pub fn id(n: u8) -> Digest32 {
    Digest32::derive("harvest-path-probe", &[n])
}
pub fn world() -> WorldKind {
    WorldKind::Sim {
        world: WorldId(id(80)),
        truth: TruthCommitment::new(
            FamilyDigest(id(81)),
            id(82),
            vec![],
            HostId::new("supplied-harvest-path").unwrap(),
        )
        .unwrap(),
    }
}
pub fn ratio(n: i64, d: u64) -> Ratio {
    Ratio::from_parts(n, d).unwrap()
}
pub fn at(year: usize) -> ForestTime {
    ForestTime::EPOCH
        .checked_add_days(year as i64 * 365)
        .unwrap()
}

pub struct Fixture {
    pub quantities: UnitRegistry,
    pub currencies: FaUnitScales,
    pub bases: MoneyBasisBook,
    pub usd: FaUnitRef,
    pub rate: RateClaim,
    pub evidence: ValuationEvidence,
    pub per: MeasuredQty,
    pub carry: Carry,
    pub bare: Money,
}
impl Fixture {
    pub fn new() -> Self {
        let quantities = UnitRegistry::embedded().unwrap();
        let usd = FaUnitRef {
            code: "USD".into(),
            version: 0,
        };
        let currencies = FaUnitScales::from_rows([(usd.clone(), 2)]).unwrap();
        let mut bases = MoneyBasisBook::default();
        let basis = bases
            .intern(MoneyBasis {
                level: PriceLevel::Nominal,
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            })
            .unwrap();
        let cash_per = CashDenominator::new(
            MeasurandId::new(
                QuantityKind::Area,
                MethodEditionId::new("harvest-path-acre-v1").unwrap(),
                BasisSet::new(),
            )
            .unwrap(),
            quantities
                .bind_exact(ExactQty::new(1, 0, MeasUnit(9)), BasisSet::new())
                .unwrap(),
        )
        .unwrap();
        let per = MeasuredQty::from_exact(
            ExactQty::new(1, 0, MeasUnit(4)),
            MeasurandId::new(
                QuantityKind::Mass,
                MethodEditionId::new("harvest-path-green-tonnes-v1").unwrap(),
                MassGreen::tags(),
            )
            .unwrap(),
            &quantities,
            &mut WorkBudget::default(),
        )
        .unwrap();
        let bare = Money::from_minor_units(0, usd.clone(), basis, &bases, &currencies).unwrap();
        Self {
            quantities,
            currencies,
            bases,
            usd,
            per,
            bare,
            carry: Carry::Excluded,
            rate: RateClaim {
                value: ratio(0, 1),
                basis,
                valuation_at: ForestTime::EPOCH,
                compounding: Compounding::Annual,
                day_count: DayCount::Act365Fixed,
                source: RateSource::Assumed,
            },
            evidence: ValuationEvidence {
                cash_basis: CashBasis {
                    support: SupportRef(id(90)),
                    per: Some(cash_per),
                },
                cash: EvidenceRef { digest: id(91) },
                cash_class: EvidenceClass::Assumed,
                rate: EvidenceRef { digest: id(92) },
                rate_class: EvidenceClass::Assumed,
            },
        }
    }
    pub fn context(&self) -> MarketContext<'_> {
        MarketContext {
            quantities: &self.quantities,
            money_bases: &self.bases,
            currency_units: &self.currencies,
        }
    }
    pub fn basis(&self) -> TimingBasis<'_> {
        TimingBasis {
            condition: WorldConditionId(id(93)),
            price_per: &self.per,
            bare: BareContinuation::Supplied(&self.bare),
            carry: &self.carry,
            rate: &self.rate,
            provenance: &self.evidence,
        }
    }
    pub fn money(&self, cents: i128) -> Money {
        Money::from_minor_units(
            cents,
            self.usd.clone(),
            self.rate.basis,
            &self.bases,
            &self.currencies,
        )
        .unwrap()
    }
    pub fn quantity(&self, tonnes: i128) -> MeasuredQty {
        MeasuredQty::from_exact(
            ExactQty::new(tonnes, 0, MeasUnit(4)),
            self.per.measurand().clone(),
            &self.quantities,
            &mut WorkBudget::default(),
        )
        .unwrap()
    }
    pub fn states(&self, cents: &[i128]) -> Vec<TimingPriceState> {
        cents
            .iter()
            .enumerate()
            .map(|(i, &price)| TimingPriceState {
                id: id(i as u8),
                price: self.money(price),
            })
            .collect()
    }
    pub fn years(&self, yields: &[i128]) -> Vec<TimingYear> {
        yields
            .iter()
            .enumerate()
            .map(|(i, &amount)| TimingYear {
                age: 25 + i as u16,
                yield_quantity: self.quantity(amount),
            })
            .collect()
    }
    pub fn path(&self, states: &[u8]) -> Vec<HarvestPathPoint> {
        states
            .iter()
            .enumerate()
            .map(|(i, &state)| HarvestPathPoint {
                age: 25 + i as u16,
                state: id(state),
                at: at(i),
                available_at: at(i),
                source: ValueSource {
                    reference: EvidenceRef { digest: id(94) },
                    class: EvidenceClass::Assumed,
                },
            })
            .collect()
    }
    pub fn rounding(&self) -> Rounding {
        Rounding {
            rule: RoundingRule::HalfEven,
            scale: 2,
            site: RoundingSiteId::new("harvest-path-probe.cents").unwrap(),
        }
    }
}

pub fn arc(from: u8, to: u8, n: i64, d: u64) -> PriceTransition {
    PriceTransition {
        from: id(from),
        to: id(to),
        probability: ratio(n, d),
    }
}

pub fn fair_two_state_law() -> Vec<PriceTransition> {
    vec![
        arc(0, 0, 1, 2),
        arc(0, 1, 1, 2),
        arc(1, 0, 1, 2),
        arc(1, 1, 1, 2),
    ]
}
