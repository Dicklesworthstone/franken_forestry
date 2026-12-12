//! Registry-generated M0 adapters for `BD-186`'s `forest` verbs (§14.7 & §15.7):
//! `forest growth family show`, `forest growth project`, `forest inventory assimilate`,
//! `forest inventory cut`, `forest inventory show`, `forest regime check`, `forest regime compile`,
//! `forest regime explain`, `forest regime treatments`.
//!
//! Every `pub fn` in this module maps 1-to-1 to a canonical `forest` row in `registries/verbs.toml`
//! (checked by `xtask check-generated`). All M1/M2 `forest` rows stay `["locked-name"]` above the
//! active M0 allowlist ceiling (`FFOREST-REF-322`, exit 2).

use crate::forest;
use crate::{Failure, Invocation};
use fforest_core::canonical::Value;

pub fn growth_family_show(args: &Invocation) -> Result<Value, Failure> {
    forest::run_growth_family_show(args)
}

pub fn growth_project(args: &Invocation) -> Result<Value, Failure> {
    forest::run_growth_project(args)
}

pub fn inventory_assimilate(args: &Invocation) -> Result<Value, Failure> {
    forest::run_inventory_assimilate(args)
}

pub fn inventory_cut(args: &Invocation) -> Result<Value, Failure> {
    forest::run_inventory_cut(args)
}

pub fn inventory_show(args: &Invocation) -> Result<Value, Failure> {
    forest::run_inventory_show(args)
}

pub fn regime_check(args: &Invocation) -> Result<Value, Failure> {
    forest::run_regime_check(args)
}

pub fn regime_compile(args: &Invocation) -> Result<Value, Failure> {
    forest::run_regime_compile(args)
}

pub fn regime_explain(args: &Invocation) -> Result<Value, Failure> {
    forest::run_regime_explain(args)
}

pub fn regime_treatments(args: &Invocation) -> Result<Value, Failure> {
    forest::run_regime_treatments(args)
}
