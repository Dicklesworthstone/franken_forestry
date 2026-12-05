//! Supplied fixed-n policy comparison, not a sealed confirmation receipt.
//!
//! cargo run -p fforest-gym --example bounded_comparison_probe

use fforest_core::{
    ids::Digest32,
    kernelctl::{DeterminismClass, KernelCtl, NeverCancel, WorkBudget},
    money::{
        FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis, MoneyBasisBook, MoneyBasisId,
        PriceLevel, RoundingRule, TaxBasis,
        wide::{DEFAULT_WORK_LIMIT, WorkBudget as ArithmeticBudget},
    },
    rand::PhiloxKey,
    time::ForestTime,
    units::Ratio,
};
use fforest_gym::score::*;

pub struct Fixture {
    pub book: MoneyBasisBook,
    pub scales: FaUnitScales,
    pub unit: FaUnitRef,
    pub basis: MoneyBasisId,
}
pub fn id(n: u8) -> Digest32 {
    Digest32([n; 32])
}
impl Fixture {
    pub fn new() -> Self {
        let mut book = MoneyBasisBook::default();
        let basis = book
            .intern(MoneyBasis {
                level: PriceLevel::Nominal,
                tax: TaxBasis::PreTax,
                financing: Financing::Unlevered,
            })
            .unwrap();
        let unit = FaUnitRef {
            code: "USD".into(),
            version: 0,
        };
        let scales = FaUnitScales::from_rows([(unit.clone(), 2)]).unwrap();
        Self {
            book,
            scales,
            unit,
            basis,
        }
    }
    pub fn money(&self, n: i128) -> Money {
        Money {
            unit: self.unit.clone(),
            basis: self.basis,
            mantissa: n,
        }
    }
    pub fn enclosure(&self, lower: i128, upper: i128) -> ScoreEnclosure {
        ScoreEnclosure {
            lower: self.money(lower),
            upper: self.money(upper),
        }
    }
    pub fn spec(&self, n: u32, lo: i128, hi: i128, threshold: i128) -> BoundedMeanSpec {
        BoundedMeanSpec {
            task: id(1),
            candidate: id(12),
            condition: id(2),
            comparator: id(3),
            scorer: id(4),
            generator: id(5),
            pre_admission_history: id(6),
            frozen_at: ForestTime::EPOCH,
            coordinate: ScoreCoordinate {
                unit: self.unit.clone(),
                scale: 2,
                basis: self.basis,
                normalization: ScoreNormalization::PerAcre,
                support: id(7),
                valuation_at: ForestTime::EPOCH,
                valuation_rule: id(8),
            },
            support: self.enclosure(lo, hi),
            threshold: self.money(threshold),
            clusters: n,
        }
    }
    pub fn allocation(&self, index: u64) -> AlphaSpending {
        AlphaSpending {
            ledger: id(9),
            total: Ratio::new(1, 20).unwrap(),
            index,
        }
    }
    /// Fixture-only admission: real callers must verify the whole-domain and
    /// conditional independent-law proof before supplying ReviewedSupport.
    pub fn checked(&self, spec: &BoundedMeanSpec, index: u64) -> BoundedMean {
        let review = ReviewedSupport {
            statement: spec.statement_digest().unwrap(),
            artifact: id(10),
        };
        check_bounded_mean(
            spec,
            &self.allocation(index),
            Some(&review),
            &self.book,
            &self.scales,
            96,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap()
    }
    pub fn rows(&self, design: &BoundedMean, lo: i128, hi: i128) -> Vec<PairedCluster> {
        (0..design.spec().clusters)
            .map(|ordinal| PairedCluster {
                ordinal,
                cluster: Digest32::derive("bounded-comparison-fixture", &ordinal.to_le_bytes()),
                design: design.digest(),
                available_at: ForestTime::EPOCH,
                score: self.enclosure(lo, hi),
            })
            .collect()
    }
}

impl Default for Fixture {
    fn default() -> Self {
        Self::new()
    }
}
static NEVER: NeverCancel = NeverCancel;
pub fn control(iterations: u64) -> KernelCtl<'static> {
    KernelCtl {
        seed: PhiloxKey {
            seed: 42,
            kernel: 0,
            tile: 0,
        },
        now: ForestTime::EPOCH,
        budget: WorkBudget {
            stand_years: 0,
            solver_iters: iterations,
        },
        determinism: DeterminismClass::Exact,
        cancel: &NEVER,
    }
}

fn main() {
    let f = Fixture::new();
    let supplied = f.spec(400, -2000, 2000, 0);
    let design = f.checked(&supplied, 1);
    let point = design
        .evaluate(
            &control(400),
            &f.rows(&design, 500, 500),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
    let paired = pair_enclosures(
        &f.enclosure(10100, 10900),
        &f.enclosure(9600, 10400),
        &f.book,
        &f.scales,
    )
    .unwrap();
    let uncertain = design
        .evaluate(
            &control(400),
            &f.rows(&design, paired.lower.mantissa, paired.upper.mantissa),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
    let mut w = ArithmeticBudget::default();
    println!("Supplied bounded independent-cluster law; synthetic caller-reviewed proof.");
    println!("400 fixed paired clusters; total alpha=.05; index1; one-sided allowance=.025.");
    println!(
        "Point gain $5/ac: {:?}; outward lower display {} cents/ac.",
        point.decision(),
        point
            .bounds()
            .unwrap()
            .lower
            .round(RoundingRule::Floor, &mut w)
            .unwrap()
    );
    println!(
        "With $4/ac uncertainty in each arm: paired enclosure [{},{}] cents/ac; {:?}.",
        paired.lower.mantissa,
        paired.upper.mantissa,
        uncertain.decision()
    );
    let mut adverse_spec = supplied.clone();
    adverse_spec.condition = id(11);
    adverse_spec.threshold = f.money(-100);
    let adverse_design = f.checked(&adverse_spec, 1);
    let adverse = adverse_design
        .evaluate(
            &control(400),
            &f.rows(&adverse_design, -500, -500),
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
    let assessment = assess_required_comparisons(
        &[design.digest(), adverse_design.digest()],
        &[&point, &adverse],
    )
    .unwrap();
    println!(
        "Required-condition intersection: {assessment:?}; favorable results do not average away an adverse condition."
    );
    println!(
        "These are conditional numerical results; the kernel neither spends alpha nor issues promotion, authority or sealed-world receipts."
    );
}
