//! Deterministic FS-1 sale-policy fixture from §20.3.
use fforest_core::money::{
    RoundingRule,
    wide::{DEFAULT_WORK_LIMIT, WideFrac, WorkBudget},
};
use fforest_market::value::{LevValue, StandingRotation};

const YEARS: u16 = 30;
const ROTATION: usize = 28;
const ACRES: i128 = 100_000;

// One thousand 100-acre stands initially have ages i mod 28.
fn acres_at_age(age: usize) -> i128 {
    100 * (1000 / ROTATION + usize::from(age < 1000 % ROTATION)) as i128
}

// Product order is pulp, chip-and-saw, saw. Volumes are green tons, cash is USD.
fn sales(year: usize) -> ([i128; 3], i128, i128, i128) {
    let cohort_acres =
        |action_age: usize| acres_at_age((action_age + ROTATION - year % ROTATION) % ROTATION);
    let thin = cohort_acres(15);
    let harvest = cohort_acres(28);
    let tons = [20 * (thin + harvest), 25 * harvest, 55 * harvest];
    let stumpage = [8, 18, 28];
    let delivered_bid = [28, 41, 49];
    let delivery_cost = [18, 20, 20];
    let pac =
        tons.iter().zip(stumpage).map(|(t, p)| t * p).sum::<i128>() - 300 * harvest - 35 * ACRES;
    let uplift =
        std::array::from_fn::<_, 3, _>(|i| delivered_bid[i] - delivery_cost[i] - stumpage[i]);
    let mut products = [0, 1, 2];
    products.sort_by_key(|&i| std::cmp::Reverse(uplift[i]));
    let mut remaining: i128 = 125_000;
    let mut hybrid = pac - 60_000;
    let mut diverted_cost = 0;
    for product in products {
        if uplift[product] > 0 {
            let diverted = remaining.min(tons[product]);
            hybrid += diverted * uplift[product];
            diverted_cost += diverted * delivery_cost[product];
            remaining -= diverted;
        }
    }
    (tons, pac, hybrid, diverted_cost)
}

pub(super) fn compare(lev: &LevValue) -> Result<(), Box<dyn std::error::Error>> {
    let rotation = StandingRotation::new(lev, DEFAULT_WORK_LIMIT)?;
    let mut work = WorkBudget::default();
    // Aggregate exact per-acre age projections before rounding any component.
    let mut opening = WideFrac::integer(0);
    let mut terminal = WideFrac::integer(0);
    for age in 0..ROTATION {
        let acres = WideFrac::integer(acres_at_age(age));
        let projection = rotation.project(age as u16, YEARS, DEFAULT_WORK_LIMIT)?;
        opening = opening.add(
            &projection.total.fraction().mul(&acres, &mut work)?,
            &mut work,
        )?;
        terminal = terminal.add(
            &projection.terminal_mark.fraction().mul(&acres, &mut work)?,
            &mut work,
        )?;
    }

    let (tons, year_one_pac, year_one_hybrid, year_one_cost) = sales(1);
    assert_eq!(tons, [142_000, 87_500, 192_500]);
    assert_eq!((year_one_pac, year_one_hybrid), (3_551_000, 3_828_500));
    let cost_plus_fee = year_one_cost / 10;
    assert_eq!(
        (
            year_one_cost,
            cost_plus_fee,
            year_one_hybrid - year_one_pac - cost_plus_fee
        ),
        (2_425_000, 242_500, 35_000)
    );
    println!(
        "FS-1 year 1: {} pulp, {} chip-and-saw, {} saw green tons; PAC USD {year_one_pac}, hybrid USD {year_one_hybrid}.",
        tons[0], tons[1], tons[2]
    );

    let annual_factor = WideFrac::from_ratio(fforest_core::units::Ratio::new(21, 20)?);
    let mut pac_pv = WideFrac::integer(0);
    let mut hybrid_pv = WideFrac::integer(0);
    for year in (1..=usize::from(YEARS)).rev() {
        let (_, pac, hybrid, _) = sales(year);
        pac_pv = pac_pv
            .add(&WideFrac::integer(pac), &mut work)?
            .div(&annual_factor, &mut work)?;
        hybrid_pv = hybrid_pv
            .add(&WideFrac::integer(hybrid), &mut work)?
            .div(&annual_factor, &mut work)?;
    }
    let terminal_pv = terminal.div(&annual_factor.pow(i128::from(YEARS), &mut work)?, &mut work)?;
    let pac_total = pac_pv.add(&terminal_pv, &mut work)?;
    let hybrid_total = hybrid_pv.add(&terminal_pv, &mut work)?;
    assert_eq!(pac_total, opening);

    // Independently inflate each settlement and the single terminal mark before
    // discounting at 7.1% nominal. The full streams must match the real DCF.
    let inflation = WideFrac::from_ratio(fforest_core::units::Ratio::new(51, 50)?);
    let nominal = WideFrac::from_ratio(fforest_core::units::Ratio::new(1071, 1000)?);
    assert_eq!(annual_factor.mul(&inflation, &mut work)?, nominal);
    let mut price_index = WideFrac::integer(1);
    let mut nominal_factor = WideFrac::integer(1);
    let mut nominal_pvs = [WideFrac::integer(0), WideFrac::integer(0)];
    for year in 1..=usize::from(YEARS) {
        price_index = price_index.mul(&inflation, &mut work)?;
        nominal_factor = nominal_factor.mul(&nominal, &mut work)?;
        let (_, pac, hybrid, _) = sales(year);
        for (pv, cash) in nominal_pvs.iter_mut().zip([pac, hybrid]) {
            let mut real_cash = WideFrac::integer(cash);
            if year == usize::from(YEARS) {
                real_cash = real_cash.add(&terminal, &mut work)?;
            }
            let nominal_cash = real_cash.mul(&price_index, &mut work)?;
            *pv = pv.add(&nominal_cash.div(&nominal_factor, &mut work)?, &mut work)?;
        }
    }
    assert_eq!(nominal_pvs, [pac_total.clone(), hybrid_total.clone()]);

    for (policy, total, cents_per_acre, npv_thousands) in [
        ("PAC", &pac_total, 73_048, -126_952),
        ("hybrid", &hybrid_total, 77_335, -122_665),
    ] {
        let per_acre = total.div(&WideFrac::integer(ACRES), &mut work)?;
        let cents = per_acre
            .mul(&WideFrac::integer(100), &mut work)?
            .round(RoundingRule::HalfEven, &mut work)?;
        let npv = total.sub(&WideFrac::integer(200_000_000), &mut work)?;
        let thousands = npv
            .div(&WideFrac::integer(1_000), &mut work)?
            .round(RoundingRule::HalfEven, &mut work)?;
        assert_eq!((cents, thousands), (cents_per_acre, npv_thousands));
        println!(
            "FS-1 {policy}: break-even USD {}.{:02}/acre; NPV at USD 200 million = USD {thousands} thousand.",
            cents / 100,
            cents % 100
        );
    }

    for (label, value, expected_cents) in [
        ("PAC operating PV", &pac_pv, 5_609_829_013_i128),
        ("hybrid operating PV", &hybrid_pv, 6_038_523_257),
        (
            "year-30 PAC terminal mark for both policies",
            &terminal,
            7_325_593_871,
        ),
        (
            "PV of the shared terminal mark",
            &terminal_pv,
            1_694_977_220,
        ),
        ("PAC total PV", &pac_total, 7_304_806_232),
        ("hybrid total PV", &hybrid_total, 7_733_500_477),
    ] {
        let cents = value
            .mul(&WideFrac::integer(100), &mut work)?
            .round(RoundingRule::HalfEven, &mut work)?;
        assert_eq!(cents, expected_cents, "{label}");
        println!("FS-1 {label}: USD {}.{:02}", cents / 100, cents % 100);
    }
    Ok(())
}
