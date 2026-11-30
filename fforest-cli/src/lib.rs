#![forbid(unsafe_code)]
//! M0 CLI: registry-generated parsing and read-only ledger adapters.
//! Leaf payloads use canonical P-8 JSON; the M1 execution envelope is not built.

pub mod handlers;
pub mod verbs;

use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::refusal::{Refusal, RefusalCode};
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct Invocation {
    pub flags: BTreeMap<String, String>,
    pub positionals: Vec<String>,
    pub world: Option<String>,
}

impl Invocation {
    pub fn required(&self, flag: &str) -> Result<&str, Failure> {
        self.flags
            .get(flag)
            .map(String::as_str)
            .ok_or_else(|| Failure::usage(format!("missing {flag}; see this command's --help")))
    }
}

#[derive(Debug)]
pub struct Failure {
    pub code: Option<u16>,
    pub exit: u8,
    pub detail: String,
}

impl Failure {
    pub fn usage(detail: impl Into<String>) -> Self {
        Self::refused(110, 2, detail)
    }

    pub fn refused(code: u16, exit: u8, detail: impl Into<String>) -> Self {
        Self {
            code: Some(code),
            exit,
            detail: detail.into(),
        }
    }

    pub fn io(detail: impl Into<String>) -> Self {
        Self {
            code: None,
            exit: 5,
            detail: detail.into(),
        }
    }
}

impl From<fforest_ledger::ledger::store::StoreError> for Failure {
    fn from(error: fforest_ledger::ledger::store::StoreError) -> Self {
        Self {
            code: error.code().map(|c| c.0),
            exit: error.exit_code(),
            detail: error.to_string(),
        }
    }
}

impl From<fforest_ledger::cas::StoreError> for Failure {
    fn from(error: fforest_ledger::cas::StoreError) -> Self {
        Self {
            code: error.code(),
            exit: error.exit_code(),
            detail: error.to_string(),
        }
    }
}

#[derive(Debug)]
pub struct Output {
    pub stdout: Vec<u8>,
    pub stderr: String,
    pub exit: u8,
}

impl Output {
    pub fn value(value: Value) -> Self {
        match canonical::encode(&value) {
            Ok(mut stdout) => {
                stdout.push(b'\n');
                Self {
                    stdout,
                    stderr: String::new(),
                    exit: 0,
                }
            }
            Err(error) => Self::failure(Failure::refused(218, 8, error.to_string())),
        }
    }

    pub fn text(text: impl AsRef<str>) -> Self {
        Self {
            stdout: text.as_ref().as_bytes().to_vec(),
            stderr: String::new(),
            exit: 0,
        }
    }

    pub fn failure(failure: Failure) -> Self {
        let mut stderr = failure.detail + "\n";
        let (value, exit) = match failure.code {
            Some(code) => match Refusal::at(RefusalCode(code), "fforest.cli") {
                Ok(refusal) => (refusal.to_value(), refusal.exit().0),
                Err(error) => {
                    stderr.push_str(&format!("refusal catalogue unavailable: {error}\n"));
                    (
                        Value::object([
                            ("status", Value::str("unavailable")),
                            ("code", Value::Null),
                            ("exit", Value::Int(8)),
                        ]),
                        8,
                    )
                }
            },
            None => (
                Value::object([
                    (
                        "status",
                        Value::str(if failure.exit == 4 {
                            "resource_limit"
                        } else {
                            "unavailable"
                        }),
                    ),
                    ("code", Value::Null),
                    ("exit", Value::Int(i128::from(failure.exit))),
                ]),
                failure.exit,
            ),
        };
        let mut stdout = canonical::encode(&value)
            .unwrap_or_else(|_| br#"{"code":null,"exit":8,"status":"unavailable"}"#.to_vec());
        stdout.push(b'\n');
        Self {
            stdout,
            stderr,
            exit,
        }
    }
}
