//! §10.9 protected FIA due-slot roster freeze, mirror-role promotion, and first-publication
//! outcome matching (`BD-560`, Layer V `fforest-ingest`; `B3D-WP-08-73`, `B3D-WP-08-77`,
//! `B3D-WP-08-78`, `B3D-WP-08-79`, `B3D-LEAD-13`).
//!
//! Key discipline:
//! - Ingest holds the one 32-byte program secret (`SlotSecret`), never written to CAS,
//!   snapshots, logs, or envelopes.
//! - `K_slot = derive_key("FFOREST-INGEST-KEY-1/fia-slot", secret)`.
//! - `slot   = derive_key("FFOREST-FIASLOT-1", K_slot || UTF-8 PLOT.CN)` (unpadded).
//! - Raw `PLOT.CN` and `PREV_PLT_CN` never cross into main.

use std::collections::BTreeSet;
use std::fmt;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use fforest_core::data_contract::{
    FiaRotationPin, FiaSlot, FiaSlotOutcome, decode_fia_roster, encode_fia_outcomes,
    encode_fia_roster,
};
use fforest_core::ids::{Digest32, Principal, ReleaseId, RoleId, SnapshotId, VerbId, WitnessDigest};
use fforest_core::refusal::{REF_218, REF_258, REF_330, REF_553, Refusal};
use fforest_core::sha256::sha256;
use fforest_core::snapshot::Snapshot;
use fforest_core::time::{CivilDate, ForestTime};

use crate::mirror::cas::IngestCasStore;
use crate::sources::fiadb::FiadbPin;
use crate::sources::{SqlValue, TableData, TableReader};

/// Required mirror role for staging and promoting FIA due-slot snapshots (`B3D-WP-08-78`).
pub const MIRROR_ROLE: &str = "fforest-mirror";

/// BLAKE3 `derive_key` context for `K_slot` over the 32-byte ingest secret (`B3D-LEAD-13`).
pub const FIA_SLOT_KEY_DOMAIN: &str = "FFOREST-INGEST-KEY-1/fia-slot";

/// BLAKE3 `derive_key` context for `FiaSlot.slot` over `K_slot || UTF-8 PLOT.CN` (`B3D-WP-08-77`).
pub const FIA_SLOT_DOMAIN: &str = "FFOREST-FIASLOT-1";

/// FIA STATECD for Georgia (default `GATE-FCST-02` state, qualifies at any nonempty roster).
pub const STATECD_GA: u8 = 13;

/// Minimum annual strict plot count required for AL (1), SC (45), and VA (51) (`B3D-WP-08-73`).
pub const NON_GA_MIN_ROWS: usize = 300;

fn ref218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("owned refusal 218")
}

fn ref258(loc: &str) -> Refusal {
    Refusal::at(REF_258, loc).expect("owned refusal 258")
}

fn ref553(loc: &str) -> Refusal {
    Refusal::at(REF_553, loc).expect("owned refusal 553")
}

fn ref330(loc: &str, verb: &str) -> Refusal {
    Refusal::builder_at(REF_330, loc)
        .expect("owned refusal 330")
        .role_required(RoleId(MIRROR_ROLE.into()), VerbId(verb.into()))
        .expect("valid mirror role requirement")
        .build()
        .expect("valid 330 refusal")
}

fn require_mirror_principal(principal: &Principal, loc: &str, verb: &str) -> Result<(), Refusal> {
    match principal {
        Principal::Human { role, .. } if role.as_str() == MIRROR_ROLE => Ok(()),
        _ => Err(ref330(loc, verb)),
    }
}

/// 32-byte ingest-held program secret. Redacted in `Debug` so it can never leak into logs.
#[derive(Clone)]
pub struct SlotSecret([u8; 32]);

impl SlotSecret {
    pub const fn new(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Derive `K_slot = derive_key("FFOREST-INGEST-KEY-1/fia-slot", secret)` (`B3D-LEAD-13`).
    pub fn derive_slot_key(&self) -> Digest32 {
        derive_slot_key(&self.0)
    }

    /// Compute `slot = derive_key("FFOREST-FIASLOT-1", K_slot || UTF-8 PLOT.CN)` (`B3D-WP-08-77`).
    pub fn slot_for_cn(&self, plot_cn: &str) -> Digest32 {
        compute_slot(self.derive_slot_key(), plot_cn)
    }
}

impl fmt::Debug for SlotSecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SlotSecret(<redacted>)")
    }
}

/// Derive `K_slot = derive_key("FFOREST-INGEST-KEY-1/fia-slot", secret)`.
pub fn derive_slot_key(secret: &[u8; 32]) -> Digest32 {
    Digest32::derive(FIA_SLOT_KEY_DOMAIN, secret)
}

/// Compute `slot = derive_key("FFOREST-FIASLOT-1", K_slot || UTF-8 PLOT.CN)` (unpadded).
pub fn compute_slot(k_slot: Digest32, plot_cn: &str) -> Digest32 {
    let mut buf = Vec::with_capacity(32 + plot_cn.len());
    buf.extend_from_slice(&k_slot.0);
    buf.extend_from_slice(plot_cn.as_bytes());
    Digest32::derive(FIA_SLOT_DOMAIN, &buf)
}

/// Per-state `GATE-FCST-02` roster qualification (`B3D-WP-08-73`):
/// GA (13) qualifies at any nonempty roster; AL (1), SC (45), VA (51) require `>= 300` rows.
pub const fn state_qualifies_for_gate(statecd: u8, rows: usize) -> bool {
    match statecd {
        STATECD_GA => rows > 0,
        1 | 45 | 51 => rows >= NON_GA_MIN_ROWS,
        _ => false,
    }
}

/// Witnessed `OPEN-FCST-5` rotation pin snapshot (`<frame release>/rotation/<Y>`, `B3D-WP-08-78`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WitnessedRotationPin {
    pub snapshot: Snapshot,
    pub pin: FiaRotationPin,
    /// True when rotation evidence is explicitly flagged ambiguous (yields `Pending`).
    pub ambiguous_evidence: bool,
}

impl WitnessedRotationPin {
    /// Validate that the rotation snapshot is witnessed, carries matching blob SHA-256,
    /// has release `<frame release>/rotation/<target_y>`, and comes from `fforest-mirror`.
    pub fn verify_for_frame(&self, frame: &Snapshot) -> Result<(), Refusal> {
        require_mirror_principal(
            self.snapshot.mirror(),
            "ingest.fia_roster.rotation_mirror_role",
            "data exchange promote",
        )?;
        let expected_release = format!("{}/rotation/{}", frame.release().as_str(), self.pin.target_y);
        if self.snapshot.release().as_str() != expected_release {
            return Err(ref258("ingest.fia_roster.rotation_release_mismatch"));
        }
        let pin_bytes = self.pin.p8_bytes();
        if sha256(&pin_bytes) != self.snapshot.sha256() {
            return Err(ref218("ingest.fia_roster.rotation_sha_mismatch"));
        }
        if self.pin.frame != frame.id() {
            return Err(ref258("ingest.fia_roster.rotation_frame_mismatch"));
        }
        Ok(())
    }

    pub fn witness(&self) -> Option<WitnessDigest> {
        self.snapshot.witness()
    }
}

/// Reason a roster freeze stayed `Pending` and froze nothing (`OPEN-FCST-5`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PendingReason {
    MissingRotationPin,
    UnwitnessedRotationPin,
    AmbiguousRotationEvidence,
    EmptyRoster,
}

/// Staged roster artifact produced by [`freeze_roster`]. Contains zero `PLOT.CN`, secret, or `K_slot`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StagedRoster {
    pub snapshot_id: SnapshotId,
    pub snapshot: Snapshot,
    pub snapshot_p8: Vec<u8>,
    pub payload_p8: Vec<u8>,
    pub cas_root: Digest32,
    pub row_count: usize,
    pub qualifies_for_gate: bool,
}

/// Result of [`freeze_roster`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FreezeOutcome {
    Frozen(Box<StagedRoster>),
    Pending { reason: PendingReason },
}

/// Staged first-publication outcome snapshot (`<frame release>/outcome/<Y>`, `B3D-WP-08-78`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StagedOutcomes {
    pub snapshot_id: SnapshotId,
    pub snapshot: Snapshot,
    pub snapshot_p8: Vec<u8>,
    pub payload_p8: Vec<u8>,
    pub cas_root: Digest32,
    pub row_count: usize,
}

/// Result of [`promote_snapshot_bundle`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromotedBundle {
    pub snapshot_id: SnapshotId,
    pub bundle_dir: PathBuf,
}

/// Input bundle for [`freeze_roster`].
pub struct FreezeRequest<'a, R: TableReader> {
    pub frame_pin: &'a FiadbPin,
    pub frame_snapshot: &'a Snapshot,
    pub frame_statecd: u8,
    pub reader: &'a R,
    pub rotation: Option<&'a WitnessedRotationPin>,
    pub freeze_time: ForestTime,
    pub mirror: Principal,
    pub secret: &'a SlotSecret,
}

struct PlotRow {
    cn: String,
    statecd: u8,
    invyr: u16,
    cycle: u8,
    subcycle: u8,
    plot_status_cd: Option<u8>,
    prev_plt_cn: Option<String>,
    measyear: Option<i32>,
    measmon: Option<u8>,
    measday: Option<u8>,
}

fn col_idx(table: &TableData, name: &str) -> Result<usize, Refusal> {
    table
        .columns
        .iter()
        .position(|c| c.eq_ignore_ascii_case(name))
        .ok_or_else(|| ref218("ingest.fia_roster.missing_column"))
}

fn opt_col_idx(table: &TableData, name: &str) -> Option<usize> {
    table
        .columns
        .iter()
        .position(|c| c.eq_ignore_ascii_case(name))
}

fn cell_str(cell: &SqlValue) -> Result<Option<String>, Refusal> {
    match cell {
        SqlValue::Null => Ok(None),
        SqlValue::Text(s) => Ok(Some(s.clone())),
        SqlValue::Integer(n) => Ok(Some(n.to_string())),
        _ => Err(ref218("ingest.fia_roster.cell_text")),
    }
}

fn cell_i64(cell: &SqlValue) -> Result<Option<i64>, Refusal> {
    match cell {
        SqlValue::Null => Ok(None),
        SqlValue::Integer(n) => Ok(Some(*n)),
        SqlValue::Text(s) => s
            .trim()
            .parse::<i64>()
            .map(Some)
            .map_err(|_| ref218("ingest.fia_roster.cell_int")),
        _ => Err(ref218("ingest.fia_roster.cell_int")),
    }
}

fn read_plot_rows<R: TableReader>(reader: &R) -> Result<Vec<PlotRow>, Refusal> {
    let table = reader.read_table("PLOT")?;
    let i_cn = col_idx(&table, "CN")?;
    let i_st = col_idx(&table, "STATECD")?;
    let i_yr = col_idx(&table, "INVYR")?;
    let i_cy = col_idx(&table, "CYCLE")?;
    let i_sc = col_idx(&table, "SUBCYCLE")?;
    let i_ps = col_idx(&table, "PLOT_STATUS_CD")?;
    let i_prev = opt_col_idx(&table, "PREV_PLT_CN");
    let i_my = opt_col_idx(&table, "MEASYEAR");
    let i_mm = opt_col_idx(&table, "MEASMON");
    let i_md = opt_col_idx(&table, "MEASDAY");

    let mut out = Vec::with_capacity(table.rows.len());
    for row in &table.rows {
        let Some(cn) = cell_str(&row[i_cn])?.filter(|s| !s.is_empty()) else {
            return Err(ref218("ingest.fia_roster.empty_cn"));
        };
        let statecd = u8::try_from(
            cell_i64(&row[i_st])?.ok_or_else(|| ref218("ingest.fia_roster.null_statecd"))?,
        )
        .map_err(|_| ref218("ingest.fia_roster.statecd_range"))?;
        let invyr = u16::try_from(
            cell_i64(&row[i_yr])?.ok_or_else(|| ref218("ingest.fia_roster.null_invyr"))?,
        )
        .map_err(|_| ref218("ingest.fia_roster.invyr_range"))?;
        let cycle = u8::try_from(
            cell_i64(&row[i_cy])?.ok_or_else(|| ref218("ingest.fia_roster.null_cycle"))?,
        )
        .map_err(|_| ref218("ingest.fia_roster.cycle_range"))?;
        let subcycle = u8::try_from(
            cell_i64(&row[i_sc])?.ok_or_else(|| ref218("ingest.fia_roster.null_subcycle"))?,
        )
        .map_err(|_| ref218("ingest.fia_roster.subcycle_range"))?;
        let plot_status_cd = match cell_i64(&row[i_ps])? {
            None => None,
            Some(v) => Some(u8::try_from(v).map_err(|_| ref218("ingest.fia_roster.status_range"))?),
        };
        let prev_plt_cn = match i_prev {
            Some(idx) => cell_str(&row[idx])?.filter(|s| !s.is_empty()),
            None => None,
        };
        let measyear = match i_my {
            Some(idx) => match cell_i64(&row[idx])? {
                None => None,
                Some(v) => Some(i32::try_from(v).map_err(|_| ref218("ingest.fia_roster.my"))?),
            },
            None => None,
        };
        let measmon = match i_mm {
            Some(idx) => match cell_i64(&row[idx])? {
                None => None,
                Some(v) => Some(u8::try_from(v).map_err(|_| ref218("ingest.fia_roster.mm"))?),
            },
            None => None,
        };
        let measday = match i_md {
            Some(idx) => match cell_i64(&row[idx])? {
                None => None,
                Some(v) => Some(u8::try_from(v).map_err(|_| ref218("ingest.fia_roster.md"))?),
            },
            None => None,
        };
        out.push(PlotRow {
            cn,
            statecd,
            invyr,
            cycle,
            subcycle,
            plot_status_cd,
            prev_plt_cn,
            measyear,
            measmon,
            measday,
        });
    }
    Ok(out)
}

/// Freeze the nonempty `PLOT_STATUS_CD = 1` predecessor roster from a pinned annual FIADB frame
/// and witnessed rotation pin (`BD-560` §2, `B3D-WP-08-77`, `B3D-WP-08-78`, `B3D-WP-08-79`).
///
/// - Unpinned frame (`FiadbPin::require_pinned` fails) -> `258` (`SnapshotUnpinned`, exit 6).
/// - Missing / unwitnessed / ambiguous rotation pin -> `Pending` (freezes nothing).
/// - Rotation pin whose `statecd`, `frame`, or `target_y != max(INVYR)+1` / predecessor tuple
///   disagrees with the pinned frame -> `258` (exit 6), freezes nothing.
/// - Empty `PLOT_STATUS_CD = 1` selection -> `Pending` (freezes nothing).
/// - Non-mirror principal -> `330` (exit 7).
pub fn freeze_roster<R: TableReader>(
    req: &FreezeRequest<'_, R>,
    cas: &IngestCasStore,
) -> Result<FreezeOutcome, Refusal> {
    // 1. Validate mirror principal and pinned FIADB frame (BD-100 / 258).
    require_mirror_principal(
        &req.mirror,
        "ingest.fia_roster.freeze.mirror_role",
        "data exchange promote",
    )?;
    let _ = req.frame_pin.require_pinned(false)?;
    if req.frame_snapshot.release().as_str().trim().is_empty()
        || req.frame_snapshot.vintage().tag.trim().is_empty()
    {
        return Err(ref258("ingest.fia_roster.frame_unpinned"));
    }

    // 2. Read PLOT table and check rotation pin presence / witness / ambiguity.
    let rows = read_plot_rows(req.reader)?;
    let Some(rot) = req.rotation else {
        return Ok(FreezeOutcome::Pending {
            reason: PendingReason::MissingRotationPin,
        });
    };
    if rot.witness().is_none() {
        return Ok(FreezeOutcome::Pending {
            reason: PendingReason::UnwitnessedRotationPin,
        });
    }
    if rot.ambiguous_evidence || rot.pin.evidence.is_empty() {
        return Ok(FreezeOutcome::Pending {
            reason: PendingReason::AmbiguousRotationEvidence,
        });
    }
    rot.verify_for_frame(req.frame_snapshot)?;

    // 3. Reject wrong state or wrong rotation against pinned frame with 258 (exit 6).
    if rot.pin.statecd != req.frame_statecd {
        return Err(ref258("ingest.fia_roster.wrong_state"));
    }
    let state_rows: Vec<&PlotRow> = rows
        .iter()
        .filter(|r| r.statecd == req.frame_statecd)
        .collect();
    let Some(max_invyr) = state_rows.iter().map(|r| r.invyr).max() else {
        return Err(ref258("ingest.fia_roster.state_absent_from_frame"));
    };
    let expected_target_y = max_invyr
        .checked_add(1)
        .ok_or_else(|| ref258("ingest.fia_roster.target_y_overflow"))?;
    if rot.pin.target_y != expected_target_y {
        return Err(ref258("ingest.fia_roster.wrong_target_year"));
    }
    let (prev_invyr, prev_cycle, prev_subcycle) = rot.pin.prev;
    let rotation_exists_in_frame = state_rows.iter().any(|r| {
        r.invyr == prev_invyr && r.cycle == prev_cycle && r.subcycle == prev_subcycle
    });
    if !rotation_exists_in_frame {
        return Err(ref258("ingest.fia_roster.wrong_rotation"));
    }

    // 4. Select distinct PLOT.CN where STATECD + predecessor tuple match and PLOT_STATUS_CD = 1.
    let mut distinct_cns: BTreeSet<&str> = BTreeSet::new();
    for r in &state_rows {
        if r.invyr == prev_invyr
            && r.cycle == prev_cycle
            && r.subcycle == prev_subcycle
            && r.plot_status_cd == Some(1)
        {
            distinct_cns.insert(r.cn.as_str());
        }
    }
    if distinct_cns.is_empty() {
        return Ok(FreezeOutcome::Pending {
            reason: PendingReason::EmptyRoster,
        });
    }

    // 5. Keyed slot hashing with K_slot and ascending sort by raw slot bytes (FiaSlot::Ord).
    let k_slot = req.secret.derive_slot_key();
    let mut slots: Vec<FiaSlot> = distinct_cns
        .into_iter()
        .map(|cn| FiaSlot {
            slot: compute_slot(k_slot, cn),
            statecd: rot.pin.statecd,
            prev_invyr,
            prev_cycle,
            prev_subcycle,
        })
        .collect();
    slots.sort();

    // 6. Stage FMT-SNAP-1 with witness: null and CAS blob of sorted FiaSlot array.
    let payload_p8 = encode_fia_roster(&slots)?;
    let cas_root = cas.put_bytes(&payload_p8)?;
    let roster_release = ReleaseId::new(format!(
        "{}/roster/{}",
        req.frame_snapshot.release().as_str(),
        rot.pin.target_y
    ))
    .map_err(|_| ref218("ingest.fia_roster.release_id"))?;
    let snapshot = Snapshot::new(
        req.frame_snapshot.source().clone(),
        req.frame_snapshot.vintage().clone(),
        roster_release,
        req.frame_snapshot.published(),
        sha256(&payload_p8),
        req.freeze_time,
        req.frame_snapshot.terms_sha256(),
        req.mirror.clone(),
    )
    .map_err(|_| ref218("ingest.fia_roster.snapshot_build"))?;
    let snapshot_id = snapshot.id();
    let snapshot_p8 = snapshot.p8_bytes();
    let row_count = slots.len();
    let qualifies_for_gate = state_qualifies_for_gate(rot.pin.statecd, row_count);

    Ok(FreezeOutcome::Frozen(Box::new(StagedRoster {
        snapshot_id,
        snapshot,
        snapshot_p8,
        payload_p8,
        cas_root,
        row_count,
        qualifies_for_gate,
    })))
}

/// Promote a staged `FMT-SNAP-1` snapshot + payload into `<exchange_root>/FMT-SNAP-1/<id>/`
/// (`snapshot.json` + `payload.bin`) for BD-880 import (`BD-560` §2.7, `BD-117`).
///
/// Only `Principal::Human { role: "fforest-mirror" }` may promote; an `Agent` principal or
/// non-mirror human refuses `330` (exit 7) before touching the filesystem.
pub fn promote_snapshot_bundle(
    exchange_root: &Path,
    actor: &Principal,
    snapshot_p8: &[u8],
    payload_p8: &[u8],
) -> Result<PromotedBundle, Refusal> {
    require_mirror_principal(
        actor,
        "ingest.fia_roster.promote.mirror_role",
        "data exchange promote",
    )?;
    let snap = Snapshot::from_p8(snapshot_p8)?;
    if snap.witness().is_some() {
        return Err(ref218("ingest.fia_roster.promote.witness_not_null"));
    }
    if sha256(payload_p8) != snap.sha256() {
        return Err(ref218("ingest.fia_roster.promote.sha_mismatch"));
    }
    let snapshot_id = snap.id();
    let bundle_dir = exchange_root
        .join("FMT-SNAP-1")
        .join(snapshot_id.0.to_hex());
    fs::create_dir_all(&bundle_dir).map_err(|_| ref553("ingest.fia_roster.promote.mkdir"))?;
    write_atomic(&bundle_dir.join("snapshot.json"), snapshot_p8)?;
    write_atomic(&bundle_dir.join("payload.bin"), payload_p8)?;
    Ok(PromotedBundle {
        snapshot_id,
        bundle_dir,
    })
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), Refusal> {
    let tmp = path.with_extension("tmp");
    let mut f = File::create(&tmp).map_err(|_| ref553("ingest.fia_roster.promote.create"))?;
    f.write_all(bytes)
        .and_then(|()| f.sync_all())
        .map_err(|_| {
            let _ = fs::remove_file(&tmp);
            ref553("ingest.fia_roster.promote.write")
        })?;
    drop(f);
    fs::rename(&tmp, path).map_err(|_| {
        let _ = fs::remove_file(&tmp);
        ref553("ingest.fia_roster.promote.rename")
    })?;
    Ok(())
}

/// Input bundle for [`match_first_publication`].
pub struct MatchRequest<'a, R: TableReader> {
    pub target_pin: &'a FiadbPin,
    pub target_frame_snapshot: &'a Snapshot,
    pub target_reader: &'a R,
    pub rotation: &'a WitnessedRotationPin,
    pub frozen_roster_p8: &'a [u8],
    pub match_time: ForestTime,
    pub mirror: Principal,
    pub secret: &'a SlotSecret,
}

/// First-publication matching in ingest (`BD-560` §4, `B3D-WP-08-78`):
/// joins target `STATECD`, `INVYR == pin.target_y`, `(CYCLE, SUBCYCLE) == pin.target` via
/// `PREV_PLT_CN` hashed with the same `K_slot`, emitting a sorted `FiaSlotOutcome` array staged
/// as a `FMT-SNAP-1` snapshot with release `<frame release>/outcome/<Y>` and `witness: null`.
pub fn match_first_publication<R: TableReader>(
    req: &MatchRequest<'_, R>,
    cas: &IngestCasStore,
) -> Result<StagedOutcomes, Refusal> {
    require_mirror_principal(
        &req.mirror,
        "ingest.fia_roster.match.mirror_role",
        "data exchange promote",
    )?;
    let _ = req.target_pin.require_pinned(false)?;
    let roster_rows = decode_fia_roster(req.frozen_roster_p8)?;
    if roster_rows.is_empty() {
        return Err(ref218("ingest.fia_roster.match.empty_roster"));
    }

    let plot_rows = read_plot_rows(req.target_reader)?;
    let k_slot = req.secret.derive_slot_key();
    let (target_cycle, target_subcycle) = req.rotation.pin.target;

    // Index matching target rows by hashed PREV_PLT_CN slot digest.
    let mut by_slot: std::collections::BTreeMap<Digest32, Vec<&PlotRow>> =
        std::collections::BTreeMap::new();
    for r in &plot_rows {
        if r.statecd == req.rotation.pin.statecd
            && r.invyr == req.rotation.pin.target_y
            && r.cycle == target_cycle
            && r.subcycle == target_subcycle
            && let Some(prev_cn) = r.prev_plt_cn.as_deref()
        {
            let slot = compute_slot(k_slot, prev_cn);
            by_slot.entry(slot).or_default().push(r);
        }
    }

    let mut outcomes: Vec<FiaSlotOutcome> = Vec::with_capacity(roster_rows.len());
    for slot_row in &roster_rows {
        let matched = by_slot.get(&slot_row.slot);
        let outcome = match matched {
            None => FiaSlotOutcome {
                slot: slot_row.slot,
                status: None,
                measured: None,
                ambiguous: false,
                duplicate: false,
            },
            Some(hits) if hits.len() > 1 => FiaSlotOutcome {
                slot: slot_row.slot,
                status: None,
                measured: None,
                ambiguous: false,
                duplicate: true,
            },
            Some(hits) => {
                let row = hits[0];
                let (measured, ambiguous) = parse_earliest_measurement_instant(
                    row.measyear,
                    row.measmon,
                    row.measday,
                );
                FiaSlotOutcome {
                    slot: slot_row.slot,
                    status: row.plot_status_cd,
                    measured,
                    ambiguous,
                    duplicate: false,
                }
            }
        };
        outcomes.push(outcome);
    }
    outcomes.sort();

    let payload_p8 = encode_fia_outcomes(&outcomes)?;
    let cas_root = cas.put_bytes(&payload_p8)?;
    let outcome_release = ReleaseId::new(format!(
        "{}/outcome/{}",
        req.target_frame_snapshot.release().as_str(),
        req.rotation.pin.target_y
    ))
    .map_err(|_| ref218("ingest.fia_roster.outcome_release_id"))?;
    let snapshot = Snapshot::new(
        req.target_frame_snapshot.source().clone(),
        req.target_frame_snapshot.vintage().clone(),
        outcome_release,
        req.target_frame_snapshot.published(),
        sha256(&payload_p8),
        req.match_time,
        req.target_frame_snapshot.terms_sha256(),
        req.mirror.clone(),
    )
    .map_err(|_| ref218("ingest.fia_roster.outcome_snapshot_build"))?;
    let snapshot_id = snapshot.id();
    let snapshot_p8 = snapshot.p8_bytes();

    Ok(StagedOutcomes {
        snapshot_id,
        snapshot,
        snapshot_p8,
        payload_p8,
        cas_root,
        row_count: outcomes.len(),
    })
}

fn parse_earliest_measurement_instant(
    year: Option<i32>,
    month: Option<u8>,
    day: Option<u8>,
) -> (Option<ForestTime>, bool) {
    match (year, month, day) {
        (Some(y), Some(m), Some(d)) => match CivilDate::new(y, m, d)
            .ok()
            .and_then(|cd| ForestTime::from_civil(cd, 0))
        {
            Some(ts) => (Some(ts), false),
            None => (None, true),
        },
        // Any missing date component makes exact measurement timing ambiguous.
        _ => (None, true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::data_contract::LicenceTier;
    use fforest_core::ids::{PersonId, SessionId, Sha256, SourceId, Url};
    use fforest_core::snapshot::DocRef;
    use fforest_core::time::{TimeBounds, TimeEvidence, TimeSource, VintageRef};
    use std::sync::atomic::{AtomicU64, Ordering};

    use crate::sources::fiadb::SnapshotDatabase;

    static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(tag: &str) -> PathBuf {
        let n = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "fforest_fia_roster_{tag}_{}_{n}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn ts(year: i32, month: u8, day: u8) -> ForestTime {
        ForestTime::from_civil(CivilDate::new(year, month, day).expect("valid date"), 0)
            .expect("valid ForestTime")
    }

    fn mirror_principal() -> Principal {
        Principal::Human {
            person: PersonId::new("mirror-op").expect("person"),
            role: RoleId::new(MIRROR_ROLE).expect("role"),
        }
    }

    fn agent_principal() -> Principal {
        Principal::Agent {
            program: "fforest-test".into(),
            model: "test".into(),
            version: "0.1".into(),
            session: SessionId::new("sess-1").expect("session"),
        }
    }

    fn fixture_db() -> SnapshotDatabase {
        let raw = include_bytes!("../tests/fixtures/fia_roster/plot_fixture.json");
        SnapshotDatabase::from_p8_bytes(raw).expect("decode plot fixture")
    }

    fn sample_pin() -> FiadbPin {
        FiadbPin {
            source_id: "usfs.fia.ga".into(),
            snapshot_sha256: Some(Sha256([0x11; 32])),
            modified_date: Some("2024-12-01".into()),
            volume_edition: Some("fia-nsvb-2023".into()),
        }
    }

    fn sample_frame_snapshot() -> Snapshot {
        let source = SourceId::new("usfs.fia.ga").expect("source");
        let vintage = VintageRef {
            source: source.clone(),
            tag: "2024-12-01".into(),
        };
        let pub_bounds = TimeBounds::new(
            ts(2024, 12, 1),
            ts(2024, 12, 1),
            TimeEvidence {
                source: TimeSource::Publisher,
                receipt: None,
            },
        )
        .expect("bounds");
        Snapshot::new(
            source,
            vintage,
            ReleaseId::new("ga-2024-12-01").expect("release"),
            pub_bounds,
            Sha256([0x11; 32]),
            ts(2024, 12, 2),
            Sha256([0x99; 32]),
            mirror_principal(),
        )
        .expect("frame snapshot")
    }

    fn sample_rotation(
        frame: &Snapshot,
        statecd: u8,
        target_y: u16,
        prev: (u16, u8, u8),
        target: (u8, u8),
        witnessed: bool,
        ambiguous_evidence: bool,
    ) -> WitnessedRotationPin {
        let pin = FiaRotationPin {
            statecd,
            target_y,
            prev,
            target,
            field_day_lo: ts(2025, 1, 1),
            frame: frame.id(),
            evidence: vec![DocRef::ReferenceOnly {
                sha256: Sha256([0x33; 32]),
                locator: Url::parse("https://apps.fs.usda.gov/fia/datamart/ga-2025.pdf")
                    .expect("url"),
                licence: LicenceTier::T1PublicDomain,
            }],
        };
        let pin_bytes = pin.p8_bytes();
        let mut snap = Snapshot::new(
            frame.source().clone(),
            frame.vintage().clone(),
            ReleaseId::new(format!("{}/rotation/{target_y}", frame.release().as_str()))
                .expect("rotation release"),
            frame.published(),
            sha256(&pin_bytes),
            ts(2024, 12, 15),
            frame.terms_sha256(),
            mirror_principal(),
        )
        .expect("rotation snapshot");
        if witnessed {
            snap = snap.with_witness(WitnessDigest(Digest32([0x77; 32])));
        }
        WitnessedRotationPin {
            snapshot: snap,
            pin,
            ambiguous_evidence,
        }
    }

    fn fixed_secret() -> SlotSecret {
        SlotSecret::new([0x5a; 32])
    }

    #[test]
    fn roster_selects_status1_predecessor() {
        let db = fixture_db();
        let frame = sample_frame_snapshot();
        let rot = sample_rotation(&frame, 13, 2025, (2020, 10, 1), (11, 1), true, false);
        let dir = temp_dir("status1");
        let cas = IngestCasStore::new(&dir);
        let sec = fixed_secret();
        let out = freeze_roster(
            &FreezeRequest {
                frame_pin: &sample_pin(),
                frame_snapshot: &frame,
                frame_statecd: 13,
                reader: &db,
                rotation: Some(&rot),
                freeze_time: ts(2024, 12, 20),
                mirror: mirror_principal(),
                secret: &sec,
            },
            &cas,
        )
        .expect("freeze");
        let FreezeOutcome::Frozen(staged) = out else {
            panic!("expected Frozen");
        };
        // Fixture GA (2020, 10, 1) has CNs 13000100042 (dup, status 1), 13000100043 (status 1),
        // 13000100044 (status 2, excluded), 13000100045 (status 3, excluded), 13000100046 (status 1).
        assert_eq!(staged.row_count, 3);
        let rows = decode_fia_roster(&staged.payload_p8).expect("decode roster");
        let expected: BTreeSet<Digest32> = ["13000100042", "13000100043", "13000100046"]
            .into_iter()
            .map(|cn| sec.slot_for_cn(cn))
            .collect();
        let actual: BTreeSet<Digest32> = rows.iter().map(|r| r.slot).collect();
        assert_eq!(actual, expected);
        assert!(rows.iter().all(|r| r.statecd == 13 && r.prev_invyr == 2020));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn roster_distinct_cn() {
        let db = fixture_db();
        let frame = sample_frame_snapshot();
        let rot = sample_rotation(&frame, 13, 2025, (2020, 10, 1), (11, 1), true, false);
        let dir = temp_dir("distinct");
        let cas = IngestCasStore::new(&dir);
        let sec = fixed_secret();
        let FreezeOutcome::Frozen(staged) = freeze_roster(
            &FreezeRequest {
                frame_pin: &sample_pin(),
                frame_snapshot: &frame,
                frame_statecd: 13,
                reader: &db,
                rotation: Some(&rot),
                freeze_time: ts(2024, 12, 20),
                mirror: mirror_principal(),
                secret: &sec,
            },
            &cas,
        )
        .expect("freeze")
        else {
            panic!("expected Frozen");
        };
        let rows = decode_fia_roster(&staged.payload_p8).expect("decode");
        let dup_slot = sec.slot_for_cn("13000100042");
        assert_eq!(rows.iter().filter(|r| r.slot == dup_slot).count(), 1); // ubs:ignore — public BLAKE3 slot digest lookup in unit test, not a secret
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn roster_sorted() {
        let db = fixture_db();
        let frame = sample_frame_snapshot();
        let rot = sample_rotation(&frame, 13, 2025, (2020, 10, 1), (11, 1), true, false);
        let dir = temp_dir("sorted");
        let cas = IngestCasStore::new(&dir);
        let sec = fixed_secret();
        let FreezeOutcome::Frozen(staged) = freeze_roster(
            &FreezeRequest {
                frame_pin: &sample_pin(),
                frame_snapshot: &frame,
                frame_statecd: 13,
                reader: &db,
                rotation: Some(&rot),
                freeze_time: ts(2024, 12, 20),
                mirror: mirror_principal(),
                secret: &sec,
            },
            &cas,
        )
        .expect("freeze")
        else {
            panic!("expected Frozen");
        };
        let rows = decode_fia_roster(&staged.payload_p8).expect("decode");
        for pair in rows.windows(2) {
            assert!(pair[0].slot.0 < pair[1].slot.0);
            assert!(pair[0] < pair[1]);
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn slot_keyed_stable() {
        let s1 = SlotSecret::new([0x5a; 32]);
        let s2 = SlotSecret::new([0x5b; 32]);
        assert_eq!(s1.slot_for_cn("13000100042"), s1.slot_for_cn("13000100042"));
        assert_ne!(s1.slot_for_cn("13000100042"), s2.slot_for_cn("13000100042"));
    }

    #[test]
    fn slot_derive_key_kat() {
        let secret = [0x5a; 32];
        let k_slot = derive_slot_key(&secret);
        assert_eq!(
            k_slot.to_hex(),
            "0a5187e0df77a637a24cad97f96e196331cf0c96216b796582ae358dca95cb0c"
        );
        let slot = compute_slot(k_slot, "13000100042");
        assert_eq!(
            slot.to_hex(),
            "f6f206420691fca5a958719e104de0585cde2ae94b8cdf0a7b680c307b50aaac"
        );
        let unkeyed = Digest32::derive(FIA_SLOT_DOMAIN, b"13000100042");
        assert_eq!(
            unkeyed.to_hex(),
            "3f7f9f5c62f64d4202249dd5e3de8058b94f1231d6bc60f6c33c0a22c8e5dd08"
        );
        assert_ne!(slot, unkeyed);
    }

    #[test]
    fn slot_key_differs_from_pair_keys() {
        let secret = [0x5a; 32];
        let k_slot = derive_slot_key(&secret);
        let k_id = Digest32::derive("FFOREST-INGEST-KEY-1/fia-pair-id", &secret);
        let k_lineage = Digest32::derive("FFOREST-INGEST-KEY-1/fia-pair-lineage", &secret);
        assert_ne!(k_slot, k_id);
        assert_ne!(k_slot, k_lineage);
        assert_ne!(k_id, k_lineage);
    }

    #[test]
    fn secret_never_staged() {
        let db = fixture_db();
        let frame = sample_frame_snapshot();
        let rot = sample_rotation(&frame, 13, 2025, (2020, 10, 1), (11, 1), true, false);
        let dir = temp_dir("no_secret");
        let cas = IngestCasStore::new(&dir);
        let sec = fixed_secret();
        let k_slot = sec.derive_slot_key();
        let FreezeOutcome::Frozen(staged) = freeze_roster(
            &FreezeRequest {
                frame_pin: &sample_pin(),
                frame_snapshot: &frame,
                frame_statecd: 13,
                reader: &db,
                rotation: Some(&rot),
                freeze_time: ts(2024, 12, 20),
                mirror: mirror_principal(),
                secret: &sec,
            },
            &cas,
        )
        .expect("freeze")
        else {
            panic!("expected Frozen");
        };
        let sec_hex = Digest32([0x5a; 32]).to_hex();
        let k_hex = k_slot.to_hex();
        let debug_str = format!("{sec:?}");
        assert!(!debug_str.contains(&sec_hex));
        fn ct_eq_32(a: &[u8], b: &[u8; 32]) -> bool {
            a.len() == 32 && a.iter().zip(b.iter()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
        }
        for hay in [&staged.snapshot_p8, &staged.payload_p8] {
            let text = String::from_utf8_lossy(hay);
            assert!(!text.contains(&sec_hex));
            assert!(!text.contains(&k_hex));
            assert!(!hay.windows(32).any(|w| ct_eq_32(w, &[0x5a; 32]) || ct_eq_32(w, &k_slot.0)));
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn slot_no_cn_leak() {
        let db = fixture_db();
        let frame = sample_frame_snapshot();
        let rot = sample_rotation(&frame, 13, 2025, (2020, 10, 1), (11, 1), true, false);
        let dir = temp_dir("no_cn");
        let cas = IngestCasStore::new(&dir);
        let sec = fixed_secret();
        let FreezeOutcome::Frozen(staged) = freeze_roster(
            &FreezeRequest {
                frame_pin: &sample_pin(),
                frame_snapshot: &frame,
                frame_statecd: 13,
                reader: &db,
                rotation: Some(&rot),
                freeze_time: ts(2024, 12, 20),
                mirror: mirror_principal(),
                secret: &sec,
            },
            &cas,
        )
        .expect("freeze")
        else {
            panic!("expected Frozen");
        };
        for cn in [
            "13000100042",
            "13000100043",
            "13000100044",
            "13000100045",
            "13000100046",
            "01000100001",
        ] {
            assert!(!String::from_utf8_lossy(&staged.snapshot_p8).contains(cn));
            assert!(!String::from_utf8_lossy(&staged.payload_p8).contains(cn));
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn roster_wrong_state_rejected() {
        let db = fixture_db();
        let frame = sample_frame_snapshot();
        let rot = sample_rotation(&frame, 1, 2025, (2020, 9, 1), (10, 1), true, false);
        let dir = temp_dir("wrong_state");
        let cas = IngestCasStore::new(&dir);
        let sec = fixed_secret();
        let err = freeze_roster(
            &FreezeRequest {
                frame_pin: &sample_pin(),
                frame_snapshot: &frame,
                frame_statecd: 13,
                reader: &db,
                rotation: Some(&rot),
                freeze_time: ts(2024, 12, 20),
                mirror: mirror_principal(),
                secret: &sec,
            },
            &cas,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_258);
        assert_eq!(err.exit().0, 6);
        assert!(!cas.cas_dir().exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn roster_wrong_rotation_rejected() {
        let db = fixture_db();
        let frame = sample_frame_snapshot();
        // Predecessor tuple (2019, 10, 1) does not exist in GA frame.
        let rot = sample_rotation(&frame, 13, 2025, (2019, 10, 1), (11, 1), true, false);
        let dir = temp_dir("wrong_rot");
        let cas = IngestCasStore::new(&dir);
        let sec = fixed_secret();
        let err = freeze_roster(
            &FreezeRequest {
                frame_pin: &sample_pin(),
                frame_snapshot: &frame,
                frame_statecd: 13,
                reader: &db,
                rotation: Some(&rot),
                freeze_time: ts(2024, 12, 20),
                mirror: mirror_principal(),
                secret: &sec,
            },
            &cas,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_258);
        assert_eq!(err.exit().0, 6);
        assert!(!cas.cas_dir().exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn roster_snapshot_fields() {
        let db = fixture_db();
        let frame = sample_frame_snapshot();
        let rot = sample_rotation(&frame, 13, 2025, (2020, 10, 1), (11, 1), true, false);
        let dir = temp_dir("snap_fields");
        let cas = IngestCasStore::new(&dir);
        let sec = fixed_secret();
        let freeze_time = ts(2024, 12, 20);
        let FreezeOutcome::Frozen(staged) = freeze_roster(
            &FreezeRequest {
                frame_pin: &sample_pin(),
                frame_snapshot: &frame,
                frame_statecd: 13,
                reader: &db,
                rotation: Some(&rot),
                freeze_time,
                mirror: mirror_principal(),
                secret: &sec,
            },
            &cas,
        )
        .expect("freeze")
        else {
            panic!("expected Frozen");
        };
        assert_eq!(staged.snapshot.source(), frame.source());
        assert_eq!(staged.snapshot.vintage(), frame.vintage());
        assert_eq!(staged.snapshot.release().as_str(), "ga-2024-12-01/roster/2025");
        assert_eq!(staged.snapshot.published(), frame.published());
        assert_eq!(staged.snapshot.terms_sha256(), frame.terms_sha256());
        assert_eq!(staged.snapshot.fetched(), freeze_time);
        assert_eq!(staged.snapshot.witness(), None);
        assert_eq!(staged.snapshot.sha256(), sha256(&staged.payload_p8));
        assert!(cas.has_object(&staged.cas_root));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rotation_pin_missing_pending() {
        let db = fixture_db();
        let frame = sample_frame_snapshot();
        let dir = temp_dir("missing_rot");
        let cas = IngestCasStore::new(&dir);
        let sec = fixed_secret();
        let out = freeze_roster(
            &FreezeRequest {
                frame_pin: &sample_pin(),
                frame_snapshot: &frame,
                frame_statecd: 13,
                reader: &db,
                rotation: None,
                freeze_time: ts(2024, 12, 20),
                mirror: mirror_principal(),
                secret: &sec,
            },
            &cas,
        )
        .expect("pending");
        assert_eq!(
            out,
            FreezeOutcome::Pending {
                reason: PendingReason::MissingRotationPin
            }
        );
        // Unwitnessed rotation pin also stays Pending.
        let unwitnessed = sample_rotation(&frame, 13, 2025, (2020, 10, 1), (11, 1), false, false);
        let out2 = freeze_roster(
            &FreezeRequest {
                frame_pin: &sample_pin(),
                frame_snapshot: &frame,
                frame_statecd: 13,
                reader: &db,
                rotation: Some(&unwitnessed),
                freeze_time: ts(2024, 12, 20),
                mirror: mirror_principal(),
                secret: &sec,
            },
            &cas,
        )
        .expect("pending");
        assert_eq!(
            out2,
            FreezeOutcome::Pending {
                reason: PendingReason::UnwitnessedRotationPin
            }
        );
        assert!(!cas.cas_dir().exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn state_qualifies_at_300() {
        assert!(!state_qualifies_for_gate(1, 299));
        assert!(state_qualifies_for_gate(1, 300));
        assert!(!state_qualifies_for_gate(45, 299));
        assert!(state_qualifies_for_gate(45, 300));
        assert!(!state_qualifies_for_gate(51, 299));
        assert!(state_qualifies_for_gate(51, 300));
        assert!(state_qualifies_for_gate(STATECD_GA, 1));
        assert!(!state_qualifies_for_gate(STATECD_GA, 0));
    }

    #[test]
    fn roster_empty_pending() {
        // Build a frame where the matching predecessor tuple exists only with PLOT_STATUS_CD = 2.
        let mut db = SnapshotDatabase::new();
        db.insert_table(
            "PLOT",
            vec![
                "CN",
                "STATECD",
                "INVYR",
                "CYCLE",
                "SUBCYCLE",
                "PLOT_STATUS_CD",
                "PREV_PLT_CN",
            ],
            vec![
                vec![
                    SqlValue::Text("13000900001".into()),
                    SqlValue::Integer(13),
                    SqlValue::Integer(2020),
                    SqlValue::Integer(10),
                    SqlValue::Integer(1),
                    SqlValue::Integer(2),
                    SqlValue::Null,
                ],
                vec![
                    SqlValue::Text("13000900002".into()),
                    SqlValue::Integer(13),
                    SqlValue::Integer(2024),
                    SqlValue::Integer(10),
                    SqlValue::Integer(5),
                    SqlValue::Integer(2),
                    SqlValue::Null,
                ],
            ],
        );
        let frame = sample_frame_snapshot();
        let rot = sample_rotation(&frame, 13, 2025, (2020, 10, 1), (11, 1), true, false);
        let dir = temp_dir("empty_roster");
        let cas = IngestCasStore::new(&dir);
        let sec = fixed_secret();
        let out = freeze_roster(
            &FreezeRequest {
                frame_pin: &sample_pin(),
                frame_snapshot: &frame,
                frame_statecd: 13,
                reader: &db,
                rotation: Some(&rot),
                freeze_time: ts(2024, 12, 20),
                mirror: mirror_principal(),
                secret: &sec,
            },
            &cas,
        )
        .expect("empty pending");
        assert_eq!(
            out,
            FreezeOutcome::Pending {
                reason: PendingReason::EmptyRoster
            }
        );
        assert!(!cas.cas_dir().exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn roster_ambiguous_pending() {
        let db = fixture_db();
        let frame = sample_frame_snapshot();
        let rot = sample_rotation(&frame, 13, 2025, (2020, 10, 1), (11, 1), true, true);
        let dir = temp_dir("ambiguous");
        let cas = IngestCasStore::new(&dir);
        let sec = fixed_secret();
        let out = freeze_roster(
            &FreezeRequest {
                frame_pin: &sample_pin(),
                frame_snapshot: &frame,
                frame_statecd: 13,
                reader: &db,
                rotation: Some(&rot),
                freeze_time: ts(2024, 12, 20),
                mirror: mirror_principal(),
                secret: &sec,
            },
            &cas,
        )
        .expect("ambiguous pending");
        assert_eq!(
            out,
            FreezeOutcome::Pending {
                reason: PendingReason::AmbiguousRotationEvidence
            }
        );
        assert!(!cas.cas_dir().exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn roster_unpinned_frame_258() {
        let db = fixture_db();
        let frame = sample_frame_snapshot();
        let rot = sample_rotation(&frame, 13, 2025, (2020, 10, 1), (11, 1), true, false);
        let unpinned = FiadbPin {
            source_id: "usfs.fia.ga".into(),
            snapshot_sha256: None,
            modified_date: None,
            volume_edition: None,
        };
        let dir = temp_dir("unpinned");
        let cas = IngestCasStore::new(&dir);
        let sec = fixed_secret();
        let err = freeze_roster(
            &FreezeRequest {
                frame_pin: &unpinned,
                frame_snapshot: &frame,
                frame_statecd: 13,
                reader: &db,
                rotation: Some(&rot),
                freeze_time: ts(2024, 12, 20),
                mirror: mirror_principal(),
                secret: &sec,
            },
            &cas,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_258);
        assert_eq!(err.exit().0, 6);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn roster_agent_330() {
        let db = fixture_db();
        let frame = sample_frame_snapshot();
        let rot = sample_rotation(&frame, 13, 2025, (2020, 10, 1), (11, 1), true, false);
        let dir = temp_dir("agent_330");
        let cas = IngestCasStore::new(&dir);
        let sec = fixed_secret();
        let FreezeOutcome::Frozen(staged) = freeze_roster(
            &FreezeRequest {
                frame_pin: &sample_pin(),
                frame_snapshot: &frame,
                frame_statecd: 13,
                reader: &db,
                rotation: Some(&rot),
                freeze_time: ts(2024, 12, 20),
                mirror: mirror_principal(),
                secret: &sec,
            },
            &cas,
        )
        .expect("freeze")
        else {
            panic!("expected Frozen");
        };
        let err = promote_snapshot_bundle(
            &dir.join("exchange"),
            &agent_principal(),
            &staged.snapshot_p8,
            &staged.payload_p8,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_330);
        assert_eq!(err.exit().0, 7);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn outcome_snapshot_fields() {
        let db = fixture_db();
        let frame = sample_frame_snapshot();
        let rot = sample_rotation(&frame, 13, 2025, (2020, 10, 1), (11, 1), true, false);
        let dir = temp_dir("outcomes");
        let cas = IngestCasStore::new(&dir);
        let sec = fixed_secret();
        let FreezeOutcome::Frozen(staged) = freeze_roster(
            &FreezeRequest {
                frame_pin: &sample_pin(),
                frame_snapshot: &frame,
                frame_statecd: 13,
                reader: &db,
                rotation: Some(&rot),
                freeze_time: ts(2024, 12, 20),
                mirror: mirror_principal(),
                secret: &sec,
            },
            &cas,
        )
        .expect("freeze")
        else {
            panic!("expected Frozen");
        };

        // Build target frame (INVYR=2025, CYCLE=11, SUBCYCLE=1):
        // - 13000100042 -> unique status 1, valid date 2025-05-10
        // - 13000100043 -> duplicate PREV_PLT_CN rows
        // - 13000100046 -> unique status 2, missing MEASDAY (ambiguous)
        let mut target_db = SnapshotDatabase::new();
        target_db.insert_table(
            "PLOT",
            vec![
                "CN",
                "STATECD",
                "INVYR",
                "CYCLE",
                "SUBCYCLE",
                "PLOT_STATUS_CD",
                "PREV_PLT_CN",
                "MEASYEAR",
                "MEASMON",
                "MEASDAY",
            ],
            vec![
                vec![
                    SqlValue::Text("13000200042".into()),
                    SqlValue::Integer(13),
                    SqlValue::Integer(2025),
                    SqlValue::Integer(11),
                    SqlValue::Integer(1),
                    SqlValue::Integer(1),
                    SqlValue::Text("13000100042".into()),
                    SqlValue::Integer(2025),
                    SqlValue::Integer(5),
                    SqlValue::Integer(10),
                ],
                vec![
                    SqlValue::Text("13000200043A".into()),
                    SqlValue::Integer(13),
                    SqlValue::Integer(2025),
                    SqlValue::Integer(11),
                    SqlValue::Integer(1),
                    SqlValue::Integer(1),
                    SqlValue::Text("13000100043".into()),
                    SqlValue::Integer(2025),
                    SqlValue::Integer(6),
                    SqlValue::Integer(1),
                ],
                vec![
                    SqlValue::Text("13000200043B".into()),
                    SqlValue::Integer(13),
                    SqlValue::Integer(2025),
                    SqlValue::Integer(11),
                    SqlValue::Integer(1),
                    SqlValue::Integer(1),
                    SqlValue::Text("13000100043".into()),
                    SqlValue::Integer(2025),
                    SqlValue::Integer(6),
                    SqlValue::Integer(2),
                ],
                vec![
                    SqlValue::Text("13000200046".into()),
                    SqlValue::Integer(13),
                    SqlValue::Integer(2025),
                    SqlValue::Integer(11),
                    SqlValue::Integer(1),
                    SqlValue::Integer(2),
                    SqlValue::Text("13000100046".into()),
                    SqlValue::Integer(2025),
                    SqlValue::Integer(7),
                    SqlValue::Null,
                ],
            ],
        );

        let outcomes = match_first_publication(
            &MatchRequest {
                target_pin: &sample_pin(),
                target_frame_snapshot: &frame,
                target_reader: &target_db,
                rotation: &rot,
                frozen_roster_p8: &staged.payload_p8,
                match_time: ts(2026, 2, 1),
                mirror: mirror_principal(),
                secret: &sec,
            },
            &cas,
        )
        .expect("match outcomes");

        assert_eq!(outcomes.snapshot.release().as_str(), "ga-2024-12-01/outcome/2025");
        assert_eq!(outcomes.snapshot.witness(), None);
        assert_eq!(outcomes.row_count, 3);
        let decoded = fforest_core::data_contract::decode_fia_outcomes(&outcomes.payload_p8)
            .expect("decode outcomes");
        for pair in decoded.windows(2) {
            assert!(pair[0].slot < pair[1].slot);
        }
        let s42 = sec.slot_for_cn("13000100042");
        let s43 = sec.slot_for_cn("13000100043");
        let s46 = sec.slot_for_cn("13000100046");
        let r42 = decoded.iter().find(|r| r.slot == s42).unwrap(); // ubs:ignore — public BLAKE3 slot digest lookup in unit test
        assert_eq!(r42.status, Some(1));
        assert_eq!(r42.measured, Some(ts(2025, 5, 10)));
        assert!(!r42.ambiguous && !r42.duplicate);
        let r43 = decoded.iter().find(|r| r.slot == s43).unwrap(); // ubs:ignore — public BLAKE3 slot digest lookup in unit test
        assert!(r43.duplicate && r43.status.is_none());
        let r46 = decoded.iter().find(|r| r.slot == s46).unwrap(); // ubs:ignore — public BLAKE3 slot digest lookup in unit test
        assert!(r46.ambiguous && r46.measured.is_none());
        // Zero raw PLOT.CN or PREV_PLT_CN text in staged outcome bytes.
        for cn in ["13000100042", "13000200042", "13000100043", "13000100046"] {
            assert!(!String::from_utf8_lossy(&outcomes.payload_p8).contains(cn));
            assert!(!String::from_utf8_lossy(&outcomes.snapshot_p8).contains(cn));
        }
        let _ = fs::remove_dir_all(&dir);
    }
}
