use super::*;
use crate::sha256;
use crate::testkit::splitmix;
use std::fs;
use std::path::PathBuf;

fn fixture(rel: &str) -> Vec<u8> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/deny")
        .join(rel);
    fs::read(&p)
        .map_err(|e| format!("{}: {e}", p.display()))
        .expect("fixture readable")
}

/// The plaintext `make_fixtures.py` compressed: 48 KiB, back-references up to 32 KiB.
const PLAIN_LEN: usize = 49_152;
const PLAIN_SHA256: &str = "a5cc0061b1628f3a9b9a7d29448d837a1489b33996bc9fc53fd6066075c183b3";

#[test]
fn crc32_check_value() {
    assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    assert_eq!(crc32(b""), 0);
}

#[test]
fn zlib_stored_dynamic_and_header_flags_decode_alike() {
    for name in ["level0.gz", "level1.gz", "level9.gz", "flags.gz"] {
        let out = gunzip(&fixture(&format!("inflate/{name}")))
            .map_err(|e| format!("{name}: {e}"))
            .expect("decodes");
        assert_eq!(out.len(), PLAIN_LEN, "{name}");
        assert_eq!(sha256::hex(&out), PLAIN_SHA256, "{name}");
    }
}

#[test]
fn fixed_huffman_member_decodes() {
    // gzip.compress(b"Hello, hello, hello, hello!", mtime=0): one fixed-Huffman block (BTYPE 01).
    let gz = [
        0x1f, 0x8b, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xf3, 0x48, 0xcd, 0xc9, 0xc9,
        0xd7, 0x51, 0xc8, 0xc0, 0xa4, 0x14, 0x01, 0xa1, 0x8e, 0xf4, 0x39, 0x1b, 0x00, 0x00, 0x00,
    ];
    assert_eq!((gz[10] >> 1) & 3, 1, "the vector is a fixed-Huffman block");
    assert_eq!(
        gunzip(&gz).expect("decodes"),
        b"Hello, hello, hello, hello!"
    );
}

#[test]
fn corrupt_or_truncated_members_refuse() {
    let good = fixture("inflate/level9.gz");
    let mut bad_crc = good.clone();
    let n = bad_crc.len();
    bad_crc[n - 8] ^= 1;
    assert!(gunzip(&bad_crc).expect_err("crc").contains("CRC-32"));
    let mut bad_size = good.clone();
    bad_size[n - 1] ^= 1;
    assert!(gunzip(&bad_size).expect_err("size").contains("size"));
    assert!(gunzip(&good[..n / 2]).is_err(), "truncated");
    assert!(
        gunzip(b"PK\x03\x04 not gzip at all")
            .expect_err("magic")
            .contains("not a gzip")
    );
}

#[test]
fn malformed_deflate_refuses() {
    assert!(
        inflate(&[0x07])
            .expect_err("btype 3")
            .contains("block type 3")
    );
    // A final stored block whose NLEN is not the complement of LEN.
    assert!(
        inflate(&[0x01, 0x05, 0x00, 0x00, 0x00])
            .expect_err("nlen")
            .contains("length check")
    );
    // A final stored block of 5 bytes with only 2 present.
    assert!(
        inflate(&[0x01, 0x05, 0x00, 0xfa, 0xff, b'a', b'b'])
            .expect_err("short")
            .contains("ends early")
    );
}

/// Wrap `data` as a gzip member of stored blocks of at most `chunk` bytes (the encoder side of BTYPE 00).
fn stored_gzip(data: &[u8], chunk: usize) -> Vec<u8> {
    let mut out = vec![0x1f, 0x8b, 0x08, 0x00, 0, 0, 0, 0, 0x00, 0xff];
    let blocks: Vec<&[u8]> = if data.is_empty() {
        vec![&[][..]]
    } else {
        data.chunks(chunk).collect()
    };
    for (i, b) in blocks.iter().enumerate() {
        out.push(u8::from(i + 1 == blocks.len()));
        let len = b.len() as u16;
        out.extend(len.to_le_bytes());
        out.extend((!len).to_le_bytes());
        out.extend(*b);
    }
    out.extend(crc32(data).to_le_bytes());
    out.extend((data.len() as u32).to_le_bytes());
    out
}

#[test]
fn property_stored_round_trip() {
    let mut state = 0x00FF_0014_u64;
    for _ in 0..200 {
        let len = (splitmix(&mut state) % 3000) as usize;
        let data: Vec<u8> = (0..len).map(|_| splitmix(&mut state) as u8).collect();
        let chunk = 1 + (splitmix(&mut state) % 700) as usize;
        assert_eq!(
            gunzip(&stored_gzip(&data, chunk)).expect("round trip"),
            data,
            "len {len} chunk {chunk}"
        );
    }
}

#[test]
fn tar_reads_gnu_pax_and_ustar_long_names() {
    let long = format!(
        "src/{}mod.rs",
        "a_long_module_path_that_needs_more_than_one_hundred_bytes_in_total/".repeat(2)
    );
    for (krate, form) in [
        ("rider-fixture-0.1.0", "GNU"),
        ("plain-fixture-0.1.0", "PAX"),
        ("foo-1.2.0", "ustar"),
    ] {
        let files = tar_files(&gunzip(&fixture(&format!("crates/{krate}.crate"))).expect("gunzip"))
            .expect("tar");
        let names: Vec<&str> = files.iter().map(|(p, _)| p.as_str()).collect();
        assert!(
            names.contains(&format!("{krate}/{long}").as_str()),
            "{form}: {names:?}"
        );
        assert!(
            names.contains(&format!("{krate}/LICENSE").as_str()),
            "{form}: {names:?}"
        );
    }
    let files = tar_files(&gunzip(&fixture("crates/rider-fixture-0.1.0.crate")).expect("gunzip"))
        .expect("tar");
    let licence = files
        .iter()
        .find(|(p, _)| p == "rider-fixture-0.1.0/LICENSE")
        .expect("LICENSE");
    let repo_licence =
        fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../LICENSE")).expect("LICENSE");
    assert_eq!(
        licence.1, repo_licence,
        "the archive carries this repository's LICENSE bytes"
    );
}
