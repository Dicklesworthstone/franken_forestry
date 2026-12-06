//! `FMT-MIRROR-ID-1` publisher contact registry reader (`registries/mirror_identity.toml`;
//! §33.7–§33.8, `BD-098`, B3D-WP-03-30).
//!
//! `user_agent` is optional in the committed repository file because only the owner sets the
//! real contact identity on the data host. A contact row with `user_agent: None` parses cleanly
//! and causes `mirror::capture` to leave that publisher's fetches `Pending` (`FFOREST-REF-268`)
//! without issuing any network request.

use std::collections::BTreeSet;

use fforest_core::refusal::{REF_218, REF_527, Refusal};
use fforest_core::registry::{self, Value as TomlValue};

const ALLOWED_KEYS: [&str; 4] = [
    "publisher",
    "user_agent",
    "redirect_hosts",
    "max_requests_per_s",
];

fn ref218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("owned refusal 218")
}

fn ref527(loc: &str) -> Refusal {
    Refusal::at(REF_527, loc).expect("owned refusal 527")
}

/// One `[[contact]]` row from `registries/mirror_identity.toml` (`FMT-MIRROR-ID-1`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MirrorContact {
    pub publisher: String,
    /// `None` when owner has not yet set a contact `User-Agent` (leaves fetches Pending/268).
    pub user_agent: Option<String>,
    /// Exact redirect target hosts permitted; empty means zero redirects followed.
    pub redirect_hosts: Vec<String>,
    /// Aggregate per-publisher cap in requests/second (defaults to `1` when unset).
    pub max_requests_per_s: u32,
}

impl MirrorContact {
    /// Returns the non-empty configured `User-Agent`, or `None` if unset/blank.
    pub fn configured_user_agent(&self) -> Option<&str> {
        self.user_agent
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }
}

/// Decode `registries/mirror_identity.toml` under the strict §30.6 TOML subset.
///
/// - Constructs outside §30.6 refuse `FFOREST-REF-527` (exit 8).
/// - Unknown top-level or row keys, duplicate `publisher`, empty `publisher`/`redirect_hosts`
///   elements, or `max_requests_per_s == 0` refuse `FFOREST-REF-218` (exit 8).
pub fn decode_mirror_identity_toml(bytes: &[u8]) -> Result<Vec<MirrorContact>, Refusal> {
    let doc = registry::parse("registries/mirror_identity.toml", bytes)
        .map_err(|_| ref527("mirror_identity.subset"))?;
    for (k, _) in &doc.root.entries {
        if k != "contact" {
            return Err(ref218(&format!("mirror_identity.root.{k}")));
        }
    }
    let items: &[TomlValue] = match doc.root.get("contact") {
        None => &[],
        Some(TomlValue::Array(arr)) => arr,
        Some(_) => return Err(ref218("mirror_identity.contact")),
    };
    let mut seen = BTreeSet::new();
    let mut out = Vec::with_capacity(items.len());
    for (idx, item) in items.iter().enumerate() {
        let loc = format!("mirror_identity.row_{idx}");
        let TomlValue::Table(table) = item else {
            return Err(ref218(&loc));
        };
        for (k, _) in &table.entries {
            if !ALLOWED_KEYS.contains(&k.as_str()) {
                return Err(ref218(&format!("{loc}.{k}")));
            }
        }
        let publisher = match table.get("publisher") {
            Some(TomlValue::Str(s)) if !s.trim().is_empty() => s.clone(),
            _ => return Err(ref218(&format!("{loc}.publisher"))),
        };
        if !seen.insert(publisher.clone()) {
            return Err(ref218(&format!("{loc}.duplicate_publisher")));
        }
        let user_agent = match table.get("user_agent") {
            None => None,
            Some(TomlValue::Str(s)) if !s.trim().is_empty() => Some(s.clone()),
            Some(_) => return Err(ref218(&format!("{loc}.user_agent"))),
        };
        let redirect_hosts = match table.get("redirect_hosts") {
            None => Vec::new(),
            Some(TomlValue::Array(arr)) => {
                let mut hosts = Vec::with_capacity(arr.len());
                for h in arr {
                    match h {
                        TomlValue::Str(s) if !s.trim().is_empty() => {
                            hosts.push(s.to_ascii_lowercase());
                        }
                        _ => return Err(ref218(&format!("{loc}.redirect_hosts"))),
                    }
                }
                hosts
            }
            Some(_) => return Err(ref218(&format!("{loc}.redirect_hosts"))),
        };
        let max_requests_per_s = match table.get("max_requests_per_s") {
            None => 1,
            Some(TomlValue::Int(n)) if *n >= 1 => {
                let v = u32::try_from(*n).map_err(|_| ref218(&format!("{loc}.max_requests_per_s")))?;
                if publisher.eq_ignore_ascii_case("sec") && v > 10 {
                    return Err(ref218(&format!("{loc}.sec_rate_cap")));
                }
                v
            }
            Some(_) => return Err(ref218(&format!("{loc}.max_requests_per_s"))),
        };
        out.push(MirrorContact {
            publisher,
            user_agent,
            redirect_hosts,
            max_requests_per_s,
        });
    }
    Ok(out)
}

/// Extract the `<publisher>` prefix from a `source_id` (`<publisher>.<series>[.<region>][.<vintage>]`).
pub fn publisher_of(source_id: &str) -> &str {
    source_id.split('.').next().unwrap_or(source_id)
}

/// Find the declared contact row for `source_id` (by exact `<publisher>` prefix).
pub fn resolve_contact<'a>(
    contacts: &'a [MirrorContact],
    source_id: &str,
) -> Option<&'a MirrorContact> {
    let pub_key = publisher_of(source_id);
    contacts.iter().find(|c| c.publisher == pub_key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn committed_mirror_identity_parses() {
        const RAW: &[u8] = include_bytes!("../../../../../registries/mirror_identity.toml");
        let rows = decode_mirror_identity_toml(RAW).expect("committed mirror_identity.toml");
        assert_eq!(rows.len(), 14);
        // Every owner-set user_agent is unset in the public repo.
        assert!(rows.iter().all(|r| r.configured_user_agent().is_none()));
        assert!(rows.iter().all(|r| r.max_requests_per_s == 1));
        assert!(rows.iter().all(|r| r.redirect_hosts.is_empty()));
    }

    #[test]
    fn duplicate_publisher_rejected() {
        let raw = b"[[contact]]\npublisher = \"sec\"\nuser_agent = \"Org/1.0\"\nmax_requests_per_s = 10\n\n[[contact]]\npublisher = \"sec\"\nuser_agent = \"Org/2.0\"\n";
        assert_eq!(
            decode_mirror_identity_toml(raw).unwrap_err().code().0,
            218
        );
    }

    #[test]
    fn unknown_key_rejected() {
        let raw = b"[[contact]]\npublisher = \"usfs\"\nuser_agent = \"Org/1.0\"\nextra = true\n";
        assert_eq!(
            decode_mirror_identity_toml(raw).unwrap_err().code().0,
            218
        );
    }

    #[test]
    fn outside_subset_527_and_sec_cap() {
        let inline = b"contact = [{ publisher = \"sec\" }]\n";
        assert_eq!(
            decode_mirror_identity_toml(inline).unwrap_err().code().0,
            527
        );
        let over_sec = b"[[contact]]\npublisher = \"sec\"\nuser_agent = \"Org/1.0\"\nmax_requests_per_s = 11\n";
        assert_eq!(
            decode_mirror_identity_toml(over_sec).unwrap_err().code().0,
            218
        );
        let zero_rate = b"[[contact]]\npublisher = \"usfs\"\nmax_requests_per_s = 0\n";
        assert_eq!(
            decode_mirror_identity_toml(zero_rate).unwrap_err().code().0,
            218
        );
    }
}
