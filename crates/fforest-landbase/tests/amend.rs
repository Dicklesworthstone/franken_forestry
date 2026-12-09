//! Integration conformance suite for `BD-140` (§13.3 `ADR-LB-05` compiled amendments and diff,
//! `FMT-LBAMEND-1`, `FFOREST-REF-135`, `FFOREST-REF-256`, `FFOREST-REF-267`, `FFOREST-REF-119`,
//! and trailer-backed `AmendmentProof`).

#[path = "common/amend_base.rs"]
mod amend_base;

use std::collections::{BTreeMap, BTreeSet};

use amend_base::{
    CELL_CM2, OPENED_2020_US, build_amend_base, build_amend_base_artifact, cell, default_producer,
    ev_landfire, ev_lcms, ev_lcms_new, ev_notice_2, ev_owner_1, ev_owner_3, ev_unadmitted,
    exact_fp_row, face_f7, face_parcel_s1, golden_ops, refine_f7_inputs, split_s4_inputs, src_dem,
    src_refine, src_split, src_stand,
};
use fforest_claim::claim::support::{AmendmentProof, SpatialSupport};
use fforest_core::authz::Label;
use fforest_core::canonical;
use fforest_core::data_contract::{IsolationBoundary, LicenceTier};
use fforest_core::ids::{
    BaselineId, ClassCommitment, Digest32, EdgeId, ExternalOpeningId, FamilyDigest,
    FootprintGranularity, FootprintRef, HostId, LandbaseId, ParcelId, Principal, Sha256, SmzId,
    SoilComponentId, StandId, TenantId, TileId, TruthCommitment, WorldId,
    WorldKind,
};
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::refusal::{
    REF_119, REF_130, REF_135, REF_218, REF_256, REF_267, REF_527,
};
use fforest_core::time::ForestTime;
use fforest_core::units::{EvidenceClass, Known, UnknownWhy};
use fforest_landbase::{
    AgentCode, AmendOp, AmendState, AmendmentBody, AmendmentFaceMap,
    FMT_LBAMEND1_DOMAIN, FaceId, Formation, LandbaseAmendment, LandbaseView, OpeningKind,
    OpeningRecord, Producer, RecompiledTiles, SourceInput, SplitChoice, SupersessionEntry, Tables,
    UnitChangeKind, UnitRef, Vintage, aoa_for_landbase, apply, apply_with_states,
    canonicalize_face_ids, choose_split, decode, diff, encode, format_lbamend_toml, head,
    head_with_states, load, parse_lbamend_toml, root, validate_units,
};

fn sid(s: &str) -> StandId {
    StandId::new(s).unwrap()
}

fn sim_world() -> WorldKind {
    let d = Digest32([0x11; 32]);
    WorldKind::Sim {
        world: WorldId(d),
        truth: TruthCommitment::new(
            FamilyDigest(d),
            d,
            vec![ClassCommitment::new("wedge", d)],
            HostId::new("sealer-1").unwrap(),
        )
        .unwrap(),
    }
}

fn real_world() -> WorldKind {
    WorldKind::Real {
        tenant: TenantId::new("tenant-syn").unwrap(),
    }
}

fn origin() -> Principal {
    Principal::Baseline {
        id: BaselineId::new("amend-test").unwrap(),
    }
}

fn strip_trailer(bytes: &[u8]) -> &[u8] {
    // Strip the out-of-root trailer byte sequence (flag=1 + u32 len + payload) by replacing with
    // slice before trailer flag, using canonical FMT-LB-1 container framing.
    let mlen = u32::from_le_bytes(bytes[10..14].try_into().unwrap()) as usize;
    let tcount_off = 14 + mlen;
    let tcount = u32::from_le_bytes(bytes[tcount_off..tcount_off + 4].try_into().unwrap()) as usize;
    let mut pos = tcount_off + 4;
    let mut payload_end = 0usize;
    for _ in 0..tcount {
        let klen = u16::from_le_bytes(bytes[pos..pos + 2].try_into().unwrap()) as usize;
        pos += 2 + klen + 32;
        let off = u32::from_le_bytes(bytes[pos..pos + 4].try_into().unwrap()) as usize;
        let len = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().unwrap()) as usize;
        pos += 8;
        payload_end = payload_end.max(off + len);
    }
    &bytes[..pos + payload_end]
}

#[test]
fn amend_yields_new_id() {
    let (base_sealed, base) = build_amend_base();
    let base_bytes_before = base_sealed.bytes.clone();
    let base_id_before = *base.id();

    let ops = vec![AmendOp::MergeStands(vec![sid("S1"), sid("S2")])];
    let amended = apply(&base, &ops, &[], None, &sim_world()).expect("merge S1+S2");
    assert_ne!(amended.sealed.id, base_id_before);
    assert_eq!(amended.amendment.base, base_id_before);
    assert_eq!(amended.amendment.result, amended.sealed.id);
    assert_eq!(amended.state, AmendState::Current);

    let loaded = load(&amended.sealed.bytes, &amended.sealed.id).expect("load amended");
    assert_eq!(loaded.amendment().unwrap().base, base_id_before);
    assert_eq!(loaded.amendment().unwrap().result, amended.sealed.id);

    // Base bytes and root remain byte-identical.
    assert_eq!(base_sealed.bytes, base_bytes_before);
    assert_eq!(*base.id(), base_id_before);
    let reloaded_base = load(&base_sealed.bytes, &base_id_before).expect("reload base");
    assert_eq!(*reloaded_base.id(), base_id_before);
}

#[test]
fn claims_superseded_not_rewritten() {
    let (_base_sealed, base) = build_amend_base();
    let w = sim_world();
    let orig = origin();
    let lbl = Label::public();

    let Known::Is(claim_s1_before) =
        base.area_gis_claim(UnitRef::Stand(sid("S1")), w.clone(), orig.clone(), lbl.clone())
    else {
        panic!("expected S1 area_gis_claim");
    };
    let Known::Is(claim_s3_before) =
        base.area_gis_claim(UnitRef::Stand(sid("S3")), w.clone(), orig.clone(), lbl.clone())
    else {
        panic!("expected S3 area_gis_claim");
    };
    let s1_bytes_before = fforest_claim::claim::codec::encode_v2(&claim_s1_before).unwrap();
    let s3_bytes_before = fforest_claim::claim::codec::encode_v2(&claim_s3_before).unwrap();

    let ops = vec![AmendOp::MergeStands(vec![sid("S1"), sid("S2")])];
    let amended = apply(&base, &ops, &[], None, &w).expect("apply merge");
    let res_lb = load(&amended.sealed.bytes, &amended.sealed.id).expect("load result");

    // Re-minting on base gives byte-identical claim bytes; no claim body is stored in FMT-LB-1.
    let Known::Is(claim_s1_after) =
        base.area_gis_claim(UnitRef::Stand(sid("S1")), w.clone(), orig.clone(), lbl.clone())
    else {
        panic!("expected S1 claim after");
    };
    let Known::Is(claim_s3_after) =
        base.area_gis_claim(UnitRef::Stand(sid("S3")), w, orig, lbl)
    else {
        panic!("expected S3 claim after");
    };
    assert_eq!(
        fforest_claim::claim::codec::encode_v2(&claim_s1_after).unwrap(),
        s1_bytes_before
    );
    assert_eq!(
        fforest_claim::claim::codec::encode_v2(&claim_s3_after).unwrap(),
        s3_bytes_before
    );

    // AmendmentProof reads trailer on result: untouched S3/S4 -> Is(true), merged S1/S2 -> Is(false),
    // removed stand -> Is(false), unrelated pair -> Unknown(NoEvidence).
    let a = *base.id();
    let b = *res_lb.id();
    let unrelated = LandbaseId(Digest32([0x99; 32]));
    assert_eq!(
        AmendmentProof::unchanged(&res_lb, a, b, &SpatialSupport::Stand(sid("S3"))),
        Known::Is(true)
    );
    assert_eq!(
        AmendmentProof::unchanged(&res_lb, a, b, &SpatialSupport::Stand(sid("S4"))),
        Known::Is(true)
    );
    assert_eq!(
        AmendmentProof::unchanged(&res_lb, a, b, &SpatialSupport::Stand(sid("S1"))),
        Known::Is(false)
    );
    assert_eq!(
        AmendmentProof::unchanged(&res_lb, a, b, &SpatialSupport::Stand(sid("S2"))),
        Known::Is(false)
    );
    assert_eq!(
        AmendmentProof::unchanged(&res_lb, a, b, &SpatialSupport::Stand(sid("S_GONE"))),
        Known::Is(false)
    );
    assert_eq!(
        AmendmentProof::unchanged(&res_lb, a, unrelated, &SpatialSupport::Stand(sid("S3"))),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
    assert_eq!(
        AmendmentProof::unchanged(&res_lb, unrelated, b, &SpatialSupport::Stand(sid("S3"))),
        Known::Unknown(UnknownWhy::NoEvidence)
    );
}

#[test]
fn amend_on_stale_base_refused() {
    let (_, base_a) = build_amend_base();
    let w = sim_world();
    let step1 = apply(
        &base_a,
        &[AmendOp::MergeStands(vec![sid("S1"), sid("S2")])],
        &[],
        None,
        &w,
    )
    .expect("A -> B");
    let b_id = step1.sealed.id;
    let index = vec![step1.amendment.clone()];
    assert_eq!(head(&index, base_a.id()), b_id);

    // Amending superseded A refuses FFOREST-REF-135 (exit 6, retryable, fix_cmd None below M1,
    // fix_hint naming head(index, A) = B in 64-char lowercase hex).
    let err = apply(
        &base_a,
        &[AmendOp::MergeStands(vec![sid("S3"), sid("S4")])],
        &index,
        None,
        &w,
    )
    .unwrap_err();
    assert_eq!(err.code(), REF_135);
    assert_eq!(err.exit().0, 6);
    assert!(err.retryable());
    assert!(err.fix_cmd().is_none(), "below M1 fix_cmd renders null");
    let b_hex = b_id.0.to_hex();
    assert_eq!(
        err.fix_hint(),
        format!("fforest landbase amend {b_hex} --ops {{ops}}")
    );
    assert!(err.what().contains(&b_hex));

    // Amending head B succeeds.
    let base_b = load(&step1.sealed.bytes, &b_id).unwrap();
    let step2 = apply(
        &base_b,
        &[AmendOp::MergeStands(vec![sid("S3"), sid("S4")])],
        &index,
        None,
        &w,
    )
    .expect("B -> C");
    let index2 = vec![step1.amendment, step2.amendment.clone()];
    assert_eq!(head(&index2, base_a.id()), step2.sealed.id);

    // head_with_states skips Quarantined results.
    let entries = vec![
        SupersessionEntry {
            amendment: index2[0].clone(),
            state: AmendState::Current,
        },
        SupersessionEntry {
            amendment: index2[1].clone(),
            state: AmendState::Quarantined,
        },
    ];
    assert_eq!(head_with_states(&entries, base_a.id()), b_id);
}

#[test]
fn diff_lists_changes() {
    let (_, a) = build_amend_base();
    let ops = vec![
        AmendOp::MergeStands(vec![sid("S1"), sid("S2")]),
        AmendOp::ReclassifyOpening {
            unit: UnitRef::Stand(sid("S3")),
            kind: OpeningKind::VerifiedClearcut,
            evidence: ev_owner_1(),
        },
    ];
    let amended = apply(&a, &ops, &[], None, &sim_world()).expect("apply");
    let b = load(&amended.sealed.bytes, &amended.sealed.id).unwrap();
    let index = vec![amended.amendment.clone()];

    let d1 = diff(&a, &b, &index);
    let d2 = diff(&a, &b, &index);
    assert_eq!(d1, d2, "diff must be deterministic");
    assert_eq!(d1.to_p8(), d2.to_p8());
    assert_eq!(d1.path, vec![amended.amendment.ops_digest()]);

    // Units sorted by UnitRef.
    assert!(d1.units.windows(2).all(|w| w[0].unit < w[1].unit));
    let kind_of = |u: UnitRef| {
        d1.units
            .iter()
            .find(|x| x.unit == u)
            .expect("unit present")
            .kind
    };
    assert_eq!(kind_of(UnitRef::Stand(sid("S1"))), UnitChangeKind::Changed);
    assert_eq!(kind_of(UnitRef::Stand(sid("S2"))), UnitChangeKind::Changed);
    assert_eq!(kind_of(UnitRef::Stand(sid("S3"))), UnitChangeKind::Changed);
    assert_eq!(kind_of(UnitRef::Stand(sid("S4"))), UnitChangeKind::Unchanged);
    assert_eq!(
        kind_of(UnitRef::Parcel(ParcelId::new("P1").unwrap())),
        UnitChangeKind::Unchanged
    );

    // Merged HarvestUnit [S1, S2] is Added with combined 18,000,000 cm².
    let merged_hu = d1
        .harvest_units
        .iter()
        .find(|h| h.stands == vec![sid("S1"), sid("S2")])
        .expect("merged harvest unit");
    assert_eq!(merged_hu.kind, UnitChangeKind::Added);
    assert!(merged_hu.area_a.is_none());
    assert_eq!(
        merged_hu.area_b.as_ref().unwrap().area.mantissa,
        i128::from(CELL_CM2) * 2
    );

    // Rows sorted by table key and include harvest_units, openings, unit_formation.
    assert!(d1.rows.windows(2).all(|w| w[0].0 < w[1].0));
    let row_keys: BTreeSet<&str> = d1.rows.iter().map(|(k, _, _)| k.as_str()).collect();
    assert!(row_keys.contains("harvest_units"));
    assert!(row_keys.contains("openings"));
    assert!(row_keys.contains("unit_formation"));

    // Unrelated pair (empty index) yields empty path and identical unit/row changes.
    let unrelated = diff(&a, &b, &[]);
    assert!(unrelated.path.is_empty());
    assert_eq!(unrelated.units, d1.units);
    assert_eq!(unrelated.rows, d1.rows);
}

#[test]
fn amend_op_golden_order() {
    let (_, base) = build_amend_base();
    let ops = golden_ops();
    let w = sim_world();

    let r1 = apply(&base, &ops, &[], None, &w).expect("apply golden ops");
    let r2 = apply(&base, &ops, &[], None, &w).expect("replay golden ops");
    assert_eq!(r1.sealed.id, r2.sealed.id);
    assert_eq!(r1.sealed.bytes, r2.sealed.bytes);

    // Swapping the two ReclassifyOpening ops changes both the final opening kind/evidence and
    // the ops digest, yielding a distinct LandbaseId.
    let mut swapped = ops.clone();
    swapped.swap(1, 2);
    let rs = apply(&base, &swapped, &[], None, &w).expect("apply swapped ops");
    assert_ne!(rs.sealed.id, r1.sealed.id);
    let lb_orig = load(&r1.sealed.bytes, &r1.sealed.id).unwrap();
    let lb_swap = load(&rs.sealed.bytes, &rs.sealed.id).unwrap();
    let s4 = UnitRef::Stand(sid("S4"));
    let orig_s4 = lb_orig
        .tables()
        .openings
        .iter()
        .find(|o| o.unit == s4)
        .unwrap();
    let swap_s4 = lb_swap
        .tables()
        .openings
        .iter()
        .find(|o| o.unit == s4)
        .unwrap();
    assert_eq!(orig_s4.kind, OpeningKind::VerifiedClearcut);
    assert_eq!(swap_s4.kind, OpeningKind::VerifiedPartialCut);

    // Canonical P-8 JSON round-trip of LandbaseAmendment is byte-identical.
    let p8 = r1.amendment.to_p8();
    let decoded: LandbaseAmendment = canonical::from_bytes(&p8).expect("decode P-8 amendment");
    assert_eq!(decoded, r1.amendment);
    assert_eq!(decoded.to_p8(), p8);

    // Ops digest equals derive_key("FMT-LBAMEND-1") over the body without `result`.
    let body = AmendmentBody {
        base: *base.id(),
        ops: ops.clone(),
    };
    let expected_digest = Digest32::derive(FMT_LBAMEND1_DOMAIN, &body.to_p8());
    assert_eq!(r1.amendment.ops_digest(), expected_digest);
    assert_eq!(body.ops_digest(), expected_digest);

    // FMT-LBAMEND-1 TOML encode -> decode -> encode is byte-identical and preserves ops digest.
    let toml_text = format_lbamend_toml(&body);
    let parsed = parse_lbamend_toml(&toml_text).expect("parse FMT-LBAMEND-1");
    assert_eq!(parsed, body);
    assert_eq!(parsed.ops_digest(), expected_digest);
    assert_eq!(format_lbamend_toml(&parsed), toml_text);
}

#[test]
fn lbamend_toml_kinds() {
    let base_id = LandbaseId(Digest32([0x0a; 32]));
    let fp_atoms = Digest32([0x1b; 32]);
    let fp_faces = Digest32([0x2c; 32]);
    let f7 = face_f7();
    let c1 = FaceId::new(cell(1, 1), 1).unwrap();
    let c2 = FaceId::new(cell(1, 1), 2).unwrap();

    let body = AmendmentBody {
        base: base_id,
        ops: vec![
            AmendOp::SplitStand {
                stand: sid("S1"),
                by: src_split(),
            },
            AmendOp::MergeStands(vec![sid("S1"), sid("S2")]),
            AmendOp::AddOpening(OpeningRecord {
                unit: UnitRef::Stand(sid("S3")),
                footprint: FootprintRef {
                    landbase: LandbaseId(Digest32([0; 32])),
                    atoms: fp_atoms,
                    granularity: FootprintGranularity::ExactFaces { faces: fp_faces },
                },
                opened_at: Known::Is(ForestTime::from_micros(OPENED_2020_US)),
                kind: OpeningKind::NaturalDisturbance {
                    agent: AgentCode("wildfire".into()),
                },
                evidence: ev_owner_1(),
            }),
            AmendOp::AddOpening(OpeningRecord {
                unit: UnitRef::Parcel(ParcelId::new("P1").unwrap()),
                footprint: FootprintRef {
                    landbase: LandbaseId(Digest32([0; 32])),
                    atoms: fp_atoms,
                    granularity: FootprintGranularity::ConservativeEnvelope {
                        faces: fp_atoms,
                        area_slack_cm2: 12_345,
                    },
                },
                opened_at: Known::Unknown(UnknownWhy::Unrecorded),
                kind: OpeningKind::LcmsFastLossInferred,
                evidence: ev_lcms(),
            }),
            AmendOp::ReclassifyOpening {
                unit: UnitRef::Smz(SmzId::new("Z1").unwrap()),
                kind: OpeningKind::VerifiedSalvage,
                evidence: ev_notice_2(),
            },
            AmendOp::ReclassifyOpening {
                unit: UnitRef::Soil(SoilComponentId::new("SOIL-1").unwrap()),
                kind: OpeningKind::VerifiedPartialCut,
                evidence: ev_owner_1(),
            },
            AmendOp::ReclassifyOpening {
                unit: UnitRef::Road(EdgeId::new("E0000000001").unwrap()),
                kind: OpeningKind::VerifiedClearcut,
                evidence: ev_owner_1(),
            },
            AmendOp::ReclassifyOpening {
                unit: UnitRef::ExternalOpening(ExternalOpeningId::new("EXT-1").unwrap()),
                kind: OpeningKind::LandfireDisturbanceInferred,
                evidence: ev_landfire(),
            },
            AmendOp::RefineFace {
                face: f7,
                by: src_refine(),
                map: AmendmentFaceMap {
                    parent: f7,
                    children: vec![c1, c2],
                },
            },
            AmendOp::RefineFace {
                face: f7,
                by: src_refine(),
                map: AmendmentFaceMap {
                    parent: f7,
                    children: vec![],
                },
            },
            AmendOp::AddTerrainTile(TileId { y: -3, x: 7 }),
            AmendOp::ReplaceSource(SourceInput {
                source: src_stand(),
                sha256: Sha256([0x3d; 32]),
                tier: LicenceTier::T1PublicDomain,
                vintage: Vintage {
                    year: 2025,
                    edition: "v2".into(),
                },
            }),
            AmendOp::ReplaceSource(SourceInput {
                source: src_dem(),
                sha256: Sha256([0x4e; 32]),
                tier: LicenceTier::T2OpenAttribution {
                    licence_id: "CC-BY-4.0".into(),
                    required_notice: "Credit USFS".into(),
                    change_note_required: true,
                },
                vintage: Vintage {
                    year: 2026,
                    edition: "r1".into(),
                },
            }),
            AmendOp::ReplaceSource(SourceInput {
                source: src_split(),
                sha256: Sha256([0x5f; 32]),
                tier: LicenceTier::T3IsolatedOrFactsOnly {
                    boundary: IsolationBoundary::SubprocessOnly,
                    max_verbatim_bytes: 256,
                },
                vintage: Vintage {
                    year: 2026,
                    edition: "r2".into(),
                },
            }),
        ],
    };

    let text = format_lbamend_toml(&body);
    let parsed = parse_lbamend_toml(&text).expect("round-trip all kinds");
    assert_eq!(parsed, body);
    assert_eq!(format_lbamend_toml(&parsed), text);
}

#[test]
fn lbamend_refusals() {
    let hex = "0a".repeat(32);
    let upper = "0A".repeat(32);

    // §30.6 syntax errors -> FFOREST-REF-527 (exit 8).
    let syntax_cases = [
        format!("base = \"{hex}\"\ninline = {{ a = 1 }}\n"),
        format!("base = '{hex}'\n"),
        format!("base = \"\"\"{hex}\"\"\"\n"),
        format!("base = \"{hex}\"\n[[op]]\nkind = \"add_terrain_tile\"\ntile = [1.5, 2]\n"),
        format!("base = \"{hex}\"\nno_equals_here\n"),
        format!("base = \"{hex}\"\n[[op]]\nkind = \"merge_stands\"\nstands = [\"S1\"\n"),
        format!("base = \"{hex}\"\n[[op]]\nkind = \"add_terrain_tile\"\ntile = [0, 1,]\n"),
        format!("base = \"{hex}\"\n[[op]]\nfoo.bar = \"x\"\n"),
    ];
    for (i, bad) in syntax_cases.iter().enumerate() {
        let Err(err) = parse_lbamend_toml(bad) else {
            panic!("syntax case {i} must fail");
        };
        assert_eq!(
            err.code(),
            REF_527,
            "syntax case {i} expected 527, got {} for:\n{bad}",
            err.code()
        );
        assert_eq!(err.exit().0, 8);
    }

    // Semantic errors -> FFOREST-REF-218 (exit 8).
    let sem_cases = [
        // Uppercase hex rejected.
        format!("base = \"{upper}\"\n"),
        // Missing base.
        "[[op]]\nkind = \"add_terrain_tile\"\ntile = [0, 0]\n".to_owned(),
        // Unknown top-level key.
        format!("base = \"{hex}\"\nextra = true\n"),
        // Unknown table header.
        format!("base = \"{hex}\"\n[[bogus]]\nkind = \"x\"\n"),
        // Unknown op kind.
        format!("base = \"{hex}\"\n[[op]]\nkind = \"delete_world\"\n"),
        // Unknown key in op.
        format!("base = \"{hex}\"\n[[op]]\nkind = \"add_terrain_tile\"\ntile = [0, 0]\nfoo = 1\n"),
        // Duplicate key in op.
        format!("base = \"{hex}\"\n[[op]]\nkind = \"add_terrain_tile\"\ntile = [0, 0]\ntile = [1, 1]\n"),
        // Unexpected agent on non-natural_disturbance.
        format!(
            "base = \"{hex}\"\n[[op]]\nkind = \"reclassify_opening\"\nunit = \"stand:S1\"\nopening_kind = \"verified_clearcut\"\nagent = \"fire\"\nevidence = \"{hex}\"\n"
        ),
        // Missing agent on natural_disturbance.
        format!(
            "base = \"{hex}\"\n[[op]]\nkind = \"reclassify_opening\"\nunit = \"stand:S1\"\nopening_kind = \"natural_disturbance\"\nevidence = \"{hex}\"\n"
        ),
        // Bad UnitRef prefix.
        format!(
            "base = \"{hex}\"\n[[op]]\nkind = \"reclassify_opening\"\nunit = \"county:48\"\nopening_kind = \"verified_clearcut\"\nevidence = \"{hex}\"\n"
        ),
        // Banned T4 tier.
        format!(
            "base = \"{hex}\"\n[[op]]\nkind = \"replace_source\"\nsource = \"{hex}\"\nsha256 = \"{hex}\"\ntier = \"T4\"\nvintage_year = 2025\nvintage_edition = \"v1\"\n"
        ),
    ];
    for (i, bad) in sem_cases.iter().enumerate() {
        let Err(err) = parse_lbamend_toml(bad) else {
            panic!("semantic case {i} must fail");
        };
        assert_eq!(
            err.code(),
            REF_218,
            "semantic case {i} expected 218, got {} for:\n{bad}",
            err.code()
        );
        assert_eq!(err.exit().0, 8);
    }
}

#[test]
fn amend_result_outside_preimage() {
    let (_, base) = build_amend_base();
    let amended = apply(
        &base,
        &[AmendOp::MergeStands(vec![sid("S1"), sid("S2")])],
        &[],
        None,
        &sim_world(),
    )
    .expect("apply");

    // Root is identical with or without trailer.
    let mut decoded = decode(&amended.sealed.bytes, Some(amended.sealed.id)).unwrap();
    let id_with = root(&decoded);
    decoded.amendment = None;
    let id_without = root(&decoded);
    assert_eq!(id_with, id_without);
    assert_eq!(id_with, amended.sealed.id);

    // Tampering a byte in trailer result leaves container root unchanged and makes load refuse 130.
    let mut tampered = amended.sealed.bytes.clone();
    let needle = b"\"result\":\"";
    let pos = tampered
        .windows(needle.len())
        .position(|w| w == needle)
        .unwrap()
        + needle.len();
    tampered[pos] = if tampered[pos] == b'0' { b'1' } else { b'0' };
    let err = load(&tampered, &amended.sealed.id).unwrap_err();
    assert_eq!(err.code(), REF_130);
    assert_eq!(err.exit().0, 8);

    // Trailer with result != expected refuses 130.
    let wrong_expected = LandbaseId(Digest32([0xFF; 32]));
    let err2 = load(&amended.sealed.bytes, &wrong_expected).unwrap_err();
    assert_eq!(err2.code(), REF_130);

    // Trailer with base == result refuses 130 in load().
    let mut self_art = build_amend_base_artifact(default_producer());
    let self_id = encode(&self_art).unwrap().id;
    self_art.amendment = Some(LandbaseAmendment {
        base: self_id,
        ops: vec![AmendOp::AddTerrainTile(TileId { y: 0, x: 0 })],
        result: self_id,
    });
    let self_sealed = encode(&self_art).unwrap();
    let err3 = load(&self_sealed.bytes, &self_id).unwrap_err();
    assert_eq!(err3.code(), REF_130);
    assert_eq!(err3.exit().0, 8);
}

#[test]
fn refine_when_slack_over_1pct() {
    assert_eq!(
        choose_split(1_000_000, 1_010_000).unwrap(),
        SplitChoice::Envelope {
            area_slack_cm2: 10_000
        }
    );
    assert_eq!(
        choose_split(1_000_000, 1_010_001).unwrap(),
        SplitChoice::RefineFace
    );
    assert_eq!(
        choose_split(1_000_000, 1_000_000).unwrap(),
        SplitChoice::Envelope { area_slack_cm2: 0 }
    );
    // Overflow-safe u128 near u64::MAX.
    assert_eq!(
        choose_split(u64::MAX, u64::MAX).unwrap(),
        SplitChoice::Envelope { area_slack_cm2: 0 }
    );
    let err = choose_split(1_000_000, 999_999).unwrap_err();
    assert_eq!(err.code(), REF_130);
    assert_eq!(err.exit().0, 8);

    // Planted cut on F7 (4,000,000 cm² exact inside 9,000,000 cm² face -> slack 5,000,000 > 1%).
    assert_eq!(
        choose_split(4_000_000, 9_000_000).unwrap(),
        SplitChoice::RefineFace
    );
    let (_, base) = build_amend_base();
    let (refine_op, fp_child1, rec) = refine_f7_inputs(&base);
    let add_op = AmendOp::AddOpening(OpeningRecord {
        unit: UnitRef::Stand(sid("S4")),
        footprint: FootprintRef {
            landbase: LandbaseId(Digest32([0; 32])),
            atoms: fp_child1.atoms,
            granularity: fp_child1.granularity,
        },
        opened_at: Known::Is(ForestTime::from_micros(OPENED_2020_US)),
        kind: OpeningKind::VerifiedClearcut,
        evidence: ev_owner_1(),
    });
    let res = apply(&base, &[refine_op, add_op], &[], Some(&rec), &sim_world())
        .expect("refine F7 then AddOpening on child1");
    let lb = load(&res.sealed.bytes, &res.sealed.id).unwrap();
    let Known::Is(ops) = lb.openings(UnitRef::Stand(sid("S4"))) else {
        panic!("expected S4 openings");
    };
    assert_eq!(ops.len(), 1);
    assert_eq!(ops[0].footprint.atoms, fp_child1.atoms);
    assert_eq!(ops[0].footprint.granularity, fp_child1.granularity);
}

#[test]
fn faceids_stable_outside_refined_faces() {
    let (_, base) = build_amend_base();
    let f7 = face_f7();
    let (refine_op, _, rec) = refine_f7_inputs(&base);
    let res = apply(&base, &[refine_op], &[], Some(&rec), &sim_world()).expect("refine F7");
    let lb = load(&res.sealed.bytes, &res.sealed.id).unwrap();

    let faces_of = |l: &fforest_landbase::Landbase| -> BTreeSet<FaceId> {
        l.tables()
            .atoms
            .iter()
            .flat_map(|g| g.atoms.iter().map(|a| FaceId::new(a.cell, a.idx).unwrap()))
            .collect()
    };
    let before = faces_of(&base);
    let after = faces_of(&lb);
    let child1 = FaceId::new(cell(1, 1), 1).unwrap();
    let child2 = FaceId::new(cell(1, 1), 2).unwrap();

    assert!(!after.contains(&f7), "refined parent F7 must be absent");
    assert!(after.contains(&child1));
    assert!(after.contains(&child2));
    for fid in &before {
        if *fid != f7 {
            assert!(after.contains(fid), "untouched FaceId {fid:?} changed");
        }
    }
    assert_eq!(after.len(), before.len() + 1);

    // FaceIncidence rows referencing F7 are gone; untouched rows remain intact; children appear.
    assert!(lb.tables().face_incidence.iter().all(|fi| fi.a != f7 && fi.b != f7));
    assert!(
        lb.tables()
            .face_incidence
            .iter()
            .any(|fi| fi.a == child1 && fi.b == child2)
    );
    let f_s1 = FaceId::new(cell(0, 0), 0).unwrap();
    let f_s2 = FaceId::new(cell(0, 1), 0).unwrap();
    assert!(
        lb.tables()
            .face_incidence
            .iter()
            .any(|fi| fi.a == f_s1 && fi.b == f_s2)
    );
}

#[test]
fn per_tile_splice_equals_full_recompile() {
    let (_, base) = build_amend_base();
    let w = sim_world();
    let tile = TileId { y: 0, x: 0 };

    // 1. SplitStand splice == full recompile pre-trailer bytes & LandbaseId.
    let (split_op, split_rec, split_full_art) = split_s4_inputs(&base);
    let split_full = encode(&split_full_art).unwrap();
    let split_spliced = apply(&base, &[split_op], &[], Some(&split_rec), &w).unwrap();
    assert_eq!(split_spliced.sealed.id, split_full.id);
    assert_eq!(
        strip_trailer(&split_spliced.sealed.bytes),
        strip_trailer(&split_full.bytes)
    );

    // 2. AddTerrainTile splice == full recompile pre-trailer bytes & LandbaseId.
    let mut terr_full_art = build_amend_base_artifact(default_producer());
    terr_full_art.manifest.terrain_subgrid_m = Some(10);
    for ct in &mut terr_full_art.tables.cell_terrain {
        ct.slope_permille += 5;
    }
    let terr_full = encode(&terr_full_art).unwrap();
    let mut terr_rep = Tables::empty();
    terr_rep.cell_terrain = terr_full_art.tables.cell_terrain.clone();
    let terr_rec = RecompiledTiles {
        base: *base.id(),
        producer: default_producer(),
        tiles: BTreeSet::from([tile]),
        replacement_tables: terr_rep,
        replacement_transforms: None,
        terrain_subgrid_m: Some(10),
    };
    let terr_spliced = apply(&base, &[AmendOp::AddTerrainTile(tile)], &[], Some(&terr_rec), &w)
        .expect("AddTerrainTile splice");
    assert_eq!(terr_spliced.sealed.id, terr_full.id);
    assert_eq!(
        strip_trailer(&terr_spliced.sealed.bytes),
        strip_trailer(&terr_full.bytes)
    );

    // 3. ReplaceSource splice == full recompile pre-trailer bytes & LandbaseId.
    let new_dem = SourceInput {
        source: src_dem(),
        sha256: Sha256([0x99; 32]),
        tier: LicenceTier::T1PublicDomain,
        vintage: Vintage {
            year: 2025,
            edition: "v2".into(),
        },
    };
    let mut rep_full_art = build_amend_base_artifact(default_producer());
    rep_full_art
        .manifest
        .inputs
        .iter_mut()
        .find(|s| s.source == src_dem())
        .unwrap()
        .clone_from(&new_dem);
    rep_full_art.tables.cell_terrain[0].slope_permille = 115;
    let rep_full = encode(&rep_full_art).unwrap();
    let mut rep_tbl = Tables::empty();
    rep_tbl.cell_terrain = rep_full_art.tables.cell_terrain.clone();
    let rep_rec = RecompiledTiles {
        base: *base.id(),
        producer: default_producer(),
        tiles: BTreeSet::from([tile]),
        replacement_tables: rep_tbl,
        replacement_transforms: None,
        terrain_subgrid_m: None,
    };
    let rep_spliced = apply(&base, &[AmendOp::ReplaceSource(new_dem)], &[], Some(&rep_rec), &w)
        .expect("ReplaceSource splice");
    assert_eq!(rep_spliced.sealed.id, rep_full.id);
    assert_eq!(
        strip_trailer(&rep_spliced.sealed.bytes),
        strip_trailer(&rep_full.bytes)
    );
}

#[test]
fn refineface_equals_fresh_after_renumber() {
    let (_, base) = build_amend_base();
    let (refine_op, _, rec) = refine_f7_inputs(&base);
    let spliced = apply(&base, &[refine_op], &[], Some(&rec), &sim_world()).unwrap();
    let spliced_lb = load(&spliced.sealed.bytes, &spliced.sealed.id).unwrap();

    // Fresh compile numbers the two children in cell (1, 1) canonically as idx 0 and idx 1.
    let c11 = cell(1, 1);
    let renumber = BTreeMap::from([
        (FaceId::new(c11, 1).unwrap(), FaceId::new(c11, 0).unwrap()),
        (FaceId::new(c11, 2).unwrap(), FaceId::new(c11, 1).unwrap()),
    ]);
    let mut fresh_art = build_amend_base_artifact(default_producer());
    fresh_art.tables = canonicalize_face_ids(spliced_lb.tables(), &renumber);
    // Clear load-filled landbase on openings for canonical encoding comparison.
    for o in &mut fresh_art.tables.openings {
        o.footprint.landbase = LandbaseId(Digest32([0; 32]));
    }
    let fresh_sealed = encode(&fresh_art).unwrap();
    let fresh_lb = load(&fresh_sealed.bytes, &fresh_sealed.id).unwrap();

    // LandbaseIds intentionally differ (RefineFace keeps next-free idx 1, 2; fresh uses 0, 1).
    assert_ne!(spliced.sealed.id, fresh_sealed.id);
    // After renumbering through AmendmentFaceMap, all tables match fresh compile identically.
    let mut norm_spliced = canonicalize_face_ids(spliced_lb.tables(), &renumber);
    let mut norm_fresh = fresh_lb.tables().clone();
    for o in &mut norm_spliced.openings {
        o.footprint.landbase = LandbaseId(Digest32([0; 32]));
    }
    for o in &mut norm_fresh.openings {
        o.footprint.landbase = LandbaseId(Digest32([0; 32]));
    }
    assert_eq!(norm_spliced, norm_fresh);
}

#[test]
fn split_stand_footprint_rows() {
    let (_, base) = build_amend_base();
    let (split_op, split_rec, _) = split_s4_inputs(&base);
    let res = apply(&base, &[split_op], &[], Some(&split_rec), &sim_world()).unwrap();
    let lb = load(&res.sealed.bytes, &res.sealed.id).unwrap();
    let view: &dyn LandbaseView = &lb;

    // Parent stand S4 disappeared; children S4A and S4B each carry an ExactFaces footprint row
    // whose footprint_atoms matches their coverage atoms exactly.
    assert!(matches!(view.stand_footprint(sid("S4")), Known::Unknown(_)));
    for (name, exp_idx, exp_cm2) in [("S4A", 0u16, 4_000_000u32), ("S4B", 1u16, 5_000_000u32)] {
        let Known::Is(fp) = view.stand_footprint(sid(name)) else {
            panic!("missing stand_footprint for {name}");
        };
        assert!(matches!(fp.granularity, FootprintGranularity::ExactFaces { .. }));
        let Known::Is(atoms) = view.footprint_atoms(&fp) else {
            panic!("missing footprint_atoms for {name}");
        };
        assert_eq!(atoms, vec![(cell(1, 1), exp_idx, exp_cm2)]);
    }
}

#[test]
fn splice_missing_tile_tables_267() {
    let (_, base) = build_amend_base();
    let w = sim_world();
    let (refine_op, _, mut refine_rec) = refine_f7_inputs(&base);
    refine_rec.tiles.clear();

    // Missing RecompiledTiles completely -> 267 (exit 8).
    let e1 = apply(&base, std::slice::from_ref(&refine_op), &[], None, &w).unwrap_err();
    assert_eq!(e1.code(), REF_267);
    assert_eq!(e1.exit().0, 8);

    // RecompiledTiles present but touched TileId absent -> 267 (exit 8).
    let e2 = apply(&base, &[refine_op], &[], Some(&refine_rec), &w).unwrap_err();
    assert_eq!(e2.code(), REF_267);
    assert_eq!(e2.exit().0, 8);

    // ReplaceSource without touched tile -> 267 (exit 8).
    let rep_op = AmendOp::ReplaceSource(SourceInput {
        source: src_dem(),
        sha256: Sha256([0x88; 32]),
        tier: LicenceTier::T1PublicDomain,
        vintage: Vintage {
            year: 2025,
            edition: "v2".into(),
        },
    });
    let e3 = apply(&base, &[rep_op], &[], Some(&refine_rec), &w).unwrap_err();
    assert_eq!(e3.code(), REF_267);
    assert_eq!(e3.exit().0, 8);

    // In-process ops succeed with recompiled = None.
    assert!(
        apply(
            &base,
            &[AmendOp::MergeStands(vec![sid("S1"), sid("S2")])],
            &[],
            None,
            &w
        )
        .is_ok()
    );
}

#[test]
fn splice_foreign_tables_119() {
    let (_, base) = build_amend_base();
    let w = sim_world();
    let (refine_op, _, mut bad_base_rec) = refine_f7_inputs(&base);
    bad_base_rec.base = LandbaseId(Digest32([0xDE; 32]));
    let e1 = apply(
        &base,
        std::slice::from_ref(&refine_op),
        &[],
        Some(&bad_base_rec),
        &w,
    )
    .unwrap_err();
    assert_eq!(e1.code(), REF_119);
    assert_eq!(e1.exit().0, 3);

    let (_, _, mut bad_prod_rec) = refine_f7_inputs(&base);
    bad_prod_rec.producer = Producer::ExternalOracle {
        tool: "gdal".into(),
        version: "3.9.0".into(),
    };
    let e2 = apply(&base, &[refine_op], &[], Some(&bad_prod_rec), &w).unwrap_err();
    assert_eq!(e2.code(), REF_119);
    assert_eq!(e2.exit().0, 3);
}

#[test]
fn refine_children_conserve() {
    let (_, base) = build_amend_base();
    let (refine_op, _, mut bad_rec) = refine_f7_inputs(&base);
    // Drop 1 cm² from child 0 so sum = 8,999,999 != 9,000,000.
    bad_rec.replacement_tables.atoms[0].atoms[0].area_cm2 -= 1;
    let err = apply(&base, &[refine_op], &[], Some(&bad_rec), &sim_world()).unwrap_err();
    assert_eq!(err.code(), REF_130);
    assert_eq!(err.exit().0, 8);
}

#[test]
fn reclassify_inferred_needs_owner_evidence() {
    let (_, base) = build_amend_base();
    let w = sim_world();
    let s3 = UnitRef::Stand(sid("S3"));

    // 1. Inferred -> VerifiedClearcut with LCMS, LANDFIRE, or missing stage-8 evidence -> REF_256.
    for bad_ev in [ev_lcms(), ev_landfire(), ev_unadmitted()] {
        let err = apply(
            &base,
            &[AmendOp::ReclassifyOpening {
                unit: s3.clone(),
                kind: OpeningKind::VerifiedClearcut,
                evidence: bad_ev,
            }],
            &[],
            None,
            &w,
        )
        .unwrap_err();
        assert_eq!(err.code(), REF_256);
        assert_eq!(err.exit().0, 3);
        assert!(err.what().contains("S3"), "what={}", err.what());
        assert!(
            err.what().contains("LcmsFastLossInferred"),
            "what={}",
            err.what()
        );
        assert!(
            err.what().contains("VerifiedClearcut"),
            "what={}",
            err.what()
        );
        assert!(
            err.what().contains(&bad_ev.digest.to_hex()),
            "what={}",
            err.what()
        );
        assert_eq!(
            err.fix_hint(),
            "supply an admitted owner cut record or harvest notification as the op's evidence"
        );
    }

    // 2. NaturalDisturbance without owner/harvest evidence -> REF_256.
    let err_nat = apply(
        &base,
        &[AmendOp::ReclassifyOpening {
            unit: s3.clone(),
            kind: OpeningKind::NaturalDisturbance {
                agent: AgentCode("wind".into()),
            },
            evidence: ev_lcms(),
        }],
        &[],
        None,
        &w,
    )
    .unwrap_err();
    assert_eq!(err_nat.code(), REF_256);
    assert_eq!(err_nat.exit().0, 3);

    // 3. Accepted with opening_owner evidence -> VerifiedPartialCut.
    let partial = apply(
        &base,
        &[AmendOp::ReclassifyOpening {
            unit: s3.clone(),
            kind: OpeningKind::VerifiedPartialCut,
            evidence: ev_owner_1(),
        }],
        &[],
        None,
        &w,
    )
    .expect("owner evidence promotes to VerifiedPartialCut");
    let partial_lb = load(&partial.sealed.bytes, &partial.sealed.id).unwrap();

    // 4. VerifiedPartialCut -> VerifiedClearcut without owner/harvest evidence -> REF_256.
    let err_v2v = apply(
        &partial_lb,
        &[AmendOp::ReclassifyOpening {
            unit: s3.clone(),
            kind: OpeningKind::VerifiedClearcut,
            evidence: ev_landfire(),
        }],
        &[],
        None,
        &w,
    )
    .unwrap_err();
    assert_eq!(err_v2v.code(), REF_256);
    assert!(err_v2v.what().contains("VerifiedPartialCut"));
    assert!(err_v2v.what().contains("VerifiedClearcut"));

    // 5. VerifiedPartialCut -> VerifiedClearcut with opening_harvest_notice evidence -> accepted.
    let clear = apply(
        &partial_lb,
        &[AmendOp::ReclassifyOpening {
            unit: s3.clone(),
            kind: OpeningKind::VerifiedClearcut,
            evidence: ev_notice_2(),
        }],
        &[],
        None,
        &w,
    )
    .expect("harvest notice promotes to VerifiedClearcut");
    let clear_lb = load(&clear.sealed.bytes, &clear.sealed.id).unwrap();

    // 6. VerifiedClearcut -> LcmsFastLossInferred -> REF_218 even with owner evidence.
    let err_inf = apply(
        &clear_lb,
        &[AmendOp::ReclassifyOpening {
            unit: s3,
            kind: OpeningKind::LcmsFastLossInferred,
            evidence: ev_owner_1(),
        }],
        &[],
        None,
        &w,
    )
    .unwrap_err();
    assert_eq!(err_inf.code(), REF_218);
    assert_eq!(err_inf.exit().0, 8);
}

#[test]
fn merge_writes_formation_row() {
    let (_, base) = build_amend_base();
    let w = sim_world();
    let ops = vec![AmendOp::MergeStands(vec![sid("S1"), sid("S2")])];
    let expected_digest = AmendmentBody {
        base: *base.id(),
        ops: ops.clone(),
    }
    .ops_digest();

    let res = apply(&base, &ops, &[], None, &w).expect("merge S1+S2");
    let lb = load(&res.sealed.bytes, &res.sealed.id).unwrap();
    let merged_rows: Vec<_> = lb
        .tables()
        .unit_formation
        .iter()
        .filter(|uf| matches!(uf.source, Formation::MergeStands { .. }))
        .collect();
    assert_eq!(merged_rows.len(), 1);
    assert_eq!(
        merged_rows[0].source,
        Formation::MergeStands {
            amendment: expected_digest
        }
    );
    let all_stands = vec![sid("S1"), sid("S2"), sid("S3"), sid("S4")];
    assert!(validate_units(
        &lb.tables().harvest_units,
        &lb.tables().unit_formation,
        &all_stands
    )
    .is_ok());

    // Single-stand and duplicate-stand merges refuse 130.
    let e_one = apply(&base, &[AmendOp::MergeStands(vec![sid("S1")])], &[], None, &w).unwrap_err();
    assert_eq!(e_one.code(), REF_130);
    let e_dup = apply(
        &base,
        &[AmendOp::MergeStands(vec![sid("S1"), sid("S1")])],
        &[],
        None,
        &w,
    )
    .unwrap_err();
    assert_eq!(e_dup.code(), REF_130);
}

#[test]
fn amended_keeps_producer_and_class() {
    let oracle_prod = Producer::ExternalOracle {
        tool: "gdal".into(),
        version: "3.9.2".into(),
    };
    let art = build_amend_base_artifact(oracle_prod.clone());
    let sealed = encode(&art).unwrap();
    let base = load(&sealed.bytes, &sealed.id).unwrap();

    let res = apply(
        &base,
        &[AmendOp::MergeStands(vec![sid("S1"), sid("S2")])],
        &[],
        None,
        &sim_world(),
    )
    .expect("amend oracle base");
    let lb = load(&res.sealed.bytes, &res.sealed.id).unwrap();
    assert_eq!(lb.manifest().producer, oracle_prod);
    let exp_aoa = aoa_for_landbase(lb.id());
    for row in &lb.tables().areas {
        assert_eq!(row.area.class, EvidenceClass::Transferred { aoa: exp_aoa });
    }
    for hu in &lb.tables().harvest_units {
        assert_eq!(hu.area.class, EvidenceClass::Transferred { aoa: exp_aoa });
    }
}

#[test]
fn vintage_change_is_replace_source() {
    let (_, base) = build_amend_base();
    let w = sim_world();
    let tile = TileId { y: 0, x: 0 };

    let v25 = SourceInput {
        source: src_dem(),
        sha256: Sha256([0x77; 32]),
        tier: LicenceTier::T1PublicDomain,
        vintage: Vintage {
            year: 2025,
            edition: "v2".into(),
        },
    };
    let rec1 = RecompiledTiles {
        base: *base.id(),
        producer: default_producer(),
        tiles: BTreeSet::from([tile]),
        replacement_tables: Tables::empty(),
        replacement_transforms: None,
        terrain_subgrid_m: None,
    };
    let res1 = apply(&base, &[AmendOp::ReplaceSource(v25.clone())], &[], Some(&rec1), &w)
        .expect("replace DEM 2024 -> 2025");
    assert_ne!(res1.sealed.id, *base.id());
    let lb1 = load(&res1.sealed.bytes, &res1.sealed.id).unwrap();
    assert_eq!(lb1.manifest().inputs.len(), base.manifest().inputs.len());
    assert_eq!(lb1.manifest().inputs[0], base.manifest().inputs[0]);
    assert_eq!(lb1.manifest().inputs[1], v25);

    let index = vec![res1.amendment.clone()];
    let v26 = SourceInput {
        source: src_dem(),
        sha256: Sha256([0x78; 32]),
        tier: LicenceTier::T1PublicDomain,
        vintage: Vintage {
            year: 2026,
            edition: "v3".into(),
        },
    };
    // Re-running on old base refuses 135.
    let stale = apply(&base, &[AmendOp::ReplaceSource(v26.clone())], &index, Some(&rec1), &w)
        .unwrap_err();
    assert_eq!(stale.code(), REF_135);
    assert_eq!(stale.exit().0, 6);

    // Running on new base succeeds.
    let rec2 = RecompiledTiles {
        base: *lb1.id(),
        producer: default_producer(),
        tiles: BTreeSet::from([tile]),
        replacement_tables: Tables::empty(),
        replacement_transforms: None,
        terrain_subgrid_m: None,
    };
    let res2 = apply(&lb1, &[AmendOp::ReplaceSource(v26)], &index, Some(&rec2), &w)
        .expect("replace DEM 2025 -> 2026");
    assert_ne!(res2.sealed.id, *lb1.id());
}

#[test]
fn real_boundary_amendment_quarantined() {
    let (_, base) = build_amend_base();
    let (split_op, split_rec, _) = split_s4_inputs(&base);
    assert!(split_op.is_boundary_or_legal_area(&base));
    assert!(AmendOp::MergeStands(vec![sid("S1"), sid("S2")]).is_boundary_or_legal_area(&base));

    // RefineFace on Parcel-slot face (S1 has Parcel P1 in slots[1]) -> true; on S4 (F7) -> false.
    let parcel_refine = AmendOp::RefineFace {
        face: face_parcel_s1(),
        by: src_refine(),
        map: AmendmentFaceMap {
            parent: face_parcel_s1(),
            children: vec![],
        },
    };
    assert!(parcel_refine.is_boundary_or_legal_area(&base));
    let non_parcel_refine = AmendOp::RefineFace {
        face: face_f7(),
        by: src_refine(),
        map: AmendmentFaceMap {
            parent: face_f7(),
            children: vec![],
        },
    };
    assert!(!non_parcel_refine.is_boundary_or_legal_area(&base));

    // ReplaceSource on stand source -> true; on dem source -> false.
    assert!(
        AmendOp::ReplaceSource(SourceInput {
            source: src_stand(),
            sha256: Sha256([0x66; 32]),
            tier: LicenceTier::T1PublicDomain,
            vintage: Vintage {
                year: 2025,
                edition: "v2".into(),
            },
        })
        .is_boundary_or_legal_area(&base)
    );
    assert!(
        !AmendOp::ReplaceSource(SourceInput {
            source: src_dem(),
            sha256: Sha256([0x67; 32]),
            tier: LicenceTier::T1PublicDomain,
            vintage: Vintage {
                year: 2025,
                edition: "v2".into(),
            },
        })
        .is_boundary_or_legal_area(&base)
    );
    assert!(!AmendOp::AddTerrainTile(TileId { y: 0, x: 0 }).is_boundary_or_legal_area(&base));
    assert!(
        !AmendOp::ReclassifyOpening {
            unit: UnitRef::Stand(sid("S3")),
            kind: OpeningKind::VerifiedClearcut,
            evidence: ev_owner_1(),
        }
        .is_boundary_or_legal_area(&base)
    );

    // BET-LB-1 is_recompiling check.
    assert!(split_op.is_recompiling());
    assert!(AmendOp::MergeStands(vec![sid("S1"), sid("S2")]).is_recompiling());
    assert!(!AmendOp::ReclassifyOpening {
        unit: UnitRef::Stand(sid("S3")),
        kind: OpeningKind::VerifiedClearcut,
        evidence: ev_owner_1(),
    }
    .is_recompiling());

    // In Real world, SplitStand yields AmendState::Quarantined and never becomes head.
    let res = apply(&base, &[split_op], &[], Some(&split_rec), &real_world()).expect("split real");
    assert_eq!(res.state, AmendState::Quarantined);
    let idx = vec![SupersessionEntry {
        amendment: res.amendment.clone(),
        state: res.state,
    }];
    assert_eq!(head_with_states(&idx, base.id()), *base.id());
    // Base is NOT superseded by a Quarantined entry, so a non-boundary Real amendment still applies.
    let non_b = apply_with_states(
        &base,
        &[AmendOp::ReclassifyOpening {
            unit: UnitRef::Stand(sid("S3")),
            kind: OpeningKind::VerifiedClearcut,
            evidence: ev_owner_1(),
        }],
        &idx,
        None,
        &real_world(),
    )
    .expect("reclassify in Real is Current");
    assert_eq!(non_b.state, AmendState::Current);
}

#[test]
fn amend_deterministic() {
    let (_, base) = build_amend_base();
    let w = sim_world();
    let key = [0xBD14_0001, 0x5EED_0140];
    let stand_cells = [
        ("S1", cell(0, 0)),
        ("S2", cell(0, 1)),
        ("S4", cell(1, 1)),
    ];
    let target_kinds = [
        OpeningKind::VerifiedClearcut,
        OpeningKind::VerifiedPartialCut,
        OpeningKind::VerifiedSalvage,
    ];
    let owner_evs = [ev_owner_1(), ev_notice_2(), ev_owner_3()];

    for case in 0u32..300 {
        let r = philox4x32_10([case, 0, 0, 0], key);
        let mut ops = Vec::new();
        let mut touched: BTreeSet<UnitRef> = BTreeSet::new();

        // Optionally add an opening on S1, S2, or S4.
        if r[0] & 1 == 1 {
            let (name, c) = stand_cells[(r[0] as usize >> 1) % stand_cells.len()];
            let fp = exact_fp_row(vec![(c, 0)]);
            let u = UnitRef::Stand(sid(name));
            ops.push(AmendOp::AddOpening(OpeningRecord {
                unit: u.clone(),
                footprint: FootprintRef {
                    landbase: LandbaseId(Digest32([0; 32])),
                    atoms: fp.atoms,
                    granularity: fp.granularity,
                },
                opened_at: Known::Unknown(UnknownWhy::Unrecorded),
                kind: OpeningKind::LcmsFastLossInferred,
                evidence: ev_lcms_new(),
            }));
            touched.insert(u.clone());
            if (r[0] >> 4) & 1 == 1 {
                let k = target_kinds[(r[1] as usize) % target_kinds.len()].clone();
                let ev = owner_evs[(r[1] as usize >> 4) % owner_evs.len()];
                ops.push(AmendOp::ReclassifyOpening {
                    unit: u,
                    kind: k,
                    evidence: ev,
                });
            }
        }

        // Optionally reclassify S3's existing inferred opening.
        if (r[2] & 1 == 1) || ops.is_empty() {
            let k = target_kinds[(r[2] as usize >> 1) % target_kinds.len()].clone();
            let ev = owner_evs[(r[2] as usize >> 4) % owner_evs.len()];
            let u = UnitRef::Stand(sid("S3"));
            ops.push(AmendOp::ReclassifyOpening {
                unit: u.clone(),
                kind: k,
                evidence: ev,
            });
            touched.insert(u);
        }

        // Optionally merge a distinct pair of stands.
        if r[3] & 1 == 1 {
            let pairs = [("S1", "S2"), ("S1", "S3"), ("S2", "S4"), ("S3", "S4")];
            let (a, b) = pairs[(r[3] as usize >> 1) % pairs.len()];
            ops.push(AmendOp::MergeStands(vec![sid(a), sid(b)]));
            touched.insert(UnitRef::Stand(sid(a)));
            touched.insert(UnitRef::Stand(sid(b)));
        }

        let a1 = apply(&base, &ops, &[], None, &w).expect("apply 1");
        let a2 = apply(&base, &ops, &[], None, &w).expect("apply 2");
        assert_eq!(a1.sealed.bytes, a2.sealed.bytes, "non-deterministic case {case}");
        let lb = load(&a1.sealed.bytes, &a1.sealed.id).unwrap();
        let d = diff(&base, &lb, &[a1.amendment]);
        let changed: BTreeSet<UnitRef> = d
            .units
            .iter()
            .filter(|u| u.kind != UnitChangeKind::Unchanged)
            .map(|u| u.unit.clone())
            .collect();
        assert_eq!(changed, touched, "diff touched mismatch case {case}");
    }
}

#[test]
fn amend_compose() {
    let (_, base) = build_amend_base();
    let w = sim_world();
    let fp_s4 = exact_fp_row(vec![(cell(1, 1), 0)]);
    let ops1 = vec![
        AmendOp::AddOpening(OpeningRecord {
            unit: UnitRef::Stand(sid("S4")),
            footprint: FootprintRef {
                landbase: LandbaseId(Digest32([0; 32])),
                atoms: fp_s4.atoms,
                granularity: fp_s4.granularity,
            },
            opened_at: Known::Unknown(UnknownWhy::Unrecorded),
            kind: OpeningKind::LcmsFastLossInferred,
            evidence: ev_lcms_new(),
        }),
        AmendOp::ReclassifyOpening {
            unit: UnitRef::Stand(sid("S3")),
            kind: OpeningKind::VerifiedPartialCut,
            evidence: ev_owner_1(),
        },
    ];
    let ops2 = vec![
        AmendOp::ReclassifyOpening {
            unit: UnitRef::Stand(sid("S4")),
            kind: OpeningKind::VerifiedClearcut,
            evidence: ev_notice_2(),
        },
        AmendOp::ReclassifyOpening {
            unit: UnitRef::Stand(sid("S3")),
            kind: OpeningKind::VerifiedSalvage,
            evidence: ev_owner_3(),
        },
    ];

    // Sequential: base -> mid -> seq_final.
    let mid = apply(&base, &ops1, &[], None, &w).expect("ops1");
    let mid_lb = load(&mid.sealed.bytes, &mid.sealed.id).unwrap();
    let seq = apply(&mid_lb, &ops2, &[mid.amendment], None, &w).expect("ops2");
    let seq_lb = load(&seq.sealed.bytes, &seq.sealed.id).unwrap();

    // Combined: base -> one_final.
    let mut combined = ops1;
    combined.extend(ops2);
    let one = apply(&base, &combined, &[], None, &w).expect("ops1 ++ ops2");
    let one_lb = load(&one.sealed.bytes, &one.sealed.id).unwrap();

    assert_eq!(seq.sealed.id, one.sealed.id);
    assert_eq!(
        strip_trailer(&seq.sealed.bytes),
        strip_trailer(&one.sealed.bytes)
    );
    assert_ne!(seq.sealed.bytes, one.sealed.bytes, "trailers differ");

    let d = diff(&seq_lb, &one_lb, &[]);
    assert!(d.rows.is_empty(), "expected zero row diff, got {:?}", d.rows);
    assert!(
        d.units.iter().all(|u| u.kind == UnitChangeKind::Unchanged),
        "expected zero unit diff, got {:?}",
        d.units
    );
}
