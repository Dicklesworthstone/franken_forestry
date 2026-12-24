#![cfg(feature = "t-layer")]
//! §10.9 `GATE-CAL-01` S1-linked integration harness (`BD-293`, layer T under `t-layer`,
//! `B3D-WP-08-82`, `B3D-WP-08-83`, `B3D-WP-08-84`, `B3D-WP-08-85`, `B3D-WP-08-94`).
//!
//! Links S1 `fforest-ledger::cas::CasStore` as a dev-dependency only (zero T -> S1 library edge),
//! freezes a v1 `FMT-CALPLAN-1` plan in real CAS, runs `cal01_tally`, `build_cal01_measure_doc`,
//! and `validate_cal01_measure_doc` over a 3 × 500 challenge campaign, verifies the seeded
//! `registries/gates.toml` row, and verifies `GATE-GYM-RESTORE-01` alias prohibition.

use fforest_core::assurance::Verdict;
use fforest_core::ids::{Digest32, FamilyDigest, GateId, LandbaseId, WorldId};
use fforest_core::refusal::{REF_218, REF_240, Refusal};
use fforest_core::units::Ratio;
use fforest_ledger::cas::CasStore;
use fforest_verify::forecast::cal::{
    CalCampaignKind, CalCampaignResult, CalChallenge, CalRunPlan, CalWorldRow,
    calibration_suite_digests,
};
use fforest_verify::gates::GateRegistry;
use fforest_verify::gates::cal_plan::{PlanCasStore, freeze, read_and_verify};
use fforest_verify::gates::cal01::{
    GATE_GYM_RESTORE_01_ID, build_cal01_measure_doc, canonical_cal01_gate_def,
    canonical_gym_restore_alias_def, check_recordable_gate, evaluate_cal01_handoff,
    validate_cal01_measure_doc, verify_cal01_seeded_row,
};
use fforest_verify::gates::live01::{Live01ScratchDir, read_repo_file, write_measure_doc_if_env};
use std::path::PathBuf;

struct LedgerCasAdapter(CasStore);

impl PlanCasStore for LedgerCasAdapter {
    fn put_bytes(&mut self, bytes: &[u8]) -> Result<Digest32, Refusal> {
        self.0
            .put_bytes(bytes)
            .map(|s| s.root)
            .map_err(|_| Refusal::at(REF_218, "gate_cal_01.cas_put").expect("218"))
    }
    fn get_bytes(&self, root: Digest32, limit: u64) -> Result<Vec<u8>, Refusal> {
        self.0
            .get(root, limit)
            .map_err(|_| Refusal::at(REF_218, "gate_cal_01.cas_get").expect("218"))
    }
}

fn world_id(i: u32) -> WorldId {
    let mut b = [0u8; 32];
    b[0..4].copy_from_slice(&i.to_le_bytes());
    b[4] = 0x93;
    WorldId(Digest32(b))
}

#[test]
fn gate_cal_01_end_to_end_cas_handoff() {
    let toml_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../registries/gates.toml");
    let toml_bytes = read_repo_file(&toml_path).expect("read gates.toml");
    verify_cal01_seeded_row(&toml_bytes).expect("seeded GATE-CAL-01 row");

    let scratch = Live01ScratchDir::new("gate_cal_01").expect("scratch");
    let mut cas = LedgerCasAdapter(CasStore::open(scratch.path()).expect("cas"));

    let lb = LandbaseId(Digest32([0x11; 32]));
    let fam = FamilyDigest(Digest32([0x22; 32]));
    let mem = Digest32([0x33; 32]);
    let plan = CalRunPlan::design_v1(lb, fam, mem, calibration_suite_digests(lb, fam, mem));
    let frozen = freeze(&mut cas, &plan).expect("freeze plan");
    let read_plan = read_and_verify(&cas, frozen.cas_root, frozen.digest).expect("verify");
    assert_eq!(read_plan.digest(), frozen.digest);

    // Build 3 x 500 campaign handoff and store in real CAS.
    let challenges = [
        CalChallenge::Mortality {
            hazard: Ratio::new(2, 1).expect("2/1"),
        },
        CalChallenge::HaulShock {
            cost: Ratio::new(5, 4).expect("5/4"),
        },
        CalChallenge::MillClosure,
    ];
    let s = [400u32, 410, 395];
    let foil = [320u32, 330, 300];
    let mut rows = Vec::with_capacity(1500);
    let mut wid = 0u32;
    for (ci, &ch) in challenges.iter().enumerate() {
        for i in 0..500u32 {
            let j = 13 + (i % 12);
            let mut st = Vec::with_capacity(24);
            let mut fl = Vec::with_capacity(24);
            for t in 0..24u32 {
                let is_j = t + 1 == j;
                st.push(if !is_j || i < s[ci] {
                    (5.0, 15.0, true)
                } else {
                    (11.0, 20.0, false)
                });
                fl.push(if !is_j || i < foil[ci] {
                    (5.0, 15.0, true)
                } else {
                    (11.0, 20.0, false)
                });
            }
            rows.push(CalWorldRow {
                world: world_id(wid),
                challenge: Some(ch),
                j: Some(j),
                stack: st,
                foil: fl,
                realized: vec![10.0; 24],
                pit: vec![0.5; 24],
                true_width: vec![10.0; 24],
                missing: vec![false; 24],
                first_alarm: vec![],
            });
            wid += 1;
        }
    }
    let camp = CalCampaignResult {
        plan: frozen.digest,
        kind: CalCampaignKind::Challenge,
        transcript: Digest32([0x55; 32]),
        rows,
        stated: vec![
            ("mortality_s".into(), 400),
            ("mortality_foil".into(), 320),
            ("haul_shock_s".into(), 410),
            ("haul_shock_foil".into(), 330),
            ("mill_closure_s".into(), 395),
            ("mill_closure_foil".into(), 300),
        ],
    };
    let camp_root = cas
        .put_bytes(&camp.p8_bytes().expect("camp p8"))
        .expect("put camp");
    let reloaded = CalCampaignResult::decode(
        &cas.get_bytes(camp_root, 64 * 1024 * 1024)
            .expect("get camp"),
    )
    .expect("decode camp");

    let (p, res) =
        evaluate_cal01_handoff(&read_plan.p8_bytes(), frozen.digest, Some(&reloaded))
            .expect("evaluate");
    assert_eq!(res.verdict, Verdict::Pass);
    assert_eq!(res.realized_worlds, 1500);

    let doc = build_cal01_measure_doc(&p, &res, &["Cargo.lock".into()], "41.8", &[]);
    validate_cal01_measure_doc(&doc).expect("valid measure doc");
    let _ = write_measure_doc_if_env(&doc).expect("optional env write");

    // Alias GATE-GYM-RESTORE-01 has no run.
    let reg = GateRegistry::from_rows(vec![
        canonical_cal01_gate_def(),
        canonical_gym_restore_alias_def(),
    ])
    .expect("reg");
    let alias_id = GateId::new(GATE_GYM_RESTORE_01_ID).expect("alias");
    assert_eq!(check_recordable_gate(&reg, &alias_id).unwrap_err().code(), REF_240);
}
