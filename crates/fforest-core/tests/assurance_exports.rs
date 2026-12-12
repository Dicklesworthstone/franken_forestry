//! Cross-check the public S0 codec against published xtask records. Keep these
//! inputs out of the library test binary, which must also build in gate
//! rehearsals before the first export exists.

use fforest_core::assurance::{GateMeasurementRecord, parse_gates_toml};

const EXPORTED_RECORDS: &[(&str, &str, &[u8])] = &[
    (
        "GATE-CONTRACT-01",
        "366dff612319361dce1b57818468027834c633a755739abce39e9c013e17b709",
        include_bytes!(
            "../../../docs/delivery/gates/GATE-CONTRACT-01/366dff612319361dce1b57818468027834c633a755739abce39e9c013e17b709.json"
        ),
    ),
    (
        "GATE-LAYER-01",
        "fa18aa2eb1036be9f2a217978d60ddc1232ec6ca7f01a0eefccd36a5d67ff0f0",
        include_bytes!(
            "../../../docs/delivery/gates/GATE-LAYER-01/fa18aa2eb1036be9f2a217978d60ddc1232ec6ca7f01a0eefccd36a5d67ff0f0.json"
        ),
    ),
    (
        "GATE-LIFT-01",
        "a51c79401648998b1673c5cfd3f4ec79a45d8545ffcbf8c559d44ee547985e64",
        include_bytes!(
            "../../../docs/delivery/gates/GATE-LIFT-01/a51c79401648998b1673c5cfd3f4ec79a45d8545ffcbf8c559d44ee547985e64.json"
        ),
    ),
    (
        "GATE-REG-01",
        "8af2891883eeca279342d87e19f41a0f3e1db6b0e8b1262365400c87bbfb34df",
        include_bytes!(
            "../../../docs/delivery/gates/GATE-REG-01/8af2891883eeca279342d87e19f41a0f3e1db6b0e8b1262365400c87bbfb34df.json"
        ),
    ),
    (
        "GATE-SCOPE-01",
        "4e1fbb61195a6d0a6ec940eb3a167d2a6a0038853969d3fbb11533c27fd37acd",
        include_bytes!(
            "../../../docs/delivery/gates/GATE-SCOPE-01/4e1fbb61195a6d0a6ec940eb3a167d2a6a0038853969d3fbb11533c27fd37acd.json"
        ),
    ),
    (
        "GATE-SUB-02",
        "8cbaebb3a9db85c07839486d26fa27fe67318725713f3912879732a400f8d723",
        include_bytes!(
            "../../../docs/delivery/gates/GATE-SUB-02/8cbaebb3a9db85c07839486d26fa27fe67318725713f3912879732a400f8d723.json"
        ),
    ),
];

#[test]
fn record_golden_matches_xtask() {
    for &(gate_name, expected_id, raw) in EXPORTED_RECORDS {
        let rec = GateMeasurementRecord::from_p8(raw)
            .unwrap_or_else(|e| panic!("decode {gate_name} failed: {e}"));
        assert_eq!(rec.gate.as_str(), gate_name);
        let reencoded = rec.to_p8().expect("re-encode");
        assert_eq!(
            reencoded.as_slice(),
            raw,
            "{gate_name} byte-for-byte mismatch"
        );
        let id = rec.id().expect("id");
        assert_eq!(
            id.to_hex(),
            expected_id,
            "{gate_name} GateRecordId mismatch"
        );
        assert_eq!(GateMeasurementRecord::id_of_bytes(raw), id);
    }
}

#[test]
fn gate_definitions_match_xtask_exports() {
    let rows = parse_gates_toml(
        "registries/gates.toml",
        include_bytes!("../../../registries/gates.toml"),
    )
    .expect("registries/gates.toml parses cleanly");
    // Check exact definition digest match against exported xtask records whose row is unchanged.
    for &(gate_name, _, raw) in EXPORTED_RECORDS {
        let rec = GateMeasurementRecord::from_p8(raw).expect("decode");
        let row = rows
            .iter()
            .find(|r| r.id.as_str() == gate_name)
            .expect("row present");
        assert_eq!(
            row.definition_digest().expect("digest"),
            rec.definition,
            "S0 FMT-GATE-1 definition digest differs from xtask for {gate_name}"
        );
    }
}
