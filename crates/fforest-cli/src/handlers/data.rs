//! Thin M0 adapters for the twelve `fforest data` CLI verbs (`BD-108` + `BD-117`, B3D-LEAD-15c-2).
//!
//! Every `pub fn` in this file corresponds 1-to-1 to a canonical `[[verb]]` row in
//! `registries/verbs.toml` (`xtask gen verbs` enforces exact adapter parity). Helper logic
//! and unit tests live in `crate::data`.

use fforest_core::canonical::Value;

use crate::{Failure, Invocation};

pub fn catalog(args: &Invocation) -> Result<Value, Failure> {
    crate::data::catalog(args)
}

pub fn corpus_audit(args: &Invocation) -> Result<Value, Failure> {
    crate::data::corpus_audit(args)
}

pub fn corpus_build(args: &Invocation) -> Result<Value, Failure> {
    crate::data::corpus_build(args)
}

pub fn exchange_promote(args: &Invocation) -> Result<Value, Failure> {
    crate::data::exchange::promote_cli(args)
}

pub fn exchange_withdraw(args: &Invocation) -> Result<Value, Failure> {
    crate::data::exchange::withdraw_cli(args)
}

pub fn license_check(args: &Invocation) -> Result<Value, Failure> {
    crate::data::license_check(args)
}

pub fn mirror(args: &Invocation) -> Result<Value, Failure> {
    crate::data::mirror(args)
}

pub fn notice(args: &Invocation) -> Result<Value, Failure> {
    crate::data::notice(args)
}

pub fn quarantine(args: &Invocation) -> Result<Value, Failure> {
    crate::data::quarantine(args)
}

pub fn resolver_list(args: &Invocation) -> Result<Value, Failure> {
    crate::data::resolver_list(args)
}

pub fn resolver_snapshot(args: &Invocation) -> Result<Value, Failure> {
    crate::data::resolver_snapshot(args)
}

pub fn verify(args: &Invocation) -> Result<Value, Failure> {
    crate::data::verify(args)
}
