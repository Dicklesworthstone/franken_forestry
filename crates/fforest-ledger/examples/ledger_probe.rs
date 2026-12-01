//! Process-level probe for the durable journal, not a registered fforest verb.
//!
//! This harness uses only the `ledger-probe` Shadow world, CELL_EVID and a
//! caller guard admitting Custom(65535) fixture records. Recorded time is the
//! fixed fixture point 1000us so retries reproduce immutable record identities.
//! It does not issue a storage-admission certificate or claim real-world authority.
//! Write commands require the caller's recorded ext4 storage-evidence digest.
//!
//! ledger_probe head STORE
//! ledger_probe records STORE
//! ledger_probe init STORE STORAGE_EVIDENCE
//! ledger_probe recover STORE STORAGE_EVIDENCE
//! ledger_probe takeover STORE STORAGE_EVIDENCE EPOCH SEQ DIGEST
//! ledger_probe append STORE STORAGE_EVIDENCE EPOCH SEQ DIGEST INPUT COUNT [KILL_POINT]
//!
//! Optional KILL_POINT exits immediately with status 86 at a named publication
//! boundary, without unwinding or running file destructors. See e2e/ledger.sh.

use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::ids::{CELL_EVID, Digest32, TenantId, WorldKind};
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_ledger::cas::{CasStore, StoreError as CasError};
use fforest_ledger::ledger::store::{
    CellJournal, CommitPoint, GuardContext, StorageModel, StoreError, StoreOptions,
};
use fforest_ledger::ledger::{CodecError, CommittedHead, ExpectedHead, LedgerRecord, RecordKind};
use std::fs::File;
use std::io::{self, Write};
use std::process::ExitCode;

struct Failure {
    code: Option<u16>,
    exit: u8,
    message: String,
}
impl From<StoreError> for Failure {
    fn from(error: StoreError) -> Self {
        Self {
            code: error.code().map(|code| code.0),
            exit: error.exit_code(),
            message: error.to_string(),
        }
    }
}
impl From<CasError> for Failure {
    fn from(error: CasError) -> Self {
        Self {
            code: error.code(),
            exit: error.exit_code(),
            message: error.to_string(),
        }
    }
}
impl From<CodecError> for Failure {
    fn from(error: CodecError) -> Self {
        Self {
            code: Some(error.code().0),
            exit: error.exit_code(),
            message: error.to_string(),
        }
    }
}
fn usage(message: impl Into<String>) -> Failure {
    Failure {
        code: Some(110),
        exit: 2,
        message: message.into(),
    }
}
fn digest(value: &str) -> Result<Digest32, Failure> {
    value
        .parse()
        .map_err(|_| usage("digest must contain exactly 64 lowercase hexadecimal characters"))
}
fn integer(value: &str) -> Result<u64, Failure> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(usage("expected a nonnegative decimal u64"));
    }
    value.parse().map_err(|_| usage("integer exceeds u64"))
}
fn world() -> WorldKind {
    WorldKind::Shadow {
        tenant: TenantId::new("ledger-probe").expect("fixed valid slug"),
    }
}
fn head_value(head: CommittedHead) -> Value {
    Value::object([
        ("cell", head.cell().to_value()),
        ("epoch", head.epoch().to_value()),
        ("seq", head.seq().to_value()),
        ("digest", head.digest().to_value()),
    ])
}
fn optional_head(head: Option<CommittedHead>) -> Value {
    head.map_or(Value::Null, head_value)
}
fn expected(args: &[String]) -> Result<ExpectedHead, Failure> {
    Ok(ExpectedHead {
        epoch: integer(&args[3])?,
        seq: integer(&args[4])?,
        digest: digest(&args[5])?,
    })
}
fn kill_point(value: &str) -> Result<CommitPoint, Failure> {
    match value {
        "cas-durable" => Ok(CommitPoint::CasDurable),
        "frame-appended" => Ok(CommitPoint::FrameAppended),
        "segment-synced" => Ok(CommitPoint::SegmentDirectorySynced),
        "temporary-head-synced" => Ok(CommitPoint::TemporaryHeadSynced),
        "head-renamed" => Ok(CommitPoint::HeadRenamed),
        "head-directory-synced" => Ok(CommitPoint::HeadDirectorySynced),
        "acknowledged" => Ok(CommitPoint::Acknowledged),
        _ => Err(usage("unknown KILL_POINT")),
    }
}
fn fixture_guard(context: &GuardContext<'_>) -> Result<(), StoreError> {
    if context.world != &world()
        || context
            .records
            .iter()
            .any(|record| record.kind != RecordKind::Custom(u16::MAX) || record.author.is_some())
    {
        return Err(StoreError::refused(
            218,
            8,
            "probe guard accepts only its own Shadow fixture records",
        ));
    }
    Ok(())
}
fn run(args: &[String]) -> Result<Value, Failure> {
    let operation = args.first().map(String::as_str).unwrap_or("");
    let valid = match operation {
        "head" | "records" => args.len() == 2,
        "init" | "recover" => args.len() == 3,
        "takeover" => args.len() == 6,
        "append" => matches!(args.len(), 8 | 9),
        _ => false,
    };
    if !valid {
        return Err(usage(
            "usage: ledger_probe head|records STORE; init|recover STORE STORAGE_EVIDENCE; takeover STORE STORAGE_EVIDENCE EPOCH SEQ DIGEST; append STORE STORAGE_EVIDENCE EPOCH SEQ DIGEST INPUT COUNT [KILL_POINT]",
        ));
    }
    let mut options = StoreOptions::default();
    if !matches!(operation, "head" | "records") {
        options.storage_model = StorageModel::RecordedExt4LinuxX86_64 {
            evidence: digest(&args[2])?,
        };
    }
    let mut journal = CellJournal::open(&args[1], CELL_EVID, world(), options)?;
    match operation {
        "head" => Ok(optional_head(journal.head()?)),
        "records" => {
            let mut rows = Vec::new();
            for record in journal.records()? {
                rows.push(Value::object([
                    ("seq", record.seq.to_value()),
                    ("epoch", record.epoch.to_value()),
                    ("digest", record.digest()?.to_value()),
                    ("body", record.body.to_value()),
                ]));
            }
            Ok(Value::Array(rows))
        }
        "init" => Ok(head_value(journal.genesis()?)),
        "recover" => Ok(optional_head(journal.recover()?)),
        "takeover" => Ok(head_value(journal.takeover(expected(args)?)?)),
        "append" => {
            let expected = expected(args)?;
            let count = integer(&args[7])?;
            if !(1..=64).contains(&count) {
                return Err(usage("probe COUNT must be in 1..=64"));
            }
            let crash = args.get(8).map(|value| kill_point(value)).transpose()?;
            journal.check_write_admission()?;
            let input = File::open(&args[6]).map_err(|error| Failure {
                code: None,
                exit: 5,
                message: format!("cannot open input: {error}"),
            })?;
            let body = CasStore::open(&args[1])?.put(input)?.root;
            let mut records = Vec::new();
            let mut previous = expected.digest;
            for offset in 1..=count {
                let seq = expected
                    .seq
                    .checked_add(offset)
                    .ok_or_else(|| usage("batch sequence exceeds u64"))?;
                let record = LedgerRecord {
                    cell: CELL_EVID,
                    epoch: expected.epoch,
                    seq,
                    prev: previous,
                    body,
                    cites: Vec::new(),
                    kind: RecordKind::Custom(u16::MAX),
                    author: None,
                    recorded: TimeBounds::new(
                        ForestTime::from_micros(1000),
                        ForestTime::from_micros(1000),
                        TimeEvidence {
                            source: TimeSource::HostClock,
                            receipt: None,
                        },
                    )
                    .expect("fixed valid time bounds"),
                };
                previous = record.digest()?;
                records.push(record);
            }
            let anchor = journal.anchor()?;
            let receipt =
                journal.append_observed(expected, &anchor, &records, fixture_guard, |point| {
                    if crash == Some(point) {
                        std::process::exit(86);
                    }
                    Ok(())
                })?;
            Ok(Value::object([
                ("head", head_value(receipt.head)),
                ("batch", receipt.batch.to_value()),
                ("replayed", Value::Bool(receipt.replayed)),
            ]))
        }
        _ => unreachable!("operation was checked"),
    }
}
fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (data, status, code, exit) = match run(&args) {
        Ok(data) => (data, "Ok", None, 0),
        Err(error) => {
            eprintln!("{}", error.message);
            (Value::Null, "Refused", error.code, error.exit)
        }
    };
    let envelope = Value::object([
        (
            "op",
            Value::str(args.first().map(String::as_str).unwrap_or("unknown")),
        ),
        ("status", Value::str(status)),
        ("data", data),
        (
            "code",
            code.map_or(Value::Null, |code| Value::Int(i128::from(code))),
        ),
        ("exit", Value::Int(i128::from(exit))),
    ]);
    let mut bytes = canonical::encode(&envelope).expect("probe output is canonical data");
    bytes.push(b'\n');
    if let Err(error) = io::stdout().lock().write_all(&bytes) {
        eprintln!("cannot write probe result: {error}");
        return ExitCode::from(5);
    }
    ExitCode::from(exit)
}
