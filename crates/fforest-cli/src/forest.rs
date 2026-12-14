//! §14.7 and §15.7 `forest` command-surface assembly, envelopes, CELL-EVID S1 evidence append,
//! `FMT-FITREC-1` CAS persistence, `H_cal` holdout lookup, drain-capacity reporting, and regime
//! legality/admission/compilation/explain adapters (`BD-186`).
//!
//! Strictly layer U (`fforest-cli`): delegates all biological, belief, reconciliation, legality,
//! card-admission, compilation, comparison, and search semantics to K1 `fforest-growth`, K2/K3
//! `fforest-market::regime`, and S1 `fforest-ledger` with zero domain logic in the CLI.

mod physical;
use crate::handlers::{
    WorldSelector, paginate_array_field, parse_digest, parse_p8_value, store_root,
    validate_selector_against_store,
};
use crate::{Failure, Invocation};
use fforest_claim::claim::{CalibrationFlag, NotCalibReason};
use fforest_claim::envelope_summary::FLAG_KEYS;
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{
    CELL_EVID, Digest32, EvidenceCutId, LandbaseId, ObligationRef, RealizationSetId, SpecHash,
    StandId, TallyRef, VintageSplitId, WorldKind,
};
use fforest_core::money::wide::{WideFrac, WideInt, WorkBudget};
use fforest_core::refusal::{REF_143, REF_621, REF_709, Refusal};
use fforest_core::time::{CivilDate, ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::{ExactQty, Known, ProductClass, Ratio};
use fforest_growth::cards::{CardSet, ResponseCardEntry, ResponseCardEnvelope};
use fforest_growth::fit::contract::{FIT_RECEIPT_DOMAIN, FitReceipt};
use fforest_growth::inventory::belief::{
    CUSTOM_GROWTH_EVIDENCE, Evidence, EvidenceCut, EvidenceLog, ModelCandidateId, fmt_belief,
    reject_projection_as_evidence,
};
use fforest_growth::inventory::contrast::PhysicalCurrency;
use fforest_growth::inventory::measurements::{CruiseTally, validate_design};
use fforest_growth::inventory::reconcile::{ChainLink, parse_chain};
use fforest_growth::inventory::rollforward::{DrainRow, RollForward, drain_by_age_product};
use fforest_growth::state::{Design, Period};
use fforest_ledger::cas::CasStore;
use fforest_ledger::ledger::store::{CellJournal, StorageModel, StoreOptions};
use fforest_ledger::ledger::{CommittedHead, LedgerRecord, RecordKind};
use fforest_market::regime::{
    SimEditionTable, check as check_regime_legality, decode_spec, receipt_digest,
};
pub use physical::{SimPosteriorPair, sim_posterior_pair, sim_posterior_value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// Parameter names that agents may never set directly (`FFOREST-REF-621`, exit 7; §14.7 May-not).
const FORBIDDEN_AGENT_PARAMS: [&str; 9] = [
    "site_index",
    "site-index",
    "site_index_ft",
    "plant",
    "managed",
    "sdimax",
    "sdi_max",
    "sdi-max",
    "sdi_max_override",
];

/// Canonical P-8 JSON object containing all six §11.4/§29.6 no-claim flags, strictly `false`.
pub fn no_claim_flags_value() -> Value {
    // The envelope writer uses declaration order. P-8 requires sorted object keys.
    obj(FLAG_KEYS.map(|key| (key, Value::Bool(false))))
}

/// Refuse `FFOREST-REF-621` (`ParameterNotSettable`, exit 7) if any agent-supplied key attempts
/// to set `site_index`, `PLANT`, `MANAGED`, or `SDImax`.
pub fn guard_agent_settable_key(key: &str) -> Result<(), Failure> {
    let normalized = key.trim().to_ascii_lowercase();
    let stripped = normalized.strip_prefix("--").unwrap_or(&normalized);
    if FORBIDDEN_AGENT_PARAMS.contains(&stripped) {
        let refusal =
            Refusal::at(REF_621, format!("forest.param.{stripped}")).expect("registered REF_621");
        return Err(Failure::from(refusal));
    }
    Ok(())
}

/// Recursively scan a canonical P-8 JSON input value and refuse `FFOREST-REF-621` (exit 7) if any
/// object key attempts to set a non-agent-settable model parameter (`site_index`, `PLANT`,
/// `MANAGED`, `SDImax`).
pub fn guard_agent_settable_value(value: &Value) -> Result<(), Failure> {
    match value {
        Value::Object(entries) => {
            for (k, v) in entries {
                guard_agent_settable_key(k)?;
                guard_agent_settable_value(v)?;
            }
            Ok(())
        }
        Value::Array(items) => {
            for item in items {
                guard_agent_settable_value(item)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// §14.7 growth/inventory command envelope (`FMT-ENV-1` fields + six `false` no-claim flags).
#[derive(Clone, Debug)]
pub struct GrowthEnvelope {
    pub realization_set: Option<RealizationSetId>,
    pub spec_hash: Option<SpecHash>,
    pub evidence_cut: Option<EvidenceCutId>,
    pub calibration_flag: CalibrationFlag,
    pub h_cal: u16,
    pub validity_in: bool,
    pub validity_out_share: Ratio,
    pub forms: Vec<Value>,
    pub data_lineages: Vec<Value>,
    pub certified: Option<bool>,
    pub flip_margins: Vec<Value>,
    pub ess: Value,
    pub preferred: Option<ModelCandidateId>,
    pub next_actions: Vec<String>,
    pub payload: Value,
}

impl GrowthEnvelope {
    pub fn new(payload: Value) -> Self {
        Self {
            realization_set: None,
            spec_hash: None,
            evidence_cut: None,
            calibration_flag: CalibrationFlag::NotCalibratable {
                reason: NotCalibReason::HorizonBeyondRecord,
            },
            h_cal: 0,
            validity_in: true,
            validity_out_share: Ratio::from_parts(0, 1).expect("0/1 ratio"),
            forms: Vec::new(),
            data_lineages: Vec::new(),
            certified: None,
            flip_margins: Vec::new(),
            ess: Value::Null,
            preferred: None,
            next_actions: Vec::new(),
            payload,
        }
    }

    pub fn to_value(&self) -> Value {
        let opt_cut = self.evidence_cut.map_or(Value::Null, |id| id.to_value());
        let opt_set = self.realization_set.map_or(Value::Null, |id| id.to_value());
        let opt_spec = self.spec_hash.map_or(Value::Null, |h| h.to_value());
        let opt_cert = self.certified.map_or(Value::Null, Value::Bool);
        let opt_pref = self.preferred.map_or(Value::Null, |id| id.to_value());
        let validity = obj([
            ("in", Value::Bool(self.validity_in)),
            ("out_share", self.validity_out_share.to_value()),
        ]);
        obj([
            ("calibration_flag", self.calibration_flag.to_value()),
            ("certified", opt_cert),
            ("data_lineages", Value::Array(self.data_lineages.clone())),
            ("ess", self.ess.clone()),
            ("evidence_cut", opt_cut),
            ("flags", no_claim_flags_value()),
            ("flip_margins", Value::Array(self.flip_margins.clone())),
            ("forms", Value::Array(self.forms.clone())),
            ("h_cal", Value::Int(i128::from(self.h_cal))),
            (
                "next_actions",
                Value::Array(
                    self.next_actions
                        .iter()
                        .map(|s| Value::str(s.as_str()))
                        .collect(),
                ),
            ),
            ("payload", self.payload.clone()),
            ("preferred", opt_pref),
            ("realization_set", opt_set),
            ("spec_hash", opt_spec),
            ("validity", validity),
        ])
    }
}

/// §15.7 regime command envelope (`FMT-ENV-1` fields + six `false` no-claim flags).
#[derive(Clone, Debug)]
pub struct RegimeEnvelope {
    pub legality: Value,
    pub validity_out_share: Ratio,
    pub verdict: Value,
    pub flips: Vec<Value>,
    pub obligations: Vec<ObligationRef>,
    pub next_actions: Vec<String>,
    pub payload: Value,
}

impl RegimeEnvelope {
    pub fn new(payload: Value) -> Self {
        Self {
            legality: Value::Null,
            validity_out_share: Ratio::from_parts(0, 1).expect("0/1 ratio"),
            verdict: Value::Null,
            flips: Vec::new(),
            obligations: Vec::new(),
            next_actions: Vec::new(),
            payload,
        }
    }

    pub fn to_value(&self) -> Value {
        let validity = obj([("out_share", self.validity_out_share.to_value())]);
        obj([
            ("flags", no_claim_flags_value()),
            ("flips", Value::Array(self.flips.clone())),
            ("legality", self.legality.clone()),
            (
                "next_actions",
                Value::Array(
                    self.next_actions
                        .iter()
                        .map(|s| Value::str(s.as_str()))
                        .collect(),
                ),
            ),
            (
                "obligations",
                Value::Array(self.obligations.iter().map(Canonical::to_value).collect()),
            ),
            ("payload", self.payload.clone()),
            ("validity", validity),
            ("verdict", self.verdict.clone()),
        ])
    }
}

/// Deterministic recovery `next_actions` hints for regime refusals (§15.7).
///
/// After `FFOREST-REF-143` (`ResponseCardMissing`), suggests `fforest forest regime treatments
/// --stand-type <t>` listing cards whose `GrowthValidity.regimes` cover `<t>`.
pub fn next_actions_for_regime_refusal(code: u16, stand_type: &str) -> Vec<String> {
    if code == REF_143.0 {
        return vec![format!(
            "fforest forest regime treatments --stand-type {stand_type}"
        )];
    }
    Vec::new()
}

/// Parse a §14.7 physical currency token (`cubic`, `tons`, `envelope`, `biomass`).
///
/// Priced currencies (`usd`, `dollars`, `lev`, `npv`, `cash`, `price`, etc.) are refused
/// (`FFOREST-REF-110`, exit 2; `ADR-GROW-13`, `INV-GROW-16`): use `fforest forest regime compare`
/// for priced views.
pub fn parse_physical_currency(raw: &str) -> Result<PhysicalCurrency, Failure> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "cubic" => Ok(PhysicalCurrency::Cubic),
        "tons" | "green_tons" | "green-tons" => Ok(PhysicalCurrency::GreenTons),
        "envelope" | "product_envelope" | "product-envelope" => {
            Ok(PhysicalCurrency::ProductEnvelope)
        }
        "biomass" | "biomass_carbon" | "biomass-carbon" => Ok(PhysicalCurrency::BiomassCarbonStock),
        other => Err(Failure::usage_at(
            "forest.growth.currency",
            format!(
                "unsupported physical currency `{other}`; growth verbs accept only cubic, tons, envelope, or biomass (use `fforest forest regime compare` for priced views)"
            ),
        )),
    }
}

/// Parse `--chain` for `forest inventory reconcile` (`B3D-WP-05b-09`).
///
/// Delegates directly to `fforest_growth::inventory::reconcile::parse_chain`: accepts `cruise`
/// and `scale` only; `mill` (reconciled in §24.3 at M3) refuses `FFOREST-REF-110` (exit 2).
pub fn parse_reconcile_chain(csv: &str) -> Result<Vec<ChainLink>, Failure> {
    parse_chain(csv).map_err(|refusal| {
        Failure::usage_at(
            refusal.where_().as_str(),
            format!(
                "invalid --chain `{csv}`; accepted values are `cruise` and `scale` only (mill reconciles in §24.3 at M3)"
            ),
        )
    })
}

/// Summary of the latest passing `GATE-GROW-HOLDOUT-01` record consumed by `forest growth contrast`
/// (`B3D-WP-05a-89`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HoldoutGateRecord {
    pub passed: bool,
    pub h_cal_y: u16,
    pub epoch_split: VintageSplitId,
}

/// Resolve `(h_cal_y, CalibrationFlag)` for a contrast horizon `horizon_y` from the latest passing
/// `GATE-GROW-HOLDOUT-01` record (`B3D-WP-05a-89`, `G-HCAL`).
///
/// - Without a passing record: `h_cal_y = 0`, every horizon carries
///   `NotCalibratable { reason: HorizonBeyondRecord }`.
/// - With a passing record (`h_cal_y > 0`): horizons `<= h_cal_y` carry
///   `HindcastOnly { split }` with that record's `epoch_split.json` digest; later horizons carry
///   `NotCalibratable { reason: HorizonBeyondRecord }` with `h_cal_y` preserved.
pub fn calibration_for_horizon(
    horizon_y: u16,
    latest_holdout: Option<HoldoutGateRecord>,
) -> (u16, CalibrationFlag) {
    match latest_holdout {
        Some(rec) if rec.passed && rec.h_cal_y > 0 => {
            if horizon_y <= rec.h_cal_y {
                (
                    rec.h_cal_y,
                    CalibrationFlag::HindcastOnly {
                        split: rec.epoch_split,
                    },
                )
            } else {
                (
                    rec.h_cal_y,
                    CalibrationFlag::NotCalibratable {
                        reason: NotCalibReason::HorizonBeyondRecord,
                    },
                )
            }
        }
        _ => (
            0,
            CalibrationFlag::NotCalibratable {
                reason: NotCalibReason::HorizonBeyondRecord,
            },
        ),
    }
}

/// Persisted `FMT-FITREC-1` receipt binding (`B3D-WP-05a-48`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FitReceiptPersistence {
    /// `BLAKE3 derive_key("FMT-FITREC-1")` over canonical P-8 `FitReceipt` bytes.
    pub fit_receipt_digest: Digest32,
    /// Underlying `FMT-CAS-1` content root storing the exact P-8 `FitReceipt` bytes.
    pub cas_root: Digest32,
    pub byte_len: u64,
}

/// Persist a K1 [`FitReceipt`] in CAS and index it by its `derive_key("FMT-FITREC-1")` digest
/// (`B3D-WP-05a-48`), returning both digests after verifying round-trip byte equality.
pub fn persist_fit_receipt_in_cas(
    store_dir: &Path,
    receipt: &FitReceipt,
) -> Result<FitReceiptPersistence, Failure> {
    let bytes = receipt.to_p8().map_err(Failure::from)?;
    let fit_receipt_digest = receipt.digest().map_err(Failure::from)?;
    fs::create_dir_all(store_dir)
        .map_err(|e| Failure::io(format!("{}: {e}", store_dir.display())))?;
    let mut cas = CasStore::open(store_dir)?;
    let stored = cas.put(bytes.as_slice())?;
    let index_dir = store_dir.join("forest").join("fit_receipts");
    fs::create_dir_all(&index_dir)
        .map_err(|e| Failure::io(format!("{}: {e}", index_dir.display())))?;
    let index_doc = obj([
        ("cas_root", stored.root.to_value()),
        ("domain", Value::str(FIT_RECEIPT_DOMAIN)),
        ("fit_receipt_digest", fit_receipt_digest.to_value()),
        ("len", Value::Int(i128::from(stored.len))),
    ]);
    let index_bytes = canonical::encode(&index_doc)
        .map_err(|e| Failure::refused(218, 8, format!("fit receipt index encode: {e}")))?;
    let index_path = index_dir.join(format!("{}.json", fit_receipt_digest.to_hex()));
    fs::write(&index_path, &index_bytes)
        .map_err(|e| Failure::io(format!("{}: {e}", index_path.display())))?;
    Ok(FitReceiptPersistence {
        fit_receipt_digest,
        cas_root: stored.root,
        byte_len: stored.len,
    })
}

/// Load and verify a persisted `FitReceipt` from CAS by its `FMT-FITREC-1` digest.
pub fn load_fit_receipt_from_cas(
    store_dir: &Path,
    fit_receipt_digest: Digest32,
) -> Result<FitReceipt, Failure> {
    let index_path = store_dir
        .join("forest")
        .join("fit_receipts")
        .join(format!("{}.json", fit_receipt_digest.to_hex()));
    let index_bytes = fs::read(&index_path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            Failure::refused(
                217,
                6,
                format!(
                    "fit receipt {} not found in store",
                    fit_receipt_digest.to_hex()
                ),
            )
        } else {
            Failure::io(format!("{}: {e}", index_path.display()))
        }
    })?;
    let index_val = parse_p8_value(&index_bytes)?;
    let cas_root = Digest32::from_value(
        index_val
            .get("cas_root")
            .ok_or_else(|| Failure::refused(218, 8, "fit receipt index missing cas_root"))?,
    )
    .map_err(|e| Failure::refused(218, 8, e.to_string()))?;
    let cas = CasStore::open(store_dir)?;
    let raw_bytes = cas.get(cas_root, 16 * 1024 * 1024)?;
    let actual_digest = Digest32::derive(FIT_RECEIPT_DOMAIN, &raw_bytes);
    if actual_digest != fit_receipt_digest {
        return Err(Failure::refused(
            218,
            8,
            "stored fit receipt bytes do not match FMT-FITREC-1 digest",
        ));
    }
    FitReceipt::from_p8(&raw_bytes).map_err(Failure::from)
}

/// One per-`(age_class, product, period)` drain-vs-capacity row (`B3D-WP-05a-96`, `IW-03`).
///
/// Capacity is exact `opening_stock / 5 y` (the 5-year age-class width). Mortality remains in its
/// own column, `growth_to_drain` is `Some(Ratio)` iff `drain > 0` (else `None`), and no cross-row
/// pooled ratio is ever emitted.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DrainCapacityRow {
    pub age_class: u8,
    pub product: ProductClass,
    pub period: Period,
    pub opening: ExactQty,
    pub closing: ExactQty,
    pub growth: ExactQty,
    pub drain: ExactQty,
    pub mortality: ExactQty,
    pub growth_to_drain: Option<Ratio>,
    /// Exact normalized annual age-class capacity: `opening / 5` (same unit/bases as `opening`).
    pub normalized_capacity_per_y: WideFrac,
}

// Capacity denominators can exceed i128 at high scales. Format the reduced
// integers losslessly, including for the largest ExactQty scale (255).
fn decimal(value: &WideInt) -> String {
    let mut n = value.abs();
    let ten = WideInt::from_i128(10);
    let mut digits = Vec::new();
    let mut work = WorkBudget::default();
    loop {
        let (q, rem) = n
            .div_rem(&ten, &mut work)
            .expect("bounded ExactQty decimal");
        digits.push(char::from(
            b'0' + rem.to_i128().expect("base-ten digit") as u8,
        ));
        if q.is_zero() {
            break;
        }
        n = q;
    }
    if value.is_negative() {
        digits.push('-');
    }
    digits.into_iter().rev().collect()
}

impl DrainCapacityRow {
    pub fn from_drain_row(row: &DrainRow) -> Result<Self, Failure> {
        let mut work = WorkBudget::default();
        let cap = (|| {
            let scale = WideInt::from_i128(10).pow(u128::from(row.opening.scale), &mut work)?;
            let denom = scale.mul(&WideInt::from_i128(5), &mut work)?;
            WideFrac::new(WideInt::from_i128(row.opening.mantissa), denom, &mut work)
        })()
        .map_err(|err| Failure::from(err.refusal()))?;
        Ok(Self {
            age_class: row.age_class,
            product: row.product,
            period: row.period,
            opening: row.opening,
            closing: row.closing,
            growth: row.growth,
            drain: row.drain,
            mortality: row.mortality,
            growth_to_drain: row.growth_to_drain,
            normalized_capacity_per_y: cap,
        })
    }

    pub fn to_value(&self) -> Value {
        let gtd = match self.growth_to_drain {
            Some(r) => r.to_value(),
            None => Value::Null,
        };
        obj([
            ("age_class", self.age_class.to_value()),
            ("closing", self.closing.to_value()),
            ("drain", self.drain.to_value()),
            ("growth", self.growth.to_value()),
            ("growth_to_drain", gtd),
            ("mortality", self.mortality.to_value()),
            (
                "normalized_capacity_per_y",
                obj([
                    (
                        "den",
                        Value::str(decimal(self.normalized_capacity_per_y.denominator())),
                    ),
                    (
                        "num",
                        Value::str(decimal(self.normalized_capacity_per_y.numerator())),
                    ),
                    ("width_years", Value::Int(5)),
                ]),
            ),
            ("opening", self.opening.to_value()),
            ("period", self.period.to_value()),
            ("product", self.product.to_value()),
        ])
    }
}

/// Build the per-`(age_class, product, period)` drain-vs-capacity report from verified
/// [`RollForward`] rows (`B3D-WP-05a-96`, `IW-03`, `E212`).
pub fn inventory_drain_report(rows: &[RollForward]) -> Result<Vec<DrainCapacityRow>, Failure> {
    let table = drain_by_age_product(rows).map_err(Failure::from)?;
    table
        .rows()
        .iter()
        .map(DrainCapacityRow::from_drain_row)
        .collect()
}

/// Canonical `job.accepted` + `JobView` payload for §29.7 `async_job` verbs (including
/// `forest regime search` under `B3D-WP-05b-15`, `B3D-LEAD-12`).
pub fn async_job_accepted_value(verb: &str, request_digest: Digest32, wait_s: u32) -> Value {
    let job_hash = Digest32::derive("FMT-JOB-1/id", request_digest.0.as_slice());
    let job_id = format!("JOB-{}", job_hash.to_hex());
    let next = format!("fforest job status {job_id}");
    obj([
        ("flags", no_claim_flags_value()),
        (
            "job",
            obj([
                ("job_id", Value::str(job_id.as_str())),
                ("request_digest", request_digest.to_value()),
                ("state", Value::str("accepted")),
                ("verb", Value::str(verb)),
                ("wait_s", Value::Int(i128::from(wait_s))),
            ]),
        ),
        (
            "next_actions",
            Value::Array(vec![Value::str(next.as_str())]),
        ),
        ("status", Value::str("job.accepted")),
    ])
}

/// Filter a [`CardSet`] for response cards whose `GrowthValidity.regimes` contain `stand_type`
/// using exact §26.5 `StandClassRule.class_key` string equality (`B3D-WP-05b-14`).
pub fn filter_treatments_by_class_key<'a>(
    cards: &'a CardSet,
    stand_type: &str,
) -> Vec<&'a ResponseCardEntry> {
    cards
        .entries()
        .iter()
        .filter(|entry| entry.card.validity.regimes.contains(stand_type))
        .collect()
}

/// Encode a treatment-card listing row (`lineage`, `band`, `box`, `source`, `treatment`,
/// `card_ref`) for `forest regime treatments`.
pub fn treatment_card_row_value(entry: &ResponseCardEntry) -> Value {
    obj([
        ("band", entry.card.band.to_value()),
        ("box", entry.card.validity.to_value()),
        ("card_ref", entry.card_ref.to_value()),
        ("evidence", entry.card.evidence.to_value()),
        ("lineage", entry.lineage.to_value()),
        ("source", entry.card.source.to_value()),
        ("treatment", entry.card.treatment.to_value()),
    ])
}

/// S1 appender of `FMT-BELIEF-1` [`Evidence`] events into `CELL-EVID` as
/// `RecordKind::Custom(CUSTOM_GROWTH_EVIDENCE)` (`Custom(501)`, `author_required = false`;
/// `B3D-WP-05a-04`).
///
/// Appends each event in `log` in order. Superseding entries cite the committed record digest of
/// the superseded entry; no edit or delete path exists.
pub fn append_evidence_log_to_cell_evid(
    store_dir: &Path,
    world: WorldKind,
    options: StoreOptions,
    log: &EvidenceLog,
    recorded: TimeBounds,
) -> Result<Vec<Digest32>, Failure> {
    if log.is_empty() {
        return Err(Failure::usage("evidence log contains no events to append"));
    }
    fs::create_dir_all(store_dir)
        .map_err(|e| Failure::io(format!("{}: {e}", store_dir.display())))?;
    let mut journal = CellJournal::open(store_dir, CELL_EVID, world, options)?;
    let head = journal
        .head()?
        .unwrap_or_else(|| CommittedHead::genesis(CELL_EVID));
    let batch = prepare_batch(head, log, recorded, &BTreeMap::new())?;
    batch.publish(store_dir, &mut journal, || Ok(()))?;
    Ok(batch.digests)
}

// Construct the same chain before any write. One expected-head comparison protects
// the complete batch, including the prefix against which the prior cut was checked.
struct PreparedBatch {
    head: CommittedHead,
    digests: Vec<Digest32>,
    bodies: Vec<Vec<u8>>,
    records: Vec<LedgerRecord>,
}

fn prepare_batch(
    head: CommittedHead,
    log: &EvidenceLog,
    recorded: TimeBounds,
    committed: &BTreeMap<u32, Digest32>,
) -> Result<PreparedBatch, Failure> {
    if log.is_empty() {
        return Err(Failure::usage("evidence log contains no events to append"));
    }
    let mut digests = Vec::new();
    let mut batch = Vec::new();
    let mut bodies = Vec::new();
    let mut prev = head.digest();
    for entry in log.entries() {
        let body = fmt_belief::encode(&entry.event)?;
        let root = fforest_core::cas::root(&body)
            .map_err(|e| Failure::refused(218, 8, format!("evidence CAS root: {e:?}")))?;
        // EvidenceLog targets are earlier dense indices in this batch.
        // A correction from a file names a digest in the verified prior cut.
        let cites = match entry.supersedes {
            Some(index) => vec![
                *digests
                    .get(index as usize)
                    .ok_or_else(|| Failure::refused(218, 8, "missing superseded evidence"))?,
            ],
            None => committed.get(&entry.id).copied().into_iter().collect(),
        };
        let seq = head
            .seq()
            .checked_add(batch.len() as u64 + 1)
            .ok_or_else(|| Failure::refused(218, 8, "evidence sequence exhausted"))?;
        let record = LedgerRecord {
            cell: CELL_EVID,
            epoch: head.epoch(),
            seq,
            prev,
            body: root,
            cites,
            kind: RecordKind::Custom(CUSTOM_GROWTH_EVIDENCE),
            author: None,
            recorded,
        };
        prev = record
            .digest()
            .map_err(|e| Failure::refused(218, 8, e.to_string()))?;
        bodies.push(body);
        batch.push(record);
        digests.push(prev);
    }
    Ok(PreparedBatch {
        head,
        digests,
        bodies,
        records: batch,
    })
}

impl PreparedBatch {
    fn publish(
        &self,
        base: &Path,
        journal: &mut CellJournal,
        stage_inputs: impl FnOnce() -> Result<(), Failure>,
    ) -> Result<(), Failure> {
        // A read-only or unsupported store must refuse before even an
        // unreferenced cut, tally or CAS object can become visible.
        journal.check_write_admission()?;
        stage_inputs()?;
        let mut cas = CasStore::open(base)?;
        for (body, record) in self.bodies.iter().zip(&self.records) {
            if cas.put_bytes(body)?.root != record.body {
                return Err(Failure::refused(218, 8, "evidence CAS identity changed"));
            }
        }
        if journal.head()?.is_none() {
            journal.genesis()?;
        }
        let anchor = journal.anchor()?;
        journal.append(self.head.expected(), &anchor, &self.records, |_| Ok(()))?;
        Ok(())
    }
}

/// Append a single superseding `Evidence` event citing an already-committed `CELL-EVID` record
/// digest (`B3D-WP-05a-04`). Never edits or deletes prior records.
pub fn supersede_evidence_in_cell_evid(
    store_dir: &Path,
    world: WorldKind,
    options: StoreOptions,
    supersedes_record: Digest32,
    replacement: &Evidence,
    recorded: TimeBounds,
) -> Result<Digest32, Failure> {
    let mut journal = CellJournal::open(store_dir, CELL_EVID, world, options)?;
    let head = journal.head()?.ok_or_else(|| {
        Failure::refused(217, 6, "CELL-EVID has no committed records to supersede")
    })?;
    let existing = journal.records_through(head.seq(), head.digest())?;
    let events = cut_events(store_dir, &existing, recorded.hi)?;
    if events.has_newer {
        return Err(Failure::refused(238, 6, "a newer evidence head exists"));
    }
    let mut log = EvidenceLog::new();
    let id = log.push(replacement.clone());
    let corrections = BTreeMap::from([(id, supersedes_record)]);
    events.check_targets(&corrections)?;
    let batch = prepare_batch(head, &log, recorded, &corrections)?;
    batch.publish(store_dir, &mut journal, || Ok(()))?;
    Ok(batch.digests[0])
}

// ------------------------------------------------------------------------------------------------ helpers

fn store_options(writable: bool) -> Result<StoreOptions, Failure> {
    if !writable {
        return Ok(StoreOptions {
            storage_model: StorageModel::ReadOnly,
            ..StoreOptions::default()
        });
    }
    if let Some(hex) = crate::env_var("FFOREST_STORAGE_EVIDENCE")
        && !hex.is_empty()
    {
        let evidence = parse_digest(&hex)?;
        return Ok(StoreOptions {
            storage_model: StorageModel::RecordedExt4LinuxX86_64 { evidence },
            ..StoreOptions::default()
        });
    }
    Ok(StoreOptions::default())
}

fn read_input(path: &Path) -> Result<Vec<u8>, Failure> {
    fs::read(path).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => {
            Failure::refused(217, 6, format!("missing forest input {}", path.display()))
        }
        _ => Failure::io(format!("{}: {e}", path.display())),
    })
}

fn resolve_forest_world(args: &Invocation, base: &Path) -> Result<WorldKind, Failure> {
    let (selector, stored) = validate_selector_against_store(args, base)?;
    if let Some(world) = stored {
        return Ok(world);
    }
    match selector {
        WorldSelector::Shadow(tenant) => Ok(WorldKind::Shadow { tenant }),
        WorldSelector::Real(tenant) => Ok(WorldKind::Real { tenant }),
        WorldSelector::Sim(_) => {
            let bytes = read_input(&base.join("forest/world.json"))?;
            let world = WorldKind::from_value(&parse_p8_value(&bytes)?)
                .map_err(|e| Failure::refused(218, 8, e.to_string()))?;
            if !selector.matches(&world) {
                return Err(Failure::refused(308, 7, "simulation world mismatch"));
            }
            Ok(world)
        }
        WorldSelector::Replay(_) => Err(Failure::refused(
            217,
            6,
            "no committed world header supplies the requested Replay anchor",
        )),
    }
}

fn parse_forest_time(raw: &str) -> Result<ForestTime, Failure> {
    let trimmed = raw.trim();
    if let Ok(micros) = trimmed.parse::<i64>() {
        return Ok(ForestTime::from_micros(micros));
    }
    let (date_part, time_part) = match trimmed.split_once('T') {
        Some((d, t)) => (d, Some(t)),
        None => (trimmed, None),
    };
    let mut dp = date_part.split('-');
    let year: i32 = dp
        .next()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| Failure::usage(format!("invalid timestamp `{raw}`")))?;
    let month: u8 = dp
        .next()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| Failure::usage(format!("invalid timestamp `{raw}`")))?;
    let day: u8 = dp
        .next()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| Failure::usage(format!("invalid timestamp `{raw}`")))?;
    if dp.next().is_some() {
        return Err(Failure::usage(format!("invalid timestamp `{raw}`")));
    }
    let civil = CivilDate::new(year, month, day)
        .map_err(|_| Failure::usage(format!("invalid calendar date in `{raw}`")))?;
    let micros_of_day = match time_part {
        None => 0u64,
        Some(tp) => {
            let clean = tp
                .strip_suffix('Z')
                .ok_or_else(|| Failure::usage(format!("timestamp `{raw}` must end in Z")))?;
            let mut hms = clean.split(':');
            let hour: u64 = hms
                .next()
                .and_then(|s| s.parse().ok())
                .filter(|&h| h < 24)
                .ok_or_else(|| Failure::usage(format!("invalid hour in `{raw}`")))?;
            let min: u64 = hms
                .next()
                .and_then(|s| s.parse().ok())
                .filter(|&m| m < 60)
                .ok_or_else(|| Failure::usage(format!("invalid minute in `{raw}`")))?;
            let sec: u64 = hms
                .next()
                .and_then(|s| s.parse().ok())
                .filter(|&s| s < 60)
                .ok_or_else(|| Failure::usage(format!("invalid second in `{raw}`")))?;
            if hms.next().is_some() {
                return Err(Failure::usage(format!("invalid time in `{raw}`")));
            }
            ((hour * 3600) + (min * 60) + sec) * 1_000_000
        }
    };
    ForestTime::from_civil(civil, micros_of_day)
        .ok_or_else(|| Failure::usage(format!("timestamp `{raw}` out of ForestTime range")))
}

fn ledger_clock_bounds() -> Result<TimeBounds, Failure> {
    let t = if let Some(raw_us) = crate::env_var("FFOREST_LEDGER_CLOCK_US")
        && !raw_us.is_empty()
    {
        let micros: i64 = raw_us.parse().map_err(|_| {
            Failure::usage("FFOREST_LEDGER_CLOCK_US must be an i64 microsecond timestamp")
        })?;
        ForestTime::from_micros(micros)
    } else {
        fforest_runtime::wall_clock()
    };
    TimeBounds::new(
        t,
        t,
        TimeEvidence {
            source: TimeSource::HostClock,
            receipt: None,
        },
    )
    .map_err(|e| Failure::usage(e.to_string()))
}

fn safe_key(raw: &str) -> Result<&str, Failure> {
    if raw.is_empty() || raw == "." || raw == ".." || raw.contains(['/', '\\', '\0']) {
        return Err(Failure::usage("expected one store key"));
    }
    Ok(raw)
}

fn landbase_id(base: &Path) -> Result<LandbaseId, Failure> {
    let bytes = read_input(&base.join("forest/landbase_id.txt"))?;
    let raw = std::str::from_utf8(&bytes).map_err(|e| Failure::refused(218, 8, e.to_string()))?;
    Digest32::from_hex_full(raw.trim())
        .map(LandbaseId)
        .map_err(|e| Failure::refused(218, 8, e.to_string()))
}

struct CutEvents {
    digests: Vec<Digest32>,
    superseded: BTreeSet<Digest32>,
    active_cruises: BTreeMap<Digest32, (Design, TallyRef)>,
    verified_bodies: usize,
    has_newer: bool,
}

impl CutEvents {
    fn check_targets(&self, corrections: &BTreeMap<u32, Digest32>) -> Result<(), Failure> {
        if corrections.is_empty() {
            return Ok(());
        }
        let mut targets = BTreeSet::new();
        for &digest in corrections.values() {
            if self.superseded.contains(&digest) || !targets.insert(digest) {
                return Err(Failure::refused(238, 6, "evidence already superseded"));
            }
        }
        for digest in &self.digests {
            targets.remove(digest);
        }
        if let Some(missing) = targets.first() {
            return Err(Failure::refused(
                217,
                6,
                format!(
                    "growth evidence {} not found in selected cut",
                    missing.to_hex()
                ),
            ));
        }
        Ok(())
    }
}

// A journal digest binds a CAS root, but only the retained bytes can establish
// that the root still resolves to canonical growth evidence. Count repeated
// observations separately in the cut, verifying each distinct body once.
fn cut_events(
    base: &Path,
    records: &[LedgerRecord],
    as_of: ForestTime,
) -> Result<CutEvents, Failure> {
    let cas = CasStore::open(base)?;
    let mut verified = BTreeMap::new();
    let mut active_cruises = BTreeMap::new();
    let mut digests = Vec::new();
    let mut superseded = BTreeSet::new();
    let mut has_newer = false;
    for rec in records {
        if rec.kind != RecordKind::Custom(CUSTOM_GROWTH_EVIDENCE) {
            continue;
        }
        if rec.recorded.hi > as_of {
            has_newer = true;
            continue;
        }
        let digest = rec
            .digest()
            .map_err(|e| Failure::refused(218, 8, e.to_string()))?;
        // A repeated body can belong to different records. Only the cited
        // record is retired by a correction, and only from this cut onward.
        let cruise = match verified.entry(rec.body) {
            std::collections::btree_map::Entry::Occupied(entry) => *entry.get(),
            std::collections::btree_map::Entry::Vacant(entry) => {
                let bytes = cas.get(rec.body, fforest_ledger::verbs::DEFAULT_MAX_BYTES)?;
                *entry.insert(match fmt_belief::decode::<Evidence>(&bytes)? {
                    Evidence::CruisePlot { design, tally } => Some((design, tally)),
                    _ => None,
                })
            }
        };
        if let Some(plot) = cruise {
            active_cruises.insert(digest, plot);
        }
        superseded.extend(rec.cites.iter().copied());
        digests.push(digest);
    }
    active_cruises.retain(|digest, _| !superseded.contains(digest));
    Ok(CutEvents {
        digests,
        superseded,
        active_cruises,
        verified_bodies: verified.len(),
        has_newer,
    })
}

fn evidence_records(base: &Path, world: &WorldKind) -> Result<Vec<LedgerRecord>, Failure> {
    let journal = CellJournal::open(base, CELL_EVID, world.clone(), store_options(false)?)?;
    Ok(journal.records()?)
}

fn read_cut(
    base: &Path,
    id: EvidenceCutId,
    world: &WorldKind,
) -> Result<(EvidenceCut, CutEvents), Failure> {
    let records = evidence_records(base, world)?;
    verify_cut(base, id, &records)
}

fn verify_cut(
    base: &Path,
    id: EvidenceCutId,
    records: &[LedgerRecord],
) -> Result<(EvidenceCut, CutEvents), Failure> {
    let bytes = read_input(
        &base
            .join("forest/cuts")
            .join(format!("{}.json", id.0.to_hex())),
    )?;
    let cut = fmt_belief::decode::<EvidenceCut>(&bytes)?;
    let events = cut_events(base, records, cut.as_of)?;
    let actual = EvidenceCut::from_event_digests(cut.as_of, landbase_id(base)?, &events.digests);
    if id != cut.id || cut != actual {
        return Err(Failure::refused(
            218,
            8,
            "evidence cut disagrees with the selected store",
        ));
    }
    Ok((cut, events))
}

fn persist(base: &Path, dir: &str, key: &str, bytes: &[u8]) -> Result<(), Failure> {
    use std::io::{ErrorKind, Write};
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);

    let io = |e: std::io::Error| Failure::io(e.to_string());
    let forest = base.join("forest");
    let dir = forest.join(dir);
    for parent in [&forest, &dir] {
        fs::create_dir_all(parent).map_err(io)?;
        if !fs::symlink_metadata(parent).map_err(io)?.is_dir() {
            return Err(Failure::refused(218, 8, "unsafe forest directory"));
        }
    }
    // Publish only complete bytes. Another writer may have won the same digest.
    let path = dir.join(format!("{key}.json"));
    let (tmp, mut file) = loop {
        let tmp = dir.join(format!(
            ".{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        match fs::File::create_new(&tmp) {
            Ok(f) => break (tmp, f),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(io(e)),
        }
    };
    let publish = (|| {
        file.write_all(bytes)
            .and_then(|_| file.sync_all())
            .map_err(io)?;
        match fs::hard_link(&tmp, &path) {
            Ok(()) => (),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                if !fs::symlink_metadata(&path).map_err(io)?.is_file()
                    || read_input(&path)? != bytes
                {
                    return Err(Failure::refused(218, 8, "conflicting saved forest bytes"));
                }
            }
            Err(e) => return Err(io(e)),
        }
        #[cfg(unix)]
        for parent in [dir.as_path(), forest.as_path(), base] {
            fs::File::open(parent)
                .and_then(|f| f.sync_all())
                .map_err(io)?;
        }
        Ok(())
    })();
    publish.and(fs::remove_file(tmp).map_err(io))
}

fn load_card_set(args: &Invocation, base: &Path) -> Result<CardSet, Failure> {
    let path = if let Some(explicit) = args.flags.get("--cards") {
        PathBuf::from(explicit)
    } else {
        let default_path = base.join("forest").join("cards.json");
        if !default_path.is_file() {
            return Ok(CardSet::default());
        }
        default_path
    };
    let bytes = fs::read(&path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            Failure::refused(
                217,
                6,
                format!("card set file not found: {}", path.display()),
            )
        } else {
            Failure::io(format!("{}: {e}", path.display()))
        }
    })?;
    let val = parse_p8_value(&bytes)?;
    let arr = val.as_array().ok_or_else(|| {
        Failure::refused(
            218,
            8,
            "card set must be a JSON array of ResponseCardEnvelope",
        )
    })?;
    let mut entries = Vec::with_capacity(arr.len());
    for item in arr {
        let env = ResponseCardEnvelope::from_value(item).map_err(|e| {
            Failure::refused(218, 8, format!("malformed ResponseCardEnvelope: {e}"))
        })?;
        entries.push(env.into_entry()?);
    }
    CardSet::new(entries).map_err(Failure::from)
}

fn parse_horizon_years(raw: &str) -> Result<u16, Failure> {
    let trimmed = raw.trim();
    let num = trimmed.strip_suffix('y').unwrap_or(trimmed);
    let years: u16 = num
        .parse()
        .map_err(|_| Failure::usage(format!("invalid --horizon `{raw}`; expected e.g. 30y")))?;
    if years == 0 || years > 200 {
        return Err(Failure::usage(format!(
            "--horizon `{raw}` out of bounds (1..=200 years)"
        )));
    }
    Ok(years)
}

// ------------------------------------------------------------------------------------------------ M0 verb implementations

pub(crate) fn run_inventory_cut(args: &Invocation) -> Result<Value, Failure> {
    let base = store_root(args);
    let world = resolve_forest_world(args, &base)?;
    let as_of = parse_forest_time(args.required("--as-of")?)?;
    let dry_run = args.flags.contains_key("--dry-run");
    let landbase = landbase_id(&base)?;
    let events = cut_events(&base, &evidence_records(&base, &world)?, as_of)?;
    let cut = EvidenceCut::from_event_digests(as_of, landbase, &events.digests);
    let cut_bytes = fmt_belief::encode(&cut).map_err(Failure::from)?;
    if !dry_run {
        persist(&base, "cuts", &cut.id.0.to_hex(), &cut_bytes)?;
    }
    let payload = obj([
        ("as_of", as_of.to_value()),
        ("dry_run", Value::Bool(dry_run)),
        ("event_count", Value::Int(events.digests.len() as i128)),
        (
            "verified_event_bodies",
            Value::Int(events.verified_bodies as i128),
        ),
        ("evidence_cut_id", cut.id.to_value()),
        ("events_digest", cut.events.to_value()),
        ("landbase", cut.landbase.to_value()),
    ]);
    let mut env = GrowthEnvelope::new(payload);
    env.evidence_cut = Some(cut.id);
    env.next_actions.push(format!(
        "fforest forest inventory assimilate --cut {} --evidence <path>",
        cut.id.0.to_hex()
    ));
    Ok(env.to_value())
}

// A TallyRef is the plain BLAKE3 of P-8 points, distinct from the CAS
// root of a journal body. Only a verified observation can select this file.
fn stored_tally(base: &Path, digest: Digest32) -> Result<Option<Vec<u8>>, Failure> {
    let forest = base.join("forest");
    let dir = forest.join("tallies");
    let file = dir.join(format!("{}.json", digest.to_hex()));
    for path in [&forest, &dir] {
        match fs::symlink_metadata(path) {
            Ok(m) if m.is_dir() => {}
            Ok(_) => return Err(Failure::refused(218, 8, "unsafe cruise tally path")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(Failure::io(e.to_string())),
        }
    }
    match fs::symlink_metadata(&file) {
        Ok(m) if m.is_file() => read_input(&file).map(Some),
        Ok(_) => Err(Failure::refused(
            218,
            8,
            "expected a regular cruise tally file",
        )),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(Failure::io(e.to_string())),
    }
}

fn evidence_item(
    item: &Value,
    world: &WorldKind,
    tallies: &mut BTreeMap<Digest32, Vec<u8>>,
) -> Result<Evidence, Failure> {
    match item.get("kind").and_then(Value::as_str) {
        Some("Projection" | "CachedProjection" | "TreeListProjection" | "YieldTable") => {
            return Err(Failure::from(reject_projection_as_evidence(
                "forest.inventory.assimilate.projection_as_evidence",
            )));
        }
        Some("FvsOutput" | "OracleOutput" | "SimOracle") => {
            return Err(Failure::from(
                Refusal::at(REF_709, "forest.inventory.assimilate.oracle_as_evidence")
                    .expect("registered REF_709"),
            ));
        }
        _ => {}
    }
    // Accept points only at the Sim input boundary. The journal still sees
    // ordinary FMT-BELIEF-1 evidence, including for Supersede and previews.
    let malformed = |e| Failure::refused(218, 8, format!("malformed Evidence item: {e}"));
    let ev = if let Some(plot) = item.get("CruisePlot")
        && let Some(rows @ Value::Array(_)) = plot.get("tally")
    {
        if !matches!(world, WorldKind::Sim { .. }) {
            return Err(Failure::refused(218, 8, "inline cruise points require Sim"));
        }
        canonical::require_fields(item, &["CruisePlot"]).map_err(malformed)?;
        canonical::require_fields(plot, &["design", "tally"]).map_err(malformed)?;
        let design =
            Design::from_value(plot.get("design").expect("required")).map_err(malformed)?;
        validate_design(&design)?;
        let Design::Cruise { points, .. } = design else {
            return Err(Failure::refused(218, 8, "expected a cruise design"));
        };
        let tally = CruiseTally::from_value(rows).map_err(malformed)?;
        let bytes = tally.to_p8_bytes()?;
        if tally.points.len() != usize::from(points)
            || bytes != canonical::encode(rows).map_err(malformed)?
        {
            return Err(Failure::refused(
                218,
                8,
                "expected canonical points matching the cruise design",
            ));
        }
        let id = tally.content_digest()?;
        tallies.entry(id.0).or_insert(bytes);
        Evidence::CruisePlot { design, tally: id }
    } else {
        Evidence::from_value(item).map_err(malformed)?
    };
    ev.validate().map_err(Failure::from)?;
    Ok(ev)
}

pub(crate) fn run_inventory_assimilate(args: &Invocation) -> Result<Value, Failure> {
    let base = store_root(args);
    let world = resolve_forest_world(args, &base)?;
    let prior_cut_raw = args.required("--cut")?;
    let prior_cut = EvidenceCutId(parse_digest(
        prior_cut_raw.strip_prefix("CUT-").unwrap_or(prior_cut_raw),
    )?);
    let evidence_path = PathBuf::from(args.required("--evidence")?);
    let dry_run = args.flags.contains_key("--dry-run");

    let raw_bytes = fs::read(&evidence_path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            Failure::refused(
                217,
                6,
                format!("evidence file not found: {}", evidence_path.display()),
            )
        } else {
            Failure::io(format!("{}: {e}", evidence_path.display()))
        }
    })?;
    let val = parse_p8_value(&raw_bytes)?;
    guard_agent_settable_value(&val)?;

    let mut log = EvidenceLog::new();
    let mut corrections = BTreeMap::new();
    let mut tallies = BTreeMap::new();
    for item in val.as_array().unwrap_or_else(|| std::slice::from_ref(&val)) {
        if item.get("kind").and_then(Value::as_str) == Some("Supersede") {
            canonical::require_fields(item, &["kind", "replacement", "supersedes"])
                .map_err(|e| Failure::refused(218, 8, format!("invalid correction: {e}")))?;
            let target = Digest32::from_value(item.get("supersedes").expect("required"))
                .map_err(|e| Failure::refused(218, 8, format!("invalid supersedes digest: {e}")))?;
            let id = log.push(evidence_item(
                item.get("replacement").expect("required"),
                &world,
                &mut tallies,
            )?);
            corrections.insert(id, target);
        } else {
            log.push(evidence_item(item, &world, &mut tallies)?);
        }
    }

    let recorded = ledger_clock_bounds()?;
    let mut journal = CellJournal::open(&base, CELL_EVID, world.clone(), store_options(!dry_run)?)?;
    let head = journal
        .head()?
        .unwrap_or_else(|| CommittedHead::genesis(CELL_EVID));
    // Read only the prefix protected by the expected head used for publication.
    let records = if head.seq() == 0 {
        Vec::new()
    } else {
        journal.records_through(head.seq(), head.digest())?
    };
    let (prior, events) = verify_cut(&base, prior_cut, &records)?;
    if events.has_newer {
        return Err(Failure::refused(238, 6, "a newer evidence head exists"));
    }
    // Cut visibility is inclusive. An append at as_of would change the prior cut.
    if recorded.hi <= prior.as_of {
        return Err(Failure::usage(
            "evidence clock must be later than the selected cut",
        ));
    }
    events.check_targets(&corrections)?;
    let mut all_digests = events.digests;
    let batch = prepare_batch(head, &log, recorded, &corrections)?;
    all_digests.extend_from_slice(&batch.digests);
    let new_cut = EvidenceCut::from_event_digests(recorded.hi, prior.landbase, &all_digests);
    // Check every conflict before publishing any part of a mixed batch.
    for (&digest, bytes) in &tallies {
        if let Some(prior) = stored_tally(&base, digest)?
            && prior != *bytes
        {
            return Err(Failure::refused(218, 8, "conflicting saved cruise tally"));
        }
    }
    if !dry_run {
        // A losing writer can leave an unreferenced file. read_cut checks the
        // journal, so it cannot turn that file into a committed observation.
        batch.publish(&base, &mut journal, || {
            for (digest, bytes) in tallies {
                persist(&base, "tallies", &digest.to_hex(), &bytes)?;
            }
            persist(
                &base,
                "cuts",
                &new_cut.id.0.to_hex(),
                &fmt_belief::encode(&new_cut)?,
            )
        })?;
    }

    let payload = obj([
        ("appended_records", batch.digests.to_value()),
        ("cell", Value::str("CELL-EVID")),
        ("dry_run", Value::Bool(dry_run)),
        ("new_cut", new_cut.id.to_value()),
        ("prior_cut", prior_cut.to_value()),
        (
            "record_kind_custom",
            Value::Int(i128::from(CUSTOM_GROWTH_EVIDENCE)),
        ),
    ]);
    let mut env = GrowthEnvelope::new(payload);
    env.evidence_cut = Some(new_cut.id);
    env.ess = Value::Object(Vec::new());
    env.next_actions.push(
        "fforest forest inventory show --ownership --quantity ba,tpa,vol --support ownership"
            .to_owned(),
    );
    Ok(env.to_value())
}

pub(crate) fn run_inventory_show(args: &Invocation) -> Result<Value, Failure> {
    let base = store_root(args);
    let world = resolve_forest_world(args, &base)?;
    let stand_arg = args.flags.get("--stand");
    let ownership = args.flags.contains_key("--ownership");
    if stand_arg.is_some() == ownership {
        return Err(Failure::usage(
            "specify exactly one of --stand <id> or --ownership",
        ));
    }
    let quantity_csv = args.required("--quantity")?;
    let mut quantities = Vec::new();
    for q in quantity_csv.split(',') {
        let token = q.trim();
        if !matches!(token, "ba" | "tpa" | "vol") {
            return Err(Failure::usage(format!(
                "unknown --quantity `{token}`; expected subset of ba,tpa,vol"
            )));
        }
        quantities.push(Value::str(token));
    }
    let support = args.required("--support")?;
    if !matches!(support, "stand" | "ownership") {
        return Err(Failure::usage(format!(
            "unknown --support `{support}`; expected stand or ownership"
        )));
    }
    if ownership && support != "ownership" {
        return Err(Failure::usage("--ownership requires --support ownership"));
    }

    if stand_arg.is_some() && support != "stand" {
        return Err(Failure::usage("--stand requires --support stand"));
    }
    let mut env = physical::inventory(&base, &world, stand_arg.map(String::as_str), &quantities)?;
    env.payload = obj([
        ("quantities", Value::Array(quantities)),
        ("target", env.payload),
    ]);
    Ok(env.to_value())
}

pub(crate) fn run_growth_project(args: &Invocation) -> Result<Value, Failure> {
    let base = store_root(args);
    let world = resolve_forest_world(args, &base)?;
    let raw = args.required("--cut")?;
    let cut = EvidenceCutId(parse_digest(raw.strip_prefix("CUT-").unwrap_or(raw))?);
    let horizon = parse_horizon_years(args.required("--horizon")?)?;
    let currency = parse_physical_currency(args.required("--currency")?)?;
    if let Some(projected) =
        physical::project_posterior(args, &base, &world, cut, horizon, currency)?
    {
        return Ok(projected);
    }
    let run = physical::run(args, &base, world, cut, Some((horizon, currency)))?;
    let c = &run.column;
    let payload = obj([
        ("currency", currency.to_value()),
        ("cut", cut.to_value()),
        ("horizon_y", horizon.to_value()),
        ("priced", Value::Bool(false)),
        (
            "rotation",
            run.details.get("rotation").cloned().unwrap_or(Value::Null),
        ),
        (
            "production",
            run.details
                .get("production")
                .expect("compiled production")
                .clone(),
        ),
        ("receipt_digest", run.digest.to_value()),
        ("regime", c.regime.to_value()),
        ("stand", c.stand.to_value()),
        ("column_ref", c.column_ref.to_value()),
        (
            "step_witnesses",
            run.details
                .get("step_witnesses")
                .expect("compiled steps")
                .clone(),
        ),
        ("terminal_state", c.terminal_state.to_value()),
        ("events", c.events.to_value()),
        // Dated quantities only, as in the saved column explanation.
        ("cash_events", c.cash.to_value()),
        ("validity", c.validity.to_value()),
        (
            "product_order",
            fforest_growth::state::PRODUCTS.to_vec().to_value(),
        ),
        ("balance_unit", Value::str("ft3/ac")),
    ]);
    let mut env = GrowthEnvelope::new(payload);
    env.evidence_cut = Some(cut);
    env.spec_hash = Some(c.belief.spec);
    env.realization_set = Some(c.belief.set);
    env.validity_in = c.validity.out.is_empty();
    env.validity_out_share = c.validity.out_share;
    env.next_actions
        .push("fforest forest growth family show --axis diameter".into());
    Ok(env.to_value())
}

pub(crate) fn run_growth_family_show(args: &Invocation) -> Result<Value, Failure> {
    let base = store_root(args);
    let _world = resolve_forest_world(args, &base)?;
    let axis = safe_key(args.required("--axis")?)?;
    if axis.trim().is_empty() {
        return Err(Failure::usage("--axis cannot be empty"));
    }

    let family_path = base
        .join("forest")
        .join("families")
        .join(format!("{axis}.json"));
    let members_val = if family_path.is_file() {
        let bytes = fs::read(&family_path)
            .map_err(|e| Failure::io(format!("{}: {e}", family_path.display())))?;
        let val = parse_p8_value(&bytes)?;
        // INV-P1: any sealed member in the family file is stripped down to its content hash only.
        let mut sanitized = Vec::new();
        let malformed = || Failure::refused(218, 8, "invalid growth family member");
        for item in val
            .get("members")
            .and_then(Value::as_array)
            .ok_or_else(malformed)?
        {
            match item.get("sealed") {
                Some(Value::Bool(false)) => sanitized.push(item.clone()),
                Some(Value::Bool(true)) => {
                    let hash = match item.get("hash") {
                        Some(value) => Digest32::from_value(value).map_err(|_| malformed())?,
                        None => Digest32::derive(
                            "FMT-BELIEF-1/sealed-member",
                            &canonical::encode(item).map_err(|_| malformed())?,
                        ),
                    };
                    sanitized.push(obj([
                        ("hash", hash.to_value()),
                        ("sealed", Value::Bool(true)),
                    ]));
                }
                _ => return Err(malformed()),
            }
        }
        Value::Array(sanitized)
    } else {
        Value::Array(Vec::new())
    };

    let payload = paginate_array_field(
        obj([("axis", Value::str(axis)), ("members", members_val)]),
        "members",
        args,
    )?;
    let mut env = GrowthEnvelope::new(payload);
    env.next_actions.push(
        "fforest forest growth project --stand <id> --cut <id> --regime <id> --horizon 30y --currency cubic"
            .to_owned(),
    );
    Ok(env.to_value())
}

pub(crate) fn run_regime_check(args: &Invocation) -> Result<Value, Failure> {
    let base = store_root(args);
    let world = resolve_forest_world(args, &base)?;
    let spec_path = PathBuf::from(args.required("--spec")?);
    let dry_run = args.flags.contains_key("--dry-run");

    let spec_bytes = fs::read(&spec_path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            Failure::refused(
                217,
                6,
                format!("regime spec not found: {}", spec_path.display()),
            )
        } else {
            Failure::io(format!("{}: {e}", spec_path.display()))
        }
    })?;
    let spec = decode_spec(&spec_bytes).map_err(Failure::from)?;
    let editions = SimEditionTable::load_builtin().map_err(Failure::from)?;
    let receipt = check_regime_legality(&spec, &world, &editions).map_err(Failure::from)?;
    let r_digest = receipt_digest(&receipt).map_err(Failure::from)?;

    if !dry_run {
        persist(&base, "regimes", &spec.id.0.to_hex(), &spec_bytes)?;
        let r_bytes = fforest_market::regime::encode_receipt(&receipt)?;
        persist(&base, "receipts", &r_digest.to_hex(), &r_bytes)?;
    }

    let payload = obj([
        ("cash", Value::Array(Vec::new())),
        ("dry_run", Value::Bool(dry_run)),
        ("receipt_digest", r_digest.to_value()),
        ("regime_id", spec.id.to_value()),
    ]);
    let mut env = RegimeEnvelope::new(payload);
    env.legality = receipt.to_value();
    env.next_actions.push(format!(
        "fforest forest regime compile --spec {} --stand <id> --cut <id>",
        spec_path.display()
    ));
    Ok(env.to_value())
}

pub(crate) fn run_regime_compile(args: &Invocation) -> Result<Value, Failure> {
    let base = store_root(args);
    let world = resolve_forest_world(args, &base)?;
    let raw = args.required("--cut")?;
    let cut = EvidenceCutId(parse_digest(raw.strip_prefix("CUT-").unwrap_or(raw))?);
    let preview = args.flags.contains_key("--dry-run");
    let runs = physical::run_batch(args, &base, world, cut, None)?;
    // Retain no column until every selected stand has compiled and all bytes
    // and response fields are ready. Stand-local refusals reject the class.
    let artifacts = runs
        .iter()
        .map(|run| {
            Ok((
                format!("COL-{}", run.digest.to_hex()),
                canonical::encode(&run.details)
                    .map_err(|e| Failure::refused(218, 8, e.to_string()))?,
            ))
        })
        .collect::<Result<Vec<_>, Failure>>()?;
    let replies = runs
        .iter()
        .map(|run| regime_compile_reply(run, cut, preview))
        .collect::<Vec<_>>();
    let reply = if replies.len() == 1 {
        replies[0].to_value()
    } else {
        class_compile_reply(&runs, &replies, cut, preview)?
    };
    if !preview {
        // Detect an already-conflicting destination before publishing an
        // earlier class member. Concurrent I/O failures are still reported;
        // retrying the same immutable columns is idempotent.
        for (id, bytes) in &artifacts {
            let path = base.join("forest/columns").join(format!("{id}.json"));
            match fs::symlink_metadata(&path) {
                Ok(meta) if meta.is_file() && read_input(&path)? == *bytes => (),
                Ok(_) => {
                    return Err(Failure::refused(218, 8, "conflicting saved forest bytes"));
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(e) => return Err(Failure::io(e.to_string())),
            }
        }
        for (id, bytes) in &artifacts {
            persist(&base, "columns", id, bytes)?;
        }
    }
    Ok(reply)
}

fn regime_compile_reply(run: &physical::Run, cut: EvidenceCutId, preview: bool) -> RegimeEnvelope {
    let col_id = format!("COL-{}", run.digest.to_hex());
    let c = &run.column;
    let mut env = RegimeEnvelope::new(obj([
        ("column_id", Value::str(&col_id)),
        ("column_ref", c.column_ref.to_value()),
        (
            "rotation",
            run.details.get("rotation").cloned().unwrap_or(Value::Null),
        ),
        (
            "production",
            run.details
                .get("production")
                .expect("compiled production")
                .clone(),
        ),
        ("cards_admitted", Value::Int(c.cards_used.len() as i128)),
        (
            "class_key",
            run.details
                .get("class_key")
                .expect("compiled class")
                .clone(),
        ),
        ("stand", c.stand.to_value()),
        ("cut", cut.to_value()),
        ("dry_run", preview.to_value()),
        ("regime_id", c.regime.to_value()),
        ("terminal_state", c.terminal_state.to_value()),
    ]));
    env.legality = c.legality.to_value();
    env.validity_out_share = c.validity.out_share;
    env.obligations = c.obligations.clone();
    if !preview {
        env.next_actions
            .push(format!("fforest forest regime explain {col_id}"));
    }
    env
}

fn class_compile_reply(
    runs: &[physical::Run],
    replies: &[RegimeEnvelope],
    cut: EvidenceCutId,
    preview: bool,
) -> Result<Value, Failure> {
    let overflow = || Failure::refused(218, 8, "too many class compilation boundaries");
    let mut out = 0i64;
    let mut boundaries = 0i64;
    let mut columns = Vec::with_capacity(runs.len());
    for (run, reply) in runs.iter().zip(replies) {
        for (_, count) in &run.column.validity.out {
            out = out.checked_add(i64::from(*count)).ok_or_else(overflow)?;
        }
        boundaries = boundaries
            .checked_add(i64::try_from(run.column.step_witnesses.len()).map_err(|_| overflow())?)
            .ok_or_else(overflow)?;
        let Value::Object(mut row) = reply.payload.clone() else {
            unreachable!("compiled regime reply is an object");
        };
        row.extend([
            ("validity".into(), run.column.validity.to_value()),
            ("obligations".into(), run.column.obligations.to_value()),
            (
                "horizon_y".into(),
                run.details
                    .get("horizon_y")
                    .expect("compiled horizon")
                    .clone(),
            ),
        ]);
        columns.push(obj(row));
    }
    let mut env = RegimeEnvelope::new(obj([
        ("columns", Value::Array(columns)),
        ("stand_count", Value::Int(runs.len() as i128)),
        (
            "class_key",
            runs[0]
                .details
                .get("class_key")
                .expect("compiled class")
                .clone(),
        ),
        ("cut", cut.to_value()),
        ("dry_run", preview.to_value()),
        ("validity_basis", Value::str("compiled_stand_boundaries")),
        ("boundaries", boundaries.to_value()),
        ("out_of_box_boundaries", out.to_value()),
    ]));
    env.legality = replies[0].legality.clone();
    env.validity_out_share = Ratio::new(out, boundaries).map_err(|e| {
        Failure::refused(218, 8, format!("invalid class compilation validity: {e}"))
    })?;
    for reply in replies {
        env.obligations.extend(reply.obligations.iter().cloned());
        env.next_actions.extend(reply.next_actions.iter().cloned());
    }
    Ok(env.to_value())
}

pub(crate) fn run_regime_treatments(args: &Invocation) -> Result<Value, Failure> {
    let base = store_root(args);
    let _world = resolve_forest_world(args, &base)?;
    let stand_type = args.required("--stand-type")?;
    if stand_type.trim().is_empty() {
        return Err(Failure::usage("--stand-type cannot be empty"));
    }
    let cards = load_card_set(args, &base)?;
    let matching = filter_treatments_by_class_key(&cards, stand_type);
    let rows: Vec<Value> = matching.into_iter().map(treatment_card_row_value).collect();

    let payload = obj([
        ("cards", Value::Array(rows)),
        ("stand_type", Value::str(stand_type)),
    ]);
    let mut env = RegimeEnvelope::new(payload);
    env.next_actions.push(format!(
        "fforest forest regime compile --spec <regime.json> --class {stand_type} --cut <id>"
    ));
    Ok(env.to_value())
}

pub(crate) fn run_regime_explain(args: &Invocation) -> Result<Value, Failure> {
    let base = store_root(args);
    let selected_world = resolve_forest_world(args, &base)?;
    let raw_id = args.positionals.first().ok_or_else(|| {
        Failure::usage("missing <column_id>; see fforest forest regime explain --help")
    })?;
    let hex = raw_id.strip_prefix("COL-").unwrap_or(raw_id);
    let col_digest = parse_digest(hex)?;
    let canonical_id = format!("COL-{}", col_digest.to_hex());
    let col_path = base
        .join("forest")
        .join("columns")
        .join(format!("{canonical_id}.json"));
    let col_bytes = fs::read(&col_path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            Failure::refused(
                217,
                6,
                format!("compiled column {canonical_id} not found in store"),
            )
        } else {
            Failure::io(format!("{}: {e}", col_path.display()))
        }
    })?;
    let actual = Digest32::derive("fforest.forest.compilation", &col_bytes);
    if actual != col_digest {
        return Err(Failure::refused(
            218,
            8,
            format!(
                "stored column {canonical_id} bytes fail FMT-REGIME-1/column-body digest check"
            ),
        ));
    }
    let col_val = parse_p8_value(&col_bytes)?;
    let missing = || Failure::refused(218, 8, "incomplete forest compilation");
    if WorldKind::from_value(col_val.get("world").ok_or_else(missing)?).map_err(|_| missing())?
        != selected_world
    {
        return Err(Failure::refused(308, 7, "column world mismatch"));
    }
    let core = col_val.get("column").ok_or_else(missing)?;
    if let Some(production) = col_val.get("production").filter(|p| **p != Value::Null) {
        // A saved price scenario can use the dated activity quantities. Require
        // their inner compiler commitment and the same physical opening.
        let basis = production.get("basis").ok_or_else(missing)?;
        let bytes = canonical::encode(core).map_err(|_| missing())?;
        let digest = Digest32::derive(fforest_market::regime::REGIME_COLUMN_BODY_DOMAIN, &bytes);
        if col_val.get("column_ref") != Some(&digest.to_value())
            || basis.get("belief") != core.get("belief")
            || basis.get("realization") != core.get("r")
            || basis.get("world") != col_val.get("world")
            || basis.get("horizon_y") != col_val.get("horizon_y")
            || basis.get("currency") != col_val.get("currency")
            || core.get("belief").and_then(|b| b.get("spec")) != col_val.get("opening_digest")
        {
            return Err(Failure::refused(
                218,
                8,
                "column activities and production basis disagree",
            ));
        }
        physical::verify_balances(&col_val, production)?;
    }
    let payload = obj([
        ("column_id", Value::str(&canonical_id)),
        (
            "regime_id",
            core.get("regime").cloned().unwrap_or(Value::Null),
        ),
        (
            "validity",
            core.get("validity").ok_or_else(missing)?.clone(),
        ),
        // Activities retain their original units and dates. No prices are inferred.
        (
            "cash_events",
            core.get("cash").cloned().unwrap_or(Value::Null),
        ),
        (
            "rotation",
            col_val.get("rotation").cloned().unwrap_or(Value::Null),
        ),
        // Older columns only recorded net changes. Never reinterpret those
        // bytes using the current stand or claim measured gross flows.
        (
            "production",
            col_val.get("production").cloned().unwrap_or(Value::Null),
        ),
        (
            "column_ref",
            col_val.get("column_ref").ok_or_else(missing)?.clone(),
        ),
        (
            "cards_used",
            col_val.get("cards_used").ok_or_else(missing)?.clone(),
        ),
        (
            "observations_read",
            col_val
                .get("observations_read")
                .ok_or_else(missing)?
                .clone(),
        ),
        (
            "obligations_created",
            core.get("obligations").ok_or_else(missing)?.clone(),
        ),
        (
            "triggers_fired",
            core.get("events").ok_or_else(missing)?.clone(),
        ),
        (
            "terminal_state",
            core.get("terminal_state").ok_or_else(missing)?.clone(),
        ),
        (
            "step_witnesses",
            col_val.get("step_witnesses").ok_or_else(missing)?.clone(),
        ),
    ]);
    let mut env = RegimeEnvelope::new(payload);
    env.legality = core.get("legality").ok_or_else(missing)?.clone();
    env.obligations =
        Vec::<ObligationRef>::from_value(core.get("obligations").ok_or_else(missing)?)
            .map_err(|_| missing())?;
    env.validity_out_share = fforest_market::regime::ValidityReport::from_value(
        core.get("validity").ok_or_else(missing)?,
    )
    .map_err(|_| missing())?
    .out_share;
    if let Some(ck) = col_val.get("class_key").and_then(Value::as_str) {
        env.next_actions.push(format!(
            "fforest forest regime treatments --stand-type {ck}"
        ));
    }
    Ok(env.to_value())
}
