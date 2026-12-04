use super::*;
use crate::cas::CasStore;
use crate::replay::{
    CERT_FORMAT_VERSION, CertificateDraft, TraceEntry, build_digest, encode_trace, seed_plan_id,
    semantics_digest,
};
use crate::witness::{WitnessKeyRow, synthetic_keypair};
use fforest_claim::claim::codec::encode_v2;
use fforest_claim::claim::representation::Representation;
use fforest_claim::claim::support::{Additivity, ExtBy, SpatialSupport, Support, TemporalSupport};
use fforest_claim::claim::{Claim, ClaimDraft, EpistemicStatus, ProvenanceNode, TransformCap};
use fforest_claim::measurand::MeasurandFamily;
use fforest_core::authz::Label;
use fforest_core::ids::{
    BaselineId, CELL_CLAIM, CELL_EVID, FamilyDigest, HostId, KernelRef, LandbaseId,
    MethodEditionId, PersonId, Principal, ProjectionPolicyId, RoleId, Sha256, StandId,
    SubjectRef, TenantId, TruthCommitment, WorldId,
};
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::time::{RecordRef, TemporalStamp};
use fforest_core::units::{
    AxisBound, AxisKey, BasisSet, BasisTag, ExactQty, Interval, MeasUnit, MeasurandId, QtySpec,
    QuantityKind, ValidityBox,
};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

const REMOTE: &str = "git.witness.example";
const WITNESS_SEED: [u8; 32] = [0x42; 32];
const COMMIT_ID: &str = "0123456789abcdef0123456789abcdef01234567";
const RECEIPT_TIME_US: i64 = 1_780_000_000_000_000;

fn scratch_dir(tag: &str) -> PathBuf {
    let parent = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/bundle-tests");
    fs::create_dir_all(&parent).unwrap();
    loop {
        let candidate = parent.join(format!(
            "{tag}-{}-{}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        match fs::create_dir(&candidate) {
            Ok(()) => return candidate,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => panic!("mkdir: {e}"),
        }
    }
}

fn copy_tree(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).unwrap();
    for entry in fs::read_dir(src).unwrap() {
        let entry = entry.unwrap();
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            copy_tree(&from, &to);
        } else {
            fs::copy(&from, &to).unwrap();
        }
    }
}

fn snapshot_tree(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, cur: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in fs::read_dir(cur).unwrap() {
            let p = entry.unwrap().path();
            if p.is_dir() {
                walk(root, &p, out);
            } else {
                let rel = p
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(rel, fs::read(&p).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

fn golden_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/bundle")
}

fn golden_keys() -> WitnessKeys {
    let text = fs::read_to_string(golden_root().join("witness_keys.toml"))
        .expect("checked-in bundle witness_keys.toml");
    WitnessKeys::load(&text).expect("valid golden witness_keys.toml")
}

fn trusted_keys() -> WitnessKeys {
    let (pub_bytes, key_id) = synthetic_keypair(&WITNESS_SEED);
    WitnessKeys::from_rows(vec![WitnessKeyRow {
        remote: REMOTE.to_owned(),
        ed25519_pub: pub_bytes,
        key_id,
        added_by: Principal::Human {
            person: PersonId::new("owner-01").unwrap(),
            role: RoleId::new("owner").unwrap(),
        },
    }])
    .unwrap()
}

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
            id: BaselineId::new("bd840-test").unwrap(),
        },
        forecast: None,
        time: stamp,
        determinism: DeterminismClass::Exact,
        supersedes: None,
    };
    Claim::new(draft, &[], TransformCap::assertion(Digest32([0x10; 32]))).unwrap()
}

fn signed_receipt(head: &Anchor, manifest: Digest32, received_us: i64, seed: &[u8; 32]) -> WitnessReceipt {
    let recv_t = ForestTime::from_micros(received_us);
    let token = GitReceiveToken::sign_with_seed(
        seed,
        manifest,
        COMMIT_ID,
        "refs/heads/witness-evid",
        recv_t,
    )
    .unwrap();
    WitnessReceipt {
        head: head.clone(),
        manifest,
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
    }
}

fn shadow_world() -> WorldKind {
    WorldKind::Shadow {
        tenant: TenantId::new("syn-bd840").unwrap(),
    }
}

fn sim_world() -> WorldKind {
    WorldKind::Sim {
        world: WorldId(Digest32([0x12; 32])),
        truth: TruthCommitment::new(
            FamilyDigest(Digest32([0x22; 32])),
            Digest32([0x34; 32]),
            Vec::new(),
            HostId::new("syn-sealer").unwrap(),
        )
        .unwrap(),
    }
}

fn build_cert_in_cas(
    cas: &mut CasStore,
    reg: &KernelRegistry,
    kernel_slug: &str,
    class: DeterminismClass,
) -> Digest32 {
    let input_root = cas.put_bytes(b"cert-input").unwrap().root;
    let output_root = cas.put_bytes(b"cert-output").unwrap().root;
    let trace_entries = vec![TraceEntry {
        step: 0,
        kernel: KernelRef::new(kernel_slug).unwrap(),
        class,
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
            class,
            kernels: vec![KernelRef::new(kernel_slug).unwrap()],
            output: output_root,
            trace: trace_root,
        },
        &[],
        reg,
    )
    .unwrap();
    cas.put_bytes(&cert.encode().unwrap()).unwrap().root
}

fn raw_cert_bytes_with_class_and_kernel(
    inputs: &[Digest32],
    class_tag: u8,
    kernel_slug: &str,
    output: Digest32,
    trace: Digest32,
) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&CERT_FORMAT_VERSION.to_le_bytes());
    out.extend_from_slice(&(inputs.len() as u32).to_le_bytes());
    for d in inputs {
        out.extend_from_slice(&d.0);
    }
    out.extend_from_slice(&semantics_digest(COMMIT_ID, "ieee754-det-v1").unwrap().0.0);
    out.extend_from_slice(
        &build_digest(
            "nightly-2026-08-31",
            "x86_64-unknown-linux-gnu",
            Sha256([0xAA; 32]),
        )
        .unwrap()
        .0
        .0,
    );
    out.extend_from_slice(&seed_plan_id(Digest32([0xBB; 32]), &[0, 1]).0.0);
    out.push(class_tag);
    out.extend_from_slice(&1u32.to_le_bytes());
    let kb = kernel_slug.as_bytes();
    out.extend_from_slice(&(kb.len() as u32).to_le_bytes());
    out.extend_from_slice(kb);
    out.extend_from_slice(&output.0);
    out.extend_from_slice(&trace.0);
    out
}

mod bundle {
    use super::*;

    #[test]
    fn clean_golden_verifies() {
        let dir = golden_root().join("clean");
        let keys = golden_keys();
        let reg = default_m0_kernel_registry();
        let report = verify_bundle_with(&dir, &keys, &reg, DEFAULT_BUNDLE_MAX_BYTES).unwrap();
        assert_eq!(report.anchor_count, 1);
        assert_eq!(report.certificate_count, 1);
        assert_eq!(report.witness_count, 1);
        assert_eq!(report.registration_count, 1);
        assert_eq!(report.established_anchors.len(), 1);
        assert!(report.rejected_witnesses.is_empty());
        let val = report.to_value();
        assert_eq!(
            val.get("bundle_id").and_then(Value::as_str),
            Some(report.bundle_id.0.to_hex().as_str())
        );
    }

    #[test]
    fn manifest_golden_bundle_id() {
        let manifest_bytes =
            fs::read(golden_root().join("clean/manifest.json")).expect("golden manifest");
        let manifest = BundleManifest::decode_p8(&manifest_bytes).unwrap();
        assert_eq!(manifest.encode_p8().unwrap(), manifest_bytes);
        let expected_id = BundleId(Digest32::derive("FMT-BUNDLE-1", &manifest_bytes));
        assert_eq!(manifest.bundle_id().unwrap(), expected_id);

        let report = verify_bundle_with(
            &golden_root().join("clean"),
            &golden_keys(),
            &default_m0_kernel_registry(),
            DEFAULT_BUNDLE_MAX_BYTES,
        )
        .unwrap();
        assert_eq!(report.bundle_id, expected_id);
    }

    #[test]
    fn flipped_cas_byte_218() {
        let dir = scratch_dir("flipped_cas_byte");
        copy_tree(&golden_root().join("clean"), &dir);
        let manifest =
            BundleManifest::decode_p8(&fs::read(dir.join("manifest.json")).unwrap()).unwrap();
        let target_hex = manifest.cert_roots[0].to_hex();
        let blob_path = dir.join("cas").join(&target_hex[..2]).join(&target_hex);
        let mut raw = fs::read(&blob_path).unwrap();
        raw[0] ^= 0x01;
        fs::write(&blob_path, &raw).unwrap();
        let before = raw.clone();

        let err = verify_bundle_with(
            &dir,
            &golden_keys(),
            &default_m0_kernel_registry(),
            DEFAULT_BUNDLE_MAX_BYTES,
        )
        .unwrap_err();
        assert_eq!(err.code(), RefusalCode(218));
        assert_eq!(err.exit().0, 8);
        assert_eq!(fs::read(&blob_path).unwrap(), before);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn flipped_anchor_byte_218() {
        let dir = scratch_dir("flipped_anchor_byte");
        copy_tree(&golden_root().join("clean"), &dir);
        let manifest_path = dir.join("manifest.json");
        let text = fs::read_to_string(&manifest_path).unwrap();
        // Flip cell 1 -> cell 0 (reserved cell 0 violates FMT-ANCHOR-1).
        let mutated = text.replacen("[[[1,3,\"", "[[[0,3,\"", 1);
        assert_ne!(text, mutated);
        fs::write(&manifest_path, mutated.as_bytes()).unwrap();

        let err = verify_bundle_with(
            &dir,
            &golden_keys(),
            &default_m0_kernel_registry(),
            DEFAULT_BUNDLE_MAX_BYTES,
        )
        .unwrap_err();
        assert_eq!(err.code(), RefusalCode(218));
        assert_eq!(err.exit().0, 8);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn flipped_certificate_byte_218() {
        let dir = scratch_dir("flipped_cert_byte");
        copy_tree(&golden_root().join("clean"), &dir);
        let manifest_path = dir.join("manifest.json");
        let mut manifest =
            BundleManifest::decode_p8(&fs::read(&manifest_path).unwrap()).unwrap();
        let mut cas = CasStore::open(&dir).unwrap();
        // Read valid cert bytes, flip a byte inside its version header, re-store cleanly in CAS
        // so CAS itself passes and the Certificate decoder catches the corrupted cert bytes.
        let mut cert_bytes = cas
            .get(manifest.cert_roots[0], DEFAULT_BUNDLE_MAX_BYTES)
            .unwrap();
        cert_bytes[0] ^= 0x04;
        let bad_cert_root = cas.put_bytes(&cert_bytes).unwrap().root;
        manifest.cert_roots[0] = bad_cert_root;
        fs::write(&manifest_path, manifest.encode_p8().unwrap()).unwrap();

        let err = verify_bundle_with(
            &dir,
            &golden_keys(),
            &default_m0_kernel_registry(),
            DEFAULT_BUNDLE_MAX_BYTES,
        )
        .unwrap_err();
        assert_eq!(err.code(), RefusalCode(218));
        assert_eq!(err.exit().0, 8);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_cas_object_218() {
        let dir = scratch_dir("missing_cas_object");
        copy_tree(&golden_root().join("clean"), &dir);
        let manifest =
            BundleManifest::decode_p8(&fs::read(dir.join("manifest.json")).unwrap()).unwrap();
        let target_hex = manifest.cert_roots[0].to_hex();
        fs::remove_file(dir.join("cas").join(&target_hex[..2]).join(&target_hex)).unwrap();

        let err = verify_bundle_with(
            &dir,
            &golden_keys(),
            &default_m0_kernel_registry(),
            DEFAULT_BUNDLE_MAX_BYTES,
        )
        .unwrap_err();
        assert_eq!(err.code(), RefusalCode(218));
        assert_eq!(err.exit().0, 8);
        assert!(err.where_().as_str().contains(&target_hex));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn noncanonical_manifest_218() {
        let dir = scratch_dir("noncanonical_manifest");
        copy_tree(&golden_root().join("clean"), &dir);
        let manifest_path = dir.join("manifest.json");
        let mut raw = fs::read(&manifest_path).unwrap();
        raw.push(b'\n'); // trailing newline violates strict canonical P-8
        fs::write(&manifest_path, &raw).unwrap();

        let err = verify_bundle_with(
            &dir,
            &golden_keys(),
            &default_m0_kernel_registry(),
            DEFAULT_BUNDLE_MAX_BYTES,
        )
        .unwrap_err();
        assert_eq!(err.code(), RefusalCode(218));
        assert_eq!(err.exit().0, 8);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn misnamed_cas_path_218() {
        let dir = scratch_dir("misnamed_cas_path");
        copy_tree(&golden_root().join("clean"), &dir);
        let fake_hex = Digest32([0xab; 32]).to_hex();
        let shard = dir.join("cas").join(&fake_hex[..2]);
        fs::create_dir_all(&shard).unwrap();
        fs::write(shard.join(&fake_hex), b"bytes whose digest is not ab..ab").unwrap();

        let err = verify_bundle_with(
            &dir,
            &golden_keys(),
            &default_m0_kernel_registry(),
            DEFAULT_BUNDLE_MAX_BYTES,
        )
        .unwrap_err();
        assert_eq!(err.code(), RefusalCode(218));
        assert_eq!(err.exit().0, 8);
        assert!(err.where_().as_str().contains(&fake_hex));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn forged_git_receive_signature_no_anchor() {
        let dir = scratch_dir("forged_sig");
        let mut cas = CasStore::open(&dir).unwrap();
        let head = Anchor::new(vec![(CELL_EVID, 3, Digest32([0x33; 32]))]).unwrap();
        let mut receipt = signed_receipt(&head, head_manifest(&head), RECEIPT_TIME_US, &WITNESS_SEED);
        let last = receipt.token.len() - 1;
        receipt.token[last] ^= 0x01; // flip one Ed25519 signature byte
        let w_root = cas.put_bytes(&receipt.encode().unwrap()).unwrap().root;

        let manifest = BundleManifest {
            anchors: vec![head],
            cert_roots: vec![],
            witness_roots: vec![w_root],
            registrations: vec![],
        };
        fs::write(dir.join("manifest.json"), manifest.encode_p8().unwrap()).unwrap();

        let report = verify_bundle_with(
            &dir,
            &trusted_keys(),
            &default_m0_kernel_registry(),
            DEFAULT_BUNDLE_MAX_BYTES,
        )
        .unwrap();
        assert!(report.established_anchors.is_empty());
        assert_eq!(report.rejected_witnesses.len(), 1);
        assert_eq!(report.rejected_witnesses[0].code, 218);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn unknown_witness_key_no_anchor() {
        let dir = scratch_dir("unknown_witness_key");
        let mut cas = CasStore::open(&dir).unwrap();
        let head = Anchor::new(vec![(CELL_EVID, 3, Digest32([0x33; 32]))]).unwrap();
        let untrusted_seed = [0x99; 32];
        let receipt = signed_receipt(&head, head_manifest(&head), RECEIPT_TIME_US, &untrusted_seed);
        let w_root = cas.put_bytes(&receipt.encode().unwrap()).unwrap().root;

        let manifest = BundleManifest {
            anchors: vec![head],
            cert_roots: vec![],
            witness_roots: vec![w_root],
            registrations: vec![],
        };
        fs::write(dir.join("manifest.json"), manifest.encode_p8().unwrap()).unwrap();

        let report = verify_bundle_with(
            &dir,
            &trusted_keys(),
            &default_m0_kernel_registry(),
            DEFAULT_BUNDLE_MAX_BYTES,
        )
        .unwrap();
        assert!(report.established_anchors.is_empty());
        assert_eq!(report.rejected_witnesses.len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn bad_witness_token_no_anchor() {
        let dir = scratch_dir("bad_witness_token");
        let mut cas = CasStore::open(&dir).unwrap();
        let head = Anchor::new(vec![(CELL_EVID, 3, Digest32([0x33; 32]))]).unwrap();
        let mut receipt = signed_receipt(&head, head_manifest(&head), RECEIPT_TIME_US, &WITNESS_SEED);
        receipt.token = b"not-a-valid-git-receive-token".to_vec();
        let w_root = cas.put_bytes(&receipt.encode().unwrap()).unwrap().root;

        let manifest = BundleManifest {
            anchors: vec![head],
            cert_roots: vec![],
            witness_roots: vec![w_root],
            registrations: vec![],
        };
        fs::write(dir.join("manifest.json"), manifest.encode_p8().unwrap()).unwrap();

        let report = verify_bundle_with(
            &dir,
            &trusted_keys(),
            &default_m0_kernel_registry(),
            DEFAULT_BUNDLE_MAX_BYTES,
        )
        .unwrap();
        assert!(report.established_anchors.is_empty());
        assert_eq!(report.rejected_witnesses.len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn manifest_mismatch_no_anchor() {
        let dir = scratch_dir("manifest_mismatch");
        let mut cas = CasStore::open(&dir).unwrap();
        let head = Anchor::new(vec![(CELL_EVID, 3, Digest32([0x33; 32]))]).unwrap();
        let wrong_manifest = Digest32([0xEE; 32]);
        let receipt = signed_receipt(&head, wrong_manifest, RECEIPT_TIME_US, &WITNESS_SEED);
        let w_root = cas.put_bytes(&receipt.encode().unwrap()).unwrap().root;

        let manifest = BundleManifest {
            anchors: vec![head],
            cert_roots: vec![],
            witness_roots: vec![w_root],
            registrations: vec![],
        };
        fs::write(dir.join("manifest.json"), manifest.encode_p8().unwrap()).unwrap();

        let report = verify_bundle_with(
            &dir,
            &trusted_keys(),
            &default_m0_kernel_registry(),
            DEFAULT_BUNDLE_MAX_BYTES,
        )
        .unwrap();
        assert!(report.established_anchors.is_empty());
        assert_eq!(report.rejected_witnesses.len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn earliest_lo_is_min_over_resolving_claims() {
        let dir = scratch_dir("earliest_lo_min");
        let mut cas = CasStore::open(&dir).unwrap();
        let head = Anchor::new(vec![(CELL_EVID, 3, Digest32([0x33; 32]))]).unwrap();
        let receipt = signed_receipt(&head, head_manifest(&head), RECEIPT_TIME_US, &WITNESS_SEED);
        let w_root = cas.put_bytes(&receipt.encode().unwrap()).unwrap().root;

        // Three resolving outcome claims: two are AFTER receipt.at.hi, ONE is BEFORE receipt.at.hi!
        // Because earliest_available_lo is the MINIMUM, the later claims CANNOT raise it -> 225!
        let c_late1 = make_outcome_claim(shadow_world(), RECEIPT_TIME_US + 10_000_000, 100);
        let c_early = make_outcome_claim(shadow_world(), RECEIPT_TIME_US - 1_000, 101);
        let c_late2 = make_outcome_claim(shadow_world(), RECEIPT_TIME_US + 20_000_000, 102);
        let r1 = cas.put_bytes(&encode_v2(&c_late1).unwrap()).unwrap().root;
        let r2 = cas.put_bytes(&encode_v2(&c_early).unwrap()).unwrap().root;
        let r3 = cas.put_bytes(&encode_v2(&c_late2).unwrap()).unwrap().root;

        let reg = BundleRegistration {
            world: shadow_world(),
            head: head.clone(),
            remote: REMOTE.to_owned(),
            outcome_claim_roots: vec![r1, r2, r3],
        };
        let reg_root = cas.put_bytes(&reg.encode_p8().unwrap()).unwrap().root;
        let manifest = BundleManifest {
            anchors: vec![head.clone()],
            cert_roots: vec![],
            witness_roots: vec![w_root],
            registrations: vec![reg_root],
        };
        fs::write(dir.join("manifest.json"), manifest.encode_p8().unwrap()).unwrap();

        let err = verify_bundle_with(
            &dir,
            &trusted_keys(),
            &default_m0_kernel_registry(),
            DEFAULT_BUNDLE_MAX_BYTES,
        )
        .unwrap_err();
        assert_eq!(err.code(), RefusalCode(225));
        assert_eq!(err.exit().0, 3);

        // When all three have available.lo > receipt.at.hi, verification succeeds!
        let c_ok = make_outcome_claim(shadow_world(), RECEIPT_TIME_US + 5_000_000, 103);
        let r2_ok = cas.put_bytes(&encode_v2(&c_ok).unwrap()).unwrap().root;
        let reg_ok = BundleRegistration {
            world: shadow_world(),
            head: head.clone(),
            remote: REMOTE.to_owned(),
            outcome_claim_roots: vec![r1, r2_ok, r3],
        };
        let reg_ok_root = cas.put_bytes(&reg_ok.encode_p8().unwrap()).unwrap().root;
        let manifest_ok = BundleManifest {
            anchors: vec![head],
            cert_roots: vec![],
            witness_roots: vec![w_root],
            registrations: vec![reg_ok_root],
        };
        fs::write(dir.join("manifest.json"), manifest_ok.encode_p8().unwrap()).unwrap();
        let report = verify_bundle_with(
            &dir,
            &trusted_keys(),
            &default_m0_kernel_registry(),
            DEFAULT_BUNDLE_MAX_BYTES,
        )
        .unwrap();
        assert_eq!(report.registrations_verified.len(), 1);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn no_resolving_outcome_claim_225() {
        let dir = scratch_dir("no_outcome_claim");
        let mut cas = CasStore::open(&dir).unwrap();
        let head = Anchor::new(vec![(CELL_EVID, 3, Digest32([0x33; 32]))]).unwrap();
        let receipt = signed_receipt(&head, head_manifest(&head), RECEIPT_TIME_US, &WITNESS_SEED);
        let w_root = cas.put_bytes(&receipt.encode().unwrap()).unwrap().root;

        // Valid receipt present, but non-Sim registration carries ZERO resolving outcome claims -> 225/3.
        let reg = BundleRegistration {
            world: shadow_world(),
            head: head.clone(),
            remote: REMOTE.to_owned(),
            outcome_claim_roots: vec![],
        };
        let reg_root = cas.put_bytes(&reg.encode_p8().unwrap()).unwrap().root;
        let manifest = BundleManifest {
            anchors: vec![head],
            cert_roots: vec![],
            witness_roots: vec![w_root],
            registrations: vec![reg_root],
        };
        fs::write(dir.join("manifest.json"), manifest.encode_p8().unwrap()).unwrap();

        let err = verify_bundle_with(
            &dir,
            &trusted_keys(),
            &default_m0_kernel_registry(),
            DEFAULT_BUNDLE_MAX_BYTES,
        )
        .unwrap_err();
        assert_eq!(err.code(), RefusalCode(225));
        assert_eq!(err.exit().0, 3);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn registration_calls_gate_eligible() {
        // Sim registration is exempt even with zero witness receipts and zero outcome claims;
        // Shadow registration matches BD-068's gate_eligible verdict identically.
        let dir = scratch_dir("reg_calls_gate_eligible");
        let mut cas = CasStore::open(&dir).unwrap();
        let head = Anchor::new(vec![(CELL_EVID, 3, Digest32([0x33; 32]))]).unwrap();
        let sim_reg = BundleRegistration {
            world: sim_world(),
            head: head.clone(),
            remote: REMOTE.to_owned(),
            outcome_claim_roots: vec![],
        };
        let sim_root = cas.put_bytes(&sim_reg.encode_p8().unwrap()).unwrap().root;
        let manifest = BundleManifest {
            anchors: vec![head.clone()],
            cert_roots: vec![],
            witness_roots: vec![],
            registrations: vec![sim_root],
        };
        fs::write(dir.join("manifest.json"), manifest.encode_p8().unwrap()).unwrap();
        let report = verify_bundle_with(
            &dir,
            &trusted_keys(),
            &default_m0_kernel_registry(),
            DEFAULT_BUNDLE_MAX_BYTES,
        )
        .unwrap();
        assert_eq!(report.registrations_verified, vec![sim_root]);

        // Compare directly with BD-068's gate_eligible for a late Shadow receipt (at.hi == avail.lo).
        let receipt = signed_receipt(&head, head_manifest(&head), RECEIPT_TIME_US, &WITNESS_SEED);
        let w_root = cas.put_bytes(&receipt.encode().unwrap()).unwrap().root;
        let eq_claim = make_outcome_claim(shadow_world(), RECEIPT_TIME_US, 100);
        let c_root = cas.put_bytes(&encode_v2(&eq_claim).unwrap()).unwrap().root;
        let sh_reg = BundleRegistration {
            world: shadow_world(),
            head: head.clone(),
            remote: REMOTE.to_owned(),
            outcome_claim_roots: vec![c_root],
        };
        let sh_root = cas.put_bytes(&sh_reg.encode_p8().unwrap()).unwrap().root;
        let manifest2 = BundleManifest {
            anchors: vec![head.clone()],
            cert_roots: vec![],
            witness_roots: vec![w_root],
            registrations: vec![sh_root],
        };
        fs::write(dir.join("manifest.json"), manifest2.encode_p8().unwrap()).unwrap();

        let direct = gate_eligible(
            &receipt,
            &head,
            ForestTime::from_micros(RECEIPT_TIME_US),
            &shadow_world(),
            REMOTE,
            &trusted_keys(),
        );
        let via_bundle = verify_bundle_with(
            &dir,
            &trusted_keys(),
            &default_m0_kernel_registry(),
            DEFAULT_BUNDLE_MAX_BYTES,
        );
        assert_eq!(direct.unwrap_err().code, RefusalCode(225));
        assert_eq!(via_bundle.unwrap_err().code(), RefusalCode(225));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn unanchored_registration_225() {
        let dir = scratch_dir("unanchored_reg");
        let mut cas = CasStore::open(&dir).unwrap();
        let head = Anchor::new(vec![(CELL_EVID, 3, Digest32([0x33; 32]))]).unwrap();
        let claim = make_outcome_claim(shadow_world(), RECEIPT_TIME_US + 10_000, 100);
        let c_root = cas.put_bytes(&encode_v2(&claim).unwrap()).unwrap().root;
        // Forged witness receipt establishes NO anchor, so registration depending on it refuses 225/3.
        let mut forged = signed_receipt(&head, head_manifest(&head), RECEIPT_TIME_US, &WITNESS_SEED);
        let last = forged.token.len() - 1;
        forged.token[last] ^= 0xFF;
        let w_root = cas.put_bytes(&forged.encode().unwrap()).unwrap().root;

        let reg = BundleRegistration {
            world: shadow_world(),
            head: head.clone(),
            remote: REMOTE.to_owned(),
            outcome_claim_roots: vec![c_root],
        };
        let reg_root = cas.put_bytes(&reg.encode_p8().unwrap()).unwrap().root;
        let manifest = BundleManifest {
            anchors: vec![head],
            cert_roots: vec![],
            witness_roots: vec![w_root],
            registrations: vec![reg_root],
        };
        fs::write(dir.join("manifest.json"), manifest.encode_p8().unwrap()).unwrap();

        let err = verify_bundle_with(
            &dir,
            &trusted_keys(),
            &default_m0_kernel_registry(),
            DEFAULT_BUNDLE_MAX_BYTES,
        )
        .unwrap_err();
        assert_eq!(err.code(), RefusalCode(225));
        assert_eq!(err.exit().0, 3);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn thread_variant_cert_refused() {
        let dir = scratch_dir("thread_variant_cert");
        let mut cas = CasStore::open(&dir).unwrap();
        let input_root = cas.put_bytes(b"tv-in").unwrap().root;
        let output_root = cas.put_bytes(b"tv-out").unwrap().root;
        let trace_root = cas
            .put_bytes(
                &encode_trace(&[TraceEntry {
                    step: 0,
                    kernel: KernelRef::new("toy-bitwise-kernel").unwrap(),
                    class: DeterminismClass::BitwisePortable,
                    output: output_root,
                }])
                .unwrap(),
            )
            .unwrap()
            .root;
        // Class tag 3 == ThreadVariant (INV-DET-2 forbids certifying ThreadVariant).
        let raw_tv = raw_cert_bytes_with_class_and_kernel(
            &[input_root],
            3,
            "toy-bitwise-kernel",
            output_root,
            trace_root,
        );
        let cert_root = cas.put_bytes(&raw_tv).unwrap().root;
        let manifest = BundleManifest {
            anchors: vec![],
            cert_roots: vec![cert_root],
            witness_roots: vec![],
            registrations: vec![],
        };
        fs::write(dir.join("manifest.json"), manifest.encode_p8().unwrap()).unwrap();

        let err = verify_bundle_with(
            &dir,
            &trusted_keys(),
            &default_m0_kernel_registry(),
            DEFAULT_BUNDLE_MAX_BYTES,
        )
        .unwrap_err();
        assert_eq!(err.code(), RefusalCode(218));
        assert_eq!(err.exit().0, 8);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn unlisted_kernel_refused() {
        let dir = scratch_dir("unlisted_kernel");
        let mut cas = CasStore::open(&dir).unwrap();
        let input_root = cas.put_bytes(b"uk-in").unwrap().root;
        let output_root = cas.put_bytes(b"uk-out").unwrap().root;
        let trace_root = cas
            .put_bytes(
                &encode_trace(&[TraceEntry {
                    step: 0,
                    kernel: KernelRef::new("toy-bitwise-kernel").unwrap(),
                    class: DeterminismClass::BitwisePortable,
                    output: output_root,
                }])
                .unwrap(),
            )
            .unwrap()
            .root;
        // Plant an unlisted kernel slug directly in raw FMT-CERT-1 bytes.
        let raw_uk = raw_cert_bytes_with_class_and_kernel(
            &[input_root],
            1,
            "unlisted-phantom-kernel",
            output_root,
            trace_root,
        );
        let cert_root = cas.put_bytes(&raw_uk).unwrap().root;
        let manifest = BundleManifest {
            anchors: vec![],
            cert_roots: vec![cert_root],
            witness_roots: vec![],
            registrations: vec![],
        };
        fs::write(dir.join("manifest.json"), manifest.encode_p8().unwrap()).unwrap();

        let err = verify_bundle_with(
            &dir,
            &trusted_keys(),
            &default_m0_kernel_registry(),
            DEFAULT_BUNDLE_MAX_BYTES,
        )
        .unwrap_err();
        assert_eq!(err.code(), RefusalCode(220));
        assert_eq!(err.exit().0, 3);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn no_network_no_write() {
        // Verify bundle directory is untouched byte-for-byte even when marked read-only,
        // and confirm crates/fforest-ledger/src/bundle.rs contains zero network imports.
        let dir = scratch_dir("no_network_no_write");
        copy_tree(&golden_root().join("clean"), &dir);
        let before = snapshot_tree(&dir);

        // Set directory tree read-only on Unix to prove verify_bundle_with writes zero files.
        #[cfg(unix)]
        fn set_readonly(path: &Path, readonly: bool) {
            use std::os::unix::fs::PermissionsExt;
            if path.is_dir() {
                if !readonly {
                    let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o755));
                }
                for entry in fs::read_dir(path).unwrap() {
                    set_readonly(&entry.unwrap().path(), readonly);
                }
                if readonly {
                    let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o555));
                }
            } else {
                let mode = if readonly { 0o444 } else { 0o644 };
                let _ = fs::set_permissions(path, fs::Permissions::from_mode(mode));
            }
        }
        #[cfg(unix)]
        set_readonly(&dir, true);

        let report = verify_bundle_with(
            &dir,
            &golden_keys(),
            &default_m0_kernel_registry(),
            DEFAULT_BUNDLE_MAX_BYTES,
        )
        .unwrap();
        assert_eq!(report.established_anchors.len(), 1);

        #[cfg(unix)]
        set_readonly(&dir, false);

        assert_eq!(snapshot_tree(&dir), before);

        let src = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("src/bundle.rs"),
        )
        .unwrap();
        assert!(!src.contains("std::net"), "bundle.rs must stay strictly offline");
        assert!(!src.contains("TcpStream"), "bundle.rs must stay strictly offline");
        let _ = fs::remove_dir_all(&dir);
    }
}

#[test]
fn prop_any_flip_refused() {
    let clean = golden_root().join("clean");
    let keys = golden_keys();
    let reg = default_m0_kernel_registry();
    let baseline = verify_bundle_with(&clean, &keys, &reg, DEFAULT_BUNDLE_MAX_BYTES).unwrap();
    assert_eq!(baseline.established_anchors.len(), 1);

    let files = snapshot_tree(&clean);
    let dir = scratch_dir("prop_any_flip");
    copy_tree(&clean, &dir);

    for (rel, orig_bytes) in &files {
        let target = dir.join(rel);
        // Sample positions across every file (start, middle, end, and stride over entire payload)
        // plus every single byte of manifest.json!
        let positions: Vec<usize> = if rel == "manifest.json" || orig_bytes.len() <= 64 {
            (0..orig_bytes.len()).collect()
        } else {
            let mut ps = Vec::new();
            let stride = (orig_bytes.len() / 24).max(1);
            let mut p = 0;
            while p < orig_bytes.len() {
                ps.push(p);
                p += stride;
            }
            if *ps.last().unwrap() != orig_bytes.len() - 1 {
                ps.push(orig_bytes.len() - 1);
            }
            ps
        };

        for pos in positions {
            let mut flipped = orig_bytes.clone();
            flipped[pos] ^= 0x01;
            fs::write(&target, &flipped).unwrap();

            let res = verify_bundle_with(&dir, &keys, &reg, DEFAULT_BUNDLE_MAX_BYTES);
            match res {
                Err(r) => assert!(
                    matches!(r.code().0, 218 | 220 | 225),
                    "unexpected refusal code {} for flip at {rel}[{pos}]",
                    r.code()
                ),
                Ok(rep) => assert!(
                    rep.established_anchors.is_empty(),
                    "flip at {rel}[{pos}] must never produce a clean report with established anchor"
                ),
            }
        }
        // Restore exact original bytes before moving to the next file.
        fs::write(&target, orig_bytes).unwrap();
    }

    // Also verify flipping ANY byte of a validly re-stored witness token removes its anchor
    // (or refuses 225 if a registration depends on it).
    let head = Anchor::new(vec![(CELL_EVID, 3, Digest32([0x33; 32]))]).unwrap();
    let rec = signed_receipt(&head, head_manifest(&head), RECEIPT_TIME_US, &WITNESS_SEED);
    let tok_bytes = rec.token.clone();
    for pos in (0..tok_bytes.len()).step_by((tok_bytes.len() / 32).max(1)) {
        let wdir = scratch_dir("prop_witness_flip");
        let mut cas = CasStore::open(&wdir).unwrap();
        let mut mod_rec = rec.clone();
        mod_rec.token[pos] ^= 0x01;
        let w_root = cas.put_bytes(&mod_rec.encode().unwrap()).unwrap().root;
        let m = BundleManifest {
            anchors: vec![head.clone()],
            cert_roots: vec![build_cert_in_cas(
                &mut cas,
                &reg,
                "toy-bitwise-kernel",
                DeterminismClass::BitwisePortable,
            )],
            witness_roots: vec![w_root],
            registrations: vec![],
        };
        fs::write(wdir.join("manifest.json"), m.encode_p8().unwrap()).unwrap();
        let rep = verify_bundle_with(&wdir, &trusted_keys(), &reg, DEFAULT_BUNDLE_MAX_BYTES)
            .unwrap();
        assert!(
            rep.established_anchors.is_empty(),
            "flipped witness token byte at {pos} must never establish an anchor"
        );
        let _ = fs::remove_dir_all(&wdir);
    }

    let _ = fs::remove_dir_all(&dir);
}
