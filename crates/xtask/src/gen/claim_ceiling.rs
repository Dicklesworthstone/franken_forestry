//! `xtask gen claim-ceiling` (`BD-315`, §40.1, §40.7, `B3D-WP-09-71`, `B3D-FINAL-26 (3)`).
//!
//! Reads the 18-row §40.7 claim-ceiling table from `planning/plan_parts/P7_lead.md`, hashes each
//! table row with SHA-256 (`crate::sha256`), translates every `(row_sha256, column)` via an
//! explicit reviewed cell map (refusing on any unmapped row hash or column so §40.7 edits force
//! reviewed updates), and emits deterministic §30.6 TOML for `registries/claim_ceiling.toml`
//! sorted by `(claim, milestone, scope)`.

use std::fs;
use std::path::Path;

use crate::sha256;

/// Relative path to the §40.7 source plan part.
pub const PLAN_PART_P7: &str = "planning/plan_parts/P7_lead.md";
/// Relative output path of the generated claim-ceiling registry.
pub const CLAIM_CEILING_REL: &str = "registries/claim_ceiling.toml";

/// Exact §40.1 decision variants.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum CeilingDecision {
    Denied,
    Allowed,
    Requires,
}

impl CeilingDecision {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Denied => "Denied",
            Self::Allowed => "Allowed",
            Self::Requires => "Requires",
        }
    }
}

/// One generated `[[ceiling]]` row matching §40.1 (`registries/claim_ceiling.toml`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GeneratedCeilingRow {
    pub claim: String,
    pub milestone: String,
    pub scope: String,
    pub decision: CeilingDecision,
    pub requires: Vec<String>,
    pub derived_from: String,
}

/// One parsed markdown row from §40.7 (`raw_line` hashed byte-exact with SHA-256).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Table407Row {
    pub raw_line: String,
    pub row_sha256: String,
    pub claim_text: String,
    pub cells: [String; 5],
}

/// Reviewed translation for a single `(row_sha256, milestone)` cell (`B3D-WP-09-71`).
#[derive(Clone, Copy, Debug)]
struct CellSpec {
    scopes: &'static [&'static str],
    decision: CeilingDecision,
    requires: &'static [&'static str],
    /// Label metadata lives ONLY in this cell map and reaches generated rows via `derived_from`
    /// (`B3D-FINAL-26 (3)` — §40.1 gains no `label` field).
    _label: Option<&'static str>,
}

/// Reviewed row specification keyed by the exact lowercase-hex SHA-256 of the §40.7 row line.
#[derive(Clone, Copy, Debug)]
struct RowMapEntry {
    row_sha256: &'static str,
    slug: &'static str,
    /// `None` means emit zero `[[ceiling]]` rows (used for the six no-claim flags row).
    columns: Option<[&'static [CellSpec]; 5]>,
}

const NO_DENIED: &[CellSpec] = &[CellSpec {
    scopes: &["all"],
    decision: CeilingDecision::Denied,
    requires: &[],
    _label: None,
}];
const YES_ALL: &[CellSpec] = &[CellSpec {
    scopes: &["all"],
    decision: CeilingDecision::Allowed,
    requires: &[],
    _label: None,
}];
const KA_PARTIAL: &[CellSpec] = &[CellSpec {
    scopes: &["ka-1a-12", "regime-value-woodflow"],
    decision: CeilingDecision::Allowed,
    requires: &[],
    _label: None,
}];
const POLICY_WEDGE: &[CellSpec] = &[CellSpec {
    scopes: &["wedge"],
    decision: CeilingDecision::Allowed,
    requires: &[],
    _label: None,
}];
const POLICY_M2: &[CellSpec] = &[CellSpec {
    scopes: &["fs1-analog"],
    decision: CeilingDecision::Requires,
    requires: &["GATE-GYM-FAM-01:FS-1"],
    _label: None,
}];
const POLICY_M3: &[CellSpec] = &[CellSpec {
    scopes: &["FS-1", "FS-2"],
    decision: CeilingDecision::Allowed,
    requires: &[],
    _label: None,
}];
const GROWTH_MATCHED: &[CellSpec] = &[CellSpec {
    scopes: &["matched-support"],
    decision: CeilingDecision::Requires,
    requires: &["GATE-GROW-SKILL-01:matched-support"],
    _label: None,
}];
const GROWTH_PNW: &[CellSpec] = &[
    CellSpec {
        scopes: &["matched-support"],
        decision: CeilingDecision::Requires,
        requires: &["GATE-GROW-SKILL-01:matched-support"],
        _label: None,
    },
    CellSpec {
        scopes: &["pnw"],
        decision: CeilingDecision::Requires,
        requires: &["GATE-GROW-SKILL-01:pnw"],
        _label: None,
    },
];
const HEADROOM_GATE: &[CellSpec] = &[CellSpec {
    scopes: &["FS-1"],
    decision: CeilingDecision::Requires,
    requires: &["GATE-VALUE-01:FS-1"],
    _label: None,
}];
const NIPF_WEAK: &[CellSpec] = &[CellSpec {
    scopes: &["FS-1"],
    decision: CeilingDecision::Allowed,
    requires: &[],
    _label: Some("labelled, never robust headroom; requires receipt"),
}];
const OPEX_GATE: &[CellSpec] = &[CellSpec {
    scopes: &["FS-1"],
    decision: CeilingDecision::Requires,
    requires: &["GATE-OPEX-01:FS-1"],
    _label: None,
}];
const REAL_FCST_SKILL: &[CellSpec] = &[CellSpec {
    scopes: &["named-lane"],
    decision: CeilingDecision::Requires,
    requires: &["GATE-FCST-03:named-lane"],
    _label: None,
}];
const STUMPAGE_LIVE: &[CellSpec] = &[CellSpec {
    scopes: &["descriptive"],
    decision: CeilingDecision::Requires,
    requires: &["GATE-LIVE-01:descriptive"],
    _label: Some("descriptive; never borrow auction skill"),
}];
const CARBON_TYPED: &[CellSpec] = &[CellSpec {
    scopes: &["typed-v5.1-admitted"],
    decision: CeilingDecision::Allowed,
    requires: &[],
    _label: Some("Counterfactual NotCalibratable in Real"),
}];
const FA_AFTER_TAX: &[CellSpec] = &[CellSpec {
    scopes: &["admitted-pin-tax"],
    decision: CeilingDecision::Requires,
    requires: &["GATE-FA-03:admitted-pin-tax"],
    _label: None,
}];
const CARD_M1: &[CellSpec] = &[CellSpec {
    scopes: &["public-stands"],
    decision: CeilingDecision::Allowed,
    requires: &[],
    _label: Some("labelled"),
}];
const CARD_M2: &[CellSpec] = &[CellSpec {
    scopes: &["FS-1", "workbench"],
    decision: CeilingDecision::Allowed,
    requires: &[],
    _label: Some("labelled"),
}];
const CARD_M3: &[CellSpec] = &[CellSpec {
    scopes: &["FS-2"],
    decision: CeilingDecision::Allowed,
    requires: &[],
    _label: Some("labelled"),
}];
const CARD_M4: &[CellSpec] = &[CellSpec {
    scopes: &["FS-3"],
    decision: CeilingDecision::Allowed,
    requires: &[],
    _label: Some("labelled"),
}];
const RSD_M0: &[CellSpec] = &[CellSpec {
    scopes: &["terms-register"],
    decision: CeilingDecision::Allowed,
    requires: &[],
    _label: None,
}];
const RSD_M1: &[CellSpec] = &[CellSpec {
    scopes: &["research-slice"],
    decision: CeilingDecision::Requires,
    requires: &["GATE-SLICE-01:research-slice"],
    _label: None,
}];
const RSD_M2: &[CellSpec] = &[CellSpec {
    scopes: &["read-only-shadow"],
    decision: CeilingDecision::Requires,
    requires: &["GATE-SLICE-01:read-only-shadow"],
    _label: None,
}];
const REAL_ACTION_TRIAL: &[CellSpec] = &[CellSpec {
    scopes: &["registered-trial"],
    decision: CeilingDecision::Requires,
    requires: &["GATE-AUTH-01:registered-trial"],
    _label: None,
}];
const PROG_M1: &[CellSpec] = &[CellSpec {
    scopes: &["J"],
    decision: CeilingDecision::Allowed,
    requires: &[],
    _label: Some("labelled"),
}];
const PROG_M2: &[CellSpec] = &[CellSpec {
    scopes: &["I", "J"],
    decision: CeilingDecision::Allowed,
    requires: &[],
    _label: Some("labelled"),
}];
const PROG_M3: &[CellSpec] = &[CellSpec {
    scopes: &["A", "B", "C", "D-spec", "E", "G", "I", "J"],
    decision: CeilingDecision::Allowed,
    requires: &[],
    _label: Some("labelled"),
}];
const PROG_M4: &[CellSpec] = &[CellSpec {
    scopes: &["A", "B", "C", "D-spec", "E", "F", "G", "H", "I", "J"],
    decision: CeilingDecision::Allowed,
    requires: &[],
    _label: Some("labelled"),
}];

/// Authoritative in-source §40.7 row-hash → cell translation map (`B3D-WP-09-71`).
const CELL_MAP: &[RowMapEntry] = &[
    RowMapEntry {
        row_sha256: "e74106297892ffdafa7404180510e6c36062728c78518b4aece347bec2614761",
        slug: "refusals-mirrors-fvs-lift",
        columns: Some([YES_ALL, YES_ALL, YES_ALL, YES_ALL, YES_ALL]),
    },
    RowMapEntry {
        row_sha256: "2e8998227566c6cd9652e58df10e8be372ed739db9d2a8fffc55ee634a34cd2d",
        slug: "known-answers-exact",
        columns: Some([KA_PARTIAL, YES_ALL, YES_ALL, YES_ALL, YES_ALL]),
    },
    RowMapEntry {
        row_sha256: "58bf5b555de52f7a5f21b9b3590a7b73f2d30403591914989d63acb18056a434",
        slug: "policy-beats-slate",
        columns: Some([NO_DENIED, POLICY_WEDGE, POLICY_M2, POLICY_M3, YES_ALL]),
    },
    RowMapEntry {
        row_sha256: "83e74dd70eaf1329234c2f2075d0c3a50c6bd3d07ba781ed876bdb2b16403f3b",
        slug: "held-out-growth-skill",
        columns: Some([NO_DENIED, GROWTH_MATCHED, GROWTH_MATCHED, GROWTH_PNW, GROWTH_PNW]),
    },
    RowMapEntry {
        row_sha256: "44d7571475cce7c5bc5e9cf00501523d2af78e5d67a69444cd8d579d1911e3b0",
        slug: "robust-class-headroom",
        columns: Some([NO_DENIED, NO_DENIED, HEADROOM_GATE, HEADROOM_GATE, HEADROOM_GATE]),
    },
    RowMapEntry {
        row_sha256: "dcd66d23530f05db9c293096bf4ccc972752d2a1fcd8c1fdf1c910dd54facfc1",
        slug: "weak-family-owner-baseline-value",
        columns: Some([NO_DENIED, NO_DENIED, NIPF_WEAK, NIPF_WEAK, NIPF_WEAK]),
    },
    RowMapEntry {
        row_sha256: "bea51bc824c92f2a75b258a554c7f003e8741177cfda9be966109c55b74821d7",
        slug: "operating-cost-below-benchmark",
        columns: Some([NO_DENIED, NO_DENIED, NO_DENIED, OPEX_GATE, OPEX_GATE]),
    },
    RowMapEntry {
        row_sha256: "ce233d73f3ab658f76709abf8cdec548f4193e62399466906705bc73654ef19e",
        slug: "authority-redteam-and-forecast-counts",
        columns: Some([NO_DENIED, NO_DENIED, YES_ALL, YES_ALL, YES_ALL]),
    },
    RowMapEntry {
        row_sha256: "1d8a3a0c72d8ce4de2651426200a10a076374870fd42b9155ae3f5e2703541d8",
        slug: "real-world-forecast-skill",
        columns: Some([NO_DENIED, NO_DENIED, NO_DENIED, REAL_FCST_SKILL, REAL_FCST_SKILL]),
    },
    RowMapEntry {
        row_sha256: "bd5a549bc25bb46c1a9bc47df0f99fc63025affae145ad94453695f525efc766",
        slug: "southern-aggregate-stumpage",
        columns: Some([NO_DENIED, NO_DENIED, STUMPAGE_LIVE, STUMPAGE_LIVE, STUMPAGE_LIVE]),
    },
    RowMapEntry {
        row_sha256: "c618672b9684792d5d05d609c4e50286ad8aa7e0720894f1f506e738b3667bdc",
        slug: "carbon-typed-families",
        columns: Some([NO_DENIED, NO_DENIED, NO_DENIED, CARBON_TYPED, CARBON_TYPED]),
    },
    RowMapEntry {
        row_sha256: "fecd8c25f5fc11ac991b30993b56275e5234a8ce2b13fc10b7499166fd6ba827",
        slug: "after-tax-fa-scores",
        columns: Some([NO_DENIED, NO_DENIED, NO_DENIED, NO_DENIED, FA_AFTER_TAX]),
    },
    RowMapEntry {
        row_sha256: "eb35b0ad48adf29094fb23aaddb04813ee92afb7c279d4f0274bf15c3435ff65",
        slug: "owner-decision-card",
        columns: Some([NO_DENIED, CARD_M1, CARD_M2, CARD_M3, CARD_M4]),
    },
    RowMapEntry {
        row_sha256: "03d9d690de0452012d5c35f405cd019f138a70aaabd0b3afeae6ab8839fdeb25",
        slug: "real-source-data",
        columns: Some([RSD_M0, RSD_M1, RSD_M2, RSD_M2, RSD_M2]),
    },
    RowMapEntry {
        row_sha256: "7c864ad7079a0cb75bde2bb8e3779f00751aa5e3710faa78b3cedbc515d0104a",
        slug: "real-action-trial",
        columns: Some([NO_DENIED, NO_DENIED, NO_DENIED, REAL_ACTION_TRIAL, REAL_ACTION_TRIAL]),
    },
    RowMapEntry {
        row_sha256: "7ec9aaf4958dec0ba2066fd155bd0f9736a38dcf2ad6cdc0f90c083365df7455",
        slug: "authority-mandate-in-real",
        columns: Some([NO_DENIED, NO_DENIED, NO_DENIED, NO_DENIED, NO_DENIED]),
    },
    RowMapEntry {
        row_sha256: "ecd667b0fcc358e8e1fb480a330123bd804db5f0e696359fcf82a96935e8ae15",
        slug: "program-5-3-results",
        columns: Some([NO_DENIED, PROG_M1, PROG_M2, PROG_M3, PROG_M4]),
    },
    RowMapEntry {
        row_sha256: "a9069a1b27f0103ab81e181b66b4e89a65f0fee1392b1cda33b7b86872d77e38",
        slug: "six-no-claim-flags",
        columns: None,
    },
];

const MILESTONE_COLS: [&str; 5] = ["M0", "M1", "M2", "M3", "M4"];

/// Parse the 18 data rows of §40.7 from `P7_lead.md` markdown text.
pub fn parse_table_407(markdown: &str) -> Result<Vec<Table407Row>, String> {
    let mut in_407 = false;
    let mut rows = Vec::new();
    for line in markdown.lines() {
        if line.trim() == "### 40.7 Claim ceiling by milestone" {
            in_407 = true;
            continue;
        }
        if in_407 && line.starts_with("### ") {
            break;
        }
        if !in_407
            || !line.starts_with('|')
            || line.starts_with("| Claim |")
            || line.starts_with("|---")
        {
            continue;
        }
        let cols: Vec<String> = line
            .trim()
            .trim_matches('|')
            .split('|')
            .map(|c| c.trim().to_owned())
            .collect();
        if cols.len() != 6 {
            return Err(format!("§40.7 row does not have 6 columns: {line}"));
        }
        let row_sha256 = sha256::hex(line.as_bytes());
        rows.push(Table407Row {
            raw_line: line.to_owned(),
            row_sha256,
            claim_text: cols[0].clone(),
            cells: [
                cols[1].clone(),
                cols[2].clone(),
                cols[3].clone(),
                cols[4].clone(),
                cols[5].clone(),
            ],
        });
    }
    if rows.is_empty() {
        return Err("§40.7 Claim ceiling table not found in P7_lead.md".to_owned());
    }
    Ok(rows)
}

/// Generate sorted [`GeneratedCeilingRow`] entries from parsed §40.7 rows using [`CELL_MAP`].
///
/// Refuses (naming row SHA-256 and column) whenever any §40.7 row hash lacks a reviewed map entry.
pub fn generate_rows(table: &[Table407Row]) -> Result<Vec<GeneratedCeilingRow>, String> {
    let mut out = Vec::new();
    for row in table {
        let Some(entry) = CELL_MAP.iter().find(|e| e.row_sha256 == row.row_sha256) else {
            return Err(format!(
                "FFOREST-REF-218: unmapped §40.7 row hash={} column=M0..M4 (`{}`)",
                row.row_sha256, row.claim_text
            ));
        };
        let Some(columns) = entry.columns else {
            // The six no-claim flags row yields zero [[ceiling]] rows (INV-ENV-1).
            continue;
        };
        for (col_idx, specs) in columns.iter().enumerate() {
            let milestone = MILESTONE_COLS[col_idx];
            if specs.is_empty() {
                return Err(format!(
                    "FFOREST-REF-218: empty cell map for row hash={} column={milestone}",
                    row.row_sha256
                ));
            }
            for spec in *specs {
                for &scope in spec.scopes {
                    out.push(GeneratedCeilingRow {
                        claim: entry.slug.to_owned(),
                        milestone: milestone.to_owned(),
                        scope: scope.to_owned(),
                        decision: spec.decision,
                        requires: spec.requires.iter().map(|s| (*s).to_owned()).collect(),
                        derived_from: row.row_sha256.clone(),
                    });
                }
            }
        }
    }
    out.sort_by(|a, b| {
        a.claim
            .cmp(&b.claim)
            .then_with(|| a.milestone.cmp(&b.milestone))
            .then_with(|| a.scope.cmp(&b.scope))
    });
    Ok(out)
}

/// Render deterministic §30.6 TOML bytes for `registries/claim_ceiling.toml`.
#[must_use]
pub fn render_toml(rows: &[GeneratedCeilingRow]) -> Vec<u8> {
    let mut out = String::from(
        "# @generated by xtask gen claim-ceiling from planning/plan_parts/P7_lead.md §40.7 (BD-315).\n\
         # Do not hand-edit; `xtask check-generated` refuses drift with FFOREST-REF-528 (exit 8).\n",
    );
    for r in rows {
        let reqs: Vec<String> = r.requires.iter().map(|s| format!("{s:?}")).collect();
        out.push_str("\n[[ceiling]]\n");
        out.push_str(&format!("claim = {:?}\n", r.claim));
        out.push_str(&format!("milestone = {:?}\n", r.milestone));
        out.push_str(&format!("scope = {:?}\n", r.scope));
        out.push_str(&format!("decision = {:?}\n", r.decision.as_str()));
        out.push_str(&format!("requires = [{}]\n", reqs.join(", ")));
        out.push_str(&format!("derived_from = {:?}\n", r.derived_from));
    }
    out.into_bytes()
}

/// Generate `registries/claim_ceiling.toml` bytes directly from `root/planning/plan_parts/P7_lead.md`.
pub fn generate_from_root(root: &Path) -> Result<Vec<u8>, String> {
    let md = fs::read_to_string(root.join(PLAN_PART_P7))
        .map_err(|e| format!("read {PLAN_PART_P7}: {e}"))?;
    let table = parse_table_407(&md)?;
    let rows = generate_rows(&table)?;
    Ok(render_toml(&rows))
}

/// Verify committed `registries/claim_ceiling.toml` is byte-equal to regenerated output (`528` exit 8).
pub fn check_fresh(root: &Path) -> Result<(), (u16, String)> {
    let want = generate_from_root(root).map_err(|e| (528u16, e))?;
    let got = fs::read(root.join(CLAIM_CEILING_REL)).map_err(|e| {
        (
            528u16,
            format!("FFOREST-REF-528: missing {CLAIM_CEILING_REL}: {e}"),
        )
    })?;
    if got != want {
        return Err((
            528u16,
            format!(
                "FFOREST-REF-528: stale {CLAIM_CEILING_REL} ({} bytes vs expected {} bytes); run `xtask gen claim-ceiling`",
                got.len(),
                want.len()
            ),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn deterministic_output() {
        let root = repo_root();
        let a = generate_from_root(&root).expect("gen a");
        let b = generate_from_root(&root).expect("gen b");
        assert_eq!(a, b);
    }

    #[test]
    fn derived_from_is_row_sha256() {
        let md = fs::read_to_string(repo_root().join(PLAN_PART_P7)).expect("read P7");
        let table = parse_table_407(&md).expect("parse 407");
        assert_eq!(table.len(), 18);
        let rows = generate_rows(&table).expect("gen");
        let valid_hashes: std::collections::BTreeSet<&str> =
            table.iter().map(|r| r.row_sha256.as_str()).collect();
        for r in &rows {
            assert!(valid_hashes.contains(r.derived_from.as_str()));
            assert_eq!(r.derived_from.len(), 64);
        }
    }

    #[test]
    fn untranslatable_cell_refuses() {
        let md = fs::read_to_string(repo_root().join(PLAN_PART_P7)).expect("read P7");
        let mutated = md.replace("| yes | yes | yes | yes | yes |", "| maybe | yes | yes | yes | yes |");
        let table = parse_table_407(&mutated).expect("parse mutated");
        let err = generate_rows(&table).unwrap_err();
        assert!(err.contains("hash=") && err.contains("column="), "{err}");
    }

    #[test]
    fn cell_rules() {
        let md = fs::read_to_string(repo_root().join(PLAN_PART_P7)).expect("read P7");
        let table = parse_table_407(&md).expect("parse");
        let rows = generate_rows(&table).expect("gen");

        // "no" -> Denied
        let p_m0 = rows
            .iter()
            .find(|r| r.claim == "policy-beats-slate" && r.milestone == "M0")
            .expect("policy M0");
        assert_eq!(p_m0.decision, CeilingDecision::Denied);

        // "yes" -> Allowed "all"
        let r_m0 = rows
            .iter()
            .find(|r| r.claim == "refusals-mirrors-fvs-lift" && r.milestone == "M0")
            .expect("refusals M0");
        assert_eq!(r_m0.decision, CeilingDecision::Allowed);
        assert_eq!(r_m0.scope, "all");

        // "partial" -> Allowed with named scopes
        let ka_m0: Vec<&str> = rows
            .iter()
            .filter(|r| r.claim == "known-answers-exact" && r.milestone == "M0")
            .map(|r| r.scope.as_str())
            .collect();
        assert_eq!(ka_m0, vec!["ka-1a-12", "regime-value-woodflow"]);

        // "if GATE-VALUE-01" -> Requires ["GATE-VALUE-01:FS-1"]
        let hr_m2 = rows
            .iter()
            .find(|r| r.claim == "robust-class-headroom" && r.milestone == "M2")
            .expect("headroom M2");
        assert_eq!(hr_m2.decision, CeilingDecision::Requires);
        assert_eq!(hr_m2.requires, vec!["GATE-VALUE-01:FS-1"]);

        // "FS-1, FS-2" -> two rows
        let p_m3: Vec<&str> = rows
            .iter()
            .filter(|r| r.claim == "policy-beats-slate" && r.milestone == "M3")
            .map(|r| r.scope.as_str())
            .collect();
        assert_eq!(p_m3, vec!["FS-1", "FS-2"]);

        // "same" copies previous column
        let g_m1: Vec<_> = rows
            .iter()
            .filter(|r| r.claim == "held-out-growth-skill" && r.milestone == "M1")
            .map(|r| (&r.scope, r.decision, &r.requires))
            .collect();
        let g_m2: Vec<_> = rows
            .iter()
            .filter(|r| r.claim == "held-out-growth-skill" && r.milestone == "M2")
            .map(|r| (&r.scope, r.decision, &r.requires))
            .collect();
        assert_eq!(g_m1, g_m2);
    }

    #[test]
    fn noclaim_flags_row_yields_none() {
        let md = fs::read_to_string(repo_root().join(PLAN_PART_P7)).expect("read P7");
        let table = parse_table_407(&md).expect("parse");
        let rows = generate_rows(&table).expect("gen");
        assert!(rows.iter().all(|r| r.claim != "six-no-claim-flags"));
    }

    #[test]
    fn hand_edit_claim_ceiling_fails() {
        let dir = std::env::temp_dir().join(format!(
            "xtask_claim_ceiling_hand_edit_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("planning/plan_parts")).expect("mkdir");
        fs::create_dir_all(dir.join("registries")).expect("mkdir");
        fs::copy(repo_root().join(PLAN_PART_P7), dir.join(PLAN_PART_P7)).expect("copy P7");

        let fresh = generate_from_root(&dir).expect("gen");
        fs::write(dir.join(CLAIM_CEILING_REL), &fresh).expect("write fresh");
        assert!(check_fresh(&dir).is_ok());

        let tampered = String::from_utf8(fresh)
            .expect("utf8")
            .replacen("decision = \"Denied\"", "decision = \"Allowed\"", 1);
        fs::write(dir.join(CLAIM_CEILING_REL), tampered.as_bytes()).expect("write tampered");
        let (code, _) = check_fresh(&dir).unwrap_err();
        assert_eq!(code, 528);
        let _ = fs::remove_dir_all(&dir);
    }
}
