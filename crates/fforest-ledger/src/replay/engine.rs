//! `fforest ledger replay` execution engine, `RetentionIndex` / `ReaderIndex` / `SealedStatus`
//! seams, and `FFOREST-REF-219` / `FFOREST-REF-243` / `FFOREST-REF-217` / `FFOREST-REF-218`
//! replay verification (BD-067; INV-DET-1, INV-CX-1, ADR-DET-01, ADR-LEDGER-03, ADR-LEDGER-04,
//! B3D-WP-02a-10/-12, B3D-WP-02b-19).
//!
//! All kernel re-execution passes exclusively through `fforest-runtime::run_replicates`
//! (INV-CX-1). Replay never reads `CELL-GYM` and never repairs corrupt CAS objects.

use super::{
    CERT_FORMAT_VERSION, Certificate, CertificateDraft, DeterminismClass, KernelRegistry,
    ReplayError, TRACE_FORMAT_VERSION, TraceEntry, build_digest, decode_trace, encode_trace,
    seed_plan_id, trace_root,
};
use crate::cas::{CasStore, StoreError as CasStoreError};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::cas;
use fforest_core::ids::{
    AnchorRef, CampaignId, CertRef, Digest32, KernelRef, Sha256,
};
use fforest_core::kernelctl::{Kernel, KernelCtl, KernelStop, WorkBudget};
use fforest_core::rand::{PhiloxKey, draw_u64};
use fforest_core::refusal::{Refusal, RefusalCode};
use fforest_core::time::ForestTime;
use fforest_runtime::{ReplicateId, ReplicatePlan, Runtime, RuntimeRefusal, run_replicates};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

/// Default byte budget for reading CAS objects during replay (64 MiB).
pub const DEFAULT_REPLAY_MAX_BYTES: u64 = 64 * 1024 * 1024;

/// Embedded M0 `registries/kernels.toml` rows for standalone offline replay when no external
/// registry file is provided. Matches `registries/kernels.toml` verbatim.
pub const M0_KERNELS_TOML: &str = "\
[[kernel]]
id = \"exact-ledger-replay\"
philox = 1
class = \"Exact\"
isa_math = false
simd = false
parallel_reduction = false
cost_ns_per_unit = 10

[[kernel]]
id = \"toy-bitwise-kernel\"
philox = 1001
class = \"BitwisePortable\"
isa_math = false
simd = false
parallel_reduction = false
cost_ns_per_unit = 100

[[kernel]]
id = \"toy-per-isa-kernel\"
philox = 1002
class = \"DeterministicPerIsa\"
isa_math = true
simd = false
parallel_reduction = false
cost_ns_per_unit = 100
";

/// Compile-time target triple of the current host binary.
pub const fn current_target_triple() -> &'static str {
    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    {
        "x86_64-unknown-linux-gnu"
    }
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    {
        "aarch64-apple-darwin"
    }
    #[cfg(all(target_arch = "aarch64", target_os = "linux"))]
    {
        "aarch64-unknown-linux-gnu"
    }
    #[cfg(all(target_arch = "x86_64", target_os = "macos"))]
    {
        "x86_64-apple-darwin"
    }
    #[cfg(not(any(
        all(target_arch = "x86_64", target_os = "linux"),
        all(target_arch = "aarch64", target_os = "macos"),
        all(target_arch = "aarch64", target_os = "linux"),
        all(target_arch = "x86_64", target_os = "macos"),
    )))]
    {
        "unknown-unknown-unknown"
    }
}

// ------------------------------------------------------------------------------------------------ seams (BD-652, BD-082)

/// Historical availability of a payload or format reader (BD-067; filled by BD-652).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Availability {
    Available,
    Unavailable {
        /// Retention record or signed tombstone digest explaining why replay capability is lost.
        disposition: Digest32,
    },
}

/// Retention metadata stored per archived digest (§12.4 Archive; filled by BD-652).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RetentionRecord {
    pub edition: String,
    pub rule: String,
    pub class: String,
    pub expiry: Option<ForestTime>,
    pub key_epoch: String,
    pub erased: Option<Digest32>,
}

/// Payload retention lookup seam owned by BD-067 and implemented for production by BD-652.
pub trait RetentionIndex {
    fn payload(&self, digest: &Digest32) -> Availability;

    /// Optional per-digest retention metadata (edition, rule, class, expiry, key epoch, erasure).
    fn metadata(&self, _digest: &Digest32) -> Option<RetentionRecord> {
        None
    }
}

/// Archived/live format reader lookup seam owned by BD-067 and implemented for production by BD-652.
pub trait ReaderIndex {
    fn reader(&self, format: &str, version: u16) -> Availability;
}

/// Sealed-world campaign status dispatch seam owned by BD-067 and implemented by BD-082's sealer.
///
/// For sealed certificates (`--campaign <CampaignId>`), `replay` calls only this trait and
/// returns its canonical P-8 bytes without reading CAS, executing kernels, or touching `CELL-GYM`.
pub trait SealedStatus {
    fn status(&self, campaign: &CampaignId) -> Result<Vec<u8>, Refusal>;
}

// ------------------------------------------------------------------------------------------------ in-memory M0 seams

/// In-memory M0 [`RetentionIndex`] (with canonical P-8 persistence for CLI/E2E fixtures).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MemoryRetentionIndex {
    unavailable: BTreeMap<Digest32, Digest32>,
    records: BTreeMap<Digest32, RetentionRecord>,
}

impl MemoryRetentionIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn mark_unavailable(&mut self, digest: Digest32, disposition: Digest32) {
        self.unavailable.insert(digest, disposition);
    }

    pub fn insert_record(&mut self, digest: Digest32, record: RetentionRecord) {
        if let Some(tombstone) = record.erased {
            self.unavailable.insert(digest, tombstone);
        }
        self.records.insert(digest, record);
    }

    pub fn to_p8_value(&self) -> Value {
        let mut entries = Vec::with_capacity(self.unavailable.len());
        for (digest, disp) in &self.unavailable {
            entries.push(Value::object([
                ("digest", digest.to_value()),
                ("disposition", disp.to_value()),
            ]));
        }
        Value::object([("unavailable_payloads", Value::Array(entries))])
    }

    pub fn from_p8_value(val: &Value) -> Result<Self, ReplayError> {
        if !matches!(val, Value::Object(_)) {
            return Err(ReplayError::digest_mismatch(
                "retention index must be a P-8 object",
            ));
        }
        let mut out = Self::new();
        if let Some(Value::Array(items)) = val.get("unavailable_payloads") {
            for item in items {
                if !matches!(item, Value::Object(_)) {
                    return Err(ReplayError::digest_mismatch(
                        "retention index entry must be an object",
                    ));
                }
                let d = item
                    .get("digest")
                    .ok_or_else(|| ReplayError::digest_mismatch("missing digest"))
                    .and_then(|v| {
                        Digest32::from_value(v)
                            .map_err(|e| ReplayError::digest_mismatch(e.to_string()))
                    })?;
                let disp = item
                    .get("disposition")
                    .ok_or_else(|| ReplayError::digest_mismatch("missing disposition"))
                    .and_then(|v| {
                        Digest32::from_value(v)
                            .map_err(|e| ReplayError::digest_mismatch(e.to_string()))
                    })?;
                out.mark_unavailable(d, disp);
            }
        }
        Ok(out)
    }
}

impl RetentionIndex for MemoryRetentionIndex {
    fn payload(&self, digest: &Digest32) -> Availability {
        match self.unavailable.get(digest) {
            Some(&disposition) => Availability::Unavailable { disposition },
            None => Availability::Available,
        }
    }

    fn metadata(&self, digest: &Digest32) -> Option<RetentionRecord> {
        self.records.get(digest).cloned()
    }
}

/// In-memory M0 [`ReaderIndex`] (with canonical P-8 persistence for CLI/E2E fixtures).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MemoryReaderIndex {
    unavailable: BTreeMap<(String, u16), Digest32>,
}

impl MemoryReaderIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn mark_unavailable(
        &mut self,
        format: impl Into<String>,
        version: u16,
        disposition: Digest32,
    ) {
        self.unavailable.insert((format.into(), version), disposition);
    }

    pub fn to_p8_value(&self) -> Value {
        let mut entries = Vec::with_capacity(self.unavailable.len());
        for ((format, version), disp) in &self.unavailable {
            entries.push(Value::object([
                ("disposition", disp.to_value()),
                ("format", Value::str(format)),
                ("version", Value::Int(i128::from(*version))),
            ]));
        }
        Value::object([("unavailable_readers", Value::Array(entries))])
    }

    pub fn from_p8_value(val: &Value) -> Result<Self, ReplayError> {
        if !matches!(val, Value::Object(_)) {
            return Err(ReplayError::digest_mismatch(
                "reader index must be a P-8 object",
            ));
        }
        let mut out = Self::new();
        if let Some(Value::Array(items)) = val.get("unavailable_readers") {
            for item in items {
                if !matches!(item, Value::Object(_)) {
                    return Err(ReplayError::digest_mismatch(
                        "reader index entry must be an object",
                    ));
                }
                let format = item
                    .get("format")
                    .and_then(Value::as_str)
                    .ok_or_else(|| ReplayError::digest_mismatch("missing format"))?
                    .to_owned();
                let version_i = match item.get("version") {
                    Some(Value::Int(n)) if (0..=i128::from(u16::MAX)).contains(n) => *n as u16,
                    _ => {
                        return Err(ReplayError::digest_mismatch(
                            "reader index version must be u16",
                        ));
                    }
                };
                let disp = item
                    .get("disposition")
                    .ok_or_else(|| ReplayError::digest_mismatch("missing disposition"))
                    .and_then(|v| {
                        Digest32::from_value(v)
                            .map_err(|e| ReplayError::digest_mismatch(e.to_string()))
                    })?;
                out.mark_unavailable(format, version_i, disp);
            }
        }
        Ok(out)
    }
}

impl ReaderIndex for MemoryReaderIndex {
    fn reader(&self, format: &str, version: u16) -> Availability {
        match self.unavailable.get(&(format.to_owned(), version)) {
            Some(&disposition) => Availability::Unavailable { disposition },
            None => Availability::Available,
        }
    }
}

/// Combined retention + reader index P-8 document (optional `<store>/retention/index.json`).
pub fn load_retention_and_readers(
    bytes: &[u8],
) -> Result<(MemoryRetentionIndex, MemoryReaderIndex), ReplayError> {
    let val = canonical::decode(bytes).map_err(|e| ReplayError::digest_mismatch(e.to_string()))?;
    let retention = MemoryRetentionIndex::from_p8_value(&val)?;
    let readers = MemoryReaderIndex::from_p8_value(&val)?;
    Ok((retention, readers))
}

/// Encode combined retention + reader index as canonical P-8 bytes.
pub fn encode_retention_and_readers(
    retention: &MemoryRetentionIndex,
    readers: &MemoryReaderIndex,
) -> Result<Vec<u8>, ReplayError> {
    let r_val = retention.to_p8_value();
    let rd_val = readers.to_p8_value();
    let merged = Value::object([
        (
            "unavailable_payloads",
            r_val
                .get("unavailable_payloads")
                .cloned()
                .unwrap_or_else(|| Value::Array(Vec::new())),
        ),
        (
            "unavailable_readers",
            rd_val
                .get("unavailable_readers")
                .cloned()
                .unwrap_or_else(|| Value::Array(Vec::new())),
        ),
    ]);
    canonical::encode(&merged).map_err(|e| ReplayError::digest_mismatch(e.to_string()))
}

/// In-memory M0 [`SealedStatus`] seam implementation for tests and pre-BD-082 harnesses.
#[derive(Debug, Default)]
pub struct MemorySealedStatus {
    entries: BTreeMap<CampaignId, Result<Vec<u8>, Refusal>>,
    calls: AtomicUsize,
}

impl MemorySealedStatus {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert_ok(&mut self, campaign: CampaignId, status_p8: Vec<u8>) {
        self.entries.insert(campaign, Ok(status_p8));
    }

    pub fn insert_err(&mut self, campaign: CampaignId, refusal: Refusal) {
        self.entries.insert(campaign, Err(refusal));
    }

    pub fn call_count(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl SealedStatus for MemorySealedStatus {
    fn status(&self, campaign: &CampaignId) -> Result<Vec<u8>, Refusal> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        match self.entries.get(campaign) {
            Some(Ok(bytes)) => Ok(bytes.clone()),
            Some(Err(r)) => Err(r.clone()),
            None => Err(make_refusal(
                217,
                &format!("replay.campaign.{}", campaign.0.to_hex()),
            )),
        }
    }
}

/// File-backed M0 [`SealedStatus`] fixture adapter for CLI/E2E before BD-082 wires the sealer
/// Unix socket client. Reads `<dir>/<campaign_hex>.json` read-only.
#[derive(Clone, Debug)]
pub struct DirSealedStatus {
    dir: PathBuf,
}

impl DirSealedStatus {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }
}

impl SealedStatus for DirSealedStatus {
    fn status(&self, campaign: &CampaignId) -> Result<Vec<u8>, Refusal> {
        let hex = campaign.0.to_hex();
        let path = self.dir.join(format!("{hex}.json"));
        let bytes = std::fs::read(&path).map_err(|_| {
            make_refusal(217, &format!("replay.campaign.{hex}"))
        })?;
        // Verify canonical P-8 JSON before returning.
        let val = canonical::decode(&bytes)
            .map_err(|_| make_refusal(218, &format!("replay.campaign.{hex}")))?;
        let reencoded = canonical::encode(&val)
            .map_err(|_| make_refusal(218, &format!("replay.campaign.{hex}")))?;
        if reencoded != bytes {
            return Err(make_refusal(218, &format!("replay.campaign.{hex}")));
        }
        Ok(bytes)
    }
}

// ------------------------------------------------------------------------------------------------ ReplaySpec (inputs[0])

/// Canonical P-8 execution specification stored as `cert.inputs()[0]` in CAS.
///
/// Authenticates `seed_plan`, `build`, format version, and whole `AnchorRef` (including as-of
/// time and optional witness digest) without reading S1 cell state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReplaySpec {
    pub format_version: u16,
    pub seed_root: Digest32,
    pub replicates: Vec<u32>,
    pub now: ForestTime,
    pub budget_stand_years: u64,
    pub budget_solver_iters: u64,
    pub toolchain: String,
    pub target_triple: String,
    pub executable_sha256: Sha256,
    pub anchor: AnchorRef,
}

impl ReplaySpec {
    pub fn encode_p8(&self) -> Result<Vec<u8>, ReplayError> {
        canonical::encode(&self.to_value())
            .map_err(|e| ReplayError::digest_mismatch(e.to_string()))
    }

    pub fn decode_p8(bytes: &[u8]) -> Result<Self, ReplayError> {
        let val =
            canonical::decode(bytes).map_err(|e| ReplayError::digest_mismatch(e.to_string()))?;
        let reencoded =
            canonical::encode(&val).map_err(|e| ReplayError::digest_mismatch(e.to_string()))?;
        if reencoded != bytes {
            return Err(ReplayError::digest_mismatch(
                "ReplaySpec bytes are not canonical P-8",
            ));
        }
        Self::from_value(&val).map_err(|e| ReplayError::digest_mismatch(e.to_string()))
    }
}

impl Canonical for ReplaySpec {
    fn to_value(&self) -> Value {
        let reps = Value::Array(
            self.replicates
                .iter()
                .map(|&r| Value::Int(i128::from(r)))
                .collect(),
        );
        Value::object([
            ("anchor", self.anchor.to_value()),
            (
                "budget_solver_iters",
                Value::Int(i128::from(self.budget_solver_iters)),
            ),
            (
                "budget_stand_years",
                Value::Int(i128::from(self.budget_stand_years)),
            ),
            ("executable_sha256", self.executable_sha256.to_value()),
            ("format_version", Value::Int(i128::from(self.format_version))),
            ("now", self.now.to_value()),
            ("replicates", reps),
            ("seed_root", self.seed_root.to_value()),
            ("target_triple", Value::str(&self.target_triple)),
            ("toolchain", Value::str(&self.toolchain)),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        let Value::Object(map) = value else {
            return Err(canonical::Error::new(0, "ReplaySpec must be an object"));
        };
        if map.len() != 10 {
            return Err(canonical::Error::new(
                0,
                "ReplaySpec must have exactly 10 fields",
            ));
        }
        let get = |k: &str| {
            value
                .get(k)
                .ok_or_else(|| canonical::Error::new(0, format!("missing ReplaySpec field `{k}`")))
        };
        let anchor = AnchorRef::from_value(get("anchor")?)?;
        let budget_solver_iters = match get("budget_solver_iters")? {
            Value::Int(n) if *n >= 0 && *n <= i128::from(u64::MAX) => *n as u64,
            _ => {
                return Err(canonical::Error::new(
                    0,
                    "budget_solver_iters must be u64",
                ));
            }
        };
        let budget_stand_years = match get("budget_stand_years")? {
            Value::Int(n) if *n >= 0 && *n <= i128::from(u64::MAX) => *n as u64,
            _ => {
                return Err(canonical::Error::new(
                    0,
                    "budget_stand_years must be u64",
                ));
            }
        };
        let executable_sha256 = Sha256::from_value(get("executable_sha256")?)?;
        let format_version = match get("format_version")? {
            Value::Int(n) if *n >= 0 && *n <= i128::from(u16::MAX) => *n as u16,
            _ => return Err(canonical::Error::new(0, "format_version must be u16")),
        };
        let now = ForestTime::from_value(get("now")?)?;
        let Value::Array(rep_vals) = get("replicates")? else {
            return Err(canonical::Error::new(0, "replicates must be an array"));
        };
        let mut replicates = Vec::with_capacity(rep_vals.len());
        for rv in rep_vals {
            match rv {
                Value::Int(n) if *n >= 0 && *n <= i128::from(u32::MAX) => {
                    replicates.push(*n as u32);
                }
                _ => return Err(canonical::Error::new(0, "replicate id must be u32")),
            }
        }
        let seed_root = Digest32::from_value(get("seed_root")?)?;
        let target_triple = String::from_value(get("target_triple")?)?;
        let toolchain = String::from_value(get("toolchain")?)?;
        Ok(Self {
            format_version,
            seed_root,
            replicates,
            now,
            budget_stand_years,
            budget_solver_iters,
            toolchain,
            target_triple,
            executable_sha256,
            anchor,
        })
    }
}

// ------------------------------------------------------------------------------------------------ kernels & execution

/// Input delivered to every replayable kernel step.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReplayKernelInput {
    pub step: u32,
    pub prev_output: Digest32,
    pub payload_bytes: Vec<Vec<u8>>,
}

/// Object-safe replay kernel step dispatched through `fforest_runtime::run_replicates`.
pub trait StepKernel: Send + Sync {
    fn execute_replicates(
        &self,
        rt: &Runtime,
        plan: &ReplicatePlan,
        input: &ReplayKernelInput,
    ) -> Result<Vec<(ReplicateId, Vec<u8>)>, RuntimeRefusal>;
}

/// Adapter turning any `fforest_core::kernelctl::Kernel<Input = ReplayKernelInput, Out = Vec<u8>>`
/// into a [`StepKernel`] running exclusively through `fforest_runtime::run_replicates` (INV-CX-1).
pub struct RuntimeStepKernel<K>(pub K);

impl<K> StepKernel for RuntimeStepKernel<K>
where
    K: Kernel<Input = ReplayKernelInput, Out = Vec<u8>> + Clone + Send + Sync + 'static,
{
    fn execute_replicates(
        &self,
        rt: &Runtime,
        plan: &ReplicatePlan,
        input: &ReplayKernelInput,
    ) -> Result<Vec<(ReplicateId, Vec<u8>)>, RuntimeRefusal> {
        run_replicates(rt, plan, &self.0, input)
    }
}

fn input_digest(input: &ReplayKernelInput) -> Digest32 {
    let mut buf = Vec::new();
    buf.extend_from_slice(&input.step.to_le_bytes());
    buf.extend_from_slice(&input.prev_output.0);
    let count = input.payload_bytes.len() as u32;
    buf.extend_from_slice(&count.to_le_bytes());
    for p in &input.payload_bytes {
        buf.extend_from_slice(&(p.len() as u32).to_le_bytes());
        buf.extend_from_slice(p);
    }
    Digest32::derive("FMT-CERT-1/kernel-input", &buf)
}

/// M0 `BitwisePortable` toy kernel (`toy-bitwise-kernel`, philox 1001).
///
/// Uses only exact integer Philox draws and basic IEEE-754 arithmetic (`+`, `-`, `*`, `/`),
/// producing bit-identical `f64` bytes across x86_64 and aarch64 and zero banned math calls.
#[derive(Clone, Copy, Debug, Default)]
pub struct ToyBitwiseKernel;

impl ToyBitwiseKernel {
    fn compute_values(ctl: &KernelCtl<'_>, input: &ReplayKernelInput) -> Result<[f64; 8], KernelStop> {
        let mut meter = ctl.meter();
        meter.step_stand_years(1)?;
        let inp = input_digest(input);
        let mut out = [0.0_f64; 8];
        for (i, slot) in out.iter_mut().enumerate() {
            let draw = draw_u64(&ctl.seed, i as u64);
            let inp_word = u32::from_le_bytes([
                inp.0[i * 4],
                inp.0[i * 4 + 1],
                inp.0[i * 4 + 2],
                inp.0[i * 4 + 3],
            ]);
            // Exact integer-to-f64 conversion (53-bit significand fits u32 cleanly; 2^-32 is exact).
            const INV_2_32: f64 = 1.0_f64 / 4_294_967_296.0_f64;
            let a = f64::from(draw as u32) * INV_2_32;
            let b = f64::from(inp_word) * INV_2_32;
            let c = f64::from((draw >> 32) as u32) * INV_2_32;
            let step_scale = f64::from(input.step + 1);
            *slot = ((a + b) * (1.0_f64 + c)) / (step_scale + 0.5_f64);
        }
        meter.checkpoint()?;
        Ok(out)
    }
}

impl Kernel for ToyBitwiseKernel {
    type Input = ReplayKernelInput;
    type Out = Vec<u8>;

    fn run(&self, ctl: &KernelCtl<'_>, input: &Self::Input) -> Result<Self::Out, KernelStop> {
        let vals = Self::compute_values(ctl, input)?;
        let mut out = Vec::with_capacity(64);
        for v in vals {
            out.extend_from_slice(&v.to_bits().to_le_bytes());
        }
        Ok(out)
    }
}

/// Planted divergence variant of [`ToyBitwiseKernel`]: shifts the first `f64` element by exactly
/// one unit in the last place (`f64::from_bits(x.to_bits() + 1)`). Never registered in the
/// production default catalog; used by BD-067 divergence tests and golden builders.
#[derive(Clone, Copy, Debug, Default)]
pub struct OneUlpDivergentKernel;

impl Kernel for OneUlpDivergentKernel {
    type Input = ReplayKernelInput;
    type Out = Vec<u8>;

    fn run(&self, ctl: &KernelCtl<'_>, input: &Self::Input) -> Result<Self::Out, KernelStop> {
        let mut vals = ToyBitwiseKernel::compute_values(ctl, input)?;
        vals[0] = f64::from_bits(vals[0].to_bits() + 1);
        let mut out = Vec::with_capacity(64);
        for v in vals {
            out.extend_from_slice(&v.to_bits().to_le_bytes());
        }
        Ok(out)
    }
}

/// M0 `Exact` kernel (`exact-ledger-replay`, philox 1): pure integer arithmetic, zero floats.
#[derive(Clone, Copy, Debug, Default)]
pub struct ExactLedgerReplayKernel;

impl Kernel for ExactLedgerReplayKernel {
    type Input = ReplayKernelInput;
    type Out = Vec<u8>;

    fn run(&self, ctl: &KernelCtl<'_>, input: &Self::Input) -> Result<Self::Out, KernelStop> {
        let mut meter = ctl.meter();
        meter.step_stand_years(1)?;
        let inp = input_digest(input);
        let mut out = Vec::with_capacity(32);
        for i in 0..4_u64 {
            let d = draw_u64(&ctl.seed, i);
            let off = (i as usize) * 8;
            let w = u64::from_le_bytes(inp.0[off..off + 8].try_into().expect("8 bytes"));
            let mixed = d.wrapping_add(w).wrapping_mul(0x9e37_79b9_7f4a_7c15_u64);
            out.extend_from_slice(&mixed.to_le_bytes());
        }
        meter.checkpoint()?;
        Ok(out)
    }
}

/// M0 `DeterministicPerIsa` toy kernel (`toy-per-isa-kernel`, philox 1002).
#[derive(Clone, Copy, Debug, Default)]
pub struct ToyPerIsaKernel;

impl Kernel for ToyPerIsaKernel {
    type Input = ReplayKernelInput;
    type Out = Vec<u8>;

    fn run(&self, ctl: &KernelCtl<'_>, input: &Self::Input) -> Result<Self::Out, KernelStop> {
        let mut vals = ToyBitwiseKernel::compute_values(ctl, input)?;
        for v in &mut vals {
            *v = (*v * 3.0_f64 + 1.0_f64) / 7.0_f64;
        }
        let mut out = Vec::with_capacity(64);
        for v in vals {
            out.extend_from_slice(&v.to_bits().to_le_bytes());
        }
        Ok(out)
    }
}

/// Catalog mapping `KernelRef` names to executable [`StepKernel`] implementations.
#[derive(Clone, Default)]
pub struct KernelCatalog {
    kernels: BTreeMap<String, Arc<dyn StepKernel>>,
}

impl KernelCatalog {
    pub fn new() -> Self {
        Self::default()
    }

    /// Standard M0 catalog matching `registries/kernels.toml`.
    pub fn m0_default() -> Self {
        let mut cat = Self::new();
        cat.register(
            "exact-ledger-replay",
            Arc::new(RuntimeStepKernel(ExactLedgerReplayKernel)),
        );
        cat.register(
            "toy-bitwise-kernel",
            Arc::new(RuntimeStepKernel(ToyBitwiseKernel)),
        );
        cat.register(
            "toy-per-isa-kernel",
            Arc::new(RuntimeStepKernel(ToyPerIsaKernel)),
        );
        cat
    }

    /// Register or override a kernel implementation by id.
    pub fn register(&mut self, id: impl Into<String>, kernel: Arc<dyn StepKernel>) {
        self.kernels.insert(id.into(), kernel);
    }

    pub fn get(&self, id: &str) -> Option<&Arc<dyn StepKernel>> {
        self.kernels.get(id)
    }
}

/// Parse the default M0 [`KernelRegistry`] matching `registries/kernels.toml`.
pub fn default_m0_kernel_registry() -> KernelRegistry {
    KernelRegistry::parse("registries/kernels.toml", M0_KERNELS_TOML.as_bytes())
        .expect("embedded M0_KERNELS_TOML is valid")
}

/// Canonically reduce ordered `(ReplicateId, Vec<u8>)` replicate outputs into a single step byte
/// buffer (`u32le count`, then per replicate `u32le id, u32le len, bytes` in ascending id order).
pub fn encode_step_output(replicates: &[(ReplicateId, Vec<u8>)]) -> Vec<u8> {
    let mut sorted: Vec<&(ReplicateId, Vec<u8>)> = replicates.iter().collect();
    sorted.sort_by_key(|(id, _)| *id);
    let mut out = Vec::new();
    out.extend_from_slice(&(sorted.len() as u32).to_le_bytes());
    for (id, bytes) in sorted {
        out.extend_from_slice(&id.0.to_le_bytes());
        out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(bytes);
    }
    out
}

fn philox_from_seed_root(seed_root: Digest32, kernel_word: u32) -> PhiloxKey {
    let seed = u64::from_le_bytes(seed_root.0[0..8].try_into().expect("8 bytes"));
    let tile = u32::from_le_bytes(seed_root.0[8..12].try_into().expect("4 bytes"));
    PhiloxKey {
        seed,
        kernel: kernel_word,
        tile,
    }
}

/// Execute `kernels` in order under `spec` through `fforest_runtime::run_replicates`, persist the
/// `ReplaySpec`, final output, ordered trace, and `FMT-CERT-1` `Certificate` into `cas`, and
/// return `(cert_cas_root, cert, trace_entries, final_output_bytes)`.
#[allow(clippy::too_many_arguments)]
pub fn execute_and_certify(
    cas: &mut CasStore,
    spec: &ReplaySpec,
    extra_input_digests: &[Digest32],
    semantics: fforest_core::ids::SemanticsDigest,
    class: DeterminismClass,
    kernels: &[KernelRef],
    registry: &KernelRegistry,
    catalog: &KernelCatalog,
    workers: usize,
) -> Result<(Digest32, Certificate, Vec<TraceEntry>, Vec<u8>), ReplayError> {
    let spec_bytes = spec.encode_p8()?;
    let spec_root = cas
        .put_bytes(&spec_bytes)
        .map_err(|e| ReplayError::digest_mismatch(e.to_string()))?
        .root;

    let mut inputs = Vec::with_capacity(1 + extra_input_digests.len());
    inputs.push(spec_root);
    let mut payload_bytes = Vec::with_capacity(1 + extra_input_digests.len());
    payload_bytes.push(spec_bytes);
    for &d in extra_input_digests {
        let b = cas
            .get(d, DEFAULT_REPLAY_MAX_BYTES)
            .map_err(|e| ReplayError::digest_mismatch(e.to_string()))?;
        inputs.push(d);
        payload_bytes.push(b);
    }

    let (trace_entries, final_bytes, final_root) = run_kernel_pipeline(
        spec,
        class,
        kernels,
        &payload_bytes,
        registry,
        catalog,
        workers,
        None,
    )
    .map_err(|r| ReplayError::refused(r.code().0, r.exit().0, r.where_().as_str(), r.to_string()))?;

    let stored_output_root = cas
        .put_bytes(&final_bytes)
        .map_err(|e| ReplayError::digest_mismatch(e.to_string()))?
        .root;
    debug_assert_eq!(stored_output_root, final_root);

    let trace_bytes = encode_trace(&trace_entries)?;
    let stored_trace_root = cas
        .put_bytes(&trace_bytes)
        .map_err(|e| ReplayError::digest_mismatch(e.to_string()))?
        .root;

    let build = build_digest(&spec.toolchain, &spec.target_triple, spec.executable_sha256)?;
    let seed_plan = seed_plan_id(spec.seed_root, &spec.replicates);

    let cert = Certificate::new(
        CertificateDraft {
            inputs,
            semantics,
            build,
            seed_plan,
            class,
            kernels: kernels.to_vec(),
            output: stored_output_root,
            trace: stored_trace_root,
        },
        &[],
        registry,
    )?;
    let cert_bytes = cert.encode()?;
    let cert_cas_root = cas
        .put_bytes(&cert_bytes)
        .map_err(|e| ReplayError::digest_mismatch(e.to_string()))?
        .root;
    Ok((cert_cas_root, cert, trace_entries, final_bytes))
}

#[allow(clippy::too_many_arguments)]
fn run_kernel_pipeline(
    spec: &ReplaySpec,
    cert_class: DeterminismClass,
    kernels: &[KernelRef],
    payload_bytes: &[Vec<u8>],
    registry: &KernelRegistry,
    catalog: &KernelCatalog,
    workers: usize,
    max_steps: Option<usize>,
) -> Result<(Vec<TraceEntry>, Vec<u8>, Digest32), Refusal> {
    let rt = Runtime::new(workers.max(1))
        .map_err(|_| make_refusal(218, "replay.runtime.init"))?;
    let mut entries = Vec::with_capacity(kernels.len());
    let mut prev_output = Digest32([0u8; 32]);
    let mut last_bytes = Vec::new();
    let step_limit = max_steps.unwrap_or(kernels.len()).min(kernels.len());

    let replicates: Vec<ReplicateId> = spec.replicates.iter().map(|&r| ReplicateId(r)).collect();
    let budget_each = WorkBudget {
        stand_years: spec.budget_stand_years,
        solver_iters: spec.budget_solver_iters,
    };

    for (idx, kref) in kernels.iter().take(step_limit).enumerate() {
        let Some(row) = registry.get(kref.as_str()) else {
            let _ = rt.shutdown(Duration::from_secs(5));
            return Err(make_refusal(
                220,
                &format!("replay.cert.kernel.{}", kref.as_str()),
            ));
        };
        let Some(step_kernel) = catalog.get(kref.as_str()) else {
            let _ = rt.shutdown(Duration::from_secs(5));
            return Err(make_refusal(
                220,
                &format!("replay.catalog.kernel.{}", kref.as_str()),
            ));
        };
        let plan = ReplicatePlan {
            replicates: replicates.clone(),
            seed_root: philox_from_seed_root(spec.seed_root, row.philox),
            budget_each,
            now: spec.now,
            class: cert_class,
        };
        let step_input = ReplayKernelInput {
            step: idx as u32,
            prev_output,
            payload_bytes: payload_bytes.to_vec(),
        };
        let outputs = match step_kernel.execute_replicates(&rt, &plan, &step_input) {
            Ok(out) => out,
            Err(RuntimeRefusal::Kernel { refusal, .. })
            | Err(RuntimeRefusal::Plan { refusal }) => {
                let _ = rt.shutdown(Duration::from_secs(5));
                return Err(refusal);
            }
            Err(_) => {
                let _ = rt.shutdown(Duration::from_secs(5));
                return Err(make_refusal(218, "replay.runtime.exec"));
            }
        };
        let step_bytes = encode_step_output(&outputs);
        let step_digest = cas::root(&step_bytes)
            .map_err(|_| make_refusal(218, "replay.step.cas_root"))?;
        entries.push(TraceEntry {
            step: idx as u32,
            kernel: kref.clone(),
            class: row.class,
            output: step_digest,
        });
        prev_output = step_digest;
        last_bytes = step_bytes;
    }

    let _ = rt.shutdown(Duration::from_secs(5));
    let final_root = if entries.is_empty() {
        cas::root(&[]).map_err(|_| make_refusal(218, "replay.empty.cas_root"))?
    } else {
        prev_output
    };
    Ok((entries, last_bytes, final_root))
}

// ------------------------------------------------------------------------------------------------ ReplayReport & refusals

/// Outcome returned on a non-refused `replay` call.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReplayOutcome {
    /// Full re-execution matched every trace entry, the final output, and the whole `AnchorRef`.
    Match,
    /// `DeterministicPerIsa` certificate on a different target triple: stored output and trace
    /// digests verified without local re-execution.
    DigestOnly,
    /// Sealed-world `--campaign` status returned verbatim from [`SealedStatus`] without reading
    /// CAS or executing any kernel.
    SealedStatus(Vec<u8>),
}

/// Structured result of [`replay`] / [`replay_with_env`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReplayReport {
    pub certificate: String,
    pub outcome: ReplayOutcome,
    pub class: Option<DeterminismClass>,
    pub target: Option<String>,
    pub anchor: Option<AnchorRef>,
    pub note: Option<String>,
}

impl ReplayReport {
    pub fn to_value(&self) -> Result<Value, ReplayError> {
        match &self.outcome {
            ReplayOutcome::SealedStatus(raw) => {
                canonical::decode(raw).map_err(|e| ReplayError::digest_mismatch(e.to_string()))
            }
            ReplayOutcome::Match => {
                let class = self
                    .class
                    .ok_or_else(|| ReplayError::digest_mismatch("missing class"))?;
                let target = self
                    .target
                    .as_deref()
                    .ok_or_else(|| ReplayError::digest_mismatch("missing target"))?;
                let anchor = self
                    .anchor
                    .as_ref()
                    .ok_or_else(|| ReplayError::digest_mismatch("missing anchor"))?;
                Ok(Value::object([
                    ("anchor", anchor.to_value()),
                    ("certificate", Value::str(&self.certificate)),
                    ("class", class.to_value()),
                    ("outcome", Value::str("match")),
                    ("target", Value::str(target)),
                ]))
            }
            ReplayOutcome::DigestOnly => {
                let class = self
                    .class
                    .ok_or_else(|| ReplayError::digest_mismatch("missing class"))?;
                let target = self
                    .target
                    .as_deref()
                    .ok_or_else(|| ReplayError::digest_mismatch("missing target"))?;
                let anchor = self
                    .anchor
                    .as_ref()
                    .ok_or_else(|| ReplayError::digest_mismatch("missing anchor"))?;
                let note = self
                    .note
                    .as_deref()
                    .unwrap_or("DeterministicPerIsa certificate on another target; digest-only verification");
                Ok(Value::object([
                    ("anchor", anchor.to_value()),
                    ("certificate", Value::str(&self.certificate)),
                    ("class", class.to_value()),
                    ("digest_only", Value::Bool(true)),
                    ("note", Value::str(note)),
                    ("outcome", Value::str("digest_only")),
                    ("target", Value::str(target)),
                ]))
            }
        }
    }

    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, ReplayError> {
        match &self.outcome {
            ReplayOutcome::SealedStatus(raw) => Ok(raw.clone()),
            _ => canonical::encode(&self.to_value()?)
                .map_err(|e| ReplayError::digest_mismatch(e.to_string())),
        }
    }
}

fn make_refusal(code: u16, locator: &str) -> Refusal {
    Refusal::at(RefusalCode(code), locator).expect("registered refusal and valid dotted locator")
}

fn sanitize_segment(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '@' | '=' | ':') {
                c
            } else {
                '-'
            }
        })
        .collect()
}

/// Build an `FFOREST-REF-219 ReplayDivergence` (exit 8) naming the first diverging kernel and class.
pub fn divergence_refusal(kernel: &str, class: DeterminismClass) -> Refusal {
    let loc = format!(
        "replay.divergence.kernel={}.class={}",
        sanitize_segment(kernel),
        class.name()
    );
    make_refusal(219, &loc)
}

/// Build an `FFOREST-REF-243 HistoricalReplayUnavailable` (exit 3) naming an unavailable format
/// reader and its retention disposition digest.
pub fn unavailable_reader_refusal(format: &str, version: u16, disposition: Digest32) -> Refusal {
    let loc = format!(
        "replay.unavailable.format={}@v{version}.disposition={}",
        sanitize_segment(format),
        disposition.to_hex()
    );
    make_refusal(243, &loc)
}

/// Build an `FFOREST-REF-243 HistoricalReplayUnavailable` (exit 3) naming an unavailable payload
/// digest and its retention disposition digest.
pub fn unavailable_payload_refusal(digest: Digest32, disposition: Digest32) -> Refusal {
    let loc = format!(
        "replay.unavailable.payload={}.disposition={}",
        digest.to_hex(),
        disposition.to_hex()
    );
    make_refusal(243, &loc)
}

/// Parse `(kernel, class)` from a `219 ReplayDivergence` refusal emitted by this module.
pub fn parse_divergence_locator(refusal: &Refusal) -> Option<(String, String)> {
    if refusal.code().0 != 219 {
        return None;
    }
    let mut kernel = None;
    let mut class = None;
    for seg in refusal.where_().as_str().split('.') {
        if let Some(k) = seg.strip_prefix("kernel=") {
            kernel = Some(k.to_owned());
        } else if let Some(c) = seg.strip_prefix("class=") {
            class = Some(c.to_owned());
        }
    }
    Some((kernel?, class?))
}

/// Parse `(unavailable, disposition)` from a `243 HistoricalReplayUnavailable` refusal emitted by
/// this module. `unavailable` is either `<format>@v<version>` or the 64-char payload hex digest.
pub fn parse_unavailable_locator(refusal: &Refusal) -> Option<(String, Digest32)> {
    if refusal.code().0 != 243 {
        return None;
    }
    let mut unavailable = None;
    let mut disposition = None;
    for seg in refusal.where_().as_str().split('.') {
        if let Some(f) = seg.strip_prefix("format=") {
            unavailable = Some(f.to_owned());
        } else if let Some(p) = seg.strip_prefix("payload=") {
            unavailable = Some(p.to_owned());
        } else if let Some(d) = seg.strip_prefix("disposition=") {
            disposition = Digest32::from_hex_full(d).ok();
        }
    }
    Some((unavailable?, disposition?))
}

// ------------------------------------------------------------------------------------------------ ReplayEnv & replay()

/// Explicit execution environment for [`replay_with_env`].
pub struct ReplayEnv<'a> {
    pub cas: Option<&'a CasStore>,
    pub registry: &'a KernelRegistry,
    pub catalog: &'a KernelCatalog,
    pub local_target: &'a str,
    pub workers: usize,
    pub expected_anchor: Option<&'a AnchorRef>,
    pub max_bytes: u64,
    /// Optional cap on re-executed steps (used to test missing-step divergence in unit tests).
    pub max_reexecute_steps: Option<usize>,
}

impl<'a> ReplayEnv<'a> {
    pub fn new(
        cas: &'a CasStore,
        registry: &'a KernelRegistry,
        catalog: &'a KernelCatalog,
    ) -> Self {
        Self {
            cas: Some(cas),
            registry,
            catalog,
            local_target: current_target_triple(),
            workers: 1,
            expected_anchor: None,
            max_bytes: DEFAULT_REPLAY_MAX_BYTES,
            max_reexecute_steps: None,
        }
    }
}

fn read_cas_checked(
    cas: &CasStore,
    digest: Digest32,
    kind: &str,
    max_bytes: u64,
) -> Result<Vec<u8>, Refusal> {
    match cas.get(digest, max_bytes) {
        Ok(bytes) => {
            let recomputed = cas::root(&bytes)
                .map_err(|_| make_refusal(218, &format!("replay.corrupt.{kind}.{}", digest.to_hex())))?;
            if recomputed != digest {
                return Err(make_refusal(
                    218,
                    &format!("replay.corrupt.{kind}.{}", digest.to_hex()),
                ));
            }
            Ok(bytes)
        }
        Err(CasStoreError::Missing(missing)) if missing == digest => Err(make_refusal(
            217,
            &format!("replay.dangling.{kind}.{}", digest.to_hex()),
        )),
        Err(_) => Err(make_refusal(
            218,
            &format!("replay.corrupt.{kind}.{}", digest.to_hex()),
        )),
    }
}

/// Execute the BD-067 §12.6 replay algorithm against an explicit [`ReplayEnv`].
///
/// Steps 0–7:
/// 0. If `campaign` is `Some`, dispatch only to `sealed.status(campaign)` and return its bytes;
///    read zero CAS bytes and run zero kernels.
/// 1–2. Check `idx` (payload availability -> `243`), load and verify certificate from CAS (`217`
///    absent, `218` corrupt), check `readers` (`FMT-CERT-1` header version and `FMT-TRACE-1` ->
///    `243`), check `idx` for every input/output/trace digest (`243` before `217`), load & verify
///    all inputs, trace, and stored output (`217`/`218`).
/// 3. Check `DeterministicPerIsa` target triple vs `env.local_target` (digest-only on another
///    target), `BitwisePortable` and `Exact`.
/// 4. Re-execute kernels in certificate order via `fforest-runtime::run_replicates`.
/// 5. Compare re-executed trace entries in order against stored trace (`219` naming first
///    differing entry's kernel and class, including missing or extra steps) and final output.
/// 6. Compare the whole `AnchorRef` (as-of time, anchor, optional witness) when supplied.
pub fn replay_with_env(
    env: &ReplayEnv<'_>,
    cert_ref: CertRef,
    campaign: Option<&CampaignId>,
    idx: &dyn RetentionIndex,
    readers: &dyn ReaderIndex,
    sealed: &dyn SealedStatus,
) -> Result<ReplayReport, Refusal> {
    // Step 0: Sealed campaign path — never reads CAS or executes kernels.
    if let Some(camp) = campaign {
        let status_bytes = sealed.status(camp)?;
        // Validate canonical P-8 JSON without adding any extra fields.
        let val = canonical::decode(&status_bytes)
            .map_err(|_| make_refusal(218, "replay.sealed.status.noncanonical"))?;
        let reencoded = canonical::encode(&val)
            .map_err(|_| make_refusal(218, "replay.sealed.status.noncanonical"))?;
        if reencoded != status_bytes {
            return Err(make_refusal(218, "replay.sealed.status.noncanonical"));
        }
        return Ok(ReplayReport {
            certificate: cert_ref.0.to_hex(),
            outcome: ReplayOutcome::SealedStatus(status_bytes),
            class: None,
            target: None,
            anchor: None,
            note: None,
        });
    }

    // Step 2 (pre-load): Tombstoned/erased certificate payload is 243, not 217.
    if let Availability::Unavailable { disposition } = idx.payload(&cert_ref.0) {
        return Err(unavailable_payload_refusal(cert_ref.0, disposition));
    }

    // Step 1: Load and verify certificate from CAS.
    let Some(cas) = env.cas else {
        return Err(make_refusal(
            217,
            &format!("replay.dangling.cert.{}", cert_ref.0.to_hex()),
        ));
    };
    let cert_bytes = read_cas_checked(cas, cert_ref.0, "cert", env.max_bytes)?;

    // Step 2 (reader check on raw header version before FMT-CERT-1 decode, so archived versions
    // older than N-1 return 243 via ReaderIndex rather than 218).
    if cert_bytes.len() < 2 {
        return Err(make_refusal(
            218,
            &format!("replay.corrupt.cert.{}", cert_ref.0.to_hex()),
        ));
    }
    let raw_version = u16::from_le_bytes([cert_bytes[0], cert_bytes[1]]);
    if let Availability::Unavailable { disposition } = readers.reader("FMT-CERT-1", raw_version) {
        return Err(unavailable_reader_refusal(
            "FMT-CERT-1",
            raw_version,
            disposition,
        ));
    }
    if let Availability::Unavailable { disposition } =
        readers.reader("FMT-TRACE-1", TRACE_FORMAT_VERSION)
    {
        return Err(unavailable_reader_refusal(
            "FMT-TRACE-1",
            TRACE_FORMAT_VERSION,
            disposition,
        ));
    }

    let cert = Certificate::decode(&cert_bytes).map_err(|_| {
        make_refusal(218, &format!("replay.corrupt.cert.{}", cert_ref.0.to_hex()))
    })?;

    // Step 2 (payload retention checks BEFORE CAS existence checks so erased payloads give 243).
    for &inp in cert.inputs() {
        if let Availability::Unavailable { disposition } = idx.payload(&inp) {
            return Err(unavailable_payload_refusal(inp, disposition));
        }
    }
    if let Availability::Unavailable { disposition } = idx.payload(&cert.trace()) {
        return Err(unavailable_payload_refusal(cert.trace(), disposition));
    }
    if let Availability::Unavailable { disposition } = idx.payload(&cert.output()) {
        return Err(unavailable_payload_refusal(cert.output(), disposition));
    }

    // Step 1 (continued): Load and verify every input, stored trace, and stored output.
    if cert.inputs().is_empty() {
        return Err(make_refusal(
            218,
            &format!("replay.corrupt.cert.{}", cert_ref.0.to_hex()),
        ));
    }
    let mut payload_bytes = Vec::with_capacity(cert.inputs().len());
    for &inp in cert.inputs() {
        payload_bytes.push(read_cas_checked(cas, inp, "input", env.max_bytes)?);
    }
    let trace_bytes = read_cas_checked(cas, cert.trace(), "trace", env.max_bytes)?;
    let stored_trace = decode_trace(&trace_bytes).map_err(|_| {
        make_refusal(218, &format!("replay.corrupt.trace.{}", cert.trace().to_hex()))
    })?;
    let recomputed_trace_root = trace_root(&stored_trace).map_err(|_| {
        make_refusal(218, &format!("replay.corrupt.trace.{}", cert.trace().to_hex()))
    })?;
    if recomputed_trace_root != cert.trace() {
        return Err(make_refusal(
            218,
            &format!("replay.corrupt.trace.{}", cert.trace().to_hex()),
        ));
    }
    let _stored_output_bytes = read_cas_checked(cas, cert.output(), "output", env.max_bytes)?;

    // Decode & authenticate ReplaySpec from inputs[0].
    let spec = ReplaySpec::decode_p8(&payload_bytes[0]).map_err(|_| {
        make_refusal(
            218,
            &format!("replay.corrupt.spec.{}", cert.inputs()[0].to_hex()),
        )
    })?;
    if let Availability::Unavailable { disposition } =
        readers.reader("FMT-CERT-1", spec.format_version)
    {
        return Err(unavailable_reader_refusal(
            "FMT-CERT-1",
            spec.format_version,
            disposition,
        ));
    }
    if spec.format_version != CERT_FORMAT_VERSION {
        return Err(make_refusal(
            218,
            &format!("replay.corrupt.spec.{}", cert.inputs()[0].to_hex()),
        ));
    }

    let expected_build = build_digest(&spec.toolchain, &spec.target_triple, spec.executable_sha256)
        .map_err(|_| make_refusal(218, "replay.corrupt.build"))?;
    if expected_build != cert.build() {
        return Err(make_refusal(218, "replay.corrupt.build"));
    }
    let expected_seed_plan = seed_plan_id(spec.seed_root, &spec.replicates);
    if expected_seed_plan != cert.seed_plan() {
        return Err(make_refusal(218, "replay.corrupt.seed_plan"));
    }

    // Validate certificate kernels & class against KernelRegistry (INV-DET-2 / OPEN-DET-1).
    let cap = Certificate::effective_class(&[], cert.kernels(), env.registry).map_err(|e| {
        make_refusal(e.code.0, &e.locator)
    })?;
    if !cap.satisfies(cert.class()) {
        return Err(make_refusal(
            220,
            &format!("replay.cert.class.{}", cert.class().name()),
        ));
    }

    // Step 6: Compare whole AnchorRef (as-of time, anchor, optional witness) without S1 access.
    if let Some(expected_anchor) = env.expected_anchor
        && &spec.anchor != expected_anchor
    {
        return Err(divergence_refusal("anchor", cert.class()));
    }

    // Step 3: DeterminismClass vs host target triple.
    if cert.class() == DeterminismClass::DeterministicPerIsa
        && spec.target_triple != env.local_target
    {
        let note = format!(
            "DeterministicPerIsa certificate built for {}; local target is {}; verified stored output and trace digests only",
            spec.target_triple, env.local_target
        );
        return Ok(ReplayReport {
            certificate: cert_ref.0.to_hex(),
            outcome: ReplayOutcome::DigestOnly,
            class: Some(cert.class()),
            target: Some(env.local_target.to_owned()),
            anchor: Some(spec.anchor),
            note: Some(note),
        });
    }

    // Step 4: Re-execute kernels in certificate order via fforest-runtime::run_replicates.
    let (reexecuted, _final_bytes, final_output) = run_kernel_pipeline(
        &spec,
        cert.class(),
        cert.kernels(),
        &payload_bytes,
        env.registry,
        env.catalog,
        env.workers,
        env.max_reexecute_steps,
    )?;

    // Step 5: Compare trace entries in order, then final output.
    let total = stored_trace.len().max(reexecuted.len());
    for i in 0..total {
        match (stored_trace.get(i), reexecuted.get(i)) {
            (Some(st), Some(re)) => {
                if st != re {
                    return Err(divergence_refusal(st.kernel.as_str(), st.class));
                }
            }
            (Some(missing), None) => {
                return Err(divergence_refusal(missing.kernel.as_str(), missing.class));
            }
            (None, Some(extra)) => {
                return Err(divergence_refusal(extra.kernel.as_str(), extra.class));
            }
            (None, None) => unreachable!(),
        }
    }
    if final_output != cert.output() {
        let (k, c) = stored_trace
            .last()
            .map(|e| (e.kernel.as_str(), e.class))
            .or_else(|| cert.kernels().last().map(|k| (k.as_str(), cert.class())))
            .unwrap_or(("output", cert.class()));
        return Err(divergence_refusal(k, c));
    }

    Ok(ReplayReport {
        certificate: cert_ref.0.to_hex(),
        outcome: ReplayOutcome::Match,
        class: Some(cert.class()),
        target: Some(env.local_target.to_owned()),
        anchor: Some(spec.anchor),
        note: None,
    })
}

/// BD-067 top-level `replay` entry point operating against the default store (`FFOREST_STORE` or
/// `.`), M0 `KernelRegistry`, and M0 `KernelCatalog`.
///
/// With `campaign: Some(_)`, never opens CAS or touches the filesystem (step 0).
pub fn replay(
    cert: CertRef,
    campaign: Option<&CampaignId>,
    idx: &dyn RetentionIndex,
    readers: &dyn ReaderIndex,
    sealed: &dyn SealedStatus,
) -> Result<ReplayReport, Refusal> {
    let registry = default_m0_kernel_registry();
    let catalog = KernelCatalog::m0_default();
    if campaign.is_some() {
        let env = ReplayEnv {
            cas: None,
            registry: &registry,
            catalog: &catalog,
            local_target: current_target_triple(),
            workers: 1,
            expected_anchor: None,
            max_bytes: DEFAULT_REPLAY_MAX_BYTES,
            max_reexecute_steps: None,
        };
        return replay_with_env(&env, cert, campaign, idx, readers, sealed);
    }

    let base = std::env::var("FFOREST_STORE")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    replay_in_store(&base, cert, None, idx, readers, sealed, &registry, &catalog, None)
}

/// Replay a certificate from a specific store directory `<base>/cas`, loading the CAS read-only.
#[allow(clippy::too_many_arguments)]
pub fn replay_in_store(
    base: &Path,
    cert: CertRef,
    campaign: Option<&CampaignId>,
    idx: &dyn RetentionIndex,
    readers: &dyn ReaderIndex,
    sealed: &dyn SealedStatus,
    registry: &KernelRegistry,
    catalog: &KernelCatalog,
    expected_anchor: Option<&AnchorRef>,
) -> Result<ReplayReport, Refusal> {
    if campaign.is_some() {
        let env = ReplayEnv {
            cas: None,
            registry,
            catalog,
            local_target: current_target_triple(),
            workers: 1,
            expected_anchor,
            max_bytes: DEFAULT_REPLAY_MAX_BYTES,
            max_reexecute_steps: None,
        };
        return replay_with_env(&env, cert, campaign, idx, readers, sealed);
    }

    let cas = CasStore::open(base).map_err(|_| make_refusal(218, "replay.corrupt.cas"))?;
    let env = ReplayEnv {
        cas: Some(&cas),
        registry,
        catalog,
        local_target: current_target_triple(),
        workers: 1,
        expected_anchor,
        max_bytes: DEFAULT_REPLAY_MAX_BYTES,
        max_reexecute_steps: None,
    };
    replay_with_env(&env, cert, None, idx, readers, sealed)
}
