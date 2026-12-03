//! BD-653 E2E probe: ADR-MONEY-03 bounded exact and certified discount arithmetic (FMT-DISCOUNT-1).
//! Emits one canonical NDJSON line per step to stdout. Exits 0 iff all steps pass, 8 otherwise.

use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    ids::{Digest32, RoundingSiteId},
    money::{
        Compounding, DatedCash, DayCount, DiscountBounds, DiscountRecord, FaUnitRef, FaUnitScales,
        Financing, Money, MoneyBasis, MoneyBasisBook, PriceLevel, RateClaim, RateSource, Rounding,
        RoundingRule, TaxBasis,
        discount::{DiscountLeg, discount, discount_terms},
        wide::{DEFAULT_WORK_LIMIT, WideFrac, WorkBudget},
    },
    sha256,
    time::{ForestTime, YearFraction},
    units::Ratio,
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
        ("bead", Value::String("BD-653".into())),
        ("exit_code", Value::Int(i64::from(exit_code))),
        ("expected", Value::String(expected.into())),
        (
            "input_sha256",
            Value::String(sha256::hex(&sha256::hash(input.as_bytes()))),
        ),
        ("observed", Value::String(observed.into())),
        ("step", Value::String(step.into())),
        ("verdict", Value::String(if ok { "pass" } else { "fail" }.into())),
    ]))
    .expect("valid probe ndjson");
    println!("{}", String::from_utf8(line).expect("utf-8"));
    ok
}

fn rounding(rule: RoundingRule) -> Rounding {
    Rounding {
        rule,
        scale: 2,
        site: RoundingSiteId::new("discount-probe.cents").expect("site"),
    }
}

fn leg(mantissa: i128, num: i128, den: u64) -> DiscountLeg {
    DiscountLeg {
        mantissa,
        at: YearFraction::new_checked(num, den).expect("year fraction"),
    }
}

fn main() {
    let mut ok = true;

    // 1. Exact annual KATs (30y, 35y, 60y, 100y at 5%) with Exact bounds & canonical round-trip.
    let rate_5pct = Ratio::new(1, 20).expect("5%");
    let mut kat_obs = Vec::new();
    let mut kat_ok = true;
    for (years, want) in [(30_i128, 23_138_i128), (35, 18_129), (60, 5_354), (100, 760)] {
        match discount_terms(
            &[leg(100_000, years, 1)],
            rate_5pct,
            Compounding::Annual,
            &rounding(RoundingRule::HalfEven),
            DEFAULT_WORK_LIMIT,
        ) {
            Ok(rec) => {
                let bytes = canonical::to_bytes(&rec).expect("encode");
                let rt = canonical::from_bytes::<DiscountRecord>(&bytes).expect("decode");
                let is_exact = matches!(rec.bounds, DiscountBounds::Exact(_));
                let step_ok = rec.mantissa == want
                    && is_exact
                    && rt == rec
                    && rec.method.as_str() == "discount-v1"
                    && rec.work_limit == DEFAULT_WORK_LIMIT;
                kat_ok &= step_ok;
                kat_obs.push(format!("{years}y={} exact={is_exact}", rec.mantissa));
            }
            Err(e) => {
                kat_ok = false;
                kat_obs.push(format!("{years}y=ERR({e})"));
            }
        }
    }
    ok &= emit(
        "kat_exact_annual_30_35_60_100",
        "1000.00@5%_annual:30,35,60,100",
        "30y=23138 exact=true; 35y=18129 exact=true; 60y=5354 exact=true; 100y=760 exact=true",
        &kat_obs.join("; "),
        kat_ok,
        if kat_ok { 0 } else { 8 },
    );

    // 2. Certified outward enclosures: half-year annual (97590) & half-year continuous (97531).
    let half_ann = discount_terms(
        &[leg(100_000, 1, 2)],
        rate_5pct,
        Compounding::Annual,
        &rounding(RoundingRule::HalfEven),
        DEFAULT_WORK_LIMIT,
    )
    .expect("half-year annual");
    let half_cont = discount_terms(
        &[leg(100_000, 1, 2)],
        rate_5pct,
        Compounding::Continuous,
        &rounding(RoundingRule::HalfEven),
        DEFAULT_WORK_LIMIT,
    )
    .expect("half-year continuous");
    let half_ok = half_ann.mantissa == 97_590
        && matches!(half_ann.bounds, DiscountBounds::Outward { .. })
        && half_cont.mantissa == 97_531
        && matches!(half_cont.bounds, DiscountBounds::Outward { .. });
    ok &= emit(
        "kat_certified_fractional_and_continuous",
        "1000.00@5%_t=1/2_annual_and_continuous",
        "annual=97590 outward=true continuous=97531 outward=true",
        &format!(
            "annual={} outward={} continuous={} outward={}",
            half_ann.mantissa,
            matches!(half_ann.bounds, DiscountBounds::Outward { .. }),
            half_cont.mantissa,
            matches!(half_cont.bounds, DiscountBounds::Outward { .. }),
        ),
        half_ok,
        if half_ok { 0 } else { 8 },
    );

    // 3. Perfect rational root stays Exact (r = 21/4, t = 1/2 -> 100000 / (5/2) = 40000).
    let root = discount_terms(
        &[leg(100_000, 1, 2)],
        Ratio::new(21, 4).expect("21/4"),
        Compounding::Annual,
        &rounding(RoundingRule::HalfEven),
        DEFAULT_WORK_LIMIT,
    )
    .expect("perfect root");
    let root_ok = root.mantissa == 40_000 && matches!(root.bounds, DiscountBounds::Exact(_));
    ok &= emit(
        "perfect_root_exact",
        "1000.00@21/4_t=1/2",
        "mantissa=40000 exact=true",
        &format!(
            "mantissa={} exact={}",
            root.mantissa,
            matches!(root.bounds, DiscountBounds::Exact(_))
        ),
        root_ok,
        if root_ok { 0 } else { 8 },
    );

    // 4. Positive and negative ties across all 9 RoundingRules (+5/2 and -5/2).
    let expected_ties = [
        (3_i128, -2_i128),
        (2, -3),
        (2, -2),
        (3, -3),
        (2, -2),
        (3, -2),
        (2, -3),
        (2, -2),
        (3, -3),
    ];
    let mut ties_ok = true;
    let mut ties_checked = 0_usize;
    let five_halves = WideFrac::from_ratio(Ratio::new(5, 2).expect("5/2"));
    for (rule, (want_pos, want_neg)) in RoundingRule::ALL.iter().zip(expected_ties) {
        let mut work = WorkBudget::default();
        let got_pos = five_halves.round(*rule, &mut work).expect("pos tie");
        let got_neg = five_halves.negated().round(*rule, &mut work).expect("neg tie");
        ties_ok &= got_pos == want_pos && got_neg == want_neg;
        ties_checked += 1;
    }
    ok &= emit(
        "ties_all_nine_rules",
        "+5/2_and_-5/2_across_RoundingRule_1..9",
        "rules=9 all_match=true",
        &format!("rules={ties_checked} all_match={ties_ok}"),
        ties_ok,
        if ties_ok { 0 } else { 8 },
    );

    // 5. Domain guard: 1 + r <= 0 refuses FFOREST-REF-210 (exit 3) naming `1 + r > 0`.
    let dom_err = discount_terms(
        &[leg(1, 1, 1)],
        Ratio::new(-1, 1).expect("-1"),
        Compounding::Annual,
        &rounding(RoundingRule::HalfEven),
        DEFAULT_WORK_LIMIT,
    )
    .expect_err("1+r<=0 must refuse");
    let dom_ok = dom_err.code().0 == 210 && dom_err.error.detail.contains("1 + r > 0");
    ok &= emit(
        "one_plus_r_nonpositive_210",
        "r=-1/1_annual",
        "FFOREST-REF-210 exit=3 detail contains 1 + r > 0",
        &format!("{} exit={} detail={}", dom_err.code(), dom_err.error.refusal.exit_code(), dom_err.error.detail),
        dom_ok,
        dom_err.error.refusal.exit_code(),
    );

    // 6. Adversarial / exhausted work budget refuses FFOREST-REF-242 (exit 3) with no posting.
    let exh = discount_terms(
        &[leg(100_000, 1, 2)],
        rate_5pct,
        Compounding::Annual,
        &rounding(RoundingRule::HalfEven),
        100,
    )
    .expect_err("exhausted budget must refuse");
    let exh_ok = exh.code().0 == 242 && exh.work_limit == 100 && exh.work_used <= 100;
    ok &= emit(
        "budget_exhausted_242_no_posting",
        "1000.00@5%_t=1/2_work_limit=100",
        "FFOREST-REF-242 exit=3 work_used<=100",
        &format!(
            "{} exit={} work={}/{}",
            exh.code(),
            exh.error.refusal.exit_code(),
            exh.work_used,
            exh.work_limit
        ),
        exh_ok,
        exh.error.refusal.exit_code(),
    );

    // 7. Actual i128 overflow at ledger boundary refuses FFOREST-REF-111 (not 242).
    let ovf = discount_terms(
        &[leg(i128::MAX, 1, 1)],
        Ratio::new(-1, 2).expect("-1/2"),
        Compounding::Annual,
        &rounding(RoundingRule::HalfEven),
        DEFAULT_WORK_LIMIT,
    )
    .expect_err("overflow must refuse");
    let ovf_ok = ovf.code().0 == 111 && ovf.last_bounds.is_some();
    ok &= emit(
        "ledger_overflow_111_not_242",
        "i128::MAX@-1/2_t=1",
        "FFOREST-REF-111 exit=3 has_last_bounds=true",
        &format!(
            "{} exit={} has_last_bounds={}",
            ovf.code(),
            ovf.error.refusal.exit_code(),
            ovf.last_bounds.is_some()
        ),
        ovf_ok,
        ovf.error.refusal.exit_code(),
    );

    // 8. Settled-cash FMT-DISCOUNT-1 record & FMT-DISCOUNT-1/inputs domain digest.
    let usd = FaUnitRef {
        code: "USD".into(),
        version: 0,
    };
    let fa = FaUnitScales::from_rows([(usd.clone(), 2)]).expect("fa");
    let mut book = MoneyBasisBook::default();
    let basis = book
        .intern(MoneyBasis {
            level: PriceLevel::Nominal,
            tax: TaxBasis::PreTax,
            financing: Financing::Unlevered,
        })
        .expect("basis");
    let flows = [DatedCash {
        amount: Money::from_minor_units(100_000, usd, basis, &book, &fa).expect("money"),
        settlement_at: ForestTime::EPOCH.checked_add_days(365 * 30).expect("30y"),
    }];
    let rate = RateClaim {
        value: rate_5pct,
        basis,
        valuation_at: ForestTime::EPOCH,
        compounding: Compounding::Annual,
        day_count: DayCount::Act365Fixed,
        source: RateSource::Assumed,
    };
    let r = rounding(RoundingRule::HalfEven);
    let out = discount(&flows, &rate, &book, &fa, Some(&r), DEFAULT_WORK_LIMIT).expect("discount");
    let rec_bytes = canonical::to_bytes(&out.record).expect("rec bytes");
    let rec_digest = out.record.digest().expect("rec digest");
    let expected_rec_digest = Digest32::derive("FMT-DISCOUNT-1", &rec_bytes);
    let expected_inputs_bytes = canonical::encode(&obj([
        ("as_of", rate.valuation_at.to_value()),
        (
            "legs",
            Value::Array(vec![obj([
                ("amount", flows[0].amount.to_value()),
                ("at", flows[0].settlement_at.to_value()),
            ])]),
        ),
        ("rate", rate.to_value()),
        ("rounding", r.to_value()),
    ]))
    .expect("inputs bytes");
    let expected_inputs_digest = Digest32::derive("FMT-DISCOUNT-1/inputs", &expected_inputs_bytes);
    let fmt_ok = out.amount.mantissa == 23_138
        && rec_digest == expected_rec_digest
        && out.record.inputs == expected_inputs_digest
        && out.record.method.as_str() == "discount-v1";
    ok &= emit(
        "fmt_discount_1_digest_and_inputs_domain",
        "settled_USD_1000.00_30y_5%_Act365Fixed",
        &format!("mantissa=23138 record_digest={expected_rec_digest}"),
        &format!("mantissa={} record_digest={rec_digest}", out.amount.mantissa),
        fmt_ok,
        if fmt_ok { 0 } else { 8 },
    );

    if !ok {
        std::process::exit(8);
    }
}
