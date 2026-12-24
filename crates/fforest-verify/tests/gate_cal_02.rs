#![cfg(feature = "t-layer")]
//! §10.9 `GATE-CAL-02` S1-linked integration harness (`BD-294`, layer T under `t-layer`,
//! `B3D-WP-08-82`, `B3D-WP-08-83`, `B3D-WP-08-84`, `B3D-WP-08-85`, `B3D-WP-08-94`,
//! `B3D-WP-07b-102`).
//!
//! Links S1 `fforest-ledger::cas::CasStore` as a dev-dependency only (zero T -> S1 library edge),
//! freezes a v1 `FMT-CALPLAN-1` plan and retains a 2,000 × 24 null `CalCampaignResult` in real
//! CAS for downstream `BD-295` (`KILL-CAL-1`), verifies `cal02_tally` + `build_cal02_measure_doc`,
//! verifies the seeded `registries/gates.toml` row, and checks `GATE-GYM-NULL-01` alias prohibition.

use fforest_core::assurance::Verdict;
use fforest_core::ids::{Digest32, FamilyDigest, GateId, LandbaseId, WorldId};
use fforest_core::refusal::{REF_218, REF_240, Refusal};
use fforest_ledger::cas::CasStore;
use fforest_verify::forecast::cal::{
    CalCampaignKind, CalCampaignResult, CalRunPlan, CalWorldRow, calibration_suite_digests,
};
use fforest_verify::gates::GateRegistry;
use fforest_verify::gates::cal_plan::{PlanCasStore, freeze};
use fforest_verify::gates::cal02::{
    GATE_GYM_NULL_01_ID, build_cal02_measure_doc, canonical_cal02_gate_def,
    canonical_gym_null_alias_def, check_cal02_recordable, evaluate_cal02_handoff,
    read_retained_null_streams, retain_null_streams, validate_cal02_measure_doc,
    verify_cal02_seeded_row,
};
use fforest_verify::gates::live01::{Live01ScratchDir, read_repo_file, write_measure_doc_if_env};
use std::path::PathBuf;

struct LedgerCasAdapter(CasStore);

impl PlanCasStore for LedgerCasAdapter {
    fn put_bytes(&mut self, bytes: &[u8]) -> Result<Digest32, Refusal> {
        self.0
            .put_bytes(bytes)
            .map(|s| s.root)
            .map_err(|_| Refusal::at(REF_218, "gate_cal_02.cas_put").expect("218"))
    }
    fn get_bytes(&self, root: Digest32, limit: u64) -> Result<Vec<u8>, Refusal> {
        self.0
            .get(root, limit)
            .map_err(|_| Refusal::at(REF_218, "gate_cal_02.cas_get").expect("218"))
    }
}

fn world_id(i: u32) -> WorldId {
    let mut b = [0u8; 32];
    b[0..4].copy_from_slice(&i.to_le_bytes());
    b[4] = 0x94;
    WorldId(Digest32(b))
}

#[test]
fn gate_cal_02_end_to_end_cas_retention_and_tally() {
    let toml_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../registries/gates.toml");
    let toml_bytes = read_repo_file(&toml_path).expect("read gates.toml");
    verify_cal02_seeded_row(&toml_bytes).expect("seeded GATE-CAL-02 row");

    let scratch = Live01ScratchDir::new("gate_cal_02").expect("scratch");
    let mut cas = LedgerCasAdapter(CasStore::open(scratch.path()).expect("cas"));

    let lb = LandbaseId(Digest32([0x11; 32]));
    let fam = FamilyDigest(Digest32([0x22; 32]));
    let mem = Digest32([0x33; 32]);
    let plan = CalRunPlan::design_v1(lb, fam, mem, calibration_suite_digests(lb, fam, mem));
    let frozen = freeze(&mut cas, &plan).expect("freeze plan");

    let mut rows = Vec::with_capacity(2000);
    for i in 0..2000u32 {
        let shift = i < 83;
        rows.push(CalWorldRow {
            world: world_id(i),
            challenge: None,
            j: None,
            stack: vec![(4.75, 15.25, true); 48], // width 10.5 / 10.0 -> L = 0.05 < 0.10
            foil: vec![],
            realized: vec![10.0; 48],
            pit: vec![if shift { 0.99 } else { 0.5 }; 48],
            true_width: vec![10.0; 48],
            missing: vec![false; 48],
            first_alarm: vec![],
        });
    }
    let camp = CalCampaignResult {
        plan: frozen.digest,
        kind: CalCampaignKind::Null,
        transcript: Digest32([0x66; 32]),
        rows,
        stated: vec![("alarmed".into(), 83), ("worlds".into(), 2000)],
    };

    // Retain null streams in real CAS for BD-295 and read back verified.
    let (cas_root, result_digest) = retain_null_streams(&mut cas, &camp).expect("retain");
    let read_back = read_retained_null_streams(&cas, cas_root, result_digest).expect("read back");
    assert_eq!(read_back.rows.len(), 2000);

    let (p, res) =
        evaluate_cal02_handoff(&plan.p8_bytes(), frozen.digest, Some(&read_back), 1)
            .expect("eval");
    assert_eq!(res.verdict, Verdict::Pass);
    assert_eq!(res.alarmed_worlds, 83);
    assert_eq!(format!("{:.5}", res.cp_upper_95), "0.04960");

    let doc = build_cal02_measure_doc(&p, &res, &["Cargo.lock".into()], "41.8", &[]);
    validate_cal02_measure_doc(&doc).expect("valid measure doc");
    let _ = write_measure_doc_if_env(&doc).expect("optional env write");

    // Alias GATE-GYM-NULL-01 has no run.
    let reg = GateRegistry::from_rows(vec![
        canonical_cal02_gate_def(),
        canonical_gym_null_alias_def(),
    ])
    .expect("reg");
    let alias_id = GateId::new(GATE_GYM_NULL_01_ID).expect("alias");
    assert_eq!(check_cal02_recordable(&reg, &alias_id).unwrap_err().code(), REF_240);
}
