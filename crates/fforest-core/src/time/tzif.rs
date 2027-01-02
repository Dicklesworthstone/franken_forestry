//! Pure RFC 8536 TZif v2/v3 time-zone parser and evaluator (BD-038/BD-053).
//!
//! Consumes compiled IANA TZif v2/v3 bytes (produced by the pinned tzdata
//! release's `zic`) without any filesystem, environment or clock access.
//! Leap-second records are skipped because `ForestTime` uses exact 86,400 s
//! days without leap seconds (§8.5).

use super::{CivilDate, DayOffset, ForestTime, MICROS_PER_DAY, TimeError, days_in_month};

/// Local-time offset and DST flag active at a UTC instant in a parsed TZif zone.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ZoneInstantInfo {
    /// Seconds east of UTC (negative west of Greenwich, e.g. `-18_000` for EST).
    pub utoff_secs: i32,
    /// True when daylight-saving time is in effect.
    pub is_dst: bool,
}

/// The instants at which a zone's clocks show one local date and time.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LocalInstant {
    /// The clocks show it once.
    Single(ForestTime),
    /// The clocks are set back over it: the first and last instants that show it.
    Ambiguous { first: ForestTime, last: ForestTime },
    /// The clocks jump over it: the first instant after the jump.
    Gap { next: ForestTime },
}

impl LocalInstant {
    /// The first instant at which the clocks show the local time or a later one.
    pub const fn earliest(self) -> ForestTime {
        match self {
            Self::Single(at) | Self::Ambiguous { first: at, .. } | Self::Gap { next: at } => at,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LocalTimeType {
    utoff_secs: i32,
    is_dst: bool,
    designation: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PosixDateRule {
    /// `Mm.w.d`: month `1..=12`, week `1..=5` (`5` = last), weekday `0..=6` (`0` = Sun).
    MonthWeekDay { month: u8, week: u8, weekday: u8 },
    /// `Jn`: 1-based day of non-leap year (`1..=365`, Feb 29 never counted).
    JulianNoLeap(u16),
    /// `n`: 0-based day of year (`0..=365`, Feb 29 counted in leap years).
    ZeroJulian(u16),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct PosixTransition {
    date: PosixDateRule,
    /// Local wall-clock seconds from 00:00:00 (RFC 8536 v3 allows `-167..=167` hours).
    time_secs: i64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct PosixDst {
    designation: String,
    utoff_secs: i32,
    start: PosixTransition,
    end: PosixTransition,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct PosixTz {
    std_designation: String,
    std_utoff_secs: i32,
    dst: Option<PosixDst>,
}

/// Parsed RFC 8536 TZif v2/v3 time-zone definition.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TzifZone {
    transitions: Vec<i64>,
    transition_types: Vec<u8>,
    types: Vec<LocalTimeType>,
    footer: Option<PosixTz>,
}

struct Header {
    version: u8,
    isutcnt: usize,
    isstdcnt: usize,
    leapcnt: usize,
    timecnt: usize,
    typecnt: usize,
    charcnt: usize,
}

impl TzifZone {
    /// Parse RFC 8536 TZif v2 or v3 binary zone bytes.
    pub fn parse(bytes: &[u8]) -> Result<Self, TimeError> {
        let h1 = parse_header(bytes, 0)?;
        if h1.version != b'2' && h1.version != b'3' {
            return Err(TimeError::InvalidTzif);
        }
        let v1_len = data_len(&h1, 4).ok_or(TimeError::InvalidTzif)?;
        let v2_off = 44usize.checked_add(v1_len).ok_or(TimeError::InvalidTzif)?;
        let h2 = parse_header(bytes, v2_off)?;
        if h2.version != h1.version || h2.typecnt == 0 || h2.charcnt == 0 {
            return Err(TimeError::InvalidTzif);
        }
        if (h2.isstdcnt != 0 && h2.isstdcnt != h2.typecnt)
            || (h2.isutcnt != 0 && h2.isutcnt != h2.typecnt)
        {
            return Err(TimeError::InvalidTzif);
        }

        let mut pos = v2_off.checked_add(44).ok_or(TimeError::InvalidTzif)?;
        // The counts size allocations below, so the bytes they promise must exist.
        let v2_len = data_len(&h2, 8).ok_or(TimeError::InvalidTzif)?;
        if bytes.len() - pos < v2_len {
            return Err(TimeError::InvalidTzif);
        }
        let mut transitions = Vec::with_capacity(h2.timecnt);
        let mut prev_t: Option<i64> = None;
        for _ in 0..h2.timecnt {
            let t = read_i64_be(bytes, &mut pos)?;
            if let Some(prev) = prev_t
                && t <= prev
            {
                return Err(TimeError::InvalidTzif);
            }
            prev_t = Some(t);
            transitions.push(t);
        }

        let mut transition_types = Vec::with_capacity(h2.timecnt);
        for _ in 0..h2.timecnt {
            let idx = read_u8(bytes, &mut pos)?;
            if usize::from(idx) >= h2.typecnt {
                return Err(TimeError::InvalidTzif);
            }
            transition_types.push(idx);
        }

        let mut raw_types = Vec::with_capacity(h2.typecnt);
        for _ in 0..h2.typecnt {
            let utoff_secs = read_i32_be(bytes, &mut pos)?;
            if utoff_secs == i32::MIN {
                return Err(TimeError::InvalidTzif);
            }
            let is_dst = match read_u8(bytes, &mut pos)? {
                0 => false,
                1 => true,
                _ => return Err(TimeError::InvalidTzif),
            };
            let desig_idx = usize::from(read_u8(bytes, &mut pos)?);
            if desig_idx >= h2.charcnt {
                return Err(TimeError::InvalidTzif);
            }
            raw_types.push((utoff_secs, is_dst, desig_idx));
        }

        let char_end = pos.checked_add(h2.charcnt).ok_or(TimeError::InvalidTzif)?;
        let chars = bytes.get(pos..char_end).ok_or(TimeError::InvalidTzif)?;
        pos = char_end;

        let mut types = Vec::with_capacity(h2.typecnt);
        for (utoff_secs, is_dst, desig_idx) in raw_types {
            let tail = &chars[desig_idx..];
            let nul = tail
                .iter()
                .position(|&b| b == 0)
                .ok_or(TimeError::InvalidTzif)?;
            let designation = std::str::from_utf8(&tail[..nul])
                .map_err(|_| TimeError::InvalidTzif)?
                .to_owned();
            types.push(LocalTimeType {
                utoff_secs,
                is_dst,
                designation,
            });
        }

        // Skip leap-second records (12 bytes each in v2/v3), isstd and isut flags.
        let skip = h2
            .leapcnt
            .checked_mul(12)
            .and_then(|n| n.checked_add(h2.isstdcnt))
            .and_then(|n| n.checked_add(h2.isutcnt))
            .ok_or(TimeError::InvalidTzif)?;
        pos = pos.checked_add(skip).ok_or(TimeError::InvalidTzif)?;

        let footer_bytes = bytes.get(pos..).ok_or(TimeError::InvalidTzif)?;
        if footer_bytes.len() < 2
            || footer_bytes.first() != Some(&b'\n')
            || footer_bytes.last() != Some(&b'\n')
        {
            return Err(TimeError::InvalidTzif);
        }
        let footer_str = std::str::from_utf8(&footer_bytes[1..footer_bytes.len() - 1])
            .map_err(|_| TimeError::InvalidTzif)?;
        if footer_str.contains('\n') {
            return Err(TimeError::InvalidTzif);
        }
        let footer = if footer_str.is_empty() {
            None
        } else {
            Some(PosixTz::parse(footer_str)?)
        };

        Ok(Self {
            transitions,
            transition_types,
            types,
            footer,
        })
    }

    /// UTC offset and DST indicator active at `instant`.
    pub fn info_at(&self, instant: ForestTime) -> Result<ZoneInstantInfo, TimeError> {
        let utc_secs = instant.as_micros().div_euclid(1_000_000);
        self.info_at_utc_secs(utc_secs).map(|(info, _)| info)
    }

    /// Time-zone designation (e.g. `"EST"`, `"EDT"`, `"UTC"`) active at `instant`.
    pub fn designation_at(&self, instant: ForestTime) -> Result<&str, TimeError> {
        let utc_secs = instant.as_micros().div_euclid(1_000_000);
        self.info_at_utc_secs(utc_secs).map(|(_, desig)| desig)
    }

    /// Local civil date, microseconds since local midnight, and zone info at `instant`.
    pub fn local_civil(
        &self,
        instant: ForestTime,
    ) -> Result<(CivilDate, u64, ZoneInstantInfo), TimeError> {
        let info = self.info_at(instant)?;
        let local_micros =
            i128::from(instant.as_micros()) + i128::from(info.utoff_secs) * 1_000_000;
        let days = local_micros.div_euclid(i128::from(MICROS_PER_DAY));
        let micros_of_day = local_micros.rem_euclid(i128::from(MICROS_PER_DAY)) as u64;
        let days_i64 = i64::try_from(days).map_err(|_| TimeError::Overflow)?;
        let date = CivilDate::from_days_from_epoch(days_i64)?;
        Ok((date, micros_of_day, info))
    }

    /// The instants at which this zone's clocks show `time` on `date`.
    pub fn local_to_utc(
        &self,
        date: CivilDate,
        time: DayOffset,
    ) -> Result<LocalInstant, TimeError> {
        // RFC 8536 keeps offsets within 26 h of UTC, so every answer lies within two days of `local`.
        const REACH: i64 = 2 * 86_400;
        let local = date
            .days_from_epoch()
            .checked_mul(86_400)
            .and_then(|s| s.checked_add(i64::from(time.seconds())))
            .ok_or(TimeError::Overflow)?;
        let (lo, hi) = (local - REACH, local + REACH);
        let mut starts = vec![lo];
        starts.extend(self.changes_between(lo, hi)?);

        let (mut first, mut last, mut next) = (None, None, None);
        // Local time at which the previous stretch of constant offset ended.
        let mut ended: Option<i64> = None;
        for (i, &start) in starts.iter().enumerate() {
            let end = starts.get(i + 1).copied().unwrap_or(hi);
            let utoff = i64::from(self.info_at_utc_secs(start)?.0.utoff_secs);
            let at = local - utoff;
            if (start..end).contains(&at) {
                first = first.or(Some(at));
                last = Some(at);
            }
            if next.is_none() && ended.is_some_and(|e| e <= local) && local < start + utoff {
                next = Some(start);
            }
            ended = Some(end + utoff);
        }
        let instant = |secs: i64| {
            secs.checked_mul(1_000_000)
                .map(ForestTime::from_micros)
                .ok_or(TimeError::Overflow)
        };
        match (first, last, next) {
            (Some(a), Some(b), _) if a == b => Ok(LocalInstant::Single(instant(a)?)),
            (Some(a), Some(b), _) => Ok(LocalInstant::Ambiguous {
                first: instant(a)?,
                last: instant(b)?,
            }),
            (_, _, Some(next)) => Ok(LocalInstant::Gap {
                next: instant(next)?,
            }),
            // Only an offset of more than two days leaves the local time unreachable.
            _ => Err(TimeError::InvalidTzif),
        }
    }

    /// UTC seconds strictly between `lo` and `hi` at which the offset may change, in order.
    fn changes_between(&self, lo: i64, hi: i64) -> Result<Vec<i64>, TimeError> {
        let from = self.transitions.partition_point(|&t| t <= lo);
        let mut changes: Vec<i64> = self.transitions[from..]
            .iter()
            .copied()
            .take_while(|&t| t < hi)
            .collect();
        if let Some(PosixTz {
            std_utoff_secs,
            dst: Some(dst),
            ..
        }) = &self.footer
        {
            let year = |secs: i64| {
                CivilDate::from_days_from_epoch(secs.div_euclid(86_400)).map(CivilDate::year)
            };
            for y in year(lo)?.saturating_sub(1)..=year(hi)?.saturating_add(1) {
                for t in [
                    transition_utc(y, dst.start, *std_utoff_secs)?,
                    transition_utc(y, dst.end, dst.utoff_secs)?,
                ] {
                    if i128::from(lo) < t && t < i128::from(hi) {
                        changes.push(t as i64);
                    }
                }
            }
            changes.sort_unstable();
            changes.dedup();
        }
        Ok(changes)
    }

    fn info_at_utc_secs(&self, utc_secs: i64) -> Result<(ZoneInstantInfo, &str), TimeError> {
        if let Some(&last_t) = self.transitions.last() {
            if utc_secs >= last_t {
                if let Some(footer) = &self.footer {
                    return footer.info_at(utc_secs);
                }
                let ty = &self.types[usize::from(*self.transition_types.last().expect("nonempty"))];
                return Ok((
                    ZoneInstantInfo {
                        utoff_secs: ty.utoff_secs,
                        is_dst: ty.is_dst,
                    },
                    &ty.designation,
                ));
            }
            if utc_secs < self.transitions[0] {
                let ty = &self.types[0];
                return Ok((
                    ZoneInstantInfo {
                        utoff_secs: ty.utoff_secs,
                        is_dst: ty.is_dst,
                    },
                    &ty.designation,
                ));
            }
            let idx = self.transitions.partition_point(|&t| t <= utc_secs) - 1;
            let ty = &self.types[usize::from(self.transition_types[idx])];
            Ok((
                ZoneInstantInfo {
                    utoff_secs: ty.utoff_secs,
                    is_dst: ty.is_dst,
                },
                &ty.designation,
            ))
        } else if let Some(footer) = &self.footer {
            footer.info_at(utc_secs)
        } else {
            let ty = &self.types[0];
            Ok((
                ZoneInstantInfo {
                    utoff_secs: ty.utoff_secs,
                    is_dst: ty.is_dst,
                },
                &ty.designation,
            ))
        }
    }
}

impl PosixTz {
    fn parse(s: &str) -> Result<Self, TimeError> {
        let bytes = s.as_bytes();
        let mut pos = 0;
        let std_designation = parse_designation(bytes, &mut pos)?;
        let std_utoff_secs = -parse_offset_secs(bytes, &mut pos, false)?;
        if pos == bytes.len() {
            return Ok(Self {
                std_designation,
                std_utoff_secs,
                dst: None,
            });
        }
        let dst_designation = parse_designation(bytes, &mut pos)?;
        let dst_utoff_secs = if pos < bytes.len() && bytes[pos] != b',' {
            -parse_offset_secs(bytes, &mut pos, false)?
        } else {
            std_utoff_secs
                .checked_add(3600)
                .ok_or(TimeError::InvalidTzif)?
        };
        if bytes.get(pos) != Some(&b',') {
            return Err(TimeError::InvalidTzif);
        }
        pos += 1;
        let start = parse_transition(bytes, &mut pos)?;
        if bytes.get(pos) != Some(&b',') {
            return Err(TimeError::InvalidTzif);
        }
        pos += 1;
        let end = parse_transition(bytes, &mut pos)?;
        if pos != bytes.len() {
            return Err(TimeError::InvalidTzif);
        }
        Ok(Self {
            std_designation,
            std_utoff_secs,
            dst: Some(PosixDst {
                designation: dst_designation,
                utoff_secs: dst_utoff_secs,
                start,
                end,
            }),
        })
    }

    fn info_at(&self, utc_secs: i64) -> Result<(ZoneInstantInfo, &str), TimeError> {
        let Some(dst) = &self.dst else {
            return Ok((
                ZoneInstantInfo {
                    utoff_secs: self.std_utoff_secs,
                    is_dst: false,
                },
                &self.std_designation,
            ));
        };
        let approx_days = utc_secs.div_euclid(86_400);
        let year = CivilDate::from_days_from_epoch(approx_days)?.year();
        let mut events: [(i128, bool); 6] = [(0, false); 6];
        let mut count = 0usize;
        for delta in [-1i32, 0, 1] {
            let Some(y) = year.checked_add(delta) else {
                continue;
            };
            let start_utc = transition_utc(y, dst.start, self.std_utoff_secs)?;
            let end_utc = transition_utc(y, dst.end, dst.utoff_secs)?;
            events[count] = (start_utc, true);
            count += 1;
            events[count] = (end_utc, false);
            count += 1;
        }
        let slice = &mut events[..count];
        slice.sort_by_key(|&(t, _)| t);
        let target = i128::from(utc_secs);
        let mut active_dst = false;
        for &(t, enters_dst) in slice.iter() {
            if t <= target {
                active_dst = enters_dst;
            } else {
                break;
            }
        }
        if active_dst {
            Ok((
                ZoneInstantInfo {
                    utoff_secs: dst.utoff_secs,
                    is_dst: true,
                },
                &dst.designation,
            ))
        } else {
            Ok((
                ZoneInstantInfo {
                    utoff_secs: self.std_utoff_secs,
                    is_dst: false,
                },
                &self.std_designation,
            ))
        }
    }
}

fn transition_utc(year: i32, tr: PosixTransition, active_utoff: i32) -> Result<i128, TimeError> {
    let date = match tr.date {
        PosixDateRule::MonthWeekDay {
            month,
            week,
            weekday,
        } => {
            let first = CivilDate::new(year, month, 1)?;
            let delta = (weekday + 7 - first.weekday()) % 7;
            let mut day = 1 + delta + (week - 1) * 7;
            let last = days_in_month(year, month).ok_or(TimeError::InvalidTzif)?;
            if week == 5 && day > last {
                day -= 7;
            }
            CivilDate::new(year, month, day)?
        }
        PosixDateRule::JulianNoLeap(n) => {
            let template = CivilDate::new(2001, 1, 1)?
                .checked_add_days(i64::from(n - 1))
                .ok_or(TimeError::Overflow)?;
            CivilDate::new(year, template.month(), template.day())?
        }
        PosixDateRule::ZeroJulian(n) => CivilDate::new(year, 1, 1)?
            .checked_add_days(i64::from(n))
            .ok_or(TimeError::Overflow)?,
    };
    Ok(i128::from(date.days_from_epoch()) * 86_400 + i128::from(tr.time_secs)
        - i128::from(active_utoff))
}

fn parse_designation(bytes: &[u8], pos: &mut usize) -> Result<String, TimeError> {
    if bytes.get(*pos) == Some(&b'<') {
        *pos += 1;
        let start = *pos;
        while *pos < bytes.len() && bytes[*pos] != b'>' {
            let b = bytes[*pos];
            if !(b.is_ascii_alphanumeric() || b == b'+' || b == b'-') {
                return Err(TimeError::InvalidTzif);
            }
            *pos += 1;
        }
        if bytes.get(*pos) != Some(&b'>') || *pos - start < 3 {
            return Err(TimeError::InvalidTzif);
        }
        let s = std::str::from_utf8(&bytes[start..*pos])
            .map_err(|_| TimeError::InvalidTzif)?
            .to_owned();
        *pos += 1;
        Ok(s)
    } else {
        let start = *pos;
        while *pos < bytes.len() && bytes[*pos].is_ascii_alphabetic() {
            *pos += 1;
        }
        if *pos - start < 3 {
            return Err(TimeError::InvalidTzif);
        }
        std::str::from_utf8(&bytes[start..*pos])
            .map(str::to_owned)
            .map_err(|_| TimeError::InvalidTzif)
    }
}

fn parse_offset_secs(bytes: &[u8], pos: &mut usize, wide_hours: bool) -> Result<i32, TimeError> {
    let sign: i32 = match bytes.get(*pos) {
        Some(&b'+') => {
            *pos += 1;
            1
        }
        Some(&b'-') => {
            *pos += 1;
            -1
        }
        _ => 1,
    };
    let max_hours: u32 = if wide_hours { 167 } else { 24 };
    let hours = parse_uint(bytes, pos, if wide_hours { 3 } else { 2 })?;
    if hours > max_hours {
        return Err(TimeError::InvalidTzif);
    }
    let mut mins = 0u32;
    let mut secs = 0u32;
    if bytes.get(*pos) == Some(&b':') {
        *pos += 1;
        mins = parse_uint(bytes, pos, 2)?;
        if mins >= 60 {
            return Err(TimeError::InvalidTzif);
        }
        if bytes.get(*pos) == Some(&b':') {
            *pos += 1;
            secs = parse_uint(bytes, pos, 2)?;
            if secs >= 60 {
                return Err(TimeError::InvalidTzif);
            }
        }
    }
    let total = i32::try_from(hours * 3600 + mins * 60 + secs).map_err(|_| TimeError::InvalidTzif)?;
    Ok(sign * total)
}

fn parse_transition(bytes: &[u8], pos: &mut usize) -> Result<PosixTransition, TimeError> {
    let date = match bytes.get(*pos) {
        Some(&b'M') => {
            *pos += 1;
            let month = u8::try_from(parse_uint(bytes, pos, 2)?).map_err(|_| TimeError::InvalidTzif)?;
            if bytes.get(*pos) != Some(&b'.') {
                return Err(TimeError::InvalidTzif);
            }
            *pos += 1;
            let week = u8::try_from(parse_uint(bytes, pos, 1)?).map_err(|_| TimeError::InvalidTzif)?;
            if bytes.get(*pos) != Some(&b'.') {
                return Err(TimeError::InvalidTzif);
            }
            *pos += 1;
            let weekday = u8::try_from(parse_uint(bytes, pos, 1)?).map_err(|_| TimeError::InvalidTzif)?;
            if !(1..=12).contains(&month) || !(1..=5).contains(&week) || weekday > 6 {
                return Err(TimeError::InvalidTzif);
            }
            PosixDateRule::MonthWeekDay {
                month,
                week,
                weekday,
            }
        }
        Some(&b'J') => {
            *pos += 1;
            let n = u16::try_from(parse_uint(bytes, pos, 3)?).map_err(|_| TimeError::InvalidTzif)?;
            if !(1..=365).contains(&n) {
                return Err(TimeError::InvalidTzif);
            }
            PosixDateRule::JulianNoLeap(n)
        }
        Some(b) if b.is_ascii_digit() => {
            let n = u16::try_from(parse_uint(bytes, pos, 3)?).map_err(|_| TimeError::InvalidTzif)?;
            if n > 365 {
                return Err(TimeError::InvalidTzif);
            }
            PosixDateRule::ZeroJulian(n)
        }
        _ => return Err(TimeError::InvalidTzif),
    };
    let time_secs = if bytes.get(*pos) == Some(&b'/') {
        *pos += 1;
        i64::from(parse_offset_secs(bytes, pos, true)?)
    } else {
        7_200 // Default 02:00:00 per POSIX / RFC 8536 §3.3.1.
    };
    Ok(PosixTransition { date, time_secs })
}

fn parse_uint(bytes: &[u8], pos: &mut usize, max_digits: usize) -> Result<u32, TimeError> {
    let start = *pos;
    let mut val = 0u32;
    while *pos < bytes.len() && *pos - start < max_digits && bytes[*pos].is_ascii_digit() {
        val = val
            .checked_mul(10)
            .and_then(|v| v.checked_add(u32::from(bytes[*pos] - b'0')))
            .ok_or(TimeError::InvalidTzif)?;
        *pos += 1;
    }
    if *pos == start {
        return Err(TimeError::InvalidTzif);
    }
    Ok(val)
}

fn parse_header(bytes: &[u8], off: usize) -> Result<Header, TimeError> {
    let hdr = bytes
        .get(off..off.checked_add(44).ok_or(TimeError::InvalidTzif)?)
        .ok_or(TimeError::InvalidTzif)?;
    if &hdr[0..4] != b"TZif" {
        return Err(TimeError::InvalidTzif);
    }
    let version = hdr[4];
    let mut p = 20usize;
    let isutcnt = read_u32_be(hdr, &mut p)? as usize;
    let isstdcnt = read_u32_be(hdr, &mut p)? as usize;
    let leapcnt = read_u32_be(hdr, &mut p)? as usize;
    let timecnt = read_u32_be(hdr, &mut p)? as usize;
    let typecnt = read_u32_be(hdr, &mut p)? as usize;
    let charcnt = read_u32_be(hdr, &mut p)? as usize;
    Ok(Header {
        version,
        isutcnt,
        isstdcnt,
        leapcnt,
        timecnt,
        typecnt,
        charcnt,
    })
}

/// Length of the data block after `h`, whose times take `time_len` bytes each.
fn data_len(h: &Header, time_len: usize) -> Option<usize> {
    h.timecnt
        .checked_mul(time_len + 1)?
        .checked_add(h.typecnt.checked_mul(6)?)?
        .checked_add(h.charcnt)?
        .checked_add(h.leapcnt.checked_mul(time_len + 4)?)?
        .checked_add(h.isstdcnt)?
        .checked_add(h.isutcnt)
}

fn read_u8(bytes: &[u8], pos: &mut usize) -> Result<u8, TimeError> {
    let b = *bytes.get(*pos).ok_or(TimeError::InvalidTzif)?;
    *pos += 1;
    Ok(b)
}

fn read_u32_be(bytes: &[u8], pos: &mut usize) -> Result<u32, TimeError> {
    let end = pos.checked_add(4).ok_or(TimeError::InvalidTzif)?;
    let slice: [u8; 4] = bytes
        .get(*pos..end)
        .ok_or(TimeError::InvalidTzif)?
        .try_into()
        .map_err(|_| TimeError::InvalidTzif)?;
    *pos = end;
    Ok(u32::from_be_bytes(slice))
}

fn read_i32_be(bytes: &[u8], pos: &mut usize) -> Result<i32, TimeError> {
    Ok(read_u32_be(bytes, pos)? as i32)
}

fn read_i64_be(bytes: &[u8], pos: &mut usize) -> Result<i64, TimeError> {
    let end = pos.checked_add(8).ok_or(TimeError::InvalidTzif)?;
    let slice: [u8; 8] = bytes
        .get(*pos..end)
        .ok_or(TimeError::InvalidTzif)?
        .try_into()
        .map_err(|_| TimeError::InvalidTzif)?;
    *pos = end;
    Ok(i64::from_be_bytes(slice))
}

#[cfg(test)]
#[path = "tzif/tests.rs"]
mod tests;
