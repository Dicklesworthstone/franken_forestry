//! Post-action age-state marks and finite-horizon cash for an admitted rotation (§20.3).
use super::{Carry, ExactCashValue, LevValue, ValuationError};
use fforest_claim::EvidenceClass;
use fforest_core::{
    ids::Digest32,
    money::wide::{WideFrac, WideInt, WorkBudget},
    refusal,
};

/// Ages share the support, denominator, prices and annual recurrence of the source LEV.
/// Age zero denotes newly established timber with establishment cash already settled.
#[derive(Debug)]
pub struct StandingRotation<'a> {
    source: &'a LevValue,
    factor: WideFrac,
    marks: Vec<WideFrac>,
    next_cash: Vec<WideFrac>,
}

fn replay_error() -> ValuationError {
    ValuationError::new(
        refusal::code(186),
        "value.identity",
        "age-state replay differs from discounted cash and continuation",
    )
}

impl<'a> StandingRotation<'a> {
    /// Compile once for repeated queries across stands with different ages.
    pub fn new(source: &'a LevValue, work_limit: u64) -> Result<Self, ValuationError> {
        let mut work = WorkBudget::new(work_limit)?;
        if u64::from(source.years) > work.limit() {
            return Err(ValuationError::new(
                refusal::code(242),
                "value.rotation",
                "age table exceeds work limit",
            ));
        }
        let scale = WideInt::from_u128(10).pow(source.value.scale.into(), &mut work)?;
        let zero = WideInt::from_i128(0);
        let establishment = source.cash_by_year.get(&0).unwrap_or(&zero);
        let establishment_major = WideFrac::new(establishment.clone(), scale.clone(), &mut work)?;
        let planted = source.value.value.sub(&establishment_major, &mut work)?;
        let carry = match &source.carry {
            Carry::Excluded => WideInt::from_i128(0),
            Carry::Included { annual } => WideInt::from_i128(annual.mantissa),
        };
        let factor =
            WideFrac::integer(1).add(&WideFrac::from_ratio(source.rate.value), &mut work)?;
        let mut next_cash = Vec::with_capacity(usize::from(source.years));
        let mut marks = Vec::with_capacity(usize::from(source.years));
        let mut next_mark = planted.clone();
        for end_age in (1..=source.years).rev() {
            let mut net = source
                .cash_by_year
                .get(&end_age)
                .unwrap_or(&zero)
                .sub(&carry, &mut work)?;
            if end_age == source.years {
                net = net.add(establishment, &mut work)?;
            }
            let net = WideFrac::new(net, scale.clone(), &mut work)?;
            next_mark = next_mark.add(&net, &mut work)?.div(&factor, &mut work)?;
            marks.push(next_mark.clone());
            next_cash.push(net);
        }
        if next_mark != planted {
            return Err(replay_error());
        }
        marks.reverse();
        next_cash.reverse();
        Ok(Self {
            source,
            factor,
            marks,
            next_cash,
        })
    }

    fn index(&self, age: u16) -> Result<usize, ValuationError> {
        if age >= self.source.years {
            return Err(ValuationError::new(
                refusal::code(110),
                "value.age",
                "post-action age must be below rotation length",
            ));
        }
        Ok(usize::from(age))
    }

    /// End-of-next-year net owner cash, with carry and any immediate re-establishment.
    pub fn next_year_cash(&self, age: u16) -> Result<ExactCashValue, ValuationError> {
        Ok(self.cash_value(self.next_cash[self.index(age)?].clone()))
    }

    fn cash_value(&self, value: WideFrac) -> ExactCashValue {
        ExactCashValue {
            value,
            ..self.source.value.clone()
        }
    }

    /// Discount every in-horizon payment and one post-action terminal mark. At horizon
    /// zero all value is standing timber and its continuing land use; no cash is realized.
    pub fn project(
        &self,
        age: u16,
        years: u16,
        work_limit: u64,
    ) -> Result<StandingProjection, ValuationError> {
        let opening = self.index(age)?;
        let mut work = WorkBudget::new(work_limit)?;
        let len = self.marks.len();
        let closing = (opening + usize::from(years)) % len;
        let mut pv = WideFrac::integer(0);
        for offset in (0..usize::from(years)).rev() {
            let net = &self.next_cash[(opening + offset) % len];
            pv = pv.add(net, &mut work)?.div(&self.factor, &mut work)?;
        }
        let terminal = &self.marks[closing];
        let factor = self.factor.pow(i128::from(years), &mut work)?;
        let terminal_pv = terminal.div(&factor, &mut work)?;
        let total = pv.add(&terminal_pv, &mut work)?;
        if total != self.marks[opening] {
            return Err(replay_error());
        }
        Ok(StandingProjection {
            source_inputs: self.source.inputs,
            evidence: self.source.evidence.clone(),
            opening_age: age,
            closing_age: closing as u16,
            years,
            operating_pv: self.cash_value(pv),
            terminal_mark: self.cash_value(terminal.clone()),
            terminal_pv: self.cash_value(terminal_pv),
            total: self.cash_value(total),
        })
    }
}

/// The terminal mark is measured at the horizon. Its PV, operating PV and total
/// are measured at opening. Every component retains the source monetary context.
#[derive(Clone, Debug)]
pub struct StandingProjection {
    pub source_inputs: Digest32,
    pub evidence: EvidenceClass,
    pub opening_age: u16,
    pub closing_age: u16,
    pub years: u16,
    pub operating_pv: ExactCashValue,
    pub terminal_mark: ExactCashValue,
    pub terminal_pv: ExactCashValue,
    pub total: ExactCashValue,
}
