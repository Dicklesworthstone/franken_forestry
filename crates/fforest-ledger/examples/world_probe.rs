//! BD-069 `world_probe`: exercises INV-LEDGER-5 world-kind segregation (Real vs Sim vs Shadow,
//! runtime `FFOREST-REF-308` exit 7, head invariance, and no implicit Real).

use fforest_core::canonical::{self, Value};
use fforest_core::ids::{
    CELL_EVID, Digest32, FamilyDigest, HostId, TenantId, TruthCommitment, WorldId, WorldKind,
};
use fforest_core::sha256::sha256;
use fforest_core::time::{ForestTime, TimeBounds, TimeEvidence, TimeSource};
use fforest_ledger::ledger::store::StoreOptions;
use fforest_ledger::ledger::worlds::{Ledger, Real, Segment, Shadow, Sim};
use fforest_ledger::ledger::{
    CommittedHead, LedgerRecord, RecordKind, encode_frame, encode_head, encode_segment_header,
    record_digest,
};
use std::fs;
use std::path::{Path, PathBuf};

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(DIGITS[(b >> 4) as usize] as char);
        out.push(DIGITS[(b & 0x0f) as usize] as char);
    }
    out
}

fn emit(step: &str, input: &[u8], expected: &str, observed: &str, pass: bool, exit_code: u8) {
    let obj = Value::object([
        ("bead", Value::str("BD-069")),
        ("exit_code", Value::Int(i128::from(exit_code))),
        ("expected", Value::str(expected)),
        ("input_sha256", Value::str(hex(&sha256(input).0))),
        ("observed", Value::str(observed)),
        ("step", Value::str(step)),
        ("ts", Value::str("0000-00-00T00:00:00Z")),
        ("verdict", Value::str(if pass { "pass" } else { "fail" })),
    ]);
    let line = String::from_utf8(canonical::encode(&obj).unwrap()).unwrap();
    println!("{line}");
}

fn seed_ledger(dir: &Path, world: &WorldKind) -> (PathBuf, Vec<u8>) {
    let cell_dir = dir.join("ledger").join(CELL_EVID.get().to_string());
    let seg_dir = cell_dir.join("segments");
    fs::create_dir_all(&seg_dir).unwrap();
    let rec = LedgerRecord {
        cell: CELL_EVID,
        epoch: 1,
        seq: 1,
        prev: Digest32([0; 32]),
        body: Digest32([0x11; 32]),
        cites: Vec::new(),
        kind: RecordKind::Resolution,
        author: None,
        recorded: TimeBounds::new(
            ForestTime::from_micros(1_780_000_000_000_000),
            ForestTime::from_micros(1_780_000_000_000_000),
            TimeEvidence {
                source: TimeSource::HostClock,
                receipt: None,
            },
        )
        .unwrap(),
    };
    let mut seg = encode_segment_header(world).unwrap();
    seg.extend_from_slice(&encode_frame(&rec).unwrap());
    fs::write(seg_dir.join("00000000000000000001.seg"), &seg).unwrap();
    let head = CommittedHead::new(CELL_EVID, 1, 1, record_digest(&rec).unwrap()).unwrap();
    let head_path = cell_dir.join("head");
    fs::write(&head_path, encode_head(&head)).unwrap();
    (head_path, seg)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: world_probe <scratch_dir>");
        std::process::exit(2);
    }
    let root = PathBuf::from(&args[1]);
    let real_world = WorldKind::Real {
        tenant: TenantId::new("syn-a").unwrap(),
    };
    let sim_world = WorldKind::Sim {
        world: WorldId(Digest32([0x10; 32])),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([0x20; 32])),
            Digest32([0x30; 32]),
            Vec::new(),
            HostId::new("syn-sealer").unwrap(),
        )
        .unwrap(),
    };
    let shadow_world = WorldKind::Shadow {
        tenant: TenantId::new("syn-a").unwrap(),
    };

    let mut all_ok = true;

    // Step 1: Create Real ledger (tenant syn-a) and Sim ledger, commit to each.
    let (real_head_path, real_seg) = seed_ledger(&root.join("real"), &real_world);
    let (_sim_head_path, sim_seg) = seed_ledger(&root.join("sim"), &sim_world);
    let mut real_ledger = Ledger::<Real>::open(
        root.join("real"),
        CELL_EVID,
        real_world,
        StoreOptions::default(),
    )
    .unwrap();
    let head_before = sha256(&fs::read(&real_head_path).unwrap());
    let ok1 = !real_seg.is_empty() && !sim_seg.is_empty();
    all_ok &= ok1;
    emit(
        "1_create_real_and_sim_ledgers",
        &real_seg,
        "exit=0",
        &format!("real_seg={}B sim_seg={}B exit=0", real_seg.len(), sim_seg.len()),
        ok1,
        0,
    );

    // Step 2: Import Sim segment into Real ledger -> 308, exit 7, Real head unchanged.
    let err2 = real_ledger.import_segment_bytes(&sim_seg).unwrap_err();
    let head_after_2 = sha256(&fs::read(&real_head_path).unwrap());
    let ok2 = err2.code.0 == 308 && err2.exit == 7 && head_before == head_after_2;
    all_ok &= ok2;
    emit(
        "2_import_sim_into_real_308",
        &sim_seg,
        "FFOREST-REF-308 exit=7 head_unchanged=true",
        &format!(
            "{} exit={} head_unchanged={}",
            err2.code,
            err2.exit,
            head_before == head_after_2
        ),
        ok2,
        err2.exit,
    );

    // Step 3: Import Shadow segment into Real ledger -> 308, exit 7.
    let shadow_seg = Segment::<Shadow>::from_records(shadow_world, &[]).unwrap();
    let err3 = real_ledger
        .import_segment_bytes(shadow_seg.as_bytes())
        .unwrap_err();
    let ok3 = err3.code.0 == 308 && err3.exit == 7;
    all_ok &= ok3;
    emit(
        "3_import_shadow_into_real_308",
        shadow_seg.as_bytes(),
        "FFOREST-REF-308 exit=7",
        &format!("{} exit={}", err3.code, err3.exit),
        ok3,
        err3.exit,
    );

    // Step 4: Open a ledger without a world -> refused 308, exit 7.
    let err4 =
        Ledger::<Real>::open_optional(root.join("real"), CELL_EVID, None, StoreOptions::default())
            .unwrap_err();
    let ok4 = err4.code.0 == 308 && err4.exit == 7;
    all_ok &= ok4;
    emit(
        "4_open_without_world_308",
        b"None",
        "FFOREST-REF-308 exit=7",
        &format!("{} exit={}", err4.code, err4.exit),
        ok4,
        err4.exit,
    );

    // Confirm Sim marker is usable directly too.
    let _sim_typed = Segment::<Sim>::from_bytes(sim_seg).unwrap();

    if !all_ok {
        std::process::exit(8);
    }
}
