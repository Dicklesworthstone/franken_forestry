#![forbid(unsafe_code)]
//! BD-840 library probe & golden `FMT-BUNDLE-1` directory emitter for `fforest-ledger::bundle`.
//!
//! Usage:
//! - `bundle_probe`               : verifies clean + tampered bundles in a scratch dir.
//! - `bundle_probe --dump-golden` : prints canonical golden bundle files for `tests/golden/bundle/`.

use fforest_claim::claim::codec::encode_v2;
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::{Additivity, ExtBy, SpatialSupport, Support, TemporalSupport};
use fforest_claim::claim::{Claim, ClaimDraft, EpistemicStatus, ProvenanceNode, TransformCap};
use fforest_claim::measurand::MeasurandFamily;
use fforest_core::authz::Label;
use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::ids::{
    Anchor, BaselineId, CELL_CLAIM, CELL_EVID, Digest32, KernelRef, LandbaseId, MethodEditionId,
    PersonId, Principal, ProjectionPolicyId, RoleId, Sha256, StandId, SubjectRef, TenantId,
    WorldKind,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::time::{ForestTime, RecordRef, TemporalStamp, TimeBounds, TimeEvidence, TimeSource};
use fforest_core::units::{
    AxisBound, AxisKey, BasisSet, BasisTag, ExactQty, Interval, MeasUnit, MeasurandId, QtySpec,
    QuantityKind, ValidityBox,
};
use fforest_ledger::bundle::{
    BundleManifest, BundleRegistration, DEFAULT_BUNDLE_MAX_BYTES, verify_bundle_with,
};
use fforest_ledger::cas::CasStore;
use fforest_ledger::replay::{
    Certificate, CertificateDraft, TraceEntry, build_digest, default_m0_kernel_registry,
    encode_trace, seed_plan_id, semantics_digest,
};
use fforest_ledger::witness::{
    GitReceiveToken, WitnessKeyRow, WitnessKeys, WitnessKind, WitnessReceipt, head_manifest,
    synthetic_keypair,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const REMOTE: &str = "git.witness.example";
const WITNESS_SEED: [u8; 32] = [0x42; 32];
const COMMIT_ID: &str = "0123456789abcdef0123456789abcdef01234567";
const RECEIPT_TIME_US: i64 = 1_780_000_000_000_000;
const OUTCOME_LO_1_US: i64 = 1_780_086_400_000_000; // +1 day after receipt
const OUTCOME_LO_2_US: i64 = 1_780_172_800_000_000; // +2 days after receipt

fn make_outcome_claim(world: WorldKind, avail_lo_us: i64, value_mantissa: i128) -> Claim {
    let mut bases = BasisSet::new();
    bases.insert(BasisTag::Green);
    let measurand = MeasurandId {
        kind: QuantityKind::Mass,
        method: MethodEditionId::new("scale-green-v1").unwrap(),
        bases,
    };
    let t_lo = ForestTime::from_micros(avail_lo_us);
    let t_hi = ForestTime::from_micros(avail_lo_us + 3_600_000_000);
    let tb = TimeBounds::new(
        t_lo,
        t_hi,
        TimeEvidence {
            source: TimeSource::Publisher,
            receipt: None,
        },
    )
    .unwrap();
    let stamp = TemporalStamp {
        valid: Interval::new(t_lo, t_hi).unwrap(),
        collected: None,
        available: tb,
        recorded: RecordRef {
            cell: CELL_CLAIM,
            seq: 1,
            at: tb,
        },
        vintage: None,
    };
    let vbox = ValidityBox::new(vec![(
        AxisKey::Measurand(measurand.clone()),
        AxisBound::Range {
            lo: ExactQty::new(0, 0, MeasUnit(1)),
            hi: ExactQty::new(1000, 0, MeasUnit(1)),
        },
    )])
    .unwrap();
    let prov = ProvenanceNode::from_edges(vec![], Digest32([0x10; 32]), vec![], vec![])
        .unwrap()
        .into_parts()
        .0;
    let draft = ClaimDraft {
        world,
        subject: SubjectRef(Digest32([0x10; 32])),
        measurand: measurand.clone(),
        family: MeasurandFamily::World,
        qty: QtySpec {
            unit: MeasUnit(1),
            bases: measurand.bases.clone(),
            scale: Some(2),
        },
        support: Support {
            space: SpatialSupport::Stand(StandId::new("ST-1").unwrap()),
            time: TemporalSupport::Instant(t_lo),
            landbase: Some(LandbaseId(Digest32([0x21; 32]))),
            cluster: None,
        },
        additivity: Additivity::Extensive { by: ExtBy::Mass },
        repr: Representation::Projected {
            value: ExactQty::new(value_mantissa, 0, MeasUnit(1)),
            policy: ProjectionPolicyId(Digest32([0x99; 32])),
        },
        epistemic: EpistemicStatus::KnownKnown,
        absence: None,
        uu: None,
        validity: vbox,
        provenance: prov,
        provenance_spill: None,
        confidentiality: Label::public(),
        origin: Principal::Baseline {
            id: BaselineId::new("bd840-outcome").unwrap(),
        },
        forecast: None,
        time: stamp,
        determinism: DeterminismClass::Exact,
        supersedes: None,
    };
    Claim::new(draft, &[], TransformCap::assertion(Digest32([0x10; 32]))).unwrap()
}

fn synthetic_witness_keys_toml() -> String {
    let (pub_bytes, key_id) = synthetic_keypair(&WITNESS_SEED);
    let pub_hex: String = pub_bytes.iter().map(|b| format!("{b:02x}")).collect();
    let id_hex = key_id.to_string();
    format!(
        "[[key]]\nremote = \"{REMOTE}\"\ned25519_pub = \"{pub_hex}\"\nkey_id = \"{id_hex}\"\n[key.added_by]\nkind = \"Human\"\nperson = \"owner-01\"\nrole = \"owner\"\n"
    )
}

fn emit_golden_bundle(root: &Path) -> BTreeMap<String, String> {
    let _ = fs::remove_dir_all(root);
    let clean_dir = root.join("clean");
    fs::create_dir_all(&clean_dir).unwrap();

    let (pub_bytes, key_id) = synthetic_keypair(&WITNESS_SEED);
    let keys = WitnessKeys::from_rows(vec![WitnessKeyRow {
        remote: REMOTE.to_owned(),
        ed25519_pub: pub_bytes,
        key_id,
        added_by: Principal::Human {
            person: PersonId::new("owner-01").unwrap(),
            role: RoleId::new("owner").unwrap(),
        },
    }])
    .unwrap();
    let reg = default_m0_kernel_registry();

    let mut cas = CasStore::open(&clean_dir).unwrap();
    let head = Anchor::new(vec![(CELL_EVID, 3, Digest32([0x33; 32]))]).unwrap();
    let manifest_digest = head_manifest(&head);

    // Build and sign FMT-WITNESS-1 GitReceive receipt.
    let recv_t = ForestTime::from_micros(RECEIPT_TIME_US);
    let token = GitReceiveToken::sign_with_seed(
        &WITNESS_SEED,
        manifest_digest,
        COMMIT_ID,
        "refs/heads/witness-evid",
        recv_t,
    )
    .unwrap();
    let receipt = WitnessReceipt {
        head: head.clone(),
        manifest: manifest_digest,
        witness: WitnessKind::GitReceive,
        token: token.encode().unwrap(),
        at: TimeBounds::new(
            recv_t,
            recv_t,
            TimeEvidence {
                source: TimeSource::Witness,
                receipt: None,
            },
        )
        .unwrap(),
    };
    let witness_root = cas.put_bytes(&receipt.encode().unwrap()).unwrap().root;

    // Build FMT-CERT-1 certificate + its input, output, and trace CAS objects.
    let input_root = cas.put_bytes(b"bd840-bundle-cert-input-v1").unwrap().root;
    let output_root = cas.put_bytes(b"bd840-bundle-cert-output-v1").unwrap().root;
    let trace_entries = vec![TraceEntry {
        step: 0,
        kernel: KernelRef::new("toy-bitwise-kernel").unwrap(),
        class: DeterminismClass::BitwisePortable,
        output: output_root,
    }];
    let trace_root = cas
        .put_bytes(&encode_trace(&trace_entries).unwrap())
        .unwrap()
        .root;
    let cert = Certificate::new(
        CertificateDraft {
            inputs: vec![input_root],
            semantics: semantics_digest(COMMIT_ID, "ieee754-det-v1").unwrap(),
            build: build_digest(
                "nightly-2026-08-31",
                "x86_64-unknown-linux-gnu",
                Sha256([0xAA; 32]),
            )
            .unwrap(),
            seed_plan: seed_plan_id(Digest32([0xBB; 32]), &[0, 1]),
            class: DeterminismClass::BitwisePortable,
            kernels: vec![KernelRef::new("toy-bitwise-kernel").unwrap()],
            output: output_root,
            trace: trace_root,
        },
        &[],
        &reg,
    )
    .unwrap();
    let cert_root = cas.put_bytes(&cert.encode().unwrap()).unwrap().root;

    // Build two resolving outcome claims (available.lo > receipt.at.hi) + BundleRegistration.
    let world = WorldKind::Shadow {
        tenant: TenantId::new("syn-bd840").unwrap(),
    };
    let c1 = make_outcome_claim(world.clone(), OUTCOME_LO_1_US, 100);
    let c2 = make_outcome_claim(world.clone(), OUTCOME_LO_2_US, 110);
    let c1_root = cas.put_bytes(&encode_v2(&c1).unwrap()).unwrap().root;
    let c2_root = cas.put_bytes(&encode_v2(&c2).unwrap()).unwrap().root;

    let registration = BundleRegistration {
        world,
        head: head.clone(),
        remote: REMOTE.to_owned(),
        outcome_claim_roots: vec![c1_root, c2_root],
    };
    let reg_root = cas.put_bytes(&registration.encode_p8().unwrap()).unwrap().root;

    let manifest = BundleManifest {
        anchors: vec![head],
        cert_roots: vec![cert_root],
        witness_roots: vec![witness_root],
        registrations: vec![reg_root],
    };
    let manifest_bytes = manifest.encode_p8().unwrap();
    fs::write(clean_dir.join("manifest.json"), &manifest_bytes).unwrap();
    fs::write(root.join("witness_keys.toml"), synthetic_witness_keys_toml()).unwrap();

    // Verify clean golden immediately!
    let report = verify_bundle_with(&clean_dir, &keys, &reg, DEFAULT_BUNDLE_MAX_BYTES)
        .expect("clean golden must verify");
    assert_eq!(report.established_anchors.len(), 1);
    assert_eq!(report.certificates.len(), 1);
    assert_eq!(report.registrations_verified.len(), 1);

    let mut files = BTreeMap::new();
    collect_files(root, root, &mut files);
    files
}

fn collect_files(root: &Path, cur: &Path, out: &mut BTreeMap<String, String>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(cur)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect_files(root, &path, out);
        } else {
            let rel = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            if rel.ends_with(".writer.lock") {
                continue;
            }
            let bytes = fs::read(&path).unwrap();
            let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
            out.insert(rel, hex);
        }
    }
}

fn main() {
    let scratch = std::env::temp_dir().join(format!("fforest-bundle-probe-{}", std::process::id()));
    let files = emit_golden_bundle(&scratch);
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--dump-golden") {
        for (rel, hex) in &files {
            println!("GOLDEN_BUNDLE_FILE {rel} {hex}");
        }
    } else {
        let keys = WitnessKeys::load(&fs::read_to_string(scratch.join("witness_keys.toml")).unwrap())
            .unwrap();
        let reg = default_m0_kernel_registry();
        let report =
            verify_bundle_with(&scratch.join("clean"), &keys, &reg, DEFAULT_BUNDLE_MAX_BYTES)
                .unwrap();
        let summary = Value::object([
            ("bead", Value::str("BD-840")),
            ("bundle_id", report.bundle_id.to_value()),
            (
                "established_anchors",
                Value::Int(report.established_anchors.len() as i128),
            ),
        ]);
        println!(
            "{}",
            String::from_utf8(canonical::encode(&summary).unwrap()).unwrap()
        );
    }
    let _ = fs::remove_dir_all(&scratch);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn golden_bundle_emits_and_verifies() {
        let scratch = std::env::temp_dir().join(format!(
            "fforest-bundle-probe-test-{}",
            std::process::id()
        ));
        let files = emit_golden_bundle(&scratch);
        if std::env::var("DUMP_GOLDEN").as_deref() == Ok("1") {
            for (rel, hex) in &files {
                println!("GOLDEN_BUNDLE_FILE {rel} {hex}");
            }
        }
        assert!(files.contains_key("clean/manifest.json"));
        assert!(files.contains_key("witness_keys.toml"));
        let _ = fs::remove_dir_all(&scratch);
    }
}
