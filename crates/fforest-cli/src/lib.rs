#![forbid(unsafe_code)]
//! M0 CLI: registry-generated parsing and ledger adapters (BD-070 / BD-301).
//! Leaf payloads use canonical P-8 JSON; the M1 execution envelope is not built.

pub mod brief;
pub mod ceiling;
pub mod claim_why;
pub mod data;
pub mod dispatch;
pub mod doctor;
pub mod envelope;
pub mod explain;
pub mod forest;
pub mod handlers;
pub mod jobs;
pub mod landbase;
pub mod next_actions;
pub mod occurrence;
pub mod orientation;
pub mod refusal_render;
pub mod robot_docs;
pub mod untrusted;
pub mod verbs;
pub mod world;

use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::ids::{RoleId, VerbId};
use fforest_core::refusal::{Refusal, RefusalCode};
use fforest_ledger::verbs::{OsGroupChecker, VerbError};
use std::cell::RefCell;
use std::collections::BTreeMap;

thread_local! {
    static TEST_ENV_OVERRIDES: RefCell<Option<BTreeMap<String, String>>> = const { RefCell::new(None) };
    /// Thread-local injected `(actual_euid, mirror_account_uid)` for `fforest-mirror` role tests
    /// (B3D-WP-03-48: no env var or CLI flag may assert the mirror role).
    static TEST_MIRROR_UIDS: RefCell<Option<(u32, u32)>> = const { RefCell::new(None) };
}

/// Run `f` with injected `(actual_euid, expected_mirror_uid)` for testing `runs_as = ["fforest-mirror"]`
/// without mutating process state or introducing an env-var role bypass (B3D-WP-03-48).
pub fn with_test_mirror_uid<R>(
    actual_euid: u32,
    expected_mirror_uid: u32,
    f: impl FnOnce() -> R,
) -> R {
    struct Guard(Option<(u32, u32)>);
    impl Drop for Guard {
        fn drop(&mut self) {
            TEST_MIRROR_UIDS.with(|cell| {
                *cell.borrow_mut() = self.0.take();
            });
        }
    }
    let prev = TEST_MIRROR_UIDS.with(|cell| {
        cell.borrow_mut()
            .replace((actual_euid, expected_mirror_uid))
    });
    let _guard = Guard(prev);
    f()
}

/// True iff the calling process's effective UID equals the local `fforest-mirror` OS account UID
/// (or matches the active thread-local test injection; B3D-WP-03-48). Fails closed otherwise.
pub fn caller_is_mirror() -> bool {
    if let Some((actual, expected)) = TEST_MIRROR_UIDS.with(|c| *c.borrow()) {
        return actual == expected;
    }
    let Ok(passwd) = std::fs::read_to_string("/etc/passwd") else {
        return false;
    };
    let Some(mirror_uid) = passwd.lines().find_map(|line| {
        let mut parts = line.split(':');
        let name = parts.next()?;
        let _pw = parts.next()?;
        let uid = parts.next()?.parse::<u32>().ok()?;
        (name == "fforest-mirror").then_some(uid)
    }) else {
        return false;
    };
    fforest_runtime::own_uid() == mirror_uid
}

/// Read an environment variable, consulting any active thread-local test scope first so
/// parallel in-process CLI tests never touch process-global environment state (`forbid(unsafe_code)`).
pub(crate) fn env_var(key: &str) -> Option<String> {
    TEST_ENV_OVERRIDES.with(|cell| {
        if let Some(ref map) = *cell.borrow() {
            return map.get(key).cloned();
        }
        std::env::var(key).ok()
    })
}

/// Run `f` with a thread-local environment override map (restored even on unwind).
pub fn with_test_env<R>(vars: &[(&str, &str)], f: impl FnOnce() -> R) -> R {
    struct Guard(Option<BTreeMap<String, String>>);
    impl Drop for Guard {
        fn drop(&mut self) {
            TEST_ENV_OVERRIDES.with(|cell| {
                *cell.borrow_mut() = self.0.take();
            });
        }
    }
    let map: BTreeMap<String, String> = vars
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    let prev = TEST_ENV_OVERRIDES.with(|cell| cell.borrow_mut().replace(map));
    let _guard = Guard(prev);
    f()
}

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
    pub locator: Option<String>,
    pub detail: String,
    pub role_required: Option<(String, String)>,
}

impl Failure {
    pub fn usage(detail: impl Into<String>) -> Self {
        Self::refused(110, 2, detail)
    }

    pub fn usage_at(locator: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::refused_at(110, 2, locator, detail)
    }

    pub fn refused(code: u16, exit: u8, detail: impl Into<String>) -> Self {
        Self {
            code: Some(code),
            exit,
            locator: None,
            detail: detail.into(),
            role_required: None,
        }
    }

    pub fn refused_at(
        code: u16,
        exit: u8,
        locator: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            code: Some(code),
            exit,
            locator: Some(locator.into()),
            detail: detail.into(),
            role_required: None,
        }
    }

    pub fn io(detail: impl Into<String>) -> Self {
        Self {
            code: None,
            exit: 5,
            locator: None,
            detail: detail.into(),
            role_required: None,
        }
    }
}

impl From<fforest_ledger::ledger::store::StoreError> for Failure {
    fn from(error: fforest_ledger::ledger::store::StoreError) -> Self {
        Self {
            code: error.code().map(|c| c.0),
            exit: error.exit_code(),
            locator: None,
            detail: error.to_string(),
            role_required: None,
        }
    }
}

impl From<fforest_ledger::cas::StoreError> for Failure {
    fn from(error: fforest_ledger::cas::StoreError) -> Self {
        Self {
            code: error.code(),
            exit: error.exit_code(),
            locator: None,
            detail: error.to_string(),
            role_required: None,
        }
    }
}

impl From<VerbError> for Failure {
    fn from(error: VerbError) -> Self {
        Self {
            code: error.code.map(|c| c.0),
            exit: error.exit,
            locator: Some(error.locator),
            detail: error.message,
            role_required: error.role_required,
        }
    }
}

impl From<Refusal> for Failure {
    fn from(refusal: Refusal) -> Self {
        let role_required = refusal.requires_input().iter().find_map(|need| match need {
            fforest_core::refusal::InputNeed::Role { role, verb } => {
                Some((role.as_str().to_owned(), verb.as_str().to_owned()))
            }
            _ => None,
        });
        Self {
            code: Some(refusal.code().0),
            exit: refusal.exit().0,
            locator: Some(refusal.where_().as_str().to_owned()),
            detail: refusal.to_string(),
            role_required,
        }
    }
}

/// Generated dispatcher role check for `runs_as` (B3D-WP-09-26, B3D-WP-03-48).
pub fn check_runs_as(roles: &[&str], verb: &str) -> Result<(), Failure> {
    if roles.is_empty() {
        return Ok(());
    }
    if roles.contains(&"fforest-mirror") && caller_is_mirror() {
        return Ok(());
    }
    fforest_ledger::verbs::check_runs_as(roles, verb, &OsGroupChecker).map_err(Failure::from)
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
        let locator = failure.locator.as_deref().unwrap_or("fforest.cli");
        let (value, exit) = match failure.code {
            Some(code) => {
                let built = if code == 330
                    && let Some((role, verb)) = &failure.role_required
                {
                    Refusal::builder_at(RefusalCode(code), locator).and_then(|b| {
                        b.role_required(RoleId(role.clone()), VerbId(verb.clone()))?
                            .build()
                    })
                } else {
                    Refusal::at(RefusalCode(code), locator)
                };
                match built {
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
                }
            }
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
