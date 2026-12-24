//! `BD-560` ingest-side E2E probe exercising `fforest-ingest::fia_roster` freeze,
//! mirror-role promotion into `exchange/FMT-SNAP-1/<id>/`, planted negative controls
//! (wrong state `258`, wrong rotation `258`, empty roster `Pending`, agent promote `330`),
//! and first-publication outcome snapshot emission (`<frame>/outcome/<Y>`).

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use fforest_core::data_contract::{FiaRotationPin, LicenceTier};
use fforest_core::ids::{
    Digest32, PersonId, Principal, ReleaseId, RoleId, SessionId, Sha256, SourceId, Url,
    WitnessDigest,
};
use fforest_core::refusal::{REF_258, REF_330};
use fforest_core::sha256::sha256;
use fforest_core::snapshot::{DocRef, Snapshot};
use fforest_core::time::{CivilDate, ForestTime, TimeBounds, TimeEvidence, TimeSource, VintageRef};
use fforest_ingest::fia_roster::{
    FreezeOutcome, FreezeRequest, MIRROR_ROLE, MatchRequest, PendingReason, SlotSecret,
    WitnessedRotationPin, freeze_roster, match_first_publication, promote_snapshot_bundle,
};
use fforest_ingest::mirror::cas::IngestCasStore;
use fforest_ingest::sources::SqlValue;
use fforest_ingest::sources::fiadb::{FiadbPin, SnapshotDatabase};

fn ts(year: i32, month: u8, day: u8) -> ForestTime {
    ForestTime::from_civil(CivilDate::new(year, month, day).expect("valid date"), 0)
        .expect("valid ForestTime")
}

fn mirror_principal() -> Principal {
    Principal::Human {
        person: PersonId::new("mirror-op").expect("person"),
        role: RoleId::new(MIRROR_ROLE).expect("role"),
    }
}

fn frame_pin() -> FiadbPin {
    FiadbPin {
        source_id: "usfs.fia.ga".into(),
        snapshot_sha256: Some(Sha256([0x11; 32])),
        modified_date: Some("2024-12-01".into()),
        volume_edition: Some("fia-nsvb-2023".into()),
    }
}

fn frame_snapshot(release: &str, pub_date: ForestTime) -> Snapshot {
    let source = SourceId::new("usfs.fia.ga").expect("source");
    let vintage = VintageRef {
        source: source.clone(),
        tag: "2024-12-01".into(),
    };
    let pub_bounds = TimeBounds::new(
        pub_date,
        pub_date,
        TimeEvidence {
            source: TimeSource::Publisher,
            receipt: None,
        },
    )
    .expect("bounds");
    Snapshot::new(
        source,
        vintage,
        ReleaseId::new(release).expect("release"),
        pub_bounds,
        Sha256([0x11; 32]),
        ts(2024, 12, 2),
        Sha256([0x99; 32]),
        mirror_principal(),
    )
    .expect("frame snapshot")
}

fn rotation_pin(
    frame: &Snapshot,
    statecd: u8,
    target_y: u16,
    prev: (u16, u8, u8),
    target: (u8, u8),
) -> (WitnessedRotationPin, Vec<u8>, Vec<u8>) {
    let pin = FiaRotationPin {
        statecd,
        target_y,
        prev,
        target,
        field_day_lo: ts(2025, 1, 1),
        frame: frame.id(),
        evidence: vec![DocRef::ReferenceOnly {
            sha256: Sha256([0x33; 32]),
            locator: Url::parse("https://apps.fs.usda.gov/fia/datamart/ga-2025.pdf").expect("url"),
            licence: LicenceTier::T1PublicDomain,
        }],
    };
    let pin_p8 = pin.p8_bytes();
    let unwitnessed = Snapshot::new(
        frame.source().clone(),
        frame.vintage().clone(),
        ReleaseId::new(format!("{}/rotation/{target_y}", frame.release().as_str()))
            .expect("rotation release"),
        frame.published(),
        sha256(&pin_p8),
        ts(2024, 12, 15),
        frame.terms_sha256(),
        mirror_principal(),
    )
    .expect("rotation snapshot");
    let unwitnessed_p8 = unwitnessed.p8_bytes();
    let witnessed = unwitnessed.with_witness(WitnessDigest(Digest32([0x77; 32])));
    (
        WitnessedRotationPin {
            snapshot: witnessed,
            pin,
            ambiguous_evidence: false,
        },
        unwitnessed_p8,
        pin_p8,
    )
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 2 {
        eprintln!("usage: fia_roster_probe <step> <workdir>");
        return ExitCode::from(2);
    }
    let step = args[0].as_str();
    let workdir = PathBuf::from(&args[1]);
    let cas = IngestCasStore::new(workdir.join("ingest_cas"));
    let exchange = workdir.join("exchange");
    let raw = include_bytes!("../tests/fixtures/fia_roster/plot_fixture.json");
    let db = SnapshotDatabase::from_p8_bytes(raw).expect("decode fixture");
    let frame = frame_snapshot("ga-2024-12-01", ts(2024, 12, 1));
    let (rot, rot_snap_p8, rot_payload_p8) =
        rotation_pin(&frame, 13, 2025, (2020, 10, 1), (11, 1));
    let secret = SlotSecret::new([0x5a; 32]);

    match step {
        "freeze" => {
            let FreezeOutcome::Frozen(staged) = freeze_roster(
                &FreezeRequest {
                    frame_pin: &frame_pin(),
                    frame_snapshot: &frame,
                    frame_statecd: 13,
                    reader: &db,
                    rotation: Some(&rot),
                    freeze_time: ts(2024, 12, 20),
                    mirror: mirror_principal(),
                    secret: &secret,
                },
                &cas,
            )
            .expect("freeze")
            else {
                eprintln!("unexpected Pending");
                return ExitCode::from(1);
            };
            fs::create_dir_all(workdir.join("staged")).expect("mkdir staged");
            fs::write(workdir.join("staged/roster_snap.json"), &staged.snapshot_p8)
                .expect("write roster snap");
            fs::write(workdir.join("staged/roster_payload.bin"), &staged.payload_p8)
                .expect("write roster payload");
            fs::write(workdir.join("staged/rotation_snap.json"), &rot_snap_p8)
                .expect("write rot snap");
            fs::write(workdir.join("staged/rotation_payload.bin"), &rot_payload_p8)
                .expect("write rot payload");
            println!(
                "{{\"snapshot_id\":\"{}\",\"cas_root\":\"{}\",\"row_count\":{},\"qualifies\":{}}}",
                staged.snapshot_id.0.to_hex(),
                staged.cas_root.to_hex(),
                staged.row_count,
                staged.qualifies_for_gate
            );
            ExitCode::SUCCESS
        }
        "promote" => {
            let roster_snap =
                fs::read(workdir.join("staged/roster_snap.json")).expect("read roster snap");
            let roster_payload =
                fs::read(workdir.join("staged/roster_payload.bin")).expect("read roster payload");
            let rot_snap =
                fs::read(workdir.join("staged/rotation_snap.json")).expect("read rot snap");
            let rot_payload =
                fs::read(workdir.join("staged/rotation_payload.bin")).expect("read rot payload");

            // Planted agent promote must refuse 330/7.
            let agent = Principal::Agent {
                program: "bot".into(),
                model: "test".into(),
                version: "1.0.0".into(),
                session: SessionId::new("sess-1").expect("sess"),
            };
            let agent_err =
                promote_snapshot_bundle(&exchange, &agent, &roster_snap, &roster_payload)
                    .unwrap_err();
            assert_eq!(agent_err.code(), REF_330);
            assert_eq!(agent_err.exit().0, 7);

            let p_roster = promote_snapshot_bundle(
                &exchange,
                &mirror_principal(),
                &roster_snap,
                &roster_payload,
            )
            .expect("promote roster");
            let p_rot = promote_snapshot_bundle(
                &exchange,
                &mirror_principal(),
                &rot_snap,
                &rot_payload,
            )
            .expect("promote rotation");
            println!(
                "{{\"roster_id\":\"{}\",\"rotation_id\":\"{}\",\"agent_refused\":330}}",
                p_roster.snapshot_id.0.to_hex(),
                p_rot.snapshot_id.0.to_hex()
            );
            ExitCode::SUCCESS
        }
        "planted_negatives" => {
            let neg_cas = IngestCasStore::new(workdir.join("neg_cas"));
            let (wrong_state, _, _) = rotation_pin(&frame, 1, 2025, (2020, 9, 1), (10, 1));
            let err_state = freeze_roster(
                &FreezeRequest {
                    frame_pin: &frame_pin(),
                    frame_snapshot: &frame,
                    frame_statecd: 13,
                    reader: &db,
                    rotation: Some(&wrong_state),
                    freeze_time: ts(2024, 12, 20),
                    mirror: mirror_principal(),
                    secret: &secret,
                },
                &neg_cas,
            )
            .unwrap_err();
            assert_eq!(err_state.code(), REF_258);
            assert_eq!(err_state.exit().0, 6);

            let (wrong_rot, _, _) = rotation_pin(&frame, 13, 2025, (2019, 10, 1), (11, 1));
            let err_rot = freeze_roster(
                &FreezeRequest {
                    frame_pin: &frame_pin(),
                    frame_snapshot: &frame,
                    frame_statecd: 13,
                    reader: &db,
                    rotation: Some(&wrong_rot),
                    freeze_time: ts(2024, 12, 20),
                    mirror: mirror_principal(),
                    secret: &secret,
                },
                &neg_cas,
            )
            .unwrap_err();
            assert_eq!(err_rot.code(), REF_258);
            assert_eq!(err_rot.exit().0, 6);

            let mut empty_db = SnapshotDatabase::new();
            empty_db.insert_table(
                "PLOT",
                vec![
                    "CN",
                    "STATECD",
                    "INVYR",
                    "CYCLE",
                    "SUBCYCLE",
                    "PLOT_STATUS_CD",
                    "PREV_PLT_CN",
                ],
                vec![
                    vec![
                        SqlValue::Text("13000900001".into()),
                        SqlValue::Integer(13),
                        SqlValue::Integer(2020),
                        SqlValue::Integer(10),
                        SqlValue::Integer(1),
                        SqlValue::Integer(2),
                        SqlValue::Null,
                    ],
                    vec![
                        SqlValue::Text("13000900002".into()),
                        SqlValue::Integer(13),
                        SqlValue::Integer(2024),
                        SqlValue::Integer(10),
                        SqlValue::Integer(5),
                        SqlValue::Integer(2),
                        SqlValue::Null,
                    ],
                ],
            );
            let out_empty = freeze_roster(
                &FreezeRequest {
                    frame_pin: &frame_pin(),
                    frame_snapshot: &frame,
                    frame_statecd: 13,
                    reader: &empty_db,
                    rotation: Some(&rot),
                    freeze_time: ts(2024, 12, 20),
                    mirror: mirror_principal(),
                    secret: &secret,
                },
                &neg_cas,
            )
            .expect("empty pending");
            assert_eq!(
                out_empty,
                FreezeOutcome::Pending {
                    reason: PendingReason::EmptyRoster
                }
            );
            println!(
                "{{\"wrong_state\":258,\"wrong_rotation\":258,\"empty_roster\":\"Pending\"}}"
            );
            ExitCode::SUCCESS
        }
        "publish_outcomes" => {
            let roster_payload =
                fs::read(workdir.join("staged/roster_payload.bin")).expect("read roster payload");
            let mut target_db = SnapshotDatabase::new();
            target_db.insert_table(
                "PLOT",
                vec![
                    "CN",
                    "STATECD",
                    "INVYR",
                    "CYCLE",
                    "SUBCYCLE",
                    "PLOT_STATUS_CD",
                    "PREV_PLT_CN",
                    "MEASYEAR",
                    "MEASMON",
                    "MEASDAY",
                ],
                vec![
                    vec![
                        SqlValue::Text("13000200042".into()),
                        SqlValue::Integer(13),
                        SqlValue::Integer(2025),
                        SqlValue::Integer(11),
                        SqlValue::Integer(1),
                        SqlValue::Integer(1),
                        SqlValue::Text("13000100042".into()),
                        SqlValue::Integer(2025),
                        SqlValue::Integer(5),
                        SqlValue::Integer(10),
                    ],
                    vec![
                        SqlValue::Text("13000200043A".into()),
                        SqlValue::Integer(13),
                        SqlValue::Integer(2025),
                        SqlValue::Integer(11),
                        SqlValue::Integer(1),
                        SqlValue::Integer(1),
                        SqlValue::Text("13000100043".into()),
                        SqlValue::Integer(2025),
                        SqlValue::Integer(6),
                        SqlValue::Integer(1),
                    ],
                    vec![
                        SqlValue::Text("13000200043B".into()),
                        SqlValue::Integer(13),
                        SqlValue::Integer(2025),
                        SqlValue::Integer(11),
                        SqlValue::Integer(1),
                        SqlValue::Integer(1),
                        SqlValue::Text("13000100043".into()),
                        SqlValue::Integer(2025),
                        SqlValue::Integer(6),
                        SqlValue::Integer(2),
                    ],
                    vec![
                        SqlValue::Text("13000200046".into()),
                        SqlValue::Integer(13),
                        SqlValue::Integer(2025),
                        SqlValue::Integer(11),
                        SqlValue::Integer(1),
                        SqlValue::Integer(2),
                        SqlValue::Text("13000100046".into()),
                        SqlValue::Integer(2025),
                        SqlValue::Integer(7),
                        SqlValue::Null,
                    ],
                ],
            );
            let target_frame = frame_snapshot("ga-2026-02-01", ts(2026, 2, 1));
            let outcomes = match_first_publication(
                &MatchRequest {
                    target_pin: &frame_pin(),
                    target_frame_snapshot: &target_frame,
                    target_reader: &target_db,
                    rotation: &rot,
                    frozen_roster_p8: &roster_payload,
                    match_time: ts(2026, 2, 2),
                    mirror: mirror_principal(),
                    secret: &secret,
                },
                &cas,
            )
            .expect("match outcomes");
            let p_out = promote_snapshot_bundle(
                &exchange,
                &mirror_principal(),
                &outcomes.snapshot_p8,
                &outcomes.payload_p8,
            )
            .expect("promote outcomes");
            println!(
                "{{\"outcome_id\":\"{}\",\"release\":\"{}\",\"row_count\":{}}}",
                p_out.snapshot_id.0.to_hex(),
                outcomes.snapshot.release().as_str(),
                outcomes.row_count
            );
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("unknown step: {other}");
            ExitCode::from(2)
        }
    }
}
