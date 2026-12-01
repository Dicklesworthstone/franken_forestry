use super::*;
use crate::stack::Sha256;

#[path = "../../tests/support/archive_writer.rs"]
mod writer;

use writer::{crate_archive, gzip, tar, tar_with, zip, zip_with};

const TARGET: &str = "fixture-target";
const APPROVAL_PATH: &str = "docs/delivery/approvals/fixture-target.txt";
const APPROVAL: &[u8] = b"owner approval for fixture-target\n";

/// The repository's LICENSE, the shared 73-line §30.7 text; its SHA-256 is asserted before any fixture uses it.
fn licence() -> Vec<u8> {
    let bytes = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../LICENSE")).to_vec();
    assert_eq!(sha256::hex(&bytes), LICENSE_SHA256, "fixture LICENSE");
    assert_eq!(bytes.iter().filter(|b| **b == b'\n').count(), 73);
    bytes
}

/// `text` with one byte changed in 1-based `line` (its first ASCII letter, case-swapped).
fn altered(text: &[u8], line: usize) -> Vec<u8> {
    let mut out = text.to_vec();
    let start = if line == 1 {
        0
    } else {
        text.iter()
            .enumerate()
            .filter(|(_, b)| **b == b'\n')
            .nth(line - 2)
            .map(|(i, _)| i + 1)
            .expect("line exists")
    };
    let at = (start..text.len())
        .find(|&i| text[i].is_ascii_alphabetic())
        .expect("a letter");
    assert!(
        text[start..at].iter().all(|b| *b != b'\n'),
        "line {line} has a letter"
    );
    out[at] ^= 0x20;
    out
}

fn listed(artifact: &[u8], restricted: bool) -> Targets {
    Targets {
        version: 1,
        targets: vec![Target {
            target: TARGET.to_owned(),
            artifact_sha256: sha256::hex(artifact),
            approval_sha256: sha256::hex(APPROVAL),
            approval_path: APPROVAL_PATH.to_owned(),
            restricted_party: restricted,
        }],
    }
}

fn approved(_: &str) -> Option<Vec<u8>> {
    Some(APPROVAL.to_vec())
}

/// Release `artifact` to TARGET against a registry listing it (matching bytes, approval present, not restricted).
fn release_listed(artifact: &[u8]) -> Vec<String> {
    release(
        artifact,
        TARGET,
        Ok(&listed(artifact, false)),
        &[],
        &approved,
    )
}

/// The one condition a release fails, which must contain `needle`.
fn only(conditions: &[String], needle: &str) {
    assert_eq!(conditions.len(), 1, "{conditions:#?}");
    assert!(conditions[0].contains(needle), "{conditions:#?}");
}

fn release_tar() -> Vec<u8> {
    let l = licence();
    tar(&[
        ("fforest-0.1.0/LICENSE", &l),
        ("fforest-0.1.0/bin/fforest", b"\x7fELF"),
    ])
}

// ---- FMT-DISTTGT-1 ----

#[test]
fn m0_registry_is_version_1_no_rows() {
    let bytes = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../registries/distribution_targets.toml"
    ));
    let t = parse_targets(bytes).expect("M0 registry decodes");
    assert_eq!(
        t,
        Targets {
            version: 1,
            targets: Vec::new()
        }
    );
}

fn row_text(target: &str, artifact: &str) -> String {
    format!(
        "[[target]]\ntarget = \"{target}\"\nartifact_sha256 = \"{artifact}\"\napproval_sha256 = \"{}\"\n\
         approval_path = \"{APPROVAL_PATH}\"\nrestricted_party = false\n",
        "b".repeat(64)
    )
}

#[test]
fn registry_row_round_trips() {
    let text = format!("version = 1\n{}", row_text(TARGET, &"a".repeat(64)));
    let t = parse_targets(text.as_bytes()).expect("decodes");
    assert_eq!(t.targets.len(), 1);
    assert_eq!(t.targets[0].approval_path, APPROVAL_PATH);
    assert!(!t.targets[0].restricted_party);
}

#[test]
fn duplicate_target_refused() {
    let a = "a".repeat(64);
    let text = format!(
        "version = 1\n{}{}",
        row_text(TARGET, &a),
        row_text(TARGET, &a)
    );
    let e = parse_targets(text.as_bytes()).expect_err("duplicate");
    assert!(e.contains("duplicate target `fixture-target`"), "{e}");
}

#[test]
fn uppercase_hex_refused() {
    let text = format!("version = 1\n{}", row_text(TARGET, &"A".repeat(64)));
    let e = parse_targets(text.as_bytes()).expect_err("uppercase");
    assert!(
        e.contains("`artifact_sha256` must be 64 lowercase hex"),
        "{e}"
    );
}

#[test]
fn version_not_1_refused() {
    for text in ["version = 2\n", "version = \"1\"\n", "\n"] {
        let e = parse_targets(text.as_bytes()).expect_err("version");
        assert!(e.contains("version"), "{e}");
    }
}

#[test]
fn registry_shape_refused() {
    let base = format!("version = 1\n{}", row_text(TARGET, &"a".repeat(64)));
    for (from, to, needle) in [
        (
            APPROVAL_PATH,
            "../approval.txt",
            "`approval_path` must be a repository path",
        ),
        (
            APPROVAL_PATH,
            "/abs/approval.txt",
            "`approval_path` must be a repository path",
        ),
        (
            "restricted_party = false",
            "restricted_party = \"no\"",
            "must be a bool",
        ),
        (
            "restricted_party = false\n",
            "",
            "`restricted_party` is missing",
        ),
        (
            "restricted_party = false",
            "restricted_party = false\nnote = \"x\"",
            "unexpected key `note`",
        ),
    ] {
        let text = base.replacen(from, to, 1);
        assert_ne!(text, base);
        let e = parse_targets(text.as_bytes()).expect_err(needle);
        assert!(e.contains(needle), "{e}");
    }
}

// ---- release mode ----

#[test]
fn rider_constants_pinned() {
    assert_eq!(
        RIDER_SHA256,
        "f96c1ed70c33ff04100c64c15be59c886a39fd3c2b4ea0bef3f886c587e60053"
    );
    assert_eq!(
        LICENSE_SHA256,
        "32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509"
    );
    let l = licence();
    let slice = rider_slice(&l).expect("62 lines");
    assert_eq!(slice.iter().filter(|b| **b == b'\n').count(), 51);
    assert_eq!(sha256::hex(slice), RIDER_SHA256);
}

#[test]
fn listed_target_matching_bytes_exit_0() {
    assert_eq!(release_listed(&release_tar()), Vec::<String>::new());
}

#[test]
fn missing_rider_refuses_269() {
    let a = tar(&[("fforest-0.1.0/README", b"no licence")]);
    only(&release_listed(&a), "missing rider: no root LICENSE member");
}

#[test]
fn altered_rider_refuses_269() {
    let a = tar(&[("LICENSE", &altered(&licence(), 30))]);
    only(&release_listed(&a), "missing or altered rider");
}

#[test]
fn crlf_rider_refuses_269() {
    let crlf: Vec<u8> = licence()
        .iter()
        .flat_map(|b| {
            if *b == b'\n' {
                vec![b'\r', b'\n']
            } else {
                vec![*b]
            }
        })
        .collect();
    let a = tar(&[("LICENSE", &crlf)]);
    only(&release_listed(&a), "missing or altered rider");
}

#[test]
fn held_archive_refuses_269() {
    let a = release_tar();
    let held = vec!["`rider-fixture@0.1.0`".to_owned()];
    let c = release(&a, TARGET, Ok(&listed(&a, false)), &held, &approved);
    only(&c, "held archive blocks every release");
}

#[test]
fn any_held_row_blocks_every_release_269() {
    // Held rows for packages the artifact has nothing to do with still block it, and all are named.
    let a = release_tar();
    let held = vec!["`unrelated@1.0.0`".to_owned(), "`other@2.0.0`".to_owned()];
    let c = release(&a, TARGET, Ok(&listed(&a, false)), &held, &approved);
    only(&c, "`unrelated@1.0.0`, `other@2.0.0` held");
}

#[test]
fn unlisted_target_refuses_269() {
    let a = release_tar();
    let c = release(&a, "another-target", Ok(&listed(&a, false)), &[], &approved);
    only(&c, "target `another-target` is not listed");
}

#[test]
fn empty_m0_allowlist_refuses_269() {
    let a = release_tar();
    let empty = Targets {
        version: 1,
        targets: Vec::new(),
    };
    let c = release(&a, TARGET, Ok(&empty), &[], &approved);
    only(
        &c,
        "the M0 allowlist registries/distribution_targets.toml is empty",
    );
}

#[test]
fn invalid_registry_refuses_269() {
    let a = release_tar();
    let c = release(&a, TARGET, Err("bad registry"), &[], &approved);
    only(&c, "bad registry; no target can be approved");
}

#[test]
fn approval_bytes_mismatch_refuses_269() {
    let a = release_tar();
    let other = |_: &str| Some(b"a different approval\n".to_vec());
    let c = release(&a, TARGET, Ok(&listed(&a, false)), &[], &other);
    only(&c, "unapproved target `fixture-target`");
}

#[test]
fn approval_file_missing_refuses_269() {
    let a = release_tar();
    let c = release(&a, TARGET, Ok(&listed(&a, false)), &[], &|_| None);
    only(
        &c,
        "approval file `docs/delivery/approvals/fixture-target.txt` is missing",
    );
}

#[test]
fn artifact_sha256_mismatch_refuses_269() {
    let a = release_tar();
    let mut other = a.clone();
    other.extend_from_slice(&[0u8; 512]);
    let c = release(&other, TARGET, Ok(&listed(&a, false)), &[], &approved);
    only(&c, "differs from target `fixture-target`'s artifact_sha256");
}

#[test]
fn restricted_party_refuses_269() {
    let a = release_tar();
    let c = release(&a, TARGET, Ok(&listed(&a, true)), &[], &approved);
    only(&c, "is a Restricted Party");
}

// ---- B3D-WP-00-34 (2): formats ----

#[test]
fn tar_pax_passes() {
    let l = licence();
    let long = format!("fforest-0.1.0/{}/notes.txt", "d".repeat(120));
    let a = tar_with(&[("fforest-0.1.0/LICENSE", &l), (&long, b"x")], true);
    let (format, files) = members(&a).expect("reads");
    assert_eq!(format, Format::Tar);
    assert!(
        files.iter().any(|(n, _)| *n == long),
        "{:?}",
        files.iter().map(|f| &f.0).collect::<Vec<_>>()
    );
    assert_eq!(release_listed(&a), Vec::<String>::new());
}

#[test]
fn tar_gz_passes() {
    let a = gzip(&release_tar());
    assert_eq!(members(&a).expect("reads").0, Format::TarGz);
    assert_eq!(release_listed(&a), Vec::<String>::new());
}

#[test]
fn zip_stored_passes() {
    let l = licence();
    let a = zip(&[("LICENSE", &l), ("fforest", b"bin")], false);
    assert_eq!(members(&a).expect("reads").0, Format::Zip);
    assert_eq!(release_listed(&a), Vec::<String>::new());
}

#[test]
fn zip_deflate_passes() {
    let l = licence();
    let a = zip(&[("fforest/LICENSE", &l), ("fforest/bin", b"bin")], true);
    let (_, files) = members(&a).expect("reads");
    assert_eq!(files[0].1, l, "inflated LICENSE equals the original bytes");
    assert_eq!(release_listed(&a), Vec::<String>::new());
}

fn refused_format(bytes: Vec<u8>, name: &str) {
    let c = release_listed(&bytes);
    only(&c, &format!("artifact: {name} archives are not read"));
}

#[test]
fn tar_xz_refuses_269() {
    refused_format(
        [&[0xFD, b'7', b'z', b'X', b'Z', 0][..], &release_tar()].concat(),
        "xz",
    );
}

#[test]
fn tar_bz2_refuses_269() {
    refused_format([&b"BZh91AY&SY"[..], &release_tar()].concat(), "bzip2");
}

#[test]
fn tar_zst_refuses_269() {
    refused_format(
        [&[0x28, 0xB5, 0x2F, 0xFD][..], &release_tar()].concat(),
        "zstd",
    );
}

#[test]
fn seven_zip_refuses_269() {
    refused_format(
        [&[b'7', b'z', 0xBC, 0xAF, 0x27, 0x1C][..], &release_tar()].concat(),
        "7z",
    );
}

#[test]
fn zip_with_other_compression_refuses_269() {
    let l = licence();
    let c = release_listed(&zip_with(&[("LICENSE", &l)], 12));
    only(
        &c,
        "uses bzip2 compression (only stored and deflate are read)",
    );
}

#[test]
fn gzip_without_tar_refuses_269() {
    only(
        &release_listed(&gzip(&licence())),
        "a gzip stream that holds no tar",
    );
}

// ---- B3D-WP-00-34 (3): the root LICENSE ----

#[test]
fn licence_at_root_passes() {
    let l = licence();
    let a = tar(&[
        ("LICENSE", &l),
        ("bin/fforest", b"x"),
        ("docs/README", b"y"),
    ]);
    assert_eq!(release_listed(&a), Vec::<String>::new());
}

#[test]
fn licence_under_single_top_dir_passes() {
    assert_eq!(release_listed(&release_tar()), Vec::<String>::new());
}

#[test]
fn two_top_dirs_no_root_licence_refuses_269() {
    let l = licence();
    let a = tar(&[("a/LICENSE", &l), ("b/LICENSE", &l)]);
    only(
        &release_listed(&a),
        "no root LICENSE member (looked for `LICENSE`)",
    );
}

#[test]
fn two_licence_candidates_refuses_269() {
    let l = licence();
    let a = tar(&[("LICENSE", &l), ("bin", b"x"), ("./LICENSE", &l)]);
    only(&release_listed(&a), "2 root LICENSE candidates `LICENSE`");
}

#[test]
fn nested_licence_is_not_the_root_one() {
    let l = licence();
    let a = tar(&[("LICENSE", b"MIT"), ("pkg/LICENSE", &l)]);
    only(&release_listed(&a), "missing or altered rider");
}

#[test]
fn path_traversal_member_refused() {
    let l = licence();
    for name in [
        "../LICENSE",
        "/etc/LICENSE",
        "a/../../LICENSE",
        "a\\..\\LICENSE",
        "C:/LICENSE",
    ] {
        let a = tar(&[("LICENSE", &l), (name, b"x")]);
        only(&release_listed(&a), "escapes the archive");
        let z = zip(&[("LICENSE", &l), (name, b"x")], false);
        only(&release_listed(&z), "escapes the archive");
    }
}

#[test]
fn normalise_member_names() {
    assert_eq!(normalise("./a//b/./c").as_deref(), Ok("a/b/c"));
    assert!(normalise("./").is_err());
    assert!(
        normalise("a/..b/c").is_ok(),
        "`..b` is a name, not a parent"
    );
}

/// Property: for a valid release, changing any one content byte inside LICENSE lines 12–62 flips it to 269, and
/// changing a content byte in lines 1–11 or 63–73 leaves the rider check passing (the slice, not the whole file, is
/// the proof). Line terminators are kept: turning an LF into another byte, or a byte into an LF, renumbers the lines.
#[test]
fn property_slice_only() {
    let l = licence();
    let starts: Vec<usize> = std::iter::once(0)
        .chain(
            l.iter()
                .enumerate()
                .filter(|(_, b)| **b == b'\n')
                .map(|(i, _)| i + 1),
        )
        .collect();
    let mut state = 0x2545_F491_4F6C_DD1Du64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let (mut inside, mut outside) = (0, 0);
    for _ in 0..200 {
        let at = loop {
            let at = (next() % l.len() as u64) as usize;
            if l[at] != b'\n' {
                break at;
            }
        };
        let line = starts.iter().rposition(|s| *s <= at).expect("a line") + 1;
        let mut changed = l.clone();
        changed[at] = loop {
            let b = l[at].wrapping_add(1 + (next() % 255) as u8);
            if b != b'\n' {
                break b;
            }
        };
        let c = release_listed(&tar(&[("LICENSE", &changed)]));
        if (RIDER_FIRST_LINE..=RIDER_LAST_LINE).contains(&line) {
            inside += 1;
            only(&c, "missing or altered rider");
        } else {
            outside += 1;
            assert!(c.is_empty(), "line {line} byte {at}: {c:#?}");
        }
    }
    assert!(inside > 0 && outside > 0, "both regions sampled");
}

// ---- internal mode ----

const INDEX: &str = "index.crates.io-fixture";

/// A temporary CARGO_HOME whose registry cache holds `crates` (file name, bytes); left in place.
fn cargo_home_with(tag: &str, crates: &[(String, Vec<u8>)]) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let home =
        std::env::temp_dir().join(format!("fflicences-{tag}-{}-{nanos}", std::process::id()));
    let cache = home.join("registry").join("cache").join(INDEX);
    fs::create_dir_all(&cache).expect("mkdir");
    for (file, bytes) in crates {
        fs::write(cache.join(file), bytes).expect("write crate");
    }
    home
}

struct Krate {
    name: &'static str,
    version: &'static str,
    bytes: Vec<u8>,
}

impl Krate {
    fn new(name: &'static str, version: &'static str, files: &[(&str, &[u8])]) -> Krate {
        Krate {
            name,
            version,
            bytes: crate_archive(name, version, files),
        }
    }

    fn id(&self) -> String {
        format!("{}@{}", self.name, self.version)
    }

    fn lock(&self) -> LockPackage {
        LockPackage {
            name: self.name.to_owned(),
            version: self.version.to_owned(),
            source: Some("registry+https://github.com/rust-lang/crates.io-index".to_owned()),
            checksum: Some(sha256::hex(&self.bytes)),
        }
    }

    fn file(&self) -> (String, Vec<u8>) {
        (
            format!("{}-{}.crate", self.name, self.version),
            self.bytes.clone(),
        )
    }

    fn row(&self, disposition: Disposition) -> ArchiveLicence {
        ArchiveLicence {
            package: self.id(),
            archive_sha256: Sha256(sha256::digest(&self.bytes)),
            repo_licence_sha256: Sha256([0; 32]),
            manifest_licence: "MIT".to_owned(),
            disposition,
        }
    }

    fn archive_row(&self, member: &str, body: &[u8]) -> ArchiveLicence {
        self.row(Disposition::Archive {
            member_path: member.to_owned(),
            member_sha256: Sha256(sha256::digest(body)),
        })
    }
}

const MIT_MANIFEST: &[u8] = b"[package]\nname = \"x\"\nversion = \"0.1.0\"\nlicense = \"MIT\"\n";

fn rider_crate() -> Krate {
    Krate::new(
        "rider",
        "0.1.0",
        &[
            ("Cargo.toml", MIT_MANIFEST),
            ("LICENSE", &licence()),
            ("src/lib.rs", b""),
        ],
    )
}

fn plain_crate() -> Krate {
    Krate::new(
        "plain",
        "1.0.0",
        &[
            ("Cargo.toml", MIT_MANIFEST),
            ("LICENSE", b"MIT License\n"),
            ("src/lib.rs", b""),
        ],
    )
}

fn run(rows: &[ArchiveLicence], krates: &[&Krate], tag: &str) -> Internal {
    let files: Vec<(String, Vec<u8>)> = krates.iter().map(|k| k.file()).collect();
    let home = cargo_home_with(tag, &files);
    let lock: Vec<LockPackage> = krates.iter().map(|k| k.lock()).collect();
    internal(rows, &lock, &cache_dirs(&home)).expect("all crates cached")
}

fn refused(o: &Internal, needle: &str) {
    assert!(
        o.findings.iter().any(|f| f.contains(needle)),
        "no finding with `{needle}`: {:#?}",
        o.findings
    );
}

#[test]
fn clean_rows_exit_0() {
    let (r, p) = (rider_crate(), plain_crate());
    let o = run(&[r.archive_row("LICENSE", &licence())], &[&r, &p], "clean");
    assert_eq!(o.findings, Vec::<String>::new());
    assert_eq!(o.riders, vec![(r.id(), "LICENSE".to_owned())]);
    assert_eq!((o.packages, o.rows), (2, 1));
    let held = run(&[r.row(Disposition::Held)], &[&r, &p], "clean-held");
    assert_eq!(held.findings, Vec::<String>::new());
}

#[test]
fn missing_archive_row_refuses_518() {
    let (r, p) = (rider_crate(), plain_crate());
    let o = run(&[], &[&r, &p], "missing-row");
    assert_eq!(o.findings.len(), 1, "{:#?}", o.findings);
    refused(
        &o,
        "rider crate `rider@0.1.0` (LICENSE) has no [[archive_licence]] row",
    );
}

#[test]
fn archive_sha256_mismatch_refuses_518() {
    let r = rider_crate();
    let mut row = r.row(Disposition::Held);
    row.archive_sha256 = Sha256([7; 32]);
    let o = run(&[row], &[&r], "archive-sha");
    refused(&o, "[[archive_licence]] `rider@0.1.0`: archive_sha256 0707");
}

#[test]
fn crate_sha256_is_lock_checksum() {
    let r = rider_crate();
    let home = cargo_home_with("lock-checksum", &[r.file()]);
    let mut lock = r.lock();
    lock.checksum = Some("0".repeat(64));
    let o = internal(&[r.row(Disposition::Held)], &[lock], &cache_dirs(&home)).expect("cached");
    refused(&o, "but Cargo.lock's checksum is 0000");
}

#[test]
fn repo_licence_sha256_is_not_refetched() {
    // B3D-WP-00-34 (4): repo_licence_sha256 is admission evidence. Any value passes, and the check reads only the
    // registry cache (the run below has no repository path and no network).
    let r = rider_crate();
    for fill in [0u8, 0xab] {
        let mut row = r.archive_row("LICENSE", &licence());
        row.repo_licence_sha256 = Sha256([fill; 32]);
        assert_eq!(
            run(&[row], &[&r], "repo-licence").findings,
            Vec::<String>::new()
        );
    }
}

#[test]
fn archive_disposition_without_member_refuses_518() {
    let root = cargo_home_with("no-member", &[]);
    fs::write(root.join("Cargo.toml"), "[workspace]\n").expect("write");
    fs::write(root.join("Cargo.lock"), "version = 4\n").expect("write");
    fs::write(
        root.join(stack::LOCK),
        format!(
            "[[archive_licence]]\npackage = \"rider@0.1.0\"\narchive_sha256 = \"{0}\"\nrepo_licence_sha256 = \"{0}\"\n\
             manifest_licence = \"MIT\"\ndisposition = \"archive\"\n",
            "a".repeat(64)
        ),
    )
    .expect("write");
    let (code, lines) = run_internal(&root, &[]);
    assert_eq!(code, ROW_EXIT, "{lines:#?}");
    assert!(
        lines[0].starts_with("FFOREST-REF-518 DependencyRowIncomplete: "),
        "{lines:#?}"
    );
    assert!(lines[0].contains("requires member_path"), "{lines:#?}");
}

#[test]
fn member_sha256_mismatch_refuses_518() {
    let r = rider_crate();
    let o = run(
        &[r.archive_row("LICENSE", b"other bytes")],
        &[&r],
        "member-sha",
    );
    refused(&o, "member_sha256 ");
    refused(&o, "differs from `LICENSE`'s SHA-256");
    let o = run(&[r.archive_row("COPYING", b"x")], &[&r], "member-path");
    refused(&o, "member_path `COPYING` is not in the archive");
}

#[test]
fn manifest_mit_over_rider_still_checked() {
    // The manifest says MIT; the archive's LICENSE carries the rider, at an offset other than lines 12–62.
    let mut shifted = b"Extra header line\n".to_vec();
    shifted.extend(licence());
    let k = Krate::new(
        "shifted",
        "0.2.0",
        &[("Cargo.toml", MIT_MANIFEST), ("LICENSE", &shifted)],
    );
    let o = run(&[], &[&k], "mit-over-rider");
    refused(
        &o,
        "rider crate `shifted@0.2.0` (LICENSE) has no [[archive_licence]] row",
    );
    let o = run(
        &[k.archive_row("LICENSE", &shifted)],
        &[&k],
        "mit-over-rider-row",
    );
    assert_eq!(o.findings.len(), 1, "{:#?}", o.findings);
    refused(
        &o,
        "`LICENSE` carries the rider, but its lines 12–62 do not hash to the pinned rider",
    );
}

#[test]
fn license_file_member_read() {
    let manifest =
        b"[package]\nname = \"lf\"\nversion = \"0.3.0\"\nlicense-file = \"legal/TERMS.txt\"\n";
    let k = Krate::new(
        "lf",
        "0.3.0",
        &[("Cargo.toml", manifest), ("legal/TERMS.txt", &licence())],
    );
    let o = run(&[], &[&k], "license-file");
    assert_eq!(o.riders, vec![(k.id(), "legal/TERMS.txt".to_owned())]);
    refused(
        &o,
        "rider crate `lf@0.3.0` (legal/TERMS.txt) has no [[archive_licence]] row",
    );
    assert_eq!(
        license_file(b"[package]\nlicense-file=\"A\"\n[dependencies]\n").as_deref(),
        Some("A")
    );
    assert_eq!(license_file(b"[badges]\nlicense-file = \"A\"\n"), None);
}

#[test]
fn crate_read_from_cargo_home_cache() {
    let r = rider_crate();
    let home = cargo_home_with("cache", &[r.file()]);
    let dirs = cache_dirs(&home);
    assert_eq!(dirs, vec![home.join("registry").join("cache").join(INDEX)]);
    let o = internal(&[r.row(Disposition::Held)], &[r.lock()], &dirs).expect("found in the cache");
    assert_eq!(o.findings, Vec::<String>::new());
    assert_eq!(o.packages, 1);
}

#[test]
fn missing_crate_exits_5_no_code() {
    let r = rider_crate();
    let home = cargo_home_with("empty", &[]);
    let e = internal(&[], &[r.lock()], &cache_dirs(&home)).expect_err("no .crate");
    assert!(
        e.0.contains("no `rider-0.1.0.crate` in the registry cache"),
        "{e}"
    );
    let root = cargo_home_with("empty-root", &[]);
    fs::write(root.join("Cargo.toml"), "[workspace]\n").expect("write");
    let lock = format!(
        "version = 4\n\n[[package]]\nname = \"rider\"\nversion = \"0.1.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"{}\"\n",
        sha256::hex(&r.bytes)
    );
    fs::write(root.join("Cargo.lock"), lock).expect("write");
    fs::write(root.join(stack::LOCK), "").expect("write");
    let (code, lines) = run_internal(&root, &cache_dirs(&home));
    assert_eq!(code, LOAD_EXIT, "{lines:#?}");
    assert!(
        lines.iter().all(|l| !l.contains("FFOREST-REF-")),
        "{lines:#?}"
    );
}

#[test]
fn deny_fixture_crates_clean_with_their_rows() {
    // BD-014's fixture lock and crates, with its held row for rider-fixture: clean internally (held blocks release
    // only); without the row, 518.
    let fx = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/deny");
    let lock = deny::parse_lock(
        "Cargo.lock",
        &fs::read(fx.join("clean/Cargo.lock")).expect("lock"),
    )
    .expect("parses");
    let stack_text = fs::read(fx.join("clean/franken-stack.lock")).expect("stack");
    let doc = toml::parse(stack::LOCK, &stack_text).expect("toml");
    let rows = stack::decode(&doc).expect("decodes").archive_licences;
    let dirs = vec![fx.join("crates")];
    let o = internal(&rows, &lock, &dirs).expect("crates present");
    assert_eq!(o.findings, Vec::<String>::new());
    assert_eq!(
        o.riders,
        vec![("rider-fixture@0.1.0".to_owned(), "LICENSE".to_owned())]
    );
    let o = internal(&[], &lock, &dirs).expect("crates present");
    refused(
        &o,
        "rider crate `rider-fixture@0.1.0` (LICENSE) has no [[archive_licence]] row",
    );
}
