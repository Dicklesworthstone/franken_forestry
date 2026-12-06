//! Wall-clock and monotonic time helpers for `fforest-ingest` (INV-CX-1, `BD-098`).
//!
//! Under `xtask check-caps` (516), `fforest-ingest::clock` is the sole module inside the
//! `ingest/` closure allowed to call `std::time::{SystemTime,Instant}::now`.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use fforest_core::time::{ForestTime, RecordTime, TimeEvidence, TimeSource};

/// Read the current host UTC wall time in integer microseconds since the Unix epoch.
pub fn host_micros() -> ForestTime {
    let micros = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d) => i64::try_from(d.as_micros()).unwrap_or(i64::MAX),
        Err(e) => {
            let neg = i64::try_from(e.duration().as_micros()).unwrap_or(i64::MAX);
            neg.saturating_neg()
        }
    };
    ForestTime::from_micros(micros)
}

/// Read the host wall clock as a single-instant UTC [`RecordTime`].
pub fn host_now() -> RecordTime {
    let t = host_micros();
    RecordTime {
        lo: t,
        hi: t,
        evidence: TimeEvidence {
            source: TimeSource::HostClock,
            receipt: None,
        },
    }
}

/// Build a canonical mirror retrieval [`RecordTime`] spanning `[lo, hi]` with `lo <= hi`
/// (monotone clamped if the host clock stepped backward) and `TimeSource::Mirror`, `receipt: None`.
pub fn mirror_bounds(lo: ForestTime, hi: ForestTime) -> RecordTime {
    let clamped_hi = if hi.as_micros() < lo.as_micros() {
        lo
    } else {
        hi
    };
    RecordTime {
        lo,
        hi: clamped_hi,
        evidence: TimeEvidence {
            source: TimeSource::Mirror,
            receipt: None,
        },
    }
}

/// Monotonic instant token owned exclusively by `fforest-ingest::clock` for rate limiting.
#[derive(Clone, Copy, Debug)]
pub struct MonotonicTick(Instant);

impl MonotonicTick {
    /// Capture the current monotonic instant.
    pub fn now() -> Self {
        Self(Instant::now())
    }

    /// Elapsed duration since an earlier tick (zero if non-increasing).
    pub fn saturating_duration_since(self, earlier: Self) -> Duration {
        self.0.saturating_duration_since(earlier.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_clock_reads_wall_time() {
        // Paired with xtask check-caps 516 negative (`systemtime-in-ingest-sources`):
        // confirm sibling ingest modules never call `SystemTime::now` or `Instant::now`.
        let sources_src = include_str!("sources.rs");
        assert!(!sources_src.contains("SystemTime::now"));
        assert!(!sources_src.contains("Instant::now"));

        let mirror_src = include_str!("mirror.rs");
        assert!(!mirror_src.contains("SystemTime::now"));
        assert!(!mirror_src.contains("Instant::now"));

        let lo = ForestTime::from_micros(1_772_323_200_000_000);
        let hi = ForestTime::from_micros(1_772_323_201_500_000);
        let bounds = mirror_bounds(lo, hi);
        assert!(bounds.lo.as_micros() <= bounds.hi.as_micros());
        assert_eq!(bounds.evidence.source, TimeSource::Mirror);
        assert!(bounds.evidence.receipt.is_none());

        // Backward host-clock step clamps hi to lo so RecordTime stays valid.
        let clamped = mirror_bounds(hi, lo);
        assert_eq!(clamped.lo, hi);
        assert_eq!(clamped.hi, hi);

        let t0 = MonotonicTick::now();
        let t1 = MonotonicTick::now();
        let _ = t1.saturating_duration_since(t0);
    }
}
