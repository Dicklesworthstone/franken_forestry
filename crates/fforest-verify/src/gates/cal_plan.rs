//! Layer-T `FMT-CALPLAN-1` CAS freeze, read-back verification, budget quote, and §36.1
//! wedge-binding decision-entry writer (`BD-292`, `t-layer` feature; `B3D-WP-08-82`,
//! `B3D-WP-08-94`, `B3D-WP-10-37`, `B3D-LEAD-22e`).
//!
//! Library code keeps zero dependency on S1 `fforest-ledger` (`B3D-WP-08-94`); callers pass
//! any [`PlanCasStore`] implementation (backed by `fforest_ledger::cas::CasStore` in tests,
//! probes, and downstream `BD-882` / `BD-260` / `BD-261`).

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::forecast::cal::{CalRunPlan, WedgeBindingSpec, encode_wedge_binding_entry};
use fforest_core::ids::Digest32;
use fforest_core::refusal::{REF_218, REF_240, Refusal};

fn ref218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("owned refusal 218")
}

fn ref240(loc: &str) -> Refusal {
    Refusal::at(REF_240, loc).expect("owned refusal 240")
}

/// Abstract `FMT-CAS-1` store interface allowing layer-T `cal_plan` to freeze and verify
/// plans without introducing a library dependency on S1 `fforest-ledger` (`B3D-WP-08-94`).
pub trait PlanCasStore {
    fn put_bytes(&mut self, bytes: &[u8]) -> Result<Digest32, Refusal>;
    fn get_bytes(&self, root: Digest32, limit: u64) -> Result<Vec<u8>, Refusal>;
}

/// Result of [`freeze`] (`BD-292` Scope §4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrozenPlan {
    pub digest: Digest32,
    pub cas_root: Digest32,
    pub bytes_len: usize,
}

/// Freeze a `FMT-CALPLAN-1` run plan into CAS (`BD-292` Scope §4).
///
/// Idempotent: freezing the same plan twice writes the same single CAS object and returns
/// the identical `digest`, `cas_root`, and `bytes_len`.
pub fn freeze<C: PlanCasStore>(cas: &mut C, plan: &CalRunPlan) -> Result<FrozenPlan, Refusal> {
    let bytes = plan.p8_bytes();
    let digest = plan.digest();
    let expected_root = plan.cas_root();
    let cas_root = cas.put_bytes(&bytes)?;
    if cas_root != expected_root {
        return Err(ref218("gates.cal_plan.cas_root_mismatch"));
    }
    Ok(FrozenPlan {
        digest,
        cas_root,
        bytes_len: bytes.len(),
    })
}

/// Read back a frozen `FMT-CALPLAN-1` object from CAS, checking both its `FMT-CAS-1` root
/// and its `FMT-CALPLAN-1` digest (`218` on any mismatch or tampering).
pub fn read_and_verify<C: PlanCasStore>(
    cas: &C,
    cas_root: Digest32,
    expected_digest: Digest32,
) -> Result<CalRunPlan, Refusal> {
    let bytes = cas.get_bytes(cas_root, 16 * 1024 * 1024)?;
    let actual_root =
        fforest_core::cas::root(&bytes).map_err(|_| ref218("gates.cal_plan.cas_root"))?;
    if actual_root != cas_root {
        return Err(ref218("gates.cal_plan.cas_tampered"));
    }
    CalRunPlan::verify_frozen(&bytes, expected_digest)
}

/// Format the single-line JSON budget quote logged at freeze (`BD-292` Scope §5).
pub fn budget_quote_line(plan: &CalRunPlan) -> String {
    plan.budget_quote_json()
}

/// Write a §36.1 wedge-binding decision entry (`docs/delivery/decisions/<YYYY-MM-DD>-<slug>.json`)
/// validated against `gates::validate_decision_entry` (`B3D-WP-10-37`, `B3D-LEAD-22e`).
pub fn write_wedge_binding_entry(
    decisions_dir: &Path,
    slug: &str,
    spec: &WedgeBindingSpec,
) -> Result<(PathBuf, Digest32), Refusal> {
    if slug.trim().is_empty()
        || !slug
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return Err(ref240("gates.cal_plan.wedge_binding.slug"));
    }
    let bytes = encode_wedge_binding_entry(spec)?;
    let _ = super::validate_decision_entry(&bytes)?;
    fs::create_dir_all(decisions_dir).map_err(|_| ref240("gates.cal_plan.wedge_binding.mkdir"))?;
    let filename = format!(
        "{:04}-{:02}-{:02}-{slug}.json",
        spec.date.year(),
        spec.date.month(),
        spec.date.day()
    );
    let path = decisions_dir.join(filename);
    let tmp = path.with_extension("tmp");
    let mut f =
        File::create(&tmp).map_err(|_| ref240("gates.cal_plan.wedge_binding.create_tmp"))?;
    f.write_all(&bytes)
        .and_then(|()| f.sync_all())
        .map_err(|_| {
            let _ = fs::remove_file(&tmp);
            ref240("gates.cal_plan.wedge_binding.write_tmp")
        })?;
    drop(f);
    fs::rename(&tmp, &path).map_err(|_| {
        let _ = fs::remove_file(&tmp);
        ref240("gates.cal_plan.wedge_binding.rename")
    })?;
    let digest = Digest32::derive("FMT-DECISION-1", &bytes);
    Ok((path, digest))
}

/// Pure Layer-T filesystem `FMT-CAS-1` store (no `fforest-ledger` S1 edge, `B3D-WP-08-94`).
#[derive(Clone, Debug)]
pub struct FsPlanCasStore {
    root: PathBuf,
}

impl FsPlanCasStore {
    pub fn open(root: impl Into<PathBuf>) -> Result<Self, Refusal> {
        let root = root.into();
        fs::create_dir_all(&root).map_err(|_| ref218("gates.cal_plan.fs_cas.mkdir"))?;
        Ok(Self { root })
    }

    fn obj_path(&self, digest: Digest32) -> PathBuf {
        self.root.join(digest.to_hex())
    }
}

impl PlanCasStore for FsPlanCasStore {
    fn put_bytes(&mut self, bytes: &[u8]) -> Result<Digest32, Refusal> {
        let root = fforest_core::cas::root(bytes).map_err(|_| ref218("gates.cal_plan.cas_root"))?;
        let path = self.obj_path(root);
        if path.exists() {
            let existing = fs::read(&path).map_err(|_| ref218("gates.cal_plan.cas_read"))?;
            if existing == bytes {
                return Ok(root);
            }
            return Err(ref218("gates.cal_plan.cas_collision"));
        }
        let tmp = path.with_extension("tmp");
        let mut f = File::create(&tmp).map_err(|_| ref218("gates.cal_plan.cas_create"))?;
        f.write_all(bytes)
            .and_then(|()| f.sync_all())
            .map_err(|_| {
                let _ = fs::remove_file(&tmp);
                ref218("gates.cal_plan.cas_write")
            })?;
        drop(f);
        fs::rename(&tmp, &path).map_err(|_| {
            let _ = fs::remove_file(&tmp);
            ref218("gates.cal_plan.cas_rename")
        })?;
        Ok(root)
    }

    fn get_bytes(&self, root: Digest32, limit: u64) -> Result<Vec<u8>, Refusal> {
        let path = self.obj_path(root);
        let bytes = fs::read(&path).map_err(|_| ref218("gates.cal_plan.cas_get"))?;
        if (bytes.len() as u64) > limit {
            return Err(ref218("gates.cal_plan.cas_limit"));
        }
        Ok(bytes)
    }
}

/// Layer-T CLI probe entrypoint forwarded by `examples/cal_plan_probe.rs` so the K4 example
/// crate carries zero `std::{env, fs}` or `fforest-ledger` imports (`INV-CX-1`, `B3D-WP-08-94`).
pub fn run_cal_plan_probe_cli() -> i32 {
    use crate::forecast::cal::calibration_suite_digests;
    use fforest_core::ids::{FamilyDigest, LandbaseId};

    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: cal_plan_probe <encode|mutate_r|freeze|verify_tampered|budget> [cas_dir]");
        return 2;
    }
    let step = args[0].as_str();
    let cas_dir = args
        .get(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("fforest_cal_plan_probe_cas"));
    let lb = LandbaseId(Digest32([0x11; 32]));
    let fam = FamilyDigest(Digest32([0x22; 32]));
    let mem = Digest32([0x33; 32]);
    let suite = calibration_suite_digests(lb, fam, mem);
    let plan = CalRunPlan::design_v1(lb, fam, mem, suite);

    match step {
        "encode" => {
            let golden = include_bytes!("../../tests/golden/cal_plan/cal_plan_v1.json");
            let golden_dig = include_str!("../../tests/golden/cal_plan/cal_plan_v1.digest").trim();
            let bytes = plan.p8_bytes();
            let dig = plan.digest().to_hex();
            if bytes.as_slice() != golden || dig != golden_dig {
                eprintln!("encode mismatch: expected {golden_dig}, got {dig}");
                return 8;
            }
            println!("{{\"digest\":\"{dig}\",\"bytes_len\":{}}}", bytes.len());
            0
        }
        "mutate_r" => {
            let orig_bytes = plan.p8_bytes();
            let orig_dig = plan.digest();
            let orig_str = String::from_utf8(orig_bytes).expect("utf8");
            let mutated_str =
                orig_str.replace(r#""worlds_per_challenge":500"#, r#""worlds_per_challenge":499"#);
            let mutated_plan = CalRunPlan::decode(mutated_str.as_bytes()).expect("decode R=499");
            let mutated_dig = mutated_plan.digest();
            if mutated_dig == orig_dig {
                eprintln!("mutated R=499 digest collided with R=500");
                return 8;
            }
            let err = CalRunPlan::verify_frozen(mutated_str.as_bytes(), orig_dig).unwrap_err();
            if err.code() != REF_218 {
                eprintln!("expected REF_218, got {:?}", err.code());
                return 8;
            }
            println!(
                "{{\"orig_digest\":\"{}\",\"mutated_digest\":\"{}\",\"mutated_r\":{}}}",
                orig_dig.to_hex(),
                mutated_dig.to_hex(),
                mutated_plan.worlds_per_challenge()
            );
            0
        }
        "freeze" => {
            let mut cas = FsPlanCasStore::open(&cas_dir).expect("open CAS");
            let f1 = freeze(&mut cas, &plan).expect("freeze 1");
            let f2 = freeze(&mut cas, &plan).expect("freeze 2");
            assert_eq!(f1, f2);
            let verified = read_and_verify(&cas, f1.cas_root, f1.digest).expect("verify back");
            assert_eq!(verified, plan);
            println!(
                "{{\"digest\":\"{}\",\"cas_root\":\"{}\",\"bytes_len\":{}}}",
                f1.digest.to_hex(),
                f1.cas_root.to_hex(),
                f1.bytes_len
            );
            0
        }
        "verify_tampered" => {
            let mut bytes = plan.p8_bytes();
            bytes[12] ^= 0x01;
            match CalRunPlan::verify_frozen(&bytes, plan.digest()) {
                Ok(_) => {
                    eprintln!("tampered bytes unexpectedly verified");
                    1
                }
                Err(r) => {
                    eprintln!("{{\"code\":{},\"exit\":{}}}", r.code().0, r.exit().0);
                    i32::from(r.exit().0)
                }
            }
        }
        "budget" => {
            println!("{}", budget_quote_line(&plan));
            0
        }
        other => {
            eprintln!("unknown step: {other}");
            2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forecast::cal::{GATE_CAL_M1_SCOPE, calibration_suite_digests};
    use fforest_core::ids::{FamilyDigest, LandbaseId, PersonId, Principal, RoleId};
    use fforest_core::time::CivilDate;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(tag: &str) -> PathBuf {
        let n = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "fforest_cal_plan_{tag}_{}_{n}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn fixture_plan() -> CalRunPlan {
        let lb = LandbaseId(Digest32([0x11; 32]));
        let fam = FamilyDigest(Digest32([0x22; 32]));
        let mem = Digest32([0x33; 32]);
        let suite = calibration_suite_digests(lb, fam, mem);
        CalRunPlan::design_v1(lb, fam, mem, suite)
    }

    fn count_files(root: &Path) -> usize {
        let mut total = 0;
        if let Ok(entries) = fs::read_dir(root) {
            for e in entries.flatten() {
                let p = e.path();
                if p.is_dir() {
                    total += count_files(&p);
                } else if p.is_file() {
                    total += 1;
                }
            }
        }
        total
    }

    #[test]
    fn freeze_is_idempotent() {
        let dir = temp_dir("idempotent");
        let mut cas = FsPlanCasStore::open(&dir).expect("open CAS");
        let plan = fixture_plan();
        let first = freeze(&mut cas, &plan).expect("first freeze");
        let count_after_first = count_files(&dir);
        let second = freeze(&mut cas, &plan).expect("second freeze");
        let count_after_second = count_files(&dir);

        assert_eq!(first, second);
        assert_eq!(first.digest, plan.digest());
        assert_eq!(first.cas_root, plan.cas_root());
        assert_eq!(first.bytes_len, plan.p8_bytes().len());
        assert_eq!(count_after_first, count_after_second);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn freeze_then_read_back() {
        let dir = temp_dir("readback");
        let mut cas = FsPlanCasStore::open(&dir).expect("open CAS");
        let plan = fixture_plan();
        let frozen = freeze(&mut cas, &plan).expect("freeze");
        let raw = cas
            .get_bytes(frozen.cas_root, 16 * 1024 * 1024)
            .expect("raw CAS read");
        assert_eq!(raw, plan.p8_bytes());
        let verified = read_and_verify(&cas, frozen.cas_root, frozen.digest).expect("verify");
        assert_eq!(verified, plan);

        // Also test wedge-binding decision entry writer passes gates::validate_decision_entry.
        let decisions = dir.join("decisions");
        let (path, dec_digest) = write_wedge_binding_entry(
            &decisions,
            "gate-cal-wedge-bind",
            &WedgeBindingSpec {
                id: "2026-12-24-gate-cal-wedge-bind".into(),
                date: CivilDate::new(2026, 12, 24).unwrap(),
                bead: "BD-292".into(),
                subject: GATE_CAL_M1_SCOPE.into(),
                outcome: "frozen".into(),
                author: Principal::Human {
                    person: PersonId::new("lead").expect("person"),
                    role: RoleId::new("fforest-lead").expect("role"),
                },
                supersedes: None,
                plan_digest: frozen.digest,
                landbase: plan.landbase(),
                manifest_digest: Digest32([0xaa; 32]),
                analog_mill_universe: Digest32([0xbb; 32]),
            },
        )
        .expect("write decision entry");
        assert!(path.is_file());
        let saved = fs::read(&path).expect("read decision");
        assert_eq!(Digest32::derive("FMT-DECISION-1", &saved), dec_digest);
        let _ = fs::remove_dir_all(&dir);
    }
}
