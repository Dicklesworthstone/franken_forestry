//! Value one immediate binary observation on a finite Sim inventory.
//! Only opening volume determines the likelihood. A decision may use the
//! observed bit, never the latent threshold class or the future cash flows.
use super::*;
use crate::regime::compile::PosteriorRegimeProjection;
use fforest_core::money::wide::WideInt;
use posterior::rounded;
use std::cmp::Ordering;

mod plan;
pub(super) use plan::Survey;
pub use plan::VolumePlan;

const PPM: u32 = 1_000_000;

pub(super) trait Observation {
    fn observe(
        &mut self,
        opening: ProductVec,
        diff: i128,
        weight: &WideInt,
        work: &mut WorkBudget,
    ) -> Result<Value, DcfError>;
    fn result(
        &self,
        total: &WideInt,
        work: &mut WorkBudget,
    ) -> Result<(&'static str, Value), DcfError>;
}

/// A positive result reports at least `min_ft3_ac` of the given product.
/// Sensitivity is P(+ | at least), specificity is P(- | below).
/// The assumed test has no delay and costs the same under either outcome.
#[derive(Clone, Copy, Debug)]
pub struct VolumeCheck {
    pub product: ProductClass,
    pub min_ft3_ac: u32,
    pub sensitivity_ppm: u32,
    pub specificity_ppm: u32,
    pub cost_cents_per_acre: u64,
}

impl VolumeCheck {
    pub fn compare(
        self,
        a: &PosteriorRegimeProjection,
        b: &PosteriorRegimeProjection,
        prices: &StockTerms,
    ) -> Result<Value, DcfError> {
        comparison::compare(
            a,
            b,
            prices,
            comparison::Analysis::Observe(&mut Trial::new(self)?),
        )
    }

    fn fields(self) -> [(&'static str, Value); 5] {
        [
            ("product", self.product.to_value()),
            ("min_ft3_ac", self.min_ft3_ac.to_value()),
            ("sensitivity_ppm", self.sensitivity_ppm.to_value()),
            ("specificity_ppm", self.specificity_ppm.to_value()),
            ("cost_cents_per_acre", self.cost_cents_per_acre.to_value()),
        ]
    }

    fn index(self) -> Result<usize, DcfError> {
        if self.min_ft3_ac == 0 || self.sensitivity_ppm > PPM || self.specificity_ppm > PPM {
            return Err(invalid(
                218,
                "expected positive volume and accuracy in 0..=1000000 ppm",
            ));
        }
        PRODUCTS
            .iter()
            .position(|p| *p == self.product)
            .ok_or_else(|| invalid(218, "unknown opening product"))
    }

    fn positive_ppm(self, volume: f64) -> u32 {
        if volume >= f64::from(self.min_ft3_ac) {
            self.sensitivity_ppm
        } else {
            PPM - self.specificity_ppm
        }
    }
}

// Keep both the probability and the two unconditional opportunity losses
// in the same integer likelihood units. Conditioning and display rounding
// happen only after choosing the lower loss.
struct Losses {
    mass: WideInt,
    a: WideInt,
    b: WideInt,
}

impl Losses {
    fn empty() -> Self {
        Self {
            mass: WideInt::from_u128(0),
            a: WideInt::from_u128(0),
            b: WideInt::from_u128(0),
        }
    }

    fn record(
        &mut self,
        likelihood: u64,
        diff: i128,
        weight: &WideInt,
        work: &mut WorkBudget,
    ) -> Result<(), DcfError> {
        let mass = weight.mul(&WideInt::from_u128(likelihood.into()), work)?;
        self.mass = self.mass.add(&mass, work)?;
        let loss = if diff < 0 { &mut self.a } else { &mut self.b };
        *loss = loss.add(
            &mass.mul(&WideInt::from_u128(diff.unsigned_abs()), work)?,
            work,
        )?;
        Ok(())
    }

    fn best(&self, work: &mut WorkBudget) -> Result<(&'static str, &WideInt), DcfError> {
        if self.mass.is_zero() {
            return Ok(("unreachable", &self.a));
        }
        Ok(match self.a.cmp(&self.b, work)? {
            Ordering::Less => ("a", &self.a),
            Ordering::Greater => ("b", &self.b),
            Ordering::Equal => ("tie", &self.a),
        })
    }

    fn outcome(&self, total: &WideInt, work: &mut WorkBudget) -> Result<Value, DcfError> {
        self.decision(self.best(work)?.0, total, work)
    }

    fn decision(
        &self,
        choice: &str,
        total: &WideInt,
        work: &mut WorkBudget,
    ) -> Result<Value, DcfError> {
        self.at_probability(choice, rounded(&self.mass, total, work)?, work)
    }

    fn at_probability(
        &self,
        choice: &str,
        ppm: i128,
        work: &mut WorkBudget,
    ) -> Result<Value, DcfError> {
        let mean = if self.mass.is_zero() {
            Value::Null
        } else {
            rounded(&self.b.sub(&self.a, work)?, &self.mass, work)?.to_value()
        };
        Ok(obj([
            ("probability_ppm", Value::Int(ppm)),
            ("choice", Value::str(choice)),
            ("mean_a_minus_b_cents", mean),
        ]))
    }
}

struct Trial {
    check: VolumeCheck,
    index: usize,
    positive: Losses,
    negative: Losses,
}

impl Trial {
    fn new(check: VolumeCheck) -> Result<Self, DcfError> {
        let index = check.index()?;
        Ok(Self {
            check,
            index,
            positive: Losses::empty(),
            negative: Losses::empty(),
        })
    }

    fn record(
        &mut self,
        volume: f64,
        diff: i128,
        weight: &WideInt,
        work: &mut WorkBudget,
    ) -> Result<(), DcfError> {
        let p = self.check.positive_ppm(volume);
        self.positive.record(p.into(), diff, weight, work)?;
        self.negative.record((PPM - p).into(), diff, weight, work)
    }

    fn report(&self, total: &WideInt, work: &mut WorkBudget) -> Result<Value, DcfError> {
        let Self {
            check,
            positive,
            negative,
            ..
        } = self;
        let prior = Losses {
            mass: total.mul(&WideInt::from_u128(PPM.into()), work)?,
            a: positive.a.add(&negative.a, work)?,
            b: positive.b.add(&negative.b, work)?,
        };
        if positive.mass.add(&negative.mass, work)? != prior.mass {
            return Err(invalid(703, "incomplete volume check mass"));
        }
        let (choice, ceiling) = prior.best(work)?;
        // With perfect path information all loss disappears. With this
        // test we can avoid only the loss saved by reacting to its result.
        let remaining = positive.best(work)?.1.add(negative.best(work)?.1, work)?;
        let gross = ceiling.sub(&remaining, work)?;
        let cost = prior
            .mass
            .mul(&WideInt::from_u128(check.cost_cents_per_acre.into()), work)?;
        let net = gross.sub(&cost, work)?;
        let sign = if net.is_zero() {
            "zero"
        } else if net.is_negative() {
            "negative"
        } else {
            "positive"
        };
        let positive = positive.outcome(total, work)?;
        let negative = negative.outcome(total, work)?;
        let mut cents = |n: &WideInt| rounded(n, &prior.mass, work).map(|v| v.to_value());
        Ok(obj(check.fields().into_iter().chain([
            ("without_check", Value::str(choice)),
            ("positive", positive),
            ("negative", negative),
            ("loss_if_a_cents", cents(&prior.a)?),
            ("loss_if_b_cents", cents(&prior.b)?),
            ("perfect_information_cents", cents(ceiling)?),
            ("gross_cents", cents(&gross)?),
            ("net_cents", cents(&net)?),
            ("net_sign", Value::str(sign)),
        ])))
    }
}

impl Observation for Trial {
    fn observe(
        &mut self,
        opening: ProductVec,
        diff: i128,
        weight: &WideInt,
        work: &mut WorkBudget,
    ) -> Result<Value, DcfError> {
        let volume = opening.0[self.index];
        self.record(volume, diff, weight, work)?;
        Ok(volume.to_value())
    }

    fn result(
        &self,
        total: &WideInt,
        work: &mut WorkBudget,
    ) -> Result<(&'static str, Value), DcfError> {
        Ok(("volume_check", self.report(total, work)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn evaluate(
        sensitivity: u32,
        specificity: u32,
        cost: u64,
        paths: &[(f64, i128, u32)],
    ) -> Value {
        let mut trial = Trial::new(VolumeCheck {
            product: ProductClass::Sawlog,
            min_ft3_ac: 100,
            sensitivity_ppm: sensitivity,
            specificity_ppm: specificity,
            cost_cents_per_acre: cost,
        })
        .unwrap();
        let mut work = WorkBudget::default();
        let mut total = 0_u128;
        for &(volume, diff, count) in paths {
            let w = u128::from(count);
            trial
                .record(volume, diff, &WideInt::from_u128(w), &mut work)
                .unwrap();
            total += w;
        }
        trial.report(&WideInt::from_u128(total), &mut work).unwrap()
    }

    fn field<'a>(v: &'a Value, key: &str) -> &'a str {
        v.get(key).unwrap().as_str().unwrap()
    }

    #[test]
    fn switch_on_the_observed_bit_and_charge_once() {
        // A and B each leave 12000 / 5 cents on the table. The noisy
        // signal leaves (1200 + 2400) / 5, saving 1680 before the fee.
        let paths = [(99.99, -6000, 2), (100., 4000, 3)];
        let check = evaluate(800_000, 900_000, 1700, &paths);
        assert_eq!(field(&check, "without_check"), "tie");
        for name in [
            "loss_if_a_cents",
            "loss_if_b_cents",
            "perfect_information_cents",
        ] {
            assert_eq!(field(&check, name), "2400");
        }
        let pos = check.get("positive").unwrap();
        let neg = check.get("negative").unwrap();
        assert_eq!(pos.get("probability_ppm"), Some(&Value::Int(520_000)));
        assert_eq!(field(pos, "choice"), "a");
        assert_eq!(field(neg, "choice"), "b");
        assert_eq!(field(pos, "mean_a_minus_b_cents"), "3231");
        assert_eq!(field(neg, "mean_a_minus_b_cents"), "-3500");
        assert_eq!(field(&check, "gross_cents"), "1680");
        assert_eq!(field(&check, "net_cents"), "-20");
        assert_eq!(field(&check, "net_sign"), "negative");
        let perfect = evaluate(PPM, PPM, 2400, &paths);
        assert_eq!(field(&perfect, "gross_cents"), "2400");
        assert_eq!(field(&perfect, "net_sign"), "zero");
        let inverted = evaluate(0, 0, 0, &paths);
        assert_eq!(field(&inverted, "gross_cents"), "2400");
        assert_eq!(inverted.get("positive"), perfect.get("negative"));
        let blind = evaluate(300_000, 700_000, 5, &paths);
        assert_eq!(field(&blind, "net_cents"), "-5");
        assert_eq!(field(blind.get("positive").unwrap(), "choice"), "tie");
    }

    #[test]
    fn a_perfect_threshold_can_still_miss_the_winning_action() {
        let report = evaluate(PPM, PPM, 3, &[(101., 100, 3), (200., -100, 1)]);
        assert_eq!(field(&report, "without_check"), "a");
        assert_eq!(field(&report, "perfect_information_cents"), "25");
        assert_eq!(field(&report, "gross_cents"), "0");
        let neg = report.get("negative").unwrap();
        assert_eq!(field(neg, "choice"), "unreachable");
        assert_eq!(neg.get("mean_a_minus_b_cents"), Some(&Value::Null));
    }

    #[test]
    fn decisions_precede_rounding_even_at_zero_displayed_mass_or_net() {
        let paths = [(100., 1, 1), (0., -1, 3_000_000)];
        let result = evaluate(PPM, PPM, 0, &paths);
        let positive = result.get("positive").unwrap();
        assert_eq!(positive.get("probability_ppm"), Some(&Value::Int(0)));
        assert_eq!(field(positive, "choice"), "a");
        assert_eq!(field(&result, "net_cents"), "0");
        assert_eq!(field(&result, "net_sign"), "positive");
        // Gross = 1/2 cent. Net = -1/2 cent, rounded once to even.
        let result = evaluate(PPM, PPM, 1, &[(100., 1, 1), (0., -2, 1)]);
        assert_eq!(field(&result, "without_check"), "b");
        assert_eq!(field(&result, "net_cents"), "0");
        assert_eq!(field(&result, "net_sign"), "negative");
    }
}
