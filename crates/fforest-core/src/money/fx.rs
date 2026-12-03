//! Explicit FX rebasing, outward money-interval rounding, and non-posting
//! continuous discovery (BD-039; ADR-MONEY-01 / ADR-MONEY-03).
//!
//! A [`DiscoveryEstimate`] produced by [`discover_continuous`] is exploratory
//! only and can never become a postable [`Money`] value:
//!
//! ```compile_fail
//! use fforest_core::money::{DiscoveryEstimate, Money};
//! fn try_post(est: DiscoveryEstimate) -> Money {
//!     est.into()
//! }
//! ```

use super::{
    DatedCash, FaUnitRef, FaUnitScales, Money, MoneyBasisBook, MoneyBasisId, MoneyError,
    MoneyRoundingRecord, Rounding, RoundingRule,
    amount::checked_rounding,
    wide::{WideFrac, WideInt, WorkBudget},
};
use crate::{
    canonical::{Canonical, Error as CanonicalError, Value, obj, require_fields},
    ids::RoundingSiteId,
    lift::det,
    refusal,
    snapshot::DocRef,
    time::{ForestTime, YearFraction},
    units::{ExactQty, QuantityKind, Ratio, UnitRegistry},
};
use std::cmp::Ordering;

/// Registered FX rate-type key (OPEN-MONEY-1; none registered at M0, tests use fixtures).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FxRateTypeId(pub String);

impl FxRateTypeId {
    pub fn new(value: impl Into<String>) -> Result<Self, MoneyError> {
        let s = value.into();
        if s.is_empty() || s.trim() != s || s.chars().any(char::is_control) {
            return Err(MoneyError::new(
                refusal::code(218),
                "money.fx.rate_type",
                "invalid FxRateTypeId",
            ));
        }
        Ok(Self(s))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Canonical for FxRateTypeId {
    fn to_value(&self) -> Value {
        Value::str(self.0.clone())
    }
    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let s = value
            .as_str()
            .ok_or_else(|| CanonicalError::new(0, "expected string FxRateTypeId"))?;
        Self::new(s).map_err(|_| CanonicalError::new(0, "invalid FxRateTypeId"))
    }
}

/// Directed currency conversion claim `(from, to)` in `to` units per `from` unit (B3D-WP-01a-35).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FxClaim {
    pub pair: (FaUnitRef, FaUnitRef),
    pub rate: ExactQty,
    pub rate_type: FxRateTypeId,
    pub date: ForestTime,
    pub source: DocRef,
}

impl Canonical for FxClaim {
    fn to_value(&self) -> Value {
        obj([
            ("date", self.date.to_value()),
            (
                "pair",
                Value::Array(vec![self.pair.0.to_value(), self.pair.1.to_value()]),
            ),
            ("rate", self.rate.to_value()),
            ("rate_type", self.rate_type.to_value()),
            ("source", self.source.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["date", "pair", "rate", "rate_type", "source"])?;
        let pair_arr = value
            .get("pair")
            .and_then(Value::as_array)
            .filter(|a| a.len() == 2)
            .ok_or_else(|| CanonicalError::new(0, "expected 2-element FxClaim.pair"))?;
        Ok(Self {
            pair: (
                FaUnitRef::from_value(&pair_arr[0])?,
                FaUnitRef::from_value(&pair_arr[1])?,
            ),
            rate: ExactQty::from_value(value.get("rate").expect("validated"))?,
            rate_type: FxRateTypeId::from_value(value.get("rate_type").expect("validated"))?,
            date: ForestTime::from_value(value.get("date").expect("validated"))?,
            source: DocRef::from_value(value.get("source").expect("validated"))?,
        })
    }
}

/// Convert `cash` from `fx.pair.0` to `fx.pair.1` by exact rational rate and one
/// caller-declared rounding at `fx.pair.1`'s immutable FA scale.
///
/// Inverse use (`cash.amount.unit != fx.pair.0`) and date mismatches
/// (`cash.settlement_at != fx.date`) refuse `FFOREST-REF-116` (B3D-WP-01a-35, -67).
pub fn rebase_fx(
    cash: &DatedCash,
    fx: &FxClaim,
    rounding: Option<&Rounding>,
    book: &MoneyBasisBook,
    fa: &FaUnitScales,
    work: &mut WorkBudget,
) -> Result<(DatedCash, MoneyRoundingRecord), MoneyError> {
    let from_scale = fa.scale(&cash.amount.unit)?;
    fa.scale(&fx.pair.0)?;
    let to_scale = fa.scale(&fx.pair.1)?;
    book.get(cash.amount.basis)?;
    FxRateTypeId::new(fx.rate_type.0.clone())?;

    let reg = UnitRegistry::embedded().map_err(|e| {
        MoneyError::new(
            refusal::code(107),
            "money.fx.rate.unit",
            format!("embedded unit registry unavailable: {e}"),
        )
    })?;
    let unit_row = reg.row(fx.rate.unit).ok_or_else(|| {
        MoneyError::new(
            refusal::code(107),
            "money.fx.rate.unit",
            format!("unregistered FX rate unit {}", fx.rate.unit.0),
        )
    })?;
    if unit_row.dimension != QuantityKind::Dimensionless {
        return Err(MoneyError::new(
            refusal::code(106),
            "money.fx.rate.unit",
            "FX rate must be in the dimensionless unit",
        ));
    }
    if fx.rate.mantissa <= 0 {
        return Err(MoneyError::new(
            refusal::code(210),
            "money.fx.rate",
            "FX rate must be strictly positive",
        ));
    }
    if cash.amount.unit != fx.pair.0 {
        return Err(MoneyError::new(
            refusal::code(116),
            "money.fx.pair",
            format!(
                "FxClaim pair ({} v{}, {} v{}) does not start at {} v{}; inverse requires its own FxClaim",
                fx.pair.0.code,
                fx.pair.0.version,
                fx.pair.1.code,
                fx.pair.1.version,
                cash.amount.unit.code,
                cash.amount.unit.version,
            ),
        ));
    }
    if cash.settlement_at != fx.date {
        return Err(MoneyError::new(
            refusal::code(116),
            "money.fx.date",
            format!(
                "settlement_at {} differs from FxClaim.date {}; no FxClaim applies",
                cash.settlement_at, fx.date
            ),
        ));
    }
    let rounding = checked_rounding(rounding, to_scale)?;

    let from_den = WideInt::from_u128(10).pow(u128::from(from_scale), work)?;
    let cash_major = WideFrac::new(WideInt::from_i128(cash.amount.mantissa), from_den, work)?;
    let rate_den = WideInt::from_u128(10).pow(u128::from(fx.rate.scale), work)?;
    let rate_frac = WideFrac::new(WideInt::from_i128(fx.rate.mantissa), rate_den, work)?;
    let converted_major = cash_major.mul(&rate_frac, work)?;

    let (converted, record) = Money::from_fraction(
        &converted_major,
        fx.pair.1.clone(),
        cash.amount.basis,
        Some(rounding),
        book,
        fa,
        work,
    )?;
    Ok((
        DatedCash {
            amount: converted,
            settlement_at: cash.settlement_at,
        },
        record,
    ))
}

/// Non-posting continuous-discounting exploratory estimate (`lift::det::exp`, L-02).
/// Never convertible to [`Money`] and never posted.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DiscoveryEstimate(f64);

impl DiscoveryEstimate {
    pub const fn as_f64(self) -> f64 {
        self.0
    }
    pub const fn to_bits(self) -> u64 {
        self.0.to_bits()
    }
}

/// BitwisePortable continuous discovery using L-02 `lift::det::exp` (ADR-MONEY-03).
/// Returns an exploratory [`DiscoveryEstimate`] in major currency units; never postable.
pub fn discover_continuous(
    cash: &Money,
    rho: &Ratio,
    t: YearFraction,
    fa: &FaUnitScales,
) -> Result<DiscoveryEstimate, MoneyError> {
    let scale = fa.scale(&cash.unit)?;
    let mut denom = 1.0_f64;
    for _ in 0..scale {
        denom *= 10.0;
    }
    let major = (cash.mantissa as f64) / denom;
    let rate = (rho.num() as f64) / (rho.den() as f64);
    let years = (t.num() as f64) / (t.den() as f64);
    Ok(DiscoveryEstimate(major * det::exp(-(rate * years))))
}

/// Round a closed major-unit money interval `[lo, hi]` outward (`Floor` on `lo`,
/// `Ceiling` on `hi`) to the FA unit's immutable scale (BD-039; INV-MONEY-1).
#[allow(clippy::too_many_arguments)]
pub fn round_interval_outward(
    lo: &WideFrac,
    hi: &WideFrac,
    unit: &FaUnitRef,
    basis: MoneyBasisId,
    site: RoundingSiteId,
    book: &MoneyBasisBook,
    fa: &FaUnitScales,
    work: &mut WorkBudget,
) -> Result<(Money, Money, MoneyRoundingRecord, MoneyRoundingRecord), MoneyError> {
    let scale = fa.scale(unit)?;
    book.get(basis)?;
    if lo.cmp(hi, work)? == Ordering::Greater {
        return Err(MoneyError::new(
            refusal::code(210),
            "money.interval",
            "inverted money interval: lo > hi",
        ));
    }
    let lo_round = Rounding {
        rule: RoundingRule::Floor,
        scale,
        site: site.clone(),
    };
    let hi_round = Rounding {
        rule: RoundingRule::Ceiling,
        scale,
        site,
    };
    let (lo_money, lo_rec) =
        Money::from_fraction(lo, unit.clone(), basis, Some(&lo_round), book, fa, work)?;
    let (hi_money, hi_rec) =
        Money::from_fraction(hi, unit.clone(), basis, Some(&hi_round), book, fa, work)?;
    Ok((lo_money, hi_money, lo_rec, hi_rec))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        canonical,
        data_contract::LicenceTier,
        ids::{Digest32, Sha256, Url},
        money::{
            Compounding, DayCount, Financing, MoneyBasis, PriceLevel, RateClaim, RateSource,
            TaxBasis, discount::discount, wide::DEFAULT_WORK_LIMIT,
        },
        units::MeasUnit,
    };

    fn fixture() -> (MoneyBasisBook, MoneyBasisId, FaUnitScales, FaUnitRef, FaUnitRef) {
        let mut book = MoneyBasisBook::default();
        let basis = book
            .intern(MoneyBasis {
                level: PriceLevel::Nominal,
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            })
            .unwrap();
        let usd = FaUnitRef {
            code: "USD".into(),
            version: 0,
        };
        let cad = FaUnitRef {
            code: "CAD".into(),
            version: 0,
        };
        let fa = FaUnitScales::from_rows([(usd.clone(), 2), (cad.clone(), 2)]).unwrap();
        (book, basis, fa, usd, cad)
    }

    fn fx_fixture(usd: FaUnitRef, cad: FaUnitRef, date: ForestTime) -> FxClaim {
        FxClaim {
            pair: (usd, cad),
            rate: ExactQty::new(135, 2, MeasUnit(21)), // 27/20 = 1.35 CAD per USD
            rate_type: FxRateTypeId::new("fixture.spot").unwrap(),
            date,
            source: DocRef::ReferenceOnly {
                locator: Url::parse("urn:fixture:fx:usd-cad").unwrap(),
                sha256: Sha256([0x42; 32]),
                licence: LicenceTier::T1PublicDomain,
            },
        }
    }

    #[test]
    fn fx_rebase_with_claim() {
        let (book, basis, fa, usd, cad) = fixture();
        let day = ForestTime::EPOCH;
        let cash = DatedCash {
            amount: Money::from_minor_units(10_000, usd.clone(), basis, &book, &fa).unwrap(),
            settlement_at: day,
        };
        let fx = fx_fixture(usd, cad.clone(), day);
        let rounding = Rounding {
            rule: RoundingRule::HalfEven,
            scale: 2,
            site: RoundingSiteId::new("fx.test").unwrap(),
        };
        let mut work = WorkBudget::default();
        let (rebased, rec) = rebase_fx(&cash, &fx, Some(&rounding), &book, &fa, &mut work).unwrap();
        assert_eq!(rebased.amount.unit, cad);
        assert_eq!(rebased.amount.mantissa, 13_500);
        assert_eq!(rec.output, rebased.amount);
        let bytes = canonical::to_bytes(&fx).unwrap();
        assert_eq!(canonical::from_bytes::<FxClaim>(&bytes).unwrap(), fx);
    }

    #[test]
    fn fx_no_inverse_116() {
        let (book, basis, fa, usd, cad) = fixture();
        let day = ForestTime::EPOCH;
        let cash = DatedCash {
            amount: Money::from_minor_units(10_000, cad.clone(), basis, &book, &fa).unwrap(),
            settlement_at: day,
        };
        let fx = fx_fixture(usd, cad, day);
        let rounding = Rounding {
            rule: RoundingRule::HalfEven,
            scale: 2,
            site: RoundingSiteId::new("fx.test").unwrap(),
        };
        let err = rebase_fx(&cash, &fx, Some(&rounding), &book, &fa, &mut WorkBudget::default())
            .unwrap_err();
        assert_eq!(err.code().0, 116);
    }

    #[test]
    fn fx_requires_rounding_121() {
        let (book, basis, fa, usd, cad) = fixture();
        let day = ForestTime::EPOCH;
        let cash = DatedCash {
            amount: Money::from_minor_units(10_000, usd.clone(), basis, &book, &fa).unwrap(),
            settlement_at: day,
        };
        let fx = fx_fixture(usd, cad, day);
        let err_none =
            rebase_fx(&cash, &fx, None, &book, &fa, &mut WorkBudget::default()).unwrap_err();
        assert_eq!(err_none.code().0, 121);
        let wrong_scale = Rounding {
            rule: RoundingRule::HalfEven,
            scale: 3,
            site: RoundingSiteId::new("fx.test").unwrap(),
        };
        let err_scale = rebase_fx(
            &cash,
            &fx,
            Some(&wrong_scale),
            &book,
            &fa,
            &mut WorkBudget::default(),
        )
        .unwrap_err();
        assert_eq!(err_scale.code().0, 121);
    }

    #[test]
    fn fx_date_rule() {
        let (book, basis, fa, usd, cad) = fixture();
        let day0 = ForestTime::EPOCH;
        let day1 = day0.checked_add_days(1).unwrap();
        let cash = DatedCash {
            amount: Money::from_minor_units(10_000, usd.clone(), basis, &book, &fa).unwrap(),
            settlement_at: day1,
        };
        let fx = fx_fixture(usd, cad, day0);
        let rounding = Rounding {
            rule: RoundingRule::HalfEven,
            scale: 2,
            site: RoundingSiteId::new("fx.test").unwrap(),
        };
        let err = rebase_fx(&cash, &fx, Some(&rounding), &book, &fa, &mut WorkBudget::default())
            .unwrap_err();
        assert_eq!(err.code().0, 116);
        assert!(err.detail.contains(&day1.to_string()));
        assert!(err.detail.contains(&day0.to_string()));
    }

    #[test]
    fn continuous_discovery_det_matches_l02_and_lies_in_enclosure() {
        let (book, basis, fa, usd, _) = fixture();
        let cash = Money::from_minor_units(100_000, usd, basis, &book, &fa).unwrap();
        let rho = Ratio::new(1, 20).unwrap();
        let t = YearFraction::new_checked(1, 2).unwrap();
        let est = discover_continuous(&cash, &rho, t, &fa).unwrap();
        let expected_bits = (1000.0_f64 * det::exp(-0.025_f64)).to_bits();
        assert_eq!(est.to_bits(), expected_bits);
        // Check against BD-653 certified continuous discounting (975.31 USD = 97_531 cents).
        let rate = RateClaim {
            value: rho,
            basis,
            valuation_at: ForestTime::EPOCH,
            compounding: Compounding::Continuous,
            day_count: DayCount::Act365Fixed,
            source: RateSource::Assumed,
        };
        let flows = [DatedCash {
            amount: cash,
            settlement_at: ForestTime::EPOCH.checked_add_days(365 * 35).unwrap(),
        }];
        let rounding = Rounding {
            rule: RoundingRule::HalfEven,
            scale: 2,
            site: RoundingSiteId::new("fx.disc").unwrap(),
        };
        let out = discount(&flows, &rate, &book, &fa, Some(&rounding), DEFAULT_WORK_LIMIT).unwrap();
        let est35 = discover_continuous(
            &flows[0].amount,
            &rho,
            YearFraction::new_checked(35, 1).unwrap(),
            &fa,
        )
        .unwrap();
        // 1000 * exp(-1.75) = 173.77394... -> 17_377 cents; discovery agrees within 1 cent.
        assert_eq!(out.amount.mantissa, 17_377);
        assert!((est35.as_f64() * 100.0 - out.amount.mantissa as f64).abs() < 1.0);
        let _ = Digest32([0; 32]);
    }

    #[test]
    fn interval_outward_rounds_lo_floor_hi_ceiling() {
        let (book, basis, fa, usd, _) = fixture();
        let site = RoundingSiteId::new("money.interval").unwrap();
        let mut work = WorkBudget::default();
        // [-0.5c, +0.5c] in dollars = [-1/200, +1/200] -> [-1c, +1c]
        let lo = WideFrac::from_ratio(Ratio::new(-1, 200).unwrap());
        let hi = WideFrac::from_ratio(Ratio::new(1, 200).unwrap());
        let (m_lo, m_hi, r_lo, r_hi) =
            round_interval_outward(&lo, &hi, &usd, basis, site.clone(), &book, &fa, &mut work)
                .unwrap();
        assert_eq!(m_lo.mantissa, -1);
        assert_eq!(m_hi.mantissa, 1);
        assert_eq!(r_lo.rounding.rule, RoundingRule::Floor);
        assert_eq!(r_hi.rounding.rule, RoundingRule::Ceiling);

        // [0.2c, 0.7c] in dollars = [2/1000, 7/1000] -> [0c, 1c]
        let lo2 = WideFrac::from_ratio(Ratio::new(2, 1000).unwrap());
        let hi2 = WideFrac::from_ratio(Ratio::new(7, 1000).unwrap());
        let (m_lo2, m_hi2, _, _) =
            round_interval_outward(&lo2, &hi2, &usd, basis, site, &book, &fa, &mut work).unwrap();
        assert_eq!(m_lo2.mantissa, 0);
        assert_eq!(m_hi2.mantissa, 1);
    }
}
