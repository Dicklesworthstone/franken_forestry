//! Real public-API checks for BD-037; no filesystem or clock input is used by
//! the temporal, snapshot or document kernels themselves.
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{Anchor, Digest32, LedgerCell, SourceId, WitnessDigest};
use fforest_core::sha256::sha256;
use fforest_core::snapshot::{DocRef, Snapshot};
use fforest_core::time::{
    ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeInterval, TimeSource,
    VintageRef, as_of_decision, as_published, for_period, require_available_by,
};
use fforest_core::units::Interval;
use std::io::Read;

fn at(micros: i64) -> ForestTime {
    ForestTime::from_micros(micros)
}
fn stamp(cell: u16, seq: u64, available_hi: i64, tag: &str) -> TemporalStamp {
    let time = |lo, hi| {
        TimeBounds::new(
            at(lo),
            at(hi),
            TimeEvidence {
                source: TimeSource::Publisher,
                receipt: None,
            },
        )
        .unwrap()
    };
    TemporalStamp {
        valid: Interval::new(at(0), at(10)).unwrap(),
        collected: Some(at(-1)),
        available: time(0, available_hi),
        recorded: RecordRef {
            cell: LedgerCell::new(cell).unwrap(),
            seq,
            at: time(-100, -100),
        },
        vintage: Some(VintageRef {
            source: SourceId::new("fia").unwrap(),
            tag: tag.into(),
        }),
    }
}

const ALL_STEPS: [&str; 9] = [
    "as_of_no_leak_fixture",
    "lookahead_refuses_108",
    "as_published_one_vintage",
    "absent_cell_excluded",
    "for_period_boundaries",
    "snapshot_id_golden",
    "snapshot_witness_invariant",
    "docref_golden_stored",
    "docref_golden_reference_only",
];

fn run_step(step: &str, request_value: Value) -> bool {
    let records = [
        stamp(1, 1, 10, "v1"),
        stamp(1, 2, 11, "v2"),
        stamp(2, 1, 1, "v2"),
        stamp(1, 3, 1, "v2"),
    ];
    let anchor = Anchor::new(vec![(LedgerCell::new(1).unwrap(), 2, Digest32([1; 32]))]).unwrap();
    let source = SourceId::new("fia").unwrap();
    let vintage = VintageRef {
        source: source.clone(),
        tag: "v2".into(),
    };
    let snapshot_bytes = include_bytes!("../tests/golden/snapshot/snapshot_witness_null.json");
    let snapshot = Snapshot::from_p8(snapshot_bytes).unwrap();
    let (input, expected, observed, exit_code): (Vec<u8>, String, String, u8) = match step {
        "as_of_no_leak_fixture" => {
            let result = as_of_decision(&records, at(10), &anchor);
            let pass = result.records == vec![&records[0]];
            (
                canonical::to_bytes(&records.to_vec()).unwrap(),
                "one available anchored record".into(),
                if pass {
                    "one available anchored record".into()
                } else {
                    "unexpected records".into()
                },
                0,
            )
        }
        "lookahead_refuses_108" => {
            let refusal = require_available_by(&records, at(10)).unwrap_err();
            let observed = format!(
                "{}:{}:fix={}",
                refusal.code().0,
                refusal.exit().0,
                if refusal.fix_cmd().is_none() {
                    "null"
                } else {
                    "present"
                }
            );
            (
                canonical::to_bytes(&records.to_vec()).unwrap(),
                "108:3:fix=null".into(),
                observed,
                refusal.exit().0,
            )
        }
        "as_published_one_vintage" => {
            let result = as_published(&records, &source, &vintage, &anchor);
            (
                canonical::to_bytes(&records.to_vec()).unwrap(),
                "true".into(),
                (result.records == vec![&records[1]]).to_string(),
                0,
            )
        }
        "absent_cell_excluded" => {
            let isolated = [records[2].clone()];
            let empty = as_of_decision(&isolated, at(100), &anchor)
                .records
                .is_empty()
                && for_period(
                    &isolated,
                    TimeInterval::new(at(0), at(10)).unwrap(),
                    &anchor,
                )
                .records
                .is_empty()
                && as_published(&isolated, &source, &vintage, &anchor)
                    .records
                    .is_empty();
            (
                canonical::to_bytes(&isolated.to_vec()).unwrap(),
                "true".into(),
                empty.to_string(),
                0,
            )
        }
        "for_period_boundaries" => {
            let left = for_period(
                &records,
                TimeInterval::new(at(10), at(11)).unwrap(),
                &anchor,
            );
            let right = for_period(&records, TimeInterval::new(at(-1), at(0)).unwrap(), &anchor);
            let ok = left.records == vec![&records[0], &records[1]] && right.records.is_empty();
            (
                canonical::to_bytes(&records.to_vec()).unwrap(),
                "true".into(),
                ok.to_string(),
                0,
            )
        }
        "snapshot_id_golden" => (
            snapshot_bytes.to_vec(),
            include_str!("../tests/golden/snapshot/snapshot_id.txt")
                .trim()
                .into(),
            snapshot.id().0.to_hex(),
            0,
        ),
        "snapshot_witness_invariant" => {
            let witnessed = snapshot
                .clone()
                .with_witness(WitnessDigest(Digest32([7; 32])));
            let ok = snapshot.id() == witnessed.id()
                && snapshot.p8_bytes() != witnessed.p8_bytes()
                && Snapshot::from_p8(&witnessed.p8_bytes()).unwrap() == witnessed;
            (snapshot_bytes.to_vec(), "true".into(), ok.to_string(), 0)
        }
        "docref_golden_stored" | "docref_golden_reference_only" => {
            let bytes: &[u8] = if step == "docref_golden_stored" {
                include_bytes!("../tests/golden/docref/stored.json")
            } else {
                include_bytes!("../tests/golden/docref/reference_only.json")
            };
            let doc: DocRef = canonical::from_bytes(bytes).unwrap();
            (
                bytes.to_vec(),
                "true".into(),
                (canonical::to_bytes(&doc).unwrap() == bytes).to_string(),
                0,
            )
        }
        _ => panic!("unknown probe step"),
    };
    let pass = expected == observed;
    let bound_input = canonical::encode(&obj([
        ("request", request_value),
        ("fixture", canonical::hex_bytes(&input)),
    ]))
    .unwrap();
    let output = obj([
        ("ts", at(0).to_value()),
        ("bead", Value::str("BD-037")),
        ("step", Value::str(step)),
        ("input_sha256", sha256(&bound_input).to_value()),
        ("expected", Value::str(expected)),
        ("observed", Value::str(observed)),
        ("verdict", Value::str(if pass { "pass" } else { "fail" })),
        ("exit_code", exit_code.to_value()),
    ]);
    println!(
        "{}",
        String::from_utf8(canonical::encode(&output).unwrap()).unwrap()
    );
    pass
}

fn main() {
    let mut request = Vec::new();
    std::io::stdin()
        .read_to_end(&mut request)
        .expect("probe request on stdin");
    let trimmed = String::from_utf8_lossy(&request);
    let trimmed = trimmed.trim();
    let ok = if trimmed.is_empty() || trimmed == "all" || trimmed == "--all" {
        let mut all_ok = true;
        for step in ALL_STEPS {
            if !run_step(step, obj([("step", Value::str(step))])) {
                all_ok = false;
            }
        }
        all_ok
    } else {
        let request_value = canonical::decode(&request).expect("canonical probe request");
        canonical::require_fields(&request_value, &["step"]).expect("probe request fields");
        let step = request_value
            .get("step")
            .and_then(Value::as_str)
            .expect("probe step string")
            .to_owned();
        run_step(&step, request_value)
    };
    if !ok {
        std::process::exit(8);
    }
}
