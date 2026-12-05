//! §32.5 Downstream twin corpus lookup and `FFOREST-REF-537` guard (BD-451; INV-CARD-1).
//!
//! Twins are page-cited, format-identical `material-tsv-v1` v3 packs under
//! `corpus/twins/<pack_id>-twin/{manifest.tsv, properties.tsv}` parsed by the
//! identical BD-449 reader. An upstream lookup (`upstream_card`) never silently
//! substitutes a twin: it refuses `FFOREST-REF-537` (exit 6) naming the labelled
//! twin id when one exists.

use fforest_core::assurance::OracleCaptureRecord;
use fforest_core::ids::{OracleId, Principal};
use fforest_core::refusal::{REF_218, REF_537, Refusal};

use super::reader::{CardClaim, CardCorpus, CardValue, MaterialQty, Pack, make_refusal};

fn sanitize(raw: &str) -> String {
    raw.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '-') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// Return the pinned upstream pack for `pack`.
///
/// Never silently returns a downstream twin (INV-CARD-1): when `pack` is not at the pin,
/// refuses `FFOREST-REF-537` (exit 6) naming the labelled twin id if one is present, or `none`.
pub fn upstream_card<'a>(corpus: &'a CardCorpus, pack: &str) -> Result<&'a Pack, Refusal> {
    if let Some(p) = corpus.packs.get(pack) {
        return Ok(p);
    }
    let twin_label = twin_for_species(corpus, pack)
        .map(|t| t.pack_id.as_str())
        .unwrap_or("none");
    let loc = format!(
        "card/upstream={}/twin={}",
        sanitize(pack),
        sanitize(twin_label)
    );
    Err(make_refusal(REF_537, &loc))
}

/// Explicitly look up a downstream twin pack by its exact twin id (`<pack_id>-twin`).
pub fn twin_card<'a>(corpus: &'a CardCorpus, twin_id: &str) -> Result<&'a Pack, Refusal> {
    corpus.twins.get(twin_id).ok_or_else(|| {
        make_refusal(
            REF_537,
            &format!("card/twin={}/status=missing", sanitize(twin_id)),
        )
    })
}

/// Find the downstream twin associated with `species` (accepting either `<pack_id>` or `<pack_id>-twin`).
pub fn twin_for_species<'a>(corpus: &'a CardCorpus, species: &str) -> Option<&'a Pack> {
    if let Some(t) = corpus.twins.get(species) {
        return Some(t);
    }
    let candidate = format!("{species}-twin");
    corpus.twins.get(&candidate)
}

/// Verify that a twin claim matches an independent `FMT-ORACLE-1` `Published` capture
/// by a principal other than the twin author, unit-equal and bit-equal in SI (B3D-WP-14-17).
pub fn verify_published_capture_match(
    claim: &CardClaim,
    capture: &OracleCaptureRecord,
    twin_author: &Principal,
    independent: &MaterialQty,
) -> Result<(), Refusal> {
    if !matches!(capture.oracle, OracleId::Published { .. }) || !capture.has_valid_tool_sha_shape()
    {
        return Err(make_refusal(REF_218, "card/twin/oracle_not_published"));
    }
    if &capture.captured_by == twin_author {
        return Err(make_refusal(REF_218, "card/twin/same_principal_capture"));
    }
    let CardValue::Scalar(qty) = &claim.value else {
        return Err(make_refusal(REF_218, "card/twin/expected_scalar"));
    };
    if qty.unit != independent.unit || qty.si.to_bits() != independent.si.to_bits() {
        return Err(make_refusal(
            REF_218,
            &format!(
                "card/twin/transcription_mismatch/{}",
                sanitize(&claim.property)
            ),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use fforest_core::assurance::CardPin;
    use fforest_core::card_conventions::load_card_conventions;
    use fforest_core::data_contract::{LicenceSet, LicenceTierKey};
    use fforest_core::ids::{
        BeadId, Digest32, OracleId, PersonId, Principal, RoleId, SourceId,
    };
    use fforest_core::refusal::{REF_531, REF_532, REF_537, REF_538, row as refusal_row};
    use fforest_core::time::ForestTime;
    use fforest_core::units::{EvidenceClass, MoistureBasis, SgBasis};

    use super::*;
    use crate::cards::embedded_corpus;
    use crate::cards::law::{
        DryMoisturePct, PropertyValue, moisture_adjusted_property, property_eq5_3,
    };
    use crate::cards::reader::{
        CardBasis, CardColour, CardSource, PackSource, UNIT_DIMENSIONLESS, UNIT_STRESS_PA,
        basis_of, parse_pack, read_pinned,
    };

    fn load_corpus_with_twins() -> CardCorpus {
        let pin = CardPin::from_p8(embedded_corpus::CARDPIN_JSON).expect("cardpin");
        let files = embedded_corpus::pinned_file_map();
        let convs = load_card_conventions(embedded_corpus::CARD_CONVENTIONS_TOML).expect("convs");
        let mut corpus = read_pinned(&pin, &files, &convs).expect("read_pinned");
        for &(twin_id, manifest, props) in embedded_corpus::TWIN_PACKS {
            let mut src = BTreeMap::new();
            src.insert("properties.tsv".to_owned(), props.to_vec());
            corpus
                .insert_twin(twin_id, manifest, &src, &convs)
                .unwrap_or_else(|e| panic!("insert_twin {twin_id} failed: {e}"));
        }
        corpus
    }

    #[test]
    fn twins_parse_zero_errors_and_layout() {
        let corpus = load_corpus_with_twins();
        assert_eq!(corpus.twins.len(), 3);
        for id in [
            "pine-loblolly-fpl-gtr282-twin",
            "douglas-fir-coast-fpl-gtr282-twin",
            "hemlock-western-fpl-gtr282-twin",
        ] {
            let t = twin_card(&corpus, id).expect("twin present");
            assert!(t.is_twin);
            assert_eq!(t.pack_id, id);
            assert!(!t.citation.is_empty());
            assert!(t.citation.contains("p. ") || t.citation.contains("Table "));
            for c in &t.claims {
                assert_eq!(c.colour, CardColour::Estimated);
                assert_eq!(c.class, EvidenceClass::Measured);
                assert!(matches!(c.source, CardSource::Downstream { .. }));
            }
        }
    }

    #[test]
    fn loblolly_twin_of_rows_per_ask() {
        let corpus = load_corpus_with_twins();
        let lob = twin_card(&corpus, "pine-loblolly-fpl-gtr282-twin").unwrap();
        assert_eq!(
            lob.twin_of,
            vec!["UA-FSIM-1", "UA-FSIM-2", "UA-FSIM-3"]
        );
        let expect_ask = |prop: &str, ask: &str| {
            let c = lob.claim_by_property(prop).unwrap();
            assert_eq!(
                c.source,
                CardSource::Downstream {
                    card: "pine-loblolly-fpl-gtr282-twin".to_owned(),
                    twin_of: Some(ask.to_owned()),
                }
            );
        };
        expect_ask("specific_gravity_basic", "UA-FSIM-1");
        expect_ask("bark_specific_gravity_basic", "UA-FSIM-2");
        expect_ask("bark_volume_fraction", "UA-FSIM-2");
        expect_ask("dry_wood_carbon_mass_fraction", "UA-FSIM-2");
        expect_ask("bark_carbon_mass_fraction", "UA-FSIM-2");
        expect_ask("modulus_of_elasticity_bending", "UA-FSIM-3");
        expect_ask("moisture_law_green_bending_modulus", "UA-FSIM-3");
        expect_ask("moisture_law_intersection_moisture_content", "UA-FSIM-3");
    }

    #[test]
    fn p1_basis_is_gravity_basic_and_p3a_axis_is_moisture_dry_mass() {
        let corpus = load_corpus_with_twins();
        let lob = twin_card(&corpus, "pine-loblolly-fpl-gtr282-twin").unwrap();
        let sg = lob.claim_by_property("specific_gravity_basic").unwrap();
        assert_eq!(sg.basis, CardBasis::Gravity(SgBasis::Basic));
        assert_eq!(
            basis_of(lob, "bark_specific_gravity_basic", &[]).unwrap(),
            CardBasis::Gravity(SgBasis::Basic)
        );
        for id in [
            "pine-loblolly-fpl-gtr282-twin",
            "douglas-fir-coast-fpl-gtr282-twin",
            "hemlock-western-fpl-gtr282-twin",
        ] {
            let t = twin_card(&corpus, id).unwrap();
            assert_eq!(
                basis_of(t, "moisture_content", &[]).unwrap(),
                CardBasis::Moisture(MoistureBasis::DryBasis)
            );
            assert_eq!(
                basis_of(t, "moisture_law_intersection_moisture_content", &[]).unwrap(),
                CardBasis::Moisture(MoistureBasis::DryBasis)
            );
        }
    }

    #[test]
    fn twin_values_match_published_capture_and_planted_digit_fails() {
        let corpus = load_corpus_with_twins();
        let author = Principal::Human {
            person: PersonId::new("author-a").unwrap(),
            role: RoleId::new("analyst").unwrap(),
        };
        let reviewer = Principal::Human {
            person: PersonId::new("reviewer-b").unwrap(),
            role: RoleId::new("analyst").unwrap(),
        };
        let capture = OracleCaptureRecord {
            oracle: OracleId::Published {
                source: SourceId::new("fpl-gtr-282").unwrap(),
            },
            tool_sha256: None,
            version: "2021".to_owned(),
            platform: "published-table".to_owned(),
            inputs: Digest32([0x11; 32]),
            outputs: Digest32([0x22; 32]),
            command: "independent-table-transcription".to_owned(),
            captured_by: reviewer.clone(),
            reviewed_by: Some(author.clone()),
            captured_at: ForestTime::from_micros(1_760_000_000_000_000),
            licence: LicenceSet {
                tiers: std::collections::BTreeSet::from([LicenceTierKey::T1]),
                sources: BTreeMap::new(),
            },
            bead: BeadId::new("BD-451").unwrap(),
        };

        type ExpectedTwinQty = (&'static str, &'static str, f64, fforest_core::units::MeasUnit);
        let expected: &[ExpectedTwinQty] = &[
            ("pine-loblolly-fpl-gtr282-twin", "specific_gravity_basic", 0.47, UNIT_DIMENSIONLESS),
            ("pine-loblolly-fpl-gtr282-twin", "bark_specific_gravity_basic", 0.33, UNIT_DIMENSIONLESS),
            ("pine-loblolly-fpl-gtr282-twin", "bark_volume_fraction", 16.6 * 0.01, UNIT_DIMENSIONLESS),
            ("pine-loblolly-fpl-gtr282-twin", "dry_wood_carbon_mass_fraction", 47.655 * 0.01, UNIT_DIMENSIONLESS),
            ("pine-loblolly-fpl-gtr282-twin", "bark_carbon_mass_fraction", 47.655 * 0.01, UNIT_DIMENSIONLESS),
            ("pine-loblolly-fpl-gtr282-twin", "modulus_of_elasticity_bending", 12300.0 * 1e6, UNIT_STRESS_PA),
            ("pine-loblolly-fpl-gtr282-twin", "moisture_law_green_bending_modulus", 9700.0 * 1e6, UNIT_STRESS_PA),
            ("pine-loblolly-fpl-gtr282-twin", "moisture_law_intersection_moisture_content", 21.0 * 0.01, UNIT_DIMENSIONLESS),
            ("douglas-fir-coast-fpl-gtr282-twin", "modulus_of_elasticity_bending", 13400.0 * 1e6, UNIT_STRESS_PA),
            ("douglas-fir-coast-fpl-gtr282-twin", "moisture_law_green_bending_modulus", 10800.0 * 1e6, UNIT_STRESS_PA),
            ("douglas-fir-coast-fpl-gtr282-twin", "moisture_law_intersection_moisture_content", 24.0 * 0.01, UNIT_DIMENSIONLESS),
            ("hemlock-western-fpl-gtr282-twin", "modulus_of_elasticity_bending", 11300.0 * 1e6, UNIT_STRESS_PA),
            ("hemlock-western-fpl-gtr282-twin", "moisture_law_green_bending_modulus", 9000.0 * 1e6, UNIT_STRESS_PA),
            ("hemlock-western-fpl-gtr282-twin", "moisture_law_intersection_moisture_content", 28.0 * 0.01, UNIT_DIMENSIONLESS),
        ];

        for &(twin_id, prop, independent_si, unit) in expected {
            let t = twin_card(&corpus, twin_id).unwrap();
            let c = t.claim_by_property(prop).unwrap();
            let indep = MaterialQty {
                si: independent_si,
                unit,
                source_unit: "SI".to_owned(),
            };
            verify_published_capture_match(c, &capture, &author, &indep)
                .unwrap_or_else(|e| panic!("{twin_id}.{prop}: {e}"));
        }

        // Planted one-digit transcription change fails the fixture.
        let lob = twin_card(&corpus, "pine-loblolly-fpl-gtr282-twin").unwrap();
        let sg = lob.claim_by_property("specific_gravity_basic").unwrap();
        let wrong = MaterialQty {
            si: 0.48,
            unit: UNIT_DIMENSIONLESS,
            source_unit: "1".to_owned(),
        };
        assert_eq!(
            verify_published_capture_match(sg, &capture, &author, &wrong)
                .unwrap_err()
                .code(),
            REF_218
        );
        // Same principal capture fails independence check.
        let ok_qty = MaterialQty {
            si: 0.47,
            unit: UNIT_DIMENSIONLESS,
            source_unit: "1".to_owned(),
        };
        assert_eq!(
            verify_published_capture_match(sg, &capture, &reviewer, &ok_qty)
                .unwrap_err()
                .code(),
            REF_218
        );
    }

    #[test]
    fn p3a_eq5_3_matches_tool_capture_1e12_and_downstream_provenance() {
        let corpus = load_corpus_with_twins();
        // Exact FPL-GTR-282 P3a parameters for loblolly, coast Douglas-fir, western hemlock.
        type Eq53Case = (&'static str, f64, f64, f64, &'static [f64]);
        let cases: &[Eq53Case] = &[
            (
                "pine-loblolly-fpl-gtr282-twin",
                12300.0e6,
                9700.0e6,
                21.0,
                &[12.0, 18.0, 21.0],
            ),
            (
                "douglas-fir-coast-fpl-gtr282-twin",
                13400.0e6,
                10800.0e6,
                24.0,
                &[12.0, 18.0, 24.0],
            ),
            (
                "hemlock-western-fpl-gtr282-twin",
                11300.0e6,
                9000.0e6,
                28.0,
                &[12.0, 18.0, 24.0, 28.0],
            ),
        ];
        for &(twin_id, p12, pg, mp, points) in cases {
            for &m in points {
                let got = property_eq5_3(&corpus, twin_id, DryMoisturePct(m)).unwrap();
                let reference = moisture_adjusted_property(
                    PropertyValue(p12),
                    PropertyValue(pg),
                    DryMoisturePct(mp),
                    DryMoisturePct(m),
                );
                let rel = (got - reference).abs() / reference.abs();
                assert!(rel <= 1e-12, "{twin_id} at M={m}: rel={rel}");
            }
        }

        // Without the twin, upstream loblolly Eq. 5-3 still refuses 532.
        let mut no_twins = corpus.clone();
        no_twins.twins.clear();
        let err = property_eq5_3(&no_twins, "pine-loblolly-fpl-gtr282", DryMoisturePct(18.0))
            .unwrap_err();
        assert_eq!(err.code(), REF_532);
    }

    #[test]
    fn upstream_unlanded_refuses_537_and_never_substitutes_twin() {
        let mut corpus = load_corpus_with_twins();
        // Register an unlanded species twin (e.g., shortleaf pine not in seed-v1 pin).
        let m = b"frankensim.matdb-manifest.v3\npack_id\tpine-shortleaf-fpl-gtr282-twin\nredistribution\tpermitted\tUS Gov\ncitation\tFPL-GTR-282 Table 5-3a p. 5-7\nlicense\tWork-of-the-US-Government-Public-Use-Permitted\nsource\tprimary\tproperties.tsv\tmaterial-tsv-v1\ntwin_of\tUA-FSIM-1\n";
        let p = b"frankensim.matdb-source.v1\nobservation\to1\tshortleaf\tUA-FSIM-1: FPL-GTR-282 Table 5-3a p. 5-7\t-\nscalar\tc1\to1\tspecific_gravity_basic\t0.47\t1\tconstant\nuncertainty\tc1\tunstated\t-\t-\t-\t-\n";
        let mut src = BTreeMap::new();
        src.insert("properties.tsv".to_owned(), p.to_vec());
        corpus
            .insert_twin("pine-shortleaf-fpl-gtr282-twin", m, &src, &[])
            .unwrap();

        let err = upstream_card(&corpus, "pine-shortleaf-fpl-gtr282").unwrap_err();
        assert_eq!(err.code(), REF_537);
        assert_eq!(err.exit().0, 6);
        assert!(
            err.where_()
                .as_str()
                .contains("twin=pine-shortleaf-fpl-gtr282-twin")
        );

        let err_none = upstream_card(&corpus, "cedar-unlanded-fpl-gtr282").unwrap_err();
        assert_eq!(err_none.code(), REF_537);
        assert_eq!(err_none.exit().0, 6);
        assert!(err_none.where_().as_str().contains("twin=none"));

        // Landed upstream returns upstream pack, NEVER the twin!
        let up = upstream_card(&corpus, "pine-loblolly-fpl-gtr282").unwrap();
        assert!(!up.is_twin);
        assert_eq!(up.pack_id, "pine-loblolly-fpl-gtr282");
        assert!(twin_card(&corpus, "pine-loblolly-fpl-gtr282-twin").is_ok());
    }

    #[test]
    fn twin_bark_sg_without_basis_refuses_531_and_spatial_refuses_538() {
        let m = b"frankensim.matdb-manifest.v3\npack_id\tbark-test-twin\nredistribution\tpermitted\tUS Gov\ncitation\tTable 1 p. 1\nlicense\tWork-of-the-US-Government-Public-Use-Permitted\nsource\tprimary\tproperties.tsv\tmaterial-tsv-v1\ntwin_of\tUA-FSIM-2\n";
        let p = b"frankensim.matdb-source.v1\nobservation\to1\tbark\tUA-FSIM-2: Table 1 p. 1\t-\nscalar\tc1\to1\tbark_specific_gravity\t0.33\t1\tconstant\nuncertainty\tc1\tunstated\t-\t-\t-\t-\n";
        let mut src = BTreeMap::new();
        src.insert("properties.tsv".to_owned(), p.to_vec());
        let pack = parse_pack(
            m,
            &src,
            PackSource::downstream(
                "bark-test-twin",
                "corpus/twins/bark-test-twin/manifest.tsv",
                BTreeMap::new(),
            ),
            &[],
        )
        .unwrap();
        let err = basis_of(&pack, "bark_specific_gravity", &[]).unwrap_err();
        assert_eq!(err.code(), REF_531);
        assert_eq!(err.exit().0, 3);

        let p_sp = b"frankensim.matdb-source.v1\nobservation\to1\tbark\tUA-FSIM-2: Table 1 p. 1\t-\nscalar\tc1\to1\tplot_id\t1\t1\tconstant\nuncertainty\tc1\tunstated\t-\t-\t-\t-\n";
        let mut src_sp = BTreeMap::new();
        src_sp.insert("properties.tsv".to_owned(), p_sp.to_vec());
        let err_sp = parse_pack(
            m,
            &src_sp,
            PackSource::downstream(
                "bark-test-twin",
                "corpus/twins/bark-test-twin/manifest.tsv",
                BTreeMap::new(),
            ),
            &[],
        )
        .unwrap_err();
        assert_eq!(err_sp.code(), REF_538);
        assert_eq!(err_sp.exit().0, 3);
    }

    #[test]
    fn app_i_537_fields_complete() {
        let r = refusal_row(REF_537).expect("537 row");
        assert_eq!(r.exit.0, 6);
        assert!(!r.retryable);
        assert_eq!(r.retry_after_s, None);
        assert_eq!(r.fix_cmd, None);
        assert!(!r.fix_hint.is_empty());
        assert_eq!(r.docs.as_str(), "robot-docs#FFOREST-REF-537");
    }
}
