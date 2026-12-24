//! §10.6 / §10.9 S0 FIA due-slot registration wire DTOs (`BD-560`, `B3D-WP-08-01`,
//! `B3D-WP-08-77`, `B3D-WP-08-78`, `B3D-LEAD-13`).
//!
//! Pure `std`-only S0 data-contract types shared across the `INV-SUB-1` boundary between
//! Layer V `fforest-ingest` (which holds the ingest secret and `K_slot`) and Layer S1
//! `fforest-ledger::forecast_registry` (which never sees `PLOT.CN` or the slot key).

use crate::{
    canonical::{self, Canonical, Error, Value, obj, require_fields},
    ids::{Digest32, SnapshotId},
    refusal::{REF_218, Refusal},
    snapshot::DocRef,
    time::ForestTime,
};

fn ref218(where_: &str) -> Refusal {
    Refusal::at(REF_218, where_).expect("fixed refusal 218")
}

fn read<T: Canonical>(value: &Value, field: &str) -> Result<T, Error> {
    T::from_value(
        value
            .get(field)
            .ok_or_else(|| Error::new(0, format!("missing FIA due field {field}")))?,
    )
}

/// §10.6 `GATE-FCST-02` protected due-slot roster row (`B3D-WP-08-01`, `B3D-LEAD-13`).
///
/// The slot key `K_slot` is held solely by ingest and never crosses into main.
/// Derived `Ord` orders rows ascending by raw `slot` bytes (`B3D-WP-08-77`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FiaSlot {
    pub slot: Digest32,
    pub statecd: u8,
    pub prev_invyr: u16,
    pub prev_cycle: u8,
    pub prev_subcycle: u8,
}

impl FiaSlot {
    /// Encode to canonical P-8 JSON bytes (`prev_cycle, prev_invyr, prev_subcycle, slot, statecd`).
    pub fn p8_bytes(&self) -> Vec<u8> {
        canonical::to_bytes(self).expect("FiaSlot P-8 encoding is infallible")
    }

    /// Strict canonical P-8 decoder refusing any non-canonical byte or schema mismatch with `218`.
    pub fn from_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        let out: Self = canonical::from_bytes(bytes)
            .map_err(|_| ref218("data_contract.fia_due.fia_slot.p8"))?;
        if out.p8_bytes() != bytes {
            return Err(ref218("data_contract.fia_due.fia_slot.noncanonical"));
        }
        Ok(out)
    }
}

impl Canonical for FiaSlot {
    fn to_value(&self) -> Value {
        obj([
            ("prev_cycle", self.prev_cycle.to_value()),
            ("prev_invyr", self.prev_invyr.to_value()),
            ("prev_subcycle", self.prev_subcycle.to_value()),
            ("slot", self.slot.to_value()),
            ("statecd", self.statecd.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "prev_cycle",
                "prev_invyr",
                "prev_subcycle",
                "slot",
                "statecd",
            ],
        )?;
        Ok(Self {
            slot: read(value, "slot")?,
            statecd: read(value, "statecd")?,
            prev_invyr: read(value, "prev_invyr")?,
            prev_cycle: read(value, "prev_cycle")?,
            prev_subcycle: read(value, "prev_subcycle")?,
        })
    }
}

/// §10.6 `OPEN-FCST-5` frozen rotation pin (`FMT-SNAP-1` blob, `B3D-WP-08-78`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FiaRotationPin {
    pub statecd: u8,
    pub target_y: u16,
    pub prev: (u16, u8, u8),
    pub target: (u8, u8),
    pub field_day_lo: ForestTime,
    pub frame: SnapshotId,
    pub evidence: Vec<DocRef>,
}

impl FiaRotationPin {
    /// Encode to canonical P-8 JSON bytes.
    pub fn p8_bytes(&self) -> Vec<u8> {
        canonical::to_bytes(self).expect("FiaRotationPin P-8 encoding is infallible")
    }

    /// Strict canonical P-8 decoder refusing any non-canonical byte or schema mismatch with `218`.
    pub fn from_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        let out: Self = canonical::from_bytes(bytes)
            .map_err(|_| ref218("data_contract.fia_due.fia_rotation_pin.p8"))?;
        if out.p8_bytes() != bytes {
            return Err(ref218(
                "data_contract.fia_due.fia_rotation_pin.noncanonical",
            ));
        }
        Ok(out)
    }
}

impl Canonical for FiaRotationPin {
    fn to_value(&self) -> Value {
        let prev = Value::Array(vec![
            self.prev.0.to_value(),
            self.prev.1.to_value(),
            self.prev.2.to_value(),
        ]);
        let target = Value::Array(vec![self.target.0.to_value(), self.target.1.to_value()]);
        obj([
            ("evidence", self.evidence.to_value()),
            ("field_day_lo", self.field_day_lo.to_value()),
            ("frame", self.frame.to_value()),
            ("prev", prev),
            ("statecd", self.statecd.to_value()),
            ("target", target),
            ("target_y", self.target_y.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "evidence",
                "field_day_lo",
                "frame",
                "prev",
                "statecd",
                "target",
                "target_y",
            ],
        )?;
        let prev_arr = value
            .get("prev")
            .and_then(Value::as_array)
            .filter(|a| a.len() == 3)
            .ok_or_else(|| Error::new(0, "FiaRotationPin.prev must be a 3-element array"))?;
        let target_arr = value
            .get("target")
            .and_then(Value::as_array)
            .filter(|a| a.len() == 2)
            .ok_or_else(|| Error::new(0, "FiaRotationPin.target must be a 2-element array"))?;
        Ok(Self {
            statecd: read(value, "statecd")?,
            target_y: read(value, "target_y")?,
            prev: (
                u16::from_value(&prev_arr[0])?,
                u8::from_value(&prev_arr[1])?,
                u8::from_value(&prev_arr[2])?,
            ),
            target: (
                u8::from_value(&target_arr[0])?,
                u8::from_value(&target_arr[1])?,
            ),
            field_day_lo: read(value, "field_day_lo")?,
            frame: read(value, "frame")?,
            evidence: read(value, "evidence")?,
        })
    }
}

/// §10.6 first-publication FIA slot outcome row (`FMT-SNAP-1` outcome blob row, `B3D-WP-08-78`).
///
/// Derived `Ord` orders rows ascending by raw `slot` bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FiaSlotOutcome {
    pub slot: Digest32,
    pub status: Option<u8>,
    pub measured: Option<ForestTime>,
    pub ambiguous: bool,
    pub duplicate: bool,
}

impl FiaSlotOutcome {
    /// Encode to canonical P-8 JSON bytes (`ambiguous, duplicate, measured, slot, status`).
    pub fn p8_bytes(&self) -> Vec<u8> {
        canonical::to_bytes(self).expect("FiaSlotOutcome P-8 encoding is infallible")
    }

    /// Strict canonical P-8 decoder refusing any non-canonical byte or schema mismatch with `218`.
    pub fn from_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        let out: Self = canonical::from_bytes(bytes)
            .map_err(|_| ref218("data_contract.fia_due.fia_slot_outcome.p8"))?;
        if out.p8_bytes() != bytes {
            return Err(ref218(
                "data_contract.fia_due.fia_slot_outcome.noncanonical",
            ));
        }
        Ok(out)
    }
}

impl Canonical for FiaSlotOutcome {
    fn to_value(&self) -> Value {
        obj([
            ("ambiguous", self.ambiguous.to_value()),
            ("duplicate", self.duplicate.to_value()),
            ("measured", self.measured.to_value()),
            ("slot", self.slot.to_value()),
            ("status", self.status.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &["ambiguous", "duplicate", "measured", "slot", "status"],
        )?;
        Ok(Self {
            slot: read(value, "slot")?,
            status: read(value, "status")?,
            measured: read(value, "measured")?,
            ambiguous: read(value, "ambiguous")?,
            duplicate: read(value, "duplicate")?,
        })
    }
}

/// Encode a strictly slot-sorted, duplicate-free slice of [`FiaSlot`] rows to canonical P-8 bytes.
/// Refuses `218` if rows are unsorted or contain duplicate `slot` digests.
pub fn encode_fia_roster(rows: &[FiaSlot]) -> Result<Vec<u8>, Refusal> {
    for pair in rows.windows(2) {
        if pair[0].slot >= pair[1].slot {
            return Err(ref218("data_contract.fia_due.roster_order"));
        }
    }
    canonical::to_bytes(&rows.to_vec()).map_err(|_| ref218("data_contract.fia_due.roster_encode"))
}

/// Strictly decode a canonical P-8 array of [`FiaSlot`] rows, requiring ascending unique `slot`
/// bytes and byte-exact canonical P-8 framing (`218` on any violation).
pub fn decode_fia_roster(bytes: &[u8]) -> Result<Vec<FiaSlot>, Refusal> {
    let rows: Vec<FiaSlot> = canonical::from_bytes(bytes)
        .map_err(|_| ref218("data_contract.fia_due.roster_decode"))?;
    let reencoded = encode_fia_roster(&rows)?;
    if reencoded != bytes {
        return Err(ref218("data_contract.fia_due.roster_noncanonical"));
    }
    Ok(rows)
}

/// Encode a strictly slot-sorted, duplicate-free slice of [`FiaSlotOutcome`] rows to P-8 bytes.
/// Refuses `218` if rows are unsorted or contain duplicate `slot` digests.
pub fn encode_fia_outcomes(rows: &[FiaSlotOutcome]) -> Result<Vec<u8>, Refusal> {
    for pair in rows.windows(2) {
        if pair[0].slot >= pair[1].slot {
            return Err(ref218("data_contract.fia_due.outcome_order"));
        }
    }
    canonical::to_bytes(&rows.to_vec()).map_err(|_| ref218("data_contract.fia_due.outcome_encode"))
}

/// Strictly decode a canonical P-8 array of [`FiaSlotOutcome`] rows, requiring ascending unique
/// `slot` bytes and byte-exact canonical P-8 framing (`218` on any violation).
pub fn decode_fia_outcomes(bytes: &[u8]) -> Result<Vec<FiaSlotOutcome>, Refusal> {
    let rows: Vec<FiaSlotOutcome> = canonical::from_bytes(bytes)
        .map_err(|_| ref218("data_contract.fia_due.outcome_decode"))?;
    let reencoded = encode_fia_outcomes(&rows)?;
    if reencoded != bytes {
        return Err(ref218("data_contract.fia_due.outcome_noncanonical"));
    }
    Ok(rows)
}
