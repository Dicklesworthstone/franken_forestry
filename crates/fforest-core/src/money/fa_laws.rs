//! Pinned FrankenAccounting (FA) table checks and pure unit-scale parser (BD-039).
//!
//! S0 reads no files at runtime: the three FA tables copied at rev
//! `b91345bc593669140b3b748cac98781b3ece8c92` (`local only; P-10 pending`,
//! re-checked at M4 by BD-751 per B3D-WP-01a-30) are compiled in only for
//! pure parsing and golden verification.

use super::{FaUnitRef, FaUnitScales, MoneyError, RoundingRule};
use crate::{
    refusal,
    registry::{self, Value as TomlValue},
    sha256::sha256,
};

pub const FA_PIN_REVISION: &str = "b91345bc593669140b3b748cac98781b3ece8c92";
pub const FA_PIN_STATUS: &str = "local only; P-10 pending";

const PINNED_ROUNDING_LAWS_TOML: &[u8] =
    include_bytes!("../../tests/golden/money/rounding_laws.toml");
const PINNED_CONVERSION_LAWS_TOML: &[u8] =
    include_bytes!("../../tests/golden/money/conversion_laws.toml");
const PINNED_UNITS_TOML: &[u8] = include_bytes!("../../tests/golden/money/units.toml");
const PINNED_FA_SHA256: &str = include_str!("../../tests/golden/money/fa_tables.sha256");

/// Parse FA `units.toml` bytes (pure S0, no I/O) into an immutable [`FaUnitScales`].
pub fn parse_fa_units_toml(bytes: &[u8]) -> Result<FaUnitScales, MoneyError> {
    let doc = registry::parse("fa_units.toml", bytes).map_err(|e| {
        MoneyError::new(
            refusal::code(218),
            "money.fa_units",
            format!("invalid FA units TOML: {e}"),
        )
    })?;
    let Some(TomlValue::Array(rows)) = doc.root.get("unit") else {
        return Err(MoneyError::new(
            refusal::code(218),
            "money.fa_units",
            "missing [[unit]] array in FA units.toml",
        ));
    };
    let mut parsed = Vec::with_capacity(rows.len());
    for row in rows {
        let TomlValue::Table(tbl) = row else {
            return Err(MoneyError::new(
                refusal::code(218),
                "money.fa_units",
                "non-table [[unit]] entry",
            ));
        };
        let code = match tbl.get("code") {
            Some(TomlValue::Str(s)) => s.clone(),
            _ => {
                return Err(MoneyError::new(
                    refusal::code(218),
                    "money.fa_units.code",
                    "missing string code",
                ));
            }
        };
        let version = match tbl.get("version") {
            Some(TomlValue::Int(v)) if (0..=i64::from(u16::MAX)).contains(v) => *v as u16,
            _ => {
                return Err(MoneyError::new(
                    refusal::code(218),
                    "money.fa_units.version",
                    "missing valid u16 version",
                ));
            }
        };
        let scale = match tbl.get("scale") {
            Some(TomlValue::Int(s)) if (0..=i64::from(u8::MAX)).contains(s) => *s as u8,
            _ => {
                return Err(MoneyError::new(
                    refusal::code(218),
                    "money.fa_units.scale",
                    "missing valid u8 scale",
                ));
            }
        };
        parsed.push((FaUnitRef { code, version }, scale));
    }
    FaUnitScales::from_rows(parsed)
}

/// Summary of checking the compiled-in pinned FA tables against `RoundingRule` 1..=9,
/// `conversion_laws.toml`, and `fa_tables.sha256`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaLawsCheck {
    pub laws_matched: usize,
    pub conversion_laws_half_even: usize,
    pub units_loaded: usize,
    pub digests_matched: usize,
}

fn rule_name(rule: RoundingRule) -> &'static str {
    match rule {
        RoundingRule::HalfUp => "HalfUp",
        RoundingRule::HalfDown => "HalfDown",
        RoundingRule::HalfEven => "HalfEven",
        RoundingRule::HalfAwayFromZero => "HalfAwayFromZero",
        RoundingRule::HalfTowardZero => "HalfTowardZero",
        RoundingRule::Ceiling => "Ceiling",
        RoundingRule::Floor => "Floor",
        RoundingRule::TowardZero => "TowardZero",
        RoundingRule::AwayFromZero => "AwayFromZero",
    }
}

/// Pure check of the three compiled-in pinned FA tables and their SHA-256 manifest.
pub fn verify_pinned_fa_tables() -> Result<FaLawsCheck, MoneyError> {
    // 1. Check SHA-256 digests + rev + P-10 pending annotation in fa_tables.sha256.
    let tables: [(&str, &[u8]); 3] = [
        ("rounding_laws.toml", PINNED_ROUNDING_LAWS_TOML),
        ("conversion_laws.toml", PINNED_CONVERSION_LAWS_TOML),
        ("units.toml", PINNED_UNITS_TOML),
    ];
    let mut digests_matched = 0_usize;
    for (name, bytes) in tables {
        let got = sha256(bytes).to_string();
        let line = PINNED_FA_SHA256
            .lines()
            .find(|l| !l.trim_start().starts_with('#') && l.contains(name))
            .ok_or_else(|| {
                MoneyError::new(
                    refusal::code(218),
                    "money.fa_tables.sha256",
                    format!("missing sha256 entry for {name}"),
                )
            })?;
        let recorded = line.split_whitespace().next().unwrap_or("");
        if recorded != got || !line.contains(FA_PIN_REVISION) || !line.contains(FA_PIN_STATUS) {
            return Err(MoneyError::new(
                refusal::code(218),
                "money.fa_tables.sha256",
                format!("digest/pin mismatch for {name}: got {got}, line `{line}`"),
            ));
        }
        digests_matched += 1;
    }

    // 2. Check RoundingRule ids 1..=9 match FA rounding_laws.toml rows.
    let laws_doc = registry::parse("rounding_laws.toml", PINNED_ROUNDING_LAWS_TOML).map_err(
        |e| MoneyError::new(refusal::code(218), "money.fa_laws", e.to_string()),
    )?;
    let Some(TomlValue::Array(law_rows)) = laws_doc.root.get("law") else {
        return Err(MoneyError::new(
            refusal::code(218),
            "money.fa_laws",
            "missing [[law]] rows",
        ));
    };
    if law_rows.len() != 9 {
        return Err(MoneyError::new(
            refusal::code(218),
            "money.fa_laws",
            format!("expected 9 FA rounding laws, got {}", law_rows.len()),
        ));
    }
    let mut laws_matched = 0_usize;
    for (idx, row) in law_rows.iter().enumerate() {
        let TomlValue::Table(tbl) = row else {
            return Err(MoneyError::new(
                refusal::code(218),
                "money.fa_laws",
                "non-table [[law]]",
            ));
        };
        let id = match tbl.get("id") {
            Some(TomlValue::Int(v)) => *v,
            _ => -1,
        };
        let name = match tbl.get("name") {
            Some(TomlValue::Str(s)) => s.as_str(),
            _ => "",
        };
        let want_id = (idx + 1) as u8;
        let rule = RoundingRule::from_id(want_id).ok_or_else(|| {
            MoneyError::new(refusal::code(218), "money.fa_laws", "missing rule id")
        })?;
        if id != i64::from(want_id) || name != rule_name(rule) {
            return Err(MoneyError::new(
                refusal::code(218),
                "money.fa_laws",
                format!(
                    "row {idx}: got id={id} name={name}, want id={want_id} name={}",
                    rule_name(rule)
                ),
            ));
        }
        laws_matched += 1;
    }

    // 3. Check conversion_laws.toml has 8 rows, all HalfEven.
    let conv_doc =
        registry::parse("conversion_laws.toml", PINNED_CONVERSION_LAWS_TOML).map_err(|e| {
            MoneyError::new(refusal::code(218), "money.fa_conversion_laws", e.to_string())
        })?;
    let Some(TomlValue::Array(conv_rows)) = conv_doc.root.get("conversion_law") else {
        return Err(MoneyError::new(
            refusal::code(218),
            "money.fa_conversion_laws",
            "missing [[conversion_law]] rows",
        ));
    };
    let mut conversion_laws_half_even = 0_usize;
    for row in conv_rows {
        let TomlValue::Table(tbl) = row else {
            return Err(MoneyError::new(
                refusal::code(218),
                "money.fa_conversion_laws",
                "non-table conversion_law",
            ));
        };
        match tbl.get("rounding_law") {
            Some(TomlValue::Str(s)) if s == "HalfEven" => conversion_laws_half_even += 1,
            other => {
                return Err(MoneyError::new(
                    refusal::code(218),
                    "money.fa_conversion_laws",
                    format!("expected HalfEven conversion law, got {other:?}"),
                ));
            }
        }
    }
    if conversion_laws_half_even != 8 || conv_rows.len() != 8 {
        return Err(MoneyError::new(
            refusal::code(218),
            "money.fa_conversion_laws",
            format!("expected 8 HalfEven conversion laws, got {}", conv_rows.len()),
        ));
    }

    // 4. Parse units.toml and verify core currency rows load cleanly.
    let units = parse_fa_units_toml(PINNED_UNITS_TOML)?;
    let usd_scale = units.scale(&FaUnitRef {
        code: "USD".into(),
        version: 0,
    })?;
    let cad_scale = units.scale(&FaUnitRef {
        code: "CAD".into(),
        version: 0,
    })?;
    let jpy_scale = units.scale(&FaUnitRef {
        code: "JPY".into(),
        version: 0,
    })?;
    if usd_scale != 2 || cad_scale != 2 || jpy_scale != 0 {
        return Err(MoneyError::new(
            refusal::code(218),
            "money.fa_units",
            "unexpected pinned currency scale",
        ));
    }
    let units_doc = registry::parse("units.toml", PINNED_UNITS_TOML)
        .map_err(|e| MoneyError::new(refusal::code(218), "money.fa_units", e.to_string()))?;
    let units_loaded = match units_doc.root.get("unit") {
        Some(TomlValue::Array(a)) => a.len(),
        _ => 0,
    };

    Ok(FaLawsCheck {
        laws_matched,
        conversion_laws_half_even,
        units_loaded,
        digests_matched,
    })
}

/// Load the compiled-in pinned FA unit scales (local-only rev `b91345bc5936...`).
pub fn pinned_fa_unit_scales() -> FaUnitScales {
    parse_fa_units_toml(PINNED_UNITS_TOML).expect("pinned FA units.toml is valid")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        canonical,
        ids::RoundingSiteId,
        money::{
            Compounding, DatedCash, DayCount, Financing, Money, MoneyBasis, MoneyBasisBook,
            PriceLevel, RateClaim, RateSource, Rounding, TaxBasis,
            discount::{DiscountLeg, discount, discount_terms},
            wide::DEFAULT_WORK_LIMIT,
        },
        time::{ForestTime, YearFraction},
        units::Ratio,
    };

    const GOLDEN_BASIS_NOMINAL: &[u8] =
        include_bytes!("../../tests/golden/money/basis_nominal.json");
    const GOLDEN_DISCOUNT_KAT: &[u8] =
        include_bytes!("../../tests/golden/money/discount_kat.json");

    #[test]
    fn rounding_rule_ids_and_fa_table_digests_and_conversion_laws() {
        let check = verify_pinned_fa_tables().unwrap();
        assert_eq!(check.laws_matched, 9);
        assert_eq!(check.conversion_laws_half_even, 8);
        assert_eq!(check.digests_matched, 3);
        assert!(check.units_loaded >= 13);
    }

    #[test]
    fn basis_nominal_golden_matches_p8_and_digest() {
        let basis = MoneyBasis {
            level: PriceLevel::Nominal,
            tax: TaxBasis::PreTax,
            financing: Financing::Unlevered,
        };
        let bytes = canonical::to_bytes(&basis).unwrap();
        assert_eq!(bytes.as_slice(), GOLDEN_BASIS_NOMINAL);
        assert_eq!(
            canonical::from_bytes::<MoneyBasis>(GOLDEN_BASIS_NOMINAL).unwrap(),
            basis
        );
    }

    #[test]
    fn cross_isa_cent_kat_matches_golden() {
        let fa = pinned_fa_unit_scales();
        let usd = FaUnitRef {
            code: "USD".into(),
            version: 0,
        };
        let mut book = MoneyBasisBook::default();
        let basis = book
            .intern(MoneyBasis {
                level: PriceLevel::Nominal,
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            })
            .unwrap();
        let rounding = Rounding {
            rule: RoundingRule::HalfEven,
            scale: 2,
            site: RoundingSiteId::new("money.kat").unwrap(),
        };
        let rate_5 = Ratio::new(1, 20).unwrap();
        let mut entries = Vec::new();
        for years in [30_i32, 35, 60, 100] {
            let cash = Money::from_minor_units(100_000, usd.clone(), basis, &book, &fa).unwrap();
            let flows = [DatedCash {
                amount: cash,
                settlement_at: ForestTime::EPOCH.checked_add_days(365 * i64::from(years)).unwrap(),
            }];
            let rate = RateClaim {
                value: rate_5,
                basis,
                valuation_at: ForestTime::EPOCH,
                compounding: Compounding::Annual,
                day_count: DayCount::Act365Fixed,
                source: RateSource::Assumed,
            };
            let out = discount(&flows, &rate, &book, &fa, Some(&rounding), DEFAULT_WORK_LIMIT)
                .unwrap();
            entries.push((format!("{years}y"), out.amount.mantissa));
        }
        let half = discount_terms(
            &[DiscountLeg {
                mantissa: 100_000,
                at: YearFraction::new_checked(1, 2).unwrap(),
            }],
            rate_5,
            Compounding::Annual,
            &rounding,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        entries.push(("0.5y".into(), half.mantissa));
        let val = canonical::obj(
            entries
                .iter()
                .map(|(k, v)| (k.as_str(), canonical::Value::str(v.to_string()))),
        );
        let bytes = canonical::encode(&val).unwrap();
        assert_eq!(bytes.as_slice(), GOLDEN_DISCOUNT_KAT);
    }

    #[test]
    fn day_count_default_and_kats() {
        assert_eq!(DayCount::default(), DayCount::Act365Fixed);
        let d = |y: i32, m: u8, day: u8| {
            crate::time::CivilDate::from_ymd(y, m, day).unwrap()
        };
        assert_eq!(
            DayCount::ActAct
                .year_fraction_dates(d(2027, 11, 1), d(2028, 3, 1))
                .unwrap(),
            YearFraction::new_checked(7371, 22265).unwrap()
        );
        assert_eq!(
            DayCount::Thirty360
                .year_fraction_dates(d(2026, 1, 31), d(2026, 3, 31))
                .unwrap(),
            YearFraction::new_checked(1, 6).unwrap()
        );
        assert_eq!(
            DayCount::Thirty360
                .year_fraction_dates(d(2026, 2, 28), d(2026, 3, 31))
                .unwrap(),
            YearFraction::new_checked(33, 360).unwrap()
        );
    }
}
