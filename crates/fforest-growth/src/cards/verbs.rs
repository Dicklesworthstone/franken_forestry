//! M0 substrate card verb leaves: `card_show`, `card_explain`, `card_verify`
//! (BD-821; B3D-WP-14-47 (1), (3), (4), B3D-WP-14-49).
//!
//! Pure K0 read-only `pub fn`s returning canonical P-8 JSON bytes or a typed S0 [`Refusal`].
//! Performs zero filesystem writes or I/O (`xtask check-caps` clean); `fforest-cli` layer-U
//! adapters load bytes from disk and invoke these leaves directly.

use std::collections::BTreeMap;

use fforest_core::assurance::{CardPin, GateMeasurementRecord, GitObjectId};
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::card_conventions::load_card_conventions;
use fforest_core::ids::Milestone;
use fforest_core::refusal::{REF_110, REF_218, REF_527, REF_529, Refusal};

use super::asks::decode_asks_toml;
use super::law::{WoodEquation, law_completeness};
use super::reader::{
    CardClaim, CardCorpus, CardSource, CardUncertainty, CardValue, basis_of, basis_string,
    make_refusal, read_pinned, ref_530,
};
use super::twins::{twin_card, twin_for_species, upstream_card};

/// Next-action command required on `card explain` payloads (B3D-WP-14-10).
pub const CARD_EXPLAIN_NEXT_ACTION: &str = "fforest substrate ask list --repo frankensim";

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

fn value_to_p8(v: &CardValue) -> Value {
    match v {
        CardValue::Scalar(q) => obj([
            ("kind", Value::str("scalar")),
            ("si", Value::Float(q.si)),
            ("source_unit", Value::str(&q.source_unit)),
            ("unit_id", Value::Int(i128::from(q.unit.0))),
        ]),
        CardValue::Curve {
            axis,
            points,
            linear,
        } => obj([
            ("axis", Value::str(axis)),
            ("kind", Value::str("curve")),
            ("linear", Value::Bool(*linear)),
            (
                "points",
                Value::Array(
                    points
                        .iter()
                        .map(|(x, y)| {
                            obj([
                                ("x_si", Value::Float(x.si)),
                                ("x_source_unit", Value::str(&x.source_unit)),
                                ("y_si", Value::Float(y.si)),
                                ("y_source_unit", Value::str(&y.source_unit)),
                            ])
                        })
                        .collect(),
                ),
            ),
        ]),
    }
}

fn uncertainty_to_p8(u: &CardUncertainty) -> Value {
    match u {
        CardUncertainty::Unstated => obj([("kind", Value::str("unstated"))]),
        CardUncertainty::Absolute {
            half_width,
            confidence,
        } => obj([
            ("confidence", Value::Float(*confidence)),
            ("half_width_si", Value::Float(half_width.si)),
            ("half_width_unit", Value::str(&half_width.source_unit)),
            ("kind", Value::str("absolute")),
        ]),
        CardUncertainty::Relative {
            half_fraction,
            confidence,
        } => obj([
            ("confidence", Value::Float(*confidence)),
            ("half_fraction", Value::Float(*half_fraction)),
            ("kind", Value::str("relative")),
        ]),
    }
}

fn source_to_p8(src: &CardSource) -> Value {
    match src {
        CardSource::Upstream { path, rev, line } => obj([
            ("kind", Value::str("Upstream")),
            ("line", Value::Int(i128::from(*line))),
            ("path", Value::str(path)),
            ("rev", Value::str(rev)),
        ]),
        CardSource::Downstream { card, twin_of } => obj([
            ("card", Value::str(card)),
            ("kind", Value::str("Downstream")),
            ("twin_of", twin_of.as_deref().map_or(Value::Null, Value::str)),
        ]),
    }
}

fn validity_to_p8(claim: &CardClaim) -> Value {
    let mut entries = Vec::with_capacity(claim.validity_ranges.len());
    for (axis, (lo, hi, unit, src_unit)) in &claim.validity_ranges {
        entries.push(obj([
            ("axis", Value::str(axis)),
            ("hi_si", Value::Float(*hi)),
            ("lo_si", Value::Float(*lo)),
            ("source_unit", Value::str(src_unit)),
            ("unit_id", Value::Int(i128::from(unit.0))),
        ]));
    }
    Value::Array(entries)
}

/// M0 leaf for `fforest substrate card show <species> --property <name>` (BD-821).
///
/// Looks up `<species>` (upstream pack via `upstream_card` refusing `537` if unlanded, or
/// explicit twin via `twin_card` when `<species>` names a twin id), resolves the property's
/// typed basis via `basis_of` (refusing `531` if unmapped), and encodes canonical P-8 JSON
/// containing value (SI + source unit), unit, basis, validity, class, colour, source, and twin status.
pub fn card_show(corpus: &CardCorpus, species: &str, property: &str) -> Result<Vec<u8>, Refusal> {
    let pack = if corpus.twins.contains_key(species) {
        twin_card(corpus, species)?
    } else {
        upstream_card(corpus, species)?
    };
    let Some(claim) = pack.claim_by_property(property) else {
        return Err(make_refusal(
            REF_110,
            &format!(
                "card/species={}/property={}",
                sanitize(species),
                sanitize(property)
            ),
        ));
    };
    // Enforce INV-CARD-2 at read time: unmapped SG or moisture properties refuse 531.
    let resolved_basis = basis_of(pack, property, &corpus.conventions)?;
    let unit_str = match &claim.value {
        CardValue::Scalar(q) => q.source_unit.as_str(),
        CardValue::Curve { points, .. } => points[0].1.source_unit.as_str(),
    };
    let twin_status = match twin_for_species(corpus, species) {
        Some(t) => obj([
            ("has_twin", Value::Bool(true)),
            ("is_twin_pack", Value::Bool(pack.is_twin)),
            ("twin_id", Value::str(&t.pack_id)),
            (
                "twin_of",
                Value::Array(t.twin_of.iter().map(Value::str).collect()),
            ),
        ]),
        None => obj([
            ("has_twin", Value::Bool(false)),
            ("is_twin_pack", Value::Bool(pack.is_twin)),
            ("twin_id", Value::Null),
            ("twin_of", Value::Array(Vec::new())),
        ]),
    };

    let root = obj([
        ("basis", Value::str(basis_string(&resolved_basis))),
        ("claim_id", Value::str(&claim.claim_id)),
        ("class", claim.class.to_value()),
        ("colour", Value::str(claim.colour.as_str())),
        ("method", Value::str(claim.measurand.method.as_str())),
        ("property", Value::str(&claim.property)),
        ("source", source_to_p8(&claim.source)),
        ("species", Value::str(&pack.pack_id)),
        ("twin_status", twin_status),
        ("uncertainty", uncertainty_to_p8(&claim.uncertainty)),
        ("unit", Value::str(unit_str)),
        ("validity", validity_to_p8(claim)),
        ("value", value_to_p8(&claim.value)),
    ]);
    Ok(canonical::encode(&root)?)
}

/// M0 leaf for `fforest substrate card explain <species> --law wood_moisture` (BD-821).
///
/// Computes `LawCompleteness` for Eq. 4-5, Eq. 4-9 and Eq. 5-3, joins every `twin_of` ask of
/// any matching twin against `FMT-ASK-1` (`asks_toml_bytes`, refusing `218`/`527` on a malformed
/// register), and returns canonical P-8 JSON with exit 0 even when equations are incomplete
/// (B3D-WP-14-47 (4), (5), B3D-WP-14-49).
pub fn card_explain(
    corpus: &CardCorpus,
    asks_toml_bytes: &[u8],
    species: &str,
    law_name: &str,
) -> Result<Vec<u8>, Refusal> {
    if law_name != "wood_moisture" {
        return Err(make_refusal(
            REF_110,
            &format!("card/explain/law={}", sanitize(law_name)),
        ));
    }
    let ask_rows = decode_asks_toml(asks_toml_bytes)?;

    let mut eq_values = Vec::with_capacity(3);
    for eq in WoodEquation::ALL {
        let comp = law_completeness(corpus, species, eq)?;
        eq_values.push(obj([
            ("complete", Value::Bool(comp.is_complete())),
            ("equation", Value::str(comp.equation.as_str())),
            (
                "missing",
                Value::Array(comp.missing.iter().map(Value::str).collect()),
            ),
            (
                "present",
                Value::Array(comp.present.iter().map(Value::str).collect()),
            ),
            ("species", Value::str(&comp.species)),
        ]));
    }

    // Join EVERY sorted `twin_of` row of a matching twin to its FMT-ASK-1 row (B3D-WP-14-16, -49).
    let (twin_id_val, joined_asks) = match twin_for_species(corpus, species) {
        Some(twin) => {
            let mut joined = Vec::new();
            for ask_id in &twin.twin_of {
                if let Some(row) = ask_rows.iter().find(|r| &r.id == ask_id) {
                    joined.push(obj([
                        ("fallback", Value::str(&row.fallback)),
                        ("id", Value::str(&row.id)),
                        ("needed", Value::str(&row.needed)),
                        ("status", Value::str(&row.status)),
                    ]));
                } else {
                    return Err(make_refusal(
                        REF_218,
                        &format!("card/explain/unknown_ask={}", sanitize(ask_id)),
                    ));
                }
            }
            (Value::str(&twin.pack_id), joined)
        }
        None => (Value::Null, Vec::new()),
    };

    let root = obj([
        ("asks", Value::Array(joined_asks)),
        ("equations", Value::Array(eq_values)),
        ("law", Value::str(law_name)),
        ("next_action", Value::str(CARD_EXPLAIN_NEXT_ACTION)),
        ("species", Value::str(species)),
        ("twin_id", twin_id_val),
    ]);
    Ok(canonical::encode(&root)?)
}

/// M0 leaf for `fforest substrate card verify --pin <rev>` (BD-821).
///
/// Refuses `529` on an abbreviated or tag-only rev, re-checks cached bundle digests and grammar
/// through `read_pinned` (refusing `530`, `538`, `539`), decodes any exported `GATE-CARD-01a`
/// `(M0, "seed-v1")` `FMT-GATEREC-1` record through S0 `fforest-core::assurance` verifying its
/// `derive_key("FMT-GATEREC-1")` digest (B3D-WP-14-47 (3)), and returns the verdict/record digest
/// or `"no record"` as exit-0 P-8 data. Writes nothing.
pub fn card_verify(
    rev: &str,
    cardpin_json: &[u8],
    cached_files: &BTreeMap<String, Vec<u8>>,
    conventions_toml: &[u8],
    exported_records: &[(String, Vec<u8>)],
) -> Result<Vec<u8>, Refusal> {
    if GitObjectId::parse(rev).is_none() {
        return Err(make_refusal(
            REF_529,
            &format!("card/pin={}", sanitize(rev)),
        ));
    }
    let pin = CardPin::from_p8(cardpin_json)
        .map_err(|_| ref_530(rev, "cardpin.json", "invalid_manifest"))?;
    if pin.fsim_rev != rev {
        return Err(ref_530(rev, "cardpin.json", "rev_mismatch"));
    }
    let convs = load_card_conventions(conventions_toml)
        .map_err(|_| make_refusal(REF_527, "registry/card_conventions"))?;

    // Re-verify cache digests (530) and parse every pinned bundle (538/539).
    let corpus = read_pinned(&pin, cached_files, &convs)?;
    let pin_digest = CardPin::digest_of_bytes(cardpin_json);

    // Inspect exported GATE-CARD-01a records at slot (M0, "seed-v1") using S0 types only.
    let mut matched: Option<(String, GateMeasurementRecord)> = None;
    for (stem, raw) in exported_records {
        let rec = GateMeasurementRecord::from_p8(raw)
            .map_err(|_| make_refusal(REF_218, &format!("gate/card01a/{}", sanitize(stem))))?;
        let computed = rec
            .id()
            .map_err(|_| make_refusal(REF_218, &format!("gate/card01a/{}", sanitize(stem))))?;
        let raw_id = GateMeasurementRecord::id_of_bytes(raw);
        if computed != raw_id {
            return Err(make_refusal(
                REF_218,
                &format!("gate/card01a/{}/digest_mismatch", sanitize(stem)),
            ));
        }
        let computed_hex = computed.to_hex();
        if stem.len() == 64 && stem != &computed_hex {
            return Err(make_refusal(
                REF_218,
                &format!("gate/card01a/{}/filename_mismatch", sanitize(stem)),
            ));
        }
        if rec.gate.as_str() == "GATE-CARD-01a"
            && rec.milestone == Milestone::M0
            && rec.scope == "seed-v1"
        {
            matched = Some((computed_hex, rec));
        }
    }

    let packs: Vec<Value> = corpus.packs.keys().map(Value::str).collect();
    let root = match matched {
        Some((id_hex, rec)) => obj([
            ("gate", Value::str("GATE-CARD-01a")),
            ("gate_record_id", Value::str(id_hex)),
            ("pack_count", Value::Int(i128::try_from(packs.len()).unwrap_or(0))),
            ("packs", Value::Array(packs)),
            ("pin_digest", Value::str(pin_digest.to_hex())),
            ("pin_rev", Value::str(rev)),
            ("run", Value::Int(i128::from(rec.run))),
            ("status", Value::str("recorded")),
            ("verdict", rec.verdict.to_value()),
        ]),
        None => obj([
            ("gate", Value::str("GATE-CARD-01a")),
            ("gate_record_id", Value::Null),
            ("pack_count", Value::Int(i128::try_from(packs.len()).unwrap_or(0))),
            ("packs", Value::Array(packs)),
            ("pin_digest", Value::str(pin_digest.to_hex())),
            ("pin_rev", Value::str(rev)),
            ("run", Value::Null),
            ("status", Value::str("no record")),
            ("verdict", Value::Null),
        ]),
    };
    Ok(canonical::encode(&root)?)
}

#[cfg(test)]
mod tests {
    use fforest_core::assurance::{GateMeasurementRecord, GitObjectId, Verdict};
    use fforest_core::ids::{BeadId, Digest32, GateId, HostId, Milestone, Sha256};
    use fforest_core::refusal::{REF_218, REF_529, REF_530, REF_531, REF_537};

    use super::*;
    use crate::cards::embedded_corpus;
    use crate::cards::reader::ACTIVE_FF_SIM_REV;

    fn as_num(v: &Value) -> Option<f64> {
        match v {
            Value::Float(f) => Some(*f),
            Value::Int(i) => Some(*i as f64),
            _ => None,
        }
    }

    fn full_corpus() -> CardCorpus {
        let pin = CardPin::from_p8(embedded_corpus::CARDPIN_JSON).unwrap();
        let files = embedded_corpus::pinned_file_map();
        let convs = load_card_conventions(embedded_corpus::CARD_CONVENTIONS_TOML).unwrap();
        let mut corpus = read_pinned(&pin, &files, &convs).unwrap();
        for &(twin_id, manifest, props) in embedded_corpus::TWIN_PACKS {
            let mut src = BTreeMap::new();
            src.insert("properties.tsv".to_owned(), props.to_vec());
            corpus.insert_twin(twin_id, manifest, &src, &convs).unwrap();
        }
        corpus
    }

    #[test]
    fn card_show_sitka_moe_and_basis_and_twin_status() {
        let corpus = full_corpus();
        let out = card_show(
            &corpus,
            "spruce-sitka-fpl-gtr282",
            "modulus_of_elasticity_bending",
        )
        .unwrap();
        let v = canonical::decode(&out).unwrap();
        assert_eq!(v.get("unit").and_then(Value::as_str), Some("MPa"));
        assert_eq!(
            v.get("value").and_then(|x| x.get("si")).and_then(as_num),
            Some(10_800.0e6)
        );
        assert_eq!(
            v.get("source")
                .and_then(|x| x.get("line"))
                .and_then(Value::as_int),
            Some(49)
        );
        assert_eq!(
            v.get("source")
                .and_then(|x| x.get("path"))
                .and_then(Value::as_str),
            Some("data/matdb/seed-v1/spruce-sitka-fpl-gtr282/properties.tsv")
        );

        // GTR-190 basic SG returns "Gravity.Basic".
        let teak_out =
            card_show(&corpus, "teak-fpl-gtr190", "specific_gravity_green_basis").unwrap();
        let tv = canonical::decode(&teak_out).unwrap();
        assert_eq!(tv.get("basis").and_then(Value::as_str), Some("Gravity.Basic"));

        // Loblolly upstream reports twin_status naming its twin and all 3 twin_of asks.
        let lob_out = card_show(
            &corpus,
            "pine-loblolly-fpl-gtr282",
            "modulus_of_elasticity_bending",
        )
        .unwrap();
        let lv = canonical::decode(&lob_out).unwrap();
        assert_eq!(
            lv.get("twin_status")
                .and_then(|x| x.get("twin_id"))
                .and_then(Value::as_str),
            Some("pine-loblolly-fpl-gtr282-twin")
        );
        let twin_of = lv
            .get("twin_status")
            .and_then(|x| x.get("twin_of"))
            .and_then(Value::as_array)
            .unwrap();
        assert_eq!(twin_of.len(), 3);

        // Twin pack returns Downstream source.
        let twin_out = card_show(
            &corpus,
            "pine-loblolly-fpl-gtr282-twin",
            "specific_gravity_basic",
        )
        .unwrap();
        let twv = canonical::decode(&twin_out).unwrap();
        assert_eq!(
            twv.get("source")
                .and_then(|x| x.get("kind"))
                .and_then(Value::as_str),
            Some("Downstream")
        );
        assert_eq!(
            twv.get("source")
                .and_then(|x| x.get("twin_of"))
                .and_then(Value::as_str),
            Some("UA-FSIM-1")
        );
    }

    #[test]
    fn card_show_refusals_537_and_531() {
        let corpus = full_corpus();
        // Unlanded species refuses 537 (exit 6).
        let err = card_show(
            &corpus,
            "nonexistent-species-fpl-gtr282",
            "specific_gravity_basic",
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_537);
        assert_eq!(err.exit().0, 6);

        // Unmapped moisture property refuses 531 (exit 3).
        let err531 = card_show(
            &corpus,
            "pine-loblolly-fpl-gtr282",
            "fiber_saturation_moisture_content",
        )
        .unwrap_err();
        assert_eq!(err531.code(), REF_531);
        assert_eq!(err531.exit().0, 3);
    }

    #[test]
    fn card_explain_loblolly_joins_every_twin_of_row_exit_0() {
        let corpus = full_corpus();
        let bytes = card_explain(
            &corpus,
            embedded_corpus::UPSTREAM_ASKS_TOML,
            "pine-loblolly-fpl-gtr282",
            "wood_moisture",
        )
        .unwrap();
        let v = canonical::decode(&bytes).unwrap();
        assert_eq!(
            v.get("next_action").and_then(Value::as_str),
            Some(CARD_EXPLAIN_NEXT_ACTION)
        );
        assert_eq!(
            v.get("twin_id").and_then(Value::as_str),
            Some("pine-loblolly-fpl-gtr282-twin")
        );
        let eqs = v.get("equations").and_then(Value::as_array).unwrap();
        assert_eq!(eqs.len(), 3);
        let eq49 = eqs
            .iter()
            .find(|e| e.get("equation").and_then(Value::as_str) == Some("Eq4_9"))
            .unwrap();
        assert_eq!(eq49.get("complete").and_then(Value::as_bool), Some(true));
        let eq53 = eqs
            .iter()
            .find(|e| e.get("equation").and_then(Value::as_str) == Some("Eq5_3"))
            .unwrap();
        assert_eq!(eq53.get("complete").and_then(Value::as_bool), Some(false));
        let missing = eq53.get("missing").and_then(Value::as_array).unwrap();
        assert_eq!(missing.len(), 2);

        // All 3 twin_of rows (UA-FSIM-1, UA-FSIM-2, UA-FSIM-3) joined in sorted order!
        let asks = v.get("asks").and_then(Value::as_array).unwrap();
        assert_eq!(asks.len(), 3);
        assert_eq!(asks[0].get("id").and_then(Value::as_str), Some("UA-FSIM-1"));
        assert_eq!(asks[0].get("status").and_then(Value::as_str), Some("Drafted"));
        assert_eq!(asks[1].get("id").and_then(Value::as_str), Some("UA-FSIM-2"));
        assert_eq!(asks[2].get("id").and_then(Value::as_str), Some("UA-FSIM-3"));

        // Malformed FMT-ASK-1 refuses 218.
        let bad = b"[[ask]]\nid = \"UA-FSIM-1\"\nneeded = 99\n";
        let err = card_explain(&corpus, bad, "pine-loblolly-fpl-gtr282", "wood_moisture")
            .unwrap_err();
        assert_eq!(err.code(), REF_218);
        assert_eq!(err.exit().0, 8);
    }

    #[test]
    fn card_verify_no_record_recorded_digest_tampered_and_abbrev() {
        let files = embedded_corpus::pinned_file_map();
        // No exported record returns "no record" as exit-0 data.
        let out = card_verify(
            ACTIVE_FF_SIM_REV,
            embedded_corpus::CARDPIN_JSON,
            &files,
            embedded_corpus::CARD_CONVENTIONS_TOML,
            &[],
        )
        .unwrap();
        let v = canonical::decode(&out).unwrap();
        assert_eq!(v.get("status").and_then(Value::as_str), Some("no record"));
        assert_eq!(v.get("pack_count").and_then(Value::as_int), Some(36));

        // Abbreviated rev refuses 529 (exit 8).
        let err529 = card_verify(
            "f2cc89fb",
            embedded_corpus::CARDPIN_JSON,
            &files,
            embedded_corpus::CARD_CONVENTIONS_TOML,
            &[],
        )
        .unwrap_err();
        assert_eq!(err529.code(), REF_529);
        assert_eq!(err529.exit().0, 8);

        // Tampered cache file refuses 530 (exit 6).
        let mut tampered = files.clone();
        let k = tampered.keys().next().unwrap().clone();
        tampered.get_mut(&k).unwrap()[0] ^= 0x01;
        let err530 = card_verify(
            ACTIVE_FF_SIM_REV,
            embedded_corpus::CARDPIN_JSON,
            &tampered,
            embedded_corpus::CARD_CONVENTIONS_TOML,
            &[],
        )
        .unwrap_err();
        assert_eq!(err530.code(), REF_530);
        assert_eq!(err530.exit().0, 6);

        // Exported GATE-CARD-01a FMT-GATEREC-1 record decodes via S0 and verifies its digest!
        let rec = GateMeasurementRecord {
            gate: GateId::new("GATE-CARD-01a").unwrap(),
            definition: Digest32([0x11; 32]),
            scope: "seed-v1".to_owned(),
            milestone: Milestone::M0,
            run: 1,
            alpha_run: None,
            command: vec!["xtask".to_owned(), "cards".to_owned(), "verify".to_owned()],
            exit_code: 0,
            inputs: vec![CardPin::digest_of_bytes(embedded_corpus::CARDPIN_JSON)],
            outputs: Digest32([0x44; 32]),
            commit: GitObjectId::parse(ACTIVE_FF_SIM_REV).unwrap(),
            tree: GitObjectId::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap(),
            xtask_sha256: Sha256([0x22; 32]),
            cargo_lock_sha256: Sha256([0x33; 32]),
            host: HostId::new("test-host").unwrap(),
            measurements: Digest32([0x55; 32]),
            n: 36,
            n_eff: None,
            synthetic: false,
            verdict: Verdict::Fail,
            applicability_evidence: None,
            dispositions: Vec::new(),
            bead: BeadId::new("BD-453").unwrap(),
        };
        let raw = rec.to_p8().unwrap();
        let rec_id = rec.id().unwrap().to_hex();
        let out_rec = card_verify(
            ACTIVE_FF_SIM_REV,
            embedded_corpus::CARDPIN_JSON,
            &files,
            embedded_corpus::CARD_CONVENTIONS_TOML,
            &[(rec_id.clone(), raw)],
        )
        .unwrap();
        let vr = canonical::decode(&out_rec).unwrap();
        assert_eq!(vr.get("status").and_then(Value::as_str), Some("recorded"));
        assert_eq!(
            vr.get("gate_record_id").and_then(Value::as_str),
            Some(rec_id.as_str())
        );
        assert_eq!(vr.get("run").and_then(Value::as_int), Some(1));
    }

    #[test]
    fn card_show_roundtrip_every_consumed_claim() {
        let corpus = full_corpus();
        for pack in corpus.packs.values() {
            let mut seen_props = std::collections::BTreeSet::new();
            for c in &pack.claims {
                if !seen_props.insert(c.property.as_str()) {
                    continue;
                }
                if basis_of(pack, &c.property, &corpus.conventions).is_err() {
                    continue;
                }
                let out = card_show(&corpus, &pack.pack_id, &c.property).unwrap();
                let v = canonical::decode(&out).unwrap();
                if let CardValue::Scalar(q) = &c.value {
                    let got = v
                        .get("value")
                        .and_then(|x| x.get("si"))
                        .and_then(as_num)
                        .unwrap();
                    assert_eq!(got.to_bits(), q.si.to_bits());
                }
            }
        }
    }
}
