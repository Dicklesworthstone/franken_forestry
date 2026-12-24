//! Integration challenge tests for `ff-wp-11-a07.4` & `ff-wp-11-a07.5`:
//! Pinned HURDAT2 + NOAA Storm Events quarantine intake, vintage cuts, withdrawn
//! corrections, shifted counties, missing weeks, alias deduplication, and separated
//! MVC-1 USDM drought covariate holds.

use fforest_core::{ids::Digest32, refusal, sha256::sha256};
use fforest_ingest::sources::hazard::{
    DerivedWindSwath, HazardIntakeRequest, HazardLicenceTier, HazardSourceKind, HazardSourcePin,
    HoldoutManifest, Hurdat2TrackRow, PARSER_VERSION, PromotionScope, StormEventReportRow,
    TRANSFORM_VERSION, UsdmCategory, UsdmCovariateStatus, UsdmWeeklyRow, run_hazard_intake,
};

fn pin(kind: HazardSourceKind, release_ymd: i32, as_of_ymd: i32, approved: bool) -> HazardSourcePin {
    let terms = sha256(b"hazard-terms-2026-v1");
    HazardSourcePin {
        kind,
        provider: "NOAA-FIXTURE".to_owned(),
        source_key: format!("fixture.{}", kind.as_str()),
        release_ymd,
        as_of_ymd,
        retrieval_sha256: sha256(b"retrieval-fixture"),
        edition: "2026.1".to_owned(),
        terms_sha256: terms,
        expected_terms_sha256: terms,
        payload_sha256: sha256(b"payload-fixture"),
        cas_root: Digest32::derive("FMT-CAS-1", b"hazard-cas-fixture"),
        parser_version: PARSER_VERSION.to_owned(),
        transform_version: TRANSFORM_VERSION.to_owned(),
        geographic_support: "COUNTY-FIPS-2020".to_owned(),
        licence_tier: if kind == HazardSourceKind::UsdmWeeklyDrought {
            HazardLicenceTier::T3Restricted
        } else {
            HazardLicenceTier::T1Public
        },
        terms_approved: approved,
        synthetic_fixture: true,
    }
}

#[test]
fn publication_cut_preserves_withdrawn_correction_and_single_county_revision() {
    let hp_before = pin(HazardSourceKind::Hurdat2Track, 20250601, 20250615, true);
    let sp_before = pin(HazardSourceKind::NoaaStormEvents, 20250601, 20250615, true);
    let hp_after = pin(HazardSourceKind::Hurdat2Track, 20250601, 20250801, true);
    let sp_after = pin(HazardSourceKind::NoaaStormEvents, 20250601, 20250801, true);

    let tracks = vec![
        // Straddles 1984 boundary: 1983 -> prior, 1984 -> joint, 2025 -> joint, 2026 -> excluded
        Hurdat2TrackRow {
            storm_id: "AL011983".to_owned(),
            revision: 1,
            published_ymd: 20240101,
            withdrawn_ymd: None,
            year: 1983,
            month: 8,
            day: 18,
            county_fips: "48403".to_owned(),
            max_wind_kt: 100,
            derived_swath: None,
            declared_kind: HazardSourceKind::Hurdat2Track,
        },
        Hurdat2TrackRow {
            storm_id: "AL021984".to_owned(),
            revision: 1,
            published_ymd: 20240101,
            withdrawn_ymd: None,
            year: 1984,
            month: 9,
            day: 11,
            county_fips: "48403".to_owned(),
            max_wind_kt: 90,
            derived_swath: Some(DerivedWindSwath {
                radius_nm: 30,
                model_name: "parametric-r34".to_owned(),
                assumptions: "derived_symmetric_ring".to_owned(),
            }),
            declared_kind: HazardSourceKind::Hurdat2Track,
        },
        Hurdat2TrackRow {
            storm_id: "AL092025".to_owned(),
            revision: 1,
            published_ymd: 20250501,
            withdrawn_ymd: None,
            year: 2025,
            month: 10,
            day: 5,
            county_fips: "22085".to_owned(),
            max_wind_kt: 95,
            derived_swath: None,
            declared_kind: HazardSourceKind::Hurdat2Track,
        },
        Hurdat2TrackRow {
            storm_id: "AL012026".to_owned(),
            revision: 1,
            published_ymd: 20250501,
            withdrawn_ymd: None,
            year: 2026,
            month: 7,
            day: 1,
            county_fips: "22085".to_owned(),
            max_wind_kt: 75,
            derived_swath: None,
            declared_kind: HazardSourceKind::Hurdat2Track,
        },
    ];

    // County 48403 receives a correction published 20250701 that supersedes RPT-A and later gets withdrawn 20250720.
    let reports = vec![
        StormEventReportRow {
            report_id: "RPT-A".to_owned(),
            alias_of: None,
            published_ymd: 20250510,
            withdrawn_ymd: None,
            supersedes_report_id: None,
            year: 1984,
            month: 9,
            day: 11,
            county_fips: "48403".to_owned(),
            damage_cents: 1_200_000,
            linked_storm_ids: vec!["AL021984".to_owned()],
            canonical_payload: b"orig-48403".to_vec(),
            declared_kind: HazardSourceKind::NoaaStormEvents,
        },
        StormEventReportRow {
            report_id: "RPT-A-CORR".to_owned(),
            alias_of: None,
            published_ymd: 20250701,
            withdrawn_ymd: Some(20250720),
            supersedes_report_id: Some("RPT-A".to_owned()),
            year: 1984,
            month: 9,
            day: 11,
            county_fips: "48403".to_owned(),
            damage_cents: 1_800_000,
            linked_storm_ids: vec!["AL021984".to_owned()],
            canonical_payload: b"corr-48403".to_vec(),
            declared_kind: HazardSourceKind::NoaaStormEvents,
        },
        // Unchanged second county 22085
        StormEventReportRow {
            report_id: "RPT-B".to_owned(),
            alias_of: None,
            published_ymd: 20250510,
            withdrawn_ymd: None,
            supersedes_report_id: None,
            year: 2025,
            month: 10,
            day: 5,
            county_fips: "22085".to_owned(),
            damage_cents: 900_000,
            linked_storm_ids: vec!["AL092025".to_owned()],
            canonical_payload: b"orig-22085".to_vec(),
            declared_kind: HazardSourceKind::NoaaStormEvents,
        },
    ];

    let holdout = HoldoutManifest::from_held_out_tracks(&[]);
    let before = run_hazard_intake(&HazardIntakeRequest {
        as_of_ymd: 20250615,
        block_span_years: 3,
        hurdat_pin: &hp_before,
        storm_events_pin: &sp_before,
        usdm_pin: None,
        tracks: &tracks,
        reports: &reports,
        missing_storm_county_weeks: &[("48403".to_owned(), 19840904)],
        usdm_rows: &[],
        holdout: &holdout,
    })
    .unwrap();

    // At 20250710 (between publish and withdrawal), the correction supersedes RPT-A.
    let hp_mid = pin(HazardSourceKind::Hurdat2Track, 20250601, 20250710, true);
    let sp_mid = pin(HazardSourceKind::NoaaStormEvents, 20250601, 20250710, true);
    let mid = run_hazard_intake(&HazardIntakeRequest {
        as_of_ymd: 20250710,
        block_span_years: 3,
        hurdat_pin: &hp_mid,
        storm_events_pin: &sp_mid,
        usdm_pin: None,
        tracks: &tracks,
        reports: &reports,
        missing_storm_county_weeks: &[("48403".to_owned(), 19840904)],
        usdm_rows: &[],
        holdout: &holdout,
    })
    .unwrap();

    // At 20250801 (after withdrawal), RPT-A-CORR is withdrawn and preserved in withdrawn_provenance!
    let after = run_hazard_intake(&HazardIntakeRequest {
        as_of_ymd: 20250801,
        block_span_years: 3,
        hurdat_pin: &hp_after,
        storm_events_pin: &sp_after,
        usdm_pin: None,
        tracks: &tracks,
        reports: &reports,
        missing_storm_county_weeks: &[("48403".to_owned(), 19840904)],
        usdm_rows: &[],
        holdout: &holdout,
    })
    .unwrap();

    // 1983 is in marginal prior; 2026 excluded; 1984 & 2025 in joint blocks.
    assert_eq!(before.hurricane_marginal_prior.len(), 1);
    assert_eq!(before.joint_blocks.len(), 2);

    // Mid cut uses corrected 1,800,000¢ on 48403 while 22085 stays 900,000¢.
    let mid_48403: i64 = mid
        .many_to_many_links
        .iter()
        .filter(|l| l.county_fips == "48403")
        .map(|l| l.damage_cents)
        .sum();
    assert_eq!(mid_48403, 1_800_000);
    assert_ne!(before.canonical_digest, mid.canonical_digest);

    // After withdrawal, RPT-A is active again and RPT-A-CORR stays in withdrawn_provenance!
    assert_eq!(after.withdrawn_provenance.len(), 1);
    assert_eq!(after.withdrawn_provenance[0].record_id, "RPT-A-CORR");
    let after_48403: i64 = after
        .many_to_many_links
        .iter()
        .filter(|l| l.county_fips == "48403")
        .map(|l| l.damage_cents)
        .sum();
    assert_eq!(after_48403, 1_200_000);
}

#[test]
fn usdm_pre_2000_backcast_refuses_while_approved_2000_plus_preserves_missing_weeks() {
    let hp = pin(HazardSourceKind::Hurdat2Track, 20250601, 20250801, true);
    let sp = pin(HazardSourceKind::NoaaStormEvents, 20250601, 20250801, true);
    let up = pin(HazardSourceKind::UsdmWeeklyDrought, 20250601, 20250801, true);
    let holdout = HoldoutManifest::from_held_out_tracks(&[]);

    // Pre-2000 USDM backcast refuses 258.
    let bad_usdm = vec![UsdmWeeklyRow {
        county_fips: "48403".to_owned(),
        week_ymd: 19991228,
        year: 1999,
        category: Some(UsdmCategory::D2),
        restricted_note: None,
    }];
    let err = run_hazard_intake(&HazardIntakeRequest {
        as_of_ymd: 20250801,
        block_span_years: 2,
        hurdat_pin: &hp,
        storm_events_pin: &sp,
        usdm_pin: Some(&up),
        tracks: &[],
        reports: &[],
        missing_storm_county_weeks: &[],
        usdm_rows: &bad_usdm,
        holdout: &holdout,
    })
    .expect_err("pre-2000 USDM must refuse 258");
    assert_eq!(err.code(), refusal::REF_258);

    // Approved 2000+ USDM preserves explicit missing week without zero-fill and never logs restricted_note.
    let ok_usdm = vec![
        UsdmWeeklyRow {
            county_fips: "48403".to_owned(),
            week_ymd: 20000104,
            year: 2000,
            category: Some(UsdmCategory::D1),
            restricted_note: Some("T3-SECRET-TOKEN".to_owned()),
        },
        UsdmWeeklyRow {
            county_fips: "48403".to_owned(),
            week_ymd: 20000111,
            year: 2000,
            category: None, // explicit missing week
            restricted_note: None,
        },
    ];
    let b = run_hazard_intake(&HazardIntakeRequest {
        as_of_ymd: 20250801,
        block_span_years: 2,
        hurdat_pin: &hp,
        storm_events_pin: &sp,
        usdm_pin: Some(&up),
        tracks: &[],
        reports: &[],
        missing_storm_county_weeks: &[],
        usdm_rows: &ok_usdm,
        holdout: &holdout,
    })
    .unwrap();
    assert!(matches!(
        b.usdm_status,
        UsdmCovariateStatus::Admitted {
            observed_weeks: 1,
            missing_weeks: 1,
            ..
        }
    ));
    let bytes = b.to_canonical_bytes();
    b.verify_released_view(&bytes, &["T3-SECRET-TOKEN"]).unwrap();
    b.verify_promotion_permitted(PromotionScope::IsolatedTestRoot).unwrap();
    assert_eq!(
        b.verify_promotion_permitted(PromotionScope::RealEventSet)
            .unwrap_err()
            .code(),
        refusal::REF_259
    );
}
