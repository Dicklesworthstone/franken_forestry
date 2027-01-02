//! Pure civil reporting periods and regional growth years (BD-038).
//! Period ends are inclusive dates. Custom boundaries are half-open and must
//! tile a civil year once. Growth ticks are streamed, never allocated for an
//! unbounded span. A site's zone rules are an input (`ZoneRules`), never read
//! from the host.

use super::{CivilDate, DayOffset, TimeError, TimeInterval, days_in_month};
use crate::canonical::{self, Canonical, Error, Value, obj, require_fields};
use crate::ids::{RegionId, SourceId};
use crate::refusal::Refusal;

#[path = "calendar/site.rs"]
mod site;
pub(crate) use site::SiteBounds;
pub use site::ZoneRules;

/// A boundary date that exists in every Gregorian year.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DayOfYear {
    month: u8,
    day: u8,
}

impl DayOfYear {
    pub fn new(month: u8, day: u8) -> Result<Self, TimeError> {
        if days_in_month(2001, month).is_none_or(|last| day == 0 || day > last) {
            return Err(TimeError::BadDayOfYear { month, day });
        }
        Ok(Self { month, day })
    }
    pub const fn month(self) -> u8 {
        self.month
    }
    pub const fn day(self) -> u8 {
        self.day
    }
    pub fn in_year(self, year: i32) -> CivilDate {
        CivilDate::new(year, self.month, self.day).expect("a boundary exists in every year")
    }
    fn key(self) -> (u8, u8) {
        (self.month, self.day)
    }
}

/// Standard phases begin in January. Custom phases retain their declared
/// cyclic order and may cross December. A single equal-boundary pair is a year.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PeriodRule {
    Monthly,
    Bimonthly,
    Quarterly,
    Annual,
    Custom(Vec<(DayOfYear, DayOfYear)>),
}

impl PeriodRule {
    pub fn custom(pairs: Vec<(DayOfYear, DayOfYear)>) -> Result<Self, TimeError> {
        let rule = Self::Custom(pairs);
        rule.validate()?;
        Ok(rule)
    }

    /// Also checks directly constructed Custom variants before every use.
    pub fn validate(&self) -> Result<(), TimeError> {
        let Self::Custom(pairs) = self else {
            return Ok(());
        };
        if pairs.is_empty() || pairs.len() > 365 {
            return Err(TimeError::CustomPeriodsDoNotTile);
        }
        if pairs.len() == 1 {
            return if pairs[0].0 == pairs[0].1 {
                Ok(())
            } else {
                Err(TimeError::CustomPeriodsDoNotTile)
            };
        }
        let mut wraps = 0;
        for (i, &(start, end)) in pairs.iter().enumerate() {
            if start == end || end != pairs[(i + 1) % pairs.len()].0 {
                return Err(TimeError::CustomPeriodsDoNotTile);
            }
            wraps += usize::from(start > end);
        }
        // Exactly one wrap, with strictly increasing starts between wraps,
        // proves no duplicate boundary, overlap, omitted span or repeated year.
        if wraps != 1 {
            return Err(TimeError::CustomPeriodsDoNotTile);
        }
        Ok(())
    }

    pub fn range_containing(&self, date: CivilDate) -> Result<(CivilDate, CivilDate), TimeError> {
        self.validate()?;
        let width: u8 = match self {
            Self::Monthly => 1,
            Self::Bimonthly => 2,
            Self::Quarterly => 3,
            Self::Annual => 12,
            Self::Custom(pairs) => {
                let key = (date.month(), date.day());
                for &(start, end) in pairs {
                    let year = i64::from(date.year());
                    let years = if start < end {
                        (start.key() <= key && key < end.key()).then_some((year, year))
                    } else if key >= start.key() {
                        Some((year, year + 1))
                    } else if key < end.key() || start == end {
                        Some((year - 1, year))
                    } else {
                        None
                    };
                    if let Some((start_year, end_year)) = years {
                        let start_year =
                            i32::try_from(start_year).map_err(|_| TimeError::Overflow)?;
                        return Ok((start.in_year(start_year), before_boundary(end_year, end)?));
                    }
                }
                return Err(TimeError::CustomPeriodsDoNotTile);
            }
        };
        let first = ((date.month() - 1) / width) * width + 1;
        let last = first + width - 1;
        Ok((
            CivilDate::new(date.year(), first, 1)?,
            CivilDate::new(
                date.year(),
                last,
                days_in_month(date.year(), last).expect("standard month"),
            )?,
        ))
    }
}

fn before_boundary(year: i64, boundary: DayOfYear) -> Result<CivilDate, TimeError> {
    // The exclusive next-year boundary may be outside i32 while its inclusive
    // predecessor is representable. Do not report a false overflow in that case.
    if year == i64::from(i32::MAX) + 1 && boundary.key() == (1, 1) {
        return CivilDate::new(i32::MAX, 12, 31);
    }
    let year = i32::try_from(year).map_err(|_| TimeError::Overflow)?;
    boundary
        .in_year(year)
        .checked_add_days(-1)
        .ok_or(TimeError::Overflow)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReportingCalendar {
    source: SourceId,
    periods: PeriodRule,
}

impl ReportingCalendar {
    pub fn new(source: SourceId, periods: PeriodRule) -> Result<Self, TimeError> {
        canonical::to_bytes(&source).map_err(|_| TimeError::InvalidCalendar)?;
        periods.validate()?;
        Ok(Self { source, periods })
    }
    pub fn source(&self) -> &SourceId {
        &self.source
    }
    pub fn periods(&self) -> &PeriodRule {
        &self.periods
    }
    pub fn period_of(&self, date: CivilDate) -> Result<ReportingPeriod, TimeError> {
        let (start, end) = self.periods.range_containing(date)?;
        Ok(ReportingPeriod {
            source: self.source.clone(),
            start,
            end,
        })
    }
    /// Rejects a period from another source or a different calendar phase.
    pub fn period_range(
        &self,
        period: &ReportingPeriod,
    ) -> Result<(CivilDate, CivilDate), TimeError> {
        if period.source != self.source || self.period_of(period.start)? != *period {
            return Err(TimeError::CalendarBoundaryMismatch);
        }
        Ok((period.start, period.end))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReportingPeriod {
    source: SourceId,
    start: CivilDate,
    end: CivilDate,
}

impl ReportingPeriod {
    pub fn source(&self) -> &SourceId {
        &self.source
    }
    pub const fn start(&self) -> CivilDate {
        self.start
    }
    pub const fn end(&self) -> CivilDate {
        self.end
    }
    pub fn days(&self) -> u64 {
        (self.end.days_from_epoch() - self.start.days_from_epoch() + 1) as u64
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrowthCalendar {
    year_boundary: DayOfYear,
    region: RegionId,
}

impl GrowthCalendar {
    pub fn new(year_boundary: DayOfYear, region: RegionId) -> Result<Self, TimeError> {
        canonical::to_bytes(&region).map_err(|_| TimeError::InvalidCalendar)?;
        Ok(Self {
            year_boundary,
            region,
        })
    }
    pub const fn year_boundary(&self) -> DayOfYear {
        self.year_boundary
    }
    pub fn region(&self) -> &RegionId {
        &self.region
    }
    pub fn growth_year_of(&self, date: CivilDate) -> Result<i32, TimeError> {
        if (date.month(), date.day()) >= self.year_boundary.key() {
            Ok(date.year())
        } else {
            date.year().checked_sub(1).ok_or(TimeError::Overflow)
        }
    }
    pub fn growth_year_range(&self, year: i32) -> Result<(CivilDate, CivilDate), TimeError> {
        Ok((
            self.year_boundary.in_year(year),
            before_boundary(i64::from(year) + 1, self.year_boundary)?,
        ))
    }
    /// Includes boundary dates equal to either endpoint. The iterator does
    /// constant work per tick and uses constant memory even over the full range.
    pub fn growth_ticks(&self, from: CivilDate, to: CivilDate) -> Result<GrowthTicks, TimeError> {
        if from > to {
            return Err(TimeError::InvertedInterval);
        }
        let first = i64::from(from.year())
            + i64::from((from.month(), from.day()) > self.year_boundary.key());
        let last =
            i64::from(to.year()) - i64::from((to.month(), to.day()) < self.year_boundary.key());
        Ok(GrowthTicks {
            boundary: self.year_boundary,
            next: (first <= last).then(|| i32::try_from(first).expect("contained tick year")),
            last: to.year(),
            final_year: last,
        })
    }
}

#[derive(Clone, Debug)]
pub struct GrowthTicks {
    boundary: DayOfYear,
    next: Option<i32>,
    last: i32,
    final_year: i64,
}

impl Iterator for GrowthTicks {
    type Item = CivilDate;
    fn next(&mut self) -> Option<Self::Item> {
        let year = self.next?;
        let date = self.boundary.in_year(year);
        self.next = if i64::from(year) == self.final_year || year == self.last {
            None
        } else {
            year.checked_add(1)
        };
        Some(date)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let count = self
            .next
            .map_or(0, |year| (self.final_year - i64::from(year) + 1) as u64);
        let exact = usize::try_from(count).ok();
        (exact.unwrap_or(usize::MAX), exact)
    }
}
impl std::iter::FusedIterator for GrowthTicks {}

/// A declared aggregate; Dates are inclusive. Instants have a civil boundary only
/// at a site, so a calendar without one refuses them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AggregatePeriod {
    Instants(TimeInterval),
    Dates { start: CivilDate, end: CivilDate },
}

#[derive(Clone, Copy, Debug)]
pub enum CalendarRef<'a> {
    /// A site's own days.
    Site(&'a SiteCalendar, &'a ZoneRules),
    Reporting(&'a ReportingCalendar),
    Growth(&'a GrowthCalendar),
    /// A source's periods, each running from its first site day to its last.
    ReportingAtSite(&'a ReportingCalendar, &'a SiteCalendar, &'a ZoneRules),
}

impl<'a> CalendarRef<'a> {
    /// What the zone rules say about instants declared at a site; None when no rules are needed.
    pub(crate) fn site_bounds(self, declared: &AggregatePeriod) -> Option<SiteBounds> {
        let AggregatePeriod::Instants(range) = declared else {
            return None;
        };
        match self {
            Self::Site(site, rules) => Some(SiteBounds::of(None, site, rules, *range)),
            Self::ReportingAtSite(cal, site, rules) => {
                Some(SiteBounds::of(Some(cal), site, rules, *range))
            }
            Self::Reporting(_) | Self::Growth(_) => None,
        }
    }
    /// This calendar as a refusal records it, with the answer of [`Self::site_bounds`].
    pub(crate) fn context(self, bounds: Option<&'a SiteBounds>) -> CalendarContext<'a> {
        match self {
            Self::Site(site, _) => CalendarContext::Site(site, bounds),
            Self::Reporting(cal) => CalendarContext::Reporting(cal),
            Self::Growth(cal) => CalendarContext::Growth(cal),
            Self::ReportingAtSite(cal, site, _) => {
                CalendarContext::ReportingAtSite(cal, site, bounds)
            }
        }
    }
}

/// The calendar of a G-TIME-1 refusal: a [`CalendarRef`] with the zone rules' answer in place of
/// the rules. The answer is absent for an aggregate declared as civil dates.
#[derive(Clone, Copy, Debug)]
pub(crate) enum CalendarContext<'a> {
    Site(&'a SiteCalendar, Option<&'a SiteBounds>),
    Reporting(&'a ReportingCalendar),
    Growth(&'a GrowthCalendar),
    ReportingAtSite(
        &'a ReportingCalendar,
        &'a SiteCalendar,
        Option<&'a SiteBounds>,
    ),
}

impl CalendarContext<'_> {
    pub(crate) fn to_value(self) -> Value {
        let bounds = |b: Option<&SiteBounds>| b.map_or(Value::Null, Canonical::to_value);
        match self {
            Self::Site(site, b) => obj([(
                "Site",
                obj([("bounds", bounds(b)), ("site", site.to_value())]),
            )]),
            Self::Reporting(cal) => obj([("Reporting", cal.to_value())]),
            Self::Growth(cal) => obj([("Growth", cal.to_value())]),
            Self::ReportingAtSite(cal, site, b) => obj([(
                "ReportingAtSite",
                obj([
                    ("bounds", bounds(b)),
                    ("reporting", cal.to_value()),
                    ("site", site.to_value()),
                ]),
            )]),
        }
    }
    fn label(self) -> String {
        match self {
            Self::Site(site, _) => {
                let secs = site.day_boundary.seconds();
                format!(
                    "site days of {} (tzdata {}) beginning {:02}:{:02}:{:02}",
                    site.zone.zone,
                    site.zone.tzdata_release,
                    secs / 3600,
                    secs / 60 % 60,
                    secs % 60
                )
            }
            Self::ReportingAtSite(cal, site, b) => format!(
                "{} over {}",
                Self::Reporting(cal).label(),
                Self::Site(site, b).label()
            ),
            Self::Reporting(cal) => {
                let rule = String::from_utf8(
                    canonical::to_bytes(&cal.periods).expect("validated reporting rule"),
                )
                .expect("canonical JSON is UTF-8");
                format!("reporting source {} with {rule}", cal.source.0)
            }
            Self::Growth(cal) => format!(
                "growth region {} beginning {:02}-{:02}",
                cal.region.0, cal.year_boundary.month, cal.year_boundary.day
            ),
        }
    }
    /// Why `declared` breaks G-TIME-1 and how to repair it; None when it is aligned.
    pub(crate) fn boundary_teaching(self, declared: &AggregatePeriod) -> Option<(String, String)> {
        let label = self.label();
        if let Self::Site(site, bounds) | Self::ReportingAtSite(_, site, bounds) = self
            && let AggregatePeriod::Instants(range) = declared
        {
            return bounds?.teaching(&label, &site.zone, *range);
        }
        let AggregatePeriod::Dates { start, end } = declared else {
            return Some((
                format!("Instant aggregate has no explicit site-zone mapping for {label}."),
                format!(
                    "Supply civil dates aligned to {label}, or an explicit site-zone calendar; do not guess a UTC boundary."
                ),
            ));
        };
        if start > end {
            return Some((
                format!("Aggregate [{start}, {end}] is inverted for {label}."),
                format!("Use an ordered, nonempty union of complete periods from {label}."),
            ));
        }
        let containing = match self {
            // Civil dates name whole site days.
            Self::Site(..) => return None,
            Self::Reporting(cal) | Self::ReportingAtSite(cal, ..) => cal
                .period_of(*start)
                .and_then(|a| cal.period_of(*end).map(|b| (a.start, b.end))),
            Self::Growth(cal) => cal.growth_year_of(*start).and_then(|a| {
                cal.growth_year_of(*end)
                    .and_then(|b| Ok((cal.growth_year_range(a)?.0, cal.growth_year_range(b)?.1)))
            }),
        };
        match containing {
            Ok((lo, hi)) if lo == *start && hi == *end => None,
            Ok((lo, hi)) => Some((
                format!("Aggregate [{start}, {end}] does not use {label} boundaries."),
                format!(
                    "Use consecutive complete periods from {label}; the nearest enclosing boundaries are [{lo}, {hi}] (inclusive civil dates)."
                ),
            )),
            Err(error) => Some((
                format!("Aggregate [{start}, {end}] cannot resolve {label} boundaries: {error}."),
                format!(
                    "Choose representable complete periods from {label}; no boundary is rounded or clipped."
                ),
            )),
        }
    }
}

/// G-TIME-1: an aggregate must be a whole union of its calendar's own periods.
/// A typed context binds the teaching text to the calendar and declared period.
pub fn check_aggregate_boundary(
    calendar: CalendarRef<'_>,
    declared: &AggregatePeriod,
) -> Result<(), Refusal> {
    let bounds = calendar.site_bounds(declared);
    let context = calendar.context(bounds.as_ref());
    if context.boundary_teaching(declared).is_none() {
        return Ok(());
    }
    Err(Refusal::calendar_boundary_mismatch(calendar, declared)
        .expect("checked calendar and typed aggregate form a valid refusal context"))
}

fn field<T: Canonical>(value: &Value, name: &str) -> Result<T, Error> {
    T::from_value(
        value
            .get(name)
            .ok_or_else(|| Error::new(0, format!("missing calendar field {name}")))?,
    )
}
fn bad(error: TimeError) -> Error {
    Error::new(0, format!("invalid calendar: {error}"))
}

impl Canonical for CivilDate {
    fn to_value(&self) -> Value {
        obj([
            ("year", self.year().to_value()),
            ("month", self.month().to_value()),
            ("day", self.day().to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["year", "month", "day"])?;
        Self::new(
            field(value, "year")?,
            field(value, "month")?,
            field(value, "day")?,
        )
        .map_err(bad)
    }
}
impl Canonical for DayOfYear {
    fn to_value(&self) -> Value {
        obj([
            ("month", self.month.to_value()),
            ("day", self.day.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["month", "day"])?;
        Self::new(field(value, "month")?, field(value, "day")?).map_err(bad)
    }
}
impl Canonical for PeriodRule {
    fn to_value(&self) -> Value {
        match self {
            Self::Monthly => "Monthly".to_string().to_value(),
            Self::Bimonthly => "Bimonthly".to_string().to_value(),
            Self::Quarterly => "Quarterly".to_string().to_value(),
            Self::Annual => "Annual".to_string().to_value(),
            Self::Custom(pairs) => obj([(
                "Custom",
                Value::Array(
                    pairs
                        .iter()
                        .map(|(a, b)| Value::Array(vec![a.to_value(), b.to_value()]))
                        .collect(),
                ),
            )]),
        }
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        if let Value::Str(tag) = value {
            return match tag.as_str() {
                "Monthly" => Ok(Self::Monthly),
                "Bimonthly" => Ok(Self::Bimonthly),
                "Quarterly" => Ok(Self::Quarterly),
                "Annual" => Ok(Self::Annual),
                _ => Err(Error::new(0, "unknown period rule")),
            };
        }
        require_fields(value, &["Custom"])?;
        let Value::Array(pairs) = value.get("Custom").expect("checked field") else {
            return Err(Error::new(0, "custom periods require an array"));
        };
        if pairs.len() > 365 {
            return Err(bad(TimeError::CustomPeriodsDoNotTile));
        }
        let pairs = pairs
            .iter()
            .map(|pair| {
                let Value::Array(ends) = pair else {
                    return Err(Error::new(0, "custom period requires two boundaries"));
                };
                if ends.len() != 2 {
                    return Err(Error::new(
                        0,
                        "custom period requires exactly two boundaries",
                    ));
                }
                Ok((
                    DayOfYear::from_value(&ends[0])?,
                    DayOfYear::from_value(&ends[1])?,
                ))
            })
            .collect::<Result<Vec<_>, Error>>()?;
        Self::custom(pairs).map_err(bad)
    }
}
impl Canonical for ReportingCalendar {
    fn to_value(&self) -> Value {
        obj([
            ("source", self.source.to_value()),
            ("periods", self.periods.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["source", "periods"])?;
        Self::new(field(value, "source")?, field(value, "periods")?).map_err(bad)
    }
}
impl Canonical for ReportingPeriod {
    fn to_value(&self) -> Value {
        obj([
            ("source", self.source.to_value()),
            ("start", self.start.to_value()),
            ("end", self.end.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["source", "start", "end"])?;
        let result = Self {
            source: field(value, "source")?,
            start: field(value, "start")?,
            end: field(value, "end")?,
        };
        if result.start > result.end {
            return Err(bad(TimeError::InvertedInterval));
        }
        Ok(result)
    }
}
impl Canonical for GrowthCalendar {
    fn to_value(&self) -> Value {
        obj([
            ("year_boundary", self.year_boundary.to_value()),
            ("region", self.region.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["year_boundary", "region"])?;
        Self::new(field(value, "year_boundary")?, field(value, "region")?).map_err(bad)
    }
}
impl Canonical for AggregatePeriod {
    fn to_value(&self) -> Value {
        match self {
            Self::Instants(range) => obj([("Instants", range.to_value())]),
            Self::Dates { start, end } => obj([(
                "Dates",
                obj([("start", start.to_value()), ("end", end.to_value())]),
            )]),
        }
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        if value.get("Instants").is_some() {
            require_fields(value, &["Instants"])?;
            return Ok(Self::Instants(field(value, "Instants")?));
        }
        require_fields(value, &["Dates"])?;
        let dates = value.get("Dates").expect("checked field");
        require_fields(dates, &["start", "end"])?;
        Ok(Self::Dates {
            start: field(dates, "start")?,
            end: field(dates, "end")?,
        })
    }
}

/// Pinned IANA time-zone rule identity (§8.5, BD-038/BD-049).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ZoneRulesRef {
    pub tzdata_release: String,
    pub zone: String,
}

impl ZoneRulesRef {
    pub fn new(
        tzdata_release: impl Into<String>,
        zone: impl Into<String>,
    ) -> Result<Self, TimeError> {
        let tzdata_release = tzdata_release.into();
        let zone = zone.into();
        let valid = |s: &str| !s.is_empty() && s.trim() == s && !s.chars().any(char::is_control);
        if !valid(&tzdata_release) || !valid(&zone) {
            return Err(TimeError::InvalidCalendar);
        }
        Ok(Self {
            tzdata_release,
            zone,
        })
    }
}

impl Canonical for ZoneRulesRef {
    fn to_value(&self) -> Value {
        obj([
            ("tzdata_release", self.tzdata_release.to_value()),
            ("zone", self.zone.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["tzdata_release", "zone"])?;
        Self::new(
            field::<String>(value, "tzdata_release")?,
            field::<String>(value, "zone")?,
        )
        .map_err(bad)
    }
}

impl Canonical for DayOffset {
    fn to_value(&self) -> Value {
        self.seconds().to_value()
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        let secs = u32::from_value(value)?;
        Self::new(secs).map_err(bad)
    }
}

/// Site calendar pinning zone rules and local day boundary (§8.5, BD-038/BD-049).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SiteCalendar {
    pub zone: ZoneRulesRef,
    pub day_boundary: DayOffset,
}

impl SiteCalendar {
    pub fn new(zone: ZoneRulesRef, day_boundary: DayOffset) -> Result<Self, TimeError> {
        canonical::to_bytes(&zone).map_err(|_| TimeError::InvalidCalendar)?;
        Ok(Self { zone, day_boundary })
    }
    pub fn zone(&self) -> &ZoneRulesRef {
        &self.zone
    }
    pub const fn day_boundary(&self) -> DayOffset {
        self.day_boundary
    }
}

impl Canonical for SiteCalendar {
    fn to_value(&self) -> Value {
        obj([
            ("day_boundary", self.day_boundary.to_value()),
            ("zone", self.zone.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["day_boundary", "zone"])?;
        Self::new(field(value, "zone")?, field(value, "day_boundary")?).map_err(bad)
    }
}

#[cfg(test)]
#[path = "calendar/tests.rs"]
mod tests;
