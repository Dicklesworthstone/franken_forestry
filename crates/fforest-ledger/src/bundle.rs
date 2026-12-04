//! `FMT-BUNDLE-1` offline ledger bundle verification (`fforest ledger bundle verify <bundle>`;
//! BD-840, §12.4, §12.6, B3D-WP-02b-12/-17/-24/-25, B3D-LEAD-02, B3D-WP-02a-13).
//!
//! Strictly offline and read-only: opens `<bundle>/manifest.json` and `<bundle>/cas/` without
//! network access, without writing any file or cache, without repairing corrupt bytes, and
//! without trusting any witness key carried inside the bundle.

use crate::cas::CasStore;
use crate::replay::{
    Certificate, KernelRegistry, decode_trace, default_m0_kernel_registry, trace_root,
};
use crate::witness::{
    GitReceiveToken, WitnessKeys, WitnessKind, WitnessReceipt, gate_eligible, head_manifest,
    verify_offline,
};
use fforest_claim::claim::codec::{DecodedClaim, decode as decode_claim};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::cas;
use fforest_core::ids::{Anchor, BundleId, Digest32, WorldKind};
use fforest_core::refusal::{Refusal, RefusalCode};
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// BLAKE3 `derive_key` domain for `BundleId` over canonical `manifest.json` P-8 bytes.
pub const BUNDLE_DOMAIN: &str = "FMT-BUNDLE-1";
/// Default maximum byte budget per verified CAS object (64 MiB).
pub const DEFAULT_BUNDLE_MAX_BYTES: u64 = 64 * 1024 * 1024;

fn make_refusal(code: u16, locator: &str) -> Refusal {
    Refusal::at(RefusalCode(code), locator).expect("registered refusal and valid dotted locator")
}

// ------------------------------------------------------------------------------------------------ FMT-BUNDLE-1 DTOs

/// §12.4 `FMT-BUNDLE-1` `manifest.json` schema (B3D-LEAD-02, B3D-WP-02b-17).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BundleManifest {
    pub anchors: Vec<Anchor>,
    pub cert_roots: Vec<Digest32>,
    pub witness_roots: Vec<Digest32>,
    pub registrations: Vec<Digest32>,
}

impl BundleManifest {
    /// Encode as canonical P-8 JSON bytes.
    pub fn encode_p8(&self) -> Result<Vec<u8>, Refusal> {
        canonical::encode(&self.to_value())
            .map_err(|_| make_refusal(218, "bundle.manifest.encode"))
    }

    /// Strictly decode canonical P-8 JSON bytes (`FFOREST-REF-218` on non-canonical or invalid
    /// bytes, including trailing whitespace/newlines, unsorted keys, or invalid anchors).
    pub fn decode_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        let val = canonical::decode(bytes)
            .map_err(|_| make_refusal(218, "bundle.manifest.noncanonical"))?;
        let reencoded = canonical::encode(&val)
            .map_err(|_| make_refusal(218, "bundle.manifest.noncanonical"))?;
        if reencoded != bytes {
            return Err(make_refusal(218, "bundle.manifest.noncanonical"));
        }
        let manifest = Self::from_value(&val)
            .map_err(|_| make_refusal(218, "bundle.manifest.schema"))?;
        // Verify FMT-ANCHOR-1 round-trip on every anchor row set.
        for anchor in &manifest.anchors {
            let enc = anchor.encode();
            let dec = Anchor::decode(&enc)
                .map_err(|_| make_refusal(218, "bundle.manifest.anchor"))?;
            if &dec != anchor {
                return Err(make_refusal(218, "bundle.manifest.anchor"));
            }
        }
        Ok(manifest)
    }

    /// `BundleId = derive_key("FMT-BUNDLE-1")` over canonical P-8 manifest bytes.
    pub fn bundle_id(&self) -> Result<BundleId, Refusal> {
        let bytes = self.encode_p8()?;
        Ok(BundleId(Digest32::derive(BUNDLE_DOMAIN, &bytes)))
    }
}

impl Canonical for BundleManifest {
    fn to_value(&self) -> Value {
        Value::object([
            (
                "anchors",
                Value::Array(self.anchors.iter().map(Canonical::to_value).collect()),
            ),
            (
                "cert_roots",
                Value::Array(self.cert_roots.iter().map(Canonical::to_value).collect()),
            ),
            (
                "registrations",
                Value::Array(self.registrations.iter().map(Canonical::to_value).collect()),
            ),
            (
                "witness_roots",
                Value::Array(self.witness_roots.iter().map(Canonical::to_value).collect()),
            ),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        let Value::Object(entries) = value else {
            return Err(canonical::Error::new(
                0,
                "BundleManifest must be a P-8 object",
            ));
        };
        if entries.len() != 4 {
            return Err(canonical::Error::new(
                0,
                "BundleManifest must have exactly 4 fields",
            ));
        }
        let get_arr = |k: &str| -> Result<&[Value], canonical::Error> {
            match value.get(k) {
                Some(Value::Array(items)) => Ok(items.as_slice()),
                _ => Err(canonical::Error::new(
                    0,
                    format!("BundleManifest.{k} must be an array"),
                )),
            }
        };
        let mut anchors = Vec::new();
        for item in get_arr("anchors")? {
            anchors.push(Anchor::from_value(item)?);
        }
        let mut cert_roots = Vec::new();
        for item in get_arr("cert_roots")? {
            cert_roots.push(Digest32::from_value(item)?);
        }
        let mut witness_roots = Vec::new();
        for item in get_arr("witness_roots")? {
            witness_roots.push(Digest32::from_value(item)?);
        }
        let mut registrations = Vec::new();
        for item in get_arr("registrations")? {
            registrations.push(Digest32::from_value(item)?);
        }
        Ok(Self {
            anchors,
            cert_roots,
            witness_roots,
            registrations,
        })
    }
}

/// Canonical P-8 registration record carried inside `<bundle>/cas/` and referenced by
/// `BundleManifest.registrations` (BD-840, B3D-WP-02b-12/-25).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BundleRegistration {
    pub world: WorldKind,
    pub head: Anchor,
    pub remote: String,
    pub outcome_claim_roots: Vec<Digest32>,
}

impl BundleRegistration {
    pub fn encode_p8(&self) -> Result<Vec<u8>, Refusal> {
        canonical::encode(&self.to_value())
            .map_err(|_| make_refusal(218, "bundle.registration.encode"))
    }

    pub fn decode_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        let val = canonical::decode(bytes)
            .map_err(|_| make_refusal(218, "bundle.registration.noncanonical"))?;
        let reencoded = canonical::encode(&val)
            .map_err(|_| make_refusal(218, "bundle.registration.noncanonical"))?;
        if reencoded != bytes {
            return Err(make_refusal(218, "bundle.registration.noncanonical"));
        }
        Self::from_value(&val).map_err(|_| make_refusal(218, "bundle.registration.schema"))
    }
}

impl Canonical for BundleRegistration {
    fn to_value(&self) -> Value {
        Value::object([
            ("head", self.head.to_value()),
            (
                "outcome_claim_roots",
                Value::Array(
                    self.outcome_claim_roots
                        .iter()
                        .map(Canonical::to_value)
                        .collect(),
                ),
            ),
            ("remote", Value::str(&self.remote)),
            ("world", self.world.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, canonical::Error> {
        let Value::Object(entries) = value else {
            return Err(canonical::Error::new(
                0,
                "BundleRegistration must be an object",
            ));
        };
        if entries.len() != 4 {
            return Err(canonical::Error::new(
                0,
                "BundleRegistration must have exactly 4 fields",
            ));
        }
        let head = Anchor::from_value(
            value
                .get("head")
                .ok_or_else(|| canonical::Error::new(0, "missing head"))?,
        )?;
        let remote = String::from_value(
            value
                .get("remote")
                .ok_or_else(|| canonical::Error::new(0, "missing remote"))?,
        )?;
        let world = WorldKind::from_value(
            value
                .get("world")
                .ok_or_else(|| canonical::Error::new(0, "missing world"))?,
        )?;
        let Some(Value::Array(items)) = value.get("outcome_claim_roots") else {
            return Err(canonical::Error::new(
                0,
                "outcome_claim_roots must be an array",
            ));
        };
        let mut outcome_claim_roots = Vec::with_capacity(items.len());
        for item in items {
            outcome_claim_roots.push(Digest32::from_value(item)?);
        }
        Ok(Self {
            world,
            head,
            remote,
            outcome_claim_roots,
        })
    }
}

// ------------------------------------------------------------------------------------------------ BundleReport

/// One anchor established by a verified offline `FMT-WITNESS-1` receipt.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EstablishedAnchor {
    pub head: Anchor,
    pub manifest: Digest32,
    pub receipt_digest: Digest32,
    pub witness_root: Digest32,
    pub remote: String,
}

/// A witness receipt present in `manifest.witness_roots` that failed offline verification and
/// therefore established NO anchor.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RejectedWitness {
    pub witness_root: Digest32,
    pub code: u16,
    pub reason: String,
}

/// Structured offline verification report matching BD-070's `ledger.bundle.v1` schema.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BundleReport {
    pub bundle_id: BundleId,
    pub cas_object_count: u64,
    pub anchor_count: u64,
    pub certificate_count: u64,
    pub witness_count: u64,
    pub registration_count: u64,
    pub established_anchors: Vec<EstablishedAnchor>,
    pub rejected_witnesses: Vec<RejectedWitness>,
    pub certificates: Vec<Digest32>,
    pub registrations_verified: Vec<Digest32>,
}

impl BundleReport {
    pub fn to_value(&self) -> Value {
        let established = Value::Array(
            self.established_anchors
                .iter()
                .map(|ea| {
                    Value::object([
                        ("head", ea.head.to_value()),
                        ("manifest", ea.manifest.to_value()),
                        ("receipt_digest", ea.receipt_digest.to_value()),
                        ("remote", Value::str(&ea.remote)),
                        ("witness_root", ea.witness_root.to_value()),
                    ])
                })
                .collect(),
        );
        let rejected = Value::Array(
            self.rejected_witnesses
                .iter()
                .map(|rw| {
                    Value::object([
                        ("code", Value::Int(i128::from(rw.code))),
                        ("reason", Value::str(&rw.reason)),
                        ("witness_root", rw.witness_root.to_value()),
                    ])
                })
                .collect(),
        );
        let counts = Value::object([
            ("anchors", Value::Int(i128::from(self.anchor_count))),
            ("cas_objects", Value::Int(i128::from(self.cas_object_count))),
            ("certificates", Value::Int(i128::from(self.certificate_count))),
            (
                "registrations",
                Value::Int(i128::from(self.registration_count)),
            ),
            ("witnesses", Value::Int(i128::from(self.witness_count))),
        ]);
        Value::object([
            ("bundle_id", self.bundle_id.to_value()),
            (
                "certificates",
                Value::Array(self.certificates.iter().map(Canonical::to_value).collect()),
            ),
            ("counts", counts),
            ("established_anchors", established),
            (
                "registrations_verified",
                Value::Array(
                    self.registrations_verified
                        .iter()
                        .map(Canonical::to_value)
                        .collect(),
                ),
            ),
            ("rejected_witnesses", rejected),
        ])
    }

    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        canonical::encode(&self.to_value())
            .map_err(|_| make_refusal(218, "bundle.report.encode"))
    }
}

// ------------------------------------------------------------------------------------------------ offline verification

fn check_no_symlink(path: &Path, locator: &str) -> Result<fs::Metadata, Refusal> {
    let meta = fs::symlink_metadata(path).map_err(|_| make_refusal(218, locator))?;
    if meta.file_type().is_symlink() {
        return Err(make_refusal(218, locator));
    }
    Ok(meta)
}

/// Walk `<bundle>/cas/` read-only and verify every shard and blob filename matches its `FMT-CAS-1`
/// leaf or node digest (`FFOREST-REF-218` on any misnamed path, symlink, or corrupt blob).
fn verify_cas_tree_files(bundle_dir: &Path, max_bytes: u64) -> Result<u64, Refusal> {
    let cas_dir = bundle_dir.join("cas");
    let meta = check_no_symlink(&cas_dir, "bundle.cas.dir")?;
    if !meta.is_dir() {
        return Err(make_refusal(218, "bundle.cas.dir"));
    }

    let mut shard_entries: Vec<PathBuf> = fs::read_dir(&cas_dir)
        .map_err(|_| make_refusal(218, "bundle.cas.read_dir"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| make_refusal(218, "bundle.cas.read_dir"))?
        .into_iter()
        .map(|e| e.path())
        .collect();
    shard_entries.sort();

    let mut count: u64 = 0;
    for shard_path in shard_entries {
        let Some(shard_name) = shard_path.file_name().and_then(|s| s.to_str()) else {
            return Err(make_refusal(218, "bundle.cas.shard_name"));
        };
        if shard_name == ".writer.lock" {
            continue;
        }
        if shard_name.len() != 2
            || !shard_name
                .bytes()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        {
            return Err(make_refusal(218, "bundle.cas.shard_name"));
        }
        let shard_meta = check_no_symlink(&shard_path, "bundle.cas.shard")?;
        if !shard_meta.is_dir() {
            return Err(make_refusal(218, "bundle.cas.shard"));
        }

        let mut blob_entries: Vec<PathBuf> = fs::read_dir(&shard_path)
            .map_err(|_| make_refusal(218, "bundle.cas.shard_read"))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| make_refusal(218, "bundle.cas.shard_read"))?
            .into_iter()
            .map(|e| e.path())
            .collect();
        blob_entries.sort();

        for blob_path in blob_entries {
            let Some(blob_name) = blob_path.file_name().and_then(|s| s.to_str()) else {
                return Err(make_refusal(218, "bundle.cas.blob_name"));
            };
            let expected = Digest32::from_hex_full(blob_name)
                .map_err(|_| make_refusal(218, "bundle.cas.blob_name"))?;
            if &blob_name[..2] != shard_name {
                return Err(make_refusal(
                    218,
                    &format!("bundle.cas.misnamed.{blob_name}"),
                ));
            }
            let blob_meta =
                check_no_symlink(&blob_path, &format!("bundle.cas.symlink.{blob_name}"))?;
            if !blob_meta.is_file() {
                return Err(make_refusal(
                    218,
                    &format!("bundle.cas.not_file.{blob_name}"),
                ));
            }
            if blob_meta.len() > max_bytes.max(cas::CHUNK_SIZE as u64) {
                return Err(make_refusal(
                    218,
                    &format!("bundle.cas.oversize.{blob_name}"),
                ));
            }
            let bytes = fs::read(&blob_path)
                .map_err(|_| make_refusal(218, &format!("bundle.cas.read.{blob_name}")))?;
            let as_leaf = Digest32::derive(cas::LEAF_CONTEXT, &bytes);
            let as_node = Digest32::derive(cas::NODE_CONTEXT, &bytes);
            if as_leaf != expected && as_node != expected {
                return Err(make_refusal(
                    218,
                    &format!("bundle.cas.mismatch.{blob_name}"),
                ));
            }
            count += 1;
        }
    }
    Ok(count)
}

fn read_cas_218(
    cas: &CasStore,
    root: Digest32,
    kind: &str,
    max_bytes: u64,
) -> Result<Vec<u8>, Refusal> {
    let bytes = cas
        .get(root, max_bytes)
        .map_err(|_| make_refusal(218, &format!("bundle.{kind}.{}", root.to_hex())))?;
    let recomputed = cas::root(&bytes)
        .map_err(|_| make_refusal(218, &format!("bundle.{kind}.{}", root.to_hex())))?;
    if recomputed != root {
        return Err(make_refusal(
            218,
            &format!("bundle.{kind}.{}", root.to_hex()),
        ));
    }
    Ok(bytes)
}

/// Offline, read-only verifier for an `FMT-BUNDLE-1` directory against caller-supplied
/// `WitnessKeys` (trusted from `registries/witness_keys.toml`, never from the bundle) and
/// `KernelRegistry` (`registries/kernels.toml`).
///
/// Checks in order:
/// 1. `manifest.json` canonical P-8 + `BundleId` + full `<bundle>/cas/` file integrity;
/// 2. `FMT-ANCHOR-1` anchor rows;
/// 3. `FMT-WITNESS-1` offline verification via BD-068's `witness::verify_offline` (a bad token
///    establishes no anchor);
/// 4. `FMT-CERT-1` certificates, `INV-DET-2` (no `ThreadVariant`), `registries/kernels.toml`
///    class caps, and reachability of every `inputs`, `output`, and `trace` CAS object;
/// 5. Registrations via BD-068's `witness::gate_eligible` with `earliest_available_lo` computed
///    as the minimum `TemporalStamp.available.lo` across the bundle's resolving outcome claims
///    (non-Sim registration without an anchored receipt or without any resolving outcome claim
///    refuses `FFOREST-REF-225`, exit 3; Sim is exempt).
pub fn verify_bundle_with(
    path: &Path,
    keys: &WitnessKeys,
    kernels: &KernelRegistry,
    max_bytes: u64,
) -> Result<BundleReport, Refusal> {
    let dir_meta = check_no_symlink(path, "bundle.dir")?;
    if !dir_meta.is_dir() {
        return Err(make_refusal(218, "bundle.dir"));
    }

    // Read and strictly decode manifest.json.
    let manifest_path = path.join("manifest.json");
    let manifest_meta = check_no_symlink(&manifest_path, "bundle.manifest")?;
    if !manifest_meta.is_file() {
        return Err(make_refusal(218, "bundle.manifest"));
    }
    let manifest_bytes =
        fs::read(&manifest_path).map_err(|_| make_refusal(218, "bundle.manifest"))?;
    let manifest = BundleManifest::decode_p8(&manifest_bytes)?;
    let bundle_id = BundleId(Digest32::derive(BUNDLE_DOMAIN, &manifest_bytes));

    // Step 1: Verify every CAS blob file under <bundle>/cas/ and open CasStore read-only.
    let cas_object_count = verify_cas_tree_files(path, max_bytes)?;
    let cas = CasStore::open(path).map_err(|_| make_refusal(218, "bundle.cas.open"))?;

    // Step 2: Verify every manifest anchor decodes cleanly as FMT-ANCHOR-1.
    let mut known_manifests = BTreeSet::new();
    for anchor in &manifest.anchors {
        let enc = anchor.encode();
        let dec =
            Anchor::decode(&enc).map_err(|_| make_refusal(218, "bundle.anchor.decode"))?;
        if &dec != anchor {
            return Err(make_refusal(218, "bundle.anchor.decode"));
        }
        known_manifests.insert(head_manifest(anchor));
    }

    // Step 3: Verify witness receipts offline with BD-068's verify_offline.
    // A bad token/signature/unknown key/manifest mismatch establishes NO anchor.
    let mut established_anchors: Vec<EstablishedAnchor> = Vec::new();
    let mut established_receipts: Vec<(Anchor, String, WitnessReceipt)> = Vec::new();
    let mut rejected_witnesses: Vec<RejectedWitness> = Vec::new();

    for &w_root in &manifest.witness_roots {
        let w_bytes = read_cas_218(&cas, w_root, "witness", max_bytes)?;
        let receipt = match WitnessReceipt::decode(&w_bytes) {
            Ok(r) => r,
            Err(e) => {
                rejected_witnesses.push(RejectedWitness {
                    witness_root: w_root,
                    code: e.code.0,
                    reason: e.message,
                });
                continue;
            }
        };

        match receipt.witness {
            WitnessKind::GitReceive => {
                let tok = match GitReceiveToken::decode(&receipt.token) {
                    Ok(t) => t,
                    Err(e) => {
                        rejected_witnesses.push(RejectedWitness {
                            witness_root: w_root,
                            code: e.code.0,
                            reason: e.message,
                        });
                        continue;
                    }
                };
                // Collect unique remotes in trusted WitnessKeys that pin tok.key_id.
                let mut matched_remotes: Vec<String> = Vec::new();
                for row in keys.rows() {
                    if row.key_id == tok.key_id && !matched_remotes.contains(&row.remote) {
                        matched_remotes.push(row.remote.clone());
                    }
                }
                if matched_remotes.is_empty() {
                    rejected_witnesses.push(RejectedWitness {
                        witness_root: w_root,
                        code: 218,
                        reason: format!(
                            "witness key {} has no trusted row in witness_keys.toml",
                            tok.key_id
                        ),
                    });
                    continue;
                }
                let mut any_verified = false;
                let mut last_err = None;
                for remote in matched_remotes {
                    match verify_offline(&w_bytes, &remote, &manifest.anchors, keys) {
                        Ok(wd) => {
                            any_verified = true;
                            established_anchors.push(EstablishedAnchor {
                                head: receipt.head.clone(),
                                manifest: receipt.manifest,
                                receipt_digest: wd.0,
                                witness_root: w_root,
                                remote: remote.clone(),
                            });
                            established_receipts.push((
                                receipt.head.clone(),
                                remote,
                                receipt.clone(),
                            ));
                        }
                        Err(e) => {
                            last_err = Some(e);
                        }
                    }
                }
                if !any_verified {
                    let e = last_err.expect("at least one remote attempted");
                    rejected_witnesses.push(RejectedWitness {
                        witness_root: w_root,
                        code: e.code.0,
                        reason: e.message,
                    });
                }
            }
            WitnessKind::HarnessVirtual | WitnessKind::Rfc3161Tsa => {
                match verify_offline(&w_bytes, "", &manifest.anchors, keys) {
                    Ok(wd) => {
                        established_anchors.push(EstablishedAnchor {
                            head: receipt.head.clone(),
                            manifest: receipt.manifest,
                            receipt_digest: wd.0,
                            witness_root: w_root,
                            remote: String::new(),
                        });
                        established_receipts.push((receipt.head.clone(), String::new(), receipt));
                    }
                    Err(e) => {
                        rejected_witnesses.push(RejectedWitness {
                            witness_root: w_root,
                            code: e.code.0,
                            reason: e.message,
                        });
                    }
                }
            }
        }
    }

    // Step 4: Verify every certificate, its class/kernels, and all referenced CAS objects.
    let mut certificates = Vec::with_capacity(manifest.cert_roots.len());
    for &c_root in &manifest.cert_roots {
        let c_bytes = read_cas_218(&cas, c_root, "cert", max_bytes)?;
        let cert = Certificate::decode(&c_bytes)
            .map_err(|_| make_refusal(218, &format!("bundle.cert.decode.{}", c_root.to_hex())))?;
        let cert_ref = cert
            .cert_ref()
            .map_err(|_| make_refusal(218, &format!("bundle.cert.digest.{}", c_root.to_hex())))?;
        // Check INV-DET-2 and registries/kernels.toml rows + class cap (BD-066 rules).
        let cap = Certificate::effective_class(&[], cert.kernels(), kernels).map_err(|e| {
            make_refusal(
                e.code.0,
                &format!("bundle.cert.kernel.{}", c_root.to_hex()),
            )
        })?;
        if !cap.satisfies(cert.class()) {
            return Err(make_refusal(
                220,
                &format!("bundle.cert.class.{}", c_root.to_hex()),
            ));
        }
        // Every input, output, and trace digest must resolve to a verified CAS object.
        for &inp in cert.inputs() {
            let _ = read_cas_218(&cas, inp, "cert_input", max_bytes)?;
        }
        let _ = read_cas_218(&cas, cert.output(), "cert_output", max_bytes)?;
        let trace_bytes = read_cas_218(&cas, cert.trace(), "cert_trace", max_bytes)?;
        let entries = decode_trace(&trace_bytes).map_err(|_| {
            make_refusal(218, &format!("bundle.cert.trace.{}", cert.trace().to_hex()))
        })?;
        let recomputed_trace = trace_root(&entries).map_err(|_| {
            make_refusal(218, &format!("bundle.cert.trace.{}", cert.trace().to_hex()))
        })?;
        if recomputed_trace != cert.trace() {
            return Err(make_refusal(
                218,
                &format!("bundle.cert.trace.{}", cert.trace().to_hex()),
            ));
        }
        certificates.push(cert_ref.0);
    }

    // Step 5: Verify every registration via BD-068's witness::gate_eligible and
    // earliest_available_lo = min(claim.time.available.lo) over resolving outcome claims.
    let mut registrations_verified = Vec::with_capacity(manifest.registrations.len());
    for &r_root in &manifest.registrations {
        let r_bytes = read_cas_218(&cas, r_root, "registration", max_bytes)?;
        let reg = BundleRegistration::decode_p8(&r_bytes)?;
        let enc_head = reg.head.encode();
        let dec_head = Anchor::decode(&enc_head).map_err(|_| {
            make_refusal(218, &format!("bundle.registration.head.{}", r_root.to_hex()))
        })?;
        if dec_head != reg.head {
            return Err(make_refusal(
                218,
                &format!("bundle.registration.head.{}", r_root.to_hex()),
            ));
        }

        // Compute earliest_available_lo from the bundle's resolving outcome claims.
        let mut earliest_available_lo: Option<ForestTime> = None;
        for &claim_root in &reg.outcome_claim_roots {
            let claim_bytes = read_cas_218(&cas, claim_root, "outcome_claim", max_bytes)?;
            let decoded = decode_claim(&claim_bytes).map_err(|_| {
                make_refusal(
                    218,
                    &format!("bundle.outcome_claim.decode.{}", claim_root.to_hex()),
                )
            })?;
            let avail_lo = match decoded {
                DecodedClaim::V2(c) => c.time.available.lo,
                DecodedClaim::V1(c) => c.time().available.lo,
            };
            earliest_available_lo = Some(match earliest_available_lo {
                Some(prev) if prev <= avail_lo => prev,
                _ => avail_lo,
            });
        }

        if matches!(reg.world, WorldKind::Sim { .. }) {
            // Route through BD-068's gate_eligible directly so there is no second predicate copy.
            let dummy = WitnessReceipt {
                head: reg.head.clone(),
                manifest: head_manifest(&reg.head),
                witness: WitnessKind::HarnessVirtual,
                token: Vec::new(),
                at: TimeBounds {
                    lo: ForestTime::from_micros(0),
                    hi: ForestTime::from_micros(0),
                    evidence: TimeEvidence {
                        source: TimeSource::Witness,
                        receipt: None,
                    },
                },
            };
            gate_eligible(
                &dummy,
                &reg.head,
                earliest_available_lo.unwrap_or_else(|| ForestTime::from_micros(0)),
                &reg.world,
                &reg.remote,
                keys,
            )
            .map_err(|_| {
                make_refusal(
                    225,
                    &format!("bundle.registration.unanchored.{}", r_root.to_hex()),
                )
            })?;
            registrations_verified.push(r_root);
            continue;
        }

        // Non-Sim: fail closed if bundle carries no resolving outcome claim.
        let Some(earliest_lo) = earliest_available_lo else {
            return Err(make_refusal(
                225,
                &format!("bundle.registration.no_outcome_claim.{}", r_root.to_hex()),
            ));
        };

        // Find verified receipt anchoring reg.head for reg.remote.
        let matching: Vec<&WitnessReceipt> = established_receipts
            .iter()
            .filter(|(h, rem, _)| h == &reg.head && rem == &reg.remote)
            .map(|(_, _, rec)| rec)
            .collect();
        if matching.is_empty() {
            return Err(make_refusal(
                225,
                &format!("bundle.registration.unanchored.{}", r_root.to_hex()),
            ));
        }

        // At least one verified receipt for (reg.head, reg.remote) must pass BD-068's gate_eligible.
        let mut eligible = false;
        for rec in matching {
            if gate_eligible(rec, &reg.head, earliest_lo, &reg.world, &reg.remote, keys).is_ok() {
                eligible = true;
                break;
            }
        }
        if !eligible {
            return Err(make_refusal(
                225,
                &format!("bundle.registration.gate_ineligible.{}", r_root.to_hex()),
            ));
        }
        registrations_verified.push(r_root);
    }

    let _ = known_manifests;
    Ok(BundleReport {
        bundle_id,
        cas_object_count,
        anchor_count: manifest.anchors.len() as u64,
        certificate_count: certificates.len() as u64,
        witness_count: manifest.witness_roots.len() as u64,
        registration_count: registrations_verified.len() as u64,
        established_anchors,
        rejected_witnesses,
        certificates,
        registrations_verified,
    })
}

/// Top-level BD-840 offline bundle verifier reading trusted keys from `FFOREST_WITNESS_KEYS` (or
/// `registries/witness_keys.toml` if present) and kernels from `FFOREST_KERNELS_TOML` (or
/// `registries/kernels.toml` / embedded M0 table). Never loads keys from inside `<bundle>`.
pub fn verify_bundle(path: &Path) -> Result<BundleReport, Refusal> {
    let keys = load_trusted_witness_keys()?;
    let kernels = load_trusted_kernels()?;
    verify_bundle_with(path, &keys, &kernels, DEFAULT_BUNDLE_MAX_BYTES)
}

fn load_trusted_witness_keys() -> Result<WitnessKeys, Refusal> {
    let candidate = std::env::var("FFOREST_WITNESS_KEYS")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            let p = PathBuf::from("registries/witness_keys.toml");
            p.exists().then_some(p)
        });
    let Some(path) = candidate else {
        return Ok(WitnessKeys::default());
    };
    let text = fs::read_to_string(&path)
        .map_err(|_| make_refusal(218, "bundle.witness_keys.read"))?;
    WitnessKeys::load(&text).map_err(|_| make_refusal(218, "bundle.witness_keys.parse"))
}

fn load_trusted_kernels() -> Result<KernelRegistry, Refusal> {
    let candidate = std::env::var("FFOREST_KERNELS_TOML")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            let p = PathBuf::from("registries/kernels.toml");
            p.exists().then_some(p)
        });
    let Some(path) = candidate else {
        return Ok(default_m0_kernel_registry());
    };
    let bytes = fs::read(&path).map_err(|_| make_refusal(218, "bundle.kernels.read"))?;
    let label = path.to_string_lossy();
    KernelRegistry::parse(&label, &bytes).map_err(|_| make_refusal(218, "bundle.kernels.parse"))
}

#[cfg(test)]
#[path = "bundle/tests.rs"]
mod tests;
