//! Exact closed images of deterministic card forms in admitted coordinates.
//!
//! This numeric operation encloses all values between the supplied endpoints.
//! It does not confer statistical coverage, propagate a card's dispersion,
//! validate Claim support, or create a Claim. A piecewise-linear form attains
//! its extrema at an endpoint or an interior knot; both are checked exactly.
//!
//! Every decimal export requires explicit outward rules and records the two
//! selected exact fractions, even when an extremum already fits the scale.
//! In particular, selecting an exact table knot never turns a floating input
//! interval into an unlogged decimal export.

use std::cmp::Ordering;

use super::{
    CardApplyError, CardBinding, CardBook, CardForm, ConversionCard, ExactValue, MeasUnit,
    MeasurandId, MeasuredQty, UnitRegistry, apply_card, check_registered,
};
use crate::ids::CardRef;
use crate::money::wide::{WideFrac, WorkBudget};
use crate::money::{Rounding, RoundingInput, RoundingRecord, RoundingRule};
use crate::refusal::{REF_109, REF_121, REF_210, Refusal, RefusalCode};

/// Exact numeric image, independent of any later decimal precision choice.
/// Raw endpoint quantities are intentionally private: interval exports always
/// cross the explicit, logged outward-rounding boundary below.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CardIntervalEvaluation {
    input_lower: WideFrac,
    input_upper: WideFrac,
    lower: MeasuredQty,
    upper: MeasuredQty,
    binding: CardBinding,
}

impl CardIntervalEvaluation {
    /// Original closed interval in the binding's admitted input coordinates.
    pub fn input(&self) -> (&WideFrac, &WideFrac) {
        (&self.input_lower, &self.input_upper)
    }
    pub fn lower(&self) -> &WideFrac {
        self.lower.fraction()
    }
    pub fn upper(&self) -> &WideFrac {
        self.upper.fraction()
    }
    pub fn measurand(&self) -> &MeasurandId {
        self.lower.measurand()
    }
    pub fn unit(&self) -> MeasUnit {
        self.lower.unit()
    }
    pub fn card_ref(&self) -> CardRef {
        self.binding.card_ref()
    }
    pub fn binding(&self) -> &CardBinding {
        &self.binding
    }

    /// Outward decimal enclosure. Floor is mandatory on the lower bound and
    /// Ceiling on the upper bound; each endpoint has its declared scale/site.
    /// Two records are returned even when neither endpoint loses any digits.
    /// The exact unrounded image remains attached to the exported result.
    pub fn to_exact(
        &self,
        lower: &Rounding,
        upper: &Rounding,
        registry: &UnitRegistry,
        work: &mut WorkBudget,
    ) -> Result<CardIntervalExport, CardApplyError> {
        if lower.rule != RoundingRule::Floor {
            return Err(refusal(REF_121, "interval.rounding.lower").into());
        }
        if upper.rule != RoundingRule::Ceiling {
            return Err(refusal(REF_121, "interval.rounding.upper").into());
        }
        let (lo, _) = self
            .lower
            .to_exact(lower.scale, Some(lower), registry, work)?;
        let (hi, _) = self
            .upper
            .to_exact(upper.scale, Some(upper), registry, work)?;
        // These records attest the actual selected exact fractions. They do
        // not invent a single original f64 for a result selected from a curve,
        // and no logging occurs inside the point operation: it returns data.
        let records = [
            record(&self.lower, &lo, lower),
            record(&self.upper, &hi, upper),
        ];
        Ok(CardIntervalExport {
            unrounded: self.clone(),
            lower: lo,
            upper: hi,
            records,
        })
    }
}

/// A rounded enclosure retains its exact image, admitted units, full binding
/// and one explicit rounding record for each endpoint.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CardIntervalExport {
    unrounded: CardIntervalEvaluation,
    lower: ExactValue,
    upper: ExactValue,
    records: [RoundingRecord; 2],
}

impl CardIntervalExport {
    pub fn unrounded(&self) -> &CardIntervalEvaluation {
        &self.unrounded
    }
    pub fn lower(&self) -> &ExactValue {
        &self.lower
    }
    pub fn upper(&self) -> &ExactValue {
        &self.upper
    }
    /// Lower Floor record first, upper Ceiling record second.
    pub fn rounding(&self) -> &[RoundingRecord; 2] {
        &self.records
    }
    pub fn binding(&self) -> &CardBinding {
        self.unrounded.binding()
    }
}

/// Evaluate a complete closed interval without extrapolation. Both endpoints
/// must pass the point engine's identity/domain guards. Their common domain is
/// an interval, so every intervening input is admitted as well.
///
/// The registry admits interior knot quantities and must reproduce the exact
/// supplied binding, including full rule-table and unit definitions. Constant
/// forms use their two endpoints; Table/Curve forms additionally scan every
/// interior knot. Numeric comparisons and conversions share the caller's work
/// budget. No intermediate or selected extremum is rounded.
pub fn apply_card_interval(
    card: &ConversionCard,
    lower: &MeasuredQty,
    upper: &MeasuredQty,
    binding: &CardBinding,
    book: &dyn CardBook,
    registry: &UnitRegistry,
    work: &mut WorkBudget,
) -> Result<CardIntervalEvaluation, CardApplyError> {
    check_registered(book, card.id(), card)?;
    let admitted = CardBinding::new(card, binding.input().id, binding.output().id, registry)?;
    if admitted != *binding {
        return Err(refusal(REF_109, "card.binding").into());
    }
    // Checking both point images also checks the complete retained admission
    // of both endpoints (including log-rule/merch rows), not merely their ids.
    let left = apply_card(card, lower, binding, book, work)?.into_quantity();
    let right = apply_card(card, upper, binding, book, work)?.into_quantity();
    let input_order = lower.fraction().cmp(upper.fraction(), work)?;
    if input_order == Ordering::Greater {
        return Err(refusal(REF_210, "domain.input").into());
    }
    let mut image = CardIntervalEvaluation {
        input_lower: lower.fraction().clone(),
        input_upper: upper.fraction().clone(),
        lower: left.clone(),
        upper: left,
        binding: binding.clone(),
    };
    include(&mut image, right, work)?;
    if input_order == Ordering::Equal {
        return Ok(image);
    }
    match card.form() {
        CardForm::Constant(_) => {}
        CardForm::Table(rows) => {
            for &(x, y) in rows {
                let input = MeasuredQty::from_exact(x, card.from().clone(), registry, work)?;
                if inside(&input, lower, upper, work)? {
                    let candidate = MeasuredQty::from_exact(y, card.to().clone(), registry, work)?;
                    include(&mut image, candidate, work)?;
                }
            }
        }
        CardForm::Curve { knots } => {
            for &(x, y) in knots {
                let input = MeasuredQty::from_f64(
                    x,
                    binding.input().id,
                    card.from().clone(),
                    registry,
                    work,
                )?;
                if inside(&input, lower, upper, work)? {
                    let candidate = MeasuredQty::from_f64(
                        y,
                        binding.output().id,
                        card.to().clone(),
                        registry,
                        work,
                    )?;
                    include(&mut image, candidate, work)?;
                }
            }
        }
    }
    Ok(image)
}

fn inside(
    value: &MeasuredQty,
    lower: &MeasuredQty,
    upper: &MeasuredQty,
    work: &mut WorkBudget,
) -> Result<bool, CardApplyError> {
    Ok(
        value.fraction().cmp(lower.fraction(), work)? == Ordering::Greater
            && value.fraction().cmp(upper.fraction(), work)? == Ordering::Less,
    )
}

fn include(
    image: &mut CardIntervalEvaluation,
    candidate: MeasuredQty,
    work: &mut WorkBudget,
) -> Result<(), CardApplyError> {
    if candidate.fraction().cmp(image.lower(), work)? == Ordering::Less {
        image.lower = candidate.clone();
    }
    if candidate.fraction().cmp(image.upper(), work)? == Ordering::Greater {
        image.upper = candidate;
    }
    Ok(())
}

fn record(value: &MeasuredQty, output: &ExactValue, policy: &Rounding) -> RoundingRecord {
    RoundingRecord {
        site: policy.site.clone(),
        rule: policy.rule,
        scale: policy.scale,
        input: RoundingInput::Fraction(value.fraction().to_bytes()),
        output: output.value(),
    }
}

fn refusal(code: RefusalCode, where_: &str) -> Refusal {
    Refusal::at(code, where_).expect("registered refusal and fixed locator")
}

#[cfg(test)]
mod tests;
