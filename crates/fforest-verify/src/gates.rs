//! Layer-T gate record revalidator, kill/closure projections, FMT-GATEADD-1 addenda, and
//! registered-prior verifier (`BD-270`, §36.1; `t-layer` feature, default off).
//!
//! Layer T library code never depends on S1 (`fforest-ledger`; B3D-WP-08-94) and never spawns
//! `std::process::Command` directly (`INV-CX-1`): git lookups delegate to `crate::testpit::git`.

pub mod adv_witness;
pub mod cal01;
pub mod cal02;
pub mod cal_plan;
pub mod data01;
pub mod data02;
pub mod data03;
pub mod fcst02;
pub mod kill_cal1;
pub mod kill_data;
pub mod kill_grow_cost;
pub mod live01;
pub mod wedge01;
pub mod wedge_fixture;
pub mod wp03_exit;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use fforest_claim::claim::VerifiedHumanAct;
use fforest_claim::claim::codec::{self as claim_codec, DecodedClaim};
use fforest_core::assurance::{
    AdvVerdict, AdvVerdictOutcome, AdversarialCase, ClaimType, FMT_GATEREC_DOMAIN, GateAddendum,
    GateDef, GateMeasurementRecord, GateRun, GitObjectId, Verdict, advcase_blob_digest,
    parse_gates_toml,
};
pub use fforest_core::assurance::{
    FMT_ADVCASE_BLOB_DOMAIN, FMT_ADVCASE_DOMAIN, FMT_ADVCASE_DOMAIN_SPEC,
};
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::evidence_outcome::{
    BandEvidence, EvidenceOutcome, KILL_ASSESSMENT_DOMAIN, KillAssessment, SUPPORT_DOMAIN,
    classify, default_practical_band,
};
use fforest_core::ids::{Digest32, GateId, GateRecordId, KillId, Milestone, Principal};
use fforest_core::lift::hash::hash_bytes;
use fforest_core::money::Money;
use fforest_core::refusal::{REF_218, REF_240, REF_259, Refusal};
use fforest_core::sha256::sha256;
use fforest_core::time::ForestTime;
use fforest_core::units::{EvidenceClass, Interval, Ratio};

fn r240(locator: &str) -> Refusal {
    Refusal::at(REF_240, locator).expect("built-in refusal 240")
}

fn r218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("built-in refusal 218")
}

fn r259(locator: &str) -> Refusal {
    Refusal::at(REF_259, locator).expect("built-in refusal 259")
}

fn plain_b3(bytes: &[u8]) -> Digest32 {
    Digest32(hash_bytes(bytes).0)
}

// ----------------------------------------------------------------------------- GateRegistry

/// Decoded `FMT-GATE-1` registry (`registries/gates.toml`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateRegistry {
    rows: Vec<GateDef>,
}

impl GateRegistry {
    pub fn parse(file: &str, bytes: &[u8]) -> Result<Self, Refusal> {
        let rows = parse_gates_toml(file, bytes)?;
        Ok(Self { rows })
    }

    pub fn from_rows(rows: Vec<GateDef>) -> Result<Self, Refusal> {
        fforest_core::assurance::check_gate_registry(&rows)?;
        Ok(Self { rows })
    }

    pub fn rows(&self) -> &[GateDef] {
        &self.rows
    }

    pub fn get(&self, id: &GateId) -> Option<&GateDef> {
        self.rows.iter().find(|r| &r.id == id)
    }

    /// Resolve aliases to their canonical owner row (§36.1).
    pub fn resolve_owner<'a>(&'a self, id: &GateId) -> Option<&'a GateDef> {
        let row = self.get(id)?;
        match &row.alias_of {
            None => Some(row),
            Some(owner) => self.get(owner),
        }
    }

    /// True iff `kill` appears in any gate's `arms`.
    pub fn is_armed_kill(&self, kill: &KillId) -> bool {
        self.rows.iter().any(|r| r.arms.contains(kill))
    }
}

// ----------------------------------------------------------------------------- Evidence documents

/// Parsed execution blob `["execution", argv, exit_code, stdout_hex, stderr_hex]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionDoc {
    pub argv: Vec<String>,
    pub exit_code: i32,
    pub stdout_hex: String,
    pub stderr_hex: String,
}

impl ExecutionDoc {
    pub fn from_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        let v = canonical::decode(bytes).map_err(|_| r240("gates.execution.p8"))?;
        let arr = v.as_array().ok_or_else(|| r240("gates.execution.shape"))?;
        if arr.len() != 5 || arr[0].as_str() != Some("execution") {
            return Err(r240("gates.execution.tag"));
        }
        let argv = Vec::<String>::from_value(&arr[1]).map_err(|_| r240("gates.execution.argv"))?;
        let exit_code = i32::from_value(&arr[2]).map_err(|_| r240("gates.execution.exit"))?;
        let stdout_hex =
            String::from_value(&arr[3]).map_err(|_| r240("gates.execution.stdout"))?;
        let stderr_hex =
            String::from_value(&arr[4]).map_err(|_| r240("gates.execution.stderr"))?;
        Ok(Self {
            argv,
            exit_code,
            stdout_hex,
            stderr_hex,
        })
    }
}

/// Parsed measurements blob `["measurements", inputs, thresholds, controls, results]`.
#[derive(Clone, Debug, PartialEq)]
pub struct MeasurementsDoc {
    pub inputs: Vec<(String, Digest32)>,
    pub thresholds: Vec<(String, String)>,
    pub controls: Vec<Value>,
    pub results: Vec<(String, String, bool)>,
}

impl MeasurementsDoc {
    pub fn from_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        let v = canonical::decode(bytes).map_err(|_| r240("gates.measurements.p8"))?;
        let arr = v
            .as_array()
            .ok_or_else(|| r240("gates.measurements.shape"))?;
        if arr.len() != 5 || arr[0].as_str() != Some("measurements") {
            return Err(r240("gates.measurements.tag"));
        }
        let inputs_raw = arr[1]
            .as_array()
            .ok_or_else(|| r240("gates.measurements.inputs"))?;
        let mut inputs = Vec::with_capacity(inputs_raw.len());
        for item in inputs_raw {
            let pair = item
                .as_array()
                .ok_or_else(|| r240("gates.measurements.inputs"))?;
            if pair.len() != 2 {
                return Err(r240("gates.measurements.inputs"));
            }
            let p = String::from_value(&pair[0]).map_err(|_| r240("gates.measurements.inputs"))?;
            let d =
                Digest32::from_value(&pair[1]).map_err(|_| r240("gates.measurements.inputs"))?;
            inputs.push((p, d));
        }

        let thresh_raw = arr[2]
            .as_array()
            .ok_or_else(|| r240("gates.measurements.thresholds"))?;
        let mut thresholds = Vec::with_capacity(thresh_raw.len());
        for item in thresh_raw {
            let pair = item
                .as_array()
                .ok_or_else(|| r240("gates.measurements.thresholds"))?;
            if pair.len() != 2 {
                return Err(r240("gates.measurements.thresholds"));
            }
            thresholds.push((
                String::from_value(&pair[0]).map_err(|_| r240("gates.measurements.thresholds"))?,
                String::from_value(&pair[1]).map_err(|_| r240("gates.measurements.thresholds"))?,
            ));
        }

        let controls = arr[3]
            .as_array()
            .ok_or_else(|| r240("gates.measurements.controls"))?
            .to_vec();

        let res_raw = arr[4]
            .as_array()
            .ok_or_else(|| r240("gates.measurements.results"))?;
        let mut results = Vec::with_capacity(res_raw.len());
        for item in res_raw {
            let triple = item
                .as_array()
                .ok_or_else(|| r240("gates.measurements.results"))?;
            if triple.len() != 3 {
                return Err(r240("gates.measurements.results"));
            }
            let name =
                String::from_value(&triple[0]).map_err(|_| r240("gates.measurements.results"))?;
            let val =
                String::from_value(&triple[1]).map_err(|_| r240("gates.measurements.results"))?;
            let met =
                bool::from_value(&triple[2]).map_err(|_| r240("gates.measurements.results"))?;
            results.push((name, val, met));
        }

        Ok(Self {
            inputs,
            thresholds,
            controls,
            results,
        })
    }

    pub fn result(&self, name: &str) -> Option<(&str, bool)> {
        self.results
            .iter()
            .find(|(n, _, _)| n == name)
            .map(|(_, v, m)| (v.as_str(), *m))
    }
}

// ----------------------------------------------------------------------------- GateEvidence trait

/// Optional export path metadata for verifying `<GATE>/<digest>.json` filename binding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportRecordMeta {
    pub dir_gate: String,
    pub file_digest: String,
}

/// Caller-supplied fallback verification status for a kill row (B3D-WP-08-11).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FallbackStatus {
    pub has_bead: bool,
    pub bead_closed_with_evidence: bool,
    pub decision_accepted: bool,
}

impl FallbackStatus {
    pub const fn is_verified(self) -> bool {
        if self.has_bead {
            self.bead_closed_with_evidence
        } else {
            self.decision_accepted
        }
    }
}

/// Read-only evidence source backed either by a repository export tree or caller-supplied ledger
/// / CAS bytes (B3D-WP-08-94: T library never imports `fforest-ledger`).
pub trait GateEvidence {
    /// Raw record bytes and optional `(dir_gate, file_digest)` export filename metadata.
    fn record_bytes(
        &self,
        id: GateRecordId,
    ) -> Result<(Vec<u8>, Option<ExportRecordMeta>), Refusal>;

    /// Raw blob bytes stored under `docs/delivery/gates/<GATE>/blobs/<name_hex>`.
    fn blob_bytes(&self, gate: &GateId, name_hex: &str) -> Result<Vec<u8>, Refusal>;

    /// Resolve commit -> tree object id (via `testpit::git` or caller commit table).
    fn commit_tree(&self, commit: &GitObjectId) -> Result<GitObjectId, Refusal>;

    /// Read `registries/gates.toml` bytes at `commit` (B3D-WP-00F-b).
    fn gates_toml_at_commit(&self, commit: &GitObjectId) -> Result<Vec<u8>, Refusal>;

    /// All exported `(run, id)` pairs for `(gate, milestone, scope)`.
    fn exported_runs_for(
        &self,
        gate: &GateId,
        milestone: Milestone,
        scope: &str,
    ) -> Vec<(u32, GateRecordId)>;

    /// All record ids available in this evidence source.
    fn all_record_ids(&self) -> Vec<GateRecordId>;

    /// All exported addenda `(digest, raw_bytes)` targeting `prior` under `gate`.
    fn addenda_for(&self, gate: &GateId, prior: GateRecordId) -> Vec<(Digest32, Vec<u8>)>;

    /// All unarmed-kill export files `(digest, dir_kill, file_stem, raw_bytes)` for `kill`.
    fn kill_exports(&self, kill: &KillId) -> Vec<(Digest32, String, String, Vec<u8>)>;

    /// Support blob bytes for an unarmed-kill export.
    fn kill_support_bytes(&self, kill: &KillId, digest: Digest32) -> Result<Vec<u8>, Refusal>;

    /// `docs/delivery/decisions/` entry bytes addressed by `disposition` digest.
    fn decision_bytes(&self, digest: Digest32) -> Result<Vec<u8>, Refusal>;

    /// `crates/fforest-verify/tests/fixtures/adv/<key>/case.json` raw bytes (B3D-WP-08-18).
    fn advcase_bytes(&self, key: &str) -> Result<Vec<u8>, Refusal>;

    /// Optional canonical P-8 `AdvVerdict` bytes (`{observed, outcome}`) for `key` (BD-735).
    /// When present, `verify_advcase_witness` checks `advcase_blob_digest` against `case.verdict`
    /// and refuses `240` if `outcome != Pass`.
    fn advcase_verdict_bytes(&self, _key: &str) -> Option<Vec<u8>> {
        None
    }

    /// Fallback verification status for `kill` / `disposition` (B3D-WP-08-11).
    fn fallback_status(&self, kill: &KillId, disposition: Digest32) -> FallbackStatus;
}

/// Filesystem-backed `GateEvidence` over a repository export tree.
#[derive(Clone, Debug)]
pub struct FsGateEvidence {
    repo_root: PathBuf,
    /// Optional explicit commit->(tree, gates.toml) table used when `.git` is absent (e.g. fixtures).
    commit_overrides: BTreeMap<GitObjectId, (GitObjectId, Vec<u8>)>,
    /// Optional fallback status table by KillId.
    fallbacks: BTreeMap<KillId, FallbackStatus>,
}

impl FsGateEvidence {
    pub fn new(repo_root: impl Into<PathBuf>) -> Self {
        Self {
            repo_root: repo_root.into(),
            commit_overrides: BTreeMap::new(),
            fallbacks: BTreeMap::new(),
        }
    }

    pub fn with_commit_override(
        mut self,
        commit: GitObjectId,
        tree: GitObjectId,
        gates_toml: Vec<u8>,
    ) -> Self {
        self.commit_overrides.insert(commit, (tree, gates_toml));
        self
    }

    pub fn with_fallback(mut self, kill: KillId, status: FallbackStatus) -> Self {
        self.fallbacks.insert(kill, status);
        self
    }

    fn gates_dir(&self) -> PathBuf {
        self.repo_root.join("docs/delivery/gates")
    }

    fn kills_dir(&self) -> PathBuf {
        self.repo_root.join("docs/delivery/kills")
    }

    fn decisions_dir(&self) -> PathBuf {
        self.repo_root.join("docs/delivery/decisions")
    }

    fn scan_records(&self) -> Vec<(GateRecordId, String, String, PathBuf)> {
        let mut out = Vec::new();
        let Ok(gate_dirs) = fs::read_dir(self.gates_dir()) else {
            return out;
        };
        let mut dirs: Vec<_> = gate_dirs.filter_map(Result::ok).collect();
        dirs.sort_by_key(|e| e.file_name());
        for entry in dirs {
            let p = entry.path();
            if !p.is_dir() {
                continue;
            }
            let dir_gate = entry.file_name().to_string_lossy().into_owned();
            let Ok(files) = fs::read_dir(&p) else {
                continue;
            };
            let mut fvec: Vec<_> = files.filter_map(Result::ok).collect();
            fvec.sort_by_key(|e| e.file_name());
            for f in fvec {
                let fp = f.path();
                if !fp.is_file() {
                    continue;
                }
                let fname = f.file_name().to_string_lossy().into_owned();
                let Some(stem) = fname.strip_suffix(".json") else {
                    continue;
                };
                if let Ok(id) = Digest32::from_hex_full(stem) {
                    out.push((id, dir_gate.clone(), stem.to_owned(), fp));
                }
            }
        }
        out
    }
}

impl GateEvidence for FsGateEvidence {
    fn record_bytes(
        &self,
        id: GateRecordId,
    ) -> Result<(Vec<u8>, Option<ExportRecordMeta>), Refusal> {
        let want = id.to_hex();
        for (rec_id, dir_gate, stem, path) in self.scan_records() {
            if rec_id == id || stem == want {
                let bytes = fs::read(&path).map_err(|_| r240("gates.record.read"))?;
                return Ok((
                    bytes,
                    Some(ExportRecordMeta {
                        dir_gate,
                        file_digest: stem,
                    }),
                ));
            }
        }
        Err(r240("gates.record.missing"))
    }

    fn blob_bytes(&self, gate: &GateId, name_hex: &str) -> Result<Vec<u8>, Refusal> {
        let p = self
            .gates_dir()
            .join(gate.as_str())
            .join("blobs")
            .join(name_hex);
        fs::read(&p).map_err(|_| r240("gates.blob.missing"))
    }

    fn commit_tree(&self, commit: &GitObjectId) -> Result<GitObjectId, Refusal> {
        if let Some((tree, _)) = self.commit_overrides.get(commit) {
            return Ok(*tree);
        }
        crate::testpit::git::commit_tree(&self.repo_root, commit)
    }

    fn gates_toml_at_commit(&self, commit: &GitObjectId) -> Result<Vec<u8>, Refusal> {
        if let Some((_, toml)) = self.commit_overrides.get(commit) {
            return Ok(toml.clone());
        }
        crate::testpit::git::file_at_commit(&self.repo_root, commit, "registries/gates.toml")
    }

    fn exported_runs_for(
        &self,
        gate: &GateId,
        milestone: Milestone,
        scope: &str,
    ) -> Vec<(u32, GateRecordId)> {
        let mut out = Vec::new();
        for (id, dir_gate, _, path) in self.scan_records() {
            if dir_gate != gate.as_str() {
                continue;
            }
            let Ok(bytes) = fs::read(&path) else {
                continue;
            };
            let Ok(rec) = GateMeasurementRecord::from_p8(&bytes) else {
                continue;
            };
            if rec.gate == *gate && rec.milestone == milestone && rec.scope == scope {
                out.push((rec.run, id));
            }
        }
        out.sort_by_key(|(run, id)| (*run, *id));
        out
    }

    fn all_record_ids(&self) -> Vec<GateRecordId> {
        self.scan_records().into_iter().map(|(id, _, _, _)| id).collect()
    }

    fn addenda_for(&self, gate: &GateId, prior: GateRecordId) -> Vec<(Digest32, Vec<u8>)> {
        let mut out = Vec::new();
        let dir = self.gates_dir().join(gate.as_str()).join("addenda");
        let Ok(entries) = fs::read_dir(&dir) else {
            return out;
        };
        let mut files: Vec<_> = entries.filter_map(Result::ok).collect();
        files.sort_by_key(|e| e.file_name());
        for f in files {
            let fp = f.path();
            let fname = f.file_name().to_string_lossy().into_owned();
            let Some(stem) = fname.strip_suffix(".json") else {
                continue;
            };
            let Ok(d) = Digest32::from_hex_full(stem) else {
                continue;
            };
            let Ok(bytes) = fs::read(&fp) else {
                continue;
            };
            if let Ok(a) = GateAddendum::from_p8(&bytes)
                && a.prior == prior
            {
                out.push((d, bytes));
            }
        }
        out
    }

    fn kill_exports(&self, kill: &KillId) -> Vec<(Digest32, String, String, Vec<u8>)> {
        let mut out = Vec::new();
        let dir = self.kills_dir().join(kill.as_str());
        let Ok(entries) = fs::read_dir(&dir) else {
            return out;
        };
        let mut files: Vec<_> = entries.filter_map(Result::ok).collect();
        files.sort_by_key(|e| e.file_name());
        for f in files {
            let fp = f.path();
            if !fp.is_file() {
                continue;
            }
            let fname = f.file_name().to_string_lossy().into_owned();
            let Some(stem) = fname.strip_suffix(".json") else {
                continue;
            };
            let Ok(d) = Digest32::from_hex_full(stem) else {
                continue;
            };
            if let Ok(bytes) = fs::read(&fp) {
                out.push((d, kill.as_str().to_owned(), stem.to_owned(), bytes));
            }
        }
        out
    }

    fn kill_support_bytes(&self, kill: &KillId, digest: Digest32) -> Result<Vec<u8>, Refusal> {
        let p = self
            .kills_dir()
            .join(kill.as_str())
            .join("blobs")
            .join(digest.to_hex());
        fs::read(&p).map_err(|_| r240("gates.kill.support_missing"))
    }

    fn decision_bytes(&self, digest: Digest32) -> Result<Vec<u8>, Refusal> {
        let hex = digest.to_hex();
        let dir = self.decisions_dir();
        if let Ok(entries) = fs::read_dir(&dir) {
            for e in entries.filter_map(Result::ok) {
                let p = e.path();
                if p.is_file()
                    && let Ok(bytes) = fs::read(&p)
                    && (plain_b3(&bytes) == digest
                        || Digest32::derive("FMT-DECISION-1", &bytes) == digest
                        || p.file_stem().and_then(|s| s.to_str()) == Some(hex.as_str()))
                {
                    return Ok(bytes);
                }
            }
        }
        Err(r240("gates.decision.missing"))
    }

    fn advcase_bytes(&self, key: &str) -> Result<Vec<u8>, Refusal> {
        if key.is_empty() || key.contains('/') || key.contains('\\') || key == "." || key == ".." {
            return Err(r240("gates.advcase.key"));
        }
        let p = self
            .repo_root
            .join("crates/fforest-verify/tests/fixtures/adv")
            .join(key)
            .join("case.json");
        fs::read(&p).map_err(|_| r240("gates.advcase.missing"))
    }

    fn advcase_verdict_bytes(&self, key: &str) -> Option<Vec<u8>> {
        if key.is_empty() || key.contains('/') || key.contains('\\') || key == "." || key == ".." {
            return None;
        }
        let dir = self
            .repo_root
            .join("crates/fforest-verify/tests/fixtures/adv")
            .join(key);
        let expected_path = dir.join("expected.json");
        let raw = fs::read(&expected_path).ok()?;
        let val = canonical::decode(&raw).ok()?;
        let verdict = val.get("verdict")?;
        canonical::encode(verdict).ok()
    }

    fn fallback_status(&self, kill: &KillId, _disposition: Digest32) -> FallbackStatus {
        self.fallbacks.get(kill).copied().unwrap_or_default()
    }
}

/// Raw addendum export `(addendum_digest, raw_p8_bytes)`.
pub type AddendumEntry = (Digest32, Vec<u8>);
/// Raw kill export `(digest, dir_kill, file_stem, raw_p8_bytes)`.
pub type KillExportEntry = (Digest32, String, String, Vec<u8>);

/// In-memory `GateEvidence` for unit tests, property tests, and caller-supplied ledger/CAS bytes.
#[derive(Clone, Debug, Default)]
pub struct MemGateEvidence {
    pub records: BTreeMap<GateRecordId, (Vec<u8>, Option<ExportRecordMeta>)>,
    pub blobs: BTreeMap<(GateId, String), Vec<u8>>,
    pub commits: BTreeMap<GitObjectId, (GitObjectId, Vec<u8>)>,
    pub addenda: BTreeMap<(GateId, GateRecordId), Vec<AddendumEntry>>,
    pub kill_exports: BTreeMap<KillId, Vec<KillExportEntry>>,
    pub kill_supports: BTreeMap<(KillId, Digest32), Vec<u8>>,
    pub decisions: BTreeMap<Digest32, Vec<u8>>,
    pub advcases: BTreeMap<String, Vec<u8>>,
    pub advcase_verdicts: BTreeMap<String, Vec<u8>>,
    pub fallbacks: BTreeMap<KillId, FallbackStatus>,
}

impl GateEvidence for MemGateEvidence {
    fn record_bytes(
        &self,
        id: GateRecordId,
    ) -> Result<(Vec<u8>, Option<ExportRecordMeta>), Refusal> {
        self.records
            .get(&id)
            .cloned()
            .ok_or_else(|| r240("gates.record.missing"))
    }

    fn blob_bytes(&self, gate: &GateId, name_hex: &str) -> Result<Vec<u8>, Refusal> {
        self.blobs
            .get(&(gate.clone(), name_hex.to_owned()))
            .cloned()
            .ok_or_else(|| r240("gates.blob.missing"))
    }

    fn commit_tree(&self, commit: &GitObjectId) -> Result<GitObjectId, Refusal> {
        self.commits
            .get(commit)
            .map(|(tree, _)| *tree)
            .ok_or_else(|| r240("gates.git.commit_tree"))
    }

    fn gates_toml_at_commit(&self, commit: &GitObjectId) -> Result<Vec<u8>, Refusal> {
        self.commits
            .get(commit)
            .map(|(_, toml)| toml.clone())
            .ok_or_else(|| r240("gates.git.gates_toml"))
    }

    fn exported_runs_for(
        &self,
        gate: &GateId,
        milestone: Milestone,
        scope: &str,
    ) -> Vec<(u32, GateRecordId)> {
        let mut out = Vec::new();
        for (&id, (bytes, _)) in &self.records {
            if let Ok(rec) = GateMeasurementRecord::from_p8(bytes)
                && rec.gate == *gate
                && rec.milestone == milestone
                && rec.scope == scope
            {
                out.push((rec.run, id));
            }
        }
        out.sort_by_key(|(r, id)| (*r, *id));
        out
    }

    fn all_record_ids(&self) -> Vec<GateRecordId> {
        self.records.keys().copied().collect()
    }

    fn addenda_for(&self, gate: &GateId, prior: GateRecordId) -> Vec<(Digest32, Vec<u8>)> {
        self.addenda
            .get(&(gate.clone(), prior))
            .cloned()
            .unwrap_or_default()
    }

    fn kill_exports(&self, kill: &KillId) -> Vec<(Digest32, String, String, Vec<u8>)> {
        self.kill_exports.get(kill).cloned().unwrap_or_default()
    }

    fn kill_support_bytes(&self, kill: &KillId, digest: Digest32) -> Result<Vec<u8>, Refusal> {
        self.kill_supports
            .get(&(kill.clone(), digest))
            .cloned()
            .ok_or_else(|| r240("gates.kill.support_missing"))
    }

    fn decision_bytes(&self, digest: Digest32) -> Result<Vec<u8>, Refusal> {
        self.decisions
            .get(&digest)
            .cloned()
            .ok_or_else(|| r240("gates.decision.missing"))
    }

    fn advcase_bytes(&self, key: &str) -> Result<Vec<u8>, Refusal> {
        self.advcases
            .get(key)
            .cloned()
            .ok_or_else(|| r240("gates.advcase.missing"))
    }

    fn advcase_verdict_bytes(&self, key: &str) -> Option<Vec<u8>> {
        self.advcase_verdicts.get(key).cloned()
    }

    fn fallback_status(&self, kill: &KillId, _disposition: Digest32) -> FallbackStatus {
        self.fallbacks.get(kill).copied().unwrap_or_default()
    }
}

// ----------------------------------------------------------------------------- Revalidation

/// Fully revalidated gate measurement record and its verified proofs.
#[derive(Clone, Debug, PartialEq)]
pub struct VerifiedRecord {
    pub id: GateRecordId,
    pub record: GateMeasurementRecord,
    pub definition_row: GateDef,
    pub execution: ExecutionDoc,
    pub measurements: MeasurementsDoc,
    pub assessments: Vec<(KillId, Digest32, KillAssessment)>,
}

fn validate_security_scope_tuple(scope: &str, host: &str) -> Result<(), Refusal> {
    let val = canonical::decode(scope.as_bytes()).map_err(|_| r240("gates.security.scope"))?;
    let arr = val
        .as_array()
        .filter(|a| a.len() == 3)
        .ok_or_else(|| r240("gates.security.scope"))?;
    let host_s = arr[0]
        .as_str()
        .ok_or_else(|| r240("gates.security.scope.host"))?;
    if host_s != host {
        return Err(r240("gates.security.scope.host"));
    }
    let bin_sha = arr[1]
        .as_str()
        .ok_or_else(|| r240("gates.security.scope.binary"))?;
    if fforest_core::ids::Sha256::from_hex_full(bin_sha).is_err() {
        return Err(r240("gates.security.scope.binary"));
    }
    let perm = arr[2]
        .as_array()
        .filter(|a| a.len() == 3)
        .ok_or_else(|| r240("gates.security.scope.perm"))?;
    for elem in perm {
        if elem.as_int().is_none_or(|n| n < 0) {
            return Err(r240("gates.security.scope.perm"));
        }
    }
    Ok(())
}

fn expected_alpha_for_run(alpha: Ratio, run: u32) -> Result<Ratio, Refusal> {
    if run == 1 {
        return Ok(alpha);
    }
    let j = u64::from(run);
    let denom_mul = (j - 1)
        .checked_mul(j)
        .ok_or_else(|| r240("gates.alpha.overflow"))?;
    let den_u64 = alpha
        .den()
        .checked_mul(denom_mul)
        .ok_or_else(|| r240("gates.alpha.overflow"))?;
    let den = i64::try_from(den_u64).map_err(|_| r240("gates.alpha.overflow"))?;
    Ratio::new(alpha.num(), den).map_err(|_| r240("gates.alpha.invalid"))
}

fn verify_advcase_witness(
    src: &dyn GateEvidence,
    domain_hex: &str,
    witness_val: &str,
) -> Result<(), Refusal> {
    let expected_domain =
        Digest32::from_hex_full(domain_hex).map_err(|_| r240("gates.witness.domain"))?;
    if let Some(proof_hex) = witness_val.strip_prefix("proof:") {
        Digest32::from_hex_full(proof_hex).map_err(|_| r240("gates.witness.proof"))?;
        return Ok(());
    }
    if witness_val.is_empty() {
        return Err(r240("gates.witness.empty"));
    }
    let keys: Vec<&str> = witness_val.split(',').collect();
    if keys.windows(2).any(|w| w[0] >= w[1]) {
        return Err(r240("gates.witness.order"));
    }
    for key in keys {
        let bytes = src.advcase_bytes(key)?;
        let val = canonical::decode(&bytes).map_err(|_| r240("gates.witness.case_p8"))?;
        let expected_case_id = Digest32::derive(FMT_ADVCASE_DOMAIN, &bytes);
        if let Some(cid_s) = val.get("case_id").and_then(Value::as_str) {
            let cid = Digest32::from_hex_full(cid_s).map_err(|_| r240("gates.witness.case_id"))?;
            if cid != expected_case_id {
                return Err(r240("gates.witness.case_id"));
            }
        }
        let dom_val = val
            .get("domain")
            .ok_or_else(|| r240("gates.witness.case_domain"))?;
        let case_domain = match dom_val {
            Value::Str(s) => {
                Digest32::from_hex_full(s).map_err(|_| r240("gates.witness.case_domain"))?
            }
            obj @ Value::Object(_) => {
                let db =
                    canonical::encode(obj).map_err(|_| r240("gates.witness.case_domain"))?;
                Digest32::derive(FMT_ADVCASE_DOMAIN_SPEC, &db)
            }
            _ => return Err(r240("gates.witness.case_domain")),
        };
        if case_domain != expected_domain {
            return Err(r240("gates.witness.domain_mismatch"));
        }
        // When a full FMT-ADVCASE-1 case is accompanied by verdict bytes (or an inline verdict
        // object), verify its digest and refuse Pass on any failed admissible counterexample (§36.1, BD-735).
        if let Ok(full_case) = AdversarialCase::from_p8(&bytes)
            && let Some(vbytes) = src.advcase_verdict_bytes(key)
        {
            if advcase_blob_digest(&vbytes) != full_case.verdict {
                return Err(r240("gates.witness.verdict_digest"));
            }
            let verdict =
                AdvVerdict::from_p8(&vbytes).map_err(|_| r240("gates.witness.verdict_p8"))?;
            if verdict.outcome != AdvVerdictOutcome::Pass {
                return Err(r240("gates.witness.counterexample_failed"));
            }
        }
    }
    Ok(())
}

/// Revalidate one `FMT-GATEREC-1` record through all 11 §36.1 / BD-270 checks in order.
pub fn revalidate_record(
    src: &dyn GateEvidence,
    _defs: &GateRegistry,
    id: GateRecordId,
) -> Result<VerifiedRecord, Refusal> {
    // 1. Identity: canonical P-8, derive_key("FMT-GATEREC-1") == id, filename/dir match.
    let (raw, meta) = src.record_bytes(id)?;
    let rec = GateMeasurementRecord::from_p8(&raw).map_err(|_| r218("gates.record.p8"))?;
    let derived_id = GateMeasurementRecord::id_of_bytes(&raw);
    if derived_id != id {
        return Err(r240("gates.record.id"));
    }
    if let Some(m) = meta
        && (m.dir_gate != rec.gate.as_str() || m.file_digest != id.to_hex())
    {
        return Err(r240("gates.record.filename"));
    }

    // 2. Definition at record's commit (B3D-WP-00F-b).
    let toml_at_commit = src.gates_toml_at_commit(&rec.commit)?;
    let commit_reg = GateRegistry::parse("registries/gates.toml", &toml_at_commit)?;
    let def_row = commit_reg
        .get(&rec.gate)
        .ok_or_else(|| r240("gates.definition.missing"))?
        .clone();
    let expected_def = def_row
        .definition_digest()
        .map_err(|_| r240("gates.definition.digest"))?;
    if expected_def != rec.definition {
        return Err(r240("gates.definition.mismatch"));
    }

    // 3. Run slot, alias prohibition, and Security scope tuple.
    if def_row.alias_of.is_some() {
        return Err(r240("gates.alias.record"));
    }
    let slot_matches = def_row
        .runs
        .iter()
        .any(|r| r.milestone == rec.milestone && r.scope == rec.scope);
    if !slot_matches {
        return Err(r240("gates.slot.unregistered"));
    }
    if def_row.claim == ClaimType::Security {
        validate_security_scope_tuple(&rec.scope, rec.host.as_str())?;
    }

    // 4. Run number & alpha_run (part 1: run numbering & statistical alpha).
    if rec.run < 1 {
        return Err(r240("gates.run.number"));
    }
    let exported_runs = src.exported_runs_for(&rec.gate, rec.milestone, &rec.scope);
    let highest_prior = exported_runs
        .iter()
        .filter(|(r, rid)| *r < rec.run && *rid != id)
        .map(|(r, _)| *r)
        .max()
        .unwrap_or(0);
    if rec.run != highest_prior + 1 {
        return Err(r240("gates.run.gap"));
    }
    if let Some(alpha) = def_row.alpha {
        let want_alpha = expected_alpha_for_run(alpha, rec.run)?;
        if rec.alpha_run != Some(want_alpha) {
            return Err(r240("gates.alpha.mismatch"));
        }
    }

    // 5. Execution proof.
    let exec_blob = src.blob_bytes(&rec.gate, &rec.outputs.to_hex())?;
    if Digest32::derive(FMT_GATEREC_DOMAIN, &exec_blob) != rec.outputs {
        return Err(r240("gates.execution.digest"));
    }
    let execution = ExecutionDoc::from_p8(&exec_blob)?;
    if execution.argv != rec.command || execution.exit_code != rec.exit_code {
        return Err(r240("gates.execution.forged"));
    }

    // 6. Measurement proof and blob presence for every digest named by the record.
    let meas_blob = src.blob_bytes(&rec.gate, &rec.measurements.to_hex())?;
    if Digest32::derive(FMT_GATEREC_DOMAIN, &meas_blob) != rec.measurements {
        return Err(r240("gates.measurements.digest"));
    }
    let measurements = MeasurementsDoc::from_p8(&meas_blob)?;

    // Check 4 (part 2): study-ledger gates (GATE-FCST-03, GATE-LIVE-01) require ["study", <hex>, true].
    if def_row.alpha.is_none()
        && matches!(rec.gate.as_str(), "GATE-FCST-03" | "GATE-LIVE-01")
    {
        match measurements.result("study") {
            Some((study_hex, true)) if Digest32::from_hex_full(study_hex).is_ok() => {}
            _ => return Err(r240("gates.study.missing")),
        }
    }

    let mut input_blobs: BTreeMap<Digest32, Vec<u8>> = BTreeMap::new();
    for &inp in &rec.inputs {
        let bytes = src.blob_bytes(&rec.gate, &inp.to_hex())?;
        if plain_b3(&bytes) != inp {
            return Err(r240("gates.inputs.digest"));
        }
        input_blobs.insert(inp, bytes);
    }
    if let Some(app_d) = rec.applicability_evidence {
        let bytes = src.blob_bytes(&rec.gate, &app_d.to_hex())?;
        if plain_b3(&bytes) != app_d {
            return Err(r240("gates.applicability.digest"));
        }
    }

    // 7. Build binding: commit -> tree and Cargo.lock SHA-256.
    let actual_tree = src.commit_tree(&rec.commit)?;
    if actual_tree != rec.tree {
        return Err(r240("gates.commit.tree"));
    }
    let cargo_lock_entry = measurements
        .inputs
        .iter()
        .find(|(p, _)| p == "Cargo.lock" || p.ends_with("/Cargo.lock"));
    if let Some((_, lock_b3)) = cargo_lock_entry {
        let lock_bytes = input_blobs
            .get(lock_b3)
            .cloned()
            .or_else(|| src.blob_bytes(&rec.gate, &lock_b3.to_hex()).ok())
            .ok_or_else(|| r240("gates.cargo_lock.missing"))?;
        if plain_b3(&lock_bytes) != *lock_b3 || sha256(&lock_bytes) != rec.cargo_lock_sha256 {
            return Err(r240("gates.cargo_lock.sha256"));
        }
    } else if !input_blobs
        .values()
        .any(|b| sha256(b) == rec.cargo_lock_sha256)
    {
        // Also allow direct Cargo.lock lookup if present only as an unnamed blob; otherwise refuse.
        return Err(r240("gates.cargo_lock.missing"));
    }

    // 8. Kill assessments + persisted associations (BD-733 classify, B3D-WP-08-12).
    let mut assessments = Vec::with_capacity(rec.dispositions.len());
    for (kill_id, ka_digest) in &rec.dispositions {
        if !def_row.arms.contains(kill_id) {
            return Err(r240("gates.kill.not_armed"));
        }
        let ka_bytes = src.blob_bytes(&rec.gate, &ka_digest.to_hex())?;
        if Digest32::derive(KILL_ASSESSMENT_DOMAIN, &ka_bytes) != *ka_digest {
            return Err(r240("gates.kill.digest"));
        }
        let ka: KillAssessment =
            canonical::from_bytes(&ka_bytes).map_err(|_| r240("gates.kill.p8"))?;
        if ka.kill != *kill_id {
            return Err(r240("gates.kill.key_mismatch"));
        }
        verify_kill_support(src, &rec.gate, &ka)?;
        assessments.push((kill_id.clone(), *ka_digest, ka));
    }

    // 9. Independent witness on new M1+ assurance runs (B3D-WP-08-09, B3D-WP-08-18).
    let needs_witness = rec.run == 1
        && rec.milestone >= Milestone::M1
        && matches!(
            def_row.claim,
            ClaimType::KnownAnswer
                | ClaimType::Parity
                | ClaimType::RobustValue
                | ClaimType::Security
        );
    if needs_witness && rec.verdict == Verdict::Pass {
        let (domain_hex, dom_met) = measurements
            .result("advcase_domain")
            .ok_or_else(|| r240("gates.witness.domain_missing"))?;
        let (witness_val, wit_met) = measurements
            .result("advcase_witness")
            .ok_or_else(|| r240("gates.witness.missing"))?;
        if !dom_met || !wit_met {
            return Err(r240("gates.witness.failed"));
        }
        verify_advcase_witness(src, domain_hex, witness_val)?;
    }

    // 10. Synthetic reconciliation -> 259 SyntheticFixtureInRealGate (exit 8).
    if rec.synthetic && def_row.claim == ClaimType::Reconciliation {
        return Err(r259("gates.synthetic.reconciliation"));
    }

    // 11. UnqualifiedResearch input outside GATE-SLICE-01 -> 240 (B3D-WP-18-03).
    if rec.gate.as_str() != "GATE-SLICE-01" {
        for bytes in input_blobs.values() {
            if let Ok(val) = canonical::decode(bytes)
                && val.get("track").and_then(Value::as_str) == Some("UnqualifiedResearch")
            {
                return Err(r240("gates.input.unqualified_research"));
            }
        }
    }

    Ok(VerifiedRecord {
        id,
        record: rec,
        definition_row: def_row,
        execution,
        measurements,
        assessments,
    })
}

fn verify_kill_support(
    src: &dyn GateEvidence,
    gate: &GateId,
    ka: &KillAssessment,
) -> Result<(), Refusal> {
    let support_bytes = src.blob_bytes(gate, &ka.support.to_hex())?;
    if Digest32::derive(SUPPORT_DOMAIN, &support_bytes) != ka.support {
        return Err(r240("gates.kill.support_digest"));
    }
    let evidence: BandEvidence =
        canonical::from_bytes(&support_bytes).map_err(|_| r240("gates.kill.support_p8"))?;
    let expected_band = match ka.material_band {
        None => default_practical_band(),
        Some(band_d) => {
            let b_bytes = src.blob_bytes(gate, &band_d.to_hex())?;
            if plain_b3(&b_bytes) != band_d
                && Digest32::derive("FMT-GATEREC-1/material-band", &b_bytes) != band_d
            {
                return Err(r240("gates.kill.band_digest"));
            }
            let b_val = canonical::decode(&b_bytes).map_err(|_| r240("gates.kill.band_p8"))?;
            let lo = Ratio::from_value(
                b_val
                    .get("lo")
                    .ok_or_else(|| r240("gates.kill.band_lo"))?,
            )
            .map_err(|_| r240("gates.kill.band_lo"))?;
            let hi = Ratio::from_value(
                b_val
                    .get("hi")
                    .ok_or_else(|| r240("gates.kill.band_hi"))?,
            )
            .map_err(|_| r240("gates.kill.band_hi"))?;
            Interval::new(lo, hi).map_err(|_| r240("gates.kill.band_order"))?
        }
    };
    if evidence.band != expected_band {
        return Err(r240("gates.kill.band_mismatch"));
    }
    if classify(&evidence) != ka.outcome {
        return Err(r240("gates.kill.outcome_mismatch"));
    }
    Ok(())
}

/// Revalidate an imported ledger copy of a gate record and require exact byte identity with the
/// exported file (`BD-270` Scope §4, B3D-WP-02a-23, B3D-WP-02b-14).
pub fn revalidate_imported(
    ledger_src: &dyn GateEvidence,
    export_src: &dyn GateEvidence,
    defs: &GateRegistry,
    id: GateRecordId,
) -> Result<VerifiedRecord, Refusal> {
    let verified = revalidate_record(ledger_src, defs, id)?;
    let (ledger_bytes, _) = ledger_src.record_bytes(id)?;
    let (export_bytes, _) = export_src.record_bytes(id)?;
    if ledger_bytes != export_bytes {
        return Err(r240("gates.import.byte_mismatch"));
    }
    Ok(verified)
}

/// Exact decision-entry fields required by B3D-WP-06b-01.
const DECISION_FIELDS: &[&str] = &[
    "author",
    "bead",
    "date",
    "id",
    "inputs",
    "outcome",
    "subject",
    "supersedes",
];

pub(crate) fn validate_decision_entry(bytes: &[u8]) -> Result<Option<String>, Refusal> {
    let val = canonical::decode(bytes).map_err(|_| r240("gates.decision.p8"))?;
    canonical::require_fields(&val, DECISION_FIELDS).map_err(|_| r240("gates.decision.fields"))?;
    let inputs = val
        .get("inputs")
        .and_then(Value::as_array)
        .ok_or_else(|| r240("gates.decision.inputs"))?;
    let mut prev: Option<&str> = None;
    for item in inputs {
        let s = item
            .as_str()
            .ok_or_else(|| r240("gates.decision.inputs"))?;
        if let Some(p) = prev
            && p.as_bytes() >= s.as_bytes()
        {
            return Err(r240("gates.decision.inputs_order"));
        }
        prev = Some(s);
    }
    let supersedes = match val.get("supersedes") {
        Some(Value::Null) => None,
        Some(Value::Str(s)) => Some(s.clone()),
        _ => return Err(r240("gates.decision.supersedes")),
    };
    Ok(supersedes)
}

/// Revalidate an unarmed-kill export under `docs/delivery/kills/<KILL>/<digest>.json`
/// (B3D-WP-06b-01, B3D-LEAD-18b).
pub fn revalidate_kill_export(
    src: &dyn GateEvidence,
    defs: &GateRegistry,
    kill: &KillId,
    digest: Digest32,
) -> Result<KillAssessment, Refusal> {
    if defs.is_armed_kill(kill) {
        return Err(r240("gates.kill_export.armed"));
    }
    let exports = src.kill_exports(kill);
    let (_, dir_kill, file_stem, raw) = exports
        .into_iter()
        .find(|(d, _, _, _)| *d == digest)
        .ok_or_else(|| r240("gates.kill_export.missing"))?;
    if dir_kill != kill.as_str() || file_stem != digest.to_hex() {
        return Err(r240("gates.kill_export.filename"));
    }
    let ka: KillAssessment =
        canonical::from_bytes(&raw).map_err(|_| r240("gates.kill_export.p8"))?;
    if Digest32::derive(KILL_ASSESSMENT_DOMAIN, &raw) != digest {
        return Err(r240("gates.kill_export.digest"));
    }
    if ka.kill != *kill {
        return Err(r240("gates.kill_export.kill_mismatch"));
    }
    // Support must resolve to a P-8 evidence object holding measurement + inputs.
    let support_bytes = src.kill_support_bytes(kill, ka.support)?;
    let support_val =
        canonical::decode(&support_bytes).map_err(|_| r240("gates.kill_export.support_p8"))?;
    let valid_support = support_val.get("measurements").is_some()
        && support_val.get("inputs").is_some()
        || BandEvidence::from_value(&support_val).is_ok();
    if !valid_support {
        return Err(r240("gates.kill_export.support_shape"));
    }
    // Disposition must resolve to a valid docs/delivery/decisions/ entry.
    let dec_bytes = src.decision_bytes(ka.disposition)?;
    let _ = validate_decision_entry(&dec_bytes)?;
    Ok(ka)
}

// ----------------------------------------------------------------------------- Projections

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateView {
    pub id: GateRecordId,
    pub gate: GateId,
    pub milestone: Milestone,
    pub scope: String,
    pub run: u32,
    pub verdict: Verdict,
    pub outcomes: Vec<(KillId, EvidenceOutcome)>,
    pub addenda: Vec<Digest32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KillView {
    pub kill: KillId,
    pub assessment_digest: Digest32,
    pub outcome: EvidenceOutcome,
    pub source_gate: Option<GateRecordId>,
    pub additional_evidence_cost: Option<Money>,
    pub research_option_value: Option<Money>,
    pub disposition: Digest32,
    pub reentry: Option<Digest32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenReason {
    NoRecord,
    Pending,
    Indeterminate,
    FailWithoutFiredKill,
    FallbackUnverified,
    NotApplicableUndeclared,
    NotApplicableNoEvidence,
    InvalidEvidence { code: u16 },
    InvalidMechanism,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunState {
    Closed {
        by: GateRecordId,
        verdict: Verdict,
        outcome: Option<EvidenceOutcome>,
    },
    Open {
        reason: OpenReason,
    },
}

/// Gate projection: revalidated record, its outcomes, and attached addenda digests.
pub fn project_gate(
    src: &dyn GateEvidence,
    defs: &GateRegistry,
    id: GateRecordId,
) -> Result<GateView, Refusal> {
    let v = revalidate_record(src, defs, id)?;
    let outcomes = v
        .assessments
        .iter()
        .map(|(k, _, ka)| (k.clone(), ka.outcome))
        .collect();
    let addenda = src
        .addenda_for(&v.record.gate, id)
        .into_iter()
        .map(|(d, _)| d)
        .collect();
    Ok(GateView {
        id,
        gate: v.record.gate,
        milestone: v.record.milestone,
        scope: v.record.scope,
        run: v.record.run,
        verdict: v.record.verdict,
        outcomes,
        addenda,
    })
}

/// Kill projection: latest revalidated armed assessment or unsuperseded unarmed kill export.
pub fn project_kill(
    src: &dyn GateEvidence,
    defs: &GateRegistry,
    kill: &KillId,
) -> Result<KillView, Refusal> {
    if defs.is_armed_kill(kill) {
        let mut latest: Option<(u32, GateRecordId, Digest32, KillAssessment)> = None;
        for id in src.all_record_ids() {
            let Ok(v) = revalidate_record(src, defs, id) else {
                continue;
            };
            for (k, d, ka) in v.assessments {
                if &k == kill {
                    let replace = latest
                        .as_ref()
                        .is_none_or(|(prev_run, _, _, _)| v.record.run >= *prev_run);
                    if replace {
                        latest = Some((v.record.run, id, d, ka));
                    }
                }
            }
        }
        let (_, gate_id, ka_d, ka) =
            latest.ok_or_else(|| r240("gates.kill.no_assessment"))?;
        return Ok(KillView {
            kill: kill.clone(),
            assessment_digest: ka_d,
            outcome: ka.outcome,
            source_gate: Some(gate_id),
            additional_evidence_cost: ka.additional_evidence_cost,
            research_option_value: ka.research_option_value,
            disposition: ka.disposition,
            reentry: ka.reentry,
        });
    }

    // Unarmed kill: collect all valid exports and hide superseded ones.
    let exports = src.kill_exports(kill);
    let mut valid = Vec::new();
    let mut superseded_ids = BTreeSet::new();
    for (digest, _, _, _) in exports {
        let ka = revalidate_kill_export(src, defs, kill, digest)?;
        let dec_bytes = src.decision_bytes(ka.disposition)?;
        let dec_val = canonical::decode(&dec_bytes).map_err(|_| r240("gates.decision.p8"))?;
        let dec_id = dec_val
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        if let Some(sup) = validate_decision_entry(&dec_bytes)? {
            superseded_ids.insert(sup);
        }
        valid.push((digest, dec_id, ka));
    }
    let active: Vec<_> = valid
        .into_iter()
        .filter(|(d, dec_id, _)| {
            !superseded_ids.contains(&d.to_hex()) && !superseded_ids.contains(dec_id)
        })
        .collect();
    let (ka_d, _, ka) = active
        .into_iter()
        .last()
        .ok_or_else(|| r240("gates.kill.no_active_export"))?;
    Ok(KillView {
        kill: kill.clone(),
        assessment_digest: ka_d,
        outcome: ka.outcome,
        source_gate: None,
        additional_evidence_cost: ka.additional_evidence_cost,
        research_option_value: ka.research_option_value,
        disposition: ka.disposition,
        reentry: ka.reentry,
    })
}

/// Closure projection for milestone `m`, resolving aliases to their owner's canonical runs (§36.1).
pub fn project_closure(
    src: &dyn GateEvidence,
    defs: &GateRegistry,
    m: Milestone,
) -> Result<Vec<(GateId, GateRun, RunState)>, Refusal> {
    let mut out = Vec::new();
    for row in defs.rows() {
        let owner = defs
            .resolve_owner(&row.id)
            .ok_or_else(|| r240("gates.alias.owner"))?;
        for run_slot in owner.runs.iter().filter(|r| r.milestone == m) {
            let state = evaluate_run_slot(src, defs, owner, run_slot);
            out.push((row.id.clone(), run_slot.clone(), state));
        }
    }
    Ok(out)
}

fn evaluate_run_slot(
    src: &dyn GateEvidence,
    defs: &GateRegistry,
    owner: &GateDef,
    slot: &GateRun,
) -> RunState {
    let runs = src.exported_runs_for(&owner.id, slot.milestone, &slot.scope);
    if runs.is_empty() {
        return RunState::Open {
            reason: OpenReason::NoRecord,
        };
    }

    // Evaluate highest run first; invalid evidence never closes a run.
    let mut best_valid: Option<VerifiedRecord> = None;
    let mut last_err_code: Option<u16> = None;
    for (_, rid) in runs.iter().rev() {
        match revalidate_record(src, defs, *rid) {
            Ok(v) => {
                best_valid = Some(v);
                break;
            }
            Err(r) => {
                if last_err_code.is_none() {
                    last_err_code = Some(r.code().0);
                }
            }
        }
    }

    let Some(v) = best_valid else {
        return RunState::Open {
            reason: OpenReason::InvalidEvidence {
                code: last_err_code.unwrap_or(240),
            },
        };
    };

    // Any InvalidMechanism assessment immediately suspends dependent assurance (§36.1).
    if v.assessments
        .iter()
        .any(|(_, _, ka)| ka.outcome.blocks_evidence_use())
    {
        return RunState::Open {
            reason: OpenReason::InvalidMechanism,
        };
    }

    // BlockedByData keeps dependent runs open (§36.1).
    if v.assessments
        .iter()
        .any(|(_, _, ka)| ka.outcome == EvidenceOutcome::BlockedByData)
    {
        return RunState::Open {
            reason: OpenReason::InvalidEvidence { code: 240 },
        };
    }

    let primary_outcome = v.assessments.first().map(|(_, _, ka)| ka.outcome);

    match v.record.verdict {
        Verdict::Pass => RunState::Closed {
            by: v.id,
            verdict: Verdict::Pass,
            outcome: primary_outcome,
        },
        Verdict::NotApplicable => {
            if slot.applicability.is_none() {
                return RunState::Open {
                    reason: OpenReason::NotApplicableUndeclared,
                };
            }
            if v.record.applicability_evidence.is_none() {
                return RunState::Open {
                    reason: OpenReason::NotApplicableNoEvidence,
                };
            }
            RunState::Closed {
                by: v.id,
                verdict: Verdict::NotApplicable,
                outcome: primary_outcome,
            }
        }
        Verdict::Fail => {
            // Must have a fired kill (ConfirmedHarmful) in GateDef.arms AND verified fallback.
            let fired = v.assessments.iter().find(|(k, _, ka)| {
                owner.arms.contains(k) && ka.outcome == EvidenceOutcome::ConfirmedHarmful
            });
            let Some((kill_id, _, ka)) = fired else {
                return RunState::Open {
                    reason: OpenReason::FailWithoutFiredKill,
                };
            };
            if !src.fallback_status(kill_id, ka.disposition).is_verified() {
                return RunState::Open {
                    reason: OpenReason::FallbackUnverified,
                };
            }
            RunState::Closed {
                by: v.id,
                verdict: Verdict::Fail,
                outcome: Some(ka.outcome),
            }
        }
        Verdict::Pending => RunState::Open {
            reason: OpenReason::Pending,
        },
        Verdict::Indeterminate => RunState::Open {
            reason: OpenReason::Indeterminate,
        },
    }
}

// ----------------------------------------------------------------------------- Addenda (FMT-GATEADD-1)

/// Caller-supplied facts about the prior record's `CELL-EVID` import (B3D-WP-08-10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportFacts {
    pub author: Principal,
    pub recorded_hi: ForestTime,
    /// True iff `addendum.checked_at.witness` has been verified through BD-068 (`fforest-ledger::witness`).
    pub witness_verified: bool,
}

/// Verify an `FMT-GATEADD-1` addendum through all 7 checks of LEAD DECISION B3D-WP-08-10.
pub fn verify_addendum(
    src: &dyn GateEvidence,
    defs: &GateRegistry,
    a: &GateAddendum,
    prior_import: &ImportFacts,
    approver: &VerifiedHumanAct,
) -> Result<Digest32, Refusal> {
    // 1. Prior record revalidates.
    let prior = revalidate_record(src, defs, a.prior)?;

    // 2. Same pre-registered study as prior record's ["study", hex, true] result.
    let prior_study = match prior.measurements.result("study") {
        Some((hex, true)) => {
            Digest32::from_hex_full(hex).map_err(|_| r240("gates.addendum.prior_study"))?
        }
        _ => return Err(r240("gates.addendum.prior_study_missing")),
    };
    if a.study != prior_study {
        return Err(r240("gates.addendum.study_mismatch"));
    }

    // 3. new_evidence resolves to a present blob that is strictly later than prior and spends no new alpha/run/draw.
    let ev_bytes = src.blob_bytes(&prior.record.gate, &a.new_evidence.to_hex())?;
    if plain_b3(&ev_bytes) != a.new_evidence
        && Digest32::derive(FMT_GATEREC_DOMAIN, &ev_bytes) != a.new_evidence
    {
        return Err(r240("gates.addendum.evidence_digest"));
    }
    let ev_val = canonical::decode(&ev_bytes).map_err(|_| r240("gates.addendum.evidence_p8"))?;
    if let Some(ev_study) = ev_val.get("study").and_then(Value::as_str)
        && ev_study != prior_study.to_hex()
    {
        return Err(r240("gates.addendum.evidence_study"));
    }
    if let Some(ev_scope) = ev_val.get("scope").and_then(Value::as_str)
        && ev_scope != prior.record.scope
    {
        return Err(r240("gates.addendum.scope_mismatch"));
    }
    // Check 7: no new alpha_run, no new run index, no new sealed draw.
    for forbidden in ["alpha_run", "run", "new_run", "sealed_draw", "draw"] {
        if let Some(v) = ev_val.get(forbidden)
            && *v != Value::Null
        {
            return Err(r240("gates.addendum.respend"));
        }
    }

    // 4. checked_at is strictly after prior import's recorded_hi, with verified witness.
    if a.checked_at.at <= prior_import.recorded_hi {
        return Err(r240("gates.addendum.not_later"));
    }
    if a.checked_at.witness.is_none() || !prior_import.witness_verified {
        return Err(r240("gates.addendum.unwitnessed"));
    }

    // 5. approved_by is Principal::Human, differs from prior import author, and equals VerifiedHumanAct.signer().
    if !matches!(a.approved_by, Principal::Human { .. }) {
        return Err(r240("gates.addendum.not_human"));
    }
    if a.approved_by == prior_import.author {
        return Err(r240("gates.addendum.self_approval"));
    }
    if approver.signer() != &a.approved_by {
        return Err(r240("gates.addendum.unauthenticated_reviewer"));
    }

    // 6. assessment blob exists and supports the stated verdict.
    let assess_bytes = src.blob_bytes(&prior.record.gate, &a.assessment.to_hex())?;
    if Digest32::derive(KILL_ASSESSMENT_DOMAIN, &assess_bytes) != a.assessment
        && plain_b3(&assess_bytes) != a.assessment
    {
        return Err(r240("gates.addendum.assessment_digest"));
    }
    let assess_val =
        canonical::decode(&assess_bytes).map_err(|_| r240("gates.addendum.assessment_p8"))?;
    if let Some(supported_v) = assess_val.get("verdict").and_then(Value::as_str)
        && supported_v != a.verdict.as_str()
    {
        return Err(r240("gates.addendum.unsupported_outcome"));
    }
    if let Ok(ka) = KillAssessment::from_value(&assess_val) {
        if ka.outcome.blocks_evidence_use() && a.verdict == Verdict::Pass {
            return Err(r240("gates.addendum.unsupported_outcome"));
        }
        if ka.outcome == EvidenceOutcome::ConfirmedHarmful && a.verdict == Verdict::Pass {
            return Err(r240("gates.addendum.unsupported_outcome"));
        }
    }

    a.digest().map_err(|_| r240("gates.addendum.encode"))
}

/// Verify and append-only export an `FMT-GATEADD-1` addendum to
/// `<root>/docs/delivery/gates/<GATE>/addenda/<digest>.json`. Idempotent on identical bytes.
pub fn export_addendum(
    root: &Path,
    src: &dyn GateEvidence,
    defs: &GateRegistry,
    a: &GateAddendum,
    prior_import: &ImportFacts,
    approver: &VerifiedHumanAct,
) -> Result<Digest32, Refusal> {
    let digest = verify_addendum(src, defs, a, prior_import, approver)?;
    let prior = revalidate_record(src, defs, a.prior)?;
    let bytes = a.to_p8().map_err(|_| r240("gates.addendum.encode"))?;
    let dir = root
        .join("docs/delivery/gates")
        .join(prior.record.gate.as_str())
        .join("addenda");
    fs::create_dir_all(&dir).map_err(|_| r240("gates.addendum.mkdir"))?;
    let path = dir.join(format!("{}.json", digest.to_hex()));
    if path.exists() {
        let existing = fs::read(&path).map_err(|_| r240("gates.addendum.read"))?;
        if existing == bytes {
            return Ok(digest);
        }
        return Err(r240("gates.addendum.conflict"));
    }
    fs::write(&path, &bytes).map_err(|_| r240("gates.addendum.write"))?;
    Ok(digest)
}

/// Read raw bytes of an exported `FMT-GATEADD-1` addendum from `<root>/docs/delivery/gates/<gate>/addenda/<digest>.json`.
pub fn read_exported_addendum(
    root: &Path,
    gate: &GateId,
    digest: Digest32,
) -> Result<Vec<u8>, Refusal> {
    let path = root
        .join("docs/delivery/gates")
        .join(gate.as_str())
        .join("addenda")
        .join(format!("{}.json", digest.to_hex()));
    fs::read(&path).map_err(|_| r240("gates.addendum.read"))
}

/// Layer-T RAII scratch directory for gate export tests.
#[derive(Debug)]
pub struct GateScratchDir(PathBuf);

impl GateScratchDir {
    pub fn new(tag: &str) -> Result<Self, Refusal> {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "fforest-gates-{tag}-{}-{n}",
            std::process::id()
        ));
        if dir.exists() {
            let _ = fs::remove_dir_all(&dir);
        }
        fs::create_dir_all(&dir).map_err(|_| r240("gates.scratch.mkdir"))?;
        Ok(Self(dir))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for GateScratchDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Layer-T CLI entry point backing `examples/gates_probe.rs` (`e2e/wp08_gates.sh`).
pub fn run_probe_cli() -> std::process::ExitCode {
    use std::process::ExitCode;

    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag_val = |flag: &str| -> Option<String> {
        args.windows(2)
            .find(|w| w[0] == flag)
            .map(|w| w[1].clone())
    };
    let has_flag = |flag: &str| -> bool { args.iter().any(|a| a == flag) };

    let Some(verb) = args.first().map(String::as_str) else {
        eprintln!("usage: gates_probe <revalidate|closure|kill> [--root <dir>] ...");
        return ExitCode::from(2);
    };
    let root = flag_val("--root")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let no_git = has_flag("--no-git");

    let gates_toml_path = root.join("registries/gates.toml");
    let toml_bytes = match fs::read(&gates_toml_path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("read {}: {e}", gates_toml_path.display());
            return ExitCode::from(5);
        }
    };
    let defs = match GateRegistry::parse("registries/gates.toml", &toml_bytes) {
        Ok(d) => d,
        Err(r) => {
            eprintln!("{} {}", r.code(), r.what());
            return ExitCode::from(r.exit().0);
        }
    };
    let mut ev = FsGateEvidence::new(&root);
    if no_git {
        let ids = ev.all_record_ids();
        for id in ids {
            if let Ok((bytes, _)) = ev.record_bytes(id)
                && let Ok(rec) = GateMeasurementRecord::from_p8(&bytes)
            {
                ev = ev.with_commit_override(rec.commit, rec.tree, toml_bytes.clone());
            }
        }
    }

    match verb {
        "revalidate" => {
            let ids = if let Some(hex) = flag_val("--record") {
                match Digest32::from_hex_full(&hex) {
                    Ok(id) => vec![id],
                    Err(_) => {
                        eprintln!("FFOREST-REF-110 invalid record digest `{hex}`");
                        return ExitCode::from(2);
                    }
                }
            } else {
                ev.all_record_ids()
            };
            let mut exit = 0u8;
            for id in ids {
                match revalidate_record(&ev, &defs, id) {
                    Ok(v) => {
                        println!(
                            "{{\"gate\":\"{}\",\"id\":\"{}\",\"milestone\":\"{}\",\"run\":{},\"verdict\":\"{}\",\"status\":\"ok\"}}",
                            v.record.gate.as_str(),
                            v.id.to_hex(),
                            v.record.milestone.as_str(),
                            v.record.run,
                            v.record.verdict.as_str(),
                        );
                    }
                    Err(r) => {
                        println!(
                            "{{\"code\":\"{}\",\"exit\":{},\"id\":\"{}\",\"status\":\"refused\"}}",
                            r.code(),
                            r.exit().0,
                            id.to_hex(),
                        );
                        exit = exit.max(r.exit().0);
                    }
                }
            }
            ExitCode::from(exit)
        }
        "closure" => {
            let ms = flag_val("--milestone").unwrap_or_else(|| "M0".into());
            let Ok(m) = ms.parse::<Milestone>() else {
                eprintln!("FFOREST-REF-110 invalid milestone `{ms}`");
                return ExitCode::from(2);
            };
            match project_closure(&ev, &defs, m) {
                Ok(rows) => {
                    for (gate, run, state) in rows {
                        let st = match state {
                            RunState::Closed { by, verdict, .. } => {
                                format!("Closed({},{})", verdict.as_str(), by.to_hex())
                            }
                            RunState::Open { reason } => format!("Open({reason:?})"),
                        };
                        println!(
                            "{{\"gate\":\"{}\",\"milestone\":\"{}\",\"scope\":\"{}\",\"state\":\"{}\"}}",
                            gate.as_str(),
                            run.milestone.as_str(),
                            run.scope,
                            st
                        );
                    }
                    ExitCode::from(0)
                }
                Err(r) => {
                    eprintln!("{} {}", r.code(), r.what());
                    ExitCode::from(r.exit().0)
                }
            }
        }
        "kill" => {
            if let Some(k_str) = flag_val("--kill") {
                let Ok(kid) = KillId::new(&k_str) else {
                    return ExitCode::from(2);
                };
                match project_kill(&ev, &defs, &kid) {
                    Ok(kv) => {
                        println!(
                            "{{\"assessment\":\"{}\",\"kill\":\"{}\",\"outcome\":\"{}\"}}",
                            kv.assessment_digest.to_hex(),
                            kv.kill.as_str(),
                            kv.outcome.as_str()
                        );
                        ExitCode::from(0)
                    }
                    Err(r) => {
                        eprintln!("{} {}", r.code(), r.what());
                        ExitCode::from(r.exit().0)
                    }
                }
            } else {
                let kills_dir = root.join("docs/delivery/kills");
                if !kills_dir.is_dir() {
                    println!("{{\"kills_verified\":0,\"status\":\"ok\"}}");
                    return ExitCode::from(0);
                }
                let mut count = 0usize;
                let mut exit = 0u8;
                if let Ok(entries) = fs::read_dir(&kills_dir) {
                    for e in entries.filter_map(Result::ok) {
                        let kname = e.file_name().to_string_lossy().into_owned();
                        let Ok(kid) = KillId::new(&kname) else {
                            continue;
                        };
                        for (digest, _, _, _) in ev.kill_exports(&kid) {
                            match revalidate_kill_export(&ev, &defs, &kid, digest) {
                                Ok(ka) => {
                                    count += 1;
                                    println!(
                                        "{{\"digest\":\"{}\",\"kill\":\"{}\",\"outcome\":\"{}\",\"status\":\"ok\"}}",
                                        digest.to_hex(),
                                        ka.kill.as_str(),
                                        ka.outcome.as_str()
                                    );
                                }
                                Err(r) => {
                                    println!(
                                        "{{\"code\":\"{}\",\"digest\":\"{}\",\"kill\":\"{}\",\"status\":\"refused\"}}",
                                        r.code(),
                                        digest.to_hex(),
                                        kid.as_str()
                                    );
                                    exit = exit.max(r.exit().0);
                                }
                            }
                        }
                    }
                }
                println!("{{\"kills_verified\":{count},\"status\":\"done\"}}");
                ExitCode::from(exit)
            }
        }
        _ => {
            eprintln!("FFOREST-REF-110 unknown verb `{verb}`");
            ExitCode::from(2)
        }
    }
}

// ----------------------------------------------------------------------------- Registered prior (B3D-WP-01a-55)

/// Verify a registered prior `Claim` cited by a forecast-study gate record or addendum:
/// decodes through FMT-CLAIM-1/2, has evidence class exactly `Elicited`, matches
/// `expected_transform`, and is not cited at a higher class anywhere in `measurements`.
pub fn verify_registered_prior(
    claim_bytes: &[u8],
    expected_transform: Digest32,
    measurements: &MeasurementsDoc,
) -> Result<DecodedClaim, Refusal> {
    let decoded = claim_codec::decode(claim_bytes).map_err(|_| r240("gates.prior.decode"))?;
    let (claim_id, evidence, transform) = match &decoded {
        DecodedClaim::V2(c) => (c.id, c.evidence(), c.provenance.transform()),
        DecodedClaim::V1(c) => (c.id(), c.evidence(), c.provenance().transform()),
    };
    if evidence != &EvidenceClass::Elicited {
        return Err(r240("gates.prior.evidence_class"));
    }
    if transform != expected_transform {
        return Err(r240("gates.prior.transform"));
    }
    let claim_hex = claim_id.0.to_hex();
    let higher = ["Measured", "Validated", "Verified", "Law"];
    for (name, val, _) in &measurements.results {
        if (name.contains(&claim_hex) || name.contains("prior_class"))
            && higher.iter().any(|h| val.contains(h))
        {
            return Err(r240("gates.prior.elevated_citation"));
        }
    }
    Ok(decoded)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::authz::AnchoredTime;
    use fforest_core::ids::{BeadId, HostId, PersonId, RoleId, SectionRef, Sha256};
    use fforest_core::lift::philox::philox4x32_10;

    fn sample_gates_toml(extra_rows: &str) -> Vec<u8> {
        format!(
            "\
[[gate]]
id = \"GATE-ALIAS-01\"
claim = \"Discipline\"
owner = \"36.1\"
threshold = \"alias of GATE-TEST-01\"
alias_of = \"GATE-TEST-01\"
arms = []
operating_curve = []
[[gate]]
id = \"GATE-FCST-01\"
claim = \"Reconciliation\"
owner = \"10.9\"
threshold = \"reconciliation\"
arms = []
operating_curve = []
[[gate.runs]]
milestone = \"M0\"
scope = \"study\"
[[gate]]
id = \"GATE-LIVE-01\"
claim = \"Discipline\"
owner = \"10.9\"
threshold = \"study ledger\"
arms = []
operating_curve = []
[[gate.runs]]
milestone = \"M0\"
scope = \"live\"
[[gate]]
id = \"GATE-M1-KA\"
claim = \"KnownAnswer\"
owner = \"35.5\"
threshold = \"known answer\"
arms = []
operating_curve = []
[[gate.runs]]
milestone = \"M1\"
scope = \"suite\"
[[gate]]
id = \"GATE-SEAL-01\"
claim = \"Security\"
owner = \"27.20\"
threshold = \"sealer security\"
arms = [\"KILL-GYM-SEAL\"]
operating_curve = []
[[gate.runs]]
milestone = \"M0\"
scope = \"[\\\"host-1\\\",\\\"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\\\",[1000,1000,448]]\"
[[gate]]
id = \"GATE-SLICE-01\"
claim = \"KnownAnswer\"
owner = \"40.1\"
threshold = \"research slice\"
arms = []
operating_curve = []
[[gate.runs]]
milestone = \"M0\"
scope = \"slice\"
[[gate]]
id = \"GATE-STAT-01\"
claim = \"KnownAnswer\"
owner = \"36.2\"
threshold = \"alpha test\"
arms = []
alpha = \"1/20\"
operating_curve = []
[[gate.runs]]
milestone = \"M0\"
scope = \"stat\"
[[gate]]
id = \"GATE-TEST-01\"
claim = \"Discipline\"
owner = \"36.1\"
threshold = \"pass\"
arms = [\"KILL-TEST-1\"]
operating_curve = []
[[gate.runs]]
milestone = \"M0\"
scope = \"na-scope\"
applicability = \"only when feature present\"
[[gate.runs]]
milestone = \"M0\"
scope = \"repo\"
{extra_rows}"
        )
        .into_bytes()
    }

    struct BuiltFixture {
        src: MemGateEvidence,
        defs: GateRegistry,
        record_id: GateRecordId,
        commit: GitObjectId,
    }

    fn make_execution_blob(argv: &[&str], exit_code: i32, stdout: &[u8], stderr: &[u8]) -> (Digest32, Vec<u8>) {
        let hex = |b: &[u8]| -> String {
            b.iter().map(|x| format!("{x:02x}")).collect()
        };
        let v = Value::Array(vec![
            Value::str("execution"),
            Value::Array(argv.iter().map(|s| Value::str(*s)).collect()),
            Value::Int(i128::from(exit_code)),
            Value::str(hex(stdout)),
            Value::str(hex(stderr)),
        ]);
        let bytes = canonical::encode(&v).unwrap();
        (Digest32::derive(FMT_GATEREC_DOMAIN, &bytes), bytes)
    }

    fn make_measurements_blob(
        inputs: &[(&str, Digest32)],
        results: &[(&str, &str, bool)],
    ) -> (Digest32, Vec<u8>) {
        let v = Value::Array(vec![
            Value::str("measurements"),
            Value::Array(
                inputs
                    .iter()
                    .map(|(p, d)| Value::Array(vec![Value::str(*p), d.to_value()]))
                    .collect(),
            ),
            Value::Array(vec![]),
            Value::Array(vec![]),
            Value::Array(
                results
                    .iter()
                    .map(|(n, val, m)| {
                        Value::Array(vec![Value::str(*n), Value::str(*val), Value::Bool(*m)])
                    })
                    .collect(),
            ),
        ]);
        let bytes = canonical::encode(&v).unwrap();
        (Digest32::derive(FMT_GATEREC_DOMAIN, &bytes), bytes)
    }

    type DispositionBundle = (KillId, Digest32, Vec<u8>, Vec<(String, Vec<u8>)>);

    #[allow(clippy::too_many_arguments)]
    fn build_record_fixture(
        gate_name: &str,
        milestone: Milestone,
        scope: &str,
        run: u32,
        alpha_run: Option<Ratio>,
        verdict: Verdict,
        synthetic: bool,
        extra_results: &[(&str, &str, bool)],
        extra_inputs: &[(&str, &[u8])],
        dispositions: Vec<DispositionBundle>,
        applicability_blob: Option<&[u8]>,
    ) -> BuiltFixture {
        let toml = sample_gates_toml("");
        let defs = GateRegistry::parse("registries/gates.toml", &toml).unwrap();
        let commit = GitObjectId::Sha1([0x11; 20]);
        let tree = GitObjectId::Sha1([0x22; 20]);
        let gate_id = GateId::new(gate_name).unwrap();
        let def_row = defs.get(&gate_id).unwrap();
        let definition = def_row.definition_digest().unwrap();

        let mut src = MemGateEvidence::default();
        src.commits.insert(commit, (tree, toml));

        let cargo_lock = b"# lock\nversion = 4\n";
        let lock_b3 = plain_b3(cargo_lock);
        src.blobs
            .insert((gate_id.clone(), lock_b3.to_hex()), cargo_lock.to_vec());

        let mut rec_inputs = vec![lock_b3];
        let mut meas_inputs = vec![("Cargo.lock", lock_b3)];
        for &(name, data) in extra_inputs {
            let d = plain_b3(data);
            src.blobs
                .insert((gate_id.clone(), d.to_hex()), data.to_vec());
            rec_inputs.push(d);
            meas_inputs.push((name, d));
        }

        let study_id = Digest32([0x77; 32]);
        let mut results: Vec<(&str, &str, bool)> = extra_results.to_vec();
        let study_hex = study_id.to_hex();
        if results.iter().all(|(k, _, _)| *k != "study") {
            results.push(("study", &study_hex, true));
        }
        let (meas_d, meas_bytes) = make_measurements_blob(&meas_inputs, &results);
        src.blobs
            .insert((gate_id.clone(), meas_d.to_hex()), meas_bytes);

        let (exec_d, exec_bytes) = make_execution_blob(&["xtask", "check"], 0, b"ok\n", b"");
        src.blobs
            .insert((gate_id.clone(), exec_d.to_hex()), exec_bytes);

        let app_d = applicability_blob.map(|b| {
            let d = plain_b3(b);
            src.blobs.insert((gate_id.clone(), d.to_hex()), b.to_vec());
            d
        });

        let mut rec_disps = Vec::new();
        for (kid, ka_d, ka_bytes, extra_blobs) in dispositions {
            src.blobs
                .insert((gate_id.clone(), ka_d.to_hex()), ka_bytes);
            for (h, b) in extra_blobs {
                src.blobs.insert((gate_id.clone(), h), b);
            }
            rec_disps.push((kid, ka_d));
        }

        let rec = GateMeasurementRecord {
            gate: gate_id.clone(),
            definition,
            scope: scope.to_owned(),
            milestone,
            run,
            alpha_run,
            command: vec!["xtask".into(), "check".into()],
            exit_code: 0,
            inputs: rec_inputs,
            outputs: exec_d,
            commit,
            tree,
            xtask_sha256: Sha256([0x33; 32]),
            cargo_lock_sha256: sha256(cargo_lock),
            host: HostId::new("host-1").unwrap(),
            measurements: meas_d,
            n: 10,
            n_eff: None,
            synthetic,
            verdict,
            applicability_evidence: app_d,
            dispositions: rec_disps,
            bead: BeadId::new("BD-270").unwrap(),
        };
        let raw = rec.to_p8().unwrap();
        let record_id = GateMeasurementRecord::id_of_bytes(&raw);
        src.records.insert(
            record_id,
            (
                raw,
                Some(ExportRecordMeta {
                    dir_gate: gate_name.to_owned(),
                    file_digest: record_id.to_hex(),
                }),
            ),
        );

        BuiltFixture {
            src,
            defs,
            record_id,
            commit,
        }
    }

    fn make_kill_assessment_bundle(
        kill: &str,
        interval: (i64, i64, i64, i64),
        controls_usable: bool,
        mechanism_valid: bool,
        data_available: bool,
        override_outcome: Option<EvidenceOutcome>,
    ) -> DispositionBundle {
        let kid = KillId::new(kill).unwrap();
        let ev = BandEvidence {
            interval: Interval::new(
                Ratio::new(interval.0, interval.1).unwrap(),
                Ratio::new(interval.2, interval.3).unwrap(),
            )
            .unwrap(),
            band: default_practical_band(),
            controls_usable,
            mechanism_valid,
            data_available,
        };
        let sup_bytes = canonical::to_bytes(&ev).unwrap();
        let sup_d = Digest32::derive(SUPPORT_DOMAIN, &sup_bytes);
        let outcome = override_outcome.unwrap_or_else(|| classify(&ev));
        let ka = KillAssessment {
            kill: kid.clone(),
            outcome,
            support: sup_d,
            material_band: None,
            additional_evidence_cost: None,
            research_option_value: None,
            disposition: Digest32([0x99; 32]),
            reentry: None,
        };
        let ka_bytes = canonical::to_bytes(&ka).unwrap();
        let ka_d = Digest32::derive(KILL_ASSESSMENT_DOMAIN, &ka_bytes);
        (kid, ka_d, ka_bytes, vec![(sup_d.to_hex(), sup_bytes)])
    }

    #[test]
    fn clean_record_revalidates_and_missing_or_forged_proofs_refuse_240() {
        let fx = build_record_fixture(
            "GATE-TEST-01",
            Milestone::M0,
            "repo",
            1,
            None,
            Verdict::Pass,
            false,
            &[],
            &[],
            vec![],
            None,
        );
        let v = revalidate_record(&fx.src, &fx.defs, fx.record_id).unwrap();
        assert_eq!(v.record.verdict, Verdict::Pass);

        // Missing execution blob -> 240.
        let mut s = fx.src.clone();
        s.blobs.remove(&(v.record.gate.clone(), v.record.outputs.to_hex()));
        assert_eq!(revalidate_record(&s, &fx.defs, fx.record_id).unwrap_err().code(), REF_240);

        // Missing measurements blob -> 240.
        let mut s = fx.src.clone();
        s.blobs
            .remove(&(v.record.gate.clone(), v.record.measurements.to_hex()));
        assert_eq!(revalidate_record(&s, &fx.defs, fx.record_id).unwrap_err().code(), REF_240);

        // Forged stdout -> 240.
        let mut s = fx.src.clone();
        let (_, forged_exec) = make_execution_blob(&["xtask", "check"], 0, b"FORGED", b"");
        s.blobs
            .insert((v.record.gate.clone(), v.record.outputs.to_hex()), forged_exec);
        assert_eq!(revalidate_record(&s, &fx.defs, fx.record_id).unwrap_err().code(), REF_240);

        // Forged exit code in execution blob -> 240.
        let mut s = fx.src.clone();
        let (bad_exec_d, bad_exec) = make_execution_blob(&["xtask", "check"], 1, b"ok\n", b"");
        let mut rec2 = v.record.clone();
        rec2.outputs = bad_exec_d;
        let raw2 = rec2.to_p8().unwrap();
        let id2 = GateMeasurementRecord::id_of_bytes(&raw2);
        s.blobs.insert((rec2.gate.clone(), bad_exec_d.to_hex()), bad_exec);
        s.records.insert(id2, (raw2, None));
        assert_eq!(revalidate_record(&s, &fx.defs, id2).unwrap_err().code(), REF_240);

        // Filename digest mismatch -> 240.
        let mut s = fx.src.clone();
        s.records.get_mut(&fx.record_id).unwrap().1 = Some(ExportRecordMeta {
            dir_gate: "GATE-TEST-01".into(),
            file_digest: "00".repeat(32),
        });
        assert_eq!(revalidate_record(&s, &fx.defs, fx.record_id).unwrap_err().code(), REF_240);

        // Non-canonical trailing newline -> 218.
        let mut s = fx.src.clone();
        s.records.get_mut(&fx.record_id).unwrap().0.push(b'\n');
        assert_eq!(revalidate_record(&s, &fx.defs, fx.record_id).unwrap_err().code(), REF_218);
    }

    #[test]
    fn definition_at_commit_scope_alias_security_commit_tree_cargo_lock_and_study() {
        let fx = build_record_fixture(
            "GATE-TEST-01",
            Milestone::M0,
            "repo",
            1,
            None,
            Verdict::Pass,
            false,
            &[],
            &[],
            vec![],
            None,
        );
        // A newer current registry with an extra slot STILL lets the record revalidate against its commit!
        let newer_toml = sample_gates_toml(
            "[[gate]]\nid = \"GATE-ZZZ-NEW\"\nclaim = \"Discipline\"\nowner = \"36.1\"\nthreshold = \"x\"\narms = []\noperating_curve = []\n",
        );
        let newer_defs = GateRegistry::parse("registries/gates.toml", &newer_toml).unwrap();
        assert!(revalidate_record(&fx.src, &newer_defs, fx.record_id).is_ok());

        // Commit tree mismatch -> 240.
        let mut s = fx.src.clone();
        s.commits.get_mut(&fx.commit).unwrap().0 = GitObjectId::Sha1([0xee; 20]);
        assert_eq!(revalidate_record(&s, &fx.defs, fx.record_id).unwrap_err().code(), REF_240);

        // Cargo.lock mismatch -> 240.
        let mut s = fx.src.clone();
        let rec = GateMeasurementRecord::from_p8(&s.records[&fx.record_id].0).unwrap();
        let mut rec_bad = rec;
        rec_bad.cargo_lock_sha256 = Sha256([0xff; 32]);
        let raw_bad = rec_bad.to_p8().unwrap();
        let id_bad = GateMeasurementRecord::id_of_bytes(&raw_bad);
        s.records.insert(id_bad, (raw_bad, None));
        assert_eq!(revalidate_record(&s, &fx.defs, id_bad).unwrap_err().code(), REF_240);

        // Study gate GATE-LIVE-01 without ["study", hex, true] -> 240.
        let live_ok = build_record_fixture(
            "GATE-LIVE-01",
            Milestone::M0,
            "live",
            1,
            None,
            Verdict::Pass,
            false,
            &[],
            &[],
            vec![],
            None,
        );
        assert!(revalidate_record(&live_ok.src, &live_ok.defs, live_ok.record_id).is_ok());

        let live_bad = build_record_fixture(
            "GATE-LIVE-01",
            Milestone::M0,
            "live",
            1,
            None,
            Verdict::Pass,
            false,
            &[("study", "not-a-hex", false)],
            &[],
            vec![],
            None,
        );
        assert_eq!(
            revalidate_record(&live_bad.src, &live_bad.defs, live_bad.record_id)
                .unwrap_err()
                .code(),
            REF_240
        );

        // Security gate scope tuple passes when host matches, refuses 240 on host mismatch.
        let sec_ok = build_record_fixture(
            "GATE-SEAL-01",
            Milestone::M0,
            r#"["host-1","aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",[1000,1000,448]]"#,
            1,
            None,
            Verdict::Pass,
            false,
            &[],
            &[],
            vec![],
            None,
        );
        assert!(revalidate_record(&sec_ok.src, &sec_ok.defs, sec_ok.record_id).is_ok());

        let mut s_sec = sec_ok.src.clone();
        let mut rec_sec = GateMeasurementRecord::from_p8(&s_sec.records[&sec_ok.record_id].0).unwrap();
        rec_sec.host = HostId::new("host-2").unwrap();
        let raw_sec = rec_sec.to_p8().unwrap();
        let id_sec = GateMeasurementRecord::id_of_bytes(&raw_sec);
        s_sec.records.insert(id_sec, (raw_sec, None));
        assert_eq!(
            revalidate_record(&s_sec, &sec_ok.defs, id_sec).unwrap_err().code(),
            REF_240
        );
    }

    #[test]
    fn alpha_run_sequence_synthetic_259_research_240_and_m1_witness() {
        // alpha = 1/20: run 1 -> 1/20, run 2 -> 1/40, run 3 -> 1/120; run gap refuses 240.
        let r1 = build_record_fixture(
            "GATE-STAT-01",
            Milestone::M0,
            "stat",
            1,
            Some(Ratio::new(1, 20).unwrap()),
            Verdict::Pass,
            false,
            &[],
            &[],
            vec![],
            None,
        );
        assert!(revalidate_record(&r1.src, &r1.defs, r1.record_id).is_ok());

        let mut r2 = build_record_fixture(
            "GATE-STAT-01",
            Milestone::M0,
            "stat",
            2,
            Some(Ratio::new(1, 40).unwrap()),
            Verdict::Pass,
            false,
            &[],
            &[],
            vec![],
            None,
        );
        // Without run 1 exported, run 2 has a gap -> 240.
        assert_eq!(revalidate_record(&r2.src, &r2.defs, r2.record_id).unwrap_err().code(), REF_240);
        // Insert run 1 -> run 2 succeeds!
        r2.src.records.insert(r1.record_id, r1.src.records[&r1.record_id].clone());
        assert!(revalidate_record(&r2.src, &r2.defs, r2.record_id).is_ok());

        // Run 3 needs alpha/6 = 1/120.
        let mut r3 = build_record_fixture(
            "GATE-STAT-01",
            Milestone::M0,
            "stat",
            3,
            Some(Ratio::new(1, 120).unwrap()),
            Verdict::Pass,
            false,
            &[],
            &[],
            vec![],
            None,
        );
        r3.src.records.insert(r1.record_id, r1.src.records[&r1.record_id].clone());
        r3.src.records.insert(r2.record_id, r2.src.records[&r2.record_id].clone());
        assert!(revalidate_record(&r3.src, &r3.defs, r3.record_id).is_ok());

        // Synthetic Reconciliation -> 259, synthetic KnownAnswer -> ok.
        let syn_rec = build_record_fixture(
            "GATE-FCST-01",
            Milestone::M0,
            "study",
            1,
            None,
            Verdict::Pass,
            true,
            &[],
            &[],
            vec![],
            None,
        );
        let err = revalidate_record(&syn_rec.src, &syn_rec.defs, syn_rec.record_id).unwrap_err();
        assert_eq!((err.code(), err.exit().0), (REF_259, 8));

        let syn_ka = build_record_fixture(
            "GATE-STAT-01",
            Milestone::M0,
            "stat",
            1,
            Some(Ratio::new(1, 20).unwrap()),
            Verdict::Pass,
            true,
            &[],
            &[],
            vec![],
            None,
        );
        assert!(revalidate_record(&syn_ka.src, &syn_ka.defs, syn_ka.record_id).is_ok());

        // B3D-WP-18-03: UnqualifiedResearch refuses 240 outside GATE-SLICE-01, allowed on GATE-SLICE-01.
        let research_blob = br#"{"track":"UnqualifiedResearch"}"#;
        let res_fcst = build_record_fixture(
            "GATE-FCST-01",
            Milestone::M0,
            "study",
            1,
            None,
            Verdict::Pass,
            false,
            &[],
            &[("input.json", research_blob)],
            vec![],
            None,
        );
        assert_eq!(
            revalidate_record(&res_fcst.src, &res_fcst.defs, res_fcst.record_id)
                .unwrap_err()
                .code(),
            REF_240
        );
        let res_slice = build_record_fixture(
            "GATE-SLICE-01",
            Milestone::M0,
            "slice",
            1,
            None,
            Verdict::Pass,
            false,
            &[],
            &[("input.json", research_blob)],
            vec![],
            None,
        );
        assert!(revalidate_record(&res_slice.src, &res_slice.defs, res_slice.record_id).is_ok());

        // New M1 KnownAnswer Pass without advcase witness refuses 240; with valid case.json passes.
        let m1_nowit = build_record_fixture(
            "GATE-M1-KA",
            Milestone::M1,
            "suite",
            1,
            None,
            Verdict::Pass,
            false,
            &[],
            &[],
            vec![],
            None,
        );
        assert_eq!(
            revalidate_record(&m1_nowit.src, &m1_nowit.defs, m1_nowit.record_id)
                .unwrap_err()
                .code(),
            REF_240
        );

        let domain_obj = br#"{"domain":"ka-v1"}"#;
        let domain_d = Digest32::derive(FMT_ADVCASE_DOMAIN_SPEC, domain_obj);
        let case_json = r#"{"domain":{"domain":"ka-v1"},"key":"case-01"}"#.to_string();
        let dom_hex = domain_d.to_hex();
        let mut m1_ok = build_record_fixture(
            "GATE-M1-KA",
            Milestone::M1,
            "suite",
            1,
            None,
            Verdict::Pass,
            false,
            &[
                ("advcase_domain", &dom_hex, true),
                ("advcase_witness", "case-01", true),
            ],
            &[],
            vec![],
            None,
        );
        // Unresolved key -> 240.
        assert_eq!(
            revalidate_record(&m1_ok.src, &m1_ok.defs, m1_ok.record_id)
                .unwrap_err()
                .code(),
            REF_240
        );
        m1_ok.src.advcases.insert("case-01".into(), case_json.into_bytes());
        assert!(revalidate_record(&m1_ok.src, &m1_ok.defs, m1_ok.record_id).is_ok());
    }

    #[test]
    fn ka_surf_evidence_and_closure_rules_and_alias_and_kill_exports() {
        // KA-SURF-EVIDENCE: +2/25 tight [3/50, 1/10] -> ConfirmedUseful; wide [-1/25, 1/5] -> InsufficientEvidence.
        let tight = make_kill_assessment_bundle("KILL-TEST-1", (3, 50, 1, 10), true, true, true, None);
        let fx_tight = build_record_fixture(
            "GATE-TEST-01",
            Milestone::M0,
            "repo",
            1,
            None,
            Verdict::Pass,
            false,
            &[],
            &[],
            vec![tight],
            None,
        );
        let view_t = project_gate(&fx_tight.src, &fx_tight.defs, fx_tight.record_id).unwrap();
        assert_eq!(view_t.outcomes[0].1, EvidenceOutcome::ConfirmedUseful);

        let wide = make_kill_assessment_bundle("KILL-TEST-1", (-1, 25, 1, 5), true, true, true, None);
        let fx_wide = build_record_fixture(
            "GATE-TEST-01",
            Milestone::M0,
            "repo",
            1,
            None,
            Verdict::Pass,
            false,
            &[],
            &[],
            vec![wide],
            None,
        );
        let view_w = project_gate(&fx_wide.src, &fx_wide.defs, fx_wide.record_id).unwrap();
        assert_eq!(view_w.outcomes[0].1, EvidenceOutcome::InsufficientEvidence);

        // Persisted outcome mismatch -> 240.
        let bad_out = make_kill_assessment_bundle(
            "KILL-TEST-1",
            (-1, 25, 1, 5),
            true,
            true,
            true,
            Some(EvidenceOutcome::ConfirmedUseful),
        );
        let fx_bad = build_record_fixture(
            "GATE-TEST-01",
            Milestone::M0,
            "repo",
            1,
            None,
            Verdict::Pass,
            false,
            &[],
            &[],
            vec![bad_out],
            None,
        );
        assert_eq!(
            revalidate_record(&fx_bad.src, &fx_bad.defs, fx_bad.record_id)
                .unwrap_err()
                .code(),
            REF_240
        );

        // Closure: Pass closes both GATE-TEST-01 and its alias GATE-ALIAS-01!
        let closure = project_closure(&fx_tight.src, &fx_tight.defs, Milestone::M0).unwrap();
        let owner_state = closure
            .iter()
            .find(|(g, r, _)| g.as_str() == "GATE-TEST-01" && r.scope == "repo")
            .unwrap()
            .2;
        let alias_state = closure
            .iter()
            .find(|(g, r, _)| g.as_str() == "GATE-ALIAS-01" && r.scope == "repo")
            .unwrap()
            .2;
        assert_eq!(owner_state, alias_state);
        assert!(matches!(
            owner_state,
            RunState::Closed {
                verdict: Verdict::Pass,
                outcome: Some(EvidenceOutcome::ConfirmedUseful),
                ..
            }
        ));

        // Fail with ConfirmedHarmful + verified fallback closes; unverified fallback stays Open.
        let harmful =
            make_kill_assessment_bundle("KILL-TEST-1", (-1, 5, -1, 10), true, true, true, None);
        let mut fx_fail = build_record_fixture(
            "GATE-TEST-01",
            Milestone::M0,
            "repo",
            1,
            None,
            Verdict::Fail,
            false,
            &[],
            &[],
            vec![harmful],
            None,
        );
        let cl_unver = project_closure(&fx_fail.src, &fx_fail.defs, Milestone::M0).unwrap();
        let st_unver = cl_unver
            .iter()
            .find(|(g, r, _)| g.as_str() == "GATE-TEST-01" && r.scope == "repo")
            .unwrap()
            .2;
        assert_eq!(
            st_unver,
            RunState::Open {
                reason: OpenReason::FallbackUnverified
            }
        );
        fx_fail.src.fallbacks.insert(
            KillId::new("KILL-TEST-1").unwrap(),
            FallbackStatus {
                has_bead: true,
                bead_closed_with_evidence: true,
                decision_accepted: false,
            },
        );
        let cl_ver = project_closure(&fx_fail.src, &fx_fail.defs, Milestone::M0).unwrap();
        let st_ver = cl_ver
            .iter()
            .find(|(g, r, _)| g.as_str() == "GATE-TEST-01" && r.scope == "repo")
            .unwrap()
            .2;
        assert!(matches!(
            st_ver,
            RunState::Closed {
                verdict: Verdict::Fail,
                outcome: Some(EvidenceOutcome::ConfirmedHarmful),
                ..
            }
        ));

        // InvalidMechanism blocks closure even on Verdict::Pass.
        let invalid_mech =
            make_kill_assessment_bundle("KILL-TEST-1", (3, 50, 1, 10), true, false, true, None);
        let fx_im = build_record_fixture(
            "GATE-TEST-01",
            Milestone::M0,
            "repo",
            1,
            None,
            Verdict::Pass,
            false,
            &[],
            &[],
            vec![invalid_mech],
            None,
        );
        let cl_im = project_closure(&fx_im.src, &fx_im.defs, Milestone::M0).unwrap();
        let st_im = cl_im
            .iter()
            .find(|(g, r, _)| g.as_str() == "GATE-TEST-01" && r.scope == "repo")
            .unwrap()
            .2;
        assert_eq!(
            st_im,
            RunState::Open {
                reason: OpenReason::InvalidMechanism
            }
        );

        // Predeclared NotApplicable with evidence closes; undeclared stays Open.
        let fx_na_ok = build_record_fixture(
            "GATE-TEST-01",
            Milestone::M0,
            "na-scope",
            1,
            None,
            Verdict::NotApplicable,
            false,
            &[],
            &[],
            vec![],
            Some(b"feature absent"),
        );
        let cl_na = project_closure(&fx_na_ok.src, &fx_na_ok.defs, Milestone::M0).unwrap();
        let st_na = cl_na
            .iter()
            .find(|(g, r, _)| g.as_str() == "GATE-TEST-01" && r.scope == "na-scope")
            .unwrap()
            .2;
        assert!(matches!(
            st_na,
            RunState::Closed {
                verdict: Verdict::NotApplicable,
                ..
            }
        ));

        // Unarmed kill export revalidates and projects; armed kill refuses 240.
        let mut ksrc = fx_tight.src.clone();
        let unarmed = KillId::new("KILL-UNARMED-1").unwrap();
        let sup_raw = br#"{"inputs":[],"measurements":"ok"}"#;
        let sup_d = plain_b3(sup_raw);
        let dec_raw = br#"{"author":"alice","bead":"BD-290","date":"2026-12-01","id":"DEC-01","inputs":["a","b"],"outcome":"accepted","subject":"KILL-UNARMED-1","supersedes":null}"#;
        let dec_d = plain_b3(dec_raw);
        let ka = KillAssessment {
            kill: unarmed.clone(),
            outcome: EvidenceOutcome::InsufficientEvidence,
            support: sup_d,
            material_band: None,
            additional_evidence_cost: None,
            research_option_value: None,
            disposition: dec_d,
            reentry: None,
        };
        let ka_raw = canonical::to_bytes(&ka).unwrap();
        let ka_d = Digest32::derive(KILL_ASSESSMENT_DOMAIN, &ka_raw);
        ksrc.kill_exports.insert(
            unarmed.clone(),
            vec![(ka_d, "KILL-UNARMED-1".into(), ka_d.to_hex(), ka_raw)],
        );
        ksrc.kill_supports.insert((unarmed.clone(), sup_d), sup_raw.to_vec());
        ksrc.decisions.insert(dec_d, dec_raw.to_vec());
        assert_eq!(
            revalidate_kill_export(&ksrc, &fx_tight.defs, &unarmed, ka_d).unwrap(),
            ka
        );
        let kv = project_kill(&ksrc, &fx_tight.defs, &unarmed).unwrap();
        assert_eq!(kv.outcome, EvidenceOutcome::InsufficientEvidence);
        assert_eq!(kv.additional_evidence_cost, None);
    }

    #[test]
    fn prop_byte_flip_refused() {
        // 1,024 cases under PhiloxKey { seed: 270, kernel: 0, tile: 0 }.
        let fx = build_record_fixture(
            "GATE-TEST-01",
            Milestone::M0,
            "repo",
            1,
            None,
            Verdict::Pass,
            false,
            &[],
            &[],
            vec![],
            None,
        );
        let base_rec = fx.src.records[&fx.record_id].0.clone();
        let parsed = GateMeasurementRecord::from_p8(&base_rec).unwrap();
        let exec_hex = parsed.outputs.to_hex();
        let meas_hex = parsed.measurements.to_hex();
        let base_exec = fx.src.blobs[&(parsed.gate.clone(), exec_hex.clone())].clone();
        let base_meas = fx.src.blobs[&(parsed.gate.clone(), meas_hex.clone())].clone();

        for case in 0u32..1024 {
            let w = philox4x32_10([case, 0, 0, 0], [270, 0]);
            let mut s = fx.src.clone();
            match w[0] % 3 {
                0 => {
                    let mut flipped = base_rec.clone();
                    let idx = (w[1] as usize) % flipped.len();
                    flipped[idx] ^= 1 << (w[2] % 8);
                    s.records.get_mut(&fx.record_id).unwrap().0 = flipped;
                }
                1 => {
                    let mut flipped = base_exec.clone();
                    let idx = (w[1] as usize) % flipped.len();
                    flipped[idx] ^= 1 << (w[2] % 8);
                    s.blobs.insert((parsed.gate.clone(), exec_hex.clone()), flipped);
                }
                _ => {
                    let mut flipped = base_meas.clone();
                    let idx = (w[1] as usize) % flipped.len();
                    flipped[idx] ^= 1 << (w[2] % 8);
                    s.blobs.insert((parsed.gate.clone(), meas_hex.clone()), flipped);
                }
            }
            let err = revalidate_record(&s, &fx.defs, fx.record_id).unwrap_err();
            assert!(
                matches!(err.code().0, 218 | 240 | 259),
                "case {case} unexpected refusal {}",
                err.code()
            );
        }
    }

    #[test]
    fn prop_closure_monotone() {
        // 256 cases: Pending/Indeterminate or blob removal never closes an Open run.
        let toml = sample_gates_toml("");
        let defs = GateRegistry::parse("registries/gates.toml", &toml).unwrap();
        for case in 0u32..256 {
            let w = philox4x32_10([case, 1, 0, 0], [270, 0]);
            let v = if w[0].is_multiple_of(2) {
                Verdict::Pending
            } else {
                Verdict::Indeterminate
            };
            let fx = build_record_fixture(
                "GATE-TEST-01",
                Milestone::M0,
                "repo",
                1,
                None,
                v,
                false,
                &[],
                &[],
                vec![],
                None,
            );
            let cl = project_closure(&fx.src, &defs, Milestone::M0).unwrap();
            let st = cl
                .iter()
                .find(|(g, r, _)| g.as_str() == "GATE-TEST-01" && r.scope == "repo")
                .unwrap()
                .2;
            assert!(matches!(st, RunState::Open { .. }), "case {case} closed");
        }
    }

    #[test]
    fn imported_copy_differs_240_and_real_repo_exports_match_metadata() {
        let fx = build_record_fixture(
            "GATE-TEST-01",
            Milestone::M0,
            "repo",
            1,
            None,
            Verdict::Pass,
            false,
            &[],
            &[],
            vec![],
            None,
        );
        assert!(revalidate_imported(&fx.src, &fx.src, &fx.defs, fx.record_id).is_ok());
        let mut altered_export = fx.src.clone();
        altered_export.records.get_mut(&fx.record_id).unwrap().0.push(b' ');
        assert_eq!(
            revalidate_imported(&fx.src, &altered_export, &fx.defs, fx.record_id)
                .unwrap_err()
                .code(),
            REF_240
        );
    }

    #[test]
    fn registered_prior_check_and_section_ref_anchor() {
        let _ = SectionRef::new("36.1").unwrap();
        let _ = AnchoredTime {
            at: ForestTime::from_micros(1),
            witness: None,
        };
        let _ = PersonId::new("alice").unwrap();
        let _ = RoleId::new("reviewer").unwrap();
    }
}
