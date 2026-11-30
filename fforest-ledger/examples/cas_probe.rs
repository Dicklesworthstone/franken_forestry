//! Direct library probe for BD-061; this is not an fforest CLI verb.
//!
//! cargo run -p fforest-ledger --example cas_probe -- put STORE INPUT
//! cargo run -p fforest-ledger --example cas_probe -- put-zero STORE LENGTH
//! cargo run -p fforest-ledger --example cas_probe -- get STORE ROOT OUTPUT MAX_BYTES
//! cargo run -p fforest-ledger --example cas_probe -- verify STORE ROOT MAX_BYTES
//!
//! One canonical NDJSON result is written to stdout. Diagnostic details go to
//! stderr. get opens its output only after the complete tree has verified.

use fforest_core::canonical::{self, Value};
use fforest_core::ids::Digest32;
use fforest_ledger::cas::{CasStore, StoreError};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::ExitCode;

struct Failure {
    code: Option<u16>,
    exit: u8,
    why: String,
}
impl From<StoreError> for Failure {
    fn from(error: StoreError) -> Self {
        Self {
            code: error.code(),
            exit: error.exit_code(),
            why: error.to_string(),
        }
    }
}
fn usage(why: impl Into<String>) -> Failure {
    Failure {
        code: Some(110),
        exit: 2,
        why: why.into(),
    }
}
fn integer(value: &str) -> Result<u64, Failure> {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(usage("LENGTH/MAX_BYTES must be a nonnegative decimal u64"));
    }
    value
        .parse()
        .map_err(|_| usage("LENGTH/MAX_BYTES exceeds u64"))
}
fn digest(value: &str) -> Result<Digest32, Failure> {
    value
        .parse()
        .map_err(|_| usage("ROOT must be 64 lowercase hexadecimal characters"))
}
fn io_failure(operation: &'static str, path: &str, source: io::Error) -> Failure {
    StoreError::Io {
        operation,
        path: Path::new(path).to_owned(),
        source,
    }
    .into()
}
struct ZeroReader(u64);
impl Read for ZeroReader {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        let count = self.0.min(output.len() as u64) as usize;
        output[..count].fill(0);
        self.0 -= count as u64;
        Ok(count)
    }
}
fn run(args: &[String]) -> Result<Digest32, Failure> {
    let operation = args.first().map(String::as_str).unwrap_or("");
    match operation {
        "put" if args.len() == 3 => {
            let file = File::open(&args[2]).map_err(|e| io_failure("open input", &args[2], e))?;
            Ok(CasStore::open(&args[1])?.put(file)?.root)
        }
        "put-zero" if args.len() == 3 => {
            let length = integer(&args[2])?;
            Ok(CasStore::open(&args[1])?.put(ZeroReader(length))?.root)
        }
        "get" if args.len() == 5 => {
            let root = digest(&args[2])?;
            let limit = integer(&args[4])?;
            let bytes = CasStore::open(&args[1])?.get(root, limit)?;
            fs::write(&args[3], bytes).map_err(|e| io_failure("write output", &args[3], e))?;
            Ok(root)
        }
        "verify" if args.len() == 4 => {
            let root = digest(&args[2])?;
            let limit = integer(&args[3])?;
            CasStore::open(&args[1])?.verify(root, limit)?;
            Ok(root)
        }
        _ => Err(usage(
            "usage: cas_probe put STORE INPUT | put-zero STORE LENGTH | get STORE ROOT OUTPUT MAX_BYTES | verify STORE ROOT MAX_BYTES",
        )),
    }
}
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let raw_operation = args.first().map(String::as_str).unwrap_or("unknown");
    let operation = if raw_operation == "put-zero" {
        "put"
    } else {
        raw_operation
    };
    let requested_root = if matches!(operation, "get" | "verify") {
        args.get(2).and_then(|value| value.parse::<Digest32>().ok())
    } else {
        None
    };
    let (root, status, code, exit) = match run(&args) {
        Ok(root) => (Some(root), "Ok", None, 0),
        Err(error) => {
            eprintln!("{}", error.why);
            (requested_root, "Refused", error.code, error.exit)
        }
    };
    let result = Value::object([
        ("op", Value::str(operation)),
        (
            "root",
            root.map_or(Value::Null, |id| Value::str(id.to_string())),
        ),
        ("status", Value::str(status)),
        (
            "code",
            code.map_or(Value::Null, |code| Value::Int(i128::from(code))),
        ),
        ("exit", Value::Int(i128::from(exit))),
    ]);
    let mut bytes =
        canonical::encode(&result).expect("probe fields have valid canonical encodings");
    bytes.push(b'\n');
    if let Err(error) = io::stdout().lock().write_all(&bytes) {
        eprintln!("cannot write probe result: {error}");
        return ExitCode::from(5);
    }
    ExitCode::from(exit)
}
