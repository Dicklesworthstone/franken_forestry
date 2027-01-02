//! §32.12 M1 `substrate card contribute --prepare <pack>` pure K0 core (`BD-452`, `INV-UA-1`,
//! `B3D-WP-14-10`, `B3D-WP-14-14`, `B3D-WP-14-34`, `B3D-WP-14-49`).
//!
//! Pure over caller-supplied bytes: performs zero filesystem, environment, subprocess, or
//! network I/O (`xtask check-caps` clean). Verifies the active `FMT-CARDPIN-1` cache (`530`),
//! decodes `FMT-ASK-1` (`527`/`218`), parses the draft/twin pack through the §32.5 reader
//! (`539` malformed, `538` spatial), filters to the target ask for shared twins (`B3D-WP-14-49`),
//! strips every `twin_of` row and promotes the upstream `pack_id` (`B3D-WP-14-14`), re-parses the
//! upstream bundle through the §32.5 reader, verifies any independently checked `FMT-ORACLE-1`
//! published captures (`218`), and renders deterministic `UNCOMPILED` `git format-patch` bytes
//! plus canonical P-8 `Drafted` receipt data (never `Sent`).

use std::collections::{BTreeMap, BTreeSet};

use fforest_core::assurance::{CardPin, CardPinFile, OracleCaptureRecord};
use fforest_core::canonical::{Value, obj};
use fforest_core::card_conventions::load_card_conventions;
use fforest_core::ids::Principal;
use fforest_core::refusal::{REF_110, REF_218, REF_527, REF_530, REF_539, Refusal};
use fforest_core::sha256::sha256;

use super::asks::{AskRow, decode_asks_toml};
use super::reader::{
    CardClaim, CardSource, CardValue, MaterialQty, Pack, PackSource, basis_of, basis_string,
    make_refusal, parse_pack, read_pinned,
};
use super::twins::verify_published_capture_match;

/// Outbox relative root strictly enforced by `INV-UA-1` (`B3D-WP-14-34`).
pub const OUTBOX_REL_ROOT: &str = "outbox/upstream/frankensim";

/// Fixed deterministic `git format-patch` author header (zero wall-clock / host leakage).
pub const PATCH_AUTHOR: &str = "FrankenForestry Contributor <noreply@franken-forestry.invalid>";

/// Fixed deterministic Unix-epoch RFC 2822 date header (zero timestamps in patch body).
pub const PATCH_DATE: &str = "Thu, 01 Jan 1970 00:00:00 +0000";

/// Independent `FMT-ORACLE-1` published capture check for one property in the prepared draft.
#[derive(Clone, Debug, PartialEq)]
pub struct FixtureOracleCheck {
    pub property: String,
    pub capture: OracleCaptureRecord,
    pub twin_author: Principal,
    pub independent: MaterialQty,
}

/// Complete pure-byte input bundle for [`prepare_contribution`].
pub struct DraftInputs<'a> {
    /// Planned upstream `pack_id` verbatim (`B3D-WP-14-15`; must not carry `-twin`).
    pub pack_id: &'a str,
    /// Target `UA-FSIM-*` ask id for twins answering multiple asks (`B3D-WP-14-49`).
    /// When `None`, selects the twin's first sorted `twin_of` ask id.
    pub ask_id: Option<&'a str>,
    /// Active pinned `FF-SIM-00` commit SHA from `franken-stack.lock`.
    pub pin_rev: &'a str,
    /// Committed `cardpin.json` bytes for `pin_rev`.
    pub cardpin_bytes: &'a [u8],
    /// Complete cached files map (`rel_posix_path -> bytes`) under `corpus/fsim-seed-v1/<pin_rev>/`.
    pub cached_files: &'a BTreeMap<String, Vec<u8>>,
    /// Committed `registries/card_conventions.toml` bytes.
    pub conventions_toml: &'a [u8],
    /// Committed `registries/upstream_asks.toml` bytes (`FMT-ASK-1`).
    pub asks_toml: &'a [u8],
    /// Draft/twin `manifest.tsv` bytes.
    pub twin_manifest_tsv: &'a [u8],
    /// Draft/twin `properties.tsv` bytes.
    pub twin_properties_tsv: &'a [u8],
    /// Optional explicit page-cited guide `(filename, bytes)` (e.g. `FORESTRY_P1.md`).
    pub draft_guide_md: Option<(&'a str, &'a [u8])>,
    /// Optional explicit query-only Rust fixture `(filename, bytes)` (e.g. `forestry_p1.rs`).
    pub draft_fixture_rs: Option<(&'a str, &'a [u8])>,
    /// Independently checked `FMT-ORACLE-1` published captures (`B3D-WP-14-17`).
    pub oracle_checks: &'a [FixtureOracleCheck],
}

/// Deterministic `UNCOMPILED` contribution patch and `Drafted` receipt payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreparedContribution {
    pub ask_id: String,
    pub pack_id: String,
    pub twin_id: String,
    pub pin_rev: String,
    /// Always `"Drafted"`; `substrate card contribute --prepare` never sets `Sent` (`INV-UA-1`).
    pub status: String,
    pub patch_rel_path: String,
    pub patch_sha256: String,
    pub patch_bytes: Vec<u8>,
    pub bundle_digests: BTreeMap<String, String>,
    pub source_citations: Vec<String>,
    pub fixture_name: String,
    pub fixture_sha256: String,
    /// Independent `FMT-ORACLE-1` captures that were compared and agreed. Zero means the draft
    /// supplied none, so nobody but the draft's author has checked its numbers.
    pub oracle_checks_passed: usize,
    pub guide_name: String,
    pub guide_sha256: String,
    pub claim_ids: Vec<String>,
}

impl PreparedContribution {
    /// Canonical P-8 receipt payload (`BD-452`, `B3D-WP-14-34 (3)`).
    pub fn receipt_value(&self, idempotent_hit: bool, dry_run: bool) -> Value {
        let digests_obj = Value::Object(
            self.bundle_digests
                .iter()
                .map(|(k, v)| (k.clone(), Value::str(v)))
                .collect(),
        );
        obj([
            ("ask_id", Value::str(&self.ask_id)),
            ("bundle_digests", digests_obj),
            (
                "claim_ids",
                Value::Array(self.claim_ids.iter().map(Value::str).collect()),
            ),
            ("dry_run", Value::Bool(dry_run)),
            (
                "fixture",
                obj([
                    ("name", Value::str(&self.fixture_name)),
                    (
                        "oracle_checks_passed",
                        Value::Int(self.oracle_checks_passed as i128),
                    ),
                    ("sha256", Value::str(&self.fixture_sha256)),
                ]),
            ),
            (
                "guide",
                obj([
                    ("name", Value::str(&self.guide_name)),
                    ("sha256", Value::str(&self.guide_sha256)),
                ]),
            ),
            ("idempotent_hit", Value::Bool(idempotent_hit)),
            ("pack_id", Value::str(&self.pack_id)),
            ("patch_path", Value::str(&self.patch_rel_path)),
            ("patch_sha256", Value::str(&self.patch_sha256)),
            ("pin_rev", Value::str(&self.pin_rev)),
            (
                "source_citations",
                Value::Array(self.source_citations.iter().map(Value::str).collect()),
            ),
            ("status", Value::str(&self.status)),
            ("twin_id", Value::str(&self.twin_id)),
            ("uncompiled", Value::Bool(true)),
        ])
    }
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

fn valid_pack_slug(pack_id: &str) -> bool {
    !pack_id.is_empty()
        && pack_id.len() <= 128
        && !pack_id.ends_with("-twin")
        && pack_id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

fn valid_ask_slug(ask_id: &str) -> bool {
    !ask_id.is_empty()
        && ask_id.len() <= 64
        && ask_id
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'-')
}

fn valid_single_filename(name: &str, required_prefix: &str, required_suffix: &str) -> bool {
    !name.is_empty()
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains("..")
        && name.starts_with(required_prefix)
        && name.ends_with(required_suffix)
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
}

fn make_slug(ask_id: &str, pack_id: &str) -> String {
    let raw = format!("{ask_id}_{pack_id}");
    raw.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect()
}

/// The upstream pack's two TSV files and the twin claims they carry.
struct UpstreamTsv {
    manifest: Vec<u8>,
    properties: Vec<u8>,
    claims: Vec<CardClaim>,
}

/// Filter `manifest.tsv` and `properties.tsv` for one target ask, rewriting `pack_id` to the
/// planned upstream id and stripping every `twin_of` row (`B3D-WP-14-14`, `B3D-WP-14-49`).
fn build_upstream_tsv_pair(
    twin_pack: &Pack,
    upstream_pack_id: &str,
    target_ask: &str,
    twin_manifest_tsv: &[u8],
    twin_properties_tsv: &[u8],
) -> Result<UpstreamTsv, Refusal> {
    let selected_claims: Vec<CardClaim> = twin_pack
        .claims
        .iter()
        .filter(|c| match &c.source {
            CardSource::Downstream {
                twin_of: Some(ask), ..
            } => ask == target_ask,
            _ => false,
        })
        .cloned()
        .collect();

    if selected_claims.is_empty() {
        return Err(make_refusal(
            REF_110,
            &format!("card/contribute/no_claims_for_ask={}", sanitize(target_ask)),
        ));
    }

    let selected_claim_ids: BTreeSet<&str> = selected_claims
        .iter()
        .map(|c| c.claim_id.as_str())
        .collect();
    let selected_obs_ids: BTreeSet<&str> = selected_claims
        .iter()
        .flat_map(|c| c.observation_ids.iter().map(String::as_str))
        .collect();
    let selected_props: BTreeSet<&str> = selected_claims
        .iter()
        .map(|c| c.property.as_str())
        .collect();
    let mut selected_axes: BTreeSet<&str> = selected_claims
        .iter()
        .flat_map(|c| c.validity_ranges.keys().map(String::as_str))
        .collect();
    for c in &selected_claims {
        if let CardValue::Curve { axis, .. } = &c.value {
            selected_axes.insert(axis.as_str());
        }
    }

    let manifest_text = std::str::from_utf8(twin_manifest_tsv)
        .map_err(|_| make_refusal(REF_539, "card/contribute/manifest_utf8"))?;
    let mut out_manifest = String::with_capacity(manifest_text.len());
    for (idx, raw_line) in manifest_text.lines().enumerate() {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        if idx == 0 {
            out_manifest.push_str(line);
            out_manifest.push('\n');
            continue;
        }
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        match cols.first().copied() {
            Some("pack_id") => {
                out_manifest.push_str("pack_id\t");
                out_manifest.push_str(upstream_pack_id);
                out_manifest.push('\n');
            }
            Some("twin_of") => {
                // B3D-WP-14-14 & B3D-WP-14-49: strip every twin_of row from upstream patch.
            }
            Some("axis") => {
                if let Some(&axis_name) = cols.get(1)
                    && selected_axes.contains(axis_name)
                {
                    out_manifest.push_str(line);
                    out_manifest.push('\n');
                }
            }
            Some("property") => {
                if let Some(&prop_name) = cols.get(1)
                    && selected_props.contains(prop_name)
                {
                    out_manifest.push_str(line);
                    out_manifest.push('\n');
                }
            }
            _ => {
                out_manifest.push_str(line);
                out_manifest.push('\n');
            }
        }
    }

    let props_text = std::str::from_utf8(twin_properties_tsv)
        .map_err(|_| make_refusal(REF_539, "card/contribute/properties_utf8"))?;
    let mut out_props = String::with_capacity(props_text.len());
    for (idx, raw_line) in props_text.lines().enumerate() {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        if idx == 0 {
            out_props.push_str(line);
            out_props.push('\n');
            continue;
        }
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        match cols.first().copied() {
            Some("observation") => {
                if let Some(&obs_id) = cols.get(1)
                    && selected_obs_ids.contains(obs_id)
                {
                    out_props.push_str(line);
                    out_props.push('\n');
                }
            }
            Some("scalar" | "curve" | "curve_point" | "uncertainty" | "validity") => {
                if let Some(&claim_id) = cols.get(1)
                    && selected_claim_ids.contains(claim_id)
                {
                    out_props.push_str(line);
                    out_props.push('\n');
                }
            }
            _ => {}
        }
    }

    Ok(UpstreamTsv {
        manifest: out_manifest.into_bytes(),
        properties: out_props.into_bytes(),
        claims: selected_claims,
    })
}

fn extract_source_citations(twin_pack: &Pack, selected_claims: &[CardClaim]) -> Vec<String> {
    let mut cites = BTreeSet::new();
    for segment in twin_pack.citation.split(';') {
        let trimmed = segment.trim();
        if !trimmed.is_empty() {
            cites.insert(trimmed.to_owned());
        }
    }
    for claim in selected_claims {
        for obs_id in &claim.observation_ids {
            if let Some(obs) = twin_pack.observations.get(obs_id) {
                let m = obs.method.trim();
                if !m.is_empty() {
                    cites.insert(m.to_owned());
                }
            }
        }
    }
    cites.into_iter().collect()
}

fn render_forestry_guide_md(
    pack: &Pack,
    ask: &AskRow,
    pin_rev: &str,
    citations: &[String],
    claims: &[CardClaim],
) -> Vec<u8> {
    let mut s = String::new();
    s.push_str(&format!(
        "# Forestry Contribution Draft: `{}` ({})\n\n",
        pack.pack_id, ask.id
    ));
    s.push_str("Status: **UNCOMPILED** `git format-patch` draft prepared under `INV-UA-1`.\n");
    s.push_str(&format!("- Upstream ask: `{}` — {}\n", ask.id, ask.request));
    s.push_str(&format!("- Target FrankenSim pin: `{pin_rev}`\n"));
    s.push_str(&format!("- Upstream pack id: `{}`\n", pack.pack_id));
    s.push_str(&format!("- License: `{}`\n", pack.license));
    s.push_str(&format!("- Redistribution: {}\n\n", pack.redistribution));
    s.push_str("## Page-Cited Sources\n\n");
    for cite in citations {
        s.push_str(&format!("- {cite}\n"));
    }
    s.push_str("\n## Contributed Claims\n\n");
    s.push_str("| Claim ID | Property | SI Value | Source Unit | Basis | Method |\n");
    s.push_str("| --- | --- | --- | --- | --- | --- |\n");
    for c in claims {
        let (val_str, unit_str) = match &c.value {
            CardValue::Scalar(q) => (format!("{:.12e}", q.si), q.source_unit.as_str()),
            CardValue::Curve { axis, points, .. } => (
                format!("curve({axis}, n={})", points.len()),
                points.first().map_or("1", |(_, y)| y.source_unit.as_str()),
            ),
        };
        s.push_str(&format!(
            "| `{}` | `{}` | `{}` | `{}` | `{}` | `{}` |\n",
            c.claim_id,
            c.property,
            val_str,
            unit_str,
            basis_string(&c.basis),
            c.measurand.method.0,
        ));
    }
    s.into_bytes()
}

fn render_forestry_fixture_rs(
    pack: &Pack,
    ask: &AskRow,
    pin_rev: &str,
    claims: &[CardClaim],
) -> Vec<u8> {
    let mut s = String::new();
    s.push_str(&format!(
        "//! UNCOMPILED query-only fixture for `{}` ({}; target pin `{pin_rev}`).\n",
        pack.pack_id, ask.id
    ));
    s.push_str("//! Prepared by `fforest substrate card contribute --prepare` under INV-UA-1.\n");
    s.push_str(
        "//! Upstream maintainer integrates this query test into FrankenSim's xtask suite.\n\n",
    );
    s.push_str(&format!("pub const PACK_ID: &str = {:?};\n", pack.pack_id));
    s.push_str(&format!("pub const ASK_ID: &str = {:?};\n", ask.id));
    s.push_str(&format!("pub const TARGET_PIN: &str = {:?};\n\n", pin_rev));
    s.push_str("pub const EXPECTED_CLAIMS: &[(&str, &str, &str, u64)] = &[\n");
    for c in claims {
        let (unit, bits) = match &c.value {
            CardValue::Scalar(q) => (q.source_unit.as_str(), q.si.to_bits()),
            CardValue::Curve { points, .. } => (
                points.first().map_or("1", |(_, y)| y.source_unit.as_str()),
                points.first().map_or(0, |(_, y)| y.si.to_bits()),
            ),
        };
        s.push_str(&format!(
            "    ({:?}, {:?}, {:?}, {:#018x}),\n",
            c.claim_id, c.property, unit, bits
        ));
    }
    s.push_str("];\n\n");
    s.push_str("#[test]\n");
    s.push_str("fn query_only_bundle_invariants() {\n");
    s.push_str("    assert!(!PACK_ID.ends_with(\"-twin\"));\n");
    s.push_str("    assert!(!EXPECTED_CLAIMS.is_empty());\n");
    s.push_str("    for &(claim_id, property, unit, _bits) in EXPECTED_CLAIMS {\n");
    s.push_str(
        "        assert!(!claim_id.is_empty() && !property.is_empty() && !unit.is_empty());\n",
    );
    s.push_str("    }\n");
    s.push_str("}\n");
    s.into_bytes()
}

fn verify_claims_match_upstream(
    twin_claims: &[CardClaim],
    upstream_pack: &Pack,
    conventions: &[super::reader::CardConvention],
) -> Result<(), Refusal> {
    if upstream_pack.is_twin || !upstream_pack.twin_of.is_empty() {
        return Err(make_refusal(
            REF_218,
            "card/contribute/upstream_has_twin_marks",
        ));
    }
    if upstream_pack.claims.len() != twin_claims.len() {
        return Err(make_refusal(
            REF_218,
            "card/contribute/claim_count_mismatch",
        ));
    }
    for tc in twin_claims {
        let Some(uc) = upstream_pack.claim_by_id(&tc.claim_id) else {
            return Err(make_refusal(
                REF_218,
                &format!("card/contribute/missing_claim={}", sanitize(&tc.claim_id)),
            ));
        };
        if uc.property != tc.property {
            return Err(make_refusal(REF_218, "card/contribute/property_mismatch"));
        }
        let ub = basis_of(upstream_pack, &uc.property, conventions)?;
        if ub != tc.basis {
            return Err(make_refusal(REF_218, "card/contribute/basis_mismatch"));
        }
        match (&tc.value, &uc.value) {
            (CardValue::Scalar(a), CardValue::Scalar(b)) => {
                if a.unit != b.unit || a.si.to_bits() != b.si.to_bits() {
                    return Err(make_refusal(REF_218, "card/contribute/value_mismatch"));
                }
            }
            (
                CardValue::Curve {
                    axis: a1,
                    points: p1,
                    linear: l1,
                },
                CardValue::Curve {
                    axis: a2,
                    points: p2,
                    linear: l2,
                },
            ) => {
                let same = a1 == a2
                    && l1 == l2
                    && p1.len() == p2.len()
                    && p1.iter().zip(p2.iter()).all(|((x1, y1), (x2, y2))| {
                        x1.unit == x2.unit
                            && y1.unit == y2.unit
                            && x1.si.to_bits() == x2.si.to_bits()
                            && y1.si.to_bits() == y2.si.to_bits()
                    });
                if !same {
                    return Err(make_refusal(REF_218, "card/contribute/curve_mismatch"));
                }
            }
            _ => return Err(make_refusal(REF_218, "card/contribute/value_kind_mismatch")),
        }
    }
    Ok(())
}

/// Deterministic `UNCOMPILED` `git format-patch` renderer (pure Rust, sorted paths, zero
/// timestamps, valid `git apply` unified diffs, zero child processes).
pub fn render_uncompiled_format_patch(
    pack_id: &str,
    ask: &AskRow,
    pin_rev: &str,
    files: &BTreeMap<String, Vec<u8>>,
) -> Result<Vec<u8>, Refusal> {
    let mut out = String::new();
    out.push_str("From 0000000000000000000000000000000000000000 Mon Sep 17 00:00:00 2001\n");
    out.push_str(&format!("From: {PATCH_AUTHOR}\n"));
    out.push_str(&format!("Date: {PATCH_DATE}\n"));
    out.push_str(&format!(
        "Subject: [PATCH UNCOMPILED] matdb: add {pack_id} ({})\n\n",
        ask.id
    ));
    out.push_str("UNCOMPILED contribution draft prepared by `fforest substrate card contribute --prepare`.\n");
    out.push_str(&format!("Upstream-Ask: {}\n", ask.id));
    out.push_str(&format!("Target-Pin: {pin_rev}\n"));
    out.push_str(&format!("Pack-Id: {pack_id}\n"));
    out.push_str("Status: Drafted\n");
    out.push_str("---\n");

    let mut total_lines = 0usize;
    let mut parsed_files: Vec<(&str, Vec<&str>, bool)> = Vec::with_capacity(files.len());
    for (path, bytes) in files {
        let text = std::str::from_utf8(bytes)
            .map_err(|_| make_refusal(REF_539, "card/contribute/non_utf8_patch_file"))?;
        let ends_with_nl = text.ends_with('\n');
        let lines: Vec<&str> = text.lines().collect();
        total_lines += lines.len();
        parsed_files.push((path.as_str(), lines, ends_with_nl));
    }

    for (path, lines, _) in &parsed_files {
        out.push_str(&format!(" {path} | {} +\n", lines.len()));
    }
    out.push_str(&format!(
        " {} files changed, {total_lines} insertions(+)\n",
        parsed_files.len()
    ));
    for (path, _, _) in &parsed_files {
        out.push_str(&format!(" create mode 100644 {path}\n"));
    }
    out.push('\n');

    for (path, lines, ends_with_nl) in &parsed_files {
        out.push_str(&format!("diff --git a/{path} b/{path}\n"));
        out.push_str("new file mode 100644\n");
        out.push_str("--- /dev/null\n");
        out.push_str(&format!("+++ b/{path}\n"));
        out.push_str(&format!("@@ -0,0 +1,{} @@\n", lines.len()));
        for line in lines {
            out.push('+');
            out.push_str(line);
            out.push('\n');
        }
        if !ends_with_nl && !lines.is_empty() {
            out.push_str("\\ No newline at end of file\n");
        }
    }
    out.push_str("-- \n");
    out.push_str("fforest-card-contribute 1.0 (UNCOMPILED)\n");
    Ok(out.into_bytes())
}

/// Prepare one deterministic, `UNCOMPILED` `git format-patch` contribution bundle from pure bytes.
pub fn prepare_contribution(inputs: &DraftInputs<'_>) -> Result<PreparedContribution, Refusal> {
    if !valid_pack_slug(inputs.pack_id) {
        return Err(make_refusal(
            REF_110,
            &format!("card/contribute/pack={}", sanitize(inputs.pack_id)),
        ));
    }
    if let Some(req_ask) = inputs.ask_id
        && !valid_ask_slug(req_ask)
    {
        return Err(make_refusal(
            REF_110,
            &format!("card/contribute/ask={}", sanitize(req_ask)),
        ));
    }

    // Step 1: Verify the pin's cache against cardpin.json (530 on any mismatch).
    let pin = CardPin::from_p8(inputs.cardpin_bytes)
        .map_err(|_| make_refusal(REF_530, "card/contribute/cardpin_invalid"))?;
    let convs = load_card_conventions(inputs.conventions_toml)
        .map_err(|_| make_refusal(REF_527, "registry/card_conventions"))?;
    let corpus = read_pinned(&pin, inputs.cached_files, &convs)?;

    // Step 2: Decode FMT-ASK-1 (527 outside TOML subset, 218 malformed).
    let asks = decode_asks_toml(inputs.asks_toml)?;

    // Step 3: Parse draft/twin through BD-449 reader (539 malformed, 538 spatial).
    let twin_id = format!("{}-twin", inputs.pack_id);
    let manifest_rel = format!("corpus/twins/{twin_id}/manifest.tsv");
    let props_rel = format!("corpus/twins/{twin_id}/properties.tsv");
    let mut twin_digests = BTreeMap::new();
    twin_digests.insert(
        manifest_rel.clone(),
        CardPinFile::file_digest(inputs.twin_manifest_tsv),
    );
    twin_digests.insert(
        props_rel,
        CardPinFile::file_digest(inputs.twin_properties_tsv),
    );
    let mut twin_sources = BTreeMap::new();
    twin_sources.insert(
        "properties.tsv".to_owned(),
        inputs.twin_properties_tsv.to_vec(),
    );
    let twin_pack = parse_pack(
        inputs.twin_manifest_tsv,
        &twin_sources,
        PackSource::downstream(&twin_id, &manifest_rel, twin_digests),
        &convs,
    )?;
    if twin_pack.pack_id != twin_id {
        return Err(make_refusal(
            REF_539,
            &format!(
                "card/contribute/twin_pack_id_mismatch={}",
                sanitize(&twin_pack.pack_id)
            ),
        ));
    }
    if twin_pack.twin_of.is_empty() {
        return Err(make_refusal(
            REF_539,
            &format!("card/contribute/missing_twin_of={}", sanitize(&twin_id)),
        ));
    }

    // Step 4: Resolve target ask (B3D-WP-14-49) and bind FMT-ASK-1 row.
    let target_ask = match inputs.ask_id {
        Some(a) => {
            if !twin_pack.twin_of.iter().any(|t| t == a) {
                return Err(make_refusal(
                    REF_110,
                    &format!("card/contribute/ask_not_in_twin={}", sanitize(a)),
                ));
            }
            a.to_owned()
        }
        None => twin_pack.twin_of[0].clone(),
    };
    let Some(ask_row) = asks.iter().find(|r| r.id == target_ask) else {
        return Err(make_refusal(
            REF_110,
            &format!("card/contribute/unknown_ask={}", sanitize(&target_ask)),
        ));
    };
    if ask_row.target != "frankensim" {
        return Err(make_refusal(
            REF_110,
            &format!(
                "card/contribute/non_frankensim_ask={}",
                sanitize(&target_ask)
            ),
        ));
    }

    // Step 5: Filter to target ask, promote upstream pack_id, strip every twin_of row.
    let UpstreamTsv {
        manifest: up_manifest,
        properties: up_props,
        claims: selected_claims,
    } = build_upstream_tsv_pair(
        &twin_pack,
        inputs.pack_id,
        &target_ask,
        inputs.twin_manifest_tsv,
        inputs.twin_properties_tsv,
    )?;

    // Step 6: Self-parse the generated upstream bundle through BD-449 reader as Upstream.
    let up_manifest_rel = format!("data/matdb/seed-v1/{}/manifest.tsv", inputs.pack_id);
    let up_props_rel = format!("data/matdb/seed-v1/{}/properties.tsv", inputs.pack_id);
    let mut up_digests = BTreeMap::new();
    up_digests.insert(
        up_manifest_rel.clone(),
        CardPinFile::file_digest(&up_manifest),
    );
    up_digests.insert(up_props_rel.clone(), CardPinFile::file_digest(&up_props));
    let mut up_sources = BTreeMap::new();
    up_sources.insert("properties.tsv".to_owned(), up_props.clone());
    let upstream_pack = parse_pack(
        &up_manifest,
        &up_sources,
        PackSource::upstream(inputs.pin_rev, &up_manifest_rel, up_digests),
        &convs,
    )?;
    verify_claims_match_upstream(&selected_claims, &upstream_pack, &corpus.conventions)?;

    // Step 7: Verify every independently checked FMT-ORACLE-1 capture (218 on any failure).
    for check in inputs.oracle_checks {
        let Some(claim) = upstream_pack.claim_by_property(&check.property) else {
            return Err(make_refusal(
                REF_218,
                &format!(
                    "card/contribute/oracle_unknown_property={}",
                    sanitize(&check.property)
                ),
            ));
        };
        verify_published_capture_match(
            claim,
            &check.capture,
            &check.twin_author,
            &check.independent,
        )?;
    }

    // Step 8: Build or validate FORESTRY_*.md and crates/xtask/tests/forestry_*.rs.
    let citations = extract_source_citations(&twin_pack, &selected_claims);
    let slug = make_slug(&target_ask, inputs.pack_id);

    let (guide_rel, guide_bytes) = match inputs.draft_guide_md {
        Some((fname, bytes)) => {
            if !valid_single_filename(fname, "FORESTRY_", ".md") || bytes.is_empty() {
                return Err(make_refusal(REF_218, "card/contribute/invalid_guide_name"));
            }
            if std::str::from_utf8(bytes).is_err() {
                return Err(make_refusal(REF_539, "card/contribute/guide_utf8"));
            }
            (format!("docs/forestry/{fname}"), bytes.to_vec())
        }
        None => {
            let fname = format!("FORESTRY_{}.md", slug.to_ascii_uppercase());
            (
                format!("docs/forestry/{fname}"),
                render_forestry_guide_md(
                    &upstream_pack,
                    ask_row,
                    inputs.pin_rev,
                    &citations,
                    &selected_claims,
                ),
            )
        }
    };

    let (fixture_rel, fixture_bytes) = match inputs.draft_fixture_rs {
        Some((fname, bytes)) => {
            if !valid_single_filename(fname, "forestry_", ".rs") || bytes.is_empty() {
                return Err(make_refusal(
                    REF_218,
                    "card/contribute/invalid_fixture_name",
                ));
            }
            let text = std::str::from_utf8(bytes)
                .map_err(|_| make_refusal(REF_539, "card/contribute/fixture_utf8"))?;
            if !text.contains(inputs.pack_id) {
                return Err(make_refusal(
                    REF_218,
                    "card/contribute/fixture_missing_pack_id",
                ));
            }
            for c in &selected_claims {
                if !text.contains(&c.property) {
                    return Err(make_refusal(
                        REF_218,
                        &format!(
                            "card/contribute/fixture_missing_property={}",
                            sanitize(&c.property)
                        ),
                    ));
                }
            }
            (format!("crates/xtask/tests/{fname}"), bytes.to_vec())
        }
        None => {
            let fname = format!("forestry_{slug}.rs");
            (
                format!("crates/xtask/tests/{fname}"),
                render_forestry_fixture_rs(
                    &upstream_pack,
                    ask_row,
                    inputs.pin_rev,
                    &selected_claims,
                ),
            )
        }
    };

    // Step 9: Assemble sorted patch file map and render deterministic UNCOMPILED git format-patch.
    let mut patch_files = BTreeMap::new();
    patch_files.insert(up_manifest_rel, up_manifest);
    patch_files.insert(up_props_rel, up_props);
    patch_files.insert(guide_rel.clone(), guide_bytes.clone());
    patch_files.insert(fixture_rel.clone(), fixture_bytes.clone());

    let mut bundle_digests = BTreeMap::new();
    for (rel, bytes) in &patch_files {
        bundle_digests.insert(rel.clone(), sha256(bytes).to_hex());
    }

    let patch_bytes =
        render_uncompiled_format_patch(inputs.pack_id, ask_row, inputs.pin_rev, &patch_files)?;
    let patch_sha256 = sha256(&patch_bytes).to_hex();
    let patch_rel_path = format!("{OUTBOX_REL_ROOT}/{target_ask}/{patch_sha256}.patch");
    let fixture_sha256 = sha256(&fixture_bytes).to_hex();
    let guide_sha256 = sha256(&guide_bytes).to_hex();
    let claim_ids = selected_claims.iter().map(|c| c.claim_id.clone()).collect();

    Ok(PreparedContribution {
        ask_id: target_ask,
        pack_id: inputs.pack_id.to_owned(),
        twin_id,
        pin_rev: inputs.pin_rev.to_owned(),
        status: "Drafted".to_owned(),
        patch_rel_path,
        patch_sha256,
        patch_bytes,
        bundle_digests,
        source_citations: citations,
        fixture_name: fixture_rel,
        fixture_sha256,
        oracle_checks_passed: inputs.oracle_checks.len(),
        guide_name: guide_rel,
        guide_sha256,
        claim_ids,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::embedded_corpus;
    use crate::cards::reader::{ACTIVE_FF_SIM_REV, UNIT_DIMENSIONLESS};
    use fforest_core::data_contract::{LicenceSet, LicenceTierKey};
    use fforest_core::ids::{BeadId, Digest32, OracleId, PersonId, RoleId, SourceId};
    use fforest_core::refusal::{REF_538, REF_539};
    use fforest_core::time::ForestTime;

    const UPSTREAM_ASKS_TOML: &[u8] = include_bytes!("../../../../registries/upstream_asks.toml");

    fn loblolly_twin() -> (&'static [u8], &'static [u8]) {
        embedded_corpus::TWIN_PACKS
            .iter()
            .find(|(id, _, _)| *id == "pine-loblolly-fpl-gtr282-twin")
            .map(|(_, m, p)| (*m, *p))
            .expect("loblolly twin embedded")
    }

    #[test]
    fn k0_prepare_deterministic_and_strips_twin_marks() {
        let files = embedded_corpus::pinned_file_map();
        let (manifest, props) = loblolly_twin();
        let inputs = DraftInputs {
            pack_id: "pine-loblolly-fpl-gtr282",
            ask_id: Some("UA-FSIM-1"),
            pin_rev: ACTIVE_FF_SIM_REV,
            cardpin_bytes: embedded_corpus::CARDPIN_JSON,
            cached_files: &files,
            conventions_toml: embedded_corpus::CARD_CONVENTIONS_TOML,
            asks_toml: UPSTREAM_ASKS_TOML,
            twin_manifest_tsv: manifest,
            twin_properties_tsv: props,
            draft_guide_md: None,
            draft_fixture_rs: None,
            oracle_checks: &[],
        };
        let p1 = prepare_contribution(&inputs).expect("p1");
        let p2 = prepare_contribution(&inputs).expect("p2");
        assert_eq!(p1.patch_bytes, p2.patch_bytes);
        assert_eq!(p1.patch_sha256, p2.patch_sha256);
        assert_eq!(p1.status, "Drafted");
        assert_eq!(
            p1.patch_rel_path,
            format!(
                "outbox/upstream/frankensim/UA-FSIM-1/{}.patch",
                p1.patch_sha256
            )
        );
        let text = std::str::from_utf8(&p1.patch_bytes).unwrap();
        assert!(text.contains("UNCOMPILED"));
        assert!(text.contains("+pack_id\tpine-loblolly-fpl-gtr282\n"));
        assert!(!text.contains("+twin_of\t"));
        assert!(text.contains("data/matdb/seed-v1/pine-loblolly-fpl-gtr282/manifest.tsv"));
        assert!(text.contains("data/matdb/seed-v1/pine-loblolly-fpl-gtr282/properties.tsv"));
        assert!(text.contains("FORESTRY_"));
        assert!(text.contains("crates/xtask/tests/forestry_"));
    }

    #[test]
    fn k0_prepare_shared_twin_one_ask_ua_fsim_2() {
        let files = embedded_corpus::pinned_file_map();
        let (manifest, props) = loblolly_twin();
        let inputs = DraftInputs {
            pack_id: "pine-loblolly-fpl-gtr282",
            ask_id: Some("UA-FSIM-2"),
            pin_rev: ACTIVE_FF_SIM_REV,
            cardpin_bytes: embedded_corpus::CARDPIN_JSON,
            cached_files: &files,
            conventions_toml: embedded_corpus::CARD_CONVENTIONS_TOML,
            asks_toml: UPSTREAM_ASKS_TOML,
            twin_manifest_tsv: manifest,
            twin_properties_tsv: props,
            draft_guide_md: None,
            draft_fixture_rs: None,
            oracle_checks: &[],
        };
        let prep = prepare_contribution(&inputs).expect("UA-FSIM-2");
        assert_eq!(prep.ask_id, "UA-FSIM-2");
        assert_eq!(
            prep.claim_ids,
            vec![
                "bark-sg-basic",
                "bark-vol-frac",
                "wood-carbon-frac",
                "bark-carbon-frac",
            ]
        );
        let text = std::str::from_utf8(&prep.patch_bytes).unwrap();
        assert!(!text.contains("+twin_of\t"));
        assert!(!text.contains("+scalar\tsg-basic\t"));
        assert!(!text.contains("+scalar\tmoe-bending-12\t"));
        assert!(text.contains("+scalar\tbark-sg-basic\t"));
        assert!(text.contains("+scalar\twood-carbon-frac\t"));
    }

    #[test]
    fn k0_oracle_check_mismatch_and_same_principal_refuse_218() {
        let files = embedded_corpus::pinned_file_map();
        let (manifest, props) = loblolly_twin();
        let author = Principal::Human {
            person: PersonId::new("author-a").unwrap(),
            role: RoleId::new("analyst").unwrap(),
        };
        let reviewer = Principal::Human {
            person: PersonId::new("reviewer-b").unwrap(),
            role: RoleId::new("analyst").unwrap(),
        };
        let make_capture = |by: Principal| OracleCaptureRecord {
            oracle: OracleId::Published {
                source: SourceId::new("fpl-gtr-282").unwrap(),
            },
            tool_sha256: None,
            version: "2021".to_owned(),
            platform: "published-table".to_owned(),
            inputs: Digest32([0x11; 32]),
            outputs: Digest32([0x22; 32]),
            command: "independent-transcription".to_owned(),
            captured_by: by,
            reviewed_by: Some(author.clone()),
            captured_at: ForestTime::from_micros(1_760_000_000_000_000),
            licence: LicenceSet {
                tiers: BTreeSet::from([LicenceTierKey::T1]),
                sources: BTreeMap::new(),
            },
            bead: BeadId::new("BD-452").unwrap(),
        };

        // Matching independent capture succeeds.
        let ok_check = FixtureOracleCheck {
            property: "specific_gravity_basic".to_owned(),
            capture: make_capture(reviewer.clone()),
            twin_author: author.clone(),
            independent: MaterialQty {
                si: 0.47,
                unit: UNIT_DIMENSIONLESS,
                source_unit: "1".to_owned(),
            },
        };
        let inputs_ok = DraftInputs {
            pack_id: "pine-loblolly-fpl-gtr282",
            ask_id: Some("UA-FSIM-1"),
            pin_rev: ACTIVE_FF_SIM_REV,
            cardpin_bytes: embedded_corpus::CARDPIN_JSON,
            cached_files: &files,
            conventions_toml: embedded_corpus::CARD_CONVENTIONS_TOML,
            asks_toml: UPSTREAM_ASKS_TOML,
            twin_manifest_tsv: manifest,
            twin_properties_tsv: props,
            draft_guide_md: None,
            draft_fixture_rs: None,
            oracle_checks: &[ok_check],
        };
        assert!(prepare_contribution(&inputs_ok).is_ok());

        // Mismatched value refuses 218.
        let bad_val = FixtureOracleCheck {
            property: "specific_gravity_basic".to_owned(),
            capture: make_capture(reviewer),
            twin_author: author.clone(),
            independent: MaterialQty {
                si: 0.51,
                unit: UNIT_DIMENSIONLESS,
                source_unit: "1".to_owned(),
            },
        };
        let inputs_bad = DraftInputs {
            oracle_checks: &[bad_val],
            ..inputs_ok
        };
        assert_eq!(
            prepare_contribution(&inputs_bad).unwrap_err().code(),
            REF_218
        );

        // Same principal refuses 218.
        let same_p = FixtureOracleCheck {
            property: "specific_gravity_basic".to_owned(),
            capture: make_capture(author.clone()),
            twin_author: author,
            independent: MaterialQty {
                si: 0.47,
                unit: UNIT_DIMENSIONLESS,
                source_unit: "1".to_owned(),
            },
        };
        let inputs_same = DraftInputs {
            oracle_checks: &[same_p],
            ..inputs_ok
        };
        assert_eq!(
            prepare_contribution(&inputs_same).unwrap_err().code(),
            REF_218
        );
    }

    #[test]
    fn k0_spatial_and_malformed_drafts_refuse_538_and_539() {
        let files = embedded_corpus::pinned_file_map();
        let (manifest, props) = loblolly_twin();
        let mut spatial_manifest = manifest.to_vec();
        spatial_manifest.extend_from_slice(b"axis\tlat\tlat\tdimensional\n");
        let inputs_538 = DraftInputs {
            pack_id: "pine-loblolly-fpl-gtr282",
            ask_id: Some("UA-FSIM-1"),
            pin_rev: ACTIVE_FF_SIM_REV,
            cardpin_bytes: embedded_corpus::CARDPIN_JSON,
            cached_files: &files,
            conventions_toml: embedded_corpus::CARD_CONVENTIONS_TOML,
            asks_toml: UPSTREAM_ASKS_TOML,
            twin_manifest_tsv: &spatial_manifest,
            twin_properties_tsv: props,
            draft_guide_md: None,
            draft_fixture_rs: None,
            oracle_checks: &[],
        };
        assert_eq!(
            prepare_contribution(&inputs_538).unwrap_err().code(),
            REF_538
        );

        let inputs_539 = DraftInputs {
            twin_manifest_tsv: b"not-a-valid-header\n",
            ..inputs_538
        };
        assert_eq!(
            prepare_contribution(&inputs_539).unwrap_err().code(),
            REF_539
        );
    }
}
