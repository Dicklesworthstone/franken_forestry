//! Site days and the site forms of G-TIME-1 (§8.5, §8.6, BD-038).
//! A site day starts at the first instant at which local clocks reach the
//! site's day boundary, so site days follow one another without a gap or an
//! overlap, whatever the zone does to its clocks.

use super::{ReportingCalendar, SiteCalendar, ZoneRulesRef, field};
use crate::canonical::{Canonical, Error, Value, obj, require_fields};
use crate::time::{CivilDate, ForestTime, TimeError, TimeInterval, TzifZone};

/// One zone's compiled rules, with the release and zone name they were compiled from.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ZoneRules {
    rules_ref: ZoneRulesRef,
    zone: TzifZone,
}

impl ZoneRules {
    /// Parse `bytes`, the RFC 8536 TZif that the named release's `zic` compiled for the named zone.
    pub fn from_tzif(rules_ref: ZoneRulesRef, bytes: &[u8]) -> Result<Self, TimeError> {
        Ok(Self {
            rules_ref,
            zone: TzifZone::parse(bytes)?,
        })
    }
    pub fn rules_ref(&self) -> &ZoneRulesRef {
        &self.rules_ref
    }
    pub fn zone(&self) -> &TzifZone {
        &self.zone
    }
}

impl SiteCalendar {
    /// Resolve `instant` into its site business day using pinned RFC 8536 TZif `zone` bytes.
    ///
    /// A wall-clock time before the day boundary belongs to the preceding civil day, except when
    /// clocks are set back over the boundary: the day has then begun, and the repeated times stay
    /// in it.
    pub fn business_day_of(
        &self,
        instant: ForestTime,
        zone: &TzifZone,
    ) -> Result<CivilDate, TimeError> {
        let (local_date, local_micros, _) = zone.local_civil(instant)?;
        let boundary_micros = u64::from(self.day_boundary.seconds()) * 1_000_000;
        let mut day = if local_micros < boundary_micros {
            local_date.checked_add_days(-1).ok_or(TimeError::Overflow)?
        } else {
            local_date
        };
        loop {
            let next = day.checked_add_days(1).ok_or(TimeError::Overflow)?;
            match self.day_start(zone, next) {
                Ok(start) if start <= instant => day = next,
                // A start past the last representable instant has not been reached.
                Ok(_) | Err(TimeError::Overflow) => return Ok(day),
                Err(error) => return Err(error),
            }
        }
    }

    /// [`Self::business_day_of`] with rules checked to be the ones this calendar names.
    pub fn site_day(&self, rules: &ZoneRules, instant: ForestTime) -> Result<CivilDate, TimeError> {
        self.require(rules)?;
        self.business_day_of(instant, &rules.zone)
    }

    /// The instants of site day `date`, which last 23 or 25 hours when clocks change in it by one.
    /// A date that the zone skipped has none (`EmptyInterval`).
    pub fn day_interval(
        &self,
        rules: &ZoneRules,
        date: CivilDate,
    ) -> Result<TimeInterval, TimeError> {
        self.require(rules)?;
        self.days_interval(rules, date, date)
    }

    /// From the start of site day `first` to the end of site day `last`.
    fn days_interval(
        &self,
        rules: &ZoneRules,
        first: CivilDate,
        last: CivilDate,
    ) -> Result<TimeInterval, TimeError> {
        let after = last.checked_add_days(1).ok_or(TimeError::Overflow)?;
        TimeInterval::new(
            self.day_start(&rules.zone, first)?,
            self.day_start(&rules.zone, after)?,
        )
    }

    fn day_start(&self, zone: &TzifZone, date: CivilDate) -> Result<ForestTime, TimeError> {
        Ok(zone.local_to_utc(date, self.day_boundary)?.earliest())
    }

    fn require(&self, rules: &ZoneRules) -> Result<(), TimeError> {
        if rules.rules_ref == self.zone {
            Ok(())
        } else {
            Err(TimeError::ZoneRulesMismatch)
        }
    }
}

/// What a site's zone rules say about a range of instants. A refusal keeps it, because its text
/// must be rebuilt without the zone rules.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum SiteBounds {
    /// The smallest union of complete site days, or of complete periods, that holds the range.
    Enclosing(TimeInterval),
    /// The rules given are for this zone and release, not for the site's.
    OtherRules(ZoneRulesRef),
    /// The boundaries lie outside the representable range.
    Unresolved,
}

impl SiteBounds {
    /// Bounds in periods of `reporting`, or in site days without it.
    pub(super) fn of(
        reporting: Option<&ReportingCalendar>,
        site: &SiteCalendar,
        rules: &ZoneRules,
        range: TimeInterval,
    ) -> Self {
        let enclosing = || {
            let last_instant = ForestTime::from_micros(range.end().as_micros() - 1);
            let mut first = site.site_day(rules, range.start())?;
            let mut last = site.site_day(rules, last_instant)?;
            if let Some(calendar) = reporting {
                first = calendar.period_of(first)?.start;
                last = calendar.period_of(last)?.end;
            }
            site.days_interval(rules, first, last)
        };
        match enclosing() {
            Ok(bounds) => Self::Enclosing(bounds),
            Err(TimeError::ZoneRulesMismatch) => Self::OtherRules(rules.rules_ref.clone()),
            Err(_) => Self::Unresolved,
        }
    }

    /// Why `range` breaks G-TIME-1 and how to repair it; None when it is aligned, or when these
    /// bounds cannot be its bounds at a site in `zone`.
    pub(super) fn teaching(
        &self,
        label: &str,
        zone: &ZoneRulesRef,
        range: TimeInterval,
    ) -> Option<(String, String)> {
        let (start, end) = (range.start(), range.end());
        match self {
            Self::Enclosing(bounds) => {
                let (lo, hi) = (bounds.start(), bounds.end());
                (*bounds != range && lo <= start && end <= hi).then(|| {
                    (
                        format!("Aggregate [{start}, {end}) does not use the boundaries of {label}."),
                        format!(
                            "Use consecutive complete periods of {label}; the nearest enclosing boundaries are [{lo}, {hi})."
                        ),
                    )
                })
            }
            Self::OtherRules(rules) => (rules != zone).then(|| {
                (
                    format!(
                        "Aggregate [{start}, {end}) was checked with the rules of {} (tzdata {}), not those of {label}.",
                        rules.zone, rules.tzdata_release
                    ),
                    format!(
                        "Supply the compiled rules of {} from tzdata {}.",
                        zone.zone, zone.tzdata_release
                    ),
                )
            }),
            Self::Unresolved => Some((
                format!("Aggregate [{start}, {end}) cannot resolve the boundaries of {label}."),
                format!(
                    "Choose representable complete periods of {label}; no boundary is rounded or clipped."
                ),
            )),
        }
    }
}

impl Canonical for SiteBounds {
    fn to_value(&self) -> Value {
        match self {
            Self::Enclosing(bounds) => obj([("Enclosing", bounds.to_value())]),
            Self::OtherRules(rules) => obj([("OtherRules", rules.to_value())]),
            Self::Unresolved => Value::str("Unresolved"),
        }
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        if value.as_str() == Some("Unresolved") {
            return Ok(Self::Unresolved);
        }
        if value.get("Enclosing").is_some() {
            require_fields(value, &["Enclosing"])?;
            return Ok(Self::Enclosing(field(value, "Enclosing")?));
        }
        require_fields(value, &["OtherRules"])?;
        Ok(Self::OtherRules(field(value, "OtherRules")?))
    }
}

#[cfg(test)]
#[path = "site/tests.rs"]
mod tests;
