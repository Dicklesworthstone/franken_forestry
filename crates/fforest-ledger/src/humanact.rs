//! `fforest_ledger::humanact`: the sole capability-gated mint of `VerifiedHumanAct`
//! (BD-063; §12.4, B3D-WP-02b-26, B3D-WP-01a-49).
//!
//! `xtask check-caps` permits `VerifiedHumanAct::verified` ONLY in this module.
//! Every verification failure refuses `FFOREST-REF-247 HumanActUnverified` (exit 7);
//! a `Real`-world act refuses `FFOREST-REF-325` (exit 7) before any key lookup until OPEN-AUTH-1
//! closes.

use crate::cas::CasStore;
use crate::ed25519;
use crate::ledger::{LedgerRecord, RecordKind};
use fforest_claim::claim::assess::VerifiedHumanAct;
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::cas;
use fforest_core::ids::{Digest32, HumanActId, PersonId, Principal, Sha256, WorldKind};
use fforest_core::refusal::{Refusal, RefusalCode, RefusalError, row};
use fforest_core::registry::{self, Value as TomlValue};
use fforest_core::sha256::sha256;
use fforest_core::time::ForestTime;
use std::collections::BTreeSet;
use std::fmt;

/// Exact Ed25519 signing domain prefix (`FMT-LEDGER-1/humanact || NUL`).
pub const HUMANACT_SIGN_CONTEXT: &[u8] = b"FMT-LEDGER-1/humanact\0";

/// Typed error returned by `HumanKeys::load` and `humanact::verify`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HumanActError {
    pub code: RefusalCode,
    pub exit: u8,
    pub locator: String,
    pub message: String,
}

impl HumanActError {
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

    pub fn unverified(message: impl Into<String>) -> Self {
        Self::refused(247, 7, "ledger.humanact", message)
    }

    pub fn real_world_325(message: impl Into<String>) -> Self {
        Self::refused(325, 7, "ledger.humanact.real", message)
    }

    pub fn digest_mismatch(message: impl Into<String>) -> Self {
        Self::refused(218, 8, "registries.human_keys", message)
    }

    pub fn toml_outside_subset(message: impl Into<String>) -> Self {
        Self::refused(527, 8, "registries.human_keys", message)
    }

    pub fn as_refusal(&self) -> Result<Refusal, RefusalError> {
        Refusal::at(self.code, &self.locator)
    }
}

impl fmt::Display for HumanActError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for HumanActError {}

// ------------------------------------------------------------------------------------------------ RFC 3339 UTC parser

/// Parse an RFC 3339 UTC timestamp ending in `Z` (`YYYY-MM-DDTHH:MM:SS[.f{1..6}]Z`) into exact
/// `ForestTime` microseconds since 1970-01-01T00:00:00Z.
pub fn parse_rfc3339_utc(s: &str) -> Result<ForestTime, HumanActError> {
    let body = s.strip_suffix('Z').ok_or_else(|| {
        HumanActError::digest_mismatch(format!("timestamp `{s}` must be RFC 3339 UTC ending in Z"))
    })?;
    let (date, time) = body.split_once('T').ok_or_else(|| {
        HumanActError::digest_mismatch(format!("timestamp `{s}` missing `T` separator"))
    })?;
    let dparts: Vec<&str> = date.split('-').collect();
    if dparts.len() != 3
        || dparts[0].len() != 4
        || dparts[1].len() != 2
        || dparts[2].len() != 2
    {
        return Err(HumanActError::digest_mismatch(format!(
            "invalid RFC 3339 date in `{s}`"
        )));
    }
    let year: i64 = dparts[0]
        .parse()
        .map_err(|_| HumanActError::digest_mismatch(format!("invalid year in `{s}`")))?;
    let month: u32 = dparts[1]
        .parse()
        .map_err(|_| HumanActError::digest_mismatch(format!("invalid month in `{s}`")))?;
    let day: u32 = dparts[2]
        .parse()
        .map_err(|_| HumanActError::digest_mismatch(format!("invalid day in `{s}`")))?;
    if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
        return Err(HumanActError::digest_mismatch(format!(
            "out-of-range calendar date in `{s}`"
        )));
    }

    let (hms, frac_us) = match time.split_once('.') {
        Some((t, f)) => {
            if f.is_empty() || f.len() > 6 || !f.bytes().all(|b| b.is_ascii_digit()) {
                return Err(HumanActError::digest_mismatch(format!(
                    "invalid fractional seconds in `{s}`"
                )));
            }
            let mut scaled = f.parse::<i64>().unwrap();
            for _ in f.len()..6 {
                scaled *= 10;
            }
            (t, scaled)
        }
        None => (time, 0i64),
    };
    let tparts: Vec<&str> = hms.split(':').collect();
    if tparts.len() != 3 || tparts.iter().any(|p| p.len() != 2) {
        return Err(HumanActError::digest_mismatch(format!(
            "invalid RFC 3339 time in `{s}`"
        )));
    }
    let hour: i64 = tparts[0]
        .parse()
        .map_err(|_| HumanActError::digest_mismatch(format!("invalid hour in `{s}`")))?;
    let min: i64 = tparts[1]
        .parse()
        .map_err(|_| HumanActError::digest_mismatch(format!("invalid minute in `{s}`")))?;
    let sec: i64 = tparts[2]
        .parse()
        .map_err(|_| HumanActError::digest_mismatch(format!("invalid second in `{s}`")))?;
    if !(0..=23).contains(&hour) || !(0..=59).contains(&min) || !(0..=59).contains(&sec) {
        return Err(HumanActError::digest_mismatch(format!(
            "out-of-range time in `{s}`"
        )));
    }

    let days = days_from_civil(year, month, day);
    let total_secs = days
        .checked_mul(86_400)
        .and_then(|d| d.checked_add(hour * 3600 + min * 60 + sec))
        .ok_or_else(|| HumanActError::digest_mismatch("timestamp overflow"))?;
    let micros = total_secs
        .checked_mul(1_000_000)
        .and_then(|m| m.checked_add(frac_us))
        .ok_or_else(|| HumanActError::digest_mismatch("timestamp microsecond overflow"))?;
    Ok(ForestTime::from_micros(micros))
}

fn is_leap_year(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0)
}

fn days_in_month(y: i64, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => if is_leap_year(y) { 29 } else { 28 },
        _ => 0,
    }
}

/// Howard Hinnant's exact civil-to-days algorithm (days since 1970-01-01).
fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = u64::from(month);
    let d = u64::from(day);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + (doe as i64) - 719_468
}

// ------------------------------------------------------------------------------------------------ registries/human_keys.toml

/// One `[[key]]` row of `registries/human_keys.toml` (§12.4, B3D-WP-02b-26).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HumanKeyRow {
    pub person: PersonId,
    pub key_id: Sha256,
    pub public_key: [u8; 32],
    pub worlds: Vec<String>,
    pub not_before: ForestTime,
    pub not_after: ForestTime,
}

/// Decoded `registries/human_keys.toml`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct HumanKeys {
    rows: Vec<HumanKeyRow>,
}

const HUMAN_KEY_FIELDS: [&str; 6] = [
    "person",
    "key_id",
    "public_key",
    "worlds",
    "not_before",
    "not_after",
];

const VALID_WORLDS: [&str; 4] = ["Sim", "Replay", "Shadow", "Real"];

impl HumanKeys {
    /// Construct a validated `HumanKeys` from pre-built rows (verifying `key_id == SHA-256(public_key)`
    /// and `not_before < not_after`).
    pub fn from_rows(rows: Vec<HumanKeyRow>) -> Result<Self, HumanActError> {
        for row in &rows {
            if sha256(&row.public_key) != row.key_id {
                return Err(HumanActError::digest_mismatch(
                    "HumanKeyRow key_id does not equal SHA-256(public_key)",
                ));
            }
            if row.not_before >= row.not_after {
                return Err(HumanActError::digest_mismatch(
                    "HumanKeyRow not_before must be strictly less than not_after",
                ));
            }
        }
        Ok(Self { rows })
    }

    /// Parse and validate `registries/human_keys.toml` under the §30.6 TOML subset (`527` outside
    /// subset; `218` on schema, `key_id != SHA-256(public_key)`, world name, or window errors).
    pub fn load(toml: &str) -> Result<Self, HumanActError> {
        let doc = registry::parse("registries/human_keys.toml", toml.as_bytes())
            .map_err(|e| HumanActError::toml_outside_subset(e.to_string()))?;
        for (k, _) in &doc.root.entries {
            if k != "key" {
                return Err(HumanActError::digest_mismatch(format!(
                    "unexpected top-level key `{k}` in registries/human_keys.toml"
                )));
            }
        }
        let Some(val) = doc.root.get("key") else {
            return Ok(Self { rows: Vec::new() });
        };
        let TomlValue::Array(items) = val else {
            return Err(HumanActError::digest_mismatch(
                "`key` must be a [[key]] array of tables",
            ));
        };
        let mut rows = Vec::with_capacity(items.len());
        let mut seen = BTreeSet::new();
        for (idx, item) in items.iter().enumerate() {
            let TomlValue::Table(tbl) = item else {
                return Err(HumanActError::digest_mismatch(format!(
                    "key[{idx}] must be a table"
                )));
            };
            for (k, _) in &tbl.entries {
                if !HUMAN_KEY_FIELDS.contains(&k.as_str()) {
                    return Err(HumanActError::digest_mismatch(format!(
                        "key[{idx}]: unexpected key `{k}`"
                    )));
                }
            }
            let person = match tbl.get("person") {
                Some(TomlValue::Str(s)) => PersonId::new(s.as_str())
                    .map_err(|e| HumanActError::digest_mismatch(e.to_string()))?,
                _ => {
                    return Err(HumanActError::digest_mismatch(format!(
                        "key[{idx}]: `person` must be a string"
                    )));
                }
            };
            let public_key = match tbl.get("public_key") {
                Some(TomlValue::Str(s)) => parse_hex_exact::<32>(s, "public_key")?,
                _ => {
                    return Err(HumanActError::digest_mismatch(format!(
                        "key[{idx}]: `public_key` must be 64 lowercase hex digits"
                    )));
                }
            };
            let key_id = match tbl.get("key_id") {
                Some(TomlValue::Str(s)) => Sha256(parse_hex_exact::<32>(s, "key_id")?),
                _ => {
                    return Err(HumanActError::digest_mismatch(format!(
                        "key[{idx}]: `key_id` must be 64 lowercase hex digits"
                    )));
                }
            };
            let expected_id = sha256(&public_key);
            if key_id != expected_id {
                return Err(HumanActError::digest_mismatch(format!(
                    "key[{idx}]: key_id {key_id} != SHA-256(public_key) {expected_id}"
                )));
            }
            let worlds = match tbl.get("worlds") {
                Some(TomlValue::Array(ws)) => {
                    let mut out = Vec::with_capacity(ws.len());
                    for w in ws {
                        match w {
                            TomlValue::Str(s) if VALID_WORLDS.contains(&s.as_str()) => {
                                out.push(s.clone());
                            }
                            _ => {
                                return Err(HumanActError::digest_mismatch(format!(
                                    "key[{idx}]: `worlds` must contain only WorldKind names"
                                )));
                            }
                        }
                    }
                    out
                }
                _ => {
                    return Err(HumanActError::digest_mismatch(format!(
                        "key[{idx}]: `worlds` must be an array of WorldKind names"
                    )));
                }
            };
            let not_before = match tbl.get("not_before") {
                Some(TomlValue::Str(s)) => parse_rfc3339_utc(s)?,
                _ => {
                    return Err(HumanActError::digest_mismatch(format!(
                        "key[{idx}]: `not_before` must be RFC 3339 UTC string"
                    )));
                }
            };
            let not_after = match tbl.get("not_after") {
                Some(TomlValue::Str(s)) => parse_rfc3339_utc(s)?,
                _ => {
                    return Err(HumanActError::digest_mismatch(format!(
                        "key[{idx}]: `not_after` must be RFC 3339 UTC string"
                    )));
                }
            };
            if not_before >= not_after {
                return Err(HumanActError::digest_mismatch(format!(
                    "key[{idx}]: `not_before` must be strictly before `not_after`"
                )));
            }
            if !seen.insert((person.as_str().to_owned(), key_id.0)) {
                return Err(HumanActError::digest_mismatch(format!(
                    "duplicate human key row for person `{}` and key_id {key_id}",
                    person.as_str()
                )));
            }
            rows.push(HumanKeyRow {
                person,
                key_id,
                public_key,
                worlds,
                not_before,
                not_after,
            });
        }
        Ok(Self { rows })
    }

    pub fn lookup(&self, person: &PersonId, key_id: &Sha256) -> Option<&HumanKeyRow> {
        self.rows
            .iter()
            .find(|r| r.person == *person && r.key_id == *key_id)
    }

    pub fn rows(&self) -> &[HumanKeyRow] {
        &self.rows
    }
}

// ------------------------------------------------------------------------------------------------ HumanActBody & signing bytes

/// P-8 JSON payload addressed by a `RecordKind::HumanAct` record's `body` CAS root.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HumanActBody {
    pub actor: Principal,
    pub key: Sha256,
    pub scope: Digest32,
    pub subject: Digest32,
    pub effective: ForestTime,
    pub act: String,
    pub signature: [u8; 64],
}

impl HumanActBody {
    /// Exact bytes signed by Ed25519 (B3D-WP-02b-26, B3D-WP-02b-27):
    /// `FMT-LEDGER-1/humanact` || `0x00` || P-8 JSON of `{act, effective, scope, subject}`.
    pub fn signing_bytes(&self) -> Result<Vec<u8>, HumanActError> {
        signing_bytes_for(self.scope, self.subject, self.effective, &self.act)
    }

    /// Encode this `HumanActBody` as canonical P-8 JSON bytes for storage in CAS.
    pub fn encode_p8(&self) -> Result<Vec<u8>, HumanActError> {
        let obj = Value::object([
            ("act", Value::str(self.act.as_str())),
            ("actor", self.actor.to_value()),
            ("effective", self.effective.to_value()),
            ("key", self.key.to_value()),
            ("scope", self.scope.to_value()),
            ("signature", Value::str(hex(&self.signature))),
            ("subject", self.subject.to_value()),
        ]);
        canonical::encode(&obj).map_err(|e| HumanActError::unverified(e.to_string()))
    }

    /// Decode canonical P-8 JSON bytes into `HumanActBody` (`247` on non-canonical or invalid body).
    pub fn decode_p8(bytes: &[u8]) -> Result<Self, HumanActError> {
        let val = canonical::decode(bytes).map_err(|e| HumanActError::unverified(e.to_string()))?;
        let reencoded =
            canonical::encode(&val).map_err(|e| HumanActError::unverified(e.to_string()))?;
        if reencoded != bytes {
            return Err(HumanActError::unverified(
                "HumanAct body is not canonical P-8 JSON",
            ));
        }
        let Value::Object(entries) = val else {
            return Err(HumanActError::unverified("HumanAct body must be a P-8 object"));
        };
        if entries.len() != 7 {
            return Err(HumanActError::unverified(
                "HumanAct body must contain exactly 7 fields",
            ));
        }
        let get = |k: &str| {
            entries
                .iter()
                .find(|(ek, _)| ek == k)
                .map(|(_, v)| v)
                .ok_or_else(|| HumanActError::unverified(format!("missing HumanAct field `{k}`")))
        };
        let actor = Principal::from_value(get("actor")?)
            .map_err(|e| HumanActError::unverified(e.to_string()))?;
        let key = Sha256::from_value(get("key")?)
            .map_err(|e| HumanActError::unverified(e.to_string()))?;
        let scope = Digest32::from_value(get("scope")?)
            .map_err(|e| HumanActError::unverified(e.to_string()))?;
        let subject = Digest32::from_value(get("subject")?)
            .map_err(|e| HumanActError::unverified(e.to_string()))?;
        let effective = ForestTime::from_value(get("effective")?)
            .map_err(|e| HumanActError::unverified(e.to_string()))?;
        let act = String::from_value(get("act")?)
            .map_err(|e| HumanActError::unverified(e.to_string()))?;
        let sig_hex = String::from_value(get("signature")?)
            .map_err(|e| HumanActError::unverified(e.to_string()))?;
        let signature = parse_hex_exact::<64>(&sig_hex, "signature")
            .map_err(|e| HumanActError::unverified(e.message))?;
        Ok(Self {
            actor,
            key,
            scope,
            subject,
            effective,
            act,
            signature,
        })
    }

    /// Deterministically sign a `HumanActBody` with a 32-byte synthetic Ed25519 seed (fixtures/tests).
    pub fn sign_with_seed(
        seed: &[u8; 32],
        actor: Principal,
        scope: Digest32,
        subject: Digest32,
        effective: ForestTime,
        act: impl Into<String>,
    ) -> Result<Self, HumanActError> {
        let pubkey = ed25519::public_key_from_seed(seed);
        let key = sha256(&pubkey);
        let act = act.into();
        let msg = signing_bytes_for(scope, subject, effective, &act)?;
        let signature = ed25519::sign(seed, &msg);
        Ok(Self {
            actor,
            key,
            scope,
            subject,
            effective,
            act,
            signature,
        })
    }
}

/// Unsigned `HumanAct` body (`ledger.act.body.v1`, B3D-WP-02b-27): canonical P-8 JSON with
/// exact 6 fields `{act, actor, effective, key, scope, subject}` accepted by `ledger act digest`
/// and `ledger act commit`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnsignedHumanActBody {
    pub actor: Principal,
    pub key: Sha256,
    pub scope: Digest32,
    pub subject: Digest32,
    pub effective: ForestTime,
    pub act: String,
}

impl UnsignedHumanActBody {
    /// Encode as canonical P-8 JSON bytes (`ledger.act.body.v1`).
    pub fn encode_p8(&self) -> Result<Vec<u8>, HumanActError> {
        let obj = Value::object([
            ("act", Value::str(&self.act)),
            ("actor", self.actor.to_value()),
            ("effective", self.effective.to_value()),
            ("key", self.key.to_value()),
            ("scope", self.scope.to_value()),
            ("subject", self.subject.to_value()),
        ]);
        canonical::encode(&obj).map_err(|e| HumanActError::refused(110, 2, "arg.--body", e.to_string()))
    }

    /// Strictly decode canonical P-8 JSON bytes (`FFOREST-REF-110` / exit 2 on non-canonical or malformed body).
    pub fn decode_p8(bytes: &[u8]) -> Result<Self, HumanActError> {
        let bad = |msg: String| HumanActError::refused(110, 2, "arg.--body", msg);
        let val = canonical::decode(bytes).map_err(|e| bad(e.to_string()))?;
        let reencoded = canonical::encode(&val).map_err(|e| bad(e.to_string()))?;
        if reencoded != bytes {
            return Err(bad("HumanAct body is not canonical P-8 JSON".to_owned()));
        }
        let Value::Object(entries) = val else {
            return Err(bad("HumanAct body must be a P-8 object".to_owned()));
        };
        if entries.len() != 6 {
            return Err(bad("HumanAct body must contain exactly 6 fields".to_owned()));
        }
        let get = |k: &str| {
            entries
                .iter()
                .find(|(ek, _)| ek == k)
                .map(|(_, v)| v)
                .ok_or_else(|| bad(format!("missing HumanAct field `{k}`")))
        };
        let actor = Principal::from_value(get("actor")?).map_err(|e| bad(e.to_string()))?;
        let key = Sha256::from_value(get("key")?).map_err(|e| bad(e.to_string()))?;
        let scope = Digest32::from_value(get("scope")?).map_err(|e| bad(e.to_string()))?;
        let subject = Digest32::from_value(get("subject")?).map_err(|e| bad(e.to_string()))?;
        let effective = ForestTime::from_value(get("effective")?).map_err(|e| bad(e.to_string()))?;
        let act = String::from_value(get("act")?).map_err(|e| bad(e.to_string()))?;
        Ok(Self {
            actor,
            key,
            scope,
            subject,
            effective,
            act,
        })
    }

    /// Exact bytes Ed25519 signs: `FMT-LEDGER-1/humanact || 0x00 || P-8({act, effective, scope, subject})`.
    pub fn signing_bytes(&self) -> Result<Vec<u8>, HumanActError> {
        signing_bytes_for(self.scope, self.subject, self.effective, &self.act)
    }

    /// Attach a 64-byte Ed25519 signature to form the signed CAS body for `humanact::verify`.
    pub fn with_signature(&self, signature: [u8; 64]) -> HumanActBody {
        HumanActBody {
            actor: self.actor.clone(),
            key: self.key,
            scope: self.scope,
            subject: self.subject,
            effective: self.effective,
            act: self.act.clone(),
            signature,
        }
    }
}

/// Compute the exact bytes Ed25519 signs for a `HumanAct` (backed by `ledger act digest`, B3D-WP-02b-27):
/// `FMT-LEDGER-1/humanact` || `0x00` || P-8 JSON of `{act, effective, scope, subject}`.
pub fn signing_bytes_for(
    scope: Digest32,
    subject: Digest32,
    effective: ForestTime,
    act: &str,
) -> Result<Vec<u8>, HumanActError> {
    let payload = Value::object([
        ("act", Value::str(act)),
        ("effective", effective.to_value()),
        ("scope", scope.to_value()),
        ("subject", subject.to_value()),
    ]);
    let p8 = canonical::encode(&payload).map_err(|e| HumanActError::unverified(e.to_string()))?;
    let mut msg = Vec::with_capacity(HUMANACT_SIGN_CONTEXT.len() + p8.len());
    msg.extend_from_slice(HUMANACT_SIGN_CONTEXT);
    msg.extend_from_slice(&p8);
    Ok(msg)
}

/// Derive a synthetic Ed25519 `(public_key, key_id = SHA-256(public_key))` pair from a 32-byte seed.
pub fn synthetic_keypair(seed: &[u8; 32]) -> ([u8; 32], Sha256) {
    let pk = ed25519::public_key_from_seed(seed);
    (pk, sha256(&pk))
}

fn world_name(world: &WorldKind) -> &'static str {
    match world {
        WorldKind::Sim { .. } => "Sim",
        WorldKind::Replay { .. } => "Replay",
        WorldKind::Shadow { .. } => "Shadow",
        WorldKind::Real { .. } => "Real",
    }
}

// ------------------------------------------------------------------------------------------------ Sole VerifiedHumanAct mint

/// Verify a `HumanAct` ledger record against `registries/human_keys.toml` and mint
/// `VerifiedHumanAct` (BD-063, B3D-WP-02b-26). This is the ONLY permitted mint site of
/// `VerifiedHumanAct::verified` (`xtask check-caps`).
///
/// Check order:
/// 0. `Real` world refuses `FFOREST-REF-325` (exit 7) before any key lookup until OPEN-AUTH-1.
/// 1. `record.kind == RecordKind::HumanAct` (else `247`, exit 7).
/// 2. `body_bytes` hashes to `record.body` and decodes as canonical P-8 `HumanActBody` (else `247`).
/// 3. `record.author == Some(body.actor)` and `body.actor` is `Principal::Human { person, .. }` (else `247`).
/// 4. `keys` contains a row with `person` and `key_id == body.key` (else `247`).
/// 5. Row's `worlds` includes `world`, and `row.not_before <= body.effective < row.not_after` (else `247`).
/// 6. Ed25519 signature verifies over `FMT-LEDGER-1/humanact || NUL || P-8({scope, subject, effective, act})`
///    under `row.public_key` (else `247`).
pub fn verify(
    record: &LedgerRecord,
    body_bytes: &[u8],
    keys: &HumanKeys,
    world: &WorldKind,
) -> Result<VerifiedHumanAct, HumanActError> {
    // 0. Real-world gate BEFORE any key lookup (OPEN-AUTH-1).
    if matches!(world, WorldKind::Real { .. }) {
        return Err(HumanActError::real_world_325(
            "Real-world HumanAct is refused with 325 until OPEN-AUTH-1 closes",
        ));
    }

    // 1. RecordKind::HumanAct
    if record.kind != RecordKind::HumanAct {
        return Err(HumanActError::unverified(format!(
            "expected RecordKind::HumanAct, got {}",
            record.kind.kind_name()
        )));
    }

    // 2. Body digest binding + P-8 decode
    let computed_root =
        cas::root(body_bytes).map_err(|e| HumanActError::unverified(e.to_string()))?;
    if computed_root != record.body {
        return Err(HumanActError::unverified(format!(
            "HumanAct body CAS root {computed_root} does not match record.body {}",
            record.body
        )));
    }
    let body = HumanActBody::decode_p8(body_bytes)?;

    // 3. author == actor == Principal::Human { person, .. }
    let Some(author) = &record.author else {
        return Err(HumanActError::unverified("HumanAct record lacks author"));
    };
    if author != &body.actor {
        return Err(HumanActError::unverified(
            "HumanAct record.author differs from HumanAct.actor",
        ));
    }
    let Principal::Human { person, .. } = &body.actor else {
        return Err(HumanActError::unverified(
            "HumanAct actor must be Principal::Human",
        ));
    };

    // 4. Key row lookup
    let Some(row) = keys.lookup(person, &body.key) else {
        return Err(HumanActError::unverified(format!(
            "no registries/human_keys.toml row for person `{}` and key_id {}",
            person.as_str(),
            body.key
        )));
    };

    // 5. World and half-open validity window [not_before, not_after)
    let wname = world_name(world);
    if !row.worlds.iter().any(|w| w == wname) {
        return Err(HumanActError::unverified(format!(
            "key {} for person `{}` is not permitted in world `{wname}`",
            row.key_id,
            person.as_str()
        )));
    }
    if body.effective < row.not_before || body.effective >= row.not_after {
        return Err(HumanActError::unverified(format!(
            "HumanAct effective {} lies outside key validity window [{}, {})",
            body.effective.as_micros(),
            row.not_before.as_micros(),
            row.not_after.as_micros()
        )));
    }

    // 6. Ed25519 signature over `FMT-LEDGER-1/humanact || NUL || P-8({scope, subject, effective, act})`
    let msg = body.signing_bytes()?;
    if !ed25519::verify(&row.public_key, &msg, &body.signature) {
        return Err(HumanActError::unverified(
            "HumanAct Ed25519 signature verification failed",
        ));
    }

    // 7. Mint VerifiedHumanAct (sole permitted site under xtask check-caps).
    let act_id = HumanActId(
        record
            .digest()
            .map_err(|e| HumanActError::unverified(e.to_string()))?,
    );
    Ok(VerifiedHumanAct::verified(
        act_id,
        body.actor,
        body.scope,
    ))
}

/// Convenience wrapper reading the CAS body for `record.body` and running [`verify`].
pub fn verify_from_cas(
    record: &LedgerRecord,
    cas: &CasStore,
    keys: &HumanKeys,
    world: &WorldKind,
    max_body_bytes: u64,
) -> Result<VerifiedHumanAct, HumanActError> {
    if matches!(world, WorldKind::Real { .. }) {
        return Err(HumanActError::real_world_325(
            "Real-world HumanAct is refused with 325 until OPEN-AUTH-1 closes",
        ));
    }
    let bytes = cas
        .get(record.body, max_body_bytes)
        .map_err(|e| HumanActError::unverified(e.to_string()))?;
    verify(record, &bytes, keys, world)
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(DIGITS[(b >> 4) as usize] as char);
        out.push(DIGITS[(b & 0x0f) as usize] as char);
    }
    out
}

fn parse_hex_exact<const N: usize>(s: &str, field: &str) -> Result<[u8; N], HumanActError> {
    if s.len() != N * 2 || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(HumanActError::digest_mismatch(format!(
            "`{field}` must be {} lowercase hex digits",
            N * 2
        )));
    }
    let mut out = [0u8; N];
    for i in 0..N {
        out[i] = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16)
            .map_err(|_| HumanActError::digest_mismatch(format!("invalid hex in `{field}`")))?;
    }
    Ok(out)
}

#[cfg(test)]
#[path = "humanact/tests.rs"]
mod tests;
