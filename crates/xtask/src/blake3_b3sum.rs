//! b3sum cross-check of the lifted `xtask::blake3` (L-08), kept outside the lift so its bytes stay the origin's.

use crate::blake3::{hash_bytes, hash_domain};

/// `b3sum --no-names` and `b3sum --no-names --derive-key FMT-STACK-1/binary` (b3sum 1.8.7) over `i % 251` for i in
/// 0..n, the official BLAKE3 test-vector input, at the block, chunk and tree boundaries.
const VECTORS: &[(usize, &str, &str)] = &[
    (
        0,
        "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262",
        "723597bde2ab2f80980e2cf340a4c977b6c20ad7b4d1cf2b4063769a13e88b84",
    ),
    (
        1,
        "2d3adedff11b61f14c886e35afa036736dcd87a74d27b5c1510225d0f592e213",
        "0d16860237b3094e2290db8747522a9b3ee4931d299fbcb2ae4b514ae5345a81",
    ),
    (
        63,
        "e9bc37a594daad83be9470df7f7b3798297c3d834ce80ba85d6e207627b7db7b",
        "e3ae6429a56eb6d44f45c012ea82db22c55b194a4d8127ab65bc60de9e805dba",
    ),
    (
        64,
        "4eed7141ea4a5cd4b788606bd23f46e212af9cacebacdc7d1f4c6dc7f2511b98",
        "65b9a3103b218157e65e7247134c7d9b2b015df5e0d943334dd4e8714d6d7d69",
    ),
    (
        65,
        "de1e5fa0be70df6d2be8fffd0e99ceaa8eb6e8c93a63f2d8d1c30ecb6b263dee",
        "4b0d486d4456f05d79178d0330329c51ff25dabd4089d989cc1024e3c7d258f0",
    ),
    (
        1023,
        "10108970eeda3eb932baac1428c7a2163b0e924c9a9e25b35bba72b28f70bd11",
        "dc1d25c9d94500bd6505cbf3dd6cec4f0fbb080bed801198013bdd6f77be7970",
    ),
    (
        1024,
        "42214739f095a406f3fc83deb889744ac00df831c10daa55189b5d121c855af7",
        "ff4e1ba1e21f93da8c703dc1c7b5c6ea0a2733aab4182ba9562bca217ec68926",
    ),
    (
        1025,
        "d00278ae47eb27b34faecf67b4fe263f82d5412916c1ffd97c8cb7fb814b8444",
        "7232c8679bff45c8c037dcf8b765057245daf2dbb6d2c9a3a71bc2efdd0dbecc",
    ),
    (
        2048,
        "e776b6028c7cd22a4d0ba182a8bf62205d2ef576467e838ed6f2529b85fba24a",
        "ef8b862302ca320c394f64cba22e89439559e41aa14f65348addcb613522db36",
    ),
    (
        2049,
        "5f4d72f40d7a5f82b15ca2b2e44b1de3c2ef86c426c95c1af0b6879522563030",
        "ecee06e50e3ad578902fa6971076b3b25eaee4de4ccc27c6cbdab1736e271f20",
    ),
    (
        3072,
        "b98cb0ff3623be03326b373de6b9095218513e64f1ee2edd2525c7ad1e5cffd2",
        "daf2498e8206e691609e9e7eeb0b68fb58174bdacf3482a9bf6c0b147a4cc160",
    ),
    (
        3073,
        "7124b49501012f81cc7f11ca069ec9226cecb8a2c850cfe644e327d22d3e1cd3",
        "9c080050c1e01eeb59ef5d2f7f1aead13bbb521a0e176406278df6e67a746e6a",
    ),
    (
        4096,
        "015094013f57a5277b59d8475c0501042c0b642e531b0a1c8f58d2163229e969",
        "e48931572a17d706c4295fcce6e205bfc2463b811e975d505c8509d142b6c511",
    ),
    (
        4097,
        "9b4052b38f1c5fc8b1f9ff7ac7b27cd242487b3d890d15c96a1c25b8aa0fb995",
        "153c01e9ac7b3a53aa8d89aca1113ccff6d4a9d7b4479045201a8f32bb0ed6c9",
    ),
    (
        5121,
        "628bd2cb2004694adaab7bbd778a25df25c47b9d4155a55f8fbd79f2fe154cff",
        "15da3ee5b69e5817fdbc249b43de514da6dfba024cc6cbfdccae865cc9075351",
    ),
    (
        8193,
        "bab6c09cb8ce8cf459261398d2e7aef35700bf488116ceb94a36d0f5f1b7bc3b",
        "af6e39abb3bba8b29f98d37f538192c60b8e7ea2011ad935fc429373d0ff5852",
    ),
    (
        16384,
        "f875d6646de28985646f34ee13be9a576fd515f76b5b0a26bb324735041ddde4",
        "59b85e7497a7f5851dd324994360cbc32e9d38f539064eb5fd5c799b105cbb1f",
    ),
    (
        31744,
        "62b6960e1a44bcc1eb1a611a8d6235b6b4b78f32e7abc4fb4c6cdcce94895c47",
        "b026804de2c0df2bb942909f6c44a6c9339ea68aa50011036afc43f9ccdf14ae",
    ),
    (
        102400,
        "bc3e3d41a1146b069abffad3c0d44860cf664390afce4d9661f7902e7943e085",
        "43b762c7eaf4f1d72525094e3a5bc68f37c957084f3cc06e23e2d01dee16b868",
    ),
];

#[test]
fn blake3_official_vectors() {
    for &(n, want, _) in VECTORS {
        let input: Vec<u8> = (0..n).map(|i| (i % 251) as u8).collect();
        assert_eq!(hash_bytes(&input).to_hex(), want, "hash, length {n}");
    }
}

#[test]
fn blake3_derive_key_vectors() {
    for &(n, _, want) in VECTORS {
        let input: Vec<u8> = (0..n).map(|i| (i % 251) as u8).collect();
        assert_eq!(
            hash_domain("FMT-STACK-1/binary", &input).to_hex(),
            want,
            "derive_key, length {n}"
        );
    }
}

#[test]
fn blake3_vs_b3sum_10k() {
    // `b3sum --no-names` (1.8.7) over the 10^4 seeded inputs (testkit::RANDOM_SEED), chained.
    let got = crate::testkit::chain(
        crate::testkit::random_inputs()
            .iter()
            .map(|b| hash_bytes(b).to_hex()),
    );
    assert_eq!(
        got,
        "255b6807dc6fee3f9bb53f1b2d8d9b7444bc0a1ece62c92f4a389c633377e46b"
    );
}

/// L-08's golden (FMT-LIFT-1, B3D-WP-00-11): the official vectors in hash and derive_key mode and the 10^4 seeded
/// inputs, each equal to b3sum. `xtask check-lifts` runs it alone with `-- --exact blake3_b3sum::golden_l08`.
#[test]
fn golden_l08() {
    blake3_official_vectors();
    blake3_derive_key_vectors();
    blake3_vs_b3sum_10k();
    // What the golden compared, for GATE-LIFT-01's registered denominators (`xtask check-lifts`, BD-446).
    let inputs = crate::testkit::random_inputs().len();
    println!(
        "GOLDEN-CASES L-08 b3sum_vectors={} cases={} inputs={inputs}",
        VECTORS.len(),
        VECTORS.len() + inputs
    );
}

#[test]
fn blake3_provenance_header() {
    let text = include_str!("blake3.rs");
    let head: Vec<&str> = text.lines().take(4).collect();
    assert_eq!(
        head,
        [
            "//! Provenance: frankensim crates/fs-blake3/src/lib.rs @ f2cc89fb856c8a187c5ff93f786ab399ffb9fa87",
            "//! Licence: LICENSE sha256 32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509",
            "//! Changes: registries/lifts.toml L-08",
            "//! Excluded: 29–29, 642–761",
        ]
    );
}

#[test]
fn blake3_identity_removed() {
    let text = include_str!("blake3.rs");
    assert!(!text.lines().any(|l| l.trim() == "pub mod identity;"));
    // The origin's #[ignore]d timing A/B test (642–761) reads the wall clock, which S0 may not hold (BD-440).
    assert!(!text.contains("pass6_optimization_micro_ab_formatted_domain_stream"));
    assert!(!text.contains("Instant"));
    // 806 origin lines, 121 excluded (29 and 642–761), four header lines.
    assert_eq!(text.lines().count(), 806 - 121 + 4);
}

#[test]
fn blake3_lift_bytes_equal_origin() {
    // Undo the registered transform (drop the 4-line header, put back every line L-08's patch removes) and compare
    // with `git show f2cc89fb…:crates/fs-blake3/src/lib.rs | shasum -a 256` (blob 5cf0614a…).
    assert_eq!(
        crate::sha256::hex(&crate::lifts::tests::l08_origin()),
        "7ea44c785744564c6cd6a844fad088a99b3995991d6c8a06b952c467ee0287f1"
    );
}
