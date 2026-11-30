//! FMT-DRIFT-1 quarterly drift records (§30.6 P-6, B3D-WP-00-21): the record and probe shapes and their
//! verification. BD-018 freezes them for the `fforest substrate drift record` row (its output_schema) and checks a
//! record against its probe: `SiblingMove` rows strictly sorted by (row, kind, from, to, anchor), the same moves as
//! the probe, and `probe` = `derive_key("FMT-DRIFT-1/probe")` over the P-8 probe JSON
//! `{"host", "moves", "scope", "toolchain"}`. BD-019's `xtask substrate-probe` ([`probe`]) writes the records.
//!
//! P-8 shapes (decided here; BD-019 writes the same bytes): a move is
//! `{"anchor","from","kind","row","to"}` in the probe and adds `"decision"` in the record; a decision is externally
//! tagged, `{"NoOp":{"reason"}}` or `{"RePin":{"gates","reason","rows"}}`; a scope entry is `[row id, pin string]`;
//! `probe` is lowercase hex. Every defect is FFOREST-REF-218 DigestMismatch (exit 8).

use std::collections::BTreeMap;

use crate::blake3;
use crate::p8::{self, Value};

/// The BLAKE3 derive-key context of the probe digest.
pub const PROBE_DOMAIN: &str = "FMT-DRIFT-1/probe";

spelled_enum!(
    /// §30.6 `MoveKind`.
    MoveKind {
        NewTag,
        RetargetedTag,
        RuntimeIdChanged,
        ToolchainChanged,
        LicenceChanged,
        LiftBlob,
        CardBlob,
        WorkerEdgeChanged,
        PinUnreachable,
    }
);

/// §30.6 `DriftDecision`; `gates` are GateRecordIds (lowercase hex).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DriftDecision {
    NoOp {
        reason: String,
    },
    RePin {
        rows: Vec<String>,
        gates: Vec<String>,
        reason: String,
    },
}

/// The probed part of a move. Moves sort by (row, kind, from, to, anchor): strings in byte order, `kind` in §30.6
/// enum order (BD-019).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveKey {
    pub row: String,
    pub kind: String,
    pub from: String,
    pub to: String,
    pub anchor: String,
}

impl MoveKey {
    fn order(&self) -> (&str, Option<MoveKind>, &str, &str, &str) {
        (
            &self.row,
            MoveKind::parse(&self.kind),
            &self.from,
            &self.to,
            &self.anchor,
        )
    }
}

impl Ord for MoveKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.order()
            .cmp(&other.order())
            .then_with(|| self.kind.cmp(&other.kind))
    }
}

impl PartialOrd for MoveKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// §30.6 `SiblingMove`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiblingMove {
    pub key: MoveKey,
    pub kind: MoveKind,
    pub decision: DriftDecision,
}

/// The P-8 probe: what the digest binds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Probe {
    pub host: String,
    pub moves: Vec<MoveKey>,
    pub scope: Vec<(String, String)>,
    pub toolchain: String,
}

/// §30.6 `DriftRecord`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriftRecord {
    pub quarter: u16,
    pub at: String,
    pub probe: [u8; 32],
    pub moves: Vec<SiblingMove>,
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn key_json(k: &MoveKey) -> Vec<(&'static str, Value)> {
    vec![
        ("anchor", Value::str(&k.anchor)),
        ("from", Value::str(&k.from)),
        ("kind", Value::str(&k.kind)),
        ("row", Value::str(&k.row)),
        ("to", Value::str(&k.to)),
    ]
}

fn strs(v: &[String]) -> Value {
    Value::Array(v.iter().map(Value::str).collect())
}

/// The P-8 probe JSON.
pub fn probe_json(p: &Probe) -> Value {
    Value::object([
        ("host", Value::str(&p.host)),
        (
            "moves",
            Value::Array(p.moves.iter().map(|k| Value::object(key_json(k))).collect()),
        ),
        (
            "scope",
            Value::Array(
                p.scope
                    .iter()
                    .map(|(r, pin)| Value::Array(vec![Value::str(r), Value::str(pin)]))
                    .collect(),
            ),
        ),
        ("toolchain", Value::str(&p.toolchain)),
    ])
}

/// `derive_key("FMT-DRIFT-1/probe")` over the P-8 probe JSON.
pub fn probe_digest(p: &Probe) -> [u8; 32] {
    let bytes = p8::encode(&probe_json(p)).expect("probe JSON holds strings only");
    *blake3::hash_domain(PROBE_DOMAIN, &bytes).as_bytes()
}

fn decision_json(d: &DriftDecision) -> Value {
    match d {
        DriftDecision::NoOp { reason } => {
            Value::object([("NoOp", Value::object([("reason", Value::str(reason))]))])
        }
        DriftDecision::RePin {
            rows,
            gates,
            reason,
        } => Value::object([(
            "RePin",
            Value::object([
                ("gates", strs(gates)),
                ("reason", Value::str(reason)),
                ("rows", strs(rows)),
            ]),
        )]),
    }
}

/// The record's P-8 JSON.
pub fn record_json(r: &DriftRecord) -> Value {
    Value::object([
        ("at", Value::str(&r.at)),
        (
            "moves",
            Value::Array(
                r.moves
                    .iter()
                    .map(|m| {
                        let mut pairs = key_json(&m.key);
                        pairs.push(("decision", decision_json(&m.decision)));
                        Value::object(pairs)
                    })
                    .collect(),
            ),
        ),
        ("probe", Value::str(hex(&r.probe))),
        ("quarter", Value::Int(i128::from(r.quarter))),
    ])
}

// ------------------------------------------------------------------------------------------------ decoding

fn object<'a>(
    v: &'a Value,
    keys: &[&str],
    what: &str,
) -> Result<&'a BTreeMap<String, Value>, String> {
    let Some(o) = v.as_object() else {
        return Err(format!("{what} is not an object"));
    };
    let have: Vec<&str> = o.keys().map(String::as_str).collect();
    let mut want: Vec<&str> = keys.to_vec();
    want.sort_unstable();
    if have != want {
        return Err(format!(
            "{what} has keys [{}], FMT-DRIFT-1 gives [{}]",
            have.join(", "),
            want.join(", ")
        ));
    }
    Ok(o)
}

fn string(o: &BTreeMap<String, Value>, k: &str, what: &str) -> Result<String, String> {
    o.get(k)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("{what} `{k}` is not a string"))
}

fn string_list(o: &BTreeMap<String, Value>, k: &str, what: &str) -> Result<Vec<String>, String> {
    let Some(items) = o.get(k).and_then(Value::as_array) else {
        return Err(format!("{what} `{k}` is not an array"));
    };
    items
        .iter()
        .map(|i| {
            i.as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("{what} `{k}` holds a non-string"))
        })
        .collect()
}

fn move_key(o: &BTreeMap<String, Value>, what: &str) -> Result<(MoveKey, MoveKind), String> {
    let kind_s = string(o, "kind", what)?;
    let kind = MoveKind::parse(&kind_s)
        .ok_or_else(|| format!("{what} `kind` {kind_s:?} is not a MoveKind"))?;
    Ok((
        MoveKey {
            row: string(o, "row", what)?,
            kind: kind_s,
            from: string(o, "from", what)?,
            to: string(o, "to", what)?,
            anchor: string(o, "anchor", what)?,
        },
        kind,
    ))
}

fn p8_value(bytes: &[u8], what: &str) -> Result<Value, String> {
    p8::decode(bytes).map_err(|e| format!("{what}: {e}"))
}

/// Decode a P-8 probe document (canonical bytes, exact keys).
pub fn decode_probe(bytes: &[u8]) -> Result<Probe, String> {
    let v = p8_value(bytes, "probe")?;
    let o = object(&v, &["host", "moves", "scope", "toolchain"], "probe")?;
    let mut moves = Vec::new();
    for (i, m) in o["moves"]
        .as_array()
        .ok_or("probe `moves` is not an array")?
        .iter()
        .enumerate()
    {
        let what = format!("probe move {}", i + 1);
        moves.push(
            move_key(
                object(m, &["anchor", "from", "kind", "row", "to"], &what)?,
                &what,
            )?
            .0,
        );
    }
    let mut scope = Vec::new();
    for (i, s) in o["scope"]
        .as_array()
        .ok_or("probe `scope` is not an array")?
        .iter()
        .enumerate()
    {
        match s.as_array() {
            Some([Value::Str(r), Value::Str(p)]) => scope.push((r.clone(), p.clone())),
            _ => {
                return Err(format!(
                    "probe scope entry {} is not [row id, pin string]",
                    i + 1
                ));
            }
        }
    }
    Ok(Probe {
        host: string(o, "host", "probe")?,
        moves,
        scope,
        toolchain: string(o, "toolchain", "probe")?,
    })
}

fn decode_decision(v: &Value, what: &str) -> Result<DriftDecision, String> {
    let o = v
        .as_object()
        .ok_or_else(|| format!("{what} `decision` is not an object"))?;
    match o.iter().next() {
        Some((tag, body)) if o.len() == 1 && tag == "NoOp" => {
            let b = object(body, &["reason"], &format!("{what} NoOp"))?;
            Ok(DriftDecision::NoOp {
                reason: string(b, "reason", what)?,
            })
        }
        Some((tag, body)) if o.len() == 1 && tag == "RePin" => {
            let b = object(body, &["gates", "reason", "rows"], &format!("{what} RePin"))?;
            Ok(DriftDecision::RePin {
                rows: string_list(b, "rows", what)?,
                gates: string_list(b, "gates", what)?,
                reason: string(b, "reason", what)?,
            })
        }
        _ => Err(format!(
            "{what} `decision` is not {{\"NoOp\":…}} or {{\"RePin\":…}}"
        )),
    }
}

/// Decode a P-8 FMT-DRIFT-1 record (canonical bytes, exact keys).
pub fn decode_record(bytes: &[u8]) -> Result<DriftRecord, String> {
    let v = p8_value(bytes, "record")?;
    let o = object(&v, &["at", "moves", "probe", "quarter"], "record")?;
    let probe_hex = string(o, "probe", "record")?;
    let probe = hex_32(&probe_hex)
        .ok_or_else(|| format!("record `probe` {probe_hex:?} is not 64 lowercase hex digits"))?;
    let quarter = o["quarter"]
        .as_int()
        .and_then(|q| u16::try_from(q).ok())
        .ok_or("record `quarter` is not an integer in 0..=65535")?;
    let mut moves = Vec::new();
    for (i, m) in o["moves"]
        .as_array()
        .ok_or("record `moves` is not an array")?
        .iter()
        .enumerate()
    {
        let what = format!("record move {}", i + 1);
        let mo = object(
            m,
            &["anchor", "decision", "from", "kind", "row", "to"],
            &what,
        )?;
        let (key, kind) = move_key(mo, &what)?;
        moves.push(SiblingMove {
            key,
            kind,
            decision: decode_decision(&mo["decision"], &what)?,
        });
    }
    Ok(DriftRecord {
        quarter,
        at: string(o, "at", "record")?,
        probe,
        moves,
    })
}

fn hex_32(s: &str) -> Option<[u8; 32]> {
    if s.len() != 64
        || !s
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}

/// `YYYY-MM-DDTHH:MM:SSZ`, RFC 3339 UTC to the second.
fn is_utc_second(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 20
        && b.iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            10 => *c == b'T',
            13 | 16 => *c == b':',
            19 => *c == b'Z',
            _ => c.is_ascii_digit(),
        })
}

/// The defects of `record` against the probe it came from (empty when it verifies).
pub fn verify(record: &DriftRecord, probe: &Probe) -> Vec<String> {
    let mut out = Vec::new();
    let keys: Vec<&MoveKey> = record.moves.iter().map(|m| &m.key).collect();
    for (i, w) in keys.windows(2).enumerate() {
        if w[0] >= w[1] {
            out.push(format!(
                "record moves {} and {} are not strictly sorted by (row, kind, from, to, anchor): ({}) then ({})",
                i + 1,
                i + 2,
                show(w[0]),
                show(w[1])
            ));
        }
    }
    for (i, w) in probe.moves.windows(2).enumerate() {
        if w[0] >= w[1] {
            out.push(format!(
                "probe moves {} and {} are not strictly sorted by (row, kind, from, to, anchor)",
                i + 1,
                i + 2
            ));
        }
    }
    for (i, w) in probe.scope.windows(2).enumerate() {
        if w[0] >= w[1] {
            out.push(format!(
                "probe scope entries {} and {} are not strictly sorted",
                i + 1,
                i + 2
            ));
        }
    }
    if keys.len() != probe.moves.len() || keys.iter().zip(&probe.moves).any(|(a, b)| *a != b) {
        out.push(format!(
            "the record's {} moves are not the probe's {} moves",
            keys.len(),
            probe.moves.len()
        ));
    }
    let want = probe_digest(probe);
    if record.probe != want {
        out.push(format!(
            "record `probe` is {}, derive_key(\"{PROBE_DOMAIN}\") of the P-8 probe JSON is {}",
            hex(&record.probe),
            hex(&want)
        ));
    }
    if record.quarter == 0 {
        out.push("record `quarter` is 0 (quarters count from 1)".to_owned());
    }
    if !is_utc_second(&record.at) {
        out.push(format!(
            "record `at` {:?} is not RFC 3339 UTC to the second (`…Z`)",
            record.at
        ));
    }
    out
}

fn show(k: &MoveKey) -> String {
    format!("{}, {}, {}, {}, {}", k.row, k.kind, k.from, k.to, k.anchor)
}

pub mod probe;
pub use probe::gate_measure;

#[cfg(test)]
mod tests;
