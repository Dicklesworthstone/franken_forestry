//! BD-039 E2E probe: ADR-MONEY-01 Money, MoneyBasis, RateClaim, FxClaim, RoundingRule,
//! FA pinned table digests, largest-remainder posting, and DayCount KATs.
//! Emits 14 canonical NDJSON lines to stdout. Exits 0 iff all 14 pass, 8 otherwise.

use fforest_core::{
    canonical::{self, Value, obj},
    data_contract::LicenceTier,
    ids::{Digest32, RoundingSiteId, Sha256, SourceId, Url},
    money::{
        Compounding, DatedCash, DayCount, FaUnitRef, FaUnitScales, Financing, FxClaim,
        FxRateTypeId, Money, MoneyBasis, MoneyBasisBook, MoneyBasisId, PriceLevel, RateClaim,
        RateSource, Rounding, RoundingRule, TaxBasis,
        discount::{DiscountLeg, discount, discount_terms},
        fa_laws::{pinned_fa_unit_scales, verify_pinned_fa_tables},
        post::{LegId, post},
        rebase_fx,
        wide::{DEFAULT_WORK_LIMIT, WideFrac, WorkBudget},
    },
    sha256::sha256,
    snapshot::DocRef,
    time::{CivilDate, ForestTime, YearFraction},
    units::{ExactQty, MeasUnit, Ratio},
};

fn emit(
    step: &str,
    input: &str,
    expected: &str,
    observed: &str,
    ok: bool,
    exit_code: u8,
) -> bool {
    let line = canonical::encode(&obj([
        ("bead", Value::str("BD-039")),
        ("exit_code", Value::Int(i128::from(exit_code))),
        ("expected", Value::str(expected)),
        ("input_sha256", Value::str(sha256(input.as_bytes()).to_string())),
        ("observed", Value::str(observed)),
        ("step", Value::str(step)),
        ("verdict", Value::str(if ok { "pass" } else { "fail" })),
    ]))
    .expect("valid probe ndjson");
    println!("{}", String::from_utf8(line).expect("utf-8"));
    ok
}

fn main() {
    let mut ok = true;
    let fa_pinned = pinned_fa_unit_scales();
    let usd = FaUnitRef {
        code: "USD".into(),
        version: 0,
    };
    let usd_v1 = FaUnitRef {
        code: "USD".into(),
        version: 1,
    };
    let cad = FaUnitRef {
        code: "CAD".into(),
        version: 0,
    };
    let fa = FaUnitScales::from_rows([(usd.clone(), 2), (usd_v1.clone(), 2), (cad.clone(), 2)])
        .expect("fa");
    let mut book = MoneyBasisBook::default();
    let nominal = book
        .intern(MoneyBasis {
            level: PriceLevel::Nominal,
            tax: TaxBasis::PreTax,
            financing: Financing::Unlevered,
        })
        .expect("nominal");
    let real = book
        .intern(MoneyBasis {
            level: PriceLevel::Real {
                base: ForestTime::EPOCH,
                deflator: SourceId::new("cpi-fixture").expect("deflator"),
            },
            tax: TaxBasis::PreTax,
            financing: Financing::Unlevered,
        })
        .expect("real");
    let rounding = Rounding {
        site: RoundingSiteId::new("money-probe.cents").expect("site"),
        rule: RoundingRule::HalfEven,
        scale: 2,
    };

    let m_usd = Money::from_minor_units(10_000, usd.clone(), nominal, &book, &fa).unwrap();
    let m_cad = Money::from_minor_units(10_000, cad.clone(), nominal, &book, &fa).unwrap();
    let m_real = Money::from_minor_units(10_000, usd.clone(), real, &book, &fa).unwrap();
    let m_v1 = Money::from_minor_units(10_000, usd_v1.clone(), nominal, &book, &fa).unwrap();

    // 1. add USD CAD -> 116 exit 3
    let e1 = m_usd.checked_add(&m_cad, &book, &fa).unwrap_err();
    ok &= emit(
        "add_usd_cad_116",
        "USD+CAD",
        "FFOREST-REF-116 exit=3",
        &format!("{} exit={}", e1.code(), e1.refusal.exit().0),
        e1.code().0 == 116 && e1.refusal.exit().0 == 3,
        e1.refusal.exit().0,
    );

    // 2. add nominal real -> 115 naming level
    let e2 = m_usd.checked_add(&m_real, &book, &fa).unwrap_err();
    ok &= emit(
        "add_nominal_real_115",
        "Nominal+Real",
        "FFOREST-REF-115 exit=3 detail contains level",
        &format!("{} exit={} detail={}", e2.code(), e2.refusal.exit().0, e2.detail),
        e2.code().0 == 115 && e2.detail.contains("level"),
        e2.refusal.exit().0,
    );

    // 3. discount real-rate nominal-flows -> 117
    let flows_30y = [DatedCash {
        amount: Money::from_minor_units(100_000, usd.clone(), nominal, &book, &fa_pinned).unwrap(),
        settlement_at: ForestTime::EPOCH.checked_add_days(365 * 30).unwrap(),
    }];
    let real_rate = RateClaim {
        value: Ratio::new(1, 20).unwrap(),
        basis: real,
        valuation_at: ForestTime::EPOCH,
        compounding: Compounding::Annual,
        day_count: DayCount::Act365Fixed,
        source: RateSource::Assumed,
    };
    let e3 = discount(
        &flows_30y,
        &real_rate,
        &book,
        &fa_pinned,
        Some(&rounding),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap_err();
    ok &= emit(
        "discount_real_rate_nominal_flows_117",
        "rate=Real flows=Nominal",
        "FFOREST-REF-117 exit=3",
        &format!("{} exit={}", e3.code(), e3.error.refusal.exit().0),
        e3.code().0 == 117 && e3.error.refusal.exit().0 == 3,
        e3.error.refusal.exit().0,
    );

    // 4. discount 5% 30y 100000 -> 23138
    let nom_rate = RateClaim {
        basis: nominal,
        ..real_rate
    };
    let o4 = discount(
        &flows_30y,
        &nom_rate,
        &book,
        &fa_pinned,
        Some(&rounding),
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    ok &= emit(
        "discount_5pct_30y_23138",
        "100000c@5%_30y",
        "mantissa=23138",
        &format!("mantissa={}", o4.amount.mantissa),
        o4.amount.mantissa == 23_138,
        0,
    );

    // 5. discount 5% 0.5y 100000 -> 97590
    let o5 = discount_terms(
        &[DiscountLeg {
            mantissa: 100_000,
            at: YearFraction::new_checked(1, 2).unwrap(),
        }],
        Ratio::new(1, 20).unwrap(),
        Compounding::Annual,
        &rounding,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    ok &= emit(
        "discount_5pct_half_year_97590",
        "100000c@5%_0.5y",
        "mantissa=97590",
        &format!("mantissa={}", o5.mantissa),
        o5.mantissa == 97_590,
        0,
    );

    // 6. post half-cent legs -> total 1c, legs {1c, 0c}
    let half = WideFrac::from_ratio(Ratio::new(1, 200).unwrap());
    let p6 = post(
        &[(LegId(1), half.clone()), (LegId(0), half)],
        &usd,
        nominal,
        RoundingSiteId::new("money-probe.post").unwrap(),
        &book,
        &fa_pinned,
        &mut WorkBudget::default(),
    )
    .unwrap();
    let sum6: i128 = p6.legs.values().map(|m| m.mantissa).sum();
    let ok6 = p6.rounding.output.mantissa == 1
        && sum6 == 1
        && p6.legs[&LegId(0)].mantissa == 1
        && p6.legs[&LegId(1)].mantissa == 0;
    ok &= emit(
        "post_half_cent_legs",
        "legs=[(0,0.5c),(1,0.5c)]",
        "total=1 sum=1 leg0=1 leg1=0",
        &format!(
            "total={} sum={sum6} leg0={} leg1={}",
            p6.rounding.output.mantissa,
            p6.legs[&LegId(0)].mantissa,
            p6.legs[&LegId(1)].mantissa
        ),
        ok6,
        0,
    );

    // 7. add i128::MAX + 1 -> 111
    let max_m = Money::from_minor_units(i128::MAX, usd.clone(), nominal, &book, &fa).unwrap();
    let one_m = Money::from_minor_units(1, usd.clone(), nominal, &book, &fa).unwrap();
    let e7 = max_m.checked_add(&one_m, &book, &fa).unwrap_err();
    ok &= emit(
        "add_i128max_overflow_111",
        "i128::MAX+1",
        "FFOREST-REF-111 exit=3",
        &format!("{} exit={}", e7.code(), e7.refusal.exit().0),
        e7.code().0 == 111 && e7.refusal.exit().0 == 3,
        e7.refusal.exit().0,
    );

    // 8. from_fraction no-rule -> 121
    let frac = WideFrac::from_ratio(Ratio::new(1, 200).unwrap());
    let e8 = Money::from_fraction(
        &frac,
        usd.clone(),
        nominal,
        None,
        &book,
        &fa,
        &mut WorkBudget::default(),
    )
    .unwrap_err();
    ok &= emit(
        "from_fraction_no_rule_121",
        "1/200 USD rounding=None",
        "FFOREST-REF-121 exit=3",
        &format!("{} exit={}", e8.code(), e8.refusal.exit().0),
        e8.code().0 == 121 && e8.refusal.exit().0 == 3,
        e8.refusal.exit().0,
    );

    // 9. fa_laws check: ids 1..=9, 8 HalfEven conversion laws, 3 digests
    let c9 = verify_pinned_fa_tables().unwrap();
    let ok9 = c9.laws_matched == 9 && c9.conversion_laws_half_even == 8 && c9.digests_matched == 3;
    ok &= emit(
        "fa_laws_pinned_tables_and_digests",
        "rounding_laws+conversion_laws+units@b91345bc",
        "laws=9 conv_half_even=8 digests=3",
        &format!(
            "laws={} conv_half_even={} digests={} units={}",
            c9.laws_matched, c9.conversion_laws_half_even, c9.digests_matched, c9.units_loaded
        ),
        ok9,
        0,
    );

    // 10. add usd-v0 usd-v1 -> 115 where unit.version
    let e10 = m_usd.checked_add(&m_v1, &book, &fa).unwrap_err();
    ok &= emit(
        "add_usd_v0_v1_115",
        "USD@v0+USD@v1",
        "FFOREST-REF-115 where=money.unit.version",
        &format!("{} where={}", e10.code(), e10.refusal.where_().as_str()),
        e10.code().0 == 115 && e10.refusal.where_().as_str().contains("unit.version"),
        e10.refusal.exit().0,
    );

    // 11. add unknown-basis -> 115 "basis not registered"
    let unk = Money {
        basis: MoneyBasisId(Digest32([0x99; 32])),
        ..m_usd.clone()
    };
    let e11 = unk.checked_add(&unk, &book, &fa).unwrap_err();
    ok &= emit(
        "add_unknown_basis_115",
        "unknown MoneyBasisId",
        "FFOREST-REF-115 detail contains basis not registered",
        &format!("{} detail={}", e11.code(), e11.detail),
        e11.code().0 == 115 && e11.detail.contains("basis not registered"),
        e11.refusal.exit().0,
    );

    // 12. fx usd-cad no-rounding -> 121; fx cad with (usd,cad) claim -> 116; valid -> 13500
    let fx = FxClaim {
        pair: (usd.clone(), cad.clone()),
        rate: ExactQty::new(135, 2, MeasUnit(21)),
        rate_type: FxRateTypeId::new("fixture.spot").unwrap(),
        date: ForestTime::EPOCH,
        source: DocRef::ReferenceOnly {
            locator: Url::parse("urn:fixture:fx:usd-cad").unwrap(),
            sha256: Sha256([0x42; 32]),
            licence: LicenceTier::T1PublicDomain,
        },
    };
    let dc_usd = DatedCash {
        amount: m_usd.clone(),
        settlement_at: ForestTime::EPOCH,
    };
    let dc_cad = DatedCash {
        amount: m_cad.clone(),
        settlement_at: ForestTime::EPOCH,
    };
    let e12a = rebase_fx(&dc_usd, &fx, None, &book, &fa, &mut WorkBudget::default()).unwrap_err();
    let e12b = rebase_fx(
        &dc_cad,
        &fx,
        Some(&rounding),
        &book,
        &fa,
        &mut WorkBudget::default(),
    )
    .unwrap_err();
    let (ok12c, _) = rebase_fx(
        &dc_usd,
        &fx,
        Some(&rounding),
        &book,
        &fa,
        &mut WorkBudget::default(),
    )
    .unwrap();
    let ok12 = e12a.code().0 == 121 && e12b.code().0 == 116 && ok12c.amount.mantissa == 13_500;
    ok &= emit(
        "fx_guards_121_116_and_rebase",
        "USD->CAD@1.35",
        "no_round=121 inverse=116 rebase=13500",
        &format!(
            "no_round={} inverse={} rebase={}",
            e12a.code().0,
            e12b.code().0,
            ok12c.amount.mantissa
        ),
        ok12,
        0,
    );

    // 13. post mixed-sign counterexample: -0.9c/+0.9c/+0.6c -> {0c, 1c, 0c}
    let mill = |v: i64| WideFrac::from_ratio(Ratio::new(v, 1_000).unwrap());
    let p13 = post(
        &[(LegId(1), mill(-9)), (LegId(2), mill(9)), (LegId(3), mill(6))],
        &usd,
        nominal,
        RoundingSiteId::new("money-probe.mixed").unwrap(),
        &book,
        &fa_pinned,
        &mut WorkBudget::default(),
    )
    .unwrap();
    let ok13 = p13.legs[&LegId(1)].mantissa == 0
        && p13.legs[&LegId(2)].mantissa == 1
        && p13.legs[&LegId(3)].mantissa == 0;
    ok &= emit(
        "post_mixed_sign_counterexample",
        "legs=[-0.9c,+0.9c,+0.6c]",
        "legs={1:0,2:1,3:0}",
        &format!(
            "legs={{1:{},2:{},3:{}}}",
            p13.legs[&LegId(1)].mantissa,
            p13.legs[&LegId(2)].mantissa,
            p13.legs[&LegId(3)].mantissa
        ),
        ok13,
        0,
    );

    // 14. daycount ActAct ISDA 2027-11-01 -> 2028-03-01 == 7371/22265
    let yf14 = DayCount::ActAct
        .year_fraction_dates(
            CivilDate::from_ymd(2027, 11, 1).unwrap(),
            CivilDate::from_ymd(2028, 3, 1).unwrap(),
        )
        .unwrap();
    let ok14 = yf14.num() == 7371 && yf14.den() == 22265;
    ok &= emit(
        "daycount_actact_isda_kat",
        "2027-11-01..2028-03-01",
        "7371/22265",
        &format!("{}/{}", yf14.num(), yf14.den()),
        ok14,
        0,
    );

    if !ok {
        std::process::exit(8);
    }
}
