//! FMT-LEDGER-1: exact versioned records, CRC frames and committed heads.
//!
//! These codecs preserve original canonical bytes. They perform structural
//! validation; semantic claim, signature and authority guards belong to the
//! caller that admits a batch for publication.

use fforest_core::{
    ids::*,
    refusal::RefusalCode,
    time::{ForestTime, TimeBounds, TimeEvidence, TimeSource},
};
use std::fmt;

pub const FORMAT_VERSION: u16 = 1;
pub const HEAD_BYTES: usize = 56;

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
#[path = "ledger/apfs.rs"]
pub(crate) mod apfs;
#[path = "ledger/guard.rs"]
pub mod guard;
#[path = "ledger/store.rs"]
pub mod store;
#[path = "ledger/worlds.rs"]
pub mod worlds;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CodecError {
    pub at: usize,
    pub message: String,
}
impl CodecError {
    pub fn new(at: usize, message: impl Into<String>) -> Self {
        Self {
            at,
            message: message.into(),
        }
    }
    pub const fn code(&self) -> RefusalCode {
        RefusalCode(218)
    }
    pub const fn exit_code(&self) -> u8 {
        8
    }
}
impl fmt::Display for CodecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FFOREST-REF-218 DigestMismatch: ledger byte {}: {}",
            self.at, self.message
        )
    }
}
impl std::error::Error for CodecError {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecordKind {
    ClaimCommit,
    Supersede,
    Registration,
    Resolution,
    HumanAct,
    Witness,
    Amend,
    Investigation,
    Settlement,
    SnapshotImport,
    Custom(u16),
}
impl RecordKind {
    pub const fn requires_author(self) -> bool {
        matches!(
            self,
            Self::ClaimCommit | Self::Registration | Self::HumanAct
        )
    }

    /// True if this kind requires `LedgerRecord.author` under `custom_required`
    /// (BD-065, B3D-WP-02a-07: `ClaimCommit`, `Registration`, `HumanAct`, plus any `Custom(n)`
    /// declared `author_required` in its owner crate's `CONTRACT.md`).
    pub fn requires_author_with(self, custom_required: &std::collections::BTreeSet<u16>) -> bool {
        match self {
            Self::Custom(n) => custom_required.contains(&n),
            other => other.requires_author(),
        }
    }

    /// Human-readable record kind name cited by `FFOREST-REF-235 MissingPrincipal`.
    pub fn kind_name(self) -> String {
        match self {
            Self::ClaimCommit => "ClaimCommit".to_owned(),
            Self::Supersede => "Supersede".to_owned(),
            Self::Registration => "Registration".to_owned(),
            Self::Resolution => "Resolution".to_owned(),
            Self::HumanAct => "HumanAct".to_owned(),
            Self::Witness => "Witness".to_owned(),
            Self::Amend => "Amend".to_owned(),
            Self::Investigation => "Investigation".to_owned(),
            Self::Settlement => "Settlement".to_owned(),
            Self::SnapshotImport => "SnapshotImport".to_owned(),
            Self::Custom(n) => format!("Custom({n})"),
        }
    }

    /// Dotted-locator-safe token for `Refusal` construction.
    pub fn locator_token(self) -> String {
        match self {
            Self::Custom(n) => format!("Custom-{n}"),
            other => other.kind_name(),
        }
    }
}

/// Extract every `Custom(<u16>)` record-kind number declared `author_required` in a crate's
/// `CONTRACT.md` (B3D-WP-02a-07, B3D-WP-02b-14).
pub fn parse_author_required_custom_kinds(contract_md: &str) -> std::collections::BTreeSet<u16> {
    let mut out = std::collections::BTreeSet::new();
    for line in contract_md.lines() {
        if !line.contains("author_required") {
            continue;
        }
        let mut rest = line;
        while let Some(pos) = rest.find("Custom(") {
            let after = &rest[pos + "Custom(".len()..];
            if let Some(end) = after.find(')') {
                if let Ok(num) = after[..end].trim().parse::<u16>() {
                    out.insert(num);
                }
                rest = &after[end + 1..];
            } else {
                break;
            }
        }
    }
    out
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LedgerRecord {
    pub cell: LedgerCell,
    pub epoch: u64,
    pub seq: u64,
    pub prev: Digest32,
    pub body: Digest32,
    pub cites: Vec<Digest32>,
    pub kind: RecordKind,
    pub author: Option<Principal>,
    pub recorded: TimeBounds,
}
impl LedgerRecord {
    pub fn validate(&self) -> Result<(), CodecError> {
        if self.epoch == 0 || self.seq == 0 {
            return Err(CodecError::new(
                0,
                "record epoch and sequence must be positive",
            ));
        }
        if self.cites.windows(2).any(|p| p[0] >= p[1]) {
            return Err(CodecError::new(0, "cites must be unique and ascending"));
        }
        TimeBounds::new(self.recorded.lo, self.recorded.hi, self.recorded.evidence)
            .map_err(|e| CodecError::new(0, e.to_string()))?;
        if let Some(author) = &self.author {
            validate_principal(author)?;
        }
        Ok(())
    }
    pub fn digest(&self) -> Result<Digest32, CodecError> {
        record_digest(self)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExpectedHead {
    pub epoch: u64,
    pub seq: u64,
    pub digest: Digest32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CommittedHead {
    cell: LedgerCell,
    epoch: u64,
    seq: u64,
    digest: Digest32,
    crc32c: u32,
}
impl CommittedHead {
    pub fn new(
        cell: LedgerCell,
        epoch: u64,
        seq: u64,
        digest: Digest32,
    ) -> Result<Self, CodecError> {
        if epoch == 0 || (seq == 0 && digest != Digest32([0; 32])) {
            return Err(CodecError::new(
                0,
                "head requires a positive epoch and a zero genesis digest",
            ));
        }
        let mut head = Self {
            cell,
            epoch,
            seq,
            digest,
            crc32c: 0,
        };
        head.crc32c = crc32c(&head_prefix(&head));
        Ok(head)
    }
    pub fn genesis(cell: LedgerCell) -> Self {
        Self::new(cell, 1, 0, Digest32([0; 32])).expect("fixed valid genesis")
    }
    pub const fn cell(self) -> LedgerCell {
        self.cell
    }
    pub const fn epoch(self) -> u64 {
        self.epoch
    }
    pub const fn seq(self) -> u64 {
        self.seq
    }
    pub const fn digest(self) -> Digest32 {
        self.digest
    }
    pub const fn crc32c(self) -> u32 {
        self.crc32c
    }
    pub const fn expected(self) -> ExpectedHead {
        ExpectedHead {
            epoch: self.epoch,
            seq: self.seq,
            digest: self.digest,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SegmentHeader {
    pub world: WorldKind,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Frame {
    len: u32,
    record: Vec<u8>,
    crc32c: u32,
}
impl Frame {
    pub fn new(record: &LedgerRecord) -> Result<Self, CodecError> {
        let record = encode_record(record)?;
        let len = count(record.len())?;
        let mut covered = len.to_le_bytes().to_vec();
        covered.extend_from_slice(&record);
        Ok(Self {
            len,
            record,
            crc32c: crc32c(&covered),
        })
    }
    pub fn record_bytes(&self) -> &[u8] {
        &self.record
    }
    pub const fn crc32c(&self) -> u32 {
        self.crc32c
    }
    pub fn encode(&self) -> Vec<u8> {
        let mut bytes = self.len.to_le_bytes().to_vec();
        bytes.extend_from_slice(&self.record);
        bytes.extend_from_slice(&self.crc32c.to_le_bytes());
        bytes
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, CodecError> {
        let (record, consumed) = decode_frame_prefix(bytes)?;
        if consumed != bytes.len() {
            return Err(CodecError::new(consumed, "trailing frame bytes"));
        }
        Self::new(&record)
    }
}

/// Castagnoli CRC32C, initial and final XOR 0xffffffff.
pub fn crc32c(bytes: &[u8]) -> u32 {
    const fn table() -> [u32; 256] {
        let mut out = [0; 256];
        let mut i = 0;
        while i < 256 {
            let mut n = i as u32;
            let mut bit = 0;
            while bit < 8 {
                n = if n & 1 != 0 {
                    (n >> 1) ^ 0x82f63b78
                } else {
                    n >> 1
                };
                bit += 1;
            }
            out[i] = n;
            i += 1;
        }
        out
    }
    const TABLE: [u32; 256] = table();
    let mut crc = u32::MAX;
    for &byte in bytes {
        crc = TABLE[((crc ^ u32::from(byte)) & 255) as usize] ^ (crc >> 8);
    }
    !crc
}

fn count(value: usize) -> Result<u32, CodecError> {
    u32::try_from(value).map_err(|_| CodecError::new(0, "length exceeds u32 wire representation"))
}
fn string(out: &mut Vec<u8>, value: &str) -> Result<(), CodecError> {
    out.extend_from_slice(&count(value.len())?.to_le_bytes());
    out.extend_from_slice(value.as_bytes());
    Ok(())
}
fn digest(out: &mut Vec<u8>, value: Digest32) {
    out.extend_from_slice(&value.0);
}
fn optional_digest(out: &mut Vec<u8>, value: Option<Digest32>) {
    match value {
        None => out.push(0),
        Some(value) => {
            out.push(1);
            digest(out, value);
        }
    }
}

fn validate_principal(principal: &Principal) -> Result<(), CodecError> {
    let check = |result: Result<(), IdError>| result.map_err(|e| CodecError::new(0, e.to_string()));
    match principal {
        Principal::Model { id, .. } => check(ModelId::new(id.as_str()).map(|_| ())),
        Principal::Agent { session, .. } => check(SessionId::new(session.as_str()).map(|_| ())),
        Principal::Human { person, role } => {
            check(PersonId::new(person.as_str()).map(|_| ()))?;
            check(RoleId::new(role.as_str()).map(|_| ()))
        }
        Principal::Reference {
            institution,
            series,
        } => {
            check(InstitutionId::new(institution.as_str()).map(|_| ()))?;
            check(SeriesId::new(series.as_str()).map(|_| ()))
        }
        Principal::Baseline { id } => check(BaselineId::new(id.as_str()).map(|_| ())),
    }
}
fn write_principal(out: &mut Vec<u8>, principal: &Principal) -> Result<(), CodecError> {
    validate_principal(principal)?;
    match principal {
        Principal::Model { id, version } => {
            out.push(0);
            string(out, id.as_str())?;
            for n in [version.major, version.minor, version.patch] {
                out.extend_from_slice(&n.to_le_bytes());
            }
        }
        Principal::Agent {
            program,
            model,
            version,
            session,
        } => {
            out.push(1);
            for s in [
                program.as_str(),
                model.as_str(),
                version.as_str(),
                session.as_str(),
            ] {
                string(out, s)?;
            }
        }
        Principal::Human { person, role } => {
            out.push(2);
            string(out, person.as_str())?;
            string(out, role.as_str())?;
        }
        Principal::Reference {
            institution,
            series,
        } => {
            out.push(3);
            string(out, institution.as_str())?;
            string(out, series.as_str())?;
        }
        Principal::Baseline { id } => {
            out.push(4);
            string(out, id.as_str())?;
        }
    }
    Ok(())
}

pub fn encode_record(record: &LedgerRecord) -> Result<Vec<u8>, CodecError> {
    record.validate()?;
    let mut out = FORMAT_VERSION.to_le_bytes().to_vec();
    out.extend_from_slice(&record.cell.get().to_le_bytes());
    out.extend_from_slice(&record.epoch.to_le_bytes());
    out.extend_from_slice(&record.seq.to_le_bytes());
    digest(&mut out, record.prev);
    digest(&mut out, record.body);
    out.extend_from_slice(&count(record.cites.len())?.to_le_bytes());
    for &cite in &record.cites {
        digest(&mut out, cite);
    }
    out.push(match record.kind {
        RecordKind::ClaimCommit => 0,
        RecordKind::Supersede => 1,
        RecordKind::Registration => 2,
        RecordKind::Resolution => 3,
        RecordKind::HumanAct => 4,
        RecordKind::Witness => 5,
        RecordKind::Amend => 6,
        RecordKind::Investigation => 7,
        RecordKind::Settlement => 8,
        RecordKind::SnapshotImport => 9,
        RecordKind::Custom(_) => 10,
    });
    if let RecordKind::Custom(n) = record.kind {
        out.extend_from_slice(&n.to_le_bytes());
    }
    match &record.author {
        None => out.push(0),
        Some(author) => {
            out.push(1);
            write_principal(&mut out, author)?;
        }
    }
    out.extend_from_slice(&record.recorded.lo.as_micros().to_le_bytes());
    out.extend_from_slice(&record.recorded.hi.as_micros().to_le_bytes());
    out.push(match record.recorded.evidence.source {
        TimeSource::HostClock => 0,
        TimeSource::Witness => 1,
        TimeSource::Publisher => 2,
        TimeSource::Mirror => 3,
    });
    optional_digest(&mut out, record.recorded.evidence.receipt);
    Ok(out)
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}
impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }
    fn fail(&self, message: impl Into<String>) -> CodecError {
        CodecError::new(self.pos, message)
    }
    fn remaining(&self) -> usize {
        self.bytes.len() - self.pos
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8], CodecError> {
        let end = self
            .pos
            .checked_add(n)
            .ok_or_else(|| self.fail("length overflow"))?;
        let value = self
            .bytes
            .get(self.pos..end)
            .ok_or_else(|| self.fail("truncated data"))?;
        self.pos = end;
        Ok(value)
    }
    fn u8(&mut self) -> Result<u8, CodecError> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, CodecError> {
        Ok(u16::from_le_bytes(
            self.take(2)?.try_into().expect("length checked"),
        ))
    }
    fn u32(&mut self) -> Result<u32, CodecError> {
        Ok(u32::from_le_bytes(
            self.take(4)?.try_into().expect("length checked"),
        ))
    }
    fn u64(&mut self) -> Result<u64, CodecError> {
        Ok(u64::from_le_bytes(
            self.take(8)?.try_into().expect("length checked"),
        ))
    }
    fn time(&mut self) -> Result<ForestTime, CodecError> {
        Ok(ForestTime::from_micros(i64::from_le_bytes(
            self.take(8)?.try_into().expect("length checked"),
        )))
    }
    fn digest(&mut self) -> Result<Digest32, CodecError> {
        Ok(Digest32(self.take(32)?.try_into().expect("length checked")))
    }
    fn option_digest(&mut self) -> Result<Option<Digest32>, CodecError> {
        match self.u8()? {
            0 => Ok(None),
            1 => Ok(Some(self.digest()?)),
            _ => Err(self.fail("invalid Option tag")),
        }
    }
    fn string(&mut self) -> Result<String, CodecError> {
        let n = self.u32()? as usize;
        let at = self.pos;
        std::str::from_utf8(self.take(n)?)
            .map(str::to_owned)
            .map_err(|_| CodecError::new(at, "invalid UTF-8"))
    }
    fn cell(&mut self) -> Result<LedgerCell, CodecError> {
        LedgerCell::new(self.u16()?).map_err(|e| self.fail(e.to_string()))
    }
    fn version(&mut self) -> Result<(), CodecError> {
        let version = self.u16()?;
        if version != FORMAT_VERSION {
            return Err(self.fail(format!("unsupported format version {version}")));
        }
        Ok(())
    }
    fn end(&self) -> Result<(), CodecError> {
        if self.remaining() != 0 {
            Err(self.fail("trailing bytes"))
        } else {
            Ok(())
        }
    }
    fn principal(&mut self) -> Result<Principal, CodecError> {
        let result = match self.u8()? {
            0 => Principal::Model {
                id: ModelId::new(self.string()?).map_err(|e| self.fail(e.to_string()))?,
                version: SemVer {
                    major: self.u16()?,
                    minor: self.u16()?,
                    patch: self.u16()?,
                },
            },
            1 => Principal::Agent {
                program: self.string()?,
                model: self.string()?,
                version: self.string()?,
                session: SessionId::new(self.string()?).map_err(|e| self.fail(e.to_string()))?,
            },
            2 => Principal::Human {
                person: PersonId::new(self.string()?).map_err(|e| self.fail(e.to_string()))?,
                role: RoleId::new(self.string()?).map_err(|e| self.fail(e.to_string()))?,
            },
            3 => Principal::Reference {
                institution: InstitutionId::new(self.string()?)
                    .map_err(|e| self.fail(e.to_string()))?,
                series: SeriesId::new(self.string()?).map_err(|e| self.fail(e.to_string()))?,
            },
            4 => Principal::Baseline {
                id: BaselineId::new(self.string()?).map_err(|e| self.fail(e.to_string()))?,
            },
            _ => return Err(self.fail("unknown Principal tag")),
        };
        Ok(result)
    }
    fn anchor(&mut self) -> Result<Anchor, CodecError> {
        let start = self.pos;
        let n = self.u32()? as usize;
        if n > 8 {
            return Err(self.fail("anchor exceeds the registered cell count"));
        }
        self.take(n * 42)?;
        Anchor::decode(&self.bytes[start..self.pos]).map_err(|e| self.fail(e.to_string()))
    }
    fn world(&mut self) -> Result<WorldKind, CodecError> {
        Ok(match self.u8()? {
            0 => {
                let world = WorldId(self.digest()?);
                let family = FamilyDigest(self.digest()?);
                let seed = self.digest()?;
                let n = self.u32()? as usize;
                if n > self.remaining() / 36 {
                    return Err(self.fail("class count exceeds available bytes"));
                }
                let mut classes = Vec::with_capacity(n);
                for _ in 0..n {
                    let id = self.string()?;
                    let digest = self.digest()?;
                    classes.push(ClassCommitment::new(id, digest));
                }
                let sealer = HostId::new(self.string()?).map_err(|e| self.fail(e.to_string()))?;
                let truth = TruthCommitment::new(family, seed, classes, sealer)
                    .map_err(|e| self.fail(e.to_string()))?;
                WorldKind::Sim { world, truth }
            }
            1 => {
                let at = self.time()?;
                let anchor = self.anchor()?;
                let witness = self.option_digest()?;
                WorldKind::Replay {
                    as_of: AnchorRef::new(AnchorPoint::new(at, anchor, witness)),
                }
            }
            tag @ (2 | 3) => {
                let tenant = TenantId::new(self.string()?).map_err(|e| self.fail(e.to_string()))?;
                if tag == 2 {
                    WorldKind::Shadow { tenant }
                } else {
                    WorldKind::Real { tenant }
                }
            }
            _ => return Err(self.fail("unknown WorldKind tag")),
        })
    }
}

fn read_record_v1(input: &mut Reader<'_>) -> Result<LedgerRecord, CodecError> {
    let cell = input.cell()?;
    let epoch = input.u64()?;
    let seq = input.u64()?;
    let prev = input.digest()?;
    let body = input.digest()?;
    let n = input.u32()? as usize;
    if n > input.remaining() / 32 {
        return Err(input.fail("cite count exceeds available bytes"));
    }
    let mut cites = Vec::with_capacity(n);
    for _ in 0..n {
        cites.push(input.digest()?);
    }
    let kind = match input.u8()? {
        0 => RecordKind::ClaimCommit,
        1 => RecordKind::Supersede,
        2 => RecordKind::Registration,
        3 => RecordKind::Resolution,
        4 => RecordKind::HumanAct,
        5 => RecordKind::Witness,
        6 => RecordKind::Amend,
        7 => RecordKind::Investigation,
        8 => RecordKind::Settlement,
        9 => RecordKind::SnapshotImport,
        10 => RecordKind::Custom(input.u16()?),
        _ => return Err(input.fail("unknown RecordKind tag")),
    };
    let author = match input.u8()? {
        0 => None,
        1 => Some(input.principal()?),
        _ => return Err(input.fail("invalid author Option tag")),
    };
    let lo = input.time()?;
    let hi = input.time()?;
    let source = match input.u8()? {
        0 => TimeSource::HostClock,
        1 => TimeSource::Witness,
        2 => TimeSource::Publisher,
        3 => TimeSource::Mirror,
        _ => return Err(input.fail("unknown TimeSource tag")),
    };
    let receipt = input.option_digest()?;
    let recorded = TimeBounds::new(lo, hi, TimeEvidence { source, receipt })
        .map_err(|e| input.fail(e.to_string()))?;
    let record = LedgerRecord {
        cell,
        epoch,
        seq,
        prev,
        body,
        cites,
        kind,
        author,
        recorded,
    };
    record.validate()?;
    Ok(record)
}
type RecordReader = fn(&mut Reader<'_>) -> Result<LedgerRecord, CodecError>;
const RECORD_READERS: &[(u16, RecordReader)] = &[(1, read_record_v1)];
fn decode_record_with(
    bytes: &[u8],
    readers: &[(u16, RecordReader)],
) -> Result<LedgerRecord, CodecError> {
    let mut input = Reader::new(bytes);
    let version = input.u16()?;
    let decode = readers
        .iter()
        .find(|entry| entry.0 == version)
        .map(|entry| entry.1)
        .ok_or_else(|| input.fail(format!("unsupported record version {version}")))?;
    let record = decode(&mut input)?;
    input.end()?;
    Ok(record)
}
pub fn decode_record(bytes: &[u8]) -> Result<LedgerRecord, CodecError> {
    decode_record_with(bytes, RECORD_READERS)
}
pub fn record_digest(record: &LedgerRecord) -> Result<Digest32, CodecError> {
    Ok(Digest32::derive(
        "FMT-LEDGER-1/record",
        &encode_record(record)?,
    ))
}
pub fn batch_id(records: &[LedgerRecord]) -> Result<Digest32, CodecError> {
    let size = records
        .len()
        .checked_mul(32)
        .ok_or_else(|| CodecError::new(0, "batch length overflow"))?;
    let mut bytes = Vec::with_capacity(size);
    for record in records {
        digest(&mut bytes, record_digest(record)?);
    }
    Ok(Digest32::derive("FMT-LEDGER-1/batch", &bytes))
}
pub fn encode_frame(record: &LedgerRecord) -> Result<Vec<u8>, CodecError> {
    Ok(Frame::new(record)?.encode())
}
pub fn decode_frame_prefix(bytes: &[u8]) -> Result<(LedgerRecord, usize), CodecError> {
    let mut input = Reader::new(bytes);
    let n = input.u32()? as usize;
    let record_bytes = input.take(n)?;
    let covered = input.pos;
    let expected = input.u32()?;
    if crc32c(&bytes[..covered]) != expected {
        return Err(input.fail("frame CRC32C mismatch"));
    }
    Ok((decode_record(record_bytes)?, input.pos))
}

fn head_prefix(head: &CommittedHead) -> Vec<u8> {
    let mut out = FORMAT_VERSION.to_le_bytes().to_vec();
    out.extend_from_slice(&head.cell.get().to_le_bytes());
    out.extend_from_slice(&head.epoch.to_le_bytes());
    out.extend_from_slice(&head.seq.to_le_bytes());
    digest(&mut out, head.digest);
    out
}
pub fn encode_head(head: &CommittedHead) -> Vec<u8> {
    let mut out = head_prefix(head);
    out.extend_from_slice(&head.crc32c.to_le_bytes());
    out
}
pub fn decode_head(bytes: &[u8]) -> Result<CommittedHead, CodecError> {
    if bytes.len() != HEAD_BYTES {
        return Err(CodecError::new(
            0,
            "committed head must be exactly 56 bytes",
        ));
    }
    if crc32c(&bytes[..HEAD_BYTES - 4])
        != u32::from_le_bytes(bytes[HEAD_BYTES - 4..].try_into().expect("fixed size"))
    {
        return Err(CodecError::new(HEAD_BYTES - 4, "head CRC32C mismatch"));
    }
    let mut input = Reader::new(bytes);
    input.version()?;
    let head = CommittedHead::new(input.cell()?, input.u64()?, input.u64()?, input.digest()?)?;
    let checksum = input.u32()?;
    input.end()?;
    if checksum != head.crc32c {
        return Err(input.fail("noncanonical committed head"));
    }
    Ok(head)
}

fn write_world(out: &mut Vec<u8>, world: &WorldKind) -> Result<(), CodecError> {
    match world {
        WorldKind::Sim { world, truth } => {
            out.push(0);
            digest(out, world.0);
            digest(out, truth.family().0);
            digest(out, truth.seed_commit());
            out.extend_from_slice(&count(truth.sealed_classes().len())?.to_le_bytes());
            for class in truth.sealed_classes() {
                string(out, class.id())?;
                digest(out, class.digest());
            }
            string(out, truth.sealer().as_str())?;
        }
        WorldKind::Replay { as_of } => {
            out.push(1);
            out.extend_from_slice(&as_of.at().as_micros().to_le_bytes());
            out.extend_from_slice(&as_of.anchor().encode());
            optional_digest(out, as_of.witness());
        }
        WorldKind::Shadow { tenant } | WorldKind::Real { tenant } => {
            TenantId::new(tenant.as_str()).map_err(|e| CodecError::new(0, e.to_string()))?;
            out.push(if matches!(world, WorldKind::Shadow { .. }) {
                2
            } else {
                3
            });
            string(out, tenant.as_str())?;
        }
    }
    Ok(())
}
pub fn encode_segment_header(world: &WorldKind) -> Result<Vec<u8>, CodecError> {
    let mut out = FORMAT_VERSION.to_le_bytes().to_vec();
    write_world(&mut out, world)?;
    Ok(out)
}
pub fn decode_segment_header_prefix(bytes: &[u8]) -> Result<(SegmentHeader, usize), CodecError> {
    let mut input = Reader::new(bytes);
    input.version()?;
    let world = input.world()?;
    Ok((SegmentHeader { world }, input.pos))
}

#[cfg(test)]
#[path = "ledger/tests.rs"]
mod tests;
