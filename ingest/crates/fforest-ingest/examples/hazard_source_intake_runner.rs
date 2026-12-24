//! Repeatable E2E challenge runner for `ff-wp-11-a07.4` & `ff-wp-11-a07.5`
//! (`e2e/hazard_source_intake.sh`).

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use fforest_core::{
    canonical::{self, Value},
    ids::Digest32,
    refusal,
    sha256::sha256,
};
use fforest_ingest::{
    clock::MonotonicTick,
    sources::hazard::{
        DerivedWindSwath, HazardIntakeRequest, HazardLicenceTier, HazardSourceKind,
        HazardSourcePin, HoldoutManifest, Hurdat2TrackRow, PARSER_VERSION, PromotionScope,
        StormEventReportRow, TRANSFORM_VERSION, UsdmCategory, UsdmCovariateStatus, UsdmWeeklyRow,
        run_hazard_intake,
    },
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Fresh,
    Repeat,
    PlantedHoldoutLeak,
    PlantedUsdmAsHurricane,
    PlantedFutureRelease,
    PlantedSyntheticRealPromote,
}

impl Mode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Fresh => "fresh",
            Self::Repeat => "repeat",
            Self::PlantedHoldoutLeak => "planted-holdout-leak",
            Self::PlantedUsdmAsHurricane => "planted-usdm-as-hurricane",
            Self::PlantedFutureRelease => "planted-future-release",
            Self::PlantedSyntheticRealPromote => "planted-synthetic-real-promote",
        }
    }
}

struct StepRow<'a> {
    step: &'a str,
    input_bytes: &'a [u8],
    expected: &'a str,
    observed: &'a str,
    verdict: &'a str,
    exit_code: i64,
    elapsed_ms: u64,
}

fn write_ndjson(path: &Path, ts: &str, row: &StepRow<'_>) {
    let input_sha = sha256(row.input_bytes).to_hex();
    let v = canonical::obj([
        ("bead", Value::str("ff-wp-11-a07.4+ff-wp-11-a07.5")),
        ("elapsed_ms", Value::Int(i128::from(row.elapsed_ms))),
        ("exit_code", Value::Int(i128::from(row.exit_code))),
        ("expected", Value::str(row.expected)),
        ("input_sha256", Value::str(input_sha)),
        ("observed", Value::str(row.observed)),
        ("step", Value::str(row.step)),
        ("ts", Value::str(ts)),
        ("verdict", Value::str(row.verdict)),
    ]);
    let mut bytes = canonical::encode(&v).expect("canonical P-8 encode");
    bytes.push(b'\n');
    let mut f = OpenOptions::new().create(true).append(true).open(path).unwrap();
    f.write_all(&bytes).unwrap();
}

fn mk_pin(kind: HazardSourceKind, release_ymd: i32, as_of_ymd: i32, approved: bool) -> HazardSourcePin {
    let terms = sha256(b"hazard-e2e-terms-v1");
    HazardSourcePin {
        kind,
        provider: "NOAA-SYNTHETIC".to_owned(),
        source_key: format!("e2e.{}", kind.as_str()),
        release_ymd,
        as_of_ymd,
        retrieval_sha256: sha256(b"e2e-retrieval"),
        edition: "2026-e2e-v1".to_owned(),
        terms_sha256: terms,
        expected_terms_sha256: terms,
        payload_sha256: sha256(b"e2e-payload"),
        cas_root: Digest32::derive("FMT-CAS-1", b"e2e-hazard-cas"),
        parser_version: PARSER_VERSION.to_owned(),
        transform_version: TRANSFORM_VERSION.to_owned(),
        geographic_support: "COUNTY-FIPS-SE".to_owned(),
        licence_tier: if kind == HazardSourceKind::UsdmWeeklyDrought {
            HazardLicenceTier::T3Restricted
        } else {
            HazardLicenceTier::T1Public
        },
        terms_approved: approved,
        synthetic_fixture: true,
    }
}

fn dir_inventory(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(rd) = fs::read_dir(root) {
        for ent in rd.flatten() {
            out.push(ent.file_name().to_string_lossy().into_owned());
        }
    }
    out.sort();
    out
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!(
            "usage: hazard_source_intake_runner <root_dir> <ndjson_log> <ts> [--mode fresh|repeat|planted-holdout-leak|planted-usdm-as-hurricane|planted-future-release|planted-synthetic-real-promote]"
        );
        return ExitCode::from(2);
    }
    let root = PathBuf::from(&args[1]);
    let ndjson_log = PathBuf::from(&args[2]);
    let ts = &args[3];
    let mut mode = Mode::Fresh;
    let mut i = 4;
    while i < args.len() {
        if args[i] == "--mode" && i + 1 < args.len() {
            mode = match args[i + 1].as_str() {
                "fresh" => Mode::Fresh,
                "repeat" => Mode::Repeat,
                "planted-holdout-leak" => Mode::PlantedHoldoutLeak,
                "planted-usdm-as-hurricane" => Mode::PlantedUsdmAsHurricane,
                "planted-future-release" => Mode::PlantedFutureRelease,
                "planted-synthetic-real-promote" => Mode::PlantedSyntheticRealPromote,
                other => {
                    eprintln!("unknown mode: {other}");
                    return ExitCode::from(2);
                }
            };
            i += 2;
        } else {
            i += 1;
        }
    }

    if let Some(p) = ndjson_log.parent() {
        let _ = fs::create_dir_all(p);
    }
    let iso_exchange = root.join("isolated_exchange");
    let real_guard = root.join("real_event_set_guard");
    let _ = fs::create_dir_all(&iso_exchange);
    let _ = fs::create_dir_all(&real_guard);
    let real_before = dir_inventory(&real_guard);

    let t0 = MonotonicTick::now();
    let elapsed_ms = |start: MonotonicTick| -> u64 {
        u64::try_from(MonotonicTick::now().saturating_duration_since(start).as_millis())
            .unwrap_or(u64::MAX)
    };
    let hp = mk_pin(HazardSourceKind::Hurdat2Track, 20260115, 20260201, true);
    let sp = mk_pin(HazardSourceKind::NoaaStormEvents, 20260115, 20260201, true);
    let up = mk_pin(HazardSourceKind::UsdmWeeklyDrought, 20260115, 20260201, false);

    let held_out = Hurdat2TrackRow {
        storm_id: "AL992021".to_owned(),
        revision: 1,
        published_ymd: 20250101,
        withdrawn_ymd: None,
        year: 2021,
        month: 8,
        day: 29,
        county_fips: "22057".to_owned(),
        max_wind_kt: 130,
        derived_swath: None,
        declared_kind: HazardSourceKind::Hurdat2Track,
    };
    let holdout = HoldoutManifest::from_held_out_tracks(std::slice::from_ref(&held_out));

    let mut tracks = vec![
        Hurdat2TrackRow {
            storm_id: "AL031980".to_owned(),
            revision: 1,
            published_ymd: 20250101,
            withdrawn_ymd: None,
            year: 1980,
            month: 8,
            day: 10,
            county_fips: "48403".to_owned(),
            max_wind_kt: 115,
            derived_swath: None,
            declared_kind: HazardSourceKind::Hurdat2Track,
        },
        Hurdat2TrackRow {
            storm_id: "AL122005".to_owned(),
            revision: 1,
            published_ymd: 20250101,
            withdrawn_ymd: None,
            year: 2005,
            month: 9,
            day: 24,
            county_fips: "48403".to_owned(),
            max_wind_kt: 100,
            derived_swath: Some(DerivedWindSwath {
                radius_nm: 35,
                model_name: "holland-v1".to_owned(),
                assumptions: "derived_parametric_swath".to_owned(),
            }),
            declared_kind: HazardSourceKind::Hurdat2Track,
        },
        Hurdat2TrackRow {
            storm_id: "AL182005".to_owned(),
            revision: 1,
            published_ymd: 20250101,
            withdrawn_ymd: None,
            year: 2005,
            month: 9,
            day: 24,
            county_fips: "48403".to_owned(),
            max_wind_kt: 85,
            derived_swath: None,
            declared_kind: HazardSourceKind::Hurdat2Track,
        },
    ];
    let reports = vec![
        StormEventReportRow {
            report_id: "RPT-100".to_owned(),
            alias_of: None,
            published_ymd: 20250101,
            withdrawn_ymd: None,
            supersedes_report_id: None,
            year: 2005,
            month: 9,
            day: 24,
            county_fips: "48403".to_owned(),
            damage_cents: 500_000,
            linked_storm_ids: vec!["AL122005".to_owned(), "AL182005".to_owned()],
            canonical_payload: b"sabine-joint-loss".to_vec(),
            declared_kind: HazardSourceKind::NoaaStormEvents,
        },
        StormEventReportRow {
            report_id: "RPT-100-DUP-ALIAS".to_owned(),
            alias_of: Some("RPT-100".to_owned()),
            published_ymd: 20250102,
            withdrawn_ymd: None,
            supersedes_report_id: None,
            year: 2005,
            month: 9,
            day: 24,
            county_fips: "48403".to_owned(),
            damage_cents: 500_000,
            linked_storm_ids: vec!["AL182005".to_owned(), "AL122005".to_owned()],
            canonical_payload: b"sabine-joint-loss".to_vec(),
            declared_kind: HazardSourceKind::NoaaStormEvents,
        },
        StormEventReportRow {
            report_id: "RPT-101-WITHDRAWN".to_owned(),
            alias_of: None,
            published_ymd: 20250201,
            withdrawn_ymd: Some(20250301),
            supersedes_report_id: None,
            year: 2005,
            month: 9,
            day: 24,
            county_fips: "22085".to_owned(),
            damage_cents: 250_000,
            linked_storm_ids: vec!["AL122005".to_owned()],
            canonical_payload: b"withdrawn-corr".to_vec(),
            declared_kind: HazardSourceKind::NoaaStormEvents,
        },
    ];
    let missing = vec![("48403".to_owned(), 20050918)];
    let usdm_rows = vec![UsdmWeeklyRow {
        county_fips: "48403".to_owned(),
        week_ymd: 20050920,
        year: 2005,
        category: Some(UsdmCategory::D3),
        restricted_note: Some("T3-RESTRICTED-CANARY-999".to_owned()),
    }];

    // Planted negative controls MUST refuse with exit 8!
    match mode {
        Mode::PlantedHoldoutLeak => {
            let mut leak = held_out;
            leak.storm_id = "AL992021-REENCODED".to_owned();
            tracks.push(leak);
            let res = run_hazard_intake(&HazardIntakeRequest {
                as_of_ymd: 20260201,
                block_span_years: 2,
                hurdat_pin: &hp,
                storm_events_pin: &sp,
                usdm_pin: Some(&up),
                tracks: &tracks,
                reports: &reports,
                missing_storm_county_weeks: &missing,
                usdm_rows: &usdm_rows,
                holdout: &holdout,
            });
            let ok_refused = res.as_ref().is_err_and(|e| e.code() == refusal::REF_218);
            write_ndjson(
                &ndjson_log,
                ts,
                &StepRow {
                    step: "planted_holdout_leak",
                    input_bytes: b"reencoded_holdout",
                    expected: "refuse:218",
                    observed: if ok_refused { "refuse:218" } else { "unexpected_accept" },
                    verdict: if ok_refused { "refused_as_expected" } else { "fail" },
                    exit_code: 8,
                    elapsed_ms: elapsed_ms(t0),
                },
            );
            return ExitCode::from(if ok_refused { 8 } else { 1 });
        }
        Mode::PlantedUsdmAsHurricane => {
            let mut bad = tracks[1].clone();
            bad.storm_id = "USDM-INJECTED".to_owned();
            bad.declared_kind = HazardSourceKind::UsdmWeeklyDrought;
            tracks.push(bad);
            let res = run_hazard_intake(&HazardIntakeRequest {
                as_of_ymd: 20260201,
                block_span_years: 2,
                hurdat_pin: &hp,
                storm_events_pin: &sp,
                usdm_pin: Some(&up),
                tracks: &tracks,
                reports: &reports,
                missing_storm_county_weeks: &missing,
                usdm_rows: &usdm_rows,
                holdout: &holdout,
            });
            let ok_refused = res.as_ref().is_err_and(|e| e.code() == refusal::REF_256);
            write_ndjson(
                &ndjson_log,
                ts,
                &StepRow {
                    step: "planted_usdm_as_hurricane",
                    input_bytes: b"usdm_as_hurricane",
                    expected: "refuse:256",
                    observed: if ok_refused { "refuse:256" } else { "unexpected_accept" },
                    verdict: if ok_refused { "refused_as_expected" } else { "fail" },
                    exit_code: 8,
                    elapsed_ms: elapsed_ms(t0),
                },
            );
            return ExitCode::from(if ok_refused { 8 } else { 1 });
        }
        Mode::PlantedFutureRelease => {
            let fut = mk_pin(HazardSourceKind::Hurdat2Track, 20260501, 20260201, true);
            let res = run_hazard_intake(&HazardIntakeRequest {
                as_of_ymd: 20260201,
                block_span_years: 2,
                hurdat_pin: &fut,
                storm_events_pin: &sp,
                usdm_pin: Some(&up),
                tracks: &tracks,
                reports: &reports,
                missing_storm_county_weeks: &missing,
                usdm_rows: &usdm_rows,
                holdout: &holdout,
            });
            let ok_refused = res.as_ref().is_err_and(|e| e.code() == refusal::REF_258);
            write_ndjson(
                &ndjson_log,
                ts,
                &StepRow {
                    step: "planted_future_release",
                    input_bytes: b"future_release_20260501",
                    expected: "refuse:258",
                    observed: if ok_refused { "refuse:258" } else { "unexpected_accept" },
                    verdict: if ok_refused { "refused_as_expected" } else { "fail" },
                    exit_code: 8,
                    elapsed_ms: elapsed_ms(t0),
                },
            );
            return ExitCode::from(if ok_refused { 8 } else { 1 });
        }
        Mode::PlantedSyntheticRealPromote => {
            let b = run_hazard_intake(&HazardIntakeRequest {
                as_of_ymd: 20260201,
                block_span_years: 2,
                hurdat_pin: &hp,
                storm_events_pin: &sp,
                usdm_pin: Some(&up),
                tracks: &tracks,
                reports: &reports,
                missing_storm_county_weeks: &missing,
                usdm_rows: &usdm_rows,
                holdout: &holdout,
            })
            .unwrap();
            let res = b.verify_promotion_permitted(PromotionScope::RealEventSet);
            let ok_refused = res.as_ref().is_err_and(|e| e.code() == refusal::REF_259);
            write_ndjson(
                &ndjson_log,
                ts,
                &StepRow {
                    step: "planted_synthetic_real_promote",
                    input_bytes: b"synthetic_to_real",
                    expected: "refuse:259",
                    observed: if ok_refused { "refuse:259" } else { "unexpected_accept" },
                    verdict: if ok_refused { "refused_as_expected" } else { "fail" },
                    exit_code: 8,
                    elapsed_ms: elapsed_ms(t0),
                },
            );
            return ExitCode::from(if ok_refused { 8 } else { 1 });
        }
        Mode::Fresh | Mode::Repeat => {}
    }

    // Step 1: Primary intake run (with unapproved T3 USDM held cleanly; storm-only succeeds).
    let b1 = run_hazard_intake(&HazardIntakeRequest {
        as_of_ymd: 20260201,
        block_span_years: 2,
        hurdat_pin: &hp,
        storm_events_pin: &sp,
        usdm_pin: Some(&up),
        tracks: &tracks,
        reports: &reports,
        missing_storm_county_weeks: &missing,
        usdm_rows: &usdm_rows,
        holdout: &holdout,
    })
    .unwrap();
    let s1_ok = b1.hurricane_marginal_prior.len() == 1
        && b1.deduped_retransmissions == 1
        && b1.many_to_many_links.len() == 2
        && b1.withdrawn_provenance.len() == 1
        && b1.missing_county_weeks.len() == 1
        && matches!(
            b1.usdm_status,
            UsdmCovariateStatus::Held {
                refusal_code: 264,
                storm_only_allowed: true,
                ..
            }
        );
    write_ndjson(
        &ndjson_log,
        ts,
        &StepRow {
            step: &format!("{}:quarantine_intake", mode.as_str()),
            input_bytes: b1.canonical_digest.to_hex().as_bytes(),
            expected: "prior=1,dedup=1,links=2,withdrawn=1,usdm=held:264",
            observed: if s1_ok {
                "prior=1,dedup=1,links=2,withdrawn=1,usdm=held:264"
            } else {
                "mismatch"
            },
            verdict: if s1_ok { "pass" } else { "fail" },
            exit_code: if s1_ok { 0 } else { 8 },
            elapsed_ms: elapsed_ms(t0),
        },
    );

    // Step 2: Shuffled input order invariance.
    let mut rev_tracks = tracks.clone();
    rev_tracks.reverse();
    let mut rev_reports = reports.clone();
    rev_reports.reverse();
    let b2 = run_hazard_intake(&HazardIntakeRequest {
        as_of_ymd: 20260201,
        block_span_years: 2,
        hurdat_pin: &hp,
        storm_events_pin: &sp,
        usdm_pin: Some(&up),
        tracks: &rev_tracks,
        reports: &rev_reports,
        missing_storm_county_weeks: &missing,
        usdm_rows: &usdm_rows,
        holdout: &holdout,
    })
    .unwrap();
    let s2_ok = b1.canonical_digest == b2.canonical_digest
        && b1.to_canonical_bytes() == b2.to_canonical_bytes();
    write_ndjson(
        &ndjson_log,
        ts,
        &StepRow {
            step: &format!("{}:order_invariance", mode.as_str()),
            input_bytes: b2.canonical_digest.to_hex().as_bytes(),
            expected: "canonical_digest_equal",
            observed: if s2_ok { "canonical_digest_equal" } else { "drift" },
            verdict: if s2_ok { "pass" } else { "fail" },
            exit_code: if s2_ok { 0 } else { 8 },
            elapsed_ms: elapsed_ms(t0),
        },
    );

    // Step 3: Write to isolated test root, independent reader verify, zero restricted canary leakage, zero real-set effect.
    let bundle_path = iso_exchange.join("hazard_bundle.p8.json");
    let bytes = b1.to_canonical_bytes();
    fs::write(&bundle_path, &bytes).unwrap();
    let reloaded = fs::read(&bundle_path).unwrap();
    let s3_ok = b1
        .verify_released_view(&reloaded, &["T3-RESTRICTED-CANARY-999"])
        .is_ok()
        && b1.verify_promotion_permitted(PromotionScope::IsolatedTestRoot).is_ok()
        && b1
            .verify_promotion_permitted(PromotionScope::RealEventSet)
            .is_err_and(|e| e.code() == refusal::REF_259)
        && dir_inventory(&real_guard) == real_before;
    write_ndjson(
        &ndjson_log,
        ts,
        &StepRow {
            step: &format!("{}:isolated_reader_and_zero_real_effect", mode.as_str()),
            input_bytes: &reloaded,
            expected: "reader_ok,canary_absent,real_refused:259,real_store_unchanged",
            observed: if s3_ok {
                "reader_ok,canary_absent,real_refused:259,real_store_unchanged"
            } else {
                "fail"
            },
            verdict: if s3_ok { "pass" } else { "fail" },
            exit_code: if s3_ok { 0 } else { 8 },
            elapsed_ms: elapsed_ms(t0),
        },
    );

    if !(s1_ok && s2_ok && s3_ok) {
        return ExitCode::from(8);
    }
    println!(
        "CANONICAL_DIGEST={}",
        b1.canonical_digest.to_hex()
    );
    ExitCode::SUCCESS
}
