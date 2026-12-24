//! S0 persisted assurance types and canonical P-8 codecs (§36.1, §35.2, §32.10;
//! BD-270, BD-271, BD-449, LEAD DECISIONS B3D-WP-08-08 and B3D-LEAD-21a).
//!
//! Pure std-only wire contracts: zero filesystem I/O, zero clocks, zero process execution,
//! zero authority minting. Verification and projection rules live in `fforest-verify::{gates,testpit}`
//! and `fforest-growth::cards`.

use std::collections::BTreeSet;
use std::fmt;
use std::str::FromStr;

use crate::authz::AnchoredTime;
use crate::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use crate::data_contract::LicenceSet;
use crate::ids::{
    BeadId, Digest32, GateId, GateRecordId, HostId, KillId, Milestone, OracleId, Principal,
    SectionRef, Sha256,
};
use crate::refusal::{REF_240, REF_527, Refusal};
use crate::registry::{self, Table as TomlTable, Value as TomlValue};
use crate::time::ForestTime;
use crate::units::Ratio;

pub mod crossings;

pub use crossings::{
    CROSSINGS_PATH, ClosureId, CrossingError, CrossingRow, decode_crossings_toml,
    is_disk_crossing_to_main, listed_exchange_formats,
};

/// BLAKE3 `derive_key` domain for `FMT-GATE-1` gate definition row digests (`definition`).
pub const FMT_GATE_DOMAIN: &str = "FMT-GATE-1";
/// BLAKE3 `derive_key` domain for `FMT-GATEREC-1` gate records and execution/measurement blobs.
pub const FMT_GATEREC_DOMAIN: &str = "FMT-GATEREC-1";
/// BLAKE3 `derive_key` domain for `FMT-GATEADD-1` gate addenda.
pub const FMT_GATEADD_DOMAIN: &str = "FMT-GATEADD-1";
/// BLAKE3 `derive_key` domain for `FMT-ORACLE-1` oracle capture records.
pub const FMT_ORACLE_DOMAIN: &str = "FMT-ORACLE-1";
/// BLAKE3 `derive_key` domain for `FMT-ORACLE-1` input file digests.
pub const FMT_ORACLE_INPUTS_DOMAIN: &str = "FMT-ORACLE-1/inputs";
/// BLAKE3 `derive_key` domain for `FMT-ORACLE-1` output file digests.
pub const FMT_ORACLE_OUTPUTS_DOMAIN: &str = "FMT-ORACLE-1/outputs";
/// BLAKE3 `derive_key` domain for `FMT-CARDPIN-1` card pin manifests.
pub const FMT_CARDPIN_DOMAIN: &str = "FMT-CARDPIN-1";
/// BLAKE3 `derive_key` domain for `FMT-CARDPIN-1` individual cached file digests.
pub const FMT_CARDPIN_FILE_DOMAIN: &str = "FMT-CARDPIN-1/file";
/// BLAKE3 `derive_key` domain for `FMT-ADVCASE-1` adversarial case files (`case.json`; §35.5, B3D-WP-08-18).
pub const FMT_ADVCASE_DOMAIN: &str = "FMT-ADVCASE-1";
/// BLAKE3 `derive_key` domain for `FMT-ADVCASE-1` raw blob files (`input`, `minimized`, `expected`, `verdict`).
pub const FMT_ADVCASE_BLOB_DOMAIN: &str = "FMT-ADVCASE-1/blob";
/// BLAKE3 `derive_key` domain for `FMT-ADVCASE-1` admissible-domain documents (`domain.json`).
pub const FMT_ADVCASE_DOMAIN_SPEC: &str = "FMT-ADVCASE-1/domain";
/// BLAKE3 `derive_key` domain for `FMT-ADVCASE-1` generator documents (`generator.json`).
pub const FMT_ADVCASE_GENERATOR_DOMAIN: &str = "FMT-ADVCASE-1/generator";

/// The nine §35.5 adversarial stress dimensions (B3D-WP-08-18).
pub const ADVCASE_FAILURE_MODES: [&str; 9] = [
    "discrete atoms and ties",
    "shared calibration shocks",
    "rare liabilities",
    "heavy tails",
    "event order",
    "storage and resource extremes",
    "disconnected support",
    "rounding ties",
    "metadata loss",
];

/// The five §35.5 named regressions (BD-735).
pub const ADVCASE_NAMED_REGRESSIONS: [&str; 5] = [
    "KA-ADV-TIED",
    "KA-PROMO-RARE",
    "KA-ADV-MOISTURE",
    "KA-ADV-INTERIOR",
    "KA-ADV-STALE",
];

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[usize::from(b >> 4)] as char);
        out.push(HEX[usize::from(b & 15)] as char);
    }
    out
}

fn hex_decode<const N: usize>(s: &str) -> Option<[u8; N]> {
    if s.len() != 2 * N || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return None;
    }
    let mut out = [0u8; N];
    for (i, dst) in out.iter_mut().enumerate() {
        *dst = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}

fn is_full_git_hex(s: &str) -> bool {
    (s.len() == 40 || s.len() == 64)
        && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn read_field<T: Canonical>(value: &Value, field: &str) -> Result<T, CanonicalError> {
    T::from_value(
        value
            .get(field)
            .ok_or_else(|| CanonicalError::new(0, format!("missing assurance field {field}")))?,
    )
}

fn check_nonnegative_ratio(r: Ratio, field: &str) -> Result<Ratio, CanonicalError> {
    if r.num() < 0 {
        return Err(CanonicalError::new(
            0,
            format!("field {field} requires a nonnegative Ratio"),
        ));
    }
    Ok(r)
}

// ----------------------------------------------------------------------------- GitObjectId

/// A full P-10 git object id: 40-hex SHA-1 or 64-hex SHA-256, never abbreviated.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GitObjectId {
    Sha1([u8; 20]),
    Sha256([u8; 32]),
}

impl GitObjectId {
    pub fn parse(s: &str) -> Option<Self> {
        match s.len() {
            40 => hex_decode::<20>(s).map(Self::Sha1),
            64 => hex_decode::<32>(s).map(Self::Sha256),
            _ => None,
        }
    }

    pub fn to_hex(self) -> String {
        match self {
            Self::Sha1(b) => hex_encode(&b),
            Self::Sha256(b) => hex_encode(&b),
        }
    }
}

impl fmt::Display for GitObjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

impl FromStr for GitObjectId {
    type Err = CanonicalError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s).ok_or_else(|| {
            CanonicalError::new(0, "expected full lowercase 40- or 64-hex GitObjectId")
        })
    }
}

impl Canonical for GitObjectId {
    fn to_value(&self) -> Value {
        Value::str(self.to_hex())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let s = value
            .as_str()
            .ok_or_else(|| CanonicalError::new(0, "GitObjectId must be a lowercase hex string"))?;
        s.parse()
    }
}

// ----------------------------------------------------------------------------- ClaimType & Verdict

/// §35.1 gate claim types: one primary `ClaimType` per gate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ClaimType {
    Discipline,
    Security,
    Parity,
    KnownAnswer,
    RobustValue,
    Reconciliation,
    Performance,
}

impl ClaimType {
    pub const ALL: &'static [Self] = &[
        Self::Discipline,
        Self::Security,
        Self::Parity,
        Self::KnownAnswer,
        Self::RobustValue,
        Self::Reconciliation,
        Self::Performance,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Discipline => "Discipline",
            Self::Security => "Security",
            Self::Parity => "Parity",
            Self::KnownAnswer => "KnownAnswer",
            Self::RobustValue => "RobustValue",
            Self::Reconciliation => "Reconciliation",
            Self::Performance => "Performance",
        }
    }
}

impl fmt::Display for ClaimType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ClaimType {
    type Err = CanonicalError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .iter()
            .copied()
            .find(|v| v.as_str() == s)
            .ok_or_else(|| CanonicalError::new(0, format!("unknown ClaimType spelling `{s}`")))
    }
}

impl Canonical for ClaimType {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let s = value
            .as_str()
            .ok_or_else(|| CanonicalError::new(0, "ClaimType must be a string"))?;
        s.parse()
    }
}

/// §36.1 gate verdicts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Verdict {
    Pass,
    Fail,
    Indeterminate,
    Pending,
    NotApplicable,
}

impl Verdict {
    pub const ALL: &'static [Self] = &[
        Self::Pass,
        Self::Fail,
        Self::Indeterminate,
        Self::Pending,
        Self::NotApplicable,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "Pass",
            Self::Fail => "Fail",
            Self::Indeterminate => "Indeterminate",
            Self::Pending => "Pending",
            Self::NotApplicable => "NotApplicable",
        }
    }
}

impl fmt::Display for Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Verdict {
    type Err = CanonicalError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .iter()
            .copied()
            .find(|v| v.as_str() == s)
            .ok_or_else(|| CanonicalError::new(0, format!("unknown Verdict spelling `{s}`")))
    }
}

impl Canonical for Verdict {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        let s = value
            .as_str()
            .ok_or_else(|| CanonicalError::new(0, "Verdict must be a string"))?;
        s.parse()
    }
}

// ----------------------------------------------------------------------------- GateRun & GateDef

/// One registered run slot: a frozen `(milestone, scope)` and optional applicability predicate (§36.1).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GateRun {
    pub milestone: Milestone,
    pub scope: String,
    pub applicability: Option<String>,
}

impl GateRun {
    pub fn slot(&self) -> (Milestone, &str) {
        (self.milestone, &self.scope)
    }
}

impl Canonical for GateRun {
    fn to_value(&self) -> Value {
        obj([
            ("applicability", self.applicability.to_value()),
            ("milestone", self.milestone.to_value()),
            ("scope", self.scope.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["applicability", "milestone", "scope"])?;
        Ok(Self {
            milestone: read_field(value, "milestone")?,
            scope: read_field(value, "scope")?,
            applicability: read_field(value, "applicability")?,
        })
    }
}

/// An `FMT-GATE-1` gate definition row (§36.1). Carries no `argv`; each gate record carries its command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateDef {
    pub id: GateId,
    pub claim: ClaimType,
    pub owner: SectionRef,
    pub runs: Vec<GateRun>,
    pub threshold: String,
    pub alias_of: Option<GateId>,
    pub arms: Vec<KillId>,
    pub alpha: Option<Ratio>,
    pub operating_curve: Vec<(String, Ratio)>,
}

impl GateDef {
    /// `derive_key("FMT-GATE-1")` over the row's canonical P-8 JSON bytes (`definition`).
    pub fn definition_digest(&self) -> Result<Digest32, CanonicalError> {
        Ok(Digest32::derive(FMT_GATE_DOMAIN, &canonical::to_bytes(self)?))
    }

    pub fn to_p8(&self) -> Result<Vec<u8>, CanonicalError> {
        canonical::to_bytes(self)
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, CanonicalError> {
        canonical::from_bytes(bytes)
    }
}

impl Canonical for GateDef {
    fn to_value(&self) -> Value {
        let operating_curve = Value::Array(
            self.operating_curve
                .iter()
                .map(|(scenario, ratio)| Value::Array(vec![scenario.to_value(), ratio.to_value()]))
                .collect(),
        );
        obj([
            ("alias_of", self.alias_of.to_value()),
            ("alpha", self.alpha.to_value()),
            ("arms", self.arms.to_value()),
            ("claim", self.claim.to_value()),
            ("id", self.id.to_value()),
            ("operating_curve", operating_curve),
            ("owner", self.owner.to_value()),
            ("runs", self.runs.to_value()),
            ("threshold", self.threshold.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "alias_of",
                "alpha",
                "arms",
                "claim",
                "id",
                "operating_curve",
                "owner",
                "runs",
                "threshold",
            ],
        )?;
        let alpha = Option::<Ratio>::from_value(value.get("alpha").expect("validated"))?
            .map(|r| check_nonnegative_ratio(r, "alpha"))
            .transpose()?;
        let oc_raw = value
            .get("operating_curve")
            .expect("validated")
            .as_array()
            .ok_or_else(|| CanonicalError::new(0, "operating_curve must be an array"))?;
        let mut operating_curve = Vec::with_capacity(oc_raw.len());
        for point in oc_raw {
            let pair = point.as_array().ok_or_else(|| {
                CanonicalError::new(0, "operating_curve entry must be [scenario, ratio]")
            })?;
            if pair.len() != 2 {
                return Err(CanonicalError::new(
                    0,
                    "operating_curve entry must be [scenario, ratio]",
                ));
            }
            let scenario = String::from_value(&pair[0])?;
            let ratio = check_nonnegative_ratio(Ratio::from_value(&pair[1])?, "operating_curve")?;
            operating_curve.push((scenario, ratio));
        }
        Ok(Self {
            id: read_field(value, "id")?,
            claim: read_field(value, "claim")?,
            owner: read_field(value, "owner")?,
            runs: read_field(value, "runs")?,
            threshold: read_field(value, "threshold")?,
            alias_of: read_field(value, "alias_of")?,
            arms: read_field(value, "arms")?,
            alpha,
            operating_curve,
        })
    }
}

const GATE_TOML_KEYS: &[&str] = &[
    "id",
    "claim",
    "owner",
    "threshold",
    "alias_of",
    "arms",
    "alpha",
    "operating_curve",
    "runs",
];
const RUN_TOML_KEYS: &[&str] = &["milestone", "scope", "applicability"];

fn gate_refusal(locator: &str) -> Refusal {
    Refusal::at(REF_240, locator).expect("built-in refusal 240")
}

fn toml_want_str<'a>(t: &'a TomlTable, key: &str, locator: &str) -> Result<&'a str, Refusal> {
    match t.get(key) {
        Some(TomlValue::Str(s)) => Ok(s.as_str()),
        _ => Err(gate_refusal(locator)),
    }
}

fn toml_opt_str<'a>(t: &'a TomlTable, key: &str, locator: &str) -> Result<Option<&'a str>, Refusal> {
    match t.get(key) {
        None => Ok(None),
        Some(TomlValue::Str(s)) => Ok(Some(s.as_str())),
        Some(_) => Err(gate_refusal(locator)),
    }
}

/// Decode `FMT-GATE-1` `registries/gates.toml` rows using the §30.6 TOML subset reader.
///
/// Outside-subset TOML refuses `FFOREST-REF-527`; schema or registry-rule violations
/// (including any `argv` key) refuse `FFOREST-REF-240`.
pub fn parse_gates_toml(file: &str, bytes: &[u8]) -> Result<Vec<GateDef>, Refusal> {
    let doc = registry::parse(file, bytes)
        .map_err(|_| Refusal::at(REF_527, "gates.toml").expect("built-in refusal 527"))?;
    let mut rows = Vec::new();
    for (key, val) in &doc.root.entries {
        if key != "gate" {
            return Err(gate_refusal("gates.root"));
        }
        let TomlValue::Array(items) = val else {
            return Err(gate_refusal("gates.root"));
        };
        for item in items {
            let TomlValue::Table(t) = item else {
                return Err(gate_refusal("gates.row"));
            };
            rows.push(gate_def_from_toml(t)?);
        }
    }
    check_gate_registry(&rows)?;
    Ok(rows)
}

fn gate_def_from_toml(t: &TomlTable) -> Result<GateDef, Refusal> {
    let id_str = toml_want_str(t, "id", "gates.row.id")?;
    let id = GateId::new(id_str).map_err(|_| gate_refusal("gates.row.id"))?;
    for (k, _) in &t.entries {
        if k == "argv" {
            return Err(gate_refusal("gates.row.argv"));
        }
        if !GATE_TOML_KEYS.contains(&k.as_str()) {
            return Err(gate_refusal("gates.row.field"));
        }
    }
    let claim = toml_want_str(t, "claim", "gates.row.claim")?
        .parse::<ClaimType>()
        .map_err(|_| gate_refusal("gates.row.claim"))?;
    let owner = SectionRef::new(toml_want_str(t, "owner", "gates.row.owner")?)
        .map_err(|_| gate_refusal("gates.row.owner"))?;
    let threshold = toml_want_str(t, "threshold", "gates.row.threshold")?.to_owned();
    let alias_of = toml_opt_str(t, "alias_of", "gates.row.alias_of")?
        .map(|s| GateId::new(s).map_err(|_| gate_refusal("gates.row.alias_of")))
        .transpose()?;
    let arms = match t.get("arms") {
        Some(TomlValue::Array(items)) => items
            .iter()
            .map(|v| match v {
                TomlValue::Str(s) => KillId::new(s).map_err(|_| gate_refusal("gates.row.arms")),
                _ => Err(gate_refusal("gates.row.arms")),
            })
            .collect::<Result<Vec<_>, _>>()?,
        _ => return Err(gate_refusal("gates.row.arms")),
    };
    let alpha = toml_opt_str(t, "alpha", "gates.row.alpha")?
        .map(|s| {
            let r = s
                .parse::<Ratio>()
                .map_err(|_| gate_refusal("gates.row.alpha"))?;
            check_nonnegative_ratio(r, "alpha").map_err(|_| gate_refusal("gates.row.alpha"))
        })
        .transpose()?;
    let operating_curve = match t.get("operating_curve") {
        Some(TomlValue::Array(points)) => points
            .iter()
            .map(|p| match p {
                TomlValue::Array(pair) if pair.len() == 2 => match (&pair[0], &pair[1]) {
                    (TomlValue::Str(scenario), TomlValue::Str(ratio_s)) => {
                        let r = ratio_s
                            .parse::<Ratio>()
                            .map_err(|_| gate_refusal("gates.row.operating_curve"))?;
                        let r = check_nonnegative_ratio(r, "operating_curve")
                            .map_err(|_| gate_refusal("gates.row.operating_curve"))?;
                        Ok((scenario.clone(), r))
                    }
                    _ => Err(gate_refusal("gates.row.operating_curve")),
                },
                _ => Err(gate_refusal("gates.row.operating_curve")),
            })
            .collect::<Result<Vec<_>, _>>()?,
        _ => return Err(gate_refusal("gates.row.operating_curve")),
    };
    let runs = match t.get("runs") {
        None => Vec::new(),
        Some(TomlValue::Array(items)) => items
            .iter()
            .map(|item| match item {
                TomlValue::Table(rt) => gate_run_from_toml(rt),
                _ => Err(gate_refusal("gates.row.runs")),
            })
            .collect::<Result<Vec<_>, _>>()?,
        Some(_) => return Err(gate_refusal("gates.row.runs")),
    };
    Ok(GateDef {
        id,
        claim,
        owner,
        runs,
        threshold,
        alias_of,
        arms,
        alpha,
        operating_curve,
    })
}

fn gate_run_from_toml(t: &TomlTable) -> Result<GateRun, Refusal> {
    for (k, _) in &t.entries {
        if !RUN_TOML_KEYS.contains(&k.as_str()) {
            return Err(gate_refusal("gates.run.field"));
        }
    }
    let milestone = toml_want_str(t, "milestone", "gates.run.milestone")?
        .parse::<Milestone>()
        .map_err(|_| gate_refusal("gates.run.milestone"))?;
    let scope = toml_want_str(t, "scope", "gates.run.scope")?.to_owned();
    let applicability =
        toml_opt_str(t, "applicability", "gates.run.applicability")?.map(str::to_owned);
    Ok(GateRun {
        milestone,
        scope,
        applicability,
    })
}

/// Validate `FMT-GATE-1` registry invariants (mirrors `xtask::gates::check_registry`).
pub fn check_gate_registry(rows: &[GateDef]) -> Result<(), Refusal> {
    for (i, row) in rows.iter().enumerate() {
        if !row.id.as_str().starts_with("GATE-") {
            return Err(gate_refusal("gates.row.id"));
        }
        if i > 0 && rows[i - 1].id.as_str() >= row.id.as_str() {
            return Err(gate_refusal("gates.order"));
        }
        for pair in row.runs.windows(2) {
            if pair[0].slot() >= pair[1].slot() {
                return Err(gate_refusal("gates.runs.order"));
            }
        }
        if let Some(owner) = &row.alias_of {
            if !row.runs.is_empty() {
                return Err(gate_refusal("gates.alias.runs"));
            }
            match rows.iter().find(|r| &r.id == owner) {
                Some(target) if target.alias_of.is_none() && target.id != row.id => {}
                _ => return Err(gate_refusal("gates.alias.target")),
            }
        }
        let mut seen = BTreeSet::new();
        for kill in &row.arms {
            if !kill.as_str().starts_with("KILL-") || !seen.insert(kill.as_str()) {
                return Err(gate_refusal("gates.arms"));
            }
        }
    }
    Ok(())
}

// ----------------------------------------------------------------------------- GateMeasurementRecord

/// §36.1 `FMT-GATEREC-1` persisted gate measurement record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateMeasurementRecord {
    pub gate: GateId,
    pub definition: Digest32,
    pub scope: String,
    pub milestone: Milestone,
    pub run: u32,
    pub alpha_run: Option<Ratio>,
    pub command: Vec<String>,
    pub exit_code: i32,
    pub inputs: Vec<Digest32>,
    pub outputs: Digest32,
    pub commit: GitObjectId,
    pub tree: GitObjectId,
    pub xtask_sha256: Sha256,
    pub cargo_lock_sha256: Sha256,
    pub host: HostId,
    pub measurements: Digest32,
    pub n: u64,
    pub n_eff: Option<Ratio>,
    pub synthetic: bool,
    pub verdict: Verdict,
    pub applicability_evidence: Option<Digest32>,
    pub dispositions: Vec<(KillId, Digest32)>,
    pub bead: BeadId,
}

impl GateMeasurementRecord {
    pub fn to_p8(&self) -> Result<Vec<u8>, CanonicalError> {
        canonical::to_bytes(self)
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, CanonicalError> {
        canonical::from_bytes(bytes)
    }

    pub fn id(&self) -> Result<GateRecordId, CanonicalError> {
        Ok(Self::id_of_bytes(&self.to_p8()?))
    }

    pub fn id_of_bytes(bytes: &[u8]) -> GateRecordId {
        Digest32::derive(FMT_GATEREC_DOMAIN, bytes)
    }
}

impl Canonical for GateMeasurementRecord {
    fn to_value(&self) -> Value {
        let dispositions = Value::Array(
            self.dispositions
                .iter()
                .map(|(k, d)| Value::Array(vec![k.to_value(), d.to_value()]))
                .collect(),
        );
        obj([
            ("alpha_run", self.alpha_run.to_value()),
            (
                "applicability_evidence",
                self.applicability_evidence.to_value(),
            ),
            ("bead", self.bead.to_value()),
            ("cargo_lock_sha256", self.cargo_lock_sha256.to_value()),
            ("command", self.command.to_value()),
            ("commit", self.commit.to_value()),
            ("definition", self.definition.to_value()),
            ("dispositions", dispositions),
            ("exit_code", self.exit_code.to_value()),
            ("gate", self.gate.to_value()),
            ("host", self.host.to_value()),
            ("inputs", self.inputs.to_value()),
            ("measurements", self.measurements.to_value()),
            ("milestone", self.milestone.to_value()),
            ("n", self.n.to_value()),
            ("n_eff", self.n_eff.to_value()),
            ("outputs", self.outputs.to_value()),
            ("run", self.run.to_value()),
            ("scope", self.scope.to_value()),
            ("synthetic", self.synthetic.to_value()),
            ("tree", self.tree.to_value()),
            ("verdict", self.verdict.to_value()),
            ("xtask_sha256", self.xtask_sha256.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "alpha_run",
                "applicability_evidence",
                "bead",
                "cargo_lock_sha256",
                "command",
                "commit",
                "definition",
                "dispositions",
                "exit_code",
                "gate",
                "host",
                "inputs",
                "measurements",
                "milestone",
                "n",
                "n_eff",
                "outputs",
                "run",
                "scope",
                "synthetic",
                "tree",
                "verdict",
                "xtask_sha256",
            ],
        )?;
        let run: u32 = read_field(value, "run")?;
        if run < 1 {
            return Err(CanonicalError::new(
                0,
                "GateMeasurementRecord.run must be >= 1",
            ));
        }
        let alpha_run = Option::<Ratio>::from_value(value.get("alpha_run").expect("validated"))?
            .map(|r| check_nonnegative_ratio(r, "alpha_run"))
            .transpose()?;
        let n_eff = Option::<Ratio>::from_value(value.get("n_eff").expect("validated"))?
            .map(|r| check_nonnegative_ratio(r, "n_eff"))
            .transpose()?;
        let disp_raw = value
            .get("dispositions")
            .expect("validated")
            .as_array()
            .ok_or_else(|| CanonicalError::new(0, "dispositions must be an array"))?;
        let mut dispositions = Vec::with_capacity(disp_raw.len());
        for entry in disp_raw {
            let pair = entry.as_array().ok_or_else(|| {
                CanonicalError::new(0, "dispositions entry must be [kill_id, digest]")
            })?;
            if pair.len() != 2 {
                return Err(CanonicalError::new(
                    0,
                    "dispositions entry must be [kill_id, digest]",
                ));
            }
            dispositions.push((KillId::from_value(&pair[0])?, Digest32::from_value(&pair[1])?));
        }
        Ok(Self {
            gate: read_field(value, "gate")?,
            definition: read_field(value, "definition")?,
            scope: read_field(value, "scope")?,
            milestone: read_field(value, "milestone")?,
            run,
            alpha_run,
            command: read_field(value, "command")?,
            exit_code: read_field(value, "exit_code")?,
            inputs: read_field(value, "inputs")?,
            outputs: read_field(value, "outputs")?,
            commit: read_field(value, "commit")?,
            tree: read_field(value, "tree")?,
            xtask_sha256: read_field(value, "xtask_sha256")?,
            cargo_lock_sha256: read_field(value, "cargo_lock_sha256")?,
            host: read_field(value, "host")?,
            measurements: read_field(value, "measurements")?,
            n: read_field(value, "n")?,
            n_eff,
            synthetic: read_field(value, "synthetic")?,
            verdict: read_field(value, "verdict")?,
            applicability_evidence: read_field(value, "applicability_evidence")?,
            dispositions,
            bead: read_field(value, "bead")?,
        })
    }
}

// ----------------------------------------------------------------------------- GateAddendum

/// §36.1 `FMT-GATEADD-1` append-only addendum to a prior gate record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateAddendum {
    pub prior: GateRecordId,
    pub study: Digest32,
    pub new_evidence: Digest32,
    pub checked_at: AnchoredTime,
    pub verdict: Verdict,
    pub assessment: Digest32,
    pub approved_by: Principal,
}

impl GateAddendum {
    pub fn to_p8(&self) -> Result<Vec<u8>, CanonicalError> {
        canonical::to_bytes(self)
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, CanonicalError> {
        canonical::from_bytes(bytes)
    }

    pub fn digest(&self) -> Result<Digest32, CanonicalError> {
        Ok(Self::digest_of_bytes(&self.to_p8()?))
    }

    pub fn digest_of_bytes(bytes: &[u8]) -> Digest32 {
        Digest32::derive(FMT_GATEADD_DOMAIN, bytes)
    }
}

impl Canonical for GateAddendum {
    fn to_value(&self) -> Value {
        obj([
            ("approved_by", self.approved_by.to_value()),
            ("assessment", self.assessment.to_value()),
            ("checked_at", self.checked_at.to_value()),
            ("new_evidence", self.new_evidence.to_value()),
            ("prior", self.prior.to_value()),
            ("study", self.study.to_value()),
            ("verdict", self.verdict.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "approved_by",
                "assessment",
                "checked_at",
                "new_evidence",
                "prior",
                "study",
                "verdict",
            ],
        )?;
        Ok(Self {
            prior: read_field(value, "prior")?,
            study: read_field(value, "study")?,
            new_evidence: read_field(value, "new_evidence")?,
            checked_at: read_field(value, "checked_at")?,
            verdict: read_field(value, "verdict")?,
            assessment: read_field(value, "assessment")?,
            approved_by: read_field(value, "approved_by")?,
        })
    }
}

// ----------------------------------------------------------------------------- OracleCaptureRecord

/// §35.2 `FMT-ORACLE-1` oracle capture record (BD-271, B3D-WP-08-08).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OracleCaptureRecord {
    pub oracle: OracleId,
    pub tool_sha256: Option<Sha256>,
    pub version: String,
    pub platform: String,
    pub inputs: Digest32,
    pub outputs: Digest32,
    pub command: String,
    pub captured_by: Principal,
    pub reviewed_by: Option<Principal>,
    pub captured_at: ForestTime,
    pub licence: LicenceSet,
    pub bead: BeadId,
}

impl OracleCaptureRecord {
    pub fn to_p8(&self) -> Result<Vec<u8>, CanonicalError> {
        canonical::to_bytes(self)
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, CanonicalError> {
        canonical::from_bytes(bytes)
    }

    /// Fixture id: `derive_key("FMT-ORACLE-1")` over canonical P-8 bytes.
    pub fn id(&self) -> Result<Digest32, CanonicalError> {
        Ok(Self::id_of_bytes(&self.to_p8()?))
    }

    pub fn id_of_bytes(bytes: &[u8]) -> Digest32 {
        Digest32::derive(FMT_ORACLE_DOMAIN, bytes)
    }

    /// True iff `Tool` carries `Some(tool_sha256)` and `Published` carries `None` (§35.2).
    pub fn has_valid_tool_sha_shape(&self) -> bool {
        match self.oracle {
            OracleId::Tool { .. } => self.tool_sha256.is_some(),
            OracleId::Published { .. } => self.tool_sha256.is_none(),
        }
    }
}

impl Canonical for OracleCaptureRecord {
    fn to_value(&self) -> Value {
        obj([
            ("bead", self.bead.to_value()),
            ("captured_at", self.captured_at.to_value()),
            ("captured_by", self.captured_by.to_value()),
            ("command", self.command.to_value()),
            ("inputs", self.inputs.to_value()),
            ("licence", self.licence.to_value()),
            ("oracle", self.oracle.to_value()),
            ("outputs", self.outputs.to_value()),
            ("platform", self.platform.to_value()),
            ("reviewed_by", self.reviewed_by.to_value()),
            ("tool_sha256", self.tool_sha256.to_value()),
            ("version", self.version.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "bead",
                "captured_at",
                "captured_by",
                "command",
                "inputs",
                "licence",
                "oracle",
                "outputs",
                "platform",
                "reviewed_by",
                "tool_sha256",
                "version",
            ],
        )?;
        Ok(Self {
            oracle: read_field(value, "oracle")?,
            tool_sha256: read_field(value, "tool_sha256")?,
            version: read_field(value, "version")?,
            platform: read_field(value, "platform")?,
            inputs: read_field(value, "inputs")?,
            outputs: read_field(value, "outputs")?,
            command: read_field(value, "command")?,
            captured_by: read_field(value, "captured_by")?,
            reviewed_by: read_field(value, "reviewed_by")?,
            captured_at: read_field(value, "captured_at")?,
            licence: read_field(value, "licence")?,
            bead: read_field(value, "bead")?,
        })
    }
}

/// Compute `derive_key(domain)` over the P-8 sorted array `[[relative_path, sha256_hex], ...]`
/// (B3D-WP-08-14, B3D-WP-05a-21).
pub fn oracle_manifest_digest(
    domain: &'static str,
    entries: &[(&str, Sha256)],
) -> Result<Digest32, CanonicalError> {
    let mut sorted: Vec<(&str, Sha256)> = entries.to_vec();
    sorted.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    if sorted.windows(2).any(|w| w[0].0 == w[1].0) {
        return Err(CanonicalError::new(
            0,
            "duplicate relative path in oracle manifest",
        ));
    }
    let arr = Value::Array(
        sorted
            .into_iter()
            .map(|(p, h)| Value::Array(vec![Value::str(p), h.to_value()]))
            .collect(),
    );
    let bytes = canonical::encode(&arr)?;
    Ok(Digest32::derive(domain, &bytes))
}

/// Compute `FMT-ORACLE-1/inputs` digest over `(relative_path, sha256)` pairs.
pub fn oracle_inputs_digest(entries: &[(&str, Sha256)]) -> Result<Digest32, CanonicalError> {
    oracle_manifest_digest(FMT_ORACLE_INPUTS_DOMAIN, entries)
}

/// Compute `FMT-ORACLE-1/outputs` digest over `(relative_path, sha256)` pairs.
pub fn oracle_outputs_digest(entries: &[(&str, Sha256)]) -> Result<Digest32, CanonicalError> {
    oracle_manifest_digest(FMT_ORACLE_OUTPUTS_DOMAIN, entries)
}

// ----------------------------------------------------------------------------- CardPin & CardPinFile

/// One file entry inside an `FMT-CARDPIN-1` manifest (§32.10, B3D-LEAD-21a).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardPinFile {
    pub path: String,
    pub git_blob_hex: String,
    pub digest: Digest32,
    pub rows: Vec<u32>,
}

impl CardPinFile {
    /// `derive_key("FMT-CARDPIN-1/file")` over the raw cached file bytes.
    pub fn file_digest(raw_bytes: &[u8]) -> Digest32 {
        Digest32::derive(FMT_CARDPIN_FILE_DOMAIN, raw_bytes)
    }
}

impl Canonical for CardPinFile {
    fn to_value(&self) -> Value {
        obj([
            ("digest", self.digest.to_value()),
            ("git_blob_hex", self.git_blob_hex.to_value()),
            ("path", self.path.to_value()),
            ("rows", self.rows.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["digest", "git_blob_hex", "path", "rows"])?;
        let path: String = read_field(value, "path")?;
        if path.is_empty() || path.starts_with('/') || path.contains('\\') {
            return Err(CanonicalError::new(
                0,
                "CardPinFile.path must be a relative POSIX path",
            ));
        }
        let git_blob_hex: String = read_field(value, "git_blob_hex")?;
        if !is_full_git_hex(&git_blob_hex) {
            return Err(CanonicalError::new(
                0,
                "CardPinFile.git_blob_hex must be a full lowercase git object id",
            ));
        }
        let rows: Vec<u32> = read_field(value, "rows")?;
        if rows.contains(&0) || rows.windows(2).any(|w| w[0] >= w[1]) {
            return Err(CanonicalError::new(
                0,
                "CardPinFile.rows must be strictly ascending 1-based line numbers",
            ));
        }
        Ok(Self {
            path,
            git_blob_hex,
            digest: read_field(value, "digest")?,
            rows,
        })
    }
}

/// §32.10 `FMT-CARDPIN-1` pinned card corpus manifest (B3D-WP-14-08, B3D-LEAD-21a).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardPin {
    pub fsim_rev: String,
    pub files: Vec<CardPinFile>,
}

impl CardPin {
    pub fn to_p8(&self) -> Result<Vec<u8>, CanonicalError> {
        canonical::to_bytes(self)
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, CanonicalError> {
        canonical::from_bytes(bytes)
    }

    /// `derive_key("FMT-CARDPIN-1")` over the P-8 bytes of `cardpin.json`.
    pub fn digest(&self) -> Result<Digest32, CanonicalError> {
        Ok(Self::digest_of_bytes(&self.to_p8()?))
    }

    pub fn digest_of_bytes(bytes: &[u8]) -> Digest32 {
        Digest32::derive(FMT_CARDPIN_DOMAIN, bytes)
    }
}

impl Canonical for CardPin {
    fn to_value(&self) -> Value {
        obj([
            ("files", self.files.to_value()),
            ("fsim_rev", self.fsim_rev.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["files", "fsim_rev"])?;
        let fsim_rev: String = read_field(value, "fsim_rev")?;
        if !is_full_git_hex(&fsim_rev) {
            return Err(CanonicalError::new(
                0,
                "CardPin.fsim_rev must be a full lowercase git object id",
            ));
        }
        let files: Vec<CardPinFile> = read_field(value, "files")?;
        if files
            .windows(2)
            .any(|w| w[0].path.as_bytes() >= w[1].path.as_bytes())
        {
            return Err(CanonicalError::new(
                0,
                "CardPin.files must be unique and sorted bytewise by path",
            ));
        }
        Ok(Self { fsim_rev, files })
    }
}

// ----------------------------------------------------------------------------- AdversarialCase (FMT-ADVCASE-1)

/// Return true iff `key` is one of the five §35.5 named regressions or matches `KA-ADV-<slug>`
/// (non-empty hyphen-separated ASCII alphanumeric segments; B3D-WP-08-18).
pub fn is_valid_advcase_key(key: &str) -> bool {
    if ADVCASE_NAMED_REGRESSIONS.contains(&key) {
        return true;
    }
    let Some(slug) = key.strip_prefix("KA-ADV-") else {
        return false;
    };
    if slug.is_empty() {
        return false;
    }
    slug.split('-')
        .all(|seg| !seg.is_empty() && seg.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// Return true iff `mode` is one of §35.5's nine stress dimensions (B3D-WP-08-18).
pub fn is_valid_advcase_failure_mode(mode: &str) -> bool {
    ADVCASE_FAILURE_MODES.contains(&mode)
}

/// `derive_key("FMT-ADVCASE-1/blob")` over raw bytes (`input`, `minimized`, `expected`, `verdict`).
pub fn advcase_blob_digest(raw_bytes: &[u8]) -> Digest32 {
    Digest32::derive(FMT_ADVCASE_BLOB_DOMAIN, raw_bytes)
}

/// `derive_key("FMT-ADVCASE-1/domain")` over canonical P-8 `domain.json` bytes.
pub fn advcase_domain_digest(domain_p8: &[u8]) -> Digest32 {
    Digest32::derive(FMT_ADVCASE_DOMAIN_SPEC, domain_p8)
}

/// `derive_key("FMT-ADVCASE-1/generator")` over canonical P-8 `generator.json` bytes.
pub fn advcase_generator_digest(generator_p8: &[u8]) -> Digest32 {
    Digest32::derive(FMT_ADVCASE_GENERATOR_DOMAIN, generator_p8)
}

/// Verdict outcome for an `FMT-ADVCASE-1` adversarial case (B3D-WP-08-18).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AdvVerdictOutcome {
    Pass,
    Counterexample,
    InvalidMechanism,
}

impl AdvVerdictOutcome {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "Pass",
            Self::Counterexample => "Counterexample",
            Self::InvalidMechanism => "InvalidMechanism",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "Pass" => Some(Self::Pass),
            "Counterexample" => Some(Self::Counterexample),
            "InvalidMechanism" => Some(Self::InvalidMechanism),
            _ => None,
        }
    }
}

impl Canonical for AdvVerdictOutcome {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        value
            .as_str()
            .and_then(Self::from_name)
            .ok_or_else(|| {
                CanonicalError::new(
                    0,
                    "AdvVerdictOutcome must be Pass, Counterexample, or InvalidMechanism",
                )
            })
    }
}

/// Canonical P-8 verdict document `{observed, outcome}` hashed under `FMT-ADVCASE-1/blob`
/// (B3D-WP-08-18).
#[derive(Clone, Debug, PartialEq)]
pub struct AdvVerdict {
    pub outcome: AdvVerdictOutcome,
    pub observed: Value,
}

impl AdvVerdict {
    pub fn to_p8(&self) -> Result<Vec<u8>, CanonicalError> {
        canonical::to_bytes(self)
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, CanonicalError> {
        canonical::from_bytes(bytes)
    }

    pub fn blob_digest(&self) -> Result<Digest32, CanonicalError> {
        Ok(advcase_blob_digest(&self.to_p8()?))
    }
}

impl Canonical for AdvVerdict {
    fn to_value(&self) -> Value {
        obj([
            ("observed", self.observed.clone()),
            ("outcome", self.outcome.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["observed", "outcome"])?;
        let outcome: AdvVerdictOutcome = read_field(value, "outcome")?;
        let observed = value
            .get("observed")
            .cloned()
            .ok_or_else(|| CanonicalError::new(0, "missing AdvVerdict.observed"))?;
        Ok(Self { outcome, observed })
    }
}

/// §35.5 `FMT-ADVCASE-1` independent adversarial counterexample record (BD-735, B3D-WP-08-08,
/// B3D-LEAD-21d).
///
/// S0 wire DTO only: canonical P-8 serialization and `derive_key("FMT-ADVCASE-1")` identity.
/// Independent search, minimization, replay, and reviewer checks live in layer-T
/// `fforest-verify::testpit::adversarial`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdversarialCase {
    pub key: String,
    pub domain: Digest32,
    pub assumptions: Vec<String>,
    pub failure_mode: String,
    pub generator: Digest32,
    pub input: Digest32,
    pub minimized: Digest32,
    pub expected: Digest32,
    pub verdict: Digest32,
    pub reviewer: Principal,
}

impl AdversarialCase {
    pub fn to_p8(&self) -> Result<Vec<u8>, CanonicalError> {
        canonical::to_bytes(self)
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, CanonicalError> {
        canonical::from_bytes(bytes)
    }

    /// `derive_key("FMT-ADVCASE-1")` over the canonical P-8 bytes of `case.json`.
    pub fn id(&self) -> Result<Digest32, CanonicalError> {
        Ok(Self::id_of_bytes(&self.to_p8()?))
    }

    pub fn id_of_bytes(bytes: &[u8]) -> Digest32 {
        Digest32::derive(FMT_ADVCASE_DOMAIN, bytes)
    }
}

impl Canonical for AdversarialCase {
    fn to_value(&self) -> Value {
        obj([
            ("assumptions", self.assumptions.to_value()),
            ("domain", self.domain.to_value()),
            ("expected", self.expected.to_value()),
            ("failure_mode", self.failure_mode.to_value()),
            ("generator", self.generator.to_value()),
            ("input", self.input.to_value()),
            ("key", self.key.to_value()),
            ("minimized", self.minimized.to_value()),
            ("reviewer", self.reviewer.to_value()),
            ("verdict", self.verdict.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &[
                "assumptions",
                "domain",
                "expected",
                "failure_mode",
                "generator",
                "input",
                "key",
                "minimized",
                "reviewer",
                "verdict",
            ],
        )?;
        let key: String = read_field(value, "key")?;
        if !is_valid_advcase_key(&key) {
            return Err(CanonicalError::new(
                0,
                "AdversarialCase.key must be a §35.5 regression name or KA-ADV-<slug>",
            ));
        }
        let failure_mode: String = read_field(value, "failure_mode")?;
        if !is_valid_advcase_failure_mode(&failure_mode) {
            return Err(CanonicalError::new(
                0,
                "AdversarialCase.failure_mode must be one of the nine §35.5 stress dimensions",
            ));
        }
        let assumptions: Vec<String> = read_field(value, "assumptions")?;
        if assumptions.is_empty() || assumptions.iter().any(String::is_empty) {
            return Err(CanonicalError::new(
                0,
                "AdversarialCase.assumptions must be nonempty with nonempty predicate names",
            ));
        }
        if assumptions
            .windows(2)
            .any(|w| w[0].as_bytes() >= w[1].as_bytes())
        {
            return Err(CanonicalError::new(
                0,
                "AdversarialCase.assumptions must be unique and sorted bytewise",
            ));
        }
        Ok(Self {
            key,
            domain: read_field(value, "domain")?,
            assumptions,
            failure_mode,
            generator: read_field(value, "generator")?,
            input: read_field(value, "input")?,
            minimized: read_field(value, "minimized")?,
            expected: read_field(value, "expected")?,
            verdict: read_field(value, "verdict")?,
            reviewer: read_field(value, "reviewer")?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_contract::LicenceTierKey;
    use crate::ids::{PersonId, RoleId, SessionId, SourceId};
    use crate::sha256::sha256;

    const GATES_TOML: &[u8] = include_bytes!("../../../registries/gates.toml");

    #[test]
    fn gate_row_decoder_golden() {
        let rows = parse_gates_toml("registries/gates.toml", GATES_TOML)
            .expect("registries/gates.toml parses cleanly");
        assert!(rows.len() > 20);
        // Every row encodes to canonical P-8 and round-trips through GateDef::from_p8.
        for row in &rows {
            let bytes = row.to_p8().expect("row p8");
            assert_eq!(GateDef::from_p8(&bytes).expect("row roundtrip"), *row);
            let _ = row.definition_digest().expect("definition digest");
        }
        // argv is forbidden in FMT-GATE-1 (refuses 240).
        let with_argv = b"\
[[gate]]
id = \"GATE-BAD-01\"
claim = \"Discipline\"
owner = \"36.1\"
threshold = \"none\"
arms = []
operating_curve = []
argv = [\"xtask\", \"check-all\"]
";
        let err = parse_gates_toml("bad.toml", with_argv).unwrap_err();
        assert_eq!(err.code(), REF_240);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn addendum_p8_golden() {
        let add = GateAddendum {
            prior: Digest32([0x11; 32]),
            study: Digest32([0x22; 32]),
            new_evidence: Digest32([0x33; 32]),
            checked_at: AnchoredTime {
                at: ForestTime::from_micros(1_796_400_000_000_000),
                witness: Some(Digest32([0x44; 32])),
            },
            verdict: Verdict::Pass,
            assessment: Digest32([0x55; 32]),
            approved_by: Principal::Human {
                person: PersonId::new("alice").unwrap(),
                role: RoleId::new("reviewer").unwrap(),
            },
        };
        let bytes = add.to_p8().unwrap();
        assert_eq!(GateAddendum::from_p8(&bytes).unwrap(), add);
        assert_eq!(
            add.digest().unwrap(),
            Digest32::derive(FMT_GATEADD_DOMAIN, &bytes)
        );
        // Trailing whitespace must refuse 218.
        let mut padded = bytes.clone();
        padded.push(b'\n');
        assert_eq!(GateAddendum::from_p8(&padded).unwrap_err().code(), 218);
    }

    #[test]
    fn capture_p8_golden() {
        // Real committed oracle captures decode and re-encode byte-for-byte.
        let cal_cap_bytes =
            include_bytes!("../tests/fixtures/gate_time_01/calendar_oracle_1900_2200.oracle.json");
        let cal_cap = OracleCaptureRecord::from_p8(cal_cap_bytes).expect("decode cal capture");
        assert_eq!(cal_cap.to_p8().unwrap(), cal_cap_bytes);
        assert!(cal_cap.has_valid_tool_sha_shape());
        assert_eq!(
            cal_cap.id().unwrap(),
            Digest32::derive(FMT_ORACLE_DOMAIN, cal_cap_bytes)
        );

        let cal_data =
            include_bytes!("../tests/fixtures/gate_time_01/calendar_oracle_1900_2200.json");
        let out_digest =
            oracle_outputs_digest(&[("calendar_oracle_1900_2200.json", sha256(cal_data))]).unwrap();
        assert_eq!(out_digest, cal_cap.outputs);

        let zdump_bytes =
            include_bytes!("../tests/fixtures/gate_time_01/zdump_1900_2201.oracle.json");
        let zdump_cap = OracleCaptureRecord::from_p8(zdump_bytes).expect("decode zdump capture");
        assert_eq!(zdump_cap.to_p8().unwrap(), zdump_bytes);

        let shasum_bytes = include_bytes!("../tests/fixtures/sha256/capture.oracle.json");
        let shasum_cap = OracleCaptureRecord::from_p8(shasum_bytes).expect("decode shasum capture");
        assert_eq!(shasum_cap.to_p8().unwrap(), shasum_bytes);

        // Published capture with tool_sha256: None round-trips cleanly.
        let mut lic = LicenceSet::empty();
        lic.tiers.insert(LicenceTierKey::T1);
        let published = OracleCaptureRecord {
            oracle: OracleId::Published {
                source: SourceId::new("usfs.fia.evalidator").unwrap(),
            },
            tool_sha256: None,
            version: "2026-Q1".into(),
            platform: "published-table".into(),
            inputs: oracle_inputs_digest(&[]).unwrap(),
            outputs: oracle_outputs_digest(&[("table.csv", sha256(b"a,b\n1,2\n"))]).unwrap(),
            command: "published export".into(),
            captured_by: Principal::Agent {
                program: "testpit".into(),
                model: "offline".into(),
                version: "1".into(),
                session: SessionId::new("sess-1").unwrap(),
            },
            reviewed_by: None,
            captured_at: ForestTime::from_micros(1_796_400_000_000_000),
            licence: lic,
            bead: BeadId::new("BD-271").unwrap(),
        };
        let pub_bytes = published.to_p8().unwrap();
        assert_eq!(OracleCaptureRecord::from_p8(&pub_bytes).unwrap(), published);
        assert!(published.has_valid_tool_sha_shape());

        // §30.6 P-8 137-byte golden SHA-256 round-trips identically.
        let p8_golden = include_bytes!("../tests/fixtures/canonical/p8_golden.json");
        assert_eq!(p8_golden.len(), 137);
        assert_eq!(
            sha256(p8_golden).to_hex(),
            "920109c9f96a160cf4866ee3d446e1ef5f03d856323067474fba24241210bb83"
        );
        let decoded = canonical::decode(p8_golden).unwrap();
        assert_eq!(canonical::encode(&decoded).unwrap(), p8_golden);
    }

    #[test]
    fn cardpin_p8_golden() {
        let raw_a = b"format\tmaterial-tsv-v1\n";
        let raw_b = b"key\tvalue\n";
        let pin = CardPin {
            fsim_rev: "f2cc89fb856c8a187c5ff93f786ab399ffb9fa87".into(),
            files: vec![
                CardPinFile {
                    path: "data/matdb/seed-v1/spruce-sitka-fpl-gtr282/manifest.tsv".into(),
                    git_blob_hex: "11".repeat(20),
                    digest: CardPinFile::file_digest(raw_a),
                    rows: vec![1, 2, 4],
                },
                CardPinFile {
                    path: "data/matdb/seed-v1/spruce-sitka-fpl-gtr282/properties.tsv".into(),
                    git_blob_hex: "22".repeat(20),
                    digest: CardPinFile::file_digest(raw_b),
                    rows: vec![2, 3],
                },
            ],
        };
        let bytes = pin.to_p8().unwrap();
        assert_eq!(CardPin::from_p8(&bytes).unwrap(), pin);
        assert_eq!(
            pin.digest().unwrap(),
            Digest32::derive(FMT_CARDPIN_DOMAIN, &bytes)
        );
        assert_eq!(
            pin.files[0].digest,
            Digest32::derive(FMT_CARDPIN_FILE_DOMAIN, raw_a)
        );

        // Unsorted files or abbreviated git id must refuse 218.
        let mut bad_order = pin.clone();
        bad_order.files.reverse();
        assert_eq!(bad_order.to_p8().unwrap_err().code(), 218);

        let mut bad_rev = pin;
        bad_rev.fsim_rev = "f2cc89fb".into();
        assert_eq!(bad_rev.to_p8().unwrap_err().code(), 218);
    }

    #[test]
    fn crossings_s0_decoder_golden() {
        // B3D-LEAD-21a: S0 FMT-CROSS-1 decoder reads registries/crossings.toml to exact
        // §30.8 ClosureId variants matching xtask check-crossings and frozen P-8 golden.
        const CROSSINGS_TOML: &[u8] = include_bytes!("../../../registries/crossings.toml");
        const CROSSINGS_GOLDEN: &[u8] =
            include_bytes!("../tests/golden/crossings/crossings_s0.json");

        let rows = decode_crossings_toml(CROSSINGS_TOML).expect("decode registries/crossings.toml");
        assert_eq!(rows.len(), 16);

        let encoded = canonical::to_bytes(&rows).expect("canonical encode");
        assert_eq!(encoded.as_slice(), CROSSINGS_GOLDEN);
        assert_eq!(
            sha256(&encoded).to_hex(),
            "7810421115cbecf1e40aba3eae9dbf3daad79225c3529f994f3726295386f592"
        );
        let roundtrip: Vec<CrossingRow> = canonical::from_bytes(&encoded).expect("roundtrip");
        assert_eq!(roundtrip, rows);

        let disk = listed_exchange_formats(&rows);
        for expected in [
            "FMT-LB-1",
            "FMT-CORPUS-1",
            "FMT-DATASRC-1",
            "FMT-NOTICE-1",
            "FMT-MILLU-1",
            "FMT-SNAP-1",
            "FMT-FIAPAIR-1",
            "FMT-BCCORPUS-1",
            "FMT-SURF-1",
            "FMT-CARDPARITY-1",
            "FMT-PRESALE-1",
        ] {
            assert!(disk.contains(expected), "missing disk format {expected}");
        }
        // Process/pipe crossings and Main -> Ingest outbound rows are NOT exchange/ disk formats.
        for excluded in ["FMT-FAINTENT-1", "FF-FA-00", "FMT-ENV-1", "FMT-MILLKEY-1"] {
            assert!(!disk.contains(excluded), "unexpected disk format {excluded}");
        }

        // Duplicate (crossing, from, to) and unknown ClosureId refuse 522; inline tables 527.
        let dup = b"[[crossing]]\ncrossing = \"a\"\nfrom = \"Ingest\"\nto = \"Main\"\nformats = [\"FMT-LB-1\"]\nowner = \"x\"\n[[crossing]]\ncrossing = \"a\"\nfrom = \"Ingest\"\nto = \"Main\"\nformats = [\"FMT-LB-1\"]\nowner = \"x\"\n";
        assert_eq!(decode_crossings_toml(dup).unwrap_err().code, 522);
        let bad_closure = b"[[crossing]]\ncrossing = \"a\"\nfrom = \"Unknown\"\nto = \"Main\"\nformats = [\"FMT-LB-1\"]\nowner = \"x\"\n";
        assert_eq!(decode_crossings_toml(bad_closure).unwrap_err().code, 522);
        let inline = b"crossing = [{ crossing = \"a\" }]\n";
        assert_eq!(decode_crossings_toml(inline).unwrap_err().code, 527);
    }

    #[test]
    fn advcase_p8_golden() {
        let domain_bytes = br#"{"mechanism":"drift-rank-exchangeability","section":"10.6"}"#;
        let gen_bytes =
            br#"{"replicates":[0,1,2],"seed_root":"000000000000000000000000000002df"}"#;
        let raw_in = br#"{"stream":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}"#;
        let min_in = br#"{"stream":[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}"#;
        let expected_bytes = br#"{"legacy_alarm_draw":20,"repair_stationary_uniform":true}"#;
        let verdict = AdvVerdict {
            outcome: AdvVerdictOutcome::Pass,
            observed: Value::str("repaired rank law uniform; legacy alarms at draw 20"),
        };
        let verdict_bytes = verdict.to_p8().expect("verdict p8");
        assert_eq!(
            AdvVerdict::from_p8(&verdict_bytes).expect("verdict decode"),
            verdict
        );

        let case = AdversarialCase {
            key: "KA-ADV-TIED".into(),
            domain: advcase_domain_digest(domain_bytes),
            assumptions: vec!["drift-rank-exchangeability".into()],
            failure_mode: "discrete atoms and ties".into(),
            generator: advcase_generator_digest(gen_bytes),
            input: advcase_blob_digest(raw_in),
            minimized: advcase_blob_digest(min_in),
            expected: advcase_blob_digest(expected_bytes),
            verdict: advcase_blob_digest(&verdict_bytes),
            reviewer: Principal::Human {
                person: PersonId::new("adv-reviewer-independent").unwrap(),
                role: RoleId::new("independent-reviewer").unwrap(),
            },
        };
        let bytes = case.to_p8().expect("advcase p8");
        let decoded = AdversarialCase::from_p8(&bytes).expect("advcase roundtrip");
        assert_eq!(decoded, case);
        assert_eq!(decoded.to_p8().expect("re-encode"), bytes);
        assert_eq!(
            case.id().expect("case id"),
            Digest32::derive(FMT_ADVCASE_DOMAIN, &bytes)
        );
        // Principal is encoded in §12.4 one-key-object form.
        let as_str = std::str::from_utf8(&bytes).expect("utf8");
        assert!(as_str.contains(r#""reviewer":{"Human":{"#));
    }

    #[test]
    fn advcase_noncanonical_218() {
        let domain_bytes = br#"{"mechanism":"test"}"#;
        let case = AdversarialCase {
            key: "KA-ADV-CUSTOM-01".into(),
            domain: advcase_domain_digest(domain_bytes),
            assumptions: vec!["a-premise".into(), "b-premise".into()],
            failure_mode: "rounding ties".into(),
            generator: advcase_generator_digest(b"{}"),
            input: advcase_blob_digest(b"raw"),
            minimized: advcase_blob_digest(b"min"),
            expected: advcase_blob_digest(b"{}"),
            verdict: advcase_blob_digest(br#"{"observed":"ok","outcome":"Pass"}"#),
            reviewer: Principal::Human {
                person: PersonId::new("adv-reviewer-independent").unwrap(),
                role: RoleId::new("independent-reviewer").unwrap(),
            },
        };
        let bytes = case.to_p8().expect("canonical bytes");
        // Trailing newline / whitespace refuses 218.
        let mut padded = bytes.clone();
        padded.push(b'\n');
        assert_eq!(AdversarialCase::from_p8(&padded).unwrap_err().code(), 218);
        // Unsorted JSON object keys refuse 218.
        let unsorted = br#"{"key":"KA-ADV-TIED","assumptions":["a"]}"#;
        assert_eq!(AdversarialCase::from_p8(unsorted).unwrap_err().code(), 218);
        // Invalid failure mode refuses 218.
        let mut bad_mode = case.clone();
        bad_mode.failure_mode = "unknown-dimension".into();
        assert_eq!(bad_mode.to_p8().unwrap_err().code(), 218);
        // Invalid key refuses 218.
        let mut bad_key = case.clone();
        bad_key.key = "NOT-VALID-KEY".into();
        assert_eq!(bad_key.to_p8().unwrap_err().code(), 218);
        // Unsorted assumptions refuse 218.
        let mut bad_assumptions = case;
        bad_assumptions.assumptions = vec!["z-premise".into(), "a-premise".into()];
        assert_eq!(bad_assumptions.to_p8().unwrap_err().code(), 218);
    }
}
