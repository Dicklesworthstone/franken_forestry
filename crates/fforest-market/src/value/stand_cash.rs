//! Hypothetical stumpage on one compiled Sim realization. The compiler's
//! removal quantities are standing cubic feet per acre. They are neither
//! mill deliveries nor observations of realized revenue.
mod comparison;
mod funded;
mod harvest;
mod offers;
mod pooled;
mod posterior;
mod reserve;
mod sensitivity;
mod separation;
mod volume_check;
pub use comparison::{StockTerms, compare_posterior};
pub use harvest::price::{
    HarvestPriceGoal, HarvestPriceTarget, PriceDecision, PriceThreshold, PriceTrial, price_for_pv,
};
pub use harvest::regret::{HarvestRegret, RegretPlan, harvest_regret};
pub use harvest::{
    CapacityBand, CapacityStudy, CapacityUpgrade, FlowCheck, FundedHarvest, FundedRevision,
    HarvestAllocation, HarvestLimits, HarvestPlan, HarvestSelection, HeldHarvest, OfferOpeningBand,
    OpeningBand, OpeningChoice, ProductFlow, capacity_bands, offer_opening_bands, opening_bands,
    plan_funded_mapped, plan_funded_range, plan_funded_study, plan_mapped, replan_funded_mapped,
    replan_funded_range, replan_funded_study, replan_mapped,
};
pub use offers::{CapacityChoice, CapacityCommitment, CapacityMenu, CapacityOffer, OfferOutcome};
pub use pooled::{PooledCash, PropertyFunding, dated_property_cash, pooled_cash};
pub use posterior::value_posterior;
pub use reserve::CashReserve;
pub use sensitivity::posterior_price_bands;
pub use separation::{HarvestSeparation, SeparationCheck};
pub use volume_check::{VolumeCheck, VolumePlan};

use super::{CashBasis, CashDenominator, ValuationError, dcf::*};
use crate::regime::{CashEvent, CashItem, StandBeliefRef, UNIT_CUFT_PER_ACRE};
use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    data_contract::FIA_UNIT_TREES_PER_ACRE,
    ids::{
        ContinuationDigest, Digest32, EvidenceRef, MethodEditionId, RealizationIdx, RegimeId,
        RightsBundleRef, RoundingSiteId, ScenarioDrawId, StandId, SupportRef, WorldKind,
    },
    money::{
        Compounding, DatedCash, DayCount, DiscountBounds, FaUnitRef, FaUnitScales, Financing,
        Money, MoneyBasis, MoneyBasisBook, PriceLevel, RateClaim, RateSource, Rounding,
        RoundingRule, TaxBasis,
        wide::{DEFAULT_WORK_LIMIT, WideFrac, WorkBudget},
    },
    refusal,
    time::{CivilDate, ForestTime},
    units::{
        BasisSet, EvidenceClass, ExactQty, MeasUnit, MeasurandId, ProductClass, QuantityKind,
        Ratio, UnitRegistry,
    },
};
use fforest_growth::{
    cards::{TreatmentKind, UNIT_DIMENSIONLESS},
    inventory::obs::VolumeFt3Ac,
    state::{PRODUCTS, ProductVec},
};

#[derive(Debug, Clone, PartialEq)]
pub struct StandPath {
    pub column: Digest32,
    pub regime: RegimeId,
    pub world: WorldKind,
    pub belief: StandBeliefRef,
    pub realization: RealizationIdx,
    pub horizon_years: u16,
    pub terminal_at: ForestTime,
    pub events: Vec<CashEvent>,
    /// One vector for every boundary, including the opening and terminal dates.
    pub removals: Vec<ProductVec>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnnualCarry {
    Excluded,
    CentsPerAcre(u64),
}

/// Explicit nominal USD cents, before tax and financing. Marks are keyed
/// to the actual columns so reversing the comparison preserves each mark.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandTerms {
    pub cents_per_ccf: Vec<(ProductClass, u64)>,
    pub thin_cents_per_acre: u64,
    pub plant_cents_per_tree: u64,
    pub obligation_cents_per_acre: u64,
    pub carry: AnnualCarry,
    pub terminal_cents_per_acre: [(Digest32, i64); 2],
    pub rate_bps: u32,
}

fn check_quotes(prices: &[(ProductClass, u64)]) -> Result<(), DcfError> {
    for (i, (product, _)) in prices.iter().enumerate() {
        if prices[..i].iter().any(|(p, _)| p == product) {
            return Err(invalid(110, "duplicate stumpage quote"));
        }
    }
    Ok(())
}

fn quote_table(prices: &[(ProductClass, u64)]) -> Value {
    obj(prices.iter().map(|(p, q)| {
        (
            p.to_value().as_str().expect("product name").to_owned(),
            q.to_value(),
        )
    }))
}

impl StandTerms {
    /// A stable declaration for the DCF input evidence and scenario identity.
    pub fn declaration(&self) -> Value {
        let mut marks = self.terminal_cents_per_acre;
        marks.sort_by_key(|x| x.0);
        obj([
            ("cents_per_ccf", quote_table(&self.cents_per_ccf)),
            ("thin_cents_per_acre", self.thin_cents_per_acre.to_value()),
            ("plant_cents_per_tree", self.plant_cents_per_tree.to_value()),
            (
                "obligation_cents_per_acre",
                self.obligation_cents_per_acre.to_value(),
            ),
            (
                "annual_carry_cents_per_acre",
                match self.carry {
                    AnnualCarry::Excluded => Value::str("excluded"),
                    AnnualCarry::CentsPerAcre(c) => c.to_value(),
                },
            ),
            (
                "terminal_cents_per_acre",
                obj(marks.map(|(id, value)| (format!("COL-{}", id.to_hex()), value.to_value()))),
            ),
            ("rate_bps", self.rate_bps.to_value()),
        ])
    }
}

#[derive(Debug)]
pub struct StandValue {
    pub valuation: DcfValuation,
    /// Each settlement, with its dated activity or annual carry attribution.
    pub payments: Vec<Value>,
}

fn invalid(code: u16, detail: impl Into<String>) -> DcfError {
    ValuationError::new(refusal::code(code), "value.stand_cash", detail).into()
}

fn quoted_cents(volume: VolumeFt3Ac, price: u64, work: &mut WorkBudget) -> Result<i128, DcfError> {
    product_cents(&volume.exact(work)?, price, work)
}

fn product_cents(
    cubic_feet: &WideFrac,
    price: u64,
    work: &mut WorkBudget,
) -> Result<i128, DcfError> {
    Ok(cubic_feet
        .mul(&WideFrac::integer(i128::from(price)), work)?
        .div(&WideFrac::integer(100), work)?
        .round(RoundingRule::HalfEven, work)?)
}

/// Current standing ft³/ac. The inventory reader verifies one common cut
/// and complete, disjoint support before supplying ownership rows in ID order.
pub enum OpeningStock<'a> {
    PerAcre(ProductVec),
    Ownership(&'a [(StandId, ExactQty, ProductVec)]),
}

fn gis_scale(work: &mut WorkBudget) -> Result<(UnitRegistry, WideFrac), DcfError> {
    use fforest_growth::inventory::belief::UNIT_ACRE;
    use fforest_landbase::UNIT_SQUARE_METRE;

    let registry = UnitRegistry::embedded().map_err(|e| invalid(110, e.to_string()))?;
    let si = |id| {
        registry
            .row(id)
            .filter(|r| r.dimension == QuantityKind::Area && r.bases.is_empty())
            .and_then(|r| r.si)
            .ok_or_else(|| invalid(110, "expected a registered area unit"))
    };
    let ratio = si(UNIT_ACRE)?
        .checked_div(si(UNIT_SQUARE_METRE)?)
        .filter(|r| r.num() > 0)
        .ok_or_else(|| invalid(110, "invalid acre conversion"))?;
    let acres_per_cm2 = WideFrac::integer(i128::from(ratio.den()))
        .div(&WideFrac::integer(10_000 * i128::from(ratio.num())), work)?;
    Ok((registry, acres_per_cm2))
}

fn gis_weight(registry: &UnitRegistry, area: ExactQty) -> Result<WideFrac, DcfError> {
    if area.unit != fforest_landbase::UNIT_SQUARE_METRE || area.scale != 4 || area.mantissa <= 0 {
        return Err(invalid(110, "expected positive GIS area in cm²"));
    }
    registry
        .bind_exact(area, BasisSet::new())
        .map_err(|e| invalid(110, e.to_string()))?;
    Ok(WideFrac::integer(area.mantissa))
}

/// Multiply each represented rate by its exact GIS area before converting
/// the summed weight to acres. Never settle from a rounded display total.
fn ownership_stock(
    stands: &[(StandId, ExactQty, ProductVec)],
    work: &mut WorkBudget,
) -> Result<[WideFrac; PRODUCTS.len()], DcfError> {
    if stands.is_empty() || stands.windows(2).any(|pair| pair[0].0 >= pair[1].0) {
        return Err(invalid(110, "expected distinct mapped stands in ID order"));
    }
    let (registry, acres_per_cm2) = gis_scale(work)?;
    let mut sums = std::array::from_fn(|_| WideFrac::integer(0));
    for (_, area, rates) in stands {
        let weight = gis_weight(&registry, *area)?;
        for (sum, rate) in sums.iter_mut().zip(rates.0) {
            if rate != 0.0 {
                let term = VolumeFt3Ac(rate).exact(work)?.mul(&weight, work)?;
                *sum = sum.add(&term, work)?;
            }
        }
    }
    for sum in &mut sums {
        *sum = sum.mul(&acres_per_cm2, work)?;
    }
    Ok(sums)
}

fn per_acre(
    vector: ProductVec,
    work: &mut WorkBudget,
) -> Result<[WideFrac; PRODUCTS.len()], DcfError> {
    let mut rates = std::array::from_fn(|_| WideFrac::integer(0));
    for (rate, v) in rates.iter_mut().zip(vector.0) {
        *rate = VolumeFt3Ac(v).exact(work)?;
    }
    Ok(rates)
}

fn settle_opening(
    volumes: [WideFrac; PRODUCTS.len()],
    prices: &[(ProductClass, u64)],
    work: &mut WorkBudget,
) -> Result<([i64; PRODUCTS.len()], i64), DcfError> {
    let mut marks = [0; PRODUCTS.len()];
    let mut total = 0_i64;
    for ((product, volume), mark) in PRODUCTS.into_iter().zip(volumes).zip(&mut marks) {
        let cents = if volume.is_zero() {
            0
        } else {
            let &(_, price) = prices.iter().find(|(p, _)| *p == product).ok_or_else(|| {
                invalid(110, format!("missing opening stock quote for {product:?}"))
            })?;
            i64::try_from(product_cents(&volume, price, work)?)
                .map_err(|_| invalid(242, "opening stock mark overflow"))?
        };
        total = total
            .checked_add(cents)
            .ok_or_else(|| invalid(242, "opening stock mark overflow"))?;
        *mark = cents;
    }
    Ok((marks, total))
}

/// Hypothetical nominal USD at the opening, before costs, tax or financing.
/// One CCF is 100 ft³. Round once per product across the entire support.
pub fn value_opening(
    stock: OpeningStock<'_>,
    prices: &[(ProductClass, u64)],
) -> Result<Value, DcfError> {
    check_quotes(prices)?;
    let mut work = WorkBudget::new(DEFAULT_WORK_LIMIT)?;
    let (unit, volumes) = match stock {
        OpeningStock::PerAcre(vector) => ("USD cents/ac", per_acre(vector, &mut work)?),
        OpeningStock::Ownership(rows) => ("USD cents", ownership_stock(rows, &mut work)?),
    };
    let (marks, total) = settle_opening(volumes, prices, &mut work)?;
    let rows = PRODUCTS
        .into_iter()
        .zip(marks)
        .map(|(product, cents)| obj([("product", product.to_value()), ("cents", cents.to_value())]))
        .collect();
    Ok(obj([
        ("unit", Value::str(unit)),
        ("cents_per_ccf", quote_table(prices)),
        ("by_product", Value::Array(rows)),
        ("total_cents", total.to_value()),
    ]))
}

/// Assumed end-of-horizon value of two saved forests. The quote schedule
/// is independent of the prices paid for earlier removals.
#[derive(Debug)]
pub struct StockMarks {
    amounts: [(Digest32, i64); 2],
    closing: [(Digest32, ProductVec); 2],
    prices: Vec<(ProductClass, u64)>,
    non_timber_cents_per_acre: i64,
    columns: Value,
}

impl StockMarks {
    /// Supply only the final post-treatment closing vector, in ft³/ac, for
    /// each column. Round once per product, then add the non-timber residual.
    pub fn new(
        mut closing: [(Digest32, ProductVec); 2],
        prices: &[(ProductClass, u64)],
        non_timber_cents_per_acre: i64,
    ) -> Result<Self, DcfError> {
        closing.sort_by_key(|x| x.0);
        if closing[0].0 == closing[1].0 {
            return Err(invalid(703, "expected distinct closing inventories"));
        }
        check_quotes(prices)?;
        let mut work = WorkBudget::new(DEFAULT_WORK_LIMIT)?;
        let mut amounts = closing.map(|(id, _)| (id, 0));
        let mut columns = Vec::new();
        for ((id, volume), (_, amount)) in closing.into_iter().zip(&mut amounts) {
            let mut total = i128::from(non_timber_cents_per_acre);
            let mut rows = Vec::new();
            for (product, v) in PRODUCTS.into_iter().zip(volume.0) {
                if v == 0.0 {
                    continue;
                }
                let &(_, price) = prices.iter().find(|(p, _)| *p == product).ok_or_else(|| {
                    invalid(110, format!("missing closing stock quote for {product:?}"))
                })?;
                let cents = quoted_cents(VolumeFt3Ac(v), price, &mut work)?;
                total = total
                    .checked_add(cents)
                    .ok_or_else(|| invalid(242, "stock mark overflow"))?;
                rows.push(obj([
                    ("product", product.to_value()),
                    ("ft3_per_acre", v.to_value()),
                    ("cents_per_ccf", price.to_value()),
                    ("cents_per_acre", cents.to_value()),
                ]));
            }
            *amount = i64::try_from(total).map_err(|_| invalid(242, "stock mark overflow"))?;
            columns.push((
                format!("COL-{}", id.to_hex()),
                obj([
                    ("by_product", Value::Array(rows)),
                    ("total_cents_per_acre", amount.to_value()),
                ]),
            ));
        }
        Ok(Self {
            amounts,
            closing,
            prices: prices.to_vec(),
            non_timber_cents_per_acre,
            columns: obj(columns),
        })
    }

    pub fn amounts(&self) -> [(Digest32, i64); 2] {
        self.amounts
    }

    pub fn declaration(&self) -> Value {
        obj([
            (
                "non_timber_cents_per_acre",
                self.non_timber_cents_per_acre.to_value(),
            ),
            ("cents_per_ccf", quote_table(&self.prices)),
            ("columns", self.columns.clone()),
        ])
    }

    fn check_terms(&self, terms: &StandTerms) -> Result<(), DcfError> {
        let mut supplied = terms.terminal_cents_per_acre;
        supplied.sort_by_key(|x| x.0);
        if supplied != self.amounts {
            return Err(invalid(
                218,
                "stand terms disagree with the closing stock marks",
            ));
        }
        Ok(())
    }

    /// Keep the quote schedule and both closing balances in the scenario
    /// identity, even when alternative schedules round to the same cents.
    pub fn value_pair(
        &self,
        a: &StandPath,
        b: &StandPath,
        terms: &StandTerms,
    ) -> Result<[StandValue; 2], DcfError> {
        evaluate_pair(a, b, terms, Some(self), |value, _, _, _| Ok(value))
    }

    /// Change only the named terminal quote, preserving the removal schedule.
    pub fn price_bands(
        &self,
        a: &StandPath,
        b: &StandPath,
        terms: &StandTerms,
        product: ProductClass,
        low: u64,
        high: u64,
    ) -> Result<Vec<StandPriceBand>, DcfError> {
        self.quote_bands(a, b, terms, MappedQuote::Closing(product), low, high)
    }

    /// Vary one product on fixed paths. Validate the supplied scenario
    /// before a trial can replace either price or its resolved marks.
    pub fn quote_bands(
        &self,
        a: &StandPath,
        b: &StandPath,
        terms: &StandTerms,
        quote: MappedQuote,
        low: u64,
        high: u64,
    ) -> Result<Vec<StandPriceBand>, DcfError> {
        self.value_pair(a, b, terms)?;
        price_bands(low, high, |price| quote.value_at(a, b, terms, self, price))
    }
}

fn dates(path: &StandPath) -> Result<Vec<ForestTime>, DcfError> {
    let (end, us) = path.terminal_at.to_civil();
    let years = path.horizon_years;
    if !(1..=200).contains(&years) || us != 0 || path.removals.len() != usize::from(years) + 1 {
        return Err(invalid(
            218,
            "expected one removal vector per annual boundary",
        ));
    }
    (end.year() - i32::from(years)..=end.year())
        .map(|year| {
            let day = CivilDate::new(year, end.month(), end.day())
                .map_err(|_| invalid(110, "unsupported growth anniversary"))?;
            ForestTime::from_civil(day, 0).ok_or_else(|| invalid(218, "invalid boundary time"))
        })
        .collect()
}

struct Settlement {
    at: ForestTime,
    item: CashItem,
    cents: i128,
    quantity: Value,
}

/// Check every row before pricing. Sum the fragments in their compiler
/// order and verify the exact same binary64 group total as the witness.
fn settlements(
    path: &StandPath,
    terms: &StandTerms,
    dates: &[ForestTime],
) -> Result<Vec<Settlement>, DcfError> {
    if path.events.len() > MAX_DCF_ROWS {
        return Err(invalid(242, "too many stand activities"));
    }
    let mut removed = vec![ProductVec::ZERO; dates.len()];
    let mut carry = false;
    let mut rows = Vec::new();
    for event in &path.events {
        let i = dates
            .binary_search(&event.at)
            .map_err(|_| invalid(218, "cash event outside growth boundaries"))?;
        let q = &event.qty;
        if !q.bases.is_empty() || !q.v.is_finite() || q.v < 0. {
            return Err(invalid(105, "invalid activity quantity or basis"));
        }
        let unit_count = q.unit == UNIT_DIMENSIONLESS && q.v == 1.;
        let cost = match &event.item {
            CashItem::Removal { product } if q.unit == UNIT_CUFT_PER_ACRE && q.v > 0. => {
                let p = PRODUCTS
                    .iter()
                    .position(|p| p == product)
                    .ok_or_else(|| invalid(105, "unknown product"))?;
                removed[i].0[p] += q.v;
                continue;
            }
            CashItem::Treatment(TreatmentKind::Thin) if unit_count => {
                i128::from(terms.thin_cents_per_acre)
            }
            CashItem::Treatment(TreatmentKind::PlantingDensity)
                if q.unit == FIA_UNIT_TREES_PER_ACRE
                    && q.v.fract() == 0.
                    && q.v <= u32::MAX as f64 =>
            {
                i128::from(q.v as u32) * i128::from(terms.plant_cents_per_tree)
            }
            CashItem::Obligation(_) if unit_count => i128::from(terms.obligation_cents_per_acre),
            CashItem::Carry
                if !carry
                    && event.at == path.terminal_at
                    && q.unit == UNIT_DIMENSIONLESS
                    && q.v == f64::from(path.horizon_years) =>
            {
                carry = true;
                continue;
            }
            _ => {
                return Err(invalid(
                    110,
                    format!(
                        "unsupported activity, duplicate carry or wrong unit: {:?}",
                        event.item
                    ),
                ));
            }
        };
        rows.push(Settlement {
            at: event.at,
            item: event.item.clone(),
            cents: -cost,
            quantity: q.to_value(),
        });
    }
    if !carry || removed != path.removals {
        return Err(invalid(
            218,
            "carry marker missing or removals differ from the per-boundary witnesses",
        ));
    }
    let mut work = WorkBudget::new(DEFAULT_WORK_LIMIT)?;
    for (i, vector) in removed.into_iter().enumerate() {
        for (product, volume) in PRODUCTS.into_iter().zip(vector.0) {
            if volume == 0. {
                continue;
            }
            let price = terms
                .cents_per_ccf
                .iter()
                .find(|(p, _)| *p == product)
                .ok_or_else(|| invalid(110, format!("missing stumpage quote for {product:?}")))?
                .1;
            let cents = quoted_cents(VolumeFt3Ac(volume), price, &mut work)?;
            rows.push(Settlement {
                at: dates[i],
                item: CashItem::Removal { product },
                cents,
                quantity: obj([
                    ("ft3_per_acre", volume.to_value()),
                    ("cents_per_ccf", price.to_value()),
                ]),
            });
        }
    }
    if let AnnualCarry::CentsPerAcre(amount) = terms.carry {
        for &at in &dates[1..] {
            rows.push(Settlement {
                at,
                item: CashItem::Carry,
                cents: -i128::from(amount),
                quantity: obj([("years", Value::Int(1))]),
            });
        }
    }
    rows.sort_by_key(|row| row.at);
    Ok(rows)
}

/// Price the same declared schedule against two distinct prescriptions.
/// This returns the two values in input order, with no ranking or certificate.
pub fn value_stand_pair(
    a: &StandPath,
    b: &StandPath,
    terms: &StandTerms,
) -> Result<[StandValue; 2], DcfError> {
    evaluate_pair(a, b, terms, None, |value, _, _, _| Ok(value))
}

// The assumption file quotes cents. Verify the source tables once even
// when a price search revalues thousands of pairs in the same process.
fn stand_units() -> Result<&'static FaUnitScales, DcfError> {
    use fforest_core::money::{MoneyError, fa_laws};
    use std::sync::OnceLock;
    static UNITS: OnceLock<Result<FaUnitScales, MoneyError>> = OnceLock::new();
    UNITS
        .get_or_init(|| {
            fa_laws::verify_pinned_fa_tables()?;
            Ok(fa_laws::pinned_fa_unit_scales())
        })
        .as_ref()
        .map_err(|error| error.clone().into())
}

fn evaluate_pair<T>(
    a: &StandPath,
    b: &StandPath,
    terms: &StandTerms,
    stock: Option<&StockMarks>,
    finish: impl Fn(StandValue, &CashSet, &MoneyBasisBook, &FaUnitScales) -> Result<T, DcfError>,
) -> Result<[T; 2], DcfError> {
    if let Some(marks) = stock {
        marks.check_terms(terms)?;
    }
    if !matches!(a.world, WorldKind::Sim { .. }) || a.world != b.world {
        return Err(invalid(114, "expected one shared Sim world"));
    }
    if a.belief != b.belief
        || a.realization != b.realization
        || a.horizon_years != b.horizon_years
        || a.terminal_at != b.terminal_at
        || a.column == b.column
        || a.regime == b.regime
    {
        return Err(invalid(
            703,
            "need distinct prescriptions on one opening, cut, realization and horizon",
        ));
    }
    for id in [a.column, b.column] {
        if !terms
            .terminal_cents_per_acre
            .iter()
            .any(|(key, _)| *key == id)
        {
            return Err(invalid(
                110,
                "supply one terminal value per selected column",
            ));
        }
    }
    check_quotes(&terms.cents_per_ccf)?;
    let dates = dates(a)?;
    let at = dates[0];
    let usd = FaUnitRef {
        code: "USD".into(),
        version: 0,
    };
    let units = stand_units()?;
    let mut bases = MoneyBasisBook::default();
    let basis = bases.intern(MoneyBasis {
        level: PriceLevel::Nominal,
        tax: TaxBasis::PreTax,
        financing: Financing::Unlevered,
    })?;
    let money = |n| Money::from_minor_units(n, usd.clone(), basis, &bases, units);
    let rate = RateClaim {
        value: Ratio::new(i64::from(terms.rate_bps), 10_000)
            .map_err(|_| invalid(110, "invalid rate"))?,
        basis,
        valuation_at: at,
        compounding: Compounding::Annual,
        day_count: DayCount::Thirty360,
        source: RateSource::Assumed,
    };
    let rounding = Rounding {
        rule: RoundingRule::HalfEven,
        scale: units.scale(&usd)?,
        site: RoundingSiteId::new("stand-cash").map_err(|_| invalid(218, "rounding site"))?,
    };
    let area = MeasurandId::new(
        QuantityKind::Area,
        MethodEditionId::new("stand-acre-v1").map_err(|_| invalid(218, "acre method"))?,
        BasisSet::new(),
    )?;
    let acre = UnitRegistry::embedded()
        .map_err(|_| invalid(218, "unit registry"))?
        .bind_exact(ExactQty::new(1, 0, MeasUnit(9)), BasisSet::new())
        .map_err(|_| invalid(107, "acre unit"))?;
    let support = Digest32::derive(
        "fforest-market/stand-cash/opening-v1",
        &canonical::to_bytes(&a.belief)?,
    );
    let per_acre = CashBasis {
        support: SupportRef(support),
        per: Some(CashDenominator::new(area, acre)?),
    };
    let declaration = match stock {
        None => terms.declaration(),
        Some(marks) => obj([
            ("terms", terms.declaration()),
            ("terminal_stock", marks.declaration()),
        ]),
    };
    let digest = Digest32::derive(
        "fforest-market/stand-cash/terms-v1",
        &canonical::encode(&declaration)?,
    );
    let draw = ScenarioDrawId(Digest32::derive(
        "fforest-market/stand-cash/draw-v1",
        &canonical::encode(&obj([
            ("terms", digest.to_value()),
            ("opening", support.to_value()),
            ("r", a.realization.to_value()),
        ]))?,
    ));
    let source = |digest| ValueSource {
        reference: EvidenceRef { digest },
        class: EvidenceClass::Assumed,
    };
    let rights = [RightsBundleRef(support)];
    let carry = match terms.carry {
        AnnualCarry::Excluded => CarryTreatment::Excluded,
        AnnualCarry::CentsPerAcre(_) => CarryTreatment::Included,
    };
    let evaluate = |path: &StandPath| -> Result<T, DcfError> {
        let rows = settlements(path, terms, &dates)?;
        let mut lines = Vec::with_capacity(rows.len());
        let mut payments = Vec::with_capacity(rows.len());
        for row in rows {
            let purpose = if matches!(row.item, CashItem::Carry) {
                CashPurpose::Carry
            } else {
                CashPurpose::Operating
            };
            let entry = obj([
                ("at", row.at.to_value()),
                ("item", row.item.to_value()),
                ("quantity", row.quantity),
                ("cents_per_acre", row.cents.to_value()),
            ]);
            payments.push(entry);
            lines.push(CashLine {
                cash: DatedCash {
                    amount: money(row.cents)?,
                    settlement_at: row.at,
                },
                available_at: at,
                source: source(path.column),
                tag: CashTag::Scenario { draw },
                purpose,
            });
        }
        let cash = CashSet::supplied(
            DcfBasis {
                world: path.world.clone(),
                cash: per_acre.clone(),
                unit: usd.clone(),
                money: basis,
            },
            lines,
        );
        let mark = terms
            .terminal_cents_per_acre
            .iter()
            .find(|(key, _)| *key == path.column)
            .expect("checked both column marks")
            .1;
        let terminal = [TerminalMark {
            rights: rights.to_vec(),
            at: path.terminal_at,
            amount: money(i128::from(mark))?,
            continuation: ContinuationDigest(digest),
            draw: Some(draw),
            carry,
            available_at: at,
            source: source(digest),
        }];
        let valuation = discounted_cash_flow(
            &DcfRequest {
                cash: &cash,
                rights: &rights,
                terminal: &terminal,
                carry,
                rate: &rate,
                rate_source: &source(digest),
                rate_available_at: at,
                horizon_end: path.terminal_at,
                as_known_at: at,
                require_complete: true,
            },
            &bases,
            units,
            &rounding,
            DEFAULT_WORK_LIMIT,
        )?;
        finish(
            StandValue {
                valuation,
                payments,
            },
            &cash,
            &bases,
            units,
        )
    };
    Ok([evaluate(a)?, evaluate(b)?])
}

/// A verified inventory opening and two physical runs on it. The caller
/// checks mapped coverage and binds the closing stocks to those runs.
pub struct MappedPair<'a> {
    pub area: ExactQty,
    pub a: &'a StandPath,
    pub b: &'a StandPath,
    pub terms: &'a StandTerms,
    pub stock: &'a StockMarks,
}

pub struct MappedComparison {
    pub stands: Vec<[StandValue; 2]>,
    /// Nominal USD cents for the entire mapped area in input arm order.
    pub totals_cents: [i128; 2],
}

/// Apply the same two prescriptions and price assumptions to all stands.
/// DCF stores its exact pre-rounding value in dollars per acre. Pool those
/// values with integer GIS weights, then convert and round each arm once.
pub fn compare_mapped(pairs: &[MappedPair<'_>]) -> Result<MappedComparison, DcfError> {
    evaluate_mapped(pairs, None)
}

/// Which schedules receive the trial price for a single product.
#[derive(Clone, Copy, Debug)]
pub enum MappedQuote {
    Removal(ProductClass),
    Closing(ProductClass),
    /// Set both quotes to the same price. Their supplied values may differ.
    Shared(ProductClass),
}

impl MappedQuote {
    fn value_at(
        self,
        a: &StandPath,
        b: &StandPath,
        terms: &StandTerms,
        stock: &StockMarks,
        price: u64,
    ) -> Result<[StandValue; 2], DcfError> {
        let replace = |prices: &mut [(ProductClass, u64)], product, schedule| {
            let (_, value) = prices
                .iter_mut()
                .find(|(p, _)| *p == product)
                .ok_or_else(|| invalid(110, format!("missing {schedule} quote for {product:?}")))?;
            *value = price;
            Ok::<_, DcfError>(())
        };
        let mut trial = terms.clone();
        if let Self::Removal(product) | Self::Shared(product) = self {
            replace(&mut trial.cents_per_ccf, product, "stumpage")?;
        }
        if let Self::Closing(product) | Self::Shared(product) = self {
            let mut prices = stock.prices.clone();
            replace(&mut prices, product, "closing stock")?;
            let marks = StockMarks::new(stock.closing, &prices, stock.non_timber_cents_per_acre)?;
            trial.terminal_cents_per_acre = marks.amounts();
            marks.value_pair(a, b, &trial)
        } else {
            stock.value_pair(a, b, &trial)
        }
    }
}

// Each input is separately checked for duplicate products. Their order
// cannot change what a product fetches or what the two paths are worth.
fn same_quotes(a: &[(ProductClass, u64)], b: &[(ProductClass, u64)]) -> bool {
    a.len() == b.len() && a.iter().all(|q| b.contains(q))
}

fn exact_dollars(arm: &StandValue, work: &mut WorkBudget) -> Result<WideFrac, DcfError> {
    let DiscountBounds::Exact(bytes) = &arm.valuation.total().record.bounds else {
        return Err(invalid(242, "ownership requires an exact annual DCF"));
    };
    Ok(WideFrac::from_bytes(bytes, work)?)
}

fn evaluate_mapped(
    pairs: &[MappedPair<'_>],
    change: Option<(MappedQuote, u64)>,
) -> Result<MappedComparison, DcfError> {
    let first = pairs
        .first()
        .ok_or_else(|| invalid(110, "no mapped stands"))?;
    let mut work = WorkBudget::new(DEFAULT_WORK_LIMIT)?;
    let (registry, acres_per_cm2) = gis_scale(&mut work)?;
    let mut sums = [WideFrac::integer(0), WideFrac::integer(0)];
    let mut stands = Vec::with_capacity(pairs.len());
    let mut columns = std::collections::BTreeSet::new();
    let mut previous = None;
    for pair in pairs {
        let a = pair.a;
        if previous.is_some_and(|id| id >= &a.belief.stand) {
            return Err(invalid(110, "expected distinct mapped stands in ID order"));
        }
        previous = Some(&a.belief.stand);
        if !columns.insert(a.column) || !columns.insert(pair.b.column) {
            return Err(invalid(
                703,
                "projection column repeated across mapped paths",
            ));
        }
        if a.world != first.a.world
            || a.belief.cut != first.a.belief.cut
            || a.realization != first.a.realization
            || a.horizon_years != first.a.horizon_years
            || a.terminal_at != first.a.terminal_at
            || a.regime != first.a.regime
            || pair.b.regime != first.b.regime
        {
            return Err(invalid(703, "incompatible ownership projections"));
        }
        // Terms and marks are keyed by product and column respectively.
        // value_pair checks each stand's own terminal amounts by column.
        if !same_quotes(&pair.terms.cents_per_ccf, &first.terms.cents_per_ccf)
            || pair.terms.thin_cents_per_acre != first.terms.thin_cents_per_acre
            || pair.terms.plant_cents_per_tree != first.terms.plant_cents_per_tree
            || pair.terms.obligation_cents_per_acre != first.terms.obligation_cents_per_acre
            || pair.terms.carry != first.terms.carry
            || pair.terms.rate_bps != first.terms.rate_bps
            || !same_quotes(&pair.stock.prices, &first.stock.prices)
            || pair.stock.non_timber_cents_per_acre != first.stock.non_timber_cents_per_acre
        {
            return Err(invalid(110, "ownership pricing assumptions differ"));
        }
        let weight = gis_weight(&registry, pair.area)?;
        let values = match change {
            None => pair.stock.value_pair(a, pair.b, pair.terms),
            Some((quote, cents)) => quote.value_at(a, pair.b, pair.terms, pair.stock, cents),
        }?;
        for (sum, arm) in sums.iter_mut().zip(&values) {
            let pv = exact_dollars(arm, &mut work)?;
            *sum = sum.add(&pv.mul(&weight, &mut work)?, &mut work)?;
        }
        stands.push(values);
    }
    let scale = acres_per_cm2.mul(&WideFrac::integer(100), &mut work)?;
    let mut totals_cents = [0; 2];
    for (total, sum) in totals_cents.iter_mut().zip(sums) {
        *total = sum
            .mul(&scale, &mut work)?
            .round(RoundingRule::HalfEven, &mut work)?;
    }
    Ok(MappedComparison {
        stands,
        totals_cents,
    })
}

/// A single quoted price and the two rounded present values, in input order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StandPricePoint {
    pub cents_per_ccf: u64,
    pub a_pv_cents_per_acre: i128,
    pub b_pv_cents_per_acre: i128,
}

impl StandPricePoint {
    pub fn ordering(self) -> std::cmp::Ordering {
        self.a_pv_cents_per_acre.cmp(&self.b_pv_cents_per_acre)
    }
}

/// Inclusive, maximal interval of quotes with the same rounded PV ordering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StandPriceBand {
    pub first: StandPricePoint,
    pub last: StandPricePoint,
}

/// Vary one declared stumpage quote in whole cents per CCF on fixed paths.
pub fn stand_price_bands(
    a: &StandPath,
    b: &StandPath,
    terms: &StandTerms,
    product: ProductClass,
    low: u64,
    high: u64,
) -> Result<Vec<StandPriceBand>, DcfError> {
    let index = terms
        .cents_per_ccf
        .iter()
        .position(|(p, _)| *p == product)
        .ok_or_else(|| invalid(110, format!("missing stumpage quote for {product:?}")))?;
    value_stand_pair(a, b, terms)?;
    let mut scenario = terms.clone();
    price_bands(low, high, |price| {
        scenario.cents_per_ccf[index].1 = price;
        value_stand_pair(a, b, &scenario)
    })
}

fn price_bands(
    low: u64,
    high: u64,
    mut evaluate: impl FnMut(u64) -> Result<[StandValue; 2], DcfError>,
) -> Result<Vec<StandPriceBand>, DcfError> {
    let bands = search_bands(low, high, |price| {
        Ok(evaluate(price)?.map(|v| v.valuation.total().amount.mantissa))
    })?;
    let per_acre = |p: PricePoint| StandPricePoint {
        cents_per_ccf: p.cents_per_ccf,
        a_pv_cents_per_acre: p.pv_cents[0],
        b_pv_cents_per_acre: p.pv_cents[1],
    };
    Ok(bands
        .into_iter()
        .map(|band| StandPriceBand {
            first: per_acre(band.first),
            last: per_acre(band.last),
        })
        .collect())
}

/// Both rounded arm values at one quote, on the requested support.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PricePoint {
    pub cents_per_ccf: u64,
    pub pv_cents: [i128; 2],
}

impl PricePoint {
    pub fn ordering(self) -> std::cmp::Ordering {
        self.pv_cents[0].cmp(&self.pv_cents[1])
    }
}

/// Inclusive quote interval with one ordering, including an exact tie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PriceBand {
    pub first: PricePoint,
    pub last: PricePoint,
}

/// Return the supplied comparison and the maximal quote bands for the
/// whole property. Validate the original schedules before repricing so an
/// override cannot conceal an invalid mark or a different price on S2.
pub fn mapped_price_bands(
    pairs: &[MappedPair<'_>],
    quote: MappedQuote,
    low: u64,
    high: u64,
) -> Result<(MappedComparison, Vec<PriceBand>), DcfError> {
    let base = compare_mapped(pairs)?;
    let bands = search_bands(low, high, |price| {
        Ok(evaluate_mapped(pairs, Some((quote, price)))?.totals_cents)
    })?;
    Ok((base, bands))
}

fn search_bands(
    low: u64,
    high: u64,
    mut evaluate: impl FnMut(u64) -> Result<[i128; 2], DcfError>,
) -> Result<Vec<PriceBand>, DcfError> {
    let intervals = partition_prices(low, high, |cents_per_ccf| {
        Ok(PricePoint {
            cents_per_ccf,
            pv_cents: evaluate(cents_per_ccf)?,
        })
    })?;
    Ok(intervals
        .into_iter()
        .map(|[first, last]| PriceBand { first, last })
        .collect())
}

trait PriceSample: Clone {
    fn price(&self) -> u64;
    fn rank(&self) -> std::cmp::Ordering;
    fn resolved_to(&self, high: &Self) -> Result<bool, DcfError>;
}

impl PriceSample for PricePoint {
    fn price(&self) -> u64 {
        self.cents_per_ccf
    }
    fn rank(&self) -> std::cmp::Ordering {
        self.ordering()
    }
    fn resolved_to(&self, high: &Self) -> Result<bool, DcfError> {
        Ok(self.pv_cents[0] > high.pv_cents[1]
            || self.pv_cents[1] > high.pv_cents[0]
            || self.pv_cents == high.pv_cents)
    }
}

// Both standing and removed volumes are nonnegative. Half-even rounding,
// positive weights and positive discount factors preserve monotonicity of
// each arm. The difference can switch signs more than once. Only skip
// quotes between disjoint PV bounds or two flat arms.
fn partition_prices<P: PriceSample>(
    low: u64,
    high: u64,
    mut evaluate: impl FnMut(u64) -> Result<P, DcfError>,
) -> Result<Vec<[P; 2]>, DcfError> {
    if low > high {
        return Err(invalid(110, "stumpage range starts above its end"));
    }
    let mut remaining = 256;
    let mut price = |cents_per_ccf| {
        if remaining == 0 {
            return Err(invalid(
                242,
                "price range needs more than 256 valuations, narrow the range",
            ));
        }
        remaining -= 1;
        evaluate(cents_per_ccf)
    };

    let start = price(low)?;
    let end = if low == high {
        start.clone()
    } else {
        price(high)?
    };
    let mut pending = vec![(start, end)];
    let mut bands: Vec<[P; 2]> = Vec::new();
    let mut append = |first: P, last| {
        if let Some(prev) = bands.last_mut()
            && prev[1].rank() == first.rank()
        {
            prev[1] = last;
        } else {
            bands.push([first, last]);
        }
    };
    while let Some((lo, hi)) = pending.pop() {
        if lo.resolved_to(&hi)? {
            append(lo, hi);
        } else if hi.price() - lo.price() == 1 {
            append(lo.clone(), lo);
            append(hi.clone(), hi);
        } else {
            // Both halves reuse the midpoint. Visit the left half first so
            // append coalesces their shared endpoint and any adjacent ties.
            let mid = price(lo.price().midpoint(hi.price()))?;
            pending.push((mid.clone(), hi));
            pending.push((lo, mid));
        }
    }
    Ok(bands)
}
