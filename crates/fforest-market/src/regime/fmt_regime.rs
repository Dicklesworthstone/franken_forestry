//! `FMT-REGIME-1` canonical P-8 JSON codec and domain-separated digests (`BD-180`, `§15.4`,
//! `B3D-WP-02a-02`, `B3D-WP-05b-23`, `B3D-WP-05b-24`, `B3D-LEAD-13b`).

use super::types::{
    Action, LegalityReceipt, ObsSource, ObservedQuantity, RegimeColumnDigest, RegimeSpec, Trigger,
    read_field, validate_observed_trigger, validate_trigger,
};
use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::ids::{Digest32, QuantityId};
use fforest_core::refusal::{REF_218, Refusal};
use fforest_core::units::QtyValue;

/// Top-level `FMT-REGIME-1` domain for `RegimeSpec` digests (`B3D-WP-02a-02`).
pub const FMT_REGIME_1_DOMAIN: &str = "FMT-REGIME-1";
/// Domain for persisted `LegalityReceipt` digests (`B3D-WP-02a-02`).
pub const FMT_REGIME_1_RECEIPT_DOMAIN: &str = "FMT-REGIME-1/receipt";
/// Domain for persisted `RegimeColumnDigest` records (`B3D-WP-02a-02`).
pub const FMT_REGIME_1_COLUMN_DOMAIN: &str = "FMT-REGIME-1/column";
/// Domain for `LegalityReceipt.checks` digests (`B3D-WP-02a-02`).
pub const FMT_REGIME_1_CHECKS_DOMAIN: &str = "FMT-REGIME-1/checks";
/// Domain for frozen `editions_sim.json` table digests (`B3D-WP-05b-13`).
pub const FMT_REGIME_1_EDITIONS_SIM_DOMAIN: &str = "FMT-REGIME-1/editions-sim";

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

/// Inspect a raw JSON `Trigger` value before `Canonical::from_value` so that unobservable
/// quantities/sources return `FFOREST-REF-142` (exit 3) while wrong `at` units or structural
/// errors return `FFOREST-REF-218` (exit 2).
#[allow(clippy::result_large_err)]
fn prevalidate_trigger_value(value: &Value) -> Result<(), Refusal> {
    let Some(fields) = value.as_object().filter(|f| f.len() == 1) else {
        return Err(ref_218("regime.fmt.trigger_not_tagged_object"));
    };
    match fields[0].0.as_str() {
        "Observed" => {
            require_fields(
                &fields[0].1,
                &["at", "max_vintage_d", "op", "quantity", "source"],
            )
            .map_err(|_| ref_218("regime.fmt.observed_missing_fields"))?;
            let quantity: QuantityId = read_field(&fields[0].1, "quantity")
                .map_err(|_| ref_218("regime.fmt.observed_bad_quantity"))?;
            let at: QtyValue = read_field(&fields[0].1, "at")
                .map_err(|_| ref_218("regime.fmt.observed_bad_at"))?;
            let source: ObsSource = read_field(&fields[0].1, "source")
                .map_err(|_| ref_218("regime.fmt.observed_bad_source"))?;
            let max_vintage_d: u32 = read_field(&fields[0].1, "max_vintage_d")
                .map_err(|_| ref_218("regime.fmt.observed_bad_max_vintage"))?;
            validate_observed_trigger(&quantity, &at, source, max_vintage_d)?;
            Ok(())
        }
        "PriceBand" => {
            let trig = Trigger::from_value(value)
                .map_err(|_| ref_218("regime.fmt.price_band_malformed"))?;
            validate_trigger(&trig)
        }
        "Age" | "Date" => Ok(()),
        _ => Err(ref_218("regime.fmt.unknown_trigger_variant")),
    }
}

#[allow(clippy::result_large_err)]
fn prevalidate_action_value(value: &Value) -> Result<(), Refusal> {
    let Some(fields) = value.as_object().filter(|f| f.len() == 1) else {
        return Err(ref_218("regime.fmt.action_not_tagged_object"));
    };
    if fields[0].0 == "Defer" {
        let until = fields[0]
            .1
            .get("until")
            .ok_or_else(|| ref_218("regime.fmt.defer_missing_until"))?;
        prevalidate_trigger_value(until)?;
    }
    Ok(())
}

/// Decode a single [`Trigger`] from P-8 bytes, preserving `FFOREST-REF-142` for unobservable
/// quantities/sources and `FFOREST-REF-218` for unit/structural errors.
#[allow(clippy::result_large_err)]
pub fn decode_trigger(bytes: &[u8]) -> Result<Trigger, Refusal> {
    let val = canonical::decode(bytes).map_err(|_| ref_218("regime.fmt.trigger_decode"))?;
    prevalidate_trigger_value(&val)?;
    Trigger::from_value(&val).map_err(|_| ref_218("regime.fmt.trigger_value"))
}

/// Encode a [`Trigger`] to P-8 canonical JSON bytes.
#[allow(clippy::result_large_err)]
pub fn encode_trigger(trigger: &Trigger) -> Result<Vec<u8>, Refusal> {
    validate_trigger(trigger)?;
    canonical::encode(&trigger.to_value()).map_err(|_| ref_218("regime.fmt.trigger_encode"))
}

/// Encode a single [`Action`] to P-8 canonical JSON bytes.
#[allow(clippy::result_large_err)]
pub fn encode_action(action: &Action) -> Result<Vec<u8>, Refusal> {
    if let Action::Defer { until } = action {
        validate_trigger(until)?;
    }
    canonical::encode(&action.to_value()).map_err(|_| ref_218("regime.fmt.action_encode"))
}

/// Decode a single [`Action`] from P-8 canonical JSON bytes (`Plant` requires `species`).
#[allow(clippy::result_large_err)]
pub fn decode_action(bytes: &[u8]) -> Result<Action, Refusal> {
    let val = canonical::decode(bytes).map_err(|_| ref_218("regime.fmt.action_decode"))?;
    prevalidate_action_value(&val)?;
    Action::from_value(&val).map_err(|_| ref_218("regime.fmt.action_value"))
}

/// Encode a [`RegimeSpec`] to canonical P-8 `FMT-REGIME-1` bytes after verifying `spec.id` and
/// every step trigger.
#[allow(clippy::result_large_err)]
pub fn encode_spec(spec: &RegimeSpec) -> Result<Vec<u8>, Refusal> {
    for (trig, act) in &spec.steps {
        validate_trigger(trig)?;
        if let Action::Defer { until } = act {
            validate_trigger(until)?;
        }
    }
    if spec.recomputed_id()? != spec.id {
        return Err(ref_218("regime.fmt.spec_id_mismatch"));
    }
    canonical::encode(&spec.to_value()).map_err(|_| ref_218("regime.fmt.spec_encode"))
}

/// Decode a [`RegimeSpec`] from canonical P-8 `FMT-REGIME-1` bytes, refusing `FFOREST-REF-142`
/// on unobservable triggers/sources and `FFOREST-REF-218` on wrong `at` units, missing
/// `Plant.species`, malformed syntax, or `spec.id` mismatch.
#[allow(clippy::result_large_err)]
pub fn decode_spec(bytes: &[u8]) -> Result<RegimeSpec, Refusal> {
    let val = canonical::decode(bytes).map_err(|_| ref_218("regime.fmt.spec_decode"))?;
    if let Some(steps) = val.get("steps").and_then(Value::as_array) {
        for entry in steps {
            let Some(pair) = entry.as_array().filter(|p| p.len() == 2) else {
                return Err(ref_218("regime.fmt.spec_bad_step_pair"));
            };
            prevalidate_trigger_value(&pair[0])?;
            prevalidate_action_value(&pair[1])?;
        }
    }
    let spec = RegimeSpec::from_value(&val).map_err(|_| ref_218("regime.fmt.spec_value"))?;
    if spec.recomputed_id()? != spec.id {
        return Err(ref_218("regime.fmt.spec_id_mismatch"));
    }
    Ok(spec)
}

/// Domain-separated `FMT-REGIME-1` digest of a [`RegimeSpec`].
#[allow(clippy::result_large_err)]
pub fn spec_digest(spec: &RegimeSpec) -> Result<Digest32, Refusal> {
    let bytes = encode_spec(spec)?;
    Ok(Digest32::derive(FMT_REGIME_1_DOMAIN, &bytes))
}

/// Encode a [`LegalityReceipt`] to canonical P-8 bytes.
#[allow(clippy::result_large_err)]
pub fn encode_receipt(receipt: &LegalityReceipt) -> Result<Vec<u8>, Refusal> {
    canonical::encode(&receipt.to_value()).map_err(|_| ref_218("regime.fmt.receipt_encode"))
}

/// Decode a [`LegalityReceipt`] from canonical P-8 bytes.
#[allow(clippy::result_large_err)]
pub fn decode_receipt(bytes: &[u8]) -> Result<LegalityReceipt, Refusal> {
    let val = canonical::decode(bytes).map_err(|_| ref_218("regime.fmt.receipt_decode"))?;
    LegalityReceipt::from_value(&val).map_err(|_| ref_218("regime.fmt.receipt_value"))
}

/// Domain-separated `FMT-REGIME-1/receipt` digest of a [`LegalityReceipt`].
#[allow(clippy::result_large_err)]
pub fn receipt_digest(receipt: &LegalityReceipt) -> Result<Digest32, Refusal> {
    let bytes = encode_receipt(receipt)?;
    Ok(Digest32::derive(FMT_REGIME_1_RECEIPT_DOMAIN, &bytes))
}

/// Encode a [`RegimeColumnDigest`] record to canonical P-8 bytes.
#[allow(clippy::result_large_err)]
pub fn encode_column_digest(col: &RegimeColumnDigest) -> Result<Vec<u8>, Refusal> {
    canonical::encode(&col.to_value()).map_err(|_| ref_218("regime.fmt.column_encode"))
}

/// Decode a [`RegimeColumnDigest`] record from canonical P-8 bytes.
#[allow(clippy::result_large_err)]
pub fn decode_column_digest(bytes: &[u8]) -> Result<RegimeColumnDigest, Refusal> {
    let val = canonical::decode(bytes).map_err(|_| ref_218("regime.fmt.column_decode"))?;
    RegimeColumnDigest::from_value(&val).map_err(|_| ref_218("regime.fmt.column_value"))
}

/// Domain-separated `FMT-REGIME-1/column` digest of a [`RegimeColumnDigest`].
#[allow(clippy::result_large_err)]
pub fn column_record_digest(col: &RegimeColumnDigest) -> Result<Digest32, Refusal> {
    let bytes = encode_column_digest(col)?;
    Ok(Digest32::derive(FMT_REGIME_1_COLUMN_DOMAIN, &bytes))
}

/// Complete `FMT-REGIME-1` golden bundle pinning the closed [`ObservedQuantity`] table alongside a
/// [`RegimeSpec`], its [`LegalityReceipt`], and a [`RegimeColumnDigest`] record (`BD-180`).
#[derive(Clone, Debug, PartialEq)]
pub struct FmtRegimeBundle {
    pub observed_quantities: Vec<ObservedQuantity>,
    pub spec: RegimeSpec,
    pub receipt: LegalityReceipt,
    pub column: RegimeColumnDigest,
}

impl Canonical for FmtRegimeBundle {
    fn to_value(&self) -> Value {
        obj([
            ("column", self.column.to_value()),
            ("observed_quantities", self.observed_quantities.to_value()),
            ("receipt", self.receipt.to_value()),
            ("spec", self.spec.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["column", "observed_quantities", "receipt", "spec"])?;
        Ok(Self {
            observed_quantities: read_field(value, "observed_quantities")?,
            spec: read_field(value, "spec")?,
            receipt: read_field(value, "receipt")?,
            column: read_field(value, "column")?,
        })
    }
}

/// Encode a [`FmtRegimeBundle`] to canonical P-8 JSON bytes.
#[allow(clippy::result_large_err)]
pub fn encode_bundle(bundle: &FmtRegimeBundle) -> Result<Vec<u8>, Refusal> {
    // Re-check spec invariants before serializing.
    let _ = encode_spec(&bundle.spec)?;
    canonical::encode(&bundle.to_value()).map_err(|_| ref_218("regime.fmt.bundle_encode"))
}

/// Decode a [`FmtRegimeBundle`] from canonical P-8 JSON bytes, preserving `REF_142`/`REF_218`.
#[allow(clippy::result_large_err)]
pub fn decode_bundle(bytes: &[u8]) -> Result<FmtRegimeBundle, Refusal> {
    let val = canonical::decode(bytes).map_err(|_| ref_218("regime.fmt.bundle_decode"))?;
    let spec_val = val
        .get("spec")
        .ok_or_else(|| ref_218("regime.fmt.bundle_missing_spec"))?;
    let spec_bytes = canonical::encode(spec_val).map_err(|_| ref_218("regime.fmt.bundle_spec"))?;
    let spec = decode_spec(&spec_bytes)?;
    let bundle = FmtRegimeBundle::from_value(&val).map_err(|_| ref_218("regime.fmt.bundle_value"))?;
    if bundle.spec != spec {
        return Err(ref_218("regime.fmt.bundle_spec_mismatch"));
    }
    Ok(bundle)
}
