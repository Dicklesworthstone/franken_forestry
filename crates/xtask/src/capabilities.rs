//! The minimal `registries/capabilities.toml` reader (B3D-WP-20-10, BD-627): each `[[capability]]` row's `id` and
//! `beads` (the implementing beads' plan ids, which §40.8 `dependents` resolve through), and nothing else. Every other
//! key is ignored here; BD-645 owns the full §5.3 schema and `xtask spec`. An absent file is zero rows, so at M0 every
//! `dependents` id must be a bead plan id. `xtask schedule` (BD-627) and BD-620's `xtask check-partners` share it.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::toml::{self, Value};

/// The register, relative to the repository root.
pub const FILE: &str = "registries/capabilities.toml";

/// One `[[capability]]` row as this reader sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilityRow {
    pub id: String,
    pub beads: Vec<String>,
}

/// Why the register cannot be used: exit 5 when it cannot be read; exit 8 with a FFOREST-REF-218 DigestMismatch line
/// for a row without a string `id` or a string-array `beads`, or the parser's FFOREST-REF-527 line for a file outside
/// the §30.6 subset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub exit: u8,
    pub message: String,
}

fn malformed(message: String) -> Refusal {
    Refusal {
        exit: 8,
        message: format!("FFOREST-REF-218 DigestMismatch: {message}"),
    }
}

/// The rows of `root`'s register; an absent file is zero rows.
pub fn load(root: &Path) -> Result<Vec<CapabilityRow>, Refusal> {
    match fs::read(root.join(FILE)) {
        Ok(bytes) => parse(FILE, &bytes),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(Refusal {
            exit: 5,
            message: format!("{FILE}: {e}"),
        }),
    }
}

/// Decode a register's bytes; `file` names it in messages.
pub fn parse(file: &str, bytes: &[u8]) -> Result<Vec<CapabilityRow>, Refusal> {
    // A file outside the subset refuses with the parser's own FFOREST-REF-527 line (exit 8).
    let doc = toml::parse(file, bytes).map_err(|e| Refusal {
        exit: 8,
        message: e.to_string(),
    })?;
    let rows = match doc.root.get("capability") {
        None => return Ok(Vec::new()),
        Some(Value::Array(rows)) => rows,
        Some(_) => {
            return Err(malformed(format!(
                "{file}: `capability` is not an array of tables"
            )));
        }
    };
    let mut out = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let n = i + 1;
        let Value::Table(t) = row else {
            return Err(malformed(format!(
                "{file}: capability row {n} is not a table"
            )));
        };
        let Some(Value::Str(id)) = t.get("id") else {
            return Err(malformed(format!(
                "{file}: capability row {n} has no string `id`"
            )));
        };
        let Some(Value::Array(items)) = t.get("beads") else {
            return Err(malformed(format!(
                "{file}: capability `{id}` has no array `beads`"
            )));
        };
        let mut beads = Vec::new();
        for b in items {
            let Value::Str(b) = b else {
                return Err(malformed(format!(
                    "{file}: capability `{id}`: `beads` holds a non-string"
                )));
            };
            beads.push(b.clone());
        }
        out.push(CapabilityRow {
            id: id.clone(),
            beads,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absent_capabilities_file_is_zero_rows() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let root = std::env::temp_dir().join(format!("ffcap-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&root).expect("temp root");
        assert_eq!(load(&root), Ok(Vec::new()));
        // A file without rows is zero rows too.
        assert_eq!(parse(FILE, b"# no rows yet\n"), Ok(Vec::new()));
    }

    #[test]
    fn reader_reads_only_id_and_beads() {
        let text = "[[capability]]\nid = \"cap-growth\"\nbeads = [\"BD-101\", \"BD-102\"]\nsummary = \"grow\"\n\
                    gates = [\"G-1\"]\nowner_section = 12\n\n[[capability]]\nid = \"cap-empty\"\nbeads = []\n";
        assert_eq!(
            parse(FILE, text.as_bytes()),
            Ok(vec![
                CapabilityRow {
                    id: "cap-growth".to_owned(),
                    beads: vec!["BD-101".to_owned(), "BD-102".to_owned()],
                },
                CapabilityRow {
                    id: "cap-empty".to_owned(),
                    beads: Vec::new(),
                },
            ])
        );
        for (bad, why) in [
            ("[[capability]]\nbeads = []\n", "no string `id`"),
            ("[[capability]]\nid = \"c\"\n", "no array `beads`"),
            ("[[capability]]\nid = \"c\"\nbeads = [1]\n", "non-string"),
            ("capability = 3\n", "not an array of tables"),
        ] {
            let e = parse(FILE, bad.as_bytes()).expect_err(why);
            assert_eq!(e.exit, 8);
            assert!(
                e.message.starts_with("FFOREST-REF-218 DigestMismatch: ")
                    && e.message.contains(why),
                "{e:?}"
            );
        }
    }
}
