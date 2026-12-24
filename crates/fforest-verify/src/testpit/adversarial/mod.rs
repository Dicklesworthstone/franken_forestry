//! Layer-T standing independent adversarial counterexample search, frozen regressions,
//! matrix coverage/gap reporting, and witness binding (`BD-735`, §35.5; `t-layer` feature).
//!
//! Module split (LEAD DECISION B3D-WP-08-19):
//! - [`search`]: candidate-free generator, minimizer, and exact independent expectations
//!   (imports ONLY `std` and `fforest_core::{canonical, lift::hash, lift::philox, sha256}`);
//! - [`matrix`]: P-8 `matrix.json`, gap reporting without seed-count assurance claims, and
//!   reviewer independence checks against `.beads/issues.jsonl`;
//! - [`replay`]: candidate execution on frozen minimized bytes (BD-650, BD-049/032, BD-270).
//!   (`KA-ADV-STALE` runs in `tests/adversarial_stale.rs` with S1 `fforest-ledger` dev-dep.)

pub mod matrix;
pub mod replay;
pub mod search;

use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use fforest_core::assurance::{
    AdvVerdict, AdversarialCase, advcase_blob_digest, advcase_domain_digest,
    advcase_generator_digest, is_valid_advcase_failure_mode, is_valid_advcase_key,
};
use fforest_core::canonical;
use fforest_core::ids::Digest32;
use fforest_core::refusal::{REF_110, REF_218, Refusal};

/// Exact seven files required inside every `tests/fixtures/adv/<key>/` directory (B3D-WP-08-18).
pub const REQUIRED_CASE_FILES: [&str; 7] = [
    "case.json",
    "domain.json",
    "expected.json",
    "generator.json",
    "input.bin",
    "minimized.bin",
    "proof.md",
];

fn r110(loc: &str) -> Refusal {
    Refusal::at(REF_110, loc).expect("built-in 110")
}

fn r218(loc: &str) -> Refusal {
    Refusal::at(REF_218, loc).expect("built-in 218")
}

/// Verified `FMT-ADVCASE-1` case loaded from `tests/fixtures/adv/<key>/`.
#[derive(Clone, Debug, PartialEq)]
pub struct VerifiedAdvCase {
    pub case_id: Digest32,
    pub case: AdversarialCase,
    pub verdict: AdvVerdict,
    pub input_bytes: Vec<u8>,
    pub minimized_bytes: Vec<u8>,
    pub expected_bytes: Vec<u8>,
    pub domain_bytes: Vec<u8>,
    pub generator_bytes: Vec<u8>,
    pub proof_bytes: Vec<u8>,
}

/// Verify one case directory under `adv_root/<key>/`:
/// exact 7-file layout, canonical P-8 `case.json`, key & failure-mode vocab, all six
/// `FMT-ADVCASE-1/*` sub-digest contexts, `AdvVerdict` decoding, and B3D-WP-08-19 reviewer
/// independence against `.beads/issues.jsonl`.
pub fn verify_case_dir(
    adv_root: &Path,
    key: &str,
    issues_jsonl: &[u8],
) -> Result<VerifiedAdvCase, Refusal> {
    if !is_valid_advcase_key(key) {
        return Err(r218("adversarial.case.invalid_key"));
    }
    let dir = adv_root.join(key);
    let mut actual_files = BTreeSet::new();
    let rd = fs::read_dir(&dir).map_err(|_| r218("adversarial.case.read_dir"))?;
    for entry in rd {
        let entry = entry.map_err(|_| r218("adversarial.case.read_dir"))?;
        if !entry
            .file_type()
            .map_err(|_| r218("adversarial.case.file_type"))?
            .is_file()
        {
            return Err(r218("adversarial.case.unexpected_subdir"));
        }
        actual_files.insert(entry.file_name().to_string_lossy().into_owned());
    }
    let expected_files: BTreeSet<String> = REQUIRED_CASE_FILES
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    if actual_files != expected_files {
        return Err(r218("adversarial.case.layout"));
    }

    let case_bytes = fs::read(dir.join("case.json")).map_err(|_| r218("adversarial.case.read"))?;
    let case = AdversarialCase::from_p8(&case_bytes).map_err(|_| r218("adversarial.case.p8"))?;
    if case.key != key || !is_valid_advcase_failure_mode(&case.failure_mode) {
        return Err(r218("adversarial.case.key_or_mode"));
    }
    let case_id = AdversarialCase::id_of_bytes(&case_bytes);

    let domain_bytes =
        fs::read(dir.join("domain.json")).map_err(|_| r218("adversarial.case.domain.read"))?;
    let _ = canonical::decode(&domain_bytes).map_err(|_| r218("adversarial.case.domain.p8"))?;
    if advcase_domain_digest(&domain_bytes) != case.domain {
        return Err(r218("adversarial.case.domain.digest"));
    }

    let generator_bytes =
        fs::read(dir.join("generator.json")).map_err(|_| r218("adversarial.case.gen.read"))?;
    let _ = canonical::decode(&generator_bytes).map_err(|_| r218("adversarial.case.gen.p8"))?;
    if advcase_generator_digest(&generator_bytes) != case.generator {
        return Err(r218("adversarial.case.gen.digest"));
    }

    let input_bytes =
        fs::read(dir.join("input.bin")).map_err(|_| r218("adversarial.case.input.read"))?;
    if advcase_blob_digest(&input_bytes) != case.input {
        return Err(r218("adversarial.case.input.digest"));
    }

    let minimized_bytes =
        fs::read(dir.join("minimized.bin")).map_err(|_| r218("adversarial.case.min.read"))?;
    if advcase_blob_digest(&minimized_bytes) != case.minimized {
        return Err(r218("adversarial.case.min.digest"));
    }

    let expected_bytes =
        fs::read(dir.join("expected.json")).map_err(|_| r218("adversarial.case.expected.read"))?;
    let expected_val =
        canonical::decode(&expected_bytes).map_err(|_| r218("adversarial.case.expected.p8"))?;
    if advcase_blob_digest(&expected_bytes) != case.expected {
        return Err(r218("adversarial.case.expected.digest"));
    }

    let verdict_val = expected_val
        .get("verdict")
        .ok_or_else(|| r218("adversarial.case.verdict.missing"))?;
    let verdict_bytes =
        canonical::encode(verdict_val).map_err(|_| r218("adversarial.case.verdict.p8"))?;
    if advcase_blob_digest(&verdict_bytes) != case.verdict {
        return Err(r218("adversarial.case.verdict.digest"));
    }
    let verdict =
        AdvVerdict::from_p8(&verdict_bytes).map_err(|_| r218("adversarial.case.verdict.decode"))?;

    let proof_bytes =
        fs::read(dir.join("proof.md")).map_err(|_| r218("adversarial.case.proof.read"))?;
    if proof_bytes.is_empty() {
        return Err(r218("adversarial.case.proof.empty"));
    }

    let producers = matrix::producer_beads_for_case(key);
    matrix::check_reviewer_independent(&case.reviewer, producers, issues_jsonl)?;

    Ok(VerifiedAdvCase {
        case_id,
        case,
        verdict,
        input_bytes,
        minimized_bytes,
        expected_bytes,
        domain_bytes,
        generator_bytes,
        proof_bytes,
    })
}

/// Enumerate all case directories directly under `adv_root`.
pub fn list_case_keys(adv_root: &Path) -> Result<BTreeSet<String>, Refusal> {
    let mut keys = BTreeSet::new();
    let rd = fs::read_dir(adv_root).map_err(|_| r218("adversarial.root.read_dir"))?;
    for entry in rd {
        let entry = entry.map_err(|_| r218("adversarial.root.read_dir"))?;
        if entry
            .file_type()
            .map_err(|_| r218("adversarial.root.file_type"))?
            .is_dir()
        {
            keys.insert(entry.file_name().to_string_lossy().into_owned());
        }
    }
    Ok(keys)
}

/// Layer-T scratch directory under `target/` so ext4 Linux workers satisfy
/// `StorageModel::RecordedExt4LinuxX86_64` while keeping integration targets free of `std::fs`.
pub struct AdvStaleScratchDir(PathBuf);

impl AdvStaleScratchDir {
    pub fn new(tag: &str) -> Result<Self, Refusal> {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/adv-stale-tests")
            .join(format!(
                "{tag}-{}-{}",
                std::process::id(),
                SEQ.fetch_add(1, Ordering::Relaxed)
            ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).map_err(|_| r110("adversarial.stale.scratch.mkdir"))?;
        Ok(Self(root))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for AdvStaleScratchDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Layer-T helper: read a repository file as raw bytes.
pub fn read_repo_file(path: &Path) -> Result<Vec<u8>, Refusal> {
    fs::read(path).map_err(|_| r218("adversarial.read_file"))
}

/// Layer-T helper: read optional `E2E_LOG` environment path.
pub fn e2e_log_env() -> Option<PathBuf> {
    std::env::var("E2E_LOG")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
}

/// Layer-T helper: append one NDJSON line to an E2E log file.
pub fn append_e2e_ndjson_line(log_path: &Path, line: &str) -> Result<(), Refusal> {
    if let Some(parent) = log_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)
        .map_err(|_| r110("adversarial.e2e_log.open"))?;
    f.write_all(line.as_bytes())
        .map_err(|_| r110("adversarial.e2e_log.write"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use fforest_core::assurance::ADVCASE_NAMED_REGRESSIONS;
    use fforest_core::ids::{PersonId, Principal, RoleId};
    use fforest_core::lift::philox::philox4x32_10;
    use fforest_core::money::wide::WideFrac;
    use fforest_core::rand::PhiloxKey;
    use fforest_core::refusal::REF_240;
    use fforest_core::units::Ratio;

    fn adv_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/adv")
    }

    fn issues_jsonl_bytes() -> Vec<u8> {
        fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.beads/issues.jsonl"))
            .expect("read .beads/issues.jsonl")
    }

    #[test]
    fn advcase_subdigest_contexts() {
        let issues = issues_jsonl_bytes();
        let root = adv_root();
        for key in ADVCASE_NAMED_REGRESSIONS {
            let v = verify_case_dir(&root, key, &issues).expect(key);
            assert_eq!(advcase_blob_digest(&v.input_bytes), v.case.input);
            assert_eq!(advcase_blob_digest(&v.minimized_bytes), v.case.minimized);
            assert_eq!(advcase_blob_digest(&v.expected_bytes), v.case.expected);
            assert_eq!(advcase_domain_digest(&v.domain_bytes), v.case.domain);
            assert_eq!(
                advcase_generator_digest(&v.generator_bytes),
                v.case.generator
            );
            let verdict_bytes = v.verdict.to_p8().expect("verdict p8");
            assert_eq!(advcase_blob_digest(&verdict_bytes), v.case.verdict);
        }
    }

    #[test]
    fn advcase_layout_and_vocab() {
        let issues = issues_jsonl_bytes();
        let root = adv_root();
        for key in ADVCASE_NAMED_REGRESSIONS {
            let v = verify_case_dir(&root, key, &issues).expect(key);
            assert!(is_valid_advcase_key(&v.case.key));
            assert!(is_valid_advcase_failure_mode(&v.case.failure_mode));
        }
    }

    #[test]
    fn advcase_noncanonical_218() {
        let case_bytes = fs::read(adv_root().join("KA-ADV-TIED/case.json")).expect("read");
        assert!(AdversarialCase::from_p8(&case_bytes).is_ok());
        let mut noncanon = case_bytes.clone();
        noncanon.push(b'\n');
        assert_eq!(AdversarialCase::from_p8(&noncanon).unwrap_err().code(), 218);
    }

    #[test]
    fn matrix_complete() {
        let root = adv_root();
        let cells = matrix::load_matrix(&root.join("matrix.json")).expect("load matrix");
        let keys = list_case_keys(&root).expect("list keys");
        let summary = matrix::validate_matrix(&cells, &keys).expect("validate matrix");
        assert_eq!(summary.total_cells, 45);
        assert!(summary.covered_cells >= 5);
        assert!(!summary.untested_gaps.is_empty());
        assert!(!summary.infeasible_cells.is_empty());
        // KA-ADV-INTERIOR cross-check (BD-185, WP-05) remains explicitly pending;
        // KA-PROMO-RARE cross-check is recorded by BD-730 (fforest-gym::score::promotion).
        let interior = cells
            .iter()
            .find(|c| c.cases.iter().any(|k| k == "KA-ADV-INTERIOR"))
            .expect("KA-ADV-INTERIOR cell");
        assert!(interior.rationale.contains("producer cross-check pending"));
        let promo = cells
            .iter()
            .find(|c| c.cases.iter().any(|k| k == "KA-PROMO-RARE"))
            .expect("KA-PROMO-RARE cell");
        assert!(
            promo
                .rationale
                .contains("BD-730")
                || promo.rationale.contains("producer cross-check pending")
        );
    }

    #[test]
    fn matrix_reports_gaps() {
        let cells = matrix::load_matrix(&adv_root().join("matrix.json")).expect("load matrix");
        let mut counts = BTreeMap::new();
        counts.insert(
            (
                "drift-rank-exchangeability".to_owned(),
                "discrete atoms and ties".to_owned(),
            ),
            400u64,
        );
        let report = matrix::render_gap_report(&cells, &counts);
        assert!(report.contains("GAP [Untested]"));
        assert!(report.contains("INFEASIBLE"));
        assert!(report.contains("producer cross-check pending"));
        assert!(report.contains("passing samples prove nothing universal"));
        for line in report.lines() {
            assert!(
                !line.contains("assured because")
                    && !line.contains("proven by")
                    && !line.contains("no counterexample found in"),
                "forbidden seed-count assurance line: {line}"
            );
        }
    }

    #[test]
    fn search_is_candidate_free() {
        let src = include_str!("search.rs");
        let allowed_prefixes = [
            "std::",
            "fforest_core::canonical",
            "fforest_core::lift::hash",
            "fforest_core::lift::philox",
            "fforest_core::sha256",
        ];
        let mut use_count = 0usize;
        for raw_line in src.lines() {
            let line = raw_line.trim();
            if let Some(rest) = line.strip_prefix("use ") {
                use_count += 1;
                let path = rest.trim_end_matches(';').trim();
                assert!(
                    allowed_prefixes.iter().any(|p| path.starts_with(p)),
                    "forbidden import in candidate-free adversarial::search: `use {path}`"
                );
            }
        }
        assert!(use_count >= 4, "expected explicit std + fforest_core use items");
        assert!(!src.contains("crate::"), "search.rs must never reference crate::");
        assert!(!src.contains("super::"), "search.rs must never reference super::");
    }

    #[test]
    fn reviewer_independent() {
        let issues = issues_jsonl_bytes();
        let root = adv_root();
        for key in ADVCASE_NAMED_REGRESSIONS {
            let v = verify_case_dir(&root, key, &issues).expect(key);
            let producers = matrix::producer_beads_for_case(key);
            matrix::check_reviewer_independent(&v.case.reviewer, producers, &issues)
                .expect("committed reviewer must be independent");
        }
        // A fixture reviewed by a producer bead's owner/closer (`jemanuel`) must be rejected.
        let producer_reviewer = Principal::Human {
            person: PersonId::new("jemanuel").expect("person"),
            role: RoleId::new("owner").expect("role"),
        };
        let err = matrix::check_reviewer_independent(&producer_reviewer, &["BD-650"], &issues)
            .expect_err("producer principal must be rejected as independent witness");
        assert_eq!(err.code(), REF_240);
    }

    #[test]
    fn minimizer_preserves_predicate() {
        let seeds = search::SeedSpec::from_seed_u64(735, vec![0, 1, 2]);
        let probes = search::generate_probes(&seeds, search::StressDimension::DiscreteAtomsAndTies);
        let raw = &probes[0].values;
        // Predicate: stream of >= 20 identical zeros fails the legacy midrank rule.
        let pred = |xs: &[i64]| xs.len() >= 20 && xs.iter().all(|&v| v == 0);
        let minimized = search::minimize_i64_sequence(raw, pred);
        assert_eq!(minimized.len(), 20);
        assert!(search::is_local_minimum_i64(&minimized, pred));

        // Numeric predicate: sum of positive entries >= 10 with length >= 2.
        let num_pred = |xs: &[i64]| xs.len() >= 2 && xs.iter().filter(|&&x| x > 0).sum::<i64>() >= 10;
        let min_num = search::minimize_i64_sequence(&[100, -50, 77, 13, 0, 5], num_pred);
        assert!(search::is_local_minimum_i64(&min_num, num_pred));
        assert_eq!(min_num.len(), 2);
        assert_eq!(min_num.iter().sum::<i64>(), 10);
    }

    #[test]
    fn minimizer_deterministic() {
        let seeds = search::SeedSpec::from_seed_u64(735, vec![0, 1, 2, 3]);
        let p1 = search::generate_probes(&seeds, search::StressDimension::HeavyTails);
        let p2 = search::generate_probes(&seeds, search::StressDimension::HeavyTails);
        assert_eq!(p1, p2);
        let pred = |xs: &[i64]| xs.iter().any(|&v| v >= 1000);
        let m1 = search::minimize_i64_sequence(&p1[0].values, pred);
        let m2 = search::minimize_i64_sequence(&p2[0].values, pred);
        assert_eq!(m1, m2);
        assert_eq!(m1, vec![1000]);
    }

    #[test]
    fn ka_adv_tied_old_rule_alarms_at_20() {
        let exp = search::ka_adv_tied_expectation();
        assert_eq!(exp.legacy_crossing_draw, 20);
        assert!(exp.legacy_max_before_20 < 100.0);
        assert!((exp.legacy_wealth_at_20 - 111.98989219670906).abs() <= 1e-11);
    }

    #[test]
    fn ka_adv_tied_repair_rank_support_uniform() {
        let exp = search::ka_adv_tied_expectation();
        assert_eq!(exp.uniform_rank_support_n20.len(), 20);
        let expected_prob = search::ExactRat::new(1, 20).unwrap();
        for (i, &(rank, prob)) in exp.uniform_rank_support_n20.iter().enumerate() {
            assert_eq!(rank, (i + 1) as u32);
            assert_eq!(prob, expected_prob);
        }
    }

    #[test]
    fn ka_adv_tied_rank_factorization() {
        let tuples = search::ka_adv_tied_rank_factorization();
        assert_eq!(tuples.len(), 24);
        for r1 in 1..=1 {
            for r2 in 1..=2 {
                for r3 in 1..=3 {
                    for r4 in 1..=4 {
                        assert!(tuples.contains(&[r1, r2, r3, r4]));
                    }
                }
            }
        }
    }

    #[test]
    fn ka_adv_tied_replay_bd650() {
        let min_bytes = fs::read(adv_root().join("KA-ADV-TIED/minimized.bin")).expect("read");
        let summary = replay::replay_ka_adv_tied(&min_bytes).expect("replay");
        assert_eq!(summary.steps_replayed, 20);
        assert!(!summary.crossed_at_20);
        assert_eq!(summary.final_lo_at_20, 1);
        assert_eq!(summary.final_hi_at_20, 20);
        assert_eq!(summary.audit_digests_count, 20);
    }

    #[test]
    fn ka_promo_rare_all_positive_prob() {
        let exp = search::ka_promo_rare_expectation();
        assert_eq!(exp.exact_mean, search::ExactRat::ZERO);
        assert!((exp.all_positive_prob - 0.6217372778).abs() <= 5e-11);
    }

    #[test]
    fn ka_promo_rare_discriminator() {
        let exp = search::ka_promo_rare_expectation();
        assert!(exp.normal_t_stat_exceeds_100);
        assert!(exp.bounded_rejects_all_seven_indices);
        assert!(exp.min_bounded_lb_at_index_1 < 0.0);
    }

    #[test]
    fn ka_adv_moisture_exact() {
        let exp = search::ka_adv_moisture_expectation();
        assert_eq!(exp.dry_lo, search::ExactRat::new(9, 11).unwrap());
        assert_eq!(exp.dry_hi, search::ExactRat::new(11, 9).unwrap());
        assert_eq!(exp.upper_excursion, search::ExactRat::new(2, 9).unwrap());
        assert_eq!(exp.buggy_half_width, search::ExactRat::new(1, 19).unwrap());
        assert_eq!(
            exp.understatement_ratio,
            search::ExactRat::new(38, 9).unwrap()
        );
        assert_eq!(exp.squared_lo, search::ExactRat::int(81));
        assert_eq!(exp.squared_hi, search::ExactRat::int(121));
        assert_eq!(exp.squared_neg_excursion, search::ExactRat::int(-19));
        assert_eq!(exp.squared_pos_excursion, search::ExactRat::int(21));
        assert_eq!(exp.affine_half_width, search::ExactRat::int(10));
        assert_eq!(exp.buggy_affine_half_width, search::ExactRat::int(60));
    }

    #[test]
    fn ka_adv_moisture_replay_map() {
        let min_bytes = fs::read(adv_root().join("KA-ADV-MOISTURE/minimized.bin")).expect("read");
        let summary = replay::replay_ka_adv_moisture(&min_bytes).expect("replay");
        assert_eq!(summary.dry_lo, Ratio::new(9, 11).unwrap());
        assert_eq!(summary.dry_hi, Ratio::new(11, 9).unwrap());
        assert_eq!(summary.squared_lo, WideFrac::integer(81));
        assert_eq!(summary.squared_hi, WideFrac::integer(121));
        assert_eq!(summary.affine_lo, WideFrac::integer(240));
        assert_eq!(summary.affine_hi, WideFrac::integer(260));
        assert_eq!(summary.affine_half_width, WideFrac::integer(10));
    }

    #[test]
    fn ka_adv_interior_exact() {
        let exp = search::ka_adv_interior_expectation();
        assert_eq!(exp.f_zero, search::ExactRat::new(3, 20).unwrap());
        assert_eq!(exp.f_one, search::ExactRat::new(3, 20).unwrap());
        assert_eq!(exp.f_half, search::ExactRat::new(-1, 10).unwrap());
        assert_eq!(
            exp.endpoint_only_naive,
            search::SignCertOutcome::CertifiedPositive
        );
        assert_eq!(
            exp.endpoint_only_repaired,
            search::SignCertOutcome::Indeterminate
        );
        assert_eq!(
            exp.full_domain_enclosure,
            search::SignCertOutcome::RefutedNegativeInterior
        );
        assert_eq!(exp.adr_reg03_fail_min, search::ExactRat::int(-1));
        assert_eq!(exp.adr_reg03_pass_lo, search::ExactRat::new(1, 2).unwrap());
        assert_eq!(exp.adr_reg03_pass_hi, search::ExactRat::new(3, 2).unwrap());
    }

    #[test]
    fn cases_preserve_raw_and_minimized() {
        let issues = issues_jsonl_bytes();
        let root = adv_root();
        for key in ADVCASE_NAMED_REGRESSIONS {
            let v = verify_case_dir(&root, key, &issues).expect(key);
            assert!(!v.input_bytes.is_empty());
            assert!(!v.minimized_bytes.is_empty());
            assert_eq!(advcase_blob_digest(&v.input_bytes), v.case.input);
            assert_eq!(advcase_blob_digest(&v.minimized_bytes), v.case.minimized);
        }
    }

    #[test]
    fn prop_case_digest_sensitive() {
        // 256 cases under PhiloxKey { seed: 735, kernel: 0, tile: 0 }: flipping any one byte
        // of case.json, input.bin, or minimized.bin changes the case id or fails digest verification.
        let key = PhiloxKey {
            seed: 735,
            kernel: 0,
            tile: 0,
        };
        struct LoadedFixture {
            case_bytes: Vec<u8>,
            case: AdversarialCase,
            input_bytes: Vec<u8>,
            min_bytes: Vec<u8>,
        }

        let root = adv_root();
        let fixtures: Vec<LoadedFixture> = ADVCASE_NAMED_REGRESSIONS
            .iter()
            .map(|k| {
                let dir = root.join(k);
                let case_bytes = fs::read(dir.join("case.json")).expect("case");
                let case = AdversarialCase::from_p8(&case_bytes).expect("decode");
                let input_bytes = fs::read(dir.join("input.bin")).expect("input");
                let min_bytes = fs::read(dir.join("minimized.bin")).expect("min");
                LoadedFixture {
                    case_bytes,
                    case,
                    input_bytes,
                    min_bytes,
                }
            })
            .collect();

        for i in 0u32..256 {
            let blk = philox4x32_10(
                [i, 0, key.tile, key.kernel],
                [key.seed as u32, (key.seed >> 32) as u32],
            );
            let fx = &fixtures[(blk[0] as usize) % fixtures.len()];
            let orig_id = AdversarialCase::id_of_bytes(&fx.case_bytes);
            let mask = ((blk[2] & 0x7f) as u8).max(1);
            match blk[1] % 3 {
                0 => {
                    let mut mutated = fx.case_bytes.clone();
                    let pos = (blk[3] as usize) % mutated.len();
                    mutated[pos] ^= mask;
                    let new_id = AdversarialCase::id_of_bytes(&mutated);
                    assert_ne!(new_id, orig_id);
                }
                1 => {
                    let mut mutated = fx.input_bytes.clone();
                    let pos = (blk[3] as usize) % mutated.len();
                    mutated[pos] ^= mask;
                    assert_ne!(advcase_blob_digest(&mutated), fx.case.input);
                }
                _ => {
                    let mut mutated = fx.min_bytes.clone();
                    let pos = (blk[3] as usize) % mutated.len();
                    mutated[pos] ^= mask;
                    assert_ne!(advcase_blob_digest(&mutated), fx.case.minimized);
                }
            }
        }
    }
}
