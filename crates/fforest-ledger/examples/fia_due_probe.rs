//! `BD-560` S1 main-side E2E probe (`fia_due_probe`):
//! imports promoted `exchange/FMT-SNAP-1/<id>/` bundles via BD-880, registers candidate
//! `Bernoulli { p }` + reference `p = 1/2` in one atomic `CELL-FCST` transaction under one
//! verified `GitReceive` witness, exercises planted late-witness `222/3` and outside-roster
//! `110/2`, and runs strict first-publication matching to `Resolution { kind: First }`.

use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use fforest_claim::claim::support::{SpatialSupport, Support, TemporalSupport};
use fforest_core::data_contract::{Cadence, OutcomeVintageRule, ResolverSourceSpec, decode_fia_roster};
use fforest_core::ids::{
    Digest32, InputManifestDigest, InstitutionId, MethodEditionId, PersonId, Principal, RegionId,
    ResolverId, RoleId, SeriesId, SnapshotId,
};
use fforest_core::time::{
    CivilDate, Days, ForestTime, PeriodId, TimeBounds, TimeEvidence, TimeSource,
};
use fforest_core::units::{BasisSet, MeasurandId, QuantityKind, Ratio};
use fforest_ledger::forecast_registry::FcstRegistry;
use fforest_ledger::forecast_registry::fia_due::{
    CandidateSpec, MatchFiaOutcomesRequest, RegisterFiaDueRequest, match_fia_outcomes,
    register_fia_due,
};
use fforest_ledger::forecast_registry::snapshot_import::{
    LocalGitReceiveSubmitter, MIRROR_ROLE, StagedSnapshotBundle, import_snapshot,
};
use fforest_ledger::ledger::store::{StorageModel, StoreOptions};
use fforest_ledger::witness::{WitnessKeyRow, WitnessKeys, synthetic_keypair};
use fforest_verify::forecast::public_real_world;

const WITNESS_SEED: [u8; 32] = [0x31; 32];

fn writable_options() -> StoreOptions {
    #[cfg(target_os = "macos")]
    let storage_model = StorageModel::RecordedApfsDarwinAarch64 {
        evidence: Digest32([0xA5; 32]),
    };
    #[cfg(not(target_os = "macos"))]
    let storage_model = StorageModel::RecordedExt4LinuxX86_64 {
        evidence: Digest32([0xE4; 32]),
    };
    StoreOptions {
        storage_model,
        ..StoreOptions::default()
    }
}

fn ts(year: i32, month: u8, day: u8) -> ForestTime {
    ForestTime::from_civil(CivilDate::new(year, month, day).expect("date"), 0).expect("ts")
}

fn open_registry(workdir: &Path) -> (FcstRegistry, LocalGitReceiveSubmitter) {
    let ledger_dir = workdir.join("main_ledger");
    std::fs::create_dir_all(&ledger_dir).expect("mkdir main_ledger");
    let mut reg = FcstRegistry::open(&ledger_dir, public_real_world(), writable_options())
        .expect("open reg");
    reg.register_resolver(ResolverSourceSpec {
        source_key: "usfs.fia.ga".into(),
        stream_id: "usfs.fia.ga.plot_status".into(),
        region_domain: "us-ga".into(),
        cluster_unit: "plot".into(),
        unit_basis: "status_code".into(),
        outcome_vintage_rule: OutcomeVintageRule::FirstPublicationHashed,
        expected_lag_days: (200, 450),
        cadence: Cadence::Annual,
        prior_rho: None,
    })
    .expect("register resolver");
    let (pub_key, key_id) = synthetic_keypair(&WITNESS_SEED);
    let keys = WitnessKeys::from_rows(vec![WitnessKeyRow {
        remote: "origin".into(),
        ed25519_pub: pub_key,
        key_id,
        added_by: Principal::Human {
            person: PersonId::new("mirror-op").expect("person"),
            role: RoleId::new(MIRROR_ROLE).expect("role"),
        },
    }])
    .expect("witness keys");
    reg.set_witness_config("origin", keys);
    reg.admit_ledger_clock(
        TimeBounds::new(
            ts(2024, 12, 20),
            ts(2024, 12, 20),
            TimeEvidence {
                source: TimeSource::Witness,
                receipt: Some(Digest32([0x88; 32])),
            },
        )
        .expect("tb"),
    )
    .expect("admit clock");
    let submitter = LocalGitReceiveSubmitter {
        seed: WITNESS_SEED,
        commit_id: "a".repeat(40),
        refname: "refs/heads/main".into(),
        received: ts(2024, 12, 20),
    };
    (reg, submitter)
}

fn candidate_spec() -> CandidateSpec {
    let estimand = MeasurandId::new(
        QuantityKind::Count,
        MethodEditionId::new("fia-plot-status-v1").expect("method"),
        BasisSet::new(),
    )
    .expect("measurand");
    CandidateSpec {
        author: Principal::Human {
            person: PersonId::new("growth-modeler").expect("person"),
            role: RoleId::new("forecaster").expect("role"),
        },
        procedure: Digest32([0x41; 32]),
        info_set: InputManifestDigest(Digest32([0x42; 32])),
        estimand,
        resolver: ResolverId::new("usfs.fia.ga.plot_status").expect("resolver"),
        support: Support {
            landbase: None,
            space: SpatialSupport::Region(RegionId::new("us-ga").expect("region")),
            time: TemporalSupport::Period(PeriodId::year(2025)),
            cluster: None,
        },
        region: RegionId::new("us-ga").expect("region"),
        horizon: Days(365),
        reference_author: Principal::Reference {
            institution: InstitutionId::new("usfs").expect("inst"),
            series: SeriesId::new("fia-half-ref").expect("series"),
        },
        reference_procedure: Digest32([0x40; 32]),
    }
}

fn parse_snap_id(hex: &str) -> SnapshotId {
    SnapshotId(Digest32::from_hex_full(hex).expect("64-hex SnapshotId"))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() < 4 {
        eprintln!("usage: fia_due_probe <step> <workdir> <roster_id> <rotation_id> [outcome_id]");
        return ExitCode::from(2);
    }
    let step = args[0].as_str();
    let workdir = PathBuf::from(&args[1]);
    let roster_id = parse_snap_id(&args[2]);
    let rot_id = parse_snap_id(&args[3]);
    let exchange_root = workdir.join("exchange/FMT-SNAP-1");
    let (mut reg, submitter) = open_registry(&workdir);

    match step {
        "import" => {
            let roster_bundle = StagedSnapshotBundle::load_promoted_dir(
                &exchange_root.join(roster_id.0.to_hex()),
            )
            .expect("load roster bundle");
            let head = reg.expected_head().expect("head");
            let r_out = import_snapshot(&mut reg, &roster_bundle, roster_id, head, &submitter)
                .expect("import roster");
            let rot_bundle =
                StagedSnapshotBundle::load_promoted_dir(&exchange_root.join(rot_id.0.to_hex()))
                    .expect("load rot bundle");
            let head = reg.expected_head().expect("head");
            let p_out = import_snapshot(&mut reg, &rot_bundle, rot_id, head, &submitter)
                .expect("import rotation");
            println!(
                "{{\"roster_id\":\"{}\",\"rotation_id\":\"{}\",\"witnessed\":{}}}",
                r_out.snapshot.0.to_hex(),
                p_out.snapshot.0.to_hex(),
                r_out.witness.is_some() && p_out.witness.is_some()
            );
            ExitCode::SUCCESS
        }
        "register" => {
            let roster_bundle = StagedSnapshotBundle::load_promoted_dir(
                &exchange_root.join(roster_id.0.to_hex()),
            )
            .expect("load roster");
            let slots = decode_fia_roster(&roster_bundle.publisher_blob).expect("decode roster");
            let slots_p: Vec<(Digest32, Ratio)> = slots
                .iter()
                .enumerate()
                .map(|(i, s)| (s.slot, Ratio::new(6 + i as i64, 10).expect("ratio")))
                .collect();
            let cand = candidate_spec();
            let head = reg.expected_head().expect("head");
            let receipt = register_fia_due(
                &mut reg,
                &RegisterFiaDueRequest {
                    roster: roster_id,
                    rotation: rot_id,
                    candidate: &cand,
                    known_publication_lo: None,
                    witness: Some(&submitter),
                },
                &slots_p,
                head,
            )
            .expect("register");
            let bytes = receipt.p8_bytes().expect("p8");
            println!("{}", String::from_utf8(bytes).expect("utf8"));
            ExitCode::SUCCESS
        }
        "planted_late_witness" => {
            let roster_bundle = StagedSnapshotBundle::load_promoted_dir(
                &exchange_root.join(roster_id.0.to_hex()),
            )
            .expect("load roster");
            let slots = decode_fia_roster(&roster_bundle.publisher_blob).expect("decode roster");
            let cand = candidate_spec();
            let head = reg.expected_head().expect("head");
            let outside_err = register_fia_due(
                &mut reg,
                &RegisterFiaDueRequest {
                    roster: roster_id,
                    rotation: rot_id,
                    candidate: &cand,
                    known_publication_lo: None,
                    witness: Some(&submitter),
                },
                &[(Digest32([0xee; 32]), Ratio::new(7, 10).expect("ratio"))],
                head,
            )
            .unwrap_err();
            let mut late_sub = submitter;
            late_sub.received = ts(2025, 1, 1);
            let late_err = register_fia_due(
                &mut reg,
                &RegisterFiaDueRequest {
                    roster: roster_id,
                    rotation: rot_id,
                    candidate: &cand,
                    known_publication_lo: None,
                    witness: Some(&late_sub),
                },
                &[(slots[0].slot, Ratio::new(7, 10).expect("ratio"))],
                head,
            )
            .unwrap_err();
            println!(
                "{{\"late_witness_code\":{},\"late_witness_exit\":{},\"outside_roster_code\":{},\"outside_roster_exit\":{}}}",
                late_err.code().0,
                late_err.exit().0,
                outside_err.code().0,
                outside_err.exit().0
            );
            ExitCode::SUCCESS
        }
        "match" => {
            let outcome_id = parse_snap_id(&args[4]);
            let outcome_bundle = StagedSnapshotBundle::load_promoted_dir(
                &exchange_root.join(outcome_id.0.to_hex()),
            )
            .expect("load outcome bundle");
            let head = reg.expected_head().expect("head");
            let _ = import_snapshot(&mut reg, &outcome_bundle, outcome_id, head, &submitter)
                .expect("import outcome");
            let cand = candidate_spec();
            let head = reg.expected_head().expect("head");
            let report = match_fia_outcomes(
                &mut reg,
                &MatchFiaOutcomesRequest {
                    roster_id,
                    rotation_id: rot_id,
                    outcome_snapshot_id: outcome_id,
                    witness_at_hi: ts(2024, 12, 20),
                    estimand: &cand.estimand,
                    support: &cand.support,
                },
                head,
            )
            .expect("match");
            let kind = if report
                .resolved
                .iter()
                .all(|r| matches!(r.kind, fforest_verify::forecast::ResolutionKind::First))
            {
                "First"
            } else {
                "Other"
            };
            println!(
                "{{\"resolved\":{},\"unresolved\":{},\"kind\":\"{kind}\"}}",
                report.resolved.len(),
                report.unresolved_slots.len()
            );
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("unknown step: {other}");
            ExitCode::from(2)
        }
    }
}
