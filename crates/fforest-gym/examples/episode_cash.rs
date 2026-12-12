//! Complete checked-policy -> forest -> immutable cut -> accepted delivery ->
//! explicit payment -> operating PV, or a guarded comparison including terminal forest.
#[path = "episode_cash/fixture.rs"]
mod fixture;
#[path = "episode_cash/guarded.rs"]
mod guarded;
#[path = "episode_cash/settled.rs"]
mod settled;
use fforest_core::{money::wide::DEFAULT_WORK_LIMIT, units::Ratio};
use fforest_gym::score::*;
use fixture::{Run, at, id};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if !args.is_empty() {
        if args == ["--help"] {
            println!("{}", settled::USAGE);
            return Ok(());
        }
        let Some(request) = settled::parse(&args) else {
            eprintln!("{}", settled::USAGE);
            std::process::exit(2);
        };
        let result = settled::compare(request)?;
        println!(
            "{}",
            String::from_utf8(fforest_core::canonical::encode(&result)?)?
        );
        return Ok(());
    }
    let cutting = Run::new(true, true, 61, Ratio::ZERO);
    let holding = Run::new(false, false, 61, Ratio::ZERO);
    let candidate = cutting.evaluate()?;
    let comparator = holding.evaluate()?;
    assert_eq!(candidate.operating_enclosure().lower.mantissa, 15_230_000);
    assert_eq!(comparator.operating_enclosure().lower.mantissa, -70_000);
    let pair = pair_enclosures(
        candidate.operating_enclosure(),
        comparator.operating_enclosure(),
        &cutting.market.bases,
        &cutting.market.currencies,
    )?;
    let spec = BoundedMeanSpec {
        task: id(70),
        condition: id(90),
        candidate: candidate.policy(),
        comparator: comparator.policy(),
        scorer: candidate.endpoint(),
        generator: id(71),
        pre_admission_history: id(72),
        frozen_at: at(2029),
        coordinate: candidate.coordinate().clone(),
        support: ScoreEnclosure {
            lower: cutting.market.money(-50_000_000),
            upper: cutting.market.money(50_000_000),
        },
        threshold: cutting.market.money(0),
        clusters: 1,
    };
    // The broad bound is explicitly for this two-policy deterministic fixture's
    // operating endpoint. It is neither a support proof for real forests nor
    // a bound on complete owner value with terminal inventory and liabilities.
    let review = ReviewedSupport {
        statement: spec.statement_digest()?,
        artifact: id(73),
    };
    let design = check_bounded_mean(
        &spec,
        &AlphaSpending {
            ledger: id(74),
            total: Ratio::new(1, 20)?,
            index: 1,
        },
        Some(&review),
        &cutting.market.bases,
        &cutting.market.currencies,
        96,
        DEFAULT_WORK_LIMIT,
    )?;
    let drawn = [id(75)];
    let comparison = design.evaluate_outcomes(
        &fixture::control(),
        &drawn,
        &[ClusterResult {
            ordinal: 0,
            cluster: drawn[0],
            design: design.digest(),
            available_at: at(2031),
            end: ClusterEnd::Completed,
            score: Some(pair),
        }],
        DEFAULT_WORK_LIMIT,
    )?;
    println!(
        "Synthetic checked-policy episode; all permissions, profiles, prices and payments are explicitly supplied."
    );
    println!(
        "80 trees/ac removed on 20 acres; merchandise the committed receipt without a second cut."
    );
    println!("One 1,600-tonne lot accepted and invoiced; explicit day-61 payment is USD 160,000.");
    println!(
        "At the supplied zero rate: operating PV USD 152,300 after USD 7,000 action costs and USD 700 carry."
    );
    println!("Hold operating PV: USD -700; raw partial operating contrast: USD 153,000.");
    println!(
        "Terminal inventory is unvalued: {:.3} trees/ac, {} unsold lot, {} open receivable, {} retained regeneration record.",
        candidate.terminal_inventory().stands[0].trees_per_acre,
        candidate.terminal_inventory().unsold_wood.len(),
        candidate.terminal_inventory().receivables.len(),
        candidate.terminal_inventory().regeneration.len()
    );
    println!(
        "Cash coverage: {:?}. This is not a complete owner-value result.",
        candidate.valuation().coverage()
    );
    println!(
        "One-cluster supplied bounded comparison: {:?}; no promotion or full-value decision.",
        comparison.decision()
    );
    println!("Episode report: {}", candidate.digest());
    Ok(())
}
