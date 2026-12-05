//! `FMT-ASK-1` (`registries/upstream_asks.toml`, §34.4) std reader and `substrate ask list` leaf
//! (BD-821; B3D-WP-14-40, B3D-WP-14-47 (1), (5)).
//!
//! Pure K0 module over `fforest-core::registry` (§30.6 TOML subset) and `fforest-core::canonical`
//! (P-8 JSON). Refuses `FFOREST-REF-527` (exit 8) outside the TOML subset and `FFOREST-REF-218`
//! (exit 8) on any malformed row or duplicate ask id.

use std::collections::BTreeSet;

use fforest_core::canonical::{self, Value, obj};
use fforest_core::refusal::{REF_218, REF_527, Refusal};
use fforest_core::registry::{self, Document, Table, Value as TomlValue};

use super::reader::make_refusal;

pub const UPSTREAM_ASKS_PATH: &str = "registries/upstream_asks.toml";

const ALLOWED_REPOS: [&str; 7] = ["FSIM", "FSCI", "FSQL", "FMCP", "ASUP", "FA", "SUITE"];
const ALLOWED_NEEDED: [&str; 6] = ["M0", "M1", "M2", "M3", "M4", "none"];
const ALLOWED_STATUS: [&str; 4] = ["Drafted", "Sent", "Landed", "Declined"];
const ALLOWED_KEYS: [&str; 10] = [
    "id",
    "target",
    "request",
    "anchor",
    "fallback",
    "needed",
    "status",
    "patch_sha256",
    "sent",
    "landed_rev",
];

/// One decoded `[[ask]]` row from `FMT-ASK-1` (`registries/upstream_asks.toml`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AskRow {
    pub id: String,
    pub target: String,
    pub request: String,
    pub anchor: String,
    pub fallback: String,
    pub needed: String,
    pub status: String,
    pub patch_sha256: Option<String>,
    pub sent: Option<String>,
    pub landed_rev: Option<String>,
}

fn sanitize(raw: &str) -> String {
    let s: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '-') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if s.is_empty() { "_".to_owned() } else { s }
}

fn ref_218(id: &str, field: &str) -> Refusal {
    make_refusal(
        REF_218,
        &format!("ask/id={}/field={}", sanitize(id), sanitize(field)),
    )
}

fn is_lower_hex(s: &str, len: usize) -> bool {
    s.len() == len
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn is_valid_ask_id(id: &str) -> bool {
    let Some(rest) = id.strip_prefix("UA-") else {
        return false;
    };
    let Some((repo, num)) = rest.split_once('-') else {
        return false;
    };
    ALLOWED_REPOS.contains(&repo)
        && !num.is_empty()
        && !num.starts_with('0')
        && num.bytes().all(|b| b.is_ascii_digit())
}

fn is_rfc3339_utc(s: &str) -> bool {
    let Some(core) = s.strip_suffix('Z') else {
        return false;
    };
    let Some((date, time_full)) = core.split_once('T') else {
        return false;
    };
    let (time, frac) = match time_full.split_once('.') {
        Some((t, f)) => (t, Some(f)),
        None => (time_full, None),
    };
    let d: Vec<&str> = date.split('-').collect();
    let t: Vec<&str> = time.split(':').collect();
    if d.len() != 3 || t.len() != 3 {
        return false;
    }
    let ok_d = d[0].len() == 4
        && d[1].len() == 2
        && d[2].len() == 2
        && d.iter().all(|p| p.bytes().all(|b| b.is_ascii_digit()));
    let ok_t = t[0].len() == 2
        && t[1].len() == 2
        && t[2].len() == 2
        && t.iter().all(|p| p.bytes().all(|b| b.is_ascii_digit()));
    let ok_f = frac.is_none_or(|f| !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()));
    ok_d && ok_t && ok_f
}

/// Strictly decode `FMT-ASK-1` bytes using the §30.6 TOML subset.
///
/// Refuses `FFOREST-REF-527` (exit 8) outside the TOML subset and `FFOREST-REF-218` (exit 8)
/// naming `id` and `field` on any malformed row or duplicate `id` (B3D-WP-14-40).
pub fn decode_asks_toml(bytes: &[u8]) -> Result<Vec<AskRow>, Refusal> {
    let doc = registry::parse(UPSTREAM_ASKS_PATH, bytes)
        .map_err(|_| make_refusal(REF_527, "registry/upstream_asks"))?;

    let mut rows = Vec::new();
    let mut seen_ids = BTreeSet::new();

    for (key, val) in &doc.root.entries {
        if key != "ask" {
            return Err(ref_218("root", key));
        }
        let TomlValue::Array(items) = val else {
            return Err(ref_218("root", "ask"));
        };
        for (idx, item) in items.iter().enumerate() {
            let row_label = format!("row_{}", idx + 1);
            let TomlValue::Table(t) = item else {
                return Err(ref_218(&row_label, "ask"));
            };
            let id_hint = match t.get("id") {
                Some(TomlValue::Str(s)) if !s.is_empty() => s.as_str(),
                _ => row_label.as_str(),
            };
            for (k, _) in &t.entries {
                if !ALLOWED_KEYS.contains(&k.as_str()) {
                    return Err(ref_218(id_hint, k));
                }
            }
            let req_str = |field: &str| -> Result<String, Refusal> {
                match t.get(field) {
                    Some(TomlValue::Str(s)) if !s.is_empty() => Ok(s.clone()),
                    _ => Err(ref_218(id_hint, field)),
                }
            };
            let opt_str = |field: &str| -> Result<Option<String>, Refusal> {
                match t.get(field) {
                    None => Ok(None),
                    Some(TomlValue::Str(s)) if !s.is_empty() => Ok(Some(s.clone())),
                    Some(_) => Err(ref_218(id_hint, field)),
                }
            };

            let id = req_str("id")?;
            if !is_valid_ask_id(&id) {
                return Err(ref_218(&id, "id"));
            }
            if !seen_ids.insert(id.clone()) {
                return Err(ref_218(&id, "id"));
            }
            let target = req_str("target")?;
            let request = req_str("request")?;
            let anchor = req_str("anchor")?;
            let fallback = req_str("fallback")?;
            let needed = req_str("needed")?;
            if !ALLOWED_NEEDED.contains(&needed.as_str()) {
                return Err(ref_218(&id, "needed"));
            }
            let status = req_str("status")?;
            if !ALLOWED_STATUS.contains(&status.as_str()) {
                return Err(ref_218(&id, "status"));
            }
            let patch_sha256 = opt_str("patch_sha256")?;
            if let Some(h) = &patch_sha256
                && !is_lower_hex(h, 64)
            {
                return Err(ref_218(&id, "patch_sha256"));
            }
            let sent = opt_str("sent")?;
            if let Some(ts) = &sent
                && !is_rfc3339_utc(ts)
            {
                return Err(ref_218(&id, "sent"));
            }
            let landed_rev = opt_str("landed_rev")?;
            if let Some(rev) = &landed_rev
                && !(is_lower_hex(rev, 40) || is_lower_hex(rev, 64))
            {
                return Err(ref_218(&id, "landed_rev"));
            }

            rows.push(AskRow {
                id,
                target,
                request,
                anchor,
                fallback,
                needed,
                status,
                patch_sha256,
                sent,
                landed_rev,
            });
        }
    }

    Ok(rows)
}

/// Re-encode `AskRow`s into canonical `FMT-ASK-1` TOML bytes (`registry::to_canonical`).
pub fn encode_asks_canonical(rows: &[AskRow]) -> Vec<u8> {
    let mut doc = Document::default();
    if !rows.is_empty() {
        let items = rows
            .iter()
            .map(|r| {
                let mut t = Table::default();
                t.entries
                    .push(("id".to_owned(), TomlValue::Str(r.id.clone())));
                t.entries
                    .push(("target".to_owned(), TomlValue::Str(r.target.clone())));
                t.entries
                    .push(("request".to_owned(), TomlValue::Str(r.request.clone())));
                t.entries
                    .push(("anchor".to_owned(), TomlValue::Str(r.anchor.clone())));
                t.entries
                    .push(("fallback".to_owned(), TomlValue::Str(r.fallback.clone())));
                t.entries
                    .push(("needed".to_owned(), TomlValue::Str(r.needed.clone())));
                t.entries
                    .push(("status".to_owned(), TomlValue::Str(r.status.clone())));
                if let Some(h) = &r.patch_sha256 {
                    t.entries
                        .push(("patch_sha256".to_owned(), TomlValue::Str(h.clone())));
                }
                if let Some(s) = &r.sent {
                    t.entries.push(("sent".to_owned(), TomlValue::Str(s.clone())));
                }
                if let Some(rev) = &r.landed_rev {
                    t.entries
                        .push(("landed_rev".to_owned(), TomlValue::Str(rev.clone())));
                }
                TomlValue::Table(t)
            })
            .collect();
        doc.root
            .entries
            .push(("ask".to_owned(), TomlValue::Array(items)));
    }
    registry::to_canonical(&doc)
}

/// M0 leaf for `fforest substrate ask list --repo <repo>` (B3D-WP-14-47 (1)).
///
/// Returns canonical P-8 JSON bytes listing every `FMT-ASK-1` row whose `target == repo`,
/// in register order, carrying `id`, `target`, `request`, `anchor`, `fallback`, `needed`,
/// `status`, and optional `patch_sha256`, `sent`, `landed_rev`.
pub fn ask_list(asks_toml_bytes: &[u8], repo: &str) -> Result<Vec<u8>, Refusal> {
    let all = decode_asks_toml(asks_toml_bytes)?;
    let mut filtered = Vec::new();
    for r in &all {
        if r.target != repo {
            continue;
        }
        let mut fields = vec![
            ("anchor", Value::str(&r.anchor)),
            ("fallback", Value::str(&r.fallback)),
            ("id", Value::str(&r.id)),
            ("needed", Value::str(&r.needed)),
            ("request", Value::str(&r.request)),
            ("status", Value::str(&r.status)),
            ("target", Value::str(&r.target)),
        ];
        if let Some(h) = &r.patch_sha256 {
            fields.push(("patch_sha256", Value::str(h)));
        }
        if let Some(s) = &r.sent {
            fields.push(("sent", Value::str(s)));
        }
        if let Some(rev) = &r.landed_rev {
            fields.push(("landed_rev", Value::str(rev)));
        }
        filtered.push(obj(fields));
    }
    let root = obj([
        ("asks", Value::Array(filtered)),
        ("repo", Value::str(repo)),
    ]);
    Ok(canonical::encode(&root)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::embedded_corpus;

    #[test]
    fn ask_list_frankensim_rows_and_other_repo_filter() {
        let bytes = ask_list(embedded_corpus::UPSTREAM_ASKS_TOML, "frankensim").unwrap();
        let val = canonical::decode(&bytes).unwrap();
        assert_eq!(val.get("repo").and_then(Value::as_str), Some("frankensim"));
        let asks = val.get("asks").and_then(Value::as_array).unwrap();
        assert_eq!(asks.len(), 13);
        for (i, a) in asks.iter().enumerate() {
            assert_eq!(
                a.get("id").and_then(Value::as_str),
                Some(format!("UA-FSIM-{}", i + 1).as_str())
            );
            assert_eq!(a.get("status").and_then(Value::as_str), Some("Drafted"));
            assert!(
                a.get("fallback")
                    .and_then(Value::as_str)
                    .is_some_and(|s| !s.is_empty())
            );
        }

        let fsci_bytes = ask_list(embedded_corpus::UPSTREAM_ASKS_TOML, "frankenscipy").unwrap();
        let fsci_val = canonical::decode(&fsci_bytes).unwrap();
        let fsci_asks = fsci_val.get("asks").and_then(Value::as_array).unwrap();
        assert_eq!(fsci_asks.len(), 3);
        assert_eq!(
            fsci_asks[0].get("id").and_then(Value::as_str),
            Some("UA-FSCI-1")
        );
    }

    #[test]
    fn ask_list_roundtrip_fmt_ask_1_golden() {
        let rows = decode_asks_toml(embedded_corpus::UPSTREAM_ASKS_TOML).unwrap();
        let reencoded = encode_asks_canonical(&rows);
        // Strip leading comment header lines from the committed file and compare byte-for-byte.
        let committed_doc = registry::parse(UPSTREAM_ASKS_PATH, embedded_corpus::UPSTREAM_ASKS_TOML)
            .expect("parse committed");
        let committed_canon = registry::to_canonical(&committed_doc);
        assert_eq!(reencoded, committed_canon);
    }

    #[test]
    fn ask_list_malformed_row_refuses_218_and_inline_table_527() {
        // Wrong type for needed (integer instead of string) refuses 218.
        let bad_type = b"\
[[ask]]
id = \"UA-FSIM-1\"
target = \"frankensim\"
request = \"pack P1\"
anchor = \"32.1\"
fallback = \"twin\"
needed = 1
status = \"Drafted\"
";
        let err = ask_list(bad_type, "frankensim").unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);

        // Duplicate id refuses 218.
        let dup = b"\
[[ask]]
id = \"UA-FSIM-1\"
target = \"frankensim\"
request = \"pack P1\"
anchor = \"32.1\"
fallback = \"twin\"
needed = \"M1\"
status = \"Drafted\"

[[ask]]
id = \"UA-FSIM-1\"
target = \"frankensim\"
request = \"pack P1 dup\"
anchor = \"32.1\"
fallback = \"twin\"
needed = \"M1\"
status = \"Drafted\"
";
        let err_dup = ask_list(dup, "frankensim").unwrap_err();
        assert_eq!(err_dup.code(), REF_218);
        assert_eq!(err_dup.exit().0, 8);

        // Inline table outside §30.6 subset refuses 527.
        let inline = b"[[ask]]\nid = { raw = \"UA-FSIM-1\" }\n";
        let err_sub = ask_list(inline, "frankensim").unwrap_err();
        assert_eq!(err_sub.code(), REF_527);
        assert_eq!(err_sub.exit().0, 8);
    }
}
