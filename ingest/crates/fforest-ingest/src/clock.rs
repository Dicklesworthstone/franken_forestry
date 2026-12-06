//! Wall-clock time helper for `fforest-ingest` (INV-CX-1).
//!
//! Under `xtask check-caps`, `fforest-ingest::clock` is the sole module inside the
//! `ingest/` closure allowed to call `std::time::SystemTime::now`.

use std::time::{SystemTime, UNIX_EPOCH};

use fforest_core::time::{ForestTime, RecordTime, TimeEvidence, TimeSource};

/// Read the host wall clock as a single-instant UTC [`RecordTime`].
pub fn host_now() -> RecordTime {
    let micros = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d) => i64::try_from(d.as_micros()).unwrap_or(i64::MAX),
        Err(e) => {
            let neg = i64::try_from(e.duration().as_micros()).unwrap_or(i64::MAX);
            neg.saturating_neg()
        }
    };
    let t = ForestTime::from_micros(micros);
    RecordTime {
        lo: t,
        hi: t,
        evidence: TimeEvidence {
            source: TimeSource::HostClock,
            receipt: None,
        },
    }
}
