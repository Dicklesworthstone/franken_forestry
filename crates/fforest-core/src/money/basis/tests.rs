use super::*;
use crate::money::{FaUnitRef, FaUnitScales, Money};

/// Midnight UTC at the start of 2024 and of 2025, in microseconds.
const Y2024: i64 = 1_704_067_200_000_000;
const Y2025: i64 = 1_735_689_600_000_000;

fn real(base: i64) -> PriceLevel {
    PriceLevel::Real {
        base: ForestTime::from_micros(base),
        deflator: SourceId::new("bls-cpi-u").unwrap(),
    }
}
fn after_tax() -> TaxBasis {
    TaxBasis::AfterTax {
        entity: "timber-reit".into(),
        regime: RuleEditionId("us-federal-2026".into()),
    }
}
fn basis(level: PriceLevel, tax: TaxBasis, financing: Financing) -> MoneyBasis {
    MoneyBasis {
        level,
        tax,
        financing,
    }
}
fn nominal() -> MoneyBasis {
    basis(PriceLevel::Nominal, TaxBasis::PreTax, Financing::Unlevered)
}
fn usd() -> FaUnitRef {
    FaUnitRef {
        code: "USD".into(),
        version: 0,
    }
}
fn cents(mantissa: i128, basis: MoneyBasisId) -> Money {
    Money {
        unit: usd(),
        basis,
        mantissa,
    }
}
fn fa() -> FaUnitScales {
    FaUnitScales::from_rows([(usd(), 2)]).unwrap()
}

/// The digests come from `b3sum --derive-key FMT-MONEYBASIS-1` over the golden bytes.
#[test]
fn canonical_bytes_and_ids_match_their_goldens() {
    let goldens: [(&str, &[u8], MoneyBasis); 4] = [
        (
            "basis_nominal.json",
            include_bytes!("../../../tests/golden/money/basis_nominal.json"),
            nominal(),
        ),
        (
            "basis_real.json",
            include_bytes!("../../../tests/golden/money/basis_real.json"),
            basis(real(Y2025), TaxBasis::PreTax, Financing::Unlevered),
        ),
        (
            "basis_after_tax.json",
            include_bytes!("../../../tests/golden/money/basis_after_tax.json"),
            basis(PriceLevel::Nominal, after_tax(), Financing::Unlevered),
        ),
        (
            "basis_levered.json",
            include_bytes!("../../../tests/golden/money/basis_levered.json"),
            basis(real(Y2025), after_tax(), Financing::Levered),
        ),
    ];
    let digests: Vec<_> = include_str!("../../../tests/golden/money/basis_ids.txt")
        .lines()
        .map(|line| line.split_once("  ").expect("digest and file name"))
        .collect();
    assert_eq!(digests.len(), goldens.len());
    for ((digest, file), (name, bytes, basis)) in digests.into_iter().zip(goldens) {
        assert_eq!(file, name);
        assert_eq!(canonical::to_bytes(&basis).unwrap(), bytes, "{name}");
        assert_eq!(canonical::from_bytes::<MoneyBasis>(bytes).unwrap(), basis);
        assert_eq!(basis.id().unwrap().0.to_hex(), digest, "{name}");
        assert_ne!(Digest32::derive("FMT-SNAP-1", bytes).to_hex(), digest);
    }
}

#[test]
fn mixed_bases_refuse_115_and_name_every_differing_field() {
    let mut book = MoneyBasisBook::default();
    let level = |level| basis(level, TaxBasis::PreTax, Financing::Unlevered);
    let taxed = basis(PriceLevel::Nominal, after_tax(), Financing::Unlevered);
    let levered = basis(PriceLevel::Nominal, TaxBasis::PreTax, Financing::Levered);
    let (deflator, tax) = ("deflator claim", "tax claim");
    for (a, b, fields, claims) in [
        (nominal(), level(real(Y2025)), "level", vec![deflator]),
        (
            level(real(Y2024)),
            level(real(Y2025)),
            "level",
            vec![deflator],
        ),
        (nominal(), taxed.clone(), "tax", vec![tax]),
        (nominal(), levered, "financing", vec![]),
        (level(real(Y2025)), taxed, "level,tax", vec![deflator, tax]),
    ] {
        let (a, b) = (book.intern(a).unwrap(), book.intern(b).unwrap());
        for (a, b) in [(a, b), (b, a)] {
            let (a, b) = (cents(1, a), cents(2, b));
            for result in [
                a.checked_add(&b, &book, &fa()),
                a.checked_sub(&b, &book, &fa()),
            ] {
                let err = result.unwrap_err();
                assert_eq!((err.code().0, err.refusal.exit().0), (115, 3));
                let expected = format!("money.basis[{fields}]");
                assert_eq!(err.refusal.where_().as_str(), expected);
                assert!(err.refusal.fix_hint().contains("deflator or tax claim"));
                for claim in &claims {
                    assert!(err.detail.contains(claim), "{}", err.detail);
                }
            }
        }
    }
}

#[test]
fn an_unregistered_basis_refuses_115_by_its_id() {
    let mut book = MoneyBasisBook::default();
    let known = cents(1, book.intern(nominal()).unwrap());
    let unknown = cents(1, MoneyBasisId(Digest32([9; 32])));
    for err in [
        known.checked_add(&unknown, &book, &fa()).unwrap_err(),
        unknown.checked_add(&known, &book, &fa()).unwrap_err(),
    ] {
        assert_eq!(err.code().0, 115);
        let expected = format!("basis not registered: {}", unknown.basis.0);
        assert_eq!(err.detail, expected);
    }
}

#[test]
fn overflow_refuses_111_and_never_wraps() {
    let mut book = MoneyBasisBook::default();
    let id = book.intern(nominal()).unwrap();
    let (min, max) = (cents(i128::MIN, id), cents(i128::MAX, id));
    let one = cents(1, id);
    for (result, operation) in [
        (max.checked_add(&one, &book, &fa()), "money.add"),
        (min.checked_sub(&one, &book, &fa()), "money.subtract"),
        (min.checked_neg(&book, &fa()), "money.negate"),
    ] {
        let err = result.unwrap_err();
        assert_eq!(err.code().0, 111);
        assert_eq!(err.refusal.where_().as_str(), operation);
        assert!(err.detail.contains("FA scale"), "{}", err.detail);
    }
    let edge = max.checked_add(&cents(-1, id), &book, &fa()).unwrap();
    assert_eq!(edge.mantissa, i128::MAX - 1);
}
