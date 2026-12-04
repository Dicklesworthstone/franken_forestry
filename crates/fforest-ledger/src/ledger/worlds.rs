//! `INV-LEDGER-5` world-kind segregation: Sim, Replay, Shadow, and Real segments never merge
//! across worlds, enforced BOTH at compile time via sealed marker types (`Ledger<W>`, `Segment<W>`)
//! and at runtime via `FFOREST-REF-308 WorldMismatch` (exit 7) before any segment mutation
//! (BD-069; B3D-WP-02a-01, B3D-WP-02a-14).
//!
//! # Compile-time segregation (INV-LEDGER-5)
//!
//! Attempting to pass a `Segment<Sim>` to a `Ledger<Real>` is a compile error:
//!
//! ```compile_fail
//! use fforest_core::ids::{
//!     CELL_EVID, Digest32, FamilyDigest, HostId, TenantId, TruthCommitment, WorldId, WorldKind,
//! };
//! use fforest_ledger::ledger::store::StoreOptions;
//! use fforest_ledger::ledger::worlds::{Ledger, Real, Segment, Sim};
//!
//! let real_world = WorldKind::Real { tenant: TenantId::new("syn-a").unwrap() };
//! let sim_world = WorldKind::Sim {
//!     world: WorldId(Digest32([1; 32])),
//!     truth: TruthCommitment::new(
//!         FamilyDigest(Digest32([2; 32])),
//!         Digest32([3; 32]),
//!         vec![],
//!         HostId::new("syn-sealer").unwrap(),
//!     ).unwrap(),
//! };
//! let mut real_ledger: Ledger<Real> =
//!     Ledger::open("/tmp/nonexistent", CELL_EVID, real_world, StoreOptions::default()).unwrap();
//! let sim_seg: Segment<Sim> = Segment::from_records(sim_world, &[]).unwrap();
//! let _ = real_ledger.import_segment(sim_seg);
//! ```
//!
//! Attempting to pass a `Segment<Shadow>` to a `Ledger<Real>` is a compile error:
//!
//! ```compile_fail
//! use fforest_core::ids::{CELL_EVID, TenantId, WorldKind};
//! use fforest_ledger::ledger::store::StoreOptions;
//! use fforest_ledger::ledger::worlds::{Ledger, Real, Segment, Shadow};
//!
//! let real_world = WorldKind::Real { tenant: TenantId::new("syn-a").unwrap() };
//! let shadow_world = WorldKind::Shadow { tenant: TenantId::new("syn-a").unwrap() };
//! let mut real_ledger: Ledger<Real> =
//!     Ledger::open("/tmp/nonexistent", CELL_EVID, real_world, StoreOptions::default()).unwrap();
//! let shadow_seg: Segment<Shadow> = Segment::from_records(shadow_world, &[]).unwrap();
//! let _ = real_ledger.import_segment(shadow_seg);
//! ```
//!
//! Attempting to pass a `Segment<Replay>` to a `Ledger<Real>` is a compile error:
//!
//! ```compile_fail
//! use fforest_core::ids::{Anchor, AnchorPoint, AnchorRef, CELL_EVID, TenantId, WorldKind};
//! use fforest_core::time::ForestTime;
//! use fforest_ledger::ledger::store::StoreOptions;
//! use fforest_ledger::ledger::worlds::{Ledger, Real, Replay, Segment};
//!
//! let real_world = WorldKind::Real { tenant: TenantId::new("syn-a").unwrap() };
//! let replay_world = WorldKind::Replay {
//!     as_of: AnchorRef::new(AnchorPoint::new(ForestTime::from_micros(0), Anchor::default(), None)),
//! };
//! let mut real_ledger: Ledger<Real> =
//!     Ledger::open("/tmp/nonexistent", CELL_EVID, real_world, StoreOptions::default()).unwrap();
//! let replay_seg: Segment<Replay> = Segment::from_records(replay_world, &[]).unwrap();
//! let _ = real_ledger.import_segment(replay_seg);
//! ```

use crate::ledger::store::StoreOptions;
use crate::ledger::{
    LedgerRecord, SegmentHeader, decode_frame_prefix, decode_segment_header_prefix, encode_frame,
    encode_segment_header,
};
use fforest_core::ids::{LedgerCell, WorldKind};
use fforest_core::refusal::{Refusal, RefusalCode, RefusalError, row};
use std::fmt;
use std::marker::PhantomData;
use std::path::{Path, PathBuf};

/// Sealed marker trait for the four `WorldKind` variants. No cross-world conversion exists.
mod sealed {
    pub trait Sealed {}
    impl Sealed for super::Sim {}
    impl Sealed for super::Replay {}
    impl Sealed for super::Shadow {}
    impl Sealed for super::Real {}
}

pub trait WorldMarker: sealed::Sealed + Copy + fmt::Debug + 'static {
    const NAME: &'static str;
    const TAG: u8;
    fn matches(world: &WorldKind) -> bool;
}

/// Compile-time marker for `WorldKind::Sim`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Sim;
/// Compile-time marker for `WorldKind::Replay`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Replay;
/// Compile-time marker for `WorldKind::Shadow`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Shadow;
/// Compile-time marker for `WorldKind::Real`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Real;

impl WorldMarker for Sim {
    const NAME: &'static str = "Sim";
    const TAG: u8 = 0;
    fn matches(world: &WorldKind) -> bool {
        matches!(world, WorldKind::Sim { .. })
    }
}

impl WorldMarker for Replay {
    const NAME: &'static str = "Replay";
    const TAG: u8 = 1;
    fn matches(world: &WorldKind) -> bool {
        matches!(world, WorldKind::Replay { .. })
    }
}

impl WorldMarker for Shadow {
    const NAME: &'static str = "Shadow";
    const TAG: u8 = 2;
    fn matches(world: &WorldKind) -> bool {
        matches!(world, WorldKind::Shadow { .. })
    }
}

impl WorldMarker for Real {
    const NAME: &'static str = "Real";
    const TAG: u8 = 3;
    fn matches(world: &WorldKind) -> bool {
        matches!(world, WorldKind::Real { .. })
    }
}

/// Human-readable description of a `WorldKind` included in `FFOREST-REF-308` refusal messages.
pub fn describe_world(world: &WorldKind) -> String {
    match world {
        WorldKind::Sim { world, truth } => {
            format!("Sim(world={}, family={})", world.0, truth.family().0)
        }
        WorldKind::Replay { as_of } => {
            format!(
                "Replay(at={}, anchor={})",
                as_of.at().as_micros(),
                as_of.anchor().digest()
            )
        }
        WorldKind::Shadow { tenant } => format!("Shadow(tenant={})", tenant.as_str()),
        WorldKind::Real { tenant } => format!("Real(tenant={})", tenant.as_str()),
    }
}

/// Error returned by world-segregated ledger and segment operations.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorldError {
    pub code: RefusalCode,
    pub exit: u8,
    pub locator: String,
    pub message: String,
}

impl WorldError {
    pub fn refused(
        code: u16,
        exit: u8,
        locator: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        let rc = RefusalCode(code);
        Self {
            code: rc,
            exit: row(rc).map_or(exit, |r| r.exit.0),
            locator: locator.into(),
            message: message.into(),
        }
    }

    pub fn world_mismatch(message: impl Into<String>) -> Self {
        Self::refused(308, 7, "ledger.world", message)
    }

    pub fn digest_mismatch(message: impl Into<String>) -> Self {
        Self::refused(218, 8, "ledger.segment", message)
    }

    pub fn as_refusal(&self) -> Result<Refusal, RefusalError> {
        Refusal::at(self.code, &self.locator)
    }
}

impl fmt::Display for WorldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for WorldError {}

/// Decode a standalone segment header, refusing `FFOREST-REF-218` (exit 8) on bad version,
/// out-of-range world tag (`>= 4`), truncation, or trailing bytes BEFORE any world comparison.
pub fn decode_segment_header_exact(bytes: &[u8]) -> Result<SegmentHeader, WorldError> {
    let (header, used) = decode_segment_header_prefix(bytes)
        .map_err(|e| WorldError::digest_mismatch(e.to_string()))?;
    if used != bytes.len() {
        return Err(WorldError::digest_mismatch(format!(
            "trailing {} bytes after segment header",
            bytes.len() - used
        )));
    }
    Ok(header)
}

/// Runtime full-value `WorldKind` comparison (INV-LEDGER-5, B3D-WP-02a-14).
/// Any difference — across variants, tenants, `WorldId`, `TruthCommitment`, or `AnchorRef` —
/// refuses `FFOREST-REF-308 WorldMismatch` (exit 7) naming both the ledger's and segment's world.
pub fn check_world_match(
    ledger_world: &WorldKind,
    segment_world: &WorldKind,
) -> Result<(), WorldError> {
    if ledger_world != segment_world {
        return Err(WorldError::world_mismatch(format!(
            "segment world {} cannot merge into ledger world {} (INV-LEDGER-5)",
            describe_world(segment_world),
            describe_world(ledger_world),
        )));
    }
    Ok(())
}

/// Decode complete raw segment bytes (header + zero or more CRC-checked frames), refusing `218`
/// on any malformed header or frame before any world comparison.
pub fn decode_segment_raw(bytes: &[u8]) -> Result<(WorldKind, Vec<LedgerRecord>), WorldError> {
    let (header, mut pos) = decode_segment_header_prefix(bytes)
        .map_err(|e| WorldError::digest_mismatch(e.to_string()))?;
    let mut records = Vec::new();
    while pos < bytes.len() {
        let (rec, used) = decode_frame_prefix(&bytes[pos..])
            .map_err(|e| WorldError::digest_mismatch(e.to_string()))?;
        records.push(rec);
        pos += used;
    }
    Ok((header.world, records))
}

/// A world-typed FMT-LEDGER-1 segment carrying its exact `WorldKind` header and canonical bytes.
/// No conversion exists between `Segment<Sim>`, `Segment<Replay>`, `Segment<Shadow>`, and
/// `Segment<Real>`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Segment<W: WorldMarker> {
    world: WorldKind,
    bytes: Vec<u8>,
    _marker: PhantomData<W>,
}

impl<W: WorldMarker> Segment<W> {
    /// Construct a typed `Segment<W>` from a matching `WorldKind` and ordered `LedgerRecord`s.
    pub fn from_records(world: WorldKind, records: &[LedgerRecord]) -> Result<Self, WorldError> {
        if !W::matches(&world) {
            return Err(WorldError::world_mismatch(format!(
                "Segment<{}> requires a {} WorldKind, got {}",
                W::NAME,
                W::NAME,
                describe_world(&world)
            )));
        }
        let mut bytes = encode_segment_header(&world)
            .map_err(|e| WorldError::digest_mismatch(e.to_string()))?;
        for rec in records {
            let frame =
                encode_frame(rec).map_err(|e| WorldError::digest_mismatch(e.to_string()))?;
            bytes.extend_from_slice(&frame);
        }
        Ok(Self {
            world,
            bytes,
            _marker: PhantomData,
        })
    }

    /// Decode untyped segment bytes into a `Segment<W>`, refusing `218` on malformed bytes and
    /// `308` if the header's `WorldKind` does not match `W`.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self, WorldError> {
        let (world, _) = decode_segment_raw(&bytes)?;
        if !W::matches(&world) {
            return Err(WorldError::world_mismatch(format!(
                "expected {} segment, found {}",
                W::NAME,
                describe_world(&world)
            )));
        }
        Ok(Self {
            world,
            bytes,
            _marker: PhantomData,
        })
    }

    pub fn world(&self) -> &WorldKind {
        &self.world
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// A world-segregated ledger handle bound to one explicit `WorldKind` matching `W`.
/// Opening without an explicit `WorldKind` is refused (`308`); the handle never defaults to Real.
#[derive(Clone, Debug)]
pub struct Ledger<W: WorldMarker> {
    base: PathBuf,
    cell: LedgerCell,
    world: WorldKind,
    options: StoreOptions,
    _marker: PhantomData<W>,
}

impl<W: WorldMarker> Ledger<W> {
    /// Open a world-typed ledger handle. Refuses `308` if `world` does not match `W`.
    pub fn open(
        base: impl AsRef<Path>,
        cell: LedgerCell,
        world: WorldKind,
        options: StoreOptions,
    ) -> Result<Self, WorldError> {
        if !W::matches(&world) {
            return Err(WorldError::world_mismatch(format!(
                "Ledger<{}> requires a {} WorldKind, got {}",
                W::NAME,
                W::NAME,
                describe_world(&world)
            )));
        }
        Ok(Self {
            base: base.as_ref().to_owned(),
            cell,
            world,
            options,
            _marker: PhantomData,
        })
    }

    /// Open a world-typed ledger handle from an optional `WorldKind`. Passing `None` always
    /// refuses `FFOREST-REF-308` (no implicit Real).
    pub fn open_optional(
        base: impl AsRef<Path>,
        cell: LedgerCell,
        world: Option<WorldKind>,
        options: StoreOptions,
    ) -> Result<Self, WorldError> {
        let Some(world) = world else {
            return Err(WorldError::world_mismatch(format!(
                "Ledger<{}> cannot open without an explicit WorldKind (no implicit Real)",
                W::NAME
            )));
        };
        Self::open(base, cell, world, options)
    }

    pub fn base(&self) -> &Path {
        &self.base
    }

    pub fn cell(&self) -> LedgerCell {
        self.cell
    }

    pub fn world(&self) -> &WorldKind {
        &self.world
    }

    pub fn options(&self) -> &StoreOptions {
        &self.options
    }

    /// Type-checked segment import: only accepts `Segment<W>` (so `Segment<Sim>`, `Segment<Shadow>`,
    /// and `Segment<Replay>` cannot type-check for `Ledger<Real>`), AND verifies full `WorldKind`
    /// equality (tenants, `WorldId`, `TruthCommitment`, `AnchorRef`) refusing `308` before mutation.
    pub fn import_segment(&mut self, seg: Segment<W>) -> Result<Vec<LedgerRecord>, WorldError> {
        self.import_segment_bytes(seg.as_bytes())
    }

    /// Runtime segment-bytes import for untyped bytes arriving from disk, network, or restore.
    /// Decodes header/frames FIRST (`218` on malformed bytes or bad tag), then checks full
    /// `WorldKind` equality (`308` exit 7 naming both worlds) before any mutation.
    pub fn import_segment_bytes(&mut self, raw: &[u8]) -> Result<Vec<LedgerRecord>, WorldError> {
        let (seg_world, records) = decode_segment_raw(raw)?;
        check_world_match(&self.world, &seg_world)?;
        Ok(records)
    }
}

/// Open an untyped `WorldKind` slot without ever defaulting to `Real`: `None` refuses `308`.
pub fn require_explicit_world(world: Option<WorldKind>) -> Result<WorldKind, WorldError> {
    world.ok_or_else(|| {
        WorldError::world_mismatch(
            "opening a ledger requires an explicit WorldKind; implicit Real is refused",
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::{CommittedHead, RecordKind, encode_head, record_digest};
    use fforest_core::ids::{
        Anchor, AnchorPoint, AnchorRef, CELL_EVID, CELL_FCST, ClassCommitment, Digest32,
        FamilyDigest, HostId, TenantId, TruthCommitment, WorldId,
    };
    use fforest_core::lift::philox::philox4x32_10;
    use fforest_core::sha256::sha256;
    use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

    fn scratch_dir(tag: &str) -> PathBuf {
        let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/worlds-tests");
        fs::create_dir_all(&parent).unwrap();
        loop {
            let candidate = parent.join(format!(
                "{tag}-{}-{}",
                std::process::id(),
                NEXT_DIR.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&candidate) {
                Ok(()) => return candidate,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("mkdir: {e}"),
            }
        }
    }

    fn sim_world(id_byte: u8, family_byte: u8) -> WorldKind {
        WorldKind::Sim {
            world: WorldId(Digest32([id_byte; 32])),
            truth: TruthCommitment::new(
                FamilyDigest(Digest32([family_byte; 32])),
                Digest32([0x33; 32]),
                vec![ClassCommitment::new("growth", Digest32([0x44; 32]))],
                HostId::new("syn-sealer").unwrap(),
            )
            .unwrap(),
        }
    }

    fn replay_world(at_us: i64) -> WorldKind {
        WorldKind::Replay {
            as_of: AnchorRef::new(AnchorPoint::new(
                ForestTime::from_micros(at_us),
                Anchor::new(vec![(CELL_EVID, 2, Digest32([0x55; 32]))]).unwrap(),
                Some(Digest32([0x66; 32])),
            )),
        }
    }

    fn shadow_world(tenant: &str) -> WorldKind {
        WorldKind::Shadow {
            tenant: TenantId::new(tenant).unwrap(),
        }
    }

    fn real_world(tenant: &str) -> WorldKind {
        WorldKind::Real {
            tenant: TenantId::new(tenant).unwrap(),
        }
    }

    fn sample_record(seq: u64, prev: Digest32) -> LedgerRecord {
        LedgerRecord {
            cell: CELL_EVID,
            epoch: 1,
            seq,
            prev,
            body: Digest32([seq as u8; 32]),
            cites: Vec::new(),
            kind: RecordKind::Resolution,
            author: None,
            recorded: TimeBounds::new(
                ForestTime::from_micros(1_780_000_000_000_000),
                ForestTime::from_micros(1_780_000_000_000_000),
                TimeEvidence {
                    source: TimeSource::HostClock,
                    receipt: None,
                },
            )
            .unwrap(),
        }
    }

    /// Write a committed single-record ledger on disk and return `(head_path, seg_path)`.
    fn seed_ledger_files(dir: &Path, world: &WorldKind) -> (PathBuf, PathBuf) {
        let cell_dir = dir.join("ledger").join(CELL_EVID.get().to_string());
        let seg_dir = cell_dir.join("segments");
        fs::create_dir_all(&seg_dir).unwrap();
        let rec = sample_record(1, Digest32([0; 32]));
        let mut seg = encode_segment_header(world).unwrap();
        seg.extend_from_slice(&encode_frame(&rec).unwrap());
        let seg_path = seg_dir.join("00000000000000000001.seg");
        fs::write(&seg_path, &seg).unwrap();
        let head = CommittedHead::new(CELL_EVID, 1, 1, record_digest(&rec).unwrap()).unwrap();
        let head_path = cell_dir.join("head");
        fs::write(&head_path, encode_head(&head)).unwrap();
        (head_path, seg_path)
    }

    mod worlds {
        use super::*;

        #[test]
        fn sim_into_real_refused() {
            let dir = scratch_dir("sim-into-real");
            let rw = real_world("syn-a");
            let (head_path, seg_path) = seed_ledger_files(&dir, &rw);
            let head_sha_before = sha256(&fs::read(&head_path).unwrap());
            let seg_sha_before = sha256(&fs::read(&seg_path).unwrap());

            let mut real_ledger =
                Ledger::<Real>::open(&dir, CELL_EVID, rw, StoreOptions::default()).unwrap();
            let sim_seg =
                Segment::<Sim>::from_records(sim_world(1, 2), &[sample_record(1, Digest32([0; 32]))])
                    .unwrap();
            let err = real_ledger
                .import_segment_bytes(sim_seg.as_bytes())
                .unwrap_err();
            assert_eq!((err.code.0, err.exit), (308, 7));
            assert!(err.message.contains("Sim"));
            assert!(err.message.contains("Real"));
            assert_eq!(sha256(&fs::read(&head_path).unwrap()), head_sha_before);
            assert_eq!(sha256(&fs::read(&seg_path).unwrap()), seg_sha_before);
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn shadow_into_real_refused() {
            let dir = scratch_dir("shadow-into-real");
            let rw = real_world("syn-a");
            let (head_path, seg_path) = seed_ledger_files(&dir, &rw);
            let head_sha_before = sha256(&fs::read(&head_path).unwrap());
            let seg_sha_before = sha256(&fs::read(&seg_path).unwrap());

            let mut real_ledger =
                Ledger::<Real>::open(&dir, CELL_EVID, rw, StoreOptions::default()).unwrap();
            let shadow_seg = Segment::<Shadow>::from_records(
                shadow_world("syn-a"),
                &[sample_record(1, Digest32([0; 32]))],
            )
            .unwrap();
            let err = real_ledger
                .import_segment_bytes(shadow_seg.as_bytes())
                .unwrap_err();
            assert_eq!((err.code.0, err.exit), (308, 7));
            assert!(err.message.contains("Shadow"));
            assert!(err.message.contains("Real"));
            assert_eq!(sha256(&fs::read(&head_path).unwrap()), head_sha_before);
            assert_eq!(sha256(&fs::read(&seg_path).unwrap()), seg_sha_before);
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn replay_into_real_refused() {
            let dir = scratch_dir("replay-into-real");
            let rw = real_world("syn-a");
            let (head_path, seg_path) = seed_ledger_files(&dir, &rw);
            let head_sha_before = sha256(&fs::read(&head_path).unwrap());
            let seg_sha_before = sha256(&fs::read(&seg_path).unwrap());

            let mut real_ledger =
                Ledger::<Real>::open(&dir, CELL_EVID, rw, StoreOptions::default()).unwrap();
            let replay_seg = Segment::<Replay>::from_records(
                replay_world(1_780_000_000_000_000),
                &[sample_record(1, Digest32([0; 32]))],
            )
            .unwrap();
            let err = real_ledger
                .import_segment_bytes(replay_seg.as_bytes())
                .unwrap_err();
            assert_eq!((err.code.0, err.exit), (308, 7));
            assert!(err.message.contains("Replay"));
            assert!(err.message.contains("Real"));
            assert_eq!(sha256(&fs::read(&head_path).unwrap()), head_sha_before);
            assert_eq!(sha256(&fs::read(&seg_path).unwrap()), seg_sha_before);
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn real_tenant_mismatch_refused() {
            let dir = scratch_dir("real-tenant-mismatch");
            let mut ledger_b = Ledger::<Real>::open(
                &dir,
                CELL_EVID,
                real_world("syn-b"),
                StoreOptions::default(),
            )
            .unwrap();
            let seg_a = Segment::<Real>::from_records(
                real_world("syn-a"),
                &[sample_record(1, Digest32([0; 32]))],
            )
            .unwrap();
            // Even with matching compile-time marker `Real`, tenant mismatch refuses 308!
            let err = ledger_b.import_segment(seg_a).unwrap_err();
            assert_eq!((err.code.0, err.exit), (308, 7));
            assert!(err.message.contains("syn-a"));
            assert!(err.message.contains("syn-b"));
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn no_implicit_real() {
            let dir = scratch_dir("no-implicit-real");
            let err =
                Ledger::<Real>::open_optional(&dir, CELL_EVID, None, StoreOptions::default())
                    .unwrap_err();
            assert_eq!((err.code.0, err.exit), (308, 7));
            let err2 = require_explicit_world(None).unwrap_err();
            assert_eq!((err2.code.0, err2.exit), (308, 7));
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn tag_roundtrip() {
            let cases: [(u8, &str, WorldKind); 4] = [
                (0, "world_sim", WorldKind::Sim {
                    world: WorldId(Digest32([1; 32])),
                    truth: TruthCommitment::new(
                        FamilyDigest(Digest32([2; 32])),
                        Digest32([3; 32]),
                        vec![ClassCommitment::new("class-a", Digest32([4; 32]))],
                        HostId::new("host-1").unwrap(),
                    )
                    .unwrap(),
                }),
                (1, "world_replay", WorldKind::Replay {
                    as_of: AnchorRef::new(AnchorPoint::new(
                        ForestTime::from_micros(-1234),
                        Anchor::new(vec![
                            (CELL_EVID, 2, Digest32([5; 32])),
                            (CELL_FCST, 7, Digest32([6; 32])),
                        ])
                        .unwrap(),
                        Some(Digest32([7; 32])),
                    )),
                }),
                (2, "world_shadow", WorldKind::Shadow {
                    tenant: TenantId::new("tenant-1").unwrap(),
                }),
                (3, "world_real", WorldKind::Real {
                    tenant: TenantId::new("tenant-1").unwrap(),
                }),
            ];
            let fixtures_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ledger");
            for (expected_tag, fixture_name, world) in cases {
                let bytes = encode_segment_header(&world).unwrap();
                assert_eq!(&bytes[0..2], &1u16.to_le_bytes());
                assert_eq!(bytes[2], expected_tag);
                let decoded = decode_segment_header_exact(&bytes).unwrap();
                assert_eq!(decoded.world, world);
                let golden_path = fixtures_dir.join(format!("{fixture_name}.bin"));
                if golden_path.exists() {
                    let golden = fs::read(&golden_path).unwrap();
                    assert_eq!(bytes, golden, "golden mismatch for {fixture_name}");
                }
            }
        }

        #[test]
        fn bad_tag_218() {
            let dir = scratch_dir("bad-tag-218");
            let mut ledger = Ledger::<Real>::open(
                &dir,
                CELL_EVID,
                real_world("syn-a"),
                StoreOptions::default(),
            )
            .unwrap();
            let valid = encode_segment_header(&real_world("syn-a")).unwrap();

            // Tag 4 -> 218 before any comparison
            let mut tag4 = valid.clone();
            tag4[2] = 4;
            let err_tag = decode_segment_header_exact(&tag4).unwrap_err();
            assert_eq!((err_tag.code.0, err_tag.exit), (218, 8));
            let err_imp = ledger.import_segment_bytes(&tag4).unwrap_err();
            assert_eq!((err_imp.code.0, err_imp.exit), (218, 8));

            // Short header -> 218
            let err_short = decode_segment_header_exact(&valid[..valid.len() - 1]).unwrap_err();
            assert_eq!((err_short.code.0, err_short.exit), (218, 8));

            // Trailing header byte -> 218
            let mut trailing = valid.clone();
            trailing.push(0x00);
            let err_trail = decode_segment_header_exact(&trailing).unwrap_err();
            assert_eq!((err_trail.code.0, err_trail.exit), (218, 8));
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn sim_into_sim_same_world_ok() {
            let dir = scratch_dir("sim-same-ok");
            let sw = sim_world(1, 2);
            let mut ledger =
                Ledger::<Sim>::open(&dir, CELL_EVID, sw.clone(), StoreOptions::default()).unwrap();
            let rec = sample_record(1, Digest32([0; 32]));
            let seg = Segment::<Sim>::from_records(sw, std::slice::from_ref(&rec)).unwrap();
            let imported = ledger.import_segment(seg).unwrap();
            assert_eq!(imported, vec![rec]);
            let _ = fs::remove_dir_all(&dir);
        }

        #[test]
        fn sim_into_sim_other_world_refused() {
            let dir = scratch_dir("sim-other-refused");
            let sw1 = sim_world(1, 2);
            let sw_diff_truth = sim_world(1, 9);
            let sw_diff_id = sim_world(2, 2);
            let mut ledger =
                Ledger::<Sim>::open(&dir, CELL_EVID, sw1, StoreOptions::default()).unwrap();
            for other in [sw_diff_truth, sw_diff_id] {
                let seg = Segment::<Sim>::from_records(other, &[]).unwrap();
                let err = ledger.import_segment(seg).unwrap_err();
                assert_eq!((err.code.0, err.exit), (308, 7));
            }
            let _ = fs::remove_dir_all(&dir);
        }
    }

    mod prop {
        use super::*;

        #[test]
        fn only_equal_worlds_merge() {
            let pool = [
                sim_world(1, 2),
                sim_world(1, 3),
                sim_world(2, 2),
                replay_world(100),
                replay_world(200),
                shadow_world("syn-a"),
                shadow_world("syn-b"),
                real_world("syn-a"),
                real_world("syn-b"),
            ];
            for trial in 0u32..128 {
                let r = philox4x32_10([trial, 0, 0, 0], [0x69, 0x05]);
                let w1 = &pool[(r[0] as usize) % pool.len()];
                let w2 = &pool[(r[1] as usize) % pool.len()];
                let res = check_world_match(w1, w2);
                if w1 == w2 {
                    assert!(res.is_ok(), "equal worlds must merge: {w1:?}");
                } else {
                    let err = res.unwrap_err();
                    assert_eq!((err.code.0, err.exit), (308, 7));
                }
            }
        }
    }
}
