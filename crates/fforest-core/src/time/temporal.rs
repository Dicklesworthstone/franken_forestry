//! Quad-temporal records and anchor-bounded queries (§8.5, BD-037).
//!
//! Availability answers what could be known at a decision. An anchor answers
//! which records were committed in each cell. Neither is inferred from the
//! other, and record wall clocks never order different cells.

use super::{ForestTime, RecordTime, TimeBounds, TimeInterval};
use crate::canonical::{Canonical, Error, Value, obj, require_fields};
use crate::ids::{Anchor, LedgerCell, SourceId};
use crate::refusal::{REF_218, Refusal};
use crate::units::Interval;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TemporalStamp {
    pub valid: Interval<ForestTime>,
    pub collected: Option<ForestTime>,
    pub available: TimeBounds,
    pub recorded: RecordRef,
    pub vintage: Option<VintageRef>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecordRef {
    pub cell: LedgerCell,
    pub seq: u64,
    pub at: RecordTime,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VintageRef {
    pub source: SourceId,
    pub tag: String,
}

pub trait Stamped {
    fn stamp(&self) -> &TemporalStamp;
}

impl Stamped for TemporalStamp {
    fn stamp(&self) -> &TemporalStamp {
        self
    }
}

impl<T: Stamped + ?Sized> Stamped for &T {
    fn stamp(&self) -> &TemporalStamp {
        T::stamp(*self)
    }
}

/// A view retains its exact cell high-water marks and preserves input order.
#[derive(Debug)]
pub struct AsOf<'a, R> {
    pub records: Vec<&'a R>,
    pub high_water: Anchor,
}

impl RecordRef {
    /// A missing cell is uncovered, even if its wall-clock timestamp is old.
    pub fn at_or_below(&self, anchor: &Anchor) -> bool {
        anchor
            .seq_of(self.cell)
            .is_some_and(|(head, _)| self.seq <= head)
    }
}

fn select<'a, R: Stamped>(
    records: &'a [R],
    anchor: &Anchor,
    predicate: impl Fn(&TemporalStamp) -> bool,
) -> AsOf<'a, R> {
    AsOf {
        records: records
            .iter()
            .filter(|record| {
                let stamp = record.stamp();
                stamp.recorded.at_or_below(anchor) && predicate(stamp)
            })
            .collect(),
        high_water: anchor.clone(),
    }
}

/// Records whose complete availability bounds are no later than `decision`.
/// Uncertain availability is conservative: a bound straddling the decision
/// does not qualify. Valid, collected and recorded wall time cannot admit it.
pub fn as_of_decision<'a, R: Stamped>(
    records: &'a [R],
    decision: ForestTime,
    anchor: &Anchor,
) -> AsOf<'a, R> {
    select(records, anchor, |stamp| {
        stamp.available.lo <= stamp.available.hi && stamp.available.hi <= decision
    })
}

/// Retrospective overlap with a half-open period. This mode deliberately does
/// not filter availability; use `as_of_decision` for conditioning a decision.
/// The closed valid interval can touch the period's start, but not its end.
pub fn for_period<'a, R: Stamped>(
    records: &'a [R],
    period: TimeInterval,
    anchor: &Anchor,
) -> AsOf<'a, R> {
    select(records, anchor, |stamp| {
        *stamp.valid.lo() < period.end() && *stamp.valid.hi() >= period.start()
    })
}

/// Exactly one source's exact edition. An inconsistent source/vintage pair
/// returns no records; matching a tag from another source never suffices.
pub fn as_published<'a, R: Stamped>(
    records: &'a [R],
    source: &SourceId,
    vintage: &VintageRef,
    anchor: &Anchor,
) -> AsOf<'a, R> {
    select(records, anchor, |stamp| {
        &vintage.source == source && stamp.vintage.as_ref() == Some(vintage)
    })
}

/// G-TIME-2: reject conditioning on any future or uncertain-future input.
/// Returns the first offending record in input order. This is a guard, not a
/// filter: an invalid input cannot disappear from a forecast silently.
pub fn require_available_by<R: Stamped>(inputs: &[R], decision: ForestTime) -> Result<(), Refusal> {
    for record in inputs {
        let stamp = record.stamp();
        if stamp.available.lo > stamp.available.hi {
            return Err(
                Refusal::at(REF_218, "temporal.available").expect("fixed canonical-data refusal")
            );
        }
        if stamp.available.hi > decision {
            return Err(Refusal::availability_lookahead(
                &stamp.recorded,
                &stamp.available,
                decision,
            )
            .expect("checked time bounds and typed record identity"));
        }
    }
    Ok(())
}

fn read<T: Canonical>(value: &Value, field: &str) -> Result<T, Error> {
    T::from_value(
        value
            .get(field)
            .ok_or_else(|| Error::new(0, format!("missing temporal field {field}")))?,
    )
}

impl Canonical for RecordRef {
    fn to_value(&self) -> Value {
        obj([
            ("cell", self.cell.to_value()),
            ("seq", self.seq.to_value()),
            ("at", self.at.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["cell", "seq", "at"])?;
        Ok(Self {
            cell: read(value, "cell")?,
            seq: read(value, "seq")?,
            at: read(value, "at")?,
        })
    }
}

impl Canonical for VintageRef {
    fn to_value(&self) -> Value {
        obj([
            ("source", self.source.to_value()),
            ("tag", self.tag.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["source", "tag"])?;
        let tag: String = read(value, "tag")?;
        if tag.is_empty() || tag.trim() != tag || tag.chars().any(char::is_control) {
            return Err(Error::new(0, "invalid vintage tag"));
        }
        Ok(Self {
            source: read(value, "source")?,
            tag,
        })
    }
}

impl Canonical for TemporalStamp {
    fn to_value(&self) -> Value {
        obj([
            ("valid", self.valid.to_value()),
            ("collected", self.collected.to_value()),
            ("available", self.available.to_value()),
            ("recorded", self.recorded.to_value()),
            ("vintage", self.vintage.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &["valid", "collected", "available", "recorded", "vintage"],
        )?;
        Ok(Self {
            valid: read(value, "valid")?,
            collected: read(value, "collected")?,
            available: read(value, "available")?,
            recorded: read(value, "recorded")?,
            vintage: read(value, "vintage")?,
        })
    }
}

#[cfg(test)]
#[path = "temporal/tests.rs"]
mod tests;
