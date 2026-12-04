//! `FMT-CERT-1` compute certificates, determinism-class lattice enforcement (G-DET,
//! `FFOREST-REF-220`), ordered CAS trace framing, and `registries/kernels.toml` parsing
//! (BD-066; ADR-DET-01, INV-DET-1, INV-DET-2, B3D-WP-02a-01/-02/-09/-10/-11/-29).
//!
//! Uses BD-041's S0 [`DeterminismClass`] directly without defining a second enum. K-layer
//! consumers carry only S0 `CertRef` and `DeterminismClass` and never import S1.

use crate::cas::CasStore;
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::cas;
use fforest_core::ids::{
    BuildDigest, CertRef, Digest32, KernelId, KernelRef, SeedPlanId, SemanticsDigest, Sha256,
};
pub use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::{Refusal, RefusalCode, RefusalError, row};
use fforest_core::registry::{self, Value as TomlValue};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// `FMT-CERT-1` binary format version.
pub const CERT_FORMAT_VERSION: u16 = 1;
/// `FMT-CERT-1` trace CAS payload binary format version (B3D-WP-02a-10, B3D-WP-02a-29).
pub const TRACE_FORMAT_VERSION: u16 = 1;

/// BLAKE3 `derive_key` context for `CertRef` (B3D-WP-02a-02).
pub const CERT_DOMAIN: &str = "FMT-CERT-1";
/// BLAKE3 `derive_key` context for `SemanticsDigest`.
pub const SEMANTICS_DOMAIN: &str = "FMT-CERT-1/semantics";
/// BLAKE3 `derive_key` context for `BuildDigest`.
pub const BUILD_DOMAIN: &str = "FMT-CERT-1/build";
/// BLAKE3 `derive_key` context for `SeedPlanId`.
pub const SEED_PLAN_DOMAIN: &str = "FMT-CERT-1/seed-plan";

/// Typed error returned by `FMT-CERT-1` and `registries/kernels.toml` operations.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReplayError {
    pub code: RefusalCode,
    pub exit: u8,
    pub locator: String,
    pub message: String,
}

impl ReplayError {
    pub fn refused(
        code: u16,
        exit: u8,
        locator: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        let rc = RefusalCode(code);
        Self {
            code: rc,
            exit: row(rc).map_or(exit, |r| r.exit.0),
            locator: locator.into(),
            message: message.into(),
        }
    }

    pub fn digest_mismatch(message: impl Into<String>) -> Self {
        Self::refused(218, 8, "replay.cert", message)
    }

    pub fn insufficient_class(locator: impl Into<String>, message: impl Into<String>) -> Self {
        Self::refused(220, 3, locator, message)
    }

    pub fn toml_outside_subset(message: impl Into<String>) -> Self {
        Self::refused(527, 8, "registries.kernels", message)
    }

    pub fn as_refusal(&self) -> Result<Refusal, RefusalError> {
        Refusal::at(self.code, &self.locator)
    }
}

impl fmt::Display for ReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for ReplayError {}

// ------------------------------------------------------------------------------------------------ component digests

/// Compute `SemanticsDigest = derive_key("FMT-CERT-1/semantics")` over P-8
/// `[commit_id, arithmetic_profile]` (B3D-WP-02a-02).
pub fn semantics_digest(
    commit_id: &str,
    arithmetic_profile: &str,
) -> Result<SemanticsDigest, ReplayError> {
    if !matches!(commit_id.len(), 40 | 64)
        || !commit_id
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err(ReplayError::digest_mismatch(
            "semantics_digest requires a full 40- or 64-char lowercase hex commit id",
        ));
    }
    if arithmetic_profile.is_empty() {
        return Err(ReplayError::digest_mismatch(
            "arithmetic_profile must be nonempty",
        ));
    }
    let p8 = canonical::encode(&Value::Array(vec![
        Value::str(commit_id),
        Value::str(arithmetic_profile),
    ]))
    .map_err(|e| ReplayError::digest_mismatch(e.to_string()))?;
    Ok(SemanticsDigest(Digest32::derive(SEMANTICS_DOMAIN, &p8)))
}

/// Compute `BuildDigest = derive_key("FMT-CERT-1/build")` over P-8
/// `[toolchain, target_triple, executable_sha256]` (B3D-WP-02a-02).
pub fn build_digest(
    toolchain: &str,
    target_triple: &str,
    executable_sha256: Sha256,
) -> Result<BuildDigest, ReplayError> {
    if toolchain.is_empty() || target_triple.is_empty() {
        return Err(ReplayError::digest_mismatch(
            "toolchain and target_triple must be nonempty",
        ));
    }
    let p8 = canonical::encode(&Value::Array(vec![
        Value::str(toolchain),
        Value::str(target_triple),
        executable_sha256.to_value(),
    ]))
    .map_err(|e| ReplayError::digest_mismatch(e.to_string()))?;
    Ok(BuildDigest(Digest32::derive(BUILD_DOMAIN, &p8)))
}

/// Compute `SeedPlanId = derive_key("FMT-CERT-1/seed-plan")` over P-8
/// `[seed_root, sorted_replicate_ids]` (B3D-WP-02a-02). Reordering `replicate_ids` does not
/// change the resulting `SeedPlanId`.
pub fn seed_plan_id(seed_root: Digest32, replicate_ids: &[u32]) -> SeedPlanId {
    let mut sorted = replicate_ids.to_vec();
    sorted.sort_unstable();
    let reps = Value::Array(sorted.into_iter().map(|r| Value::Int(i128::from(r))).collect());
    let p8 = canonical::encode(&Value::Array(vec![seed_root.to_value(), reps]))
        .expect("SeedPlanId P-8 encoding is infallible");
    SeedPlanId(Digest32::derive(SEED_PLAN_DOMAIN, &p8))
}

// ------------------------------------------------------------------------------------------------ trace payload

/// One step in a certificate's ordered execution trace (B3D-WP-02a-10).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TraceEntry {
    pub step: u32,
    pub kernel: KernelRef,
    pub class: DeterminismClass,
    pub output: Digest32,
}

fn class_to_u8(class: DeterminismClass) -> u8 {
    match class {
        DeterminismClass::Exact => 0,
        DeterminismClass::BitwisePortable => 1,
        DeterminismClass::DeterministicPerIsa => 2,
        DeterminismClass::ThreadVariant => 3,
    }
}

fn class_from_u8(tag: u8) -> Result<DeterminismClass, ReplayError> {
    match tag {
        0 => Ok(DeterminismClass::Exact),
        1 => Ok(DeterminismClass::BitwisePortable),
        2 => Ok(DeterminismClass::DeterministicPerIsa),
        3 => Ok(DeterminismClass::ThreadVariant),
        other => Err(ReplayError::digest_mismatch(format!(
            "out-of-range DeterminismClass tag {other}"
        ))),
    }
}

/// Encode ordered trace entries under the §12 binary rule (u16le version 1, u32le count,
/// then `(u32le step, u32le len + UTF-8 kernel, u8 class, 32B output)` per entry; B3D-WP-02a-10/-29).
pub fn encode_trace(entries: &[TraceEntry]) -> Result<Vec<u8>, ReplayError> {
    let count = u32::try_from(entries.len())
        .map_err(|_| ReplayError::digest_mismatch("trace entry count exceeds u32"))?;
    let mut out = Vec::new();
    out.extend_from_slice(&TRACE_FORMAT_VERSION.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    for entry in entries {
        if entry.kernel.as_str().is_empty() {
            return Err(ReplayError::digest_mismatch(
                "trace entry KernelRef must be nonempty",
            ));
        }
        out.extend_from_slice(&entry.step.to_le_bytes());
        let kb = entry.kernel.as_str().as_bytes();
        let klen = u32::try_from(kb.len())
            .map_err(|_| ReplayError::digest_mismatch("KernelRef length exceeds u32"))?;
        out.extend_from_slice(&klen.to_le_bytes());
        out.extend_from_slice(kb);
        out.push(class_to_u8(entry.class));
        out.extend_from_slice(&entry.output.0);
    }
    Ok(out)
}

/// Decode ordered trace entries, refusing unknown versions, truncation, trailing bytes, invalid
/// UTF-8, or out-of-range tags with `FFOREST-REF-218`.
pub fn decode_trace(bytes: &[u8]) -> Result<Vec<TraceEntry>, ReplayError> {
    let mut r = BinReader::new(bytes);
    let version = r.u16()?;
    if version != TRACE_FORMAT_VERSION {
        return Err(ReplayError::digest_mismatch(format!(
            "unsupported trace format version {version}"
        )));
    }
    let count = r.u32()? as usize;
    // Minimum entry size: 4 (step) + 4 (klen) + 1 (class) + 32 (output) = 41 bytes.
    if count > r.remaining() / 41 {
        return Err(ReplayError::digest_mismatch(
            "trace entry count exceeds available bytes",
        ));
    }
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let step = r.u32()?;
        let kstr = r.utf8_string()?;
        let kernel = KernelRef::new(kstr)
            .map_err(|e| ReplayError::digest_mismatch(format!("invalid KernelRef: {e}")))?;
        let class = class_from_u8(r.u8()?)?;
        let output = r.digest()?;
        out.push(TraceEntry {
            step,
            kernel,
            class,
            output,
        });
    }
    r.expect_end()?;
    Ok(out)
}

/// Compute the `FMT-CAS-1` Merkle root of the encoded ordered trace entries (B3D-WP-02a-10).
pub fn trace_root(entries: &[TraceEntry]) -> Result<Digest32, ReplayError> {
    let payload = encode_trace(entries)?;
    cas::root(&payload).map_err(|e| ReplayError::digest_mismatch(e.to_string()))
}

// ------------------------------------------------------------------------------------------------ registries/kernels.toml

/// One `[[kernel]]` row of `registries/kernels.toml` (§12.4, §27.14, B3D-WP-02a-11).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KernelRow {
    pub id: KernelId,
    pub philox: u32,
    pub class: DeterminismClass,
    pub isa_math: bool,
    pub simd: bool,
    pub parallel_reduction: bool,
    pub cost_ns_per_unit: u64,
}

/// Validated `registries/kernels.toml` table.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct KernelRegistry {
    rows: Vec<KernelRow>,
    by_id: BTreeMap<String, usize>,
}

const KERNEL_ROW_KEYS: [&str; 7] = [
    "id",
    "philox",
    "class",
    "isa_math",
    "simd",
    "parallel_reduction",
    "cost_ns_per_unit",
];

impl KernelRegistry {
    /// Parse and validate `registries/kernels.toml` under the §30.6 TOML subset.
    /// Syntax outside the subset refuses `FFOREST-REF-527` (exit 8); schema/uniqueness/sort/cost
    /// defects refuse `FFOREST-REF-218` (exit 8).
    pub fn parse(file: &str, bytes: &[u8]) -> Result<Self, ReplayError> {
        let doc = registry::parse(file, bytes)
            .map_err(|v| ReplayError::toml_outside_subset(v.to_string()))?;

        for (k, _) in &doc.root.entries {
            if k != "kernel" {
                return Err(ReplayError::digest_mismatch(format!(
                    "{file}: unexpected top-level key `{k}`; expected only `[[kernel]]`"
                )));
            }
        }

        let Some(val) = doc.root.get("kernel") else {
            return Ok(Self::default());
        };
        let TomlValue::Array(items) = val else {
            return Err(ReplayError::digest_mismatch(format!(
                "{file}: `kernel` must be an array of tables `[[kernel]]`"
            )));
        };

        let mut rows = Vec::with_capacity(items.len());
        let mut by_id = BTreeMap::new();
        let mut seen_philox = BTreeSet::new();
        let mut prev_id: Option<String> = None;

        for (idx, item) in items.iter().enumerate() {
            let TomlValue::Table(tbl) = item else {
                return Err(ReplayError::digest_mismatch(format!(
                    "{file}: kernel[{idx}] is not a table"
                )));
            };
            for (k, _) in &tbl.entries {
                if !KERNEL_ROW_KEYS.contains(&k.as_str()) {
                    return Err(ReplayError::digest_mismatch(format!(
                        "{file}: kernel[{idx}] has unknown key `{k}`"
                    )));
                }
            }
            for req in KERNEL_ROW_KEYS {
                if tbl.get(req).is_none() {
                    return Err(ReplayError::digest_mismatch(format!(
                        "{file}: kernel[{idx}] missing required key `{req}`"
                    )));
                }
            }

            let raw_id = match tbl.get("id") {
                Some(TomlValue::Str(s)) => s,
                _ => {
                    return Err(ReplayError::digest_mismatch(format!(
                        "{file}: kernel[{idx}].id must be a string"
                    )));
                }
            };
            let id = KernelId::new(raw_id.clone()).map_err(|e| {
                ReplayError::digest_mismatch(format!("{file}: kernel[{idx}].id invalid slug: {e}"))
            })?;

            if let Some(prev) = &prev_id {
                if id.as_str() == prev.as_str() {
                    return Err(ReplayError::digest_mismatch(format!(
                        "{file}: duplicate kernel id `{}`",
                        id.as_str()
                    )));
                }
                if id.as_str() < prev.as_str() {
                    return Err(ReplayError::digest_mismatch(format!(
                        "{file}: kernel rows are not sorted by id (`{}` follows `{prev}`)",
                        id.as_str()
                    )));
                }
            }
            if by_id.contains_key(id.as_str()) {
                return Err(ReplayError::digest_mismatch(format!(
                    "{file}: duplicate kernel id `{}`",
                    id.as_str()
                )));
            }

            let philox = match tbl.get("philox") {
                Some(TomlValue::Int(n)) if (0..=i64::from(u32::MAX)).contains(n) => *n as u32,
                _ => {
                    return Err(ReplayError::digest_mismatch(format!(
                        "{file}: kernel `{}` philox must be a u32 integer",
                        id.as_str()
                    )));
                }
            };
            if !seen_philox.insert(philox) {
                return Err(ReplayError::digest_mismatch(format!(
                    "{file}: duplicate philox word {philox} on kernel `{}`",
                    id.as_str()
                )));
            }

            let class = match tbl.get("class") {
                Some(TomlValue::Str(s)) => DeterminismClass::from_name(s).ok_or_else(|| {
                    ReplayError::digest_mismatch(format!(
                        "{file}: kernel `{}` has invalid DeterminismClass `{s}` (use exact variant name)",
                        id.as_str()
                    ))
                })?,
                _ => {
                    return Err(ReplayError::digest_mismatch(format!(
                        "{file}: kernel `{}` class must be a string",
                        id.as_str()
                    )));
                }
            };

            let read_bool = |key: &str| match tbl.get(key) {
                Some(TomlValue::Bool(b)) => Ok(*b),
                _ => Err(ReplayError::digest_mismatch(format!(
                    "{file}: kernel `{}`.{key} must be a boolean",
                    id.as_str()
                ))),
            };
            let isa_math = read_bool("isa_math")?;
            let simd = read_bool("simd")?;
            let parallel_reduction = read_bool("parallel_reduction")?;

            let cost_ns_per_unit = match tbl.get("cost_ns_per_unit") {
                Some(TomlValue::Int(n)) if *n >= 1 => *n as u64,
                _ => {
                    return Err(ReplayError::digest_mismatch(format!(
                        "{file}: kernel `{}` cost_ns_per_unit must be an integer >= 1",
                        id.as_str()
                    )));
                }
            };

            prev_id = Some(id.as_str().to_owned());
            by_id.insert(id.as_str().to_owned(), rows.len());
            rows.push(KernelRow {
                id,
                philox,
                class,
                isa_math,
                simd,
                parallel_reduction,
                cost_ns_per_unit,
            });
        }

        Ok(Self { rows, by_id })
    }

    pub fn get(&self, id: &str) -> Option<&KernelRow> {
        self.by_id.get(id).map(|&i| &self.rows[i])
    }

    pub fn rows(&self) -> &[KernelRow] {
        &self.rows
    }
}

// ------------------------------------------------------------------------------------------------ FMT-CERT-1 Certificate

/// Unchecked input fields for constructing a [`Certificate`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CertificateDraft {
    pub inputs: Vec<Digest32>,
    pub semantics: SemanticsDigest,
    pub build: BuildDigest,
    pub seed_plan: SeedPlanId,
    pub class: DeterminismClass,
    pub kernels: Vec<KernelRef>,
    pub output: Digest32,
    pub trace: Digest32,
}

/// Verified `FMT-CERT-1` compute certificate (§12.4, INV-DET-1, INV-DET-2).
///
/// Private fields prevent post-construction class elevation or `ThreadVariant` forging.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Certificate {
    inputs: Vec<Digest32>,
    semantics: SemanticsDigest,
    build: BuildDigest,
    seed_plan: SeedPlanId,
    class: DeterminismClass,
    kernels: Vec<KernelRef>,
    output: Digest32,
    trace: Digest32,
}

/// Weaker of two determinism classes (`Exact > BitwisePortable > DeterministicPerIsa > ThreadVariant`).
pub const fn class_cap(a: DeterminismClass, b: DeterminismClass) -> DeterminismClass {
    if (a as u8) >= (b as u8) { a } else { b }
}

impl Certificate {
    /// Compute the strongest certifiable determinism class allowed by `input_certs` and `kernels`
    /// under `registry`. Refuses `220` if any cited kernel has no registry row or if the resulting
    /// cap is `ThreadVariant`.
    pub fn effective_class(
        input_certs: &[&Certificate],
        kernels: &[KernelRef],
        registry: &KernelRegistry,
    ) -> Result<DeterminismClass, ReplayError> {
        let mut cap = DeterminismClass::Exact;
        for ic in input_certs {
            cap = class_cap(cap, ic.class);
        }
        for k in kernels {
            let row = registry.get(k.as_str()).ok_or_else(|| {
                ReplayError::insufficient_class(
                    format!("replay.cert.kernel.{}", k.as_str()),
                    format!(
                        "kernel `{}` has no row in registries/kernels.toml (OPEN-DET-1)",
                        k.as_str()
                    ),
                )
            })?;
            cap = class_cap(cap, row.class);
        }
        if !cap.certifiable() {
            return Err(ReplayError::insufficient_class(
                "replay.cert.class.ThreadVariant",
                "ThreadVariant cannot be certified (INV-DET-2); rerun at DeterministicPerIsa or stronger",
            ));
        }
        Ok(cap)
    }

    /// Construct a `Certificate`, enforcing INV-DET-2 (no `ThreadVariant`), OPEN-DET-1 (every
    /// cited kernel has a `registries/kernels.toml` row), and the transitive dependency & kernel
    /// row class cap (refusing `FFOREST-REF-220`, exit 3, on any violation).
    pub fn new(
        draft: CertificateDraft,
        input_certs: &[&Certificate],
        registry: &KernelRegistry,
    ) -> Result<Self, ReplayError> {
        if !draft.class.certifiable() {
            return Err(ReplayError::insufficient_class(
                "replay.cert.class.ThreadVariant",
                "no certificate may record ThreadVariant (INV-DET-2); rerun at DeterministicPerIsa or stronger",
            ));
        }
        for k in &draft.kernels {
            if k.as_str().is_empty() {
                return Err(ReplayError::digest_mismatch(
                    "KernelRef must be nonempty",
                ));
            }
        }
        let cap = Self::effective_class(input_certs, &draft.kernels, registry)?;
        // `draft.class` must not exceed `cap`: `cap` is the strongest allowed class, so
        // `cap.satisfies(draft.class)` holds iff `draft.class` is equal to or weaker than `cap`.
        if !cap.satisfies(draft.class) {
            return Err(ReplayError::insufficient_class(
                format!("replay.cert.class.{}", draft.class.name()),
                format!(
                    "claimed class {} exceeds transitive/kernel cap {}; rerun with higher-class kernels/inputs",
                    draft.class.name(),
                    cap.name()
                ),
            ));
        }
        Ok(Self {
            inputs: draft.inputs,
            semantics: draft.semantics,
            build: draft.build,
            seed_plan: draft.seed_plan,
            class: draft.class,
            kernels: draft.kernels,
            output: draft.output,
            trace: draft.trace,
        })
    }

    pub fn inputs(&self) -> &[Digest32] {
        &self.inputs
    }
    pub const fn semantics(&self) -> SemanticsDigest {
        self.semantics
    }
    pub const fn build(&self) -> BuildDigest {
        self.build
    }
    pub const fn seed_plan(&self) -> SeedPlanId {
        self.seed_plan
    }
    pub const fn class(&self) -> DeterminismClass {
        self.class
    }
    pub fn kernels(&self) -> &[KernelRef] {
        &self.kernels
    }
    pub const fn output(&self) -> Digest32 {
        self.output
    }
    pub const fn trace(&self) -> Digest32 {
        self.trace
    }

    /// Encode this certificate in the §12 binary `FMT-CERT-1` v1 layout (B3D-WP-02a-01).
    pub fn encode(&self) -> Result<Vec<u8>, ReplayError> {
        let n_inputs = u32::try_from(self.inputs.len())
            .map_err(|_| ReplayError::digest_mismatch("inputs count exceeds u32"))?;
        let n_kernels = u32::try_from(self.kernels.len())
            .map_err(|_| ReplayError::digest_mismatch("kernels count exceeds u32"))?;
        let mut out = Vec::new();
        out.extend_from_slice(&CERT_FORMAT_VERSION.to_le_bytes());
        out.extend_from_slice(&n_inputs.to_le_bytes());
        for inp in &self.inputs {
            out.extend_from_slice(&inp.0);
        }
        out.extend_from_slice(&self.semantics.0.0);
        out.extend_from_slice(&self.build.0.0);
        out.extend_from_slice(&self.seed_plan.0.0);
        out.push(class_to_u8(self.class));
        out.extend_from_slice(&n_kernels.to_le_bytes());
        for k in &self.kernels {
            let kb = k.as_str().as_bytes();
            let klen = u32::try_from(kb.len())
                .map_err(|_| ReplayError::digest_mismatch("KernelRef exceeds u32"))?;
            out.extend_from_slice(&klen.to_le_bytes());
            out.extend_from_slice(kb);
        }
        out.extend_from_slice(&self.output.0);
        out.extend_from_slice(&self.trace.0);
        Ok(out)
    }

    /// Decode a `FMT-CERT-1` binary payload. Unknown versions, short/trailing bytes, invalid
    /// UTF-8, out-of-range class tags, or a planted `ThreadVariant` class (B3D-WP-02a-29) all
    /// refuse `FFOREST-REF-218` (exit 8).
    pub fn decode(bytes: &[u8]) -> Result<Self, ReplayError> {
        let mut r = BinReader::new(bytes);
        let version = r.u16()?;
        if version != CERT_FORMAT_VERSION {
            return Err(ReplayError::digest_mismatch(format!(
                "unsupported FMT-CERT-1 version {version}"
            )));
        }
        let n_inputs = r.u32()? as usize;
        if n_inputs > r.remaining() / 32 {
            return Err(ReplayError::digest_mismatch(
                "FMT-CERT-1 inputs count exceeds remaining bytes",
            ));
        }
        let mut inputs = Vec::with_capacity(n_inputs);
        for _ in 0..n_inputs {
            inputs.push(r.digest()?);
        }
        let semantics = SemanticsDigest(r.digest()?);
        let build = BuildDigest(r.digest()?);
        let seed_plan = SeedPlanId(r.digest()?);
        let class = class_from_u8(r.u8()?)?;
        if !class.certifiable() {
            return Err(ReplayError::digest_mismatch(
                "decoded FMT-CERT-1 certificate carries non-certifiable ThreadVariant class",
            ));
        }
        let n_kernels = r.u32()? as usize;
        if n_kernels > r.remaining() / 4 {
            return Err(ReplayError::digest_mismatch(
                "FMT-CERT-1 kernels count exceeds remaining bytes",
            ));
        }
        let mut kernels = Vec::with_capacity(n_kernels);
        for _ in 0..n_kernels {
            let kstr = r.utf8_string()?;
            let k = KernelRef::new(kstr)
                .map_err(|e| ReplayError::digest_mismatch(format!("invalid KernelRef: {e}")))?;
            kernels.push(k);
        }
        let output = r.digest()?;
        let trace = r.digest()?;
        r.expect_end()?;
        Ok(Self {
            inputs,
            semantics,
            build,
            seed_plan,
            class,
            kernels,
            output,
            trace,
        })
    }

    /// `CertRef = derive_key("FMT-CERT-1")` over this certificate's canonical §12 bytes.
    pub fn cert_ref(&self) -> Result<CertRef, ReplayError> {
        Ok(CertRef(Digest32::derive(CERT_DOMAIN, &self.encode()?)))
    }
}

// ------------------------------------------------------------------------------------------------ G-DET & stored outputs

/// G-DET consumer check (ADR-DET-01, §12.5): refuses `FFOREST-REF-220` (exit 3) when `needed`
/// is stronger than `cert.class()`, requesting a higher-class re-run.
pub fn require(cert: &Certificate, needed: DeterminismClass) -> Result<(), ReplayError> {
    if !cert.class().satisfies(needed) {
        return Err(ReplayError::insufficient_class(
            format!("replay.det.require.{}", needed.name()),
            format!(
                "certificate class {} is weaker than required {}; rerun at {}",
                cert.class().name(),
                needed.name(),
                needed.name()
            ),
        ));
    }
    Ok(())
}

/// Verify a stored output in `cas` against `cert.output()` by `FMT-CAS-1` digest.
/// Missing or corrupted bytes refuse `FFOREST-REF-218` (exit 8).
pub fn verify_stored_output(
    cert: &Certificate,
    cas: &CasStore,
    max_bytes: u64,
) -> Result<Vec<u8>, ReplayError> {
    let bytes = cas
        .get(cert.output(), max_bytes)
        .map_err(|e| ReplayError::digest_mismatch(e.to_string()))?;
    let recomputed = cas::root(&bytes).map_err(|e| ReplayError::digest_mismatch(e.to_string()))?;
    if recomputed != cert.output() {
        return Err(ReplayError::digest_mismatch(format!(
            "stored CAS output hashes to {recomputed}, expected {}",
            cert.output()
        )));
    }
    Ok(bytes)
}

/// Resolution policy when evaluating a certificate on a local target triple.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TargetResolution {
    /// Local host may recompute within the certificate's determinism guarantee or use stored output.
    MayRecomputeOrUseStored,
    /// `DeterministicPerIsa` certificate from another target triple: consumer MUST use the
    /// digest-verified stored output from CAS rather than recomputing locally.
    MustUseStoredByDigest,
}

/// Check `cert`'s build triple against `local_target_triple`. First authenticates the supplied
/// build metadata against `cert.build()` (`218` on mismatch). For `DeterministicPerIsa` on a
/// different target triple, verifies and returns the CAS-stored output by digest (`218` on missing
/// or corrupt output).
pub fn resolve_on_target(
    cert: &Certificate,
    cert_toolchain: &str,
    cert_target_triple: &str,
    cert_exe_sha256: Sha256,
    local_target_triple: &str,
    cas: &CasStore,
    max_bytes: u64,
) -> Result<(TargetResolution, Option<Vec<u8>>), ReplayError> {
    let expected_build = build_digest(cert_toolchain, cert_target_triple, cert_exe_sha256)?;
    if expected_build != cert.build() {
        return Err(ReplayError::digest_mismatch(format!(
            "supplied build metadata hashes to {}, expected {}",
            expected_build.0,
            cert.build().0
        )));
    }
    if cert.class() == DeterminismClass::DeterministicPerIsa
        && cert_target_triple != local_target_triple
    {
        let bytes = verify_stored_output(cert, cas, max_bytes)?;
        return Ok((TargetResolution::MustUseStoredByDigest, Some(bytes)));
    }
    Ok((TargetResolution::MayRecomputeOrUseStored, None))
}

// ------------------------------------------------------------------------------------------------ binary reader helper

struct BinReader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> BinReader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn remaining(&self) -> usize {
        self.bytes.len() - self.pos
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], ReplayError> {
        let end = self
            .pos
            .checked_add(n)
            .ok_or_else(|| ReplayError::digest_mismatch("length overflow"))?;
        let slice = self.bytes.get(self.pos..end).ok_or_else(|| {
            ReplayError::digest_mismatch(format!("truncated binary payload at byte {}", self.pos))
        })?;
        self.pos = end;
        Ok(slice)
    }

    fn u8(&mut self) -> Result<u8, ReplayError> {
        Ok(self.take(1)?[0])
    }

    fn u16(&mut self) -> Result<u16, ReplayError> {
        Ok(u16::from_le_bytes(
            self.take(2)?.try_into().expect("checked"),
        ))
    }

    fn u32(&mut self) -> Result<u32, ReplayError> {
        Ok(u32::from_le_bytes(
            self.take(4)?.try_into().expect("checked"),
        ))
    }

    fn digest(&mut self) -> Result<Digest32, ReplayError> {
        Ok(Digest32(self.take(32)?.try_into().expect("checked")))
    }

    fn utf8_string(&mut self) -> Result<String, ReplayError> {
        let len = self.u32()? as usize;
        let at = self.pos;
        let raw = self.take(len)?;
        std::str::from_utf8(raw)
            .map(str::to_owned)
            .map_err(|_| ReplayError::digest_mismatch(format!("invalid UTF-8 at byte {at}")))
    }

    fn expect_end(&self) -> Result<(), ReplayError> {
        if self.remaining() != 0 {
            return Err(ReplayError::digest_mismatch(format!(
                "trailing {} bytes after FMT-CERT-1 payload",
                self.remaining()
            )));
        }
        Ok(())
    }
}

mod engine;
pub use engine::*;

#[cfg(test)]
#[path = "replay/tests.rs"]
mod tests;
