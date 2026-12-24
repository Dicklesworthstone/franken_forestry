//! §10.6 `SequentialPit` calibration monitor over frozen resolution order (`BD-275`,
//! `B3D-WP-08-01`, `B3D-WP-08-06`, `B3D-WP-08-21`, `B3D-WP-08-22`, `B3D-WP-08-28`,
//! `B3D-WP-08-31`, `B3D-WP-08-84`).
//!
//! Pure K4 kernel: `std`, `fforest_core`, and `crate::monitors` only. Zero `fforest_ledger`,
//! zero clocks, zero `std::{fs, net, env}` outside `#[cfg(test)]` (INV-CX-1).
//!
//! For each resolved slot in a frozen `UpdateUnit`, computes the randomized PIT:
//!   `u = F(y-) + V * (F(y) - F(y-))`
//! and advances two `BlockPair` e-processes over the unit's due roster:
//! - `loc` at `m = 1/2` on `u` (down arm at `1/2` on `1 - u`),
//! - `disp` at `m = 1/3` on `4(u - 1/2)^2` (down arm at `2/3` on `1 - 4(u - 1/2)^2`).
//!
//! Unresolved slots (`Missing`, `Void`, `Redacted`) remain in the frozen denominator `W` and
//! contribute `0` to BOTH complemented arms (worst-value missingness, B3D-WP-08-22).
//! Either pair reaching `2/alpha` (`200` at `alpha = 1/100`) alarms.
//!
//! Marginal uniformity alone (e.g., repeated PITs or shared quarter shocks) yields only a
//! `Diagnostic` path; certification requires a reviewed `ConditionalMoments` `FMT-NULL-1`
//! contract documenting conditional means `<= 1/2` (`loc`) and `<= 1/3` (`disp`).
//! Real-lane alarm latency remains labelled `HYPOTHESIS` until `GATE-CAL-01` records it.

use super::drift::DriftMonitor;
use super::forestry::{
    BlockPair, MonitorError, MonitorKind, MonitorStep, NullBasis, NullContract, PairwiseRace,
    PathValidity, ProofAdmission,
};
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::ids::{Digest32, LaneId, QuestionId, SnapshotId, Url};
use fforest_core::lift::det;
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::time::ForestTime;
use fforest_core::units::Ratio;

/// BLAKE3 derive_key context for deterministic fixture Philox streams (B3D-WP-08-28).
pub const PHILOX_FIXTURE_CONTEXT: &str = "FFOREST-PHILOX-1/fixture";

/// Stream label for `SequentialPit` fixture `V` draws (B3D-WP-08-28).
pub const SEQPIT_STREAM_TAG: &str = "seqpit-v";

/// Exact §10.6 frozen `UpdateUnit` (ordinal, cut, ordered distinct snapshot refs).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateUnit {
    pub ordinal: u32,
    pub cut: ForestTime,
    pub snapshots: Vec<SnapshotId>,
}

impl UpdateUnit {
    /// Verify snapshot refs are distinct and ordered by `(published_lo, raw SnapshotId)` when
    /// availability bounds are supplied alongside each snapshot ref.
    pub fn verify_snapshot_order(
        &self,
        published_lo: &[(SnapshotId, ForestTime)],
    ) -> Result<(), MonitorError> {
        if published_lo.len() != self.snapshots.len() {
            return Err(MonitorError::InvalidInput(
                "snapshot availability metadata count differs from UpdateUnit.snapshots",
            ));
        }
        for (idx, (snap_ref, (meta_id, _))) in
            self.snapshots.iter().zip(published_lo.iter()).enumerate()
        {
            if snap_ref != meta_id {
                return Err(MonitorError::InvalidInput(
                    "snapshot metadata id mismatch against UpdateUnit.snapshots",
                ));
            }
            if idx > 0 {
                let prev = &published_lo[idx - 1];
                let cur = &published_lo[idx];
                // Must be strictly ascending in (published.lo, raw SnapshotId).
                if (prev.1, prev.0) >= (cur.1, cur.0) {
                    return Err(MonitorError::InvalidInput(
                        "UpdateUnit snapshots are unsorted or duplicated under (availability lo, raw SnapshotId)",
                    ));
                }
            }
        }
        Ok(())
    }
}

impl Canonical for UpdateUnit {
    fn to_value(&self) -> Value {
        obj([
            ("cut", self.cut.to_value()),
            ("ordinal", self.ordinal.to_value()),
            ("snapshots", self.snapshots.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["cut", "ordinal", "snapshots"])?;
        Ok(Self {
            ordinal: u32::from_value(value.get("ordinal").expect("checked"))?,
            cut: ForestTime::from_value(value.get("cut").expect("checked"))?,
            snapshots: Vec::<SnapshotId>::from_value(value.get("snapshots").expect("checked"))?,
        })
    }
}

/// Exact §10.6 frozen `ResolutionOrder`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolutionOrder {
    pub lane: LaneId,
    pub units: Vec<UpdateUnit>,
}

impl ResolutionOrder {
    /// Verify ordinals are dense zero-based (`0..len`) and cuts are non-decreasing.
    pub fn validate(&self) -> Result<(), MonitorError> {
        for (idx, unit) in self.units.iter().enumerate() {
            if unit.ordinal as usize != idx {
                return Err(MonitorError::Ordinal {
                    expected: idx as u32,
                    found: unit.ordinal,
                });
            }
            if idx > 0 && unit.cut < self.units[idx - 1].cut {
                return Err(MonitorError::InvalidInput(
                    "ResolutionOrder cuts must be non-decreasing",
                ));
            }
        }
        Ok(())
    }
}

impl Canonical for ResolutionOrder {
    fn to_value(&self) -> Value {
        obj([
            ("lane", self.lane.to_value()),
            ("units", self.units.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["lane", "units"])?;
        Ok(Self {
            lane: LaneId::from_value(value.get("lane").expect("checked"))?,
            units: Vec::<UpdateUnit>::from_value(value.get("units").expect("checked"))?,
        })
    }
}

/// Observation for one due slot in a `SequentialPit` update unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PitObs {
    /// Resolved outcome with CDF left-limit `F(y-)` and right-continuous `F(y)` from BD-273.
    Resolved { f_minus: f64, f_at: f64 },
    /// `Missing`, `Void`, or `Redacted`: contributes `0` to both complemented arms while
    /// remaining in the frozen due denominator `W` (B3D-WP-08-22, INV-FCST-3).
    Unresolved,
}

/// One due slot inside a `SequentialPit` update unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PitSlot {
    pub question: QuestionId,
    pub obs: PitObs,
}

/// Deterministic Philox stream parameters derived per B3D-WP-08-28.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixtureVParams {
    pub seed: u64,
    pub tile: u32,
    pub kernel: u32,
    pub draw0: [u32; 4],
    pub word0: u64,
}

/// Compute `FixtureVParams` per B3D-WP-08-28:
/// - `key_hash = derive_key("FFOREST-PHILOX-1/fixture")` over canonical P-8 `[question_hex, "seqpit-v"]`
/// - `seed` = bytes `0..8` LE, `tile` = bytes `8..12` LE, `kernel = 0`
/// - `draw0 = philox4x32_10([0, 0, tile, kernel], [seed as u32, (seed >> 32) as u32])`
/// - `word0 = (draw0[0] as u64) | ((draw0[1] as u64) << 32)`
pub fn fixture_v_params(question: &QuestionId) -> FixtureVParams {
    let payload = canonical::encode(&Value::Array(vec![
        question.to_value(),
        Value::str(SEQPIT_STREAM_TAG),
    ]))
    .expect("P-8 encoding of [question, tag] is infallible");
    let digest = Digest32::derive(PHILOX_FIXTURE_CONTEXT, &payload).0;
    let seed = u64::from_le_bytes([
        digest[0], digest[1], digest[2], digest[3], digest[4], digest[5], digest[6], digest[7],
    ]);
    let tile = u32::from_le_bytes([digest[8], digest[9], digest[10], digest[11]]);
    let kernel = 0u32;
    let draw0 = philox4x32_10([0, 0, tile, kernel], [seed as u32, (seed >> 32) as u32]);
    let word0 = u64::from(draw0[0]) | (u64::from(draw0[1]) << 32);
    FixtureVParams {
        seed,
        tile,
        kernel,
        draw0,
        word0,
    }
}

/// Deterministic fixture uniform `V = (out[0] + 0.5) / 2^32` keyed solely by `QuestionId`
/// (B3D-WP-08-28, B3D-WP-06a-11). Independent of slot arrival order and platform.
pub fn fixture_v(question: &QuestionId) -> f64 {
    let params = fixture_v_params(question);
    (f64::from(params.draw0[0]) + 0.5) / 4_294_967_296.0
}

/// Typed dimensionless inputs to randomized PIT `u = F(y-) + v * (F(y) - F(y-))` (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PitInput {
    pub f_minus: f64,
    pub f_at: f64,
    pub v: f64,
}

/// Typed dimensionless PIT sample `u in [0, 1]` (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PitValue(pub f64);

/// Typed parameters `(k, h)` for two-sided diagnostic CUSUM (`INV-UNIT-1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CusumParams {
    pub k: f64,
    pub h: f64,
}

/// Randomized PIT `u = F(y-) + v * (F(y) - F(y-))` (validated in `[0, 1]`).
pub fn pit_value(input: PitInput) -> Result<f64, MonitorError> {
    let PitInput { f_minus, f_at, v } = input;
    if !f_minus.is_finite() || !f_at.is_finite() || !v.is_finite() {
        return Err(MonitorError::InvalidInput("PIT inputs must be finite"));
    }
    if !(0.0..=1.0).contains(&f_minus)
        || !(0.0..=1.0).contains(&f_at)
        || f_minus > f_at
        || !(0.0..=1.0).contains(&v)
    {
        return Err(MonitorError::InvalidInput(
            "PIT requires 0 <= F(y-) <= F(y) <= 1 and 0 <= v <= 1",
        ));
    }
    Ok(f_minus + v * (f_at - f_minus))
}

/// Exact rational randomized PIT `F(y-) + v * (F(y) - F(y-))`.
pub fn pit_value_exact(f_minus: Ratio, f_at: Ratio, v: Ratio) -> Result<Ratio, MonitorError> {
    if f_minus < Ratio::ZERO
        || f_at > Ratio::ONE
        || f_minus > f_at
        || v < Ratio::ZERO
        || v > Ratio::ONE
    {
        return Err(MonitorError::InvalidInput(
            "exact PIT requires 0 <= F(y-) <= F(y) <= 1 and 0 <= v <= 1",
        ));
    }
    let jump = f_at
        .checked_sub(f_minus)
        .ok_or(MonitorError::ArithmeticOverflow)?;
    let offset = v.checked_mul(jump).ok_or(MonitorError::ArithmeticOverflow)?;
    f_minus
        .checked_add(offset)
        .ok_or(MonitorError::ArithmeticOverflow)
}

/// Order slots deterministically by raw 32-byte `QuestionId` byte order.
pub fn order_slots(slots: &mut [PitSlot]) {
    slots.sort_unstable_by_key(|slot| slot.question);
}

/// 10-equal-bin PIT histogram over `[0, 1]` (B3D-WP-08-21).
pub fn pit_histogram_10(pits: &[PitValue]) -> Result<[u32; 10], MonitorError> {
    let mut bins = [0u32; 10];
    for &PitValue(u) in pits {
        if !u.is_finite() || !(0.0..=1.0).contains(&u) {
            return Err(MonitorError::InvalidInput(
                "PIT histogram sample must lie in [0, 1]",
            ));
        }
        let idx = ((u * 10.0).floor() as usize).min(9);
        bins[idx] = bins[idx]
            .checked_add(1)
            .ok_or(MonitorError::ArithmeticOverflow)?;
    }
    Ok(bins)
}

/// §10.6 24-unit calibration alarm-level table (B3D-WP-08-84).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AlarmLevels {
    pub coverage: f64,
    pub seqpit: f64,
    pub cusum_k: f64,
    pub cusum_h: f64,
    pub cusum_basis: NullBasis,
}

/// Return §10.6 alarm levels for nominal `alpha` (`T = 24` units):
/// at `alpha = 1/100`: `coverage = 100.0`, `seqpit = 200.0` (`2/alpha`),
/// diagnostic two-sided `Cusum` `k = 0.5`, `h = 6.25`.
pub fn alarm_levels(alpha: Ratio) -> Result<AlarmLevels, MonitorError> {
    if alpha <= Ratio::ZERO || alpha >= Ratio::ONE {
        return Err(MonitorError::InvalidInput(
            "alarm_levels requires alpha strictly in (0, 1)",
        ));
    }
    let inv_alpha = (alpha.den() as f64) / (alpha.num() as f64);
    Ok(AlarmLevels {
        coverage: inv_alpha,
        seqpit: 2.0 * inv_alpha,
        cusum_k: 0.5,
        cusum_h: 6.25,
        cusum_basis: NullBasis::Diagnostic,
    })
}

/// Reference to a committed `GATE-CAL-01` gate record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateRecordRef {
    pub record_id: Digest32,
    pub measured_median_blocks: u32,
    pub world_family: Digest32,
}

/// Real-lane latency claim status (§10.6: `HYPOTHESIS` until `GATE-CAL-01` records it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClaimLabel {
    Hypothesis {
        note: String,
    },
    Measured {
        gate_record: Digest32,
        world_family: Digest32,
        median_blocks: u32,
    },
}

/// Label real-lane alarm latency: `HYPOTHESIS` ("until GATE-CAL-01 logs it") when `None`,
/// or sealed-world-family `Measured` when a `GATE-CAL-01` record reference is provided.
pub fn latency_label(gate_cal_01: Option<GateRecordRef>) -> ClaimLabel {
    match gate_cal_01 {
        None => ClaimLabel::Hypothesis {
            note: "HYPOTHESIS: real-lane alarm latency is unmeasured until GATE-CAL-01 logs it"
                .to_owned(),
        },
        Some(rec) => ClaimLabel::Measured {
            gate_record: rec.record_id,
            world_family: rec.world_family,
            median_blocks: rec.measured_median_blocks,
        },
    }
}

/// Two-sided diagnostic CUSUM on `z_b = sqrt(12 * m_b) * (u_bar_b - 0.5)` with `k = 0.5, h = 6.25`.
/// Always `NullBasis::Diagnostic`; skips units with zero resolved slots (B3D-WP-08-22).
#[derive(Clone, Debug)]
pub struct DiagnosticCusum {
    k: f64,
    h: f64,
    hi: f64,
    lo: f64,
    max_stat: f64,
    first_crossing: Option<u32>,
    next_ordinal: u32,
}

impl DiagnosticCusum {
    pub fn new(params: CusumParams) -> Result<Self, MonitorError> {
        let CusumParams { k, h } = params;
        if !k.is_finite() || !h.is_finite() || k <= 0.0 || h <= 0.0 {
            return Err(MonitorError::InvalidInput(
                "CUSUM requires positive finite k and h",
            ));
        }
        Ok(Self {
            k,
            h,
            hi: 0.0,
            lo: 0.0,
            max_stat: 0.0,
            first_crossing: None,
            next_ordinal: 0,
        })
    }

    pub fn default_calibration() -> Self {
        Self::new(CusumParams { k: 0.5, h: 6.25 }).expect("fixed valid CUSUM defaults")
    }

    pub const fn basis(&self) -> NullBasis {
        NullBasis::Diagnostic
    }

    pub const fn k(&self) -> f64 {
        self.k
    }

    pub const fn h(&self) -> f64 {
        self.h
    }

    pub const fn max_stat(&self) -> f64 {
        self.max_stat
    }

    pub const fn stat(&self) -> f64 {
        if self.hi >= self.lo { self.hi } else { self.lo }
    }

    pub const fn next_ordinal(&self) -> u32 {
        self.next_ordinal
    }

    pub const fn first_crossing(&self) -> Option<u32> {
        self.first_crossing
    }

    /// Advance one unit from resolved PITs `u_i in [0, 1]`. Skips when `resolved_pits.is_empty()`
    /// (B3D-WP-08-22) while still advancing the unit ordinal.
    pub fn advance(&mut self, ordinal: u32, resolved_pits: &[PitValue]) -> Result<f64, MonitorError> {
        if ordinal != self.next_ordinal {
            return Err(MonitorError::Ordinal {
                expected: self.next_ordinal,
                found: ordinal,
            });
        }
        self.next_ordinal = self
            .next_ordinal
            .checked_add(1)
            .ok_or(MonitorError::OrdinalExhausted)?;
        if resolved_pits.is_empty() {
            return Ok(self.hi.max(self.lo));
        }
        let m = resolved_pits.len() as f64;
        let mean_u = resolved_pits.iter().map(|p| p.0).sum::<f64>() / m;
        let z = det::sqrt(12.0 * m) * (mean_u - 0.5);
        self.hi = (self.hi + z - self.k).max(0.0);
        self.lo = (self.lo - z - self.k).max(0.0);
        let cur = self.hi.max(self.lo);
        if cur > self.max_stat {
            self.max_stat = cur;
        }
        if self.first_crossing.is_none() && cur >= self.h {
            self.first_crossing = Some(ordinal);
        }
        Ok(cur)
    }
}

/// Certification status of a `SequentialPit` monitor path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeqPitStatus {
    Diagnostic,
    Certifying,
}

/// Result of advancing `SequentialPit` over one frozen `UpdateUnit`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeqPitStep {
    pub ordinal: u32,
    pub due_slots: usize,
    pub resolved_slots: usize,
    pub unresolved_slots: usize,
    pub loc_x_up: f64,
    pub loc_x_down: f64,
    pub disp_x_up: f64,
    pub disp_x_down: f64,
    pub loc_log_e: f64,
    pub disp_log_e: f64,
    pub loc_e: f64,
    pub disp_e: f64,
    pub alarmed: bool,
    pub first_alarm: Option<u32>,
    pub status: SeqPitStatus,
    pub validity: PathValidity,
    pub loc_step: MonitorStep,
    pub disp_step: MonitorStep,
}

/// §10.6 `SequentialPit` monitor holding the frozen `ResolutionOrder` and both `BlockPair`s
/// (`loc` at `m = 1/2`, `disp` at `m = 1/3`, each alarming at `2/alpha = 200` for `alpha = 1/100`).
#[derive(Clone, Debug)]
pub struct SequentialPit {
    pub order: ResolutionOrder,
    pub loc: BlockPair,
    pub disp: BlockPair,
    threshold_e: Option<f64>,
    first_alarm: Option<u32>,
}

impl SequentialPit {
    /// Construct a `SequentialPit` monitor bound to a frozen `ResolutionOrder` and `NullContract`.
    /// Only a `NullBasis::ConditionalMoments` contract with `validity_review: Some(_)` AND
    /// `ProofAdmission::ReviewedConditionalMoments { contract }` yields `SeqPitStatus::Certifying`;
    /// marginal uniformity alone stays `Diagnostic`.
    pub fn new(
        order: ResolutionOrder,
        contract: NullContract,
        admission: ProofAdmission,
    ) -> Result<Self, MonitorError> {
        order.validate()?;
        let half = Ratio::new(1, 2).expect("1/2");
        let third = Ratio::new(1, 3).expect("1/3");
        let loc = BlockPair::new_for_kind(
            MonitorKind::SequentialPit,
            half,
            contract.clone(),
            admission,
            2.0,
        )?;
        let disp = BlockPair::new_for_kind(
            MonitorKind::SequentialPit,
            third,
            contract.clone(),
            admission,
            2.0,
        )?;
        let threshold_e = contract
            .alpha
            .map(|a| 2.0 * (a.den() as f64) / (a.num() as f64));
        Ok(Self {
            order,
            loc,
            disp,
            threshold_e,
            first_alarm: None,
        })
    }

    pub fn validity(&self) -> PathValidity {
        self.loc.validity()
    }

    pub fn status(&self) -> SeqPitStatus {
        match self.validity() {
            PathValidity::ProofBacked => SeqPitStatus::Certifying,
            PathValidity::Diagnostic => SeqPitStatus::Diagnostic,
        }
    }

    pub fn first_alarm(&self) -> Option<u32> {
        self.first_alarm
    }

    pub fn threshold_e(&self) -> Option<f64> {
        self.threshold_e
    }

    pub fn next_ordinal(&self) -> u32 {
        self.loc.next_ordinal()
    }

    pub fn max_log_e(&self) -> f64 {
        self.loc.log_e_value().max(self.disp.log_e_value())
    }

    /// Advance one frozen `UpdateUnit`, sorting slots by raw 32-byte `QuestionId` before
    /// computing randomized PITs and advancing `loc` and `disp`.
    pub fn advance(
        &mut self,
        unit: &UpdateUnit,
        slots: &[PitSlot],
        v: &mut dyn FnMut(&QuestionId) -> f64,
    ) -> Result<SeqPitStep, MonitorError> {
        if slots.is_empty() {
            return Err(MonitorError::InvalidInput(
                "UpdateUnit must contain at least one due slot",
            ));
        }
        // Check against frozen ResolutionOrder if this ordinal is registered there.
        if let Some(expected_unit) = self.order.units.get(unit.ordinal as usize)
            && expected_unit != unit
        {
            return Err(MonitorError::InvalidInput(
                "UpdateUnit differs from frozen ResolutionOrder",
            ));
        }

        // Order slots deterministically by raw 32-byte QuestionId and reject duplicates.
        let mut ordered = slots.to_vec();
        order_slots(&mut ordered);
        if ordered.windows(2).any(|w| w[0].question == w[1].question) {
            return Err(MonitorError::InvalidInput(
                "duplicate QuestionId in SequentialPit unit",
            ));
        }

        let due = ordered.len();
        let w = due as f64;
        let mut resolved = 0usize;
        let mut unresolved = 0usize;
        let mut loc_up_sum = 0.0_f64;
        let mut loc_down_sum = 0.0_f64;
        let mut disp_up_sum = 0.0_f64;
        let mut disp_down_sum = 0.0_f64;

        for slot in &ordered {
            match slot.obs {
                PitObs::Resolved { f_minus, f_at } => {
                    let draw = v(&slot.question);
                    let u = pit_value(PitInput {
                        f_minus,
                        f_at,
                        v: draw,
                    })?;
                    let diff = u - 0.5;
                    let d = (4.0 * diff * diff).clamp(0.0, 1.0);
                    loc_up_sum += u;
                    loc_down_sum += 1.0 - u;
                    disp_up_sum += d;
                    disp_down_sum += 1.0 - d;
                    resolved += 1;
                }
                PitObs::Unresolved => {
                    // Worst-value missingness: contributes 0 to BOTH complemented arms.
                    unresolved += 1;
                }
            }
        }

        let loc_x_up = loc_up_sum / w;
        let loc_x_down = loc_down_sum / w;
        let disp_x_up = disp_up_sum / w;
        let disp_x_down = disp_down_sum / w;

        // Validate ordinal before mutating either arm.
        if unit.ordinal != self.loc.next_ordinal() || unit.ordinal != self.disp.next_ordinal() {
            return Err(MonitorError::Ordinal {
                expected: self.loc.next_ordinal(),
                found: unit.ordinal,
            });
        }

        let mut next_loc = self.loc.clone();
        let mut next_disp = self.disp.clone();
        let (_, _, loc_step) = next_loc.advance_scalars(unit.ordinal, loc_x_up, loc_x_down)?;
        let (_, _, disp_step) = next_disp.advance_scalars(unit.ordinal, disp_x_up, disp_x_down)?;
        self.loc = next_loc;
        self.disp = next_disp;

        let loc_e = loc_step.e_value();
        let disp_e = disp_step.e_value();
        let alarmed = loc_step.first_crossing.is_some()
            || disp_step.first_crossing.is_some()
            || self
                .threshold_e
                .is_some_and(|thr| loc_e >= thr || disp_e >= thr);
        if self.first_alarm.is_none() && alarmed {
            self.first_alarm = Some(unit.ordinal);
        }

        Ok(SeqPitStep {
            ordinal: unit.ordinal,
            due_slots: due,
            resolved_slots: resolved,
            unresolved_slots: unresolved,
            loc_x_up,
            loc_x_down,
            disp_x_up,
            disp_x_down,
            loc_log_e: loc_step.log_e,
            disp_log_e: disp_step.log_e,
            loc_e,
            disp_e,
            alarmed,
            first_alarm: self.first_alarm,
            status: self.status(),
            validity: self.validity(),
            loc_step,
            disp_step,
        })
    }
}

/// Unified §10.6 `Monitor` enum wrapping the forestry monitor variants.
#[derive(Clone, Debug)]
pub enum Monitor {
    Coverage(Box<BlockPair>),
    Race(Box<PairwiseRace>),
    SequentialPit {
        order: ResolutionOrder,
        loc: Box<BlockPair>,
        disp: Box<BlockPair>,
    },
    Cusum(DiagnosticCusum),
    Drift(Box<DriftMonitor>),
}

impl Monitor {
    pub fn sequential_pit(
        order: ResolutionOrder,
        contract: NullContract,
        admission: ProofAdmission,
    ) -> Result<Self, MonitorError> {
        let sp = SequentialPit::new(order, contract, admission)?;
        Ok(Self::SequentialPit {
            order: sp.order,
            loc: Box::new(sp.loc),
            disp: Box::new(sp.disp),
        })
    }
}

/// Free-function wrapper advancing a `Monitor::SequentialPit` variant (matching §10.6 signature).
pub fn seqpit_advance(
    m: &mut Monitor,
    unit: &UpdateUnit,
    slots: &[PitSlot],
    v: &mut dyn FnMut(&QuestionId) -> f64,
) -> Result<SeqPitStep, MonitorError> {
    match m {
        Monitor::SequentialPit { order, loc, disp } => {
            let threshold_e = loc
                .contract()
                .alpha
                .map(|a| 2.0 * (a.den() as f64) / (a.num() as f64));
            let first_alarm = match (loc.first_crossing(), disp.first_crossing()) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (Some(a), None) => Some(a),
                (None, Some(b)) => Some(b),
                (None, None) => None,
            };
            let mut sp = SequentialPit {
                order: order.clone(),
                loc: (**loc).clone(),
                disp: (**disp).clone(),
                threshold_e,
                first_alarm,
            };
            let step = sp.advance(unit, slots, v)?;
            **loc = sp.loc;
            **disp = sp.disp;
            Ok(step)
        }
        _ => Err(MonitorError::WrongMonitor),
    }
}

/// Deterministic Philox Box-Muller standard normal pair using `philox4x32_10` and `det::ln`/`det::sqrt`.
pub(crate) fn philox_normal_pair(seed: u64, stream: u32, step: u64) -> (f64, f64) {
    let out = philox4x32_10(
        [step as u32, (step >> 32) as u32, stream, 0],
        [seed as u32, (seed >> 32) as u32],
    );
    let u1 = (f64::from(out[0]) + 0.5) / 4_294_967_296.0;
    let u2 = (f64::from(out[1]) + 0.5) / 4_294_967_296.0;
    let r = det::sqrt(-2.0 * det::ln(u1));
    let theta = 2.0 * core::f64::consts::PI * u2;
    (r * det::cos(theta), r * det::sin(theta))
}

/// Exact L-02 deterministic standard normal CDF using `det::erfc`.
pub(crate) fn normal_cdf(x: f64) -> f64 {
    0.5 * det::erfc(-x * core::f64::consts::FRAC_1_SQRT_2)
}

/// Pure fixture probe runner invoked by `examples/seqpit_probe.rs` and `e2e/wp08_seqpit.sh`.
pub fn run_seqpit_probe_fixture(fixture: &str) -> Result<String, String> {
    let levels = alarm_levels(Ratio::new(1, 100).expect("1/100")).map_err(|e| e.to_string())?;
    let latency = latency_label(None);
    let latency_str = match latency {
        ClaimLabel::Hypothesis { note } => note,
        ClaimLabel::Measured { .. } => "measured".to_owned(),
    };

    match fixture {
        "atoms" => {
            let u0 = pit_value(PitInput { f_minus: 0.25, f_at: 0.75, v: 0.0 })
                .map_err(|e| e.to_string())?;
            let u_half = pit_value(PitInput { f_minus: 0.25, f_at: 0.75, v: 0.5 })
                .map_err(|e| e.to_string())?;
            let u1 = pit_value(PitInput { f_minus: 0.25, f_at: 0.75, v: 1.0 })
                .map_err(|e| e.to_string())?;
            let q = QuestionId(Digest32([0x41; 32]));
            let v = fixture_v(&q);
            Ok(format!(
                "{{\"fixture\":\"atoms\",\"u0\":{u0:.6},\"u_half\":{u_half:.6},\"u1\":{u1:.6},\"fixture_v\":{v:.9},\"coverage_thr\":{},\"seqpit_thr\":{},\"cusum_k\":{},\"cusum_h\":{},\"latency\":\"{latency_str}\"}}",
                levels.coverage, levels.seqpit, levels.cusum_k, levels.cusum_h
            ))
        }
        "null24" => {
            let lane = LaneId::new("seqpit-null24").expect("lane");
            let units: Vec<UpdateUnit> = (0..24u32)
                .map(|o| UpdateUnit {
                    ordinal: o,
                    cut: ForestTime::from_micros(1_790_000_000_000_000 + i64::from(o) * 86_400_000_000),
                    snapshots: Vec::new(),
                })
                .collect();
            let order = ResolutionOrder {
                lane,
                units: units.clone(),
            };
            let contract = NullContract {
                monitor: MonitorKind::SequentialPit,
                basis: NullBasis::ConditionalMoments,
                order_and_scope: Digest32([0x11; 32]),
                filtration: Digest32([0x12; 32]),
                predictable_bets: Digest32([0x13; 32]),
                moment_or_exchangeability: Digest32([0x14; 32]),
                missingness: Digest32([0x15; 32]),
                randomization: Digest32([0x16; 32]),
                dependence: Digest32([0x17; 32]),
                validity_review: Some(fforest_core::snapshot::DocRef::ReferenceOnly {
                    sha256: fforest_core::ids::Sha256([0x18; 32]),
                    locator: Url::parse("urn:fforest:review:seqpit-null24").expect("url"),
                    licence: fforest_core::data_contract::LicenceTier::T1PublicDomain,
                }),
                alpha: Some(Ratio::new(1, 100).expect("1/100")),
            };
            let cd = contract.digest().map_err(|e| e.to_string())?;
            let mut sp = SequentialPit::new(
                order,
                contract,
                ProofAdmission::ReviewedConditionalMoments { contract: cd },
            )
            .map_err(|e| e.to_string())?;
            let mut last_loc_e = 1.0;
            let mut last_disp_e = 1.0;
            for (o, unit) in units.iter().enumerate() {
                let mut slots = Vec::with_capacity(12);
                for k in 0..6u64 {
                    let (z1, z2) = philox_normal_pair(20_261_127, 1, (o as u64) * 6 + k);
                    for (j, z) in [z1, z2].into_iter().enumerate() {
                        let u = normal_cdf(z);
                        let mut qbytes = [0u8; 32];
                        qbytes[0] = o as u8;
                        qbytes[1] = (k as usize * 2 + j) as u8;
                        slots.push(PitSlot {
                            question: QuestionId(Digest32(qbytes)),
                            obs: PitObs::Resolved {
                                f_minus: u,
                                f_at: u,
                            },
                        });
                    }
                }
                let step = sp
                    .advance(unit, &slots, &mut fixture_v)
                    .map_err(|e| e.to_string())?;
                last_loc_e = step.loc_e;
                last_disp_e = step.disp_e;
            }
            Ok(format!(
                "{{\"fixture\":\"null24\",\"units\":24,\"alarmed\":{},\"status\":\"Certifying\",\"loc_e\":{last_loc_e:.6},\"disp_e\":{last_disp_e:.6},\"seqpit_thr\":{}}}",
                sp.first_alarm().is_some(),
                levels.seqpit
            ))
        }
        "shift1sd" => {
            let lane = LaneId::new("seqpit-shift1sd").expect("lane");
            let units: Vec<UpdateUnit> = (0..80u32)
                .map(|o| UpdateUnit {
                    ordinal: o,
                    cut: ForestTime::from_micros(1_790_000_000_000_000 + i64::from(o) * 86_400_000_000),
                    snapshots: Vec::new(),
                })
                .collect();
            let order = ResolutionOrder {
                lane,
                units: units.clone(),
            };
            let contract = NullContract {
                monitor: MonitorKind::SequentialPit,
                basis: NullBasis::ConditionalMoments,
                order_and_scope: Digest32([0x21; 32]),
                filtration: Digest32([0x22; 32]),
                predictable_bets: Digest32([0x23; 32]),
                moment_or_exchangeability: Digest32([0x24; 32]),
                missingness: Digest32([0x25; 32]),
                randomization: Digest32([0x26; 32]),
                dependence: Digest32([0x27; 32]),
                validity_review: Some(fforest_core::snapshot::DocRef::ReferenceOnly {
                    sha256: fforest_core::ids::Sha256([0x28; 32]),
                    locator: Url::parse("urn:fforest:review:seqpit-shift1sd").expect("url"),
                    licence: fforest_core::data_contract::LicenceTier::T1PublicDomain,
                }),
                alpha: Some(Ratio::new(1, 100).expect("1/100")),
            };
            let cd = contract.digest().map_err(|e| e.to_string())?;
            let mut sp = SequentialPit::new(
                order,
                contract,
                ProofAdmission::ReviewedConditionalMoments { contract: cd },
            )
            .map_err(|e| e.to_string())?;
            for (o, unit) in units.iter().enumerate() {
                let mut slots = Vec::with_capacity(12);
                for k in 0..6u64 {
                    let (z1, z2) = philox_normal_pair(20_261_127, 2, (o as u64) * 6 + k);
                    for (j, z) in [z1, z2].into_iter().enumerate() {
                        let u = normal_cdf(z + 1.0);
                        let mut qbytes = [0u8; 32];
                        qbytes[0] = o as u8;
                        qbytes[1] = (k as usize * 2 + j) as u8;
                        slots.push(PitSlot {
                            question: QuestionId(Digest32(qbytes)),
                            obs: PitObs::Resolved {
                                f_minus: u,
                                f_at: u,
                            },
                        });
                    }
                }
                sp.advance(unit, &slots, &mut fixture_v)
                    .map_err(|e| e.to_string())?;
                if sp.first_alarm().is_some() {
                    break;
                }
            }
            let alarm_block = sp
                .first_alarm()
                .ok_or_else(|| "planted 1 SD shift failed to alarm".to_owned())?;
            Ok(format!(
                "{{\"fixture\":\"shift1sd\",\"alarmed\":true,\"first_alarm_ordinal\":{alarm_block},\"first_alarm_block\":{},\"seqpit_thr\":{}}}",
                alarm_block + 1,
                levels.seqpit
            ))
        }
        "repeated_diagnostic" => {
            let lane = LaneId::new("seqpit-repeated").expect("lane");
            let unit = UpdateUnit {
                ordinal: 0,
                cut: ForestTime::from_micros(1_790_000_000_000_000),
                snapshots: Vec::new(),
            };
            let order = ResolutionOrder {
                lane,
                units: vec![unit.clone()],
            };
            let contract = NullContract {
                monitor: MonitorKind::SequentialPit,
                basis: NullBasis::Diagnostic,
                order_and_scope: Digest32([0x31; 32]),
                filtration: Digest32([0x32; 32]),
                predictable_bets: Digest32([0x33; 32]),
                moment_or_exchangeability: Digest32([0x34; 32]),
                missingness: Digest32([0x35; 32]),
                randomization: Digest32([0x36; 32]),
                dependence: Digest32([0x37; 32]),
                validity_review: None,
                alpha: None,
            };
            let mut sp = SequentialPit::new(order, contract, ProofAdmission::DiagnosticOnly)
                .map_err(|e| e.to_string())?;
            let mut pits = Vec::with_capacity(20);
            let mut slots = Vec::with_capacity(20);
            for i in 0..10u8 {
                let u = (f64::from(i) + 0.5) / 10.0;
                for rep in 0..2u8 {
                    pits.push(PitValue(u));
                    let mut qbytes = [0u8; 32];
                    qbytes[0] = i;
                    qbytes[1] = rep;
                    slots.push(PitSlot {
                        question: QuestionId(Digest32(qbytes)),
                        obs: PitObs::Resolved {
                            f_minus: u,
                            f_at: u,
                        },
                    });
                }
            }
            let hist = pit_histogram_10(&pits).map_err(|e| e.to_string())?;
            let step = sp
                .advance(&unit, &slots, &mut fixture_v)
                .map_err(|e| e.to_string())?;
            Ok(format!(
                "{{\"fixture\":\"repeated_diagnostic\",\"status\":\"{:?}\",\"validity\":\"{:?}\",\"hist_10\":{:?},\"loc_x_up\":{:.6}}}",
                step.status, step.validity, hist, step.loc_x_up
            ))
        }
        other => Err(format!(
            "unknown seqpit_probe fixture `{other}` (expected atoms|null24|shift1sd|repeated_diagnostic)"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monitors::eproc::BettingEProcess;
    use fforest_core::data_contract::LicenceTier;
    use fforest_core::ids::Sha256;
    use fforest_core::snapshot::DocRef;

    fn certifying_contract(tag: u8) -> NullContract {
        NullContract {
            monitor: MonitorKind::SequentialPit,
            basis: NullBasis::ConditionalMoments,
            order_and_scope: Digest32([tag; 32]),
            filtration: Digest32([tag.wrapping_add(1); 32]),
            predictable_bets: Digest32([tag.wrapping_add(2); 32]),
            moment_or_exchangeability: Digest32([tag.wrapping_add(3); 32]),
            missingness: Digest32([tag.wrapping_add(4); 32]),
            randomization: Digest32([tag.wrapping_add(5); 32]),
            dependence: Digest32([tag.wrapping_add(6); 32]),
            validity_review: Some(DocRef::ReferenceOnly {
                sha256: Sha256([tag.wrapping_add(7); 32]),
                locator: Url::parse(&format!("urn:fforest:review:seqpit:{tag}")).expect("url"),
                licence: LicenceTier::T1PublicDomain,
            }),
            alpha: Some(Ratio::new(1, 100).expect("1/100")),
        }
    }

    fn diagnostic_contract(tag: u8) -> NullContract {
        NullContract {
            monitor: MonitorKind::SequentialPit,
            basis: NullBasis::Diagnostic,
            order_and_scope: Digest32([tag; 32]),
            filtration: Digest32([tag.wrapping_add(1); 32]),
            predictable_bets: Digest32([tag.wrapping_add(2); 32]),
            moment_or_exchangeability: Digest32([tag.wrapping_add(3); 32]),
            missingness: Digest32([tag.wrapping_add(4); 32]),
            randomization: Digest32([tag.wrapping_add(5); 32]),
            dependence: Digest32([tag.wrapping_add(6); 32]),
            validity_review: None,
            alpha: None,
        }
    }

    fn sample_order(n: u32) -> ResolutionOrder {
        ResolutionOrder {
            lane: LaneId::new("seqpit-test").expect("lane"),
            units: (0..n)
                .map(|o| UpdateUnit {
                    ordinal: o,
                    cut: ForestTime::from_micros(
                        1_790_000_000_000_000 + i64::from(o) * 86_400_000_000,
                    ),
                    snapshots: Vec::new(),
                })
                .collect(),
        }
    }

    #[test]
    fn pit_randomized_atoms() {
        // Discrete atoms {0: 1/4, 1: 1/2, 2: 1/4} at y = 1: F(1-) = 1/4, F(1) = 3/4.
        assert_eq!(pit_value(PitInput { f_minus: 0.25, f_at: 0.75, v: 0.0 }).unwrap(), 0.25);
        assert_eq!(pit_value(PitInput { f_minus: 0.25, f_at: 0.75, v: 0.5 }).unwrap(), 0.5);
        assert_eq!(pit_value(PitInput { f_minus: 0.25, f_at: 0.75, v: 1.0 }).unwrap(), 0.75);
        assert_eq!(
            pit_value_exact(
                Ratio::new(1, 4).unwrap(),
                Ratio::new(3, 4).unwrap(),
                Ratio::new(1, 2).unwrap()
            )
            .unwrap(),
            Ratio::new(1, 2).unwrap()
        );
        // Continuous law: F(y-) = F(y) = 0.37 gives 0.37 for every v in [0, 1].
        for v in [0.0, 0.17, 0.5, 0.99, 1.0] {
            assert_eq!(pit_value(PitInput { f_minus: 0.37, f_at: 0.37, v }).unwrap(), 0.37);
        }
    }

    #[test]
    fn pit_moments_exact_under_correct_law() {
        // Under atoms {0: 1/4, 1: 1/2, 2: 1/4} with independent uniform V ~ U[0, 1]:
        // Segment intervals are [0, 1/4], [1/4, 3/4], [3/4, 1] with probabilities 1/4, 1/2, 1/4.
        // Exact E[u] = sum_k p_k * (a_k + b_k)/2
        // Exact E[4(u - 1/2)^2] = sum_k p_k * 4 * ((b_k - 1/2)^3 - (a_k - 1/2)^3) / (3 * (b_k - a_k))
        let segs = [
            (
                Ratio::new(1, 4).unwrap(),
                Ratio::ZERO,
                Ratio::new(1, 4).unwrap(),
            ),
            (
                Ratio::new(1, 2).unwrap(),
                Ratio::new(1, 4).unwrap(),
                Ratio::new(3, 4).unwrap(),
            ),
            (
                Ratio::new(1, 4).unwrap(),
                Ratio::new(3, 4).unwrap(),
                Ratio::ONE,
            ),
        ];
        let half = Ratio::new(1, 2).unwrap();
        let three = Ratio::new(3, 1).unwrap();
        let four = Ratio::new(4, 1).unwrap();

        let mut e_u = Ratio::ZERO;
        let mut e_disp = Ratio::ZERO;
        for (p, a, b) in segs {
            let mid = a.checked_add(b).unwrap().checked_mul(half).unwrap();
            e_u = e_u.checked_add(p.checked_mul(mid).unwrap()).unwrap();

            let da = a.checked_sub(half).unwrap();
            let db = b.checked_sub(half).unwrap();
            let da3 = da.checked_mul(da).unwrap().checked_mul(da).unwrap();
            let db3 = db.checked_mul(db).unwrap().checked_mul(db).unwrap();
            let width = b.checked_sub(a).unwrap();
            let seg_disp = four
                .checked_mul(db3.checked_sub(da3).unwrap())
                .unwrap()
                .checked_div(three.checked_mul(width).unwrap())
                .unwrap();
            e_disp = e_disp.checked_add(p.checked_mul(seg_disp).unwrap()).unwrap();
        }
        assert_eq!(e_u, Ratio::new(1, 2).unwrap());
        assert_eq!(e_disp, Ratio::new(1, 3).unwrap());
    }

    #[test]
    fn fixture_v_keyed_by_question_id() {
        let q1 = QuestionId(Digest32([0xAA; 32]));
        let q2 = QuestionId(Digest32([0xAB; 32]));
        let v1_a = fixture_v(&q1);
        let v1_b = fixture_v(&q1);
        let v2 = fixture_v(&q2);
        assert_eq!(v1_a.to_bits(), v1_b.to_bits());
        assert_ne!(v1_a.to_bits(), v2.to_bits());
        assert!(v1_a > 0.0 && v1_a < 1.0);
        assert!(v2 > 0.0 && v2 < 1.0);
    }

    #[test]
    fn fixture_v_stream_layout() {
        // Explicit B3D-WP-08-28 layout check against independent derive_key + philox4x32_10.
        let q = QuestionId(Digest32([0x07; 32]));
        let p = fixture_v_params(&q);

        let raw_arr = format!("[\"{}\",\"seqpit-v\"]", q.0.to_hex());
        let h = Digest32::derive("FFOREST-PHILOX-1/fixture", raw_arr.as_bytes()).0;
        let expected_seed = u64::from_le_bytes(h[0..8].try_into().unwrap());
        let expected_tile = u32::from_le_bytes(h[8..12].try_into().unwrap());
        let expected_draw = philox4x32_10(
            [0, 0, expected_tile, 0],
            [expected_seed as u32, (expected_seed >> 32) as u32],
        );
        let expected_v = (f64::from(expected_draw[0]) + 0.5) / 4_294_967_296.0;

        assert_eq!(p.seed, expected_seed);
        assert_eq!(p.tile, expected_tile);
        assert_eq!(p.kernel, 0);
        assert_eq!(p.draw0, expected_draw);
        assert_eq!(
            p.word0,
            u64::from(expected_draw[0]) | (u64::from(expected_draw[1]) << 32)
        );
        assert_eq!(fixture_v(&q).to_bits(), expected_v.to_bits());
    }

    #[test]
    fn order_cut_then_raw_question_id() {
        let s1 = SnapshotId(Digest32([0x01; 32]));
        let s2 = SnapshotId(Digest32([0x02; 32]));
        let t1 = ForestTime::from_micros(1_790_000_000_000_000);
        let t2 = ForestTime::from_micros(1_790_000_000_000_100);
        let unit_ok = UpdateUnit {
            ordinal: 0,
            cut: t2,
            snapshots: vec![s1, s2],
        };
        assert!(unit_ok.verify_snapshot_order(&[(s1, t1), (s2, t2)]).is_ok());
        // Unsorted availability lo refused.
        assert!(unit_ok.verify_snapshot_order(&[(s1, t2), (s2, t1)]).is_err());
        // Equal availability lo with descending SnapshotId refused.
        let unit_bad_tie = UpdateUnit {
            ordinal: 0,
            cut: t2,
            snapshots: vec![s2, s1],
        };
        assert!(
            unit_bad_tie
                .verify_snapshot_order(&[(s2, t1), (s1, t1)])
                .is_err()
        );

        // Shuffling slot input order within a unit produces bit-identical path steps.
        let order = ResolutionOrder {
            lane: LaneId::new("order-check").unwrap(),
            units: vec![unit_ok.clone()],
        };
        let c = certifying_contract(0x40);
        let cd = c.digest().unwrap();
        let adm = ProofAdmission::ReviewedConditionalMoments { contract: cd };
        let mut sp_a = SequentialPit::new(order.clone(), c.clone(), adm).unwrap();
        let mut sp_b = SequentialPit::new(order, c, adm).unwrap();

        let qa = QuestionId(Digest32([0x01; 32]));
        let qb = QuestionId(Digest32([0x02; 32]));
        let qc = QuestionId(Digest32([0x03; 32]));
        let slots_a = vec![
            PitSlot {
                question: qa,
                obs: PitObs::Resolved {
                    f_minus: 0.1,
                    f_at: 0.4,
                },
            },
            PitSlot {
                question: qb,
                obs: PitObs::Resolved {
                    f_minus: 0.5,
                    f_at: 0.8,
                },
            },
            PitSlot {
                question: qc,
                obs: PitObs::Unresolved,
            },
        ];
        let slots_b = vec![slots_a[2], slots_a[0], slots_a[1]];
        let step_a = sp_a.advance(&unit_ok, &slots_a, &mut fixture_v).unwrap();
        let step_b = sp_b.advance(&unit_ok, &slots_b, &mut fixture_v).unwrap();
        assert_eq!(step_a.loc_log_e.to_bits(), step_b.loc_log_e.to_bits());
        assert_eq!(step_a.disp_log_e.to_bits(), step_b.disp_log_e.to_bits());
    }

    #[test]
    fn loc_disp_use_block_pair_rules() {
        // Pinned §10.6 KAT: u = (0.9, 0.9, unresolved)
        // loc: x_up = 1.8/3, x_down = 0.2/3
        // disp: v = (4*(0.4)^2, 4*(0.4)^2) = (0.64, 0.64), x_up = 1.28/3, x_down = 0.72/3
        let order = sample_order(2);
        let c = certifying_contract(0x50);
        let cd = c.digest().unwrap();
        let mut sp = SequentialPit::new(
            order.clone(),
            c,
            ProofAdmission::ReviewedConditionalMoments { contract: cd },
        )
        .unwrap();

        let slots = vec![
            PitSlot {
                question: QuestionId(Digest32([1; 32])),
                obs: PitObs::Resolved {
                    f_minus: 0.9,
                    f_at: 0.9,
                },
            },
            PitSlot {
                question: QuestionId(Digest32([2; 32])),
                obs: PitObs::Resolved {
                    f_minus: 0.9,
                    f_at: 0.9,
                },
            },
            PitSlot {
                question: QuestionId(Digest32([3; 32])),
                obs: PitObs::Unresolved,
            },
        ];
        let step = sp
            .advance(&order.units[0], &slots, &mut |_| 0.5)
            .expect("unit 0");
        assert!((step.loc_x_up - 1.8 / 3.0).abs() < 1e-12);
        assert!((step.loc_x_down - 0.2 / 3.0).abs() < 1e-12);
        assert!((step.disp_x_up - 1.28 / 3.0).abs() < 1e-12);
        assert!((step.disp_x_down - 0.72 / 3.0).abs() < 1e-12);
        assert_eq!(sp.loc.mean(), Ratio::new(1, 2).unwrap());
        assert_eq!(sp.disp.mean(), Ratio::new(1, 3).unwrap());

        // All-unresolved unit advances both pairs at (0, 0) (B3D-WP-08-22).
        let all_unres = vec![
            PitSlot {
                question: QuestionId(Digest32([4; 32])),
                obs: PitObs::Unresolved,
            },
            PitSlot {
                question: QuestionId(Digest32([5; 32])),
                obs: PitObs::Unresolved,
            },
        ];
        let step1 = sp
            .advance(&order.units[1], &all_unres, &mut |_| 0.5)
            .expect("unit 1");
        assert_eq!(step1.loc_x_up, 0.0);
        assert_eq!(step1.loc_x_down, 0.0);
        assert_eq!(step1.disp_x_up, 0.0);
        assert_eq!(step1.disp_x_down, 0.0);
        assert_eq!(step1.resolved_slots, 0);
        assert_eq!(step1.unresolved_slots, 2);
    }

    #[test]
    fn alarm_at_200_either_pair() {
        // 1. Location alarm (u = 0.95 -> loc crosses 200; disp stays well below).
        let order = sample_order(40);
        let c = certifying_contract(0x60);
        let cd = c.digest().unwrap();
        let adm = ProofAdmission::ReviewedConditionalMoments { contract: cd };
        let mut sp_loc = SequentialPit::new(order.clone(), c.clone(), adm).unwrap();
        let mut loc_crossed = false;
        for u in &order.units {
            let slots = vec![PitSlot {
                question: QuestionId(Digest32([1; 32])),
                obs: PitObs::Resolved {
                    f_minus: 0.92,
                    f_at: 0.92,
                },
            }];
            let step = sp_loc.advance(u, &slots, &mut |_| 0.5).unwrap();
            if !loc_crossed && step.loc_e < 200.0 && step.disp_e < 200.0 {
                assert!(!step.alarmed);
            }
            if step.loc_e >= 200.0 {
                assert!(step.alarmed);
                loc_crossed = true;
                break;
            }
        }
        assert!(loc_crossed, "loc pair must cross 200");

        // 2. Dispersion alarm with symmetric PITs (u = 0.02 and 0.98 -> loc mean = 0.5,
        //    disp mean = 4*(0.48)^2 = 0.9216 >> 1/3 -> disp crosses 200 while loc stays near 1!).
        let mut sp_disp = SequentialPit::new(order.clone(), c, adm).unwrap();
        let mut disp_crossed = false;
        for u in &order.units {
            let slots = vec![
                PitSlot {
                    question: QuestionId(Digest32([1; 32])),
                    obs: PitObs::Resolved {
                        f_minus: 0.02,
                        f_at: 0.02,
                    },
                },
                PitSlot {
                    question: QuestionId(Digest32([2; 32])),
                    obs: PitObs::Resolved {
                        f_minus: 0.98,
                        f_at: 0.98,
                    },
                },
            ];
            let step = sp_disp.advance(u, &slots, &mut |_| 0.5).unwrap();
            assert!(step.loc_e < 2.0, "symmetric dispersion shift keeps loc near 1");
            if step.disp_e >= 200.0 {
                assert!(step.alarmed);
                disp_crossed = true;
                break;
            } else {
                assert!(!step.alarmed, "must not alarm below 200 (199.9 stays quiet)");
            }
        }
        assert!(disp_crossed, "disp pair must cross 200 independently of loc");
    }

    #[test]
    fn alarm_levels_24_units() {
        let lvl = alarm_levels(Ratio::new(1, 100).unwrap()).unwrap();
        assert_eq!(lvl.coverage, 100.0);
        assert_eq!(lvl.seqpit, 200.0);
        assert_eq!(lvl.cusum_k, 0.5);
        assert_eq!(lvl.cusum_h, 6.25);
        assert_eq!(lvl.cusum_basis, NullBasis::Diagnostic);
        let cusum = DiagnosticCusum::default_calibration();
        assert_eq!(cusum.basis(), NullBasis::Diagnostic);
    }

    #[test]
    fn uniform_marginal_repeated_pit_diagnostic() {
        // Repeated PIT stream: each of 10 bins appears twice -> flat 10-bin histogram [2; 10].
        let mut pits = Vec::new();
        for i in 0..10 {
            let u = (f64::from(i) + 0.5) / 10.0;
            pits.push(PitValue(u));
            pits.push(PitValue(u));
        }
        assert_eq!(pit_histogram_10(&pits).unwrap(), [2; 10]);

        // Without a ConditionalMoments review, monitor stays Diagnostic.
        let order = sample_order(1);
        let c = diagnostic_contract(0x70);
        let mut sp = SequentialPit::new(order.clone(), c, ProofAdmission::DiagnosticOnly).unwrap();
        assert_eq!(sp.validity(), PathValidity::Diagnostic);
        assert_eq!(sp.status(), SeqPitStatus::Diagnostic);
        let slots = vec![
            PitSlot {
                question: QuestionId(Digest32([1; 32])),
                obs: PitObs::Resolved {
                    f_minus: 0.75,
                    f_at: 0.75,
                },
            },
            PitSlot {
                question: QuestionId(Digest32([2; 32])),
                obs: PitObs::Resolved {
                    f_minus: 0.75,
                    f_at: 0.75,
                },
            },
        ];
        let step = sp.advance(&order.units[0], &slots, &mut |_| 0.5).unwrap();
        assert_eq!(step.validity, PathValidity::Diagnostic);
        assert!((step.loc_x_up - 0.75).abs() < 1e-12);
    }

    #[test]
    fn shared_shock_diagnostic() {
        // ADR-FCST-04 / r6 M02: two identical factors equal to 0 or 2 w.p. 1/2 each have mean 1,
        // yet their product has E[F1 * F2] = 0.5*0 + 0.5*4 = 2 > 1.
        let e_prod = Ratio::new(1, 2)
            .unwrap()
            .checked_mul(Ratio::new(4, 1).unwrap())
            .unwrap();
        assert_eq!(e_prod, Ratio::new(2, 1).unwrap());

        // Attempting ReviewedConditionalMoments on a contract without validity_review refuses!
        let mut unreviewed = certifying_contract(0x80);
        unreviewed.validity_review = None;
        let cd = unreviewed.digest().unwrap();
        let err = SequentialPit::new(
            sample_order(1),
            unreviewed.clone(),
            ProofAdmission::ReviewedConditionalMoments { contract: cd },
        )
        .unwrap_err();
        assert_eq!(err, MonitorError::MissingReview);

        // DiagnosticOnly stays Diagnostic and never certifies.
        let sp = SequentialPit::new(sample_order(1), unreviewed, ProofAdmission::DiagnosticOnly)
            .unwrap();
        assert_eq!(sp.validity(), PathValidity::Diagnostic);
        assert_eq!(sp.status(), SeqPitStatus::Diagnostic);
    }

    #[test]
    fn documented_moments_certify() {
        let c = certifying_contract(0x90);
        let cd = c.digest().unwrap();
        let mut mon = Monitor::sequential_pit(
            sample_order(1),
            c,
            ProofAdmission::ReviewedConditionalMoments { contract: cd },
        )
        .unwrap();
        let unit = sample_order(1).units[0].clone();
        let slots = vec![PitSlot {
            question: QuestionId(Digest32([9; 32])),
            obs: PitObs::Resolved {
                f_minus: 0.5,
                f_at: 0.5,
            },
        }];
        let step = seqpit_advance(&mut mon, &unit, &slots, &mut fixture_v).unwrap();
        assert_eq!(step.status, SeqPitStatus::Certifying);
        assert_eq!(step.validity, PathValidity::ProofBacked);
    }

    #[test]
    fn latency_hypothesis_until_gate_cal_01() {
        let hyp = latency_label(None);
        match hyp {
            ClaimLabel::Hypothesis { note } => {
                assert!(note.contains("HYPOTHESIS"));
                assert!(note.contains("until GATE-CAL-01 logs it"));
            }
            ClaimLabel::Measured { .. } => panic!("must remain HYPOTHESIS without GATE-CAL-01"),
        }
        let rec = GateRecordRef {
            record_id: Digest32([0xCA; 32]),
            measured_median_blocks: 31,
            world_family: Digest32([0xFB; 32]),
        };
        let meas = latency_label(Some(rec.clone()));
        assert_eq!(
            meas,
            ClaimLabel::Measured {
                gate_record: rec.record_id,
                world_family: rec.world_family,
                median_blocks: 31,
            }
        );
    }

    /// Heavy Philox port of `planning/repro/cal_gates.py` checking B3D-WP-08-31 bands:
    /// - null alarms <= 10 of 4,000 over 24 blocks,
    /// - median delays within +-3 blocks of 49 (0.5 SD), 28 (1 SD), 65 (0.7x SD),
    /// - CUSUM 1% threshold within [6.0, 6.5].
    #[test]
    #[ignore]
    fn cal_gates_philox_port_bands() {
        fn pit_run_philox(
            seed: u64,
            stream: u32,
            blocks: usize,
            m: usize,
            shift: f64,
            sd_ratio: f64,
        ) -> Option<usize> {
            let thr = det::ln(200.0);
            let mut loc_up = BettingEProcess::new(0.5);
            let mut loc_dn = BettingEProcess::new(0.5);
            let mut disp_up = BettingEProcess::new(1.0 / 3.0);
            let mut disp_dn = BettingEProcess::new(2.0 / 3.0);
            for b in 1..=blocks {
                let mut sum_u = 0.0;
                let mut sum_d = 0.0;
                let pairs = m / 2;
                for k in 0..pairs {
                    let (z1, z2) = philox_normal_pair(seed, stream, ((b - 1) * pairs + k) as u64);
                    for z in [z1, z2] {
                        let u = normal_cdf((z + shift) * sd_ratio);
                        let diff = u - 0.5;
                        sum_u += u;
                        sum_d += 4.0 * diff * diff;
                    }
                }
                let xl = sum_u / (m as f64);
                let xd = sum_d / (m as f64);
                let el = crate::monitors::forestry::log_mean(
                    loc_up.observe(xl),
                    loc_dn.observe(1.0 - xl),
                );
                let ed = crate::monitors::forestry::log_mean(
                    disp_up.observe(xd),
                    disp_dn.observe(1.0 - xd),
                );
                if el.max(ed) >= thr {
                    return Some(b);
                }
            }
            None
        }

        // 1. CUSUM 1% threshold over 20,000 null runs of T = 24 blocks.
        let mut maxima = Vec::with_capacity(20_000);
        for rep in 0..20_000u32 {
            let mut hi = 0.0_f64;
            let mut lo = 0.0_f64;
            let mut top = 0.0_f64;
            for p in 0..12u64 {
                let (z1, z2) = philox_normal_pair(20_261_127, rep, p);
                for z in [z1, z2] {
                    hi = (hi + z - 0.5).max(0.0);
                    lo = (lo - z - 0.5).max(0.0);
                    top = top.max(hi).max(lo);
                }
            }
            maxima.push(top);
        }
        maxima.sort_by(f64::total_cmp);
        let h99 = maxima[19_800];
        assert!(
            (6.0..=6.5).contains(&h99),
            "CUSUM 1% h={h99} outside [6.0, 6.5]"
        );

        // 2. Null alarms <= 10 of 4,000 over 24 blocks.
        let mut null_alarms = 0usize;
        for rep in 0..4_000u32 {
            if pit_run_philox(20_261_128, rep, 24, 12, 0.0, 1.0).is_some() {
                null_alarms += 1;
            }
        }
        assert!(
            null_alarms <= 10,
            "null alarms {null_alarms} exceeded band <= 10 of 4,000"
        );

        // 3. Planted medians within +-3 of 49, 28, 65 over 2,000 reps.
        for (seed, shift, sd, expected) in [
            (20_261_129u64, 0.5, 1.0, 49usize),
            (20_261_130u64, 1.0, 1.0, 28usize),
            (20_261_131u64, 0.0, 1.0 / 0.7, 65usize),
        ] {
            let mut hits: Vec<usize> = (0..2_000u32)
                .map(|rep| pit_run_philox(seed, rep, 200, 12, shift, sd).unwrap_or(1_000_000))
                .collect();
            hits.sort_unstable();
            let med = hits[1_000];
            assert!(
                med.abs_diff(expected) <= 3,
                "median {med} outside {expected} +- 3 (shift={shift}, sd={sd})"
            );
        }
    }
}
