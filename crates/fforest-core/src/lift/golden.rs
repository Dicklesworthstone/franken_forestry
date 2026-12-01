//! Goldens of the fforest-core lifts (the FMT-LIFT-1 `golden` of rows L-01, L-02 and L-03). Forestry's own code, never
//! part of a lifted file; `xtask check-lifts` runs each golden alone with
//! `cargo test -p fforest-core --locked -- --exact <golden>`.
//!
//! The corpora live under `crates/fforest-core/tests/golden/lift/<lift id>/` (B3D-WP-14-04, B3D-WP-14-60): `inputs.json`
//! drawn here, `origin.json` written by `crates/xtask/golden_gen/gen.rs` from a `git archive` export of the pin, and
//! `generator.json` recording how. Draw rule (the generator's doc repeats it):
//! - `seed` and `tile` are the first 12 bytes, little-endian, of BLAKE3 derive_key("FFOREST-SEEDROOT-1") over the
//!   domain "GATE-LIFT-01/<lift id>/v1" (B3D-WP-05a-49); `kernel` is 0;
//! - draw j is philox4x32_10([j lo, j hi, tile, kernel], [seed lo, seed hi]) (the §12.4 word layout);
//! - L-03: key k is words 0..2 of draw k and counter base k is draw 16 + k (k < 16); block (k, j) for j < 10,000 is
//!   philox4x32_10 at the base with word 0 advanced by j (wrapping);
//! - L-01: the length of input i (i < 10,000) comes from draw i (`l01_length`); the bytes are the byte stream of draws
//!   10,000, 10,001, … (words 0..4, little-endian), inputs taking consecutive, disjoint runs.
//! - L-02: the length of sum vector v (v < 10,000) comes from draw v (`l02_length`); element k of the concatenated
//!   vectors is `l02_element` of draw 10,000 + k and of the previous element of its vector; trig argument i
//!   (i < 10,000) is `l02_trig_arg(i, draw 2^32 + i)`, the first 5,000 with |x| ≤ 2^20 (`TRIG_DOMAIN`) and the rest
//!   above it. inputs.json lists the lengths and the arguments' f64 bits; origin.json the origin's f64 bits.
//!
//! The 160,000 L-03 blocks are compared through one BLAKE3 per key over their little-endian bytes (and each key's
//! first block in full), so `origin.json` stays small; any differing bit changes that key's digest.

use super::dd::Dd;
use super::det::{TRIG_DOMAIN, cos, sin, sin_cos, tan};
use super::hash::{Blake3, DomainHasher, hash_bytes, hash_domain};
use super::payne::reduce_pio2_large;
use super::philox::{philox4x32_10, philox4x32_10_batch};
use core::f64::consts::{FRAC_2_PI, FRAC_PI_2};

const SEEDROOT: &str = "FFOREST-SEEDROOT-1";
const INPUTS: u64 = 10_000;
const KEYS: usize = 16;
const DRAWS: u32 = 10_000;
/// Block, chunk and tree boundaries (and their neighbours) for a quarter of the L-01 lengths.
const EDGES: [u64; 16] = [
    0, 1, 63, 64, 65, 1023, 1024, 1025, 2047, 2048, 2049, 3072, 4096, 4097, 8192, 8193,
];

// BLAKE3 of the committed golden files, from `b3sum` when they were frozen. A change to any of them is a new GATE-LIFT-01
// run, never an edit here alone.
const L01_VECTORS_B3: &str = "5ac7b61bc38c202ef7a8405f0e4a9ef7579f0d5ef50035ee6574c87fa3228ab7";
const L01_INPUTS_B3: &str = "261d161da6cff240df11c96ec56219805056743bad0728ac778d6ce09bc0ef17";
const L01_ORIGIN_B3: &str = "b5f4c508dec000b8901a2b4a2726b08def8431b8ad6b6865159440fe54129fd9";
const L03_INPUTS_B3: &str = "3b5d1542cbff2b4f4cd60a107af6527501ac85dc31cf6d90a3feafa3d3903ea0";
const L03_ORIGIN_B3: &str = "ef8b26023171f00077a0ad378517ac5e560477a80dc6ce708cf9ce0033b630ec";

// The golden corpora and the sources they check are embedded at compile time: fforest-core is S0, whose tests read no
// files at run time (INV-CX-1, B3D-WP-00-33; `include_str!` is always allowed).
fn file(lift: &str, name: &str) -> String {
    match (lift, name) {
        ("L-01", "test_vectors.json") => {
            include_str!("../../tests/golden/lift/L-01/test_vectors.json")
        }
        ("L-01", "inputs.json") => include_str!("../../tests/golden/lift/L-01/inputs.json"),
        ("L-01", "origin.json") => include_str!("../../tests/golden/lift/L-01/origin.json"),
        ("L-03", "inputs.json") => include_str!("../../tests/golden/lift/L-03/inputs.json"),
        ("L-03", "origin.json") => include_str!("../../tests/golden/lift/L-03/origin.json"),
        ("L-02", "inputs.json") => include_str!("../../tests/golden/lift/L-02/inputs.json"),
        ("L-02", "origin.json") => include_str!("../../tests/golden/lift/L-02/origin.json"),
        ("L-02", "generator.json") => include_str!("../../tests/golden/lift/L-02/generator.json"),
        _ => panic!("no golden file {lift}/{name}"),
    }
    .to_owned()
}

fn source(rel: &str) -> String {
    match rel {
        "../registries/lifts.toml" => include_str!("../../../../registries/lifts.toml"),
        "src/lift/hash.rs" => include_str!("hash.rs"),
        "src/lift/mod.rs" => include_str!("mod.rs"),
        "src/lift/philox.rs" => include_str!("philox.rs"),
        "src/lift/det.rs" => include_str!("det.rs"),
        "src/lift/det/extended.rs" => include_str!("det/extended.rs"),
        "src/lift/dd.rs" => include_str!("dd.rs"),
        "src/lift/eft.rs" => include_str!("eft.rs"),
        "src/lift/payne.rs" => include_str!("payne.rs"),
        _ => panic!("no embedded source {rel}"),
    }
    .to_owned()
}

/// The JSON array or scalar after `"<key>":` in `text`, as its raw text.
fn raw<'t>(text: &'t str, key: &str) -> &'t str {
    let tag = format!("\"{key}\":");
    let at = text
        .find(&tag)
        .unwrap_or_else(|| panic!("no `{key}` in the golden file"));
    let rest = &text[at + tag.len()..];
    if rest.starts_with('[') {
        let mut depth = 0i32;
        for (i, c) in rest.char_indices() {
            depth += match c {
                '[' => 1,
                ']' => -1,
                _ => 0,
            };
            if depth == 0 {
                return &rest[..=i];
            }
        }
        panic!("`{key}`: unterminated array");
    }
    &rest[..rest.find([',', '}']).unwrap_or(rest.len())]
}

fn ints(text: &str, key: &str) -> Vec<u64> {
    raw(text, key)
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().expect("a u64"))
        .collect()
}

fn hexes(text: &str, key: &str) -> Vec<String> {
    raw(text, key)
        .split('"')
        .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_owned)
        .collect()
}

fn list(xs: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", xs.into_iter().collect::<Vec<_>>().join(","))
}

fn words(w: &[u32]) -> String {
    list(w.iter().map(u32::to_string))
}

/// One corpus domain's Philox stream.
struct Draws {
    seed: u64,
    tile: u32,
    kernel: u32,
}

impl Draws {
    fn under(domain: &str) -> Self {
        let root = hash_domain(SEEDROOT, domain.as_bytes()).0;
        let mut seed = [0u8; 8];
        seed.copy_from_slice(&root[..8]);
        let mut tile = [0u8; 4];
        tile.copy_from_slice(&root[8..12]);
        Self {
            seed: u64::from_le_bytes(seed),
            tile: u32::from_le_bytes(tile),
            kernel: 0,
        }
    }

    fn draw(&self, j: u64) -> [u32; 4] {
        philox4x32_10(
            [j as u32, (j >> 32) as u32, self.tile, self.kernel],
            [self.seed as u32, (self.seed >> 32) as u32],
        )
    }
}

fn l01_length(w: [u32; 4]) -> u64 {
    match w[0] % 4 {
        0 | 1 => u64::from(w[1] % 2049),
        2 => EDGES[(w[1] % 16) as usize],
        _ => u64::from(w[1] % 9001),
    }
}

/// The canonical P-8 bytes of L-01's `inputs.json`.
fn l01_inputs_json() -> String {
    let d = Draws::under("GATE-LIFT-01/L-01/v1");
    let lengths = (0..INPUTS).map(|i| l01_length(d.draw(i)).to_string());
    format!(
        "{{\"domain\":\"GATE-LIFT-01/L-01/v1\",\"kernel\":{},\"lengths\":{},\"seed\":{},\"tile\":{}}}",
        d.kernel,
        list(lengths),
        d.seed,
        d.tile
    )
}

/// The canonical P-8 bytes of L-03's `inputs.json`.
fn l03_inputs_json() -> String {
    let d = Draws::under("GATE-LIFT-01/L-03/v1");
    let keys = (0..KEYS as u64).map(|k| words(&d.draw(k)[..2]));
    let bases = (0..KEYS as u64).map(|k| words(&d.draw(KEYS as u64 + k)));
    format!(
        "{{\"counter_bases\":{},\"domain\":\"GATE-LIFT-01/L-03/v1\",\"draws_per_key\":{DRAWS},\"kernel\":{},\"keys\":{},\"seed\":{},\"tile\":{}}}",
        list(bases),
        d.kernel,
        list(keys),
        d.seed,
        d.tile
    )
}

/// L-01's corpus, re-expanded from `inputs.json`.
fn l01_corpus(inputs: &str) -> Vec<Vec<u8>> {
    let [seed] = ints(inputs, "seed")[..] else {
        panic!("one seed")
    };
    let [tile] = ints(inputs, "tile")[..] else {
        panic!("one tile")
    };
    let [kernel] = ints(inputs, "kernel")[..] else {
        panic!("one kernel")
    };
    let d = Draws {
        seed,
        tile: u32::try_from(tile).expect("tile is a u32"),
        kernel: u32::try_from(kernel).expect("kernel is a u32"),
    };
    let mut j = INPUTS;
    let mut pending = Vec::new();
    ints(inputs, "lengths")
        .into_iter()
        .map(|len| {
            let len = usize::try_from(len).expect("a length fits usize");
            while pending.len() < len {
                for w in d.draw(j) {
                    pending.extend_from_slice(&w.to_le_bytes());
                }
                j += 1;
            }
            pending.drain(..len).collect()
        })
        .collect()
}

fn l03_keys(inputs: &str) -> Vec<([u32; 2], [u32; 4])> {
    let w = |v: u64| u32::try_from(v).expect("a u32 word");
    let keys = ints(inputs, "keys");
    let bases = ints(inputs, "counter_bases");
    keys.chunks(2)
        .zip(bases.chunks(4))
        .map(|(k, b)| ([w(k[0]), w(k[1])], [w(b[0]), w(b[1]), w(b[2]), w(b[3])]))
        .collect()
}

fn ctr(base: [u32; 4], j: u32) -> [u32; 4] {
    [base[0].wrapping_add(j), base[1], base[2], base[3]]
}

// ------------------------------------------------------------------------------------------------------------- L-01

/// Every case of the official BLAKE3 `test_vectors.json` (vendored beside the corpus): the first 32 bytes of the
/// `hash` and `derive_key` outputs. The keyed column is skipped: the lift has no keyed mode.
fn l01_official_vectors() {
    let text = file("L-01", "test_vectors.json");
    assert_eq!(
        hash_bytes(text.as_bytes()).to_hex(),
        L01_VECTORS_B3,
        "vector file digest"
    );
    let context = "BLAKE3 2019-12-27 16:29:52 test vectors context";
    assert!(text.contains(&format!("\"context_string\": \"{context}\"")));
    let mut cases = 0;
    for case in text.split("\"input_len\":").skip(1) {
        let len: usize = case
            .trim_start()
            .split(|c: char| !c.is_ascii_digit())
            .next()
            .and_then(|s| s.parse().ok())
            .expect("an input_len");
        let field = |name: &str| {
            let at = case.find(&format!("\"{name}\": \"")).expect(name) + name.len() + 5;
            case[at..at + 64].to_owned()
        };
        let input: Vec<u8> = (0..len).map(|i| (i % 251) as u8).collect();
        assert_eq!(
            hash_bytes(&input).to_hex(),
            field("hash"),
            "hash, length {len}"
        );
        assert_eq!(
            hash_domain(context, &input).to_hex(),
            field("derive_key"),
            "derive_key, length {len}"
        );
        cases += 1;
    }
    assert_eq!(cases, 35, "the official file has 35 cases");
}

/// The row's golden: the official vectors, and every corpus input's `hash_bytes` and `hash_domain` equal to the
/// origin's at the pin, with the three files' digests pinned.
#[test]
fn l01_blake3_matches_origin() {
    l01_official_vectors();
    let inputs = file("L-01", "inputs.json");
    let origin = file("L-01", "origin.json");
    assert_eq!(
        hash_bytes(inputs.as_bytes()).to_hex(),
        L01_INPUTS_B3,
        "inputs.json digest"
    );
    assert_eq!(
        hash_bytes(origin.as_bytes()).to_hex(),
        L01_ORIGIN_B3,
        "origin.json digest"
    );
    let plain = hexes(&origin, "hash_bytes");
    let derived = hexes(&origin, "hash_domain");
    let corpus = l01_corpus(&inputs);
    assert_eq!(
        (corpus.len(), plain.len(), derived.len()),
        (10_000, 10_000, 10_000)
    );
    for (i, x) in corpus.iter().enumerate() {
        assert_eq!(
            hash_bytes(x).to_hex(),
            plain[i],
            "hash_bytes, input {i} ({} bytes)",
            x.len()
        );
        assert_eq!(
            hash_domain("GATE-LIFT-01/L-01/v1", x).to_hex(),
            derived[i],
            "hash_domain, input {i} ({} bytes)",
            x.len()
        );
    }
}

#[test]
fn l01_corpus_has_10000_inputs() {
    let inputs = file("L-01", "inputs.json");
    assert_eq!(ints(&inputs, "lengths").len(), 10_000);
    let lens = ints(&inputs, "lengths");
    // Every boundary length appears, and the corpus reaches past eight chunks.
    for e in EDGES {
        assert!(lens.contains(&e), "length {e} missing");
    }
    assert!(lens.iter().any(|&l| l > 8 * 1024));
}

#[test]
fn l01_corpus_digest_pinned() {
    assert_eq!(
        hash_bytes(file("L-01", "inputs.json").as_bytes()).to_hex(),
        L01_INPUTS_B3
    );
    assert_eq!(
        hash_bytes(file("L-01", "origin.json").as_bytes()).to_hex(),
        L01_ORIGIN_B3
    );
}

#[test]
fn l01_inputs_drawn_under_seedroot_domain() {
    assert_eq!(l01_inputs_json(), file("L-01", "inputs.json"));
}

#[test]
fn l01_hash_domain_differs_from_hash_bytes_on_corpus() {
    let origin = file("L-01", "origin.json");
    let (plain, derived) = (hexes(&origin, "hash_bytes"), hexes(&origin, "hash_domain"));
    assert_eq!(plain.len(), 10_000);
    for (i, (p, d)) in plain.iter().zip(&derived).enumerate() {
        assert_ne!(p, d, "input {i}: domain separation failed");
    }
    // And on the target, for the first 500 inputs.
    for x in l01_corpus(&file("L-01", "inputs.json")).iter().take(500) {
        assert_ne!(hash_bytes(x), hash_domain("GATE-LIFT-01/L-01/v1", x));
    }
}

#[test]
fn l01_streaming_split_invariance() {
    let d = Draws::under("GATE-LIFT-01/L-01/v1/splits");
    for (i, x) in l01_corpus(&file("L-01", "inputs.json"))
        .iter()
        .take(400)
        .enumerate()
    {
        let w = d.draw(i as u64);
        let n = x.len() + 1;
        let mut cuts = [w[0] as usize % n, w[1] as usize % n, w[2] as usize % n];
        cuts.sort_unstable();
        let parts = [
            &x[..cuts[0]],
            &x[cuts[0]..cuts[1]],
            &x[cuts[1]..cuts[2]],
            &x[cuts[2]..],
        ];
        let mut plain = Blake3::new();
        let mut domain = DomainHasher::new("GATE-LIFT-01/L-01/v1");
        for p in parts {
            plain.update(p);
            domain.update(p);
        }
        assert_eq!(
            plain.finalize(),
            hash_bytes(x),
            "Blake3 streaming, input {i} cuts {cuts:?}"
        );
        assert_eq!(
            domain.finalize(),
            hash_domain("GATE-LIFT-01/L-01/v1", x),
            "DomainHasher streaming, input {i} cuts {cuts:?}"
        );
    }
}

#[test]
fn l01_target_path_is_lift_hash() {
    let lifts = source("../registries/lifts.toml");
    let row = lifts
        .split("[[lift]]")
        .find(|r| r.contains("id = \"L-01\""))
        .expect("an L-01 row");
    assert!(row.contains("target = \"fforest-core::lift::hash\""));
    assert!(row.contains("golden = \"lift::golden::l01_blake3_matches_origin\""));
    assert!(
        source("src/lift/hash.rs")
            .starts_with("//! Provenance: frankensim crates/fs-blake3/src/lib.rs @ ")
    );
}

#[test]
fn l01_mod_rs_line_not_lifted() {
    let m = source("src/lift/mod.rs");
    assert!(m.lines().any(|l| l == "pub mod hash;"));
    // rustfmt would rewrite the lifted bytes (a blank-line pair in hash.rs), so the module is skipped.
    assert!(m.contains("#[rustfmt::skip]\npub mod hash;\n"));
    assert!(!m.contains("Provenance:"));
}

// ------------------------------------------------------------------------------------------------------------- L-03

/// The row's golden: 16 keys × 10,000 blocks equal to the origin's at the pin (each key's first block in full and a
/// BLAKE3 over all its blocks), with both files' digests pinned.
#[test]
fn l03_philox_matches_origin() {
    let inputs = file("L-03", "inputs.json");
    let origin = file("L-03", "origin.json");
    assert_eq!(
        hash_bytes(inputs.as_bytes()).to_hex(),
        L03_INPUTS_B3,
        "inputs.json digest"
    );
    assert_eq!(
        hash_bytes(origin.as_bytes()).to_hex(),
        L03_ORIGIN_B3,
        "origin.json digest"
    );
    let digests = hexes(&origin, "stream_blake3");
    let first = ints(&origin, "first_blocks");
    let keys = l03_keys(&inputs);
    assert_eq!((keys.len(), digests.len(), first.len()), (16, 16, 64));
    for (k, (key, base)) in keys.iter().enumerate() {
        let mut h = Blake3::new();
        for j in 0..DRAWS {
            let block = philox4x32_10(ctr(*base, j), *key);
            if j == 0 {
                let want: Vec<u64> = first[4 * k..4 * k + 4].to_vec();
                assert_eq!(block.map(u64::from).to_vec(), want, "key {k}: first block");
            }
            for w in block {
                h.update(&w.to_le_bytes());
            }
        }
        assert_eq!(h.finalize().to_hex(), digests[k], "key {k}: 10,000 blocks");
    }
}

#[test]
fn l03_vector_file_has_16_keys_10000_draws() {
    let inputs = file("L-03", "inputs.json");
    assert_eq!(l03_keys(&inputs).len(), 16);
    assert_eq!(ints(&inputs, "draws_per_key"), [10_000]);
    let origin = file("L-03", "origin.json");
    assert_eq!(hexes(&origin, "stream_blake3").len(), 16);
    assert_eq!(ints(&origin, "first_blocks").len(), 64);
}

#[test]
fn l03_vector_file_digest_pinned() {
    assert_eq!(
        hash_bytes(file("L-03", "inputs.json").as_bytes()).to_hex(),
        L03_INPUTS_B3
    );
    assert_eq!(
        hash_bytes(file("L-03", "origin.json").as_bytes()).to_hex(),
        L03_ORIGIN_B3
    );
}

#[test]
fn l03_inputs_drawn_under_seedroot_domain() {
    assert_eq!(l03_inputs_json(), file("L-03", "inputs.json"));
}

fn batch_equals_scalar<const L: usize>(key: [u32; 2], base: [u32; 4]) {
    for start in (0..256u32).step_by(L) {
        let blocks: [[u32; 4]; L] = core::array::from_fn(|l| ctr(base, start + l as u32));
        let batched = philox4x32_10_batch::<L>(&blocks, key);
        for (l, b) in blocks.iter().enumerate() {
            assert_eq!(
                batched[l],
                philox4x32_10(*b, key),
                "L {L}, counter {}",
                start + l as u32
            );
        }
    }
}

#[test]
fn l03_batch_equals_scalar_on_golden_keys() {
    for (key, base) in l03_keys(&file("L-03", "inputs.json")) {
        batch_equals_scalar::<1>(key, base);
        batch_equals_scalar::<4>(key, base);
        batch_equals_scalar::<8>(key, base);
        batch_equals_scalar::<16>(key, base);
    }
}

#[test]
fn l03_distinct_keys_distinct_blocks() {
    for (key, base) in l03_keys(&file("L-03", "inputs.json")) {
        for bit in 0..64 {
            let mut flipped = key;
            flipped[bit / 32] ^= 1 << (bit % 32);
            for j in 0..DRAWS {
                assert_ne!(
                    philox4x32_10(ctr(base, j), key),
                    philox4x32_10(ctr(base, j), flipped),
                    "key bit {bit}, counter {j}"
                );
            }
        }
    }
}

#[test]
fn l03_no_stream_types_in_lift() {
    let text = source("src/lift/philox.rs");
    for token in ["Stream", "StreamKey", "derive_key", "seed"] {
        assert!(!text.contains(token), "`{token}` in the lifted philox.rs");
    }
}

#[test]
fn l03_mod_rs_line_not_lifted() {
    let m = source("src/lift/mod.rs");
    assert!(m.lines().any(|l| l == "pub mod philox;"));
    // rustfmt would rewrite the lifted bytes (a blank-line pair in hash.rs), so the module is skipped.
    assert!(m.contains("#[rustfmt::skip]\npub mod philox;\n"));
    assert!(!m.contains("Provenance:"));
}

// ------------------------------------------------------------------------------------------------------------- L-02

const L02_DOMAIN: &str = "GATE-LIFT-01/L-02/v1";
const L02_VECTORS: u64 = 10_000;
const L02_TRIG: usize = 10_000;
/// Trig arguments are drawn from counter 2^32 on, clear of the sum elements (draws 10,000 to about 4·10^5).
const L02_TRIG_BASE: u64 = 1 << 32;
const L02_INPUTS_B3: &str = "27ce4e62f397187f41e7e17eb02ea4c11718f9bce8bcb6296aeba6ec9b38b039";
const L02_ORIGIN_B3: &str = "9835c626a5efca7d825932c389020707a29a3bb6ad1507788e79a3d50bcd7924";

fn l02_length(w: [u32; 4]) -> u64 {
    match w[0] % 4 {
        0 => 2 + u64::from(w[1] % 7),
        1 => 2 + u64::from(w[1] % 31),
        2 => 2 + u64::from(w[1] % 255),
        _ => 1 + u64::from(w[1] % 4),
    }
}

/// A draw's 52 mantissa bits, its sign bit (in place), and a 31-bit exponent selector.
fn l02_bits(w: [u32; 4]) -> (u64, u64, u32) {
    (
        ((u64::from(w[1]) << 20) | u64::from(w[2] >> 12)) & ((1 << 52) - 1),
        u64::from(w[3] >> 31) << 63,
        w[3] & 0x7FFF_FFFF,
    )
}

/// Element of a sum vector: moderate (2^±30), wide (2^±300, so no sum overflows), the exact negation of the previous
/// element (cancellation), the previous element negated with its low 8 bits flipped (near-cancellation), an i32, or a
/// small value (2^-100…2^-60).
fn l02_element(w: [u32; 4], prev: Option<f64>) -> f64 {
    let (mant, sign, e) = l02_bits(w);
    let with = |biased: u32| f64::from_bits(sign | (u64::from(biased) << 52) | mant);
    match (w[0] % 8, prev) {
        (3, _) => with(723 + e % 601),
        (4, Some(p)) => -p,
        (5, Some(p)) => f64::from_bits((-p).to_bits() ^ u64::from(w[1] & 0xFF)),
        (6, _) => f64::from(w[1] as i32),
        (7, _) => with(923 + e % 41),
        _ => with(993 + e % 61),
    }
}

/// The large-side arguments fixed at the head of the |x| > 2^20 half: the double nearest a multiple of π/2
/// (6381956970095103·2^797), ±f64::MAX, the doubles next to 2^20 on the large side, and 2^1023.
fn l02_fixed_large() -> [f64; 6] {
    let next = f64::from_bits(TRIG_DOMAIN.to_bits() + 1);
    [
        6_381_956_970_095_103.0 * f64::from_bits((1023 + 797) << 52),
        f64::MAX,
        -f64::MAX,
        next,
        -next,
        f64::from_bits(2046 << 52),
    ]
}

/// Trig argument i: i < 5,000 has |x| ≤ 2^20 (uniform, below 1, near kπ/2, 2^-20…2^20, or within 63 ulps under 2^20,
/// 2^20 itself included); the rest have |x| > 2^20 (any exponent, within 64 ulps above 2^20, up to 2^61, or near kπ/2).
fn l02_trig_arg(i: usize, w: [u32; 4]) -> f64 {
    let (mant, sign, e) = l02_bits(w);
    let with = |biased: u32, m: u64| f64::from_bits(sign | (u64::from(biased) << 52) | m);
    let signed = |x: f64| f64::from_bits(x.to_bits() | sign);
    let nudge = |x: f64| f64::from_bits(x.to_bits().wrapping_add_signed(i64::from(w[2] % 9) - 4));
    let two20 = TRIG_DOMAIN.to_bits();
    if i < L02_TRIG / 2 {
        match w[0] % 8 {
            0..=3 => {
                let m53 = (u64::from(w[1]) << 21) | u64::from(w[2] >> 11);
                signed(m53 as f64 * f64::from_bits((1023 - 33) << 52))
            }
            4 => with(1 + e % 1022, mant),
            5 => signed(nudge(f64::from(1 + w[1] % 667_000) * FRAC_PI_2)),
            6 => with(1003 + e % 40, mant),
            _ => signed(f64::from_bits(two20 - u64::from(w[1] % 64))),
        }
    } else if let Some(&x) = l02_fixed_large().get(i - L02_TRIG / 2) {
        x
    } else {
        let large = |biased: u32| with(biased, if biased == 1043 && mant == 0 { 1 } else { mant });
        match w[0] % 8 {
            0..=4 => large(1043 + e % 1004),
            5 => signed(f64::from_bits(two20 + 1 + u64::from(w[1] % 64))),
            6 => large(1043 + e % 41),
            _ => signed(nudge((667_545 + mant) as f64 * FRAC_PI_2)),
        }
    }
}

/// The canonical P-8 bytes of L-02's `inputs.json`.
fn l02_inputs_json() -> String {
    let d = Draws::under(L02_DOMAIN);
    let lengths = (0..L02_VECTORS).map(|v| l02_length(d.draw(v)).to_string());
    let args = (0..L02_TRIG).map(|i| {
        l02_trig_arg(i, d.draw(L02_TRIG_BASE + i as u64))
            .to_bits()
            .to_string()
    });
    format!(
        "{{\"domain\":\"{L02_DOMAIN}\",\"kernel\":{},\"lengths\":{},\"seed\":{},\"tile\":{},\"trig_args\":{}}}",
        d.kernel,
        list(lengths),
        d.seed,
        d.tile,
        list(args)
    )
}

fn l02_draws(inputs: &str) -> Draws {
    let one = |k: &str| match ints(inputs, k)[..] {
        [v] => v,
        _ => panic!("one `{k}`"),
    };
    Draws {
        seed: one("seed"),
        tile: u32::try_from(one("tile")).expect("tile is a u32"),
        kernel: u32::try_from(one("kernel")).expect("kernel is a u32"),
    }
}

/// L-02's sum vectors, re-expanded from `inputs.json`.
fn l02_vectors(inputs: &str) -> Vec<Vec<f64>> {
    let d = l02_draws(inputs);
    let mut j = L02_VECTORS;
    ints(inputs, "lengths")
        .into_iter()
        .map(|len| {
            let mut v: Vec<f64> = Vec::new();
            for _ in 0..len {
                v.push(l02_element(d.draw(j), v.last().copied()));
                j += 1;
            }
            v
        })
        .collect()
}

fn l02_args(inputs: &str) -> Vec<f64> {
    ints(inputs, "trig_args")
        .into_iter()
        .map(f64::from_bits)
        .collect()
}

/// The golden's fixed-order sum (B3D-WP-14-03): left to right in `Dd` through `impl Add for Dd`.
fn l02_sum(v: &[f64]) -> Dd {
    v.iter().fold(Dd::ZERO, |acc, &x| acc + Dd::from_f64(x))
}

fn dd_bits(d: Dd) -> (u64, u64) {
    (d.hi.to_bits(), d.lo.to_bits())
}

/// The row's golden: 10,000 fixed-order `Dd` sums and `sin`, `cos`, `tan` of 10,000 arguments (5,000 above 2^20, on
/// the Payne–Hanek path) equal to the origin's bits at the pin, with both files' digests pinned.
#[test]
fn l02_det_matches_origin() {
    let inputs = file("L-02", "inputs.json");
    let origin = file("L-02", "origin.json");
    assert_eq!(
        hash_bytes(inputs.as_bytes()).to_hex(),
        L02_INPUTS_B3,
        "inputs.json digest"
    );
    assert_eq!(
        hash_bytes(origin.as_bytes()).to_hex(),
        L02_ORIGIN_B3,
        "origin.json digest"
    );
    let sums = ints(&origin, "sums");
    let vectors = l02_vectors(&inputs);
    assert_eq!((vectors.len(), sums.len()), (10_000, 20_000));
    for (k, v) in vectors.iter().enumerate() {
        assert_eq!(
            dd_bits(l02_sum(v)),
            (sums[2 * k], sums[2 * k + 1]),
            "sum vector {k} ({} elements)",
            v.len()
        );
    }
    let args = l02_args(&inputs);
    let (s, c, t) = (
        ints(&origin, "sin"),
        ints(&origin, "cos"),
        ints(&origin, "tan"),
    );
    assert_eq!(
        (args.len(), s.len(), c.len(), t.len()),
        (10_000, 10_000, 10_000, 10_000)
    );
    for (i, &x) in args.iter().enumerate() {
        assert_eq!(sin(x).to_bits(), s[i], "sin, argument {i} ({x:e})");
        assert_eq!(cos(x).to_bits(), c[i], "cos, argument {i} ({x:e})");
        assert_eq!(tan(x).to_bits(), t[i], "tan, argument {i} ({x:e})");
    }
}

#[test]
fn l02_trig_corpus_has_10000() {
    let args = l02_args(&file("L-02", "inputs.json"));
    assert_eq!(args.len(), 10_000);
    assert!(args.iter().all(|x| x.is_finite()));
}

#[test]
fn l02_trig_corpus_half_above_trig_domain() {
    let args = l02_args(&file("L-02", "inputs.json"));
    assert_eq!(TRIG_DOMAIN, 1_048_576.0);
    assert_eq!(args.iter().filter(|x| x.abs() > TRIG_DOMAIN).count(), 5_000);
    assert!(args[..5_000].iter().all(|x| x.abs() <= TRIG_DOMAIN));
    // Both sides of the boundary, and 2^20 itself on the Cody–Waite side.
    assert!(args.contains(&TRIG_DOMAIN) || args.contains(&-TRIG_DOMAIN));
    assert!(args.contains(&f64::from_bits(TRIG_DOMAIN.to_bits() + 1)));
}

#[test]
fn l02_sum_corpus_has_10000() {
    let inputs = file("L-02", "inputs.json");
    let lengths = ints(&inputs, "lengths");
    assert_eq!(lengths.len(), 10_000);
    assert!(lengths.iter().all(|&l| (1..=256).contains(&l)));
    let vectors = l02_vectors(&inputs);
    assert!(vectors.iter().all(|v| v.iter().all(|x| x.is_finite())));
    // Exact cancellation occurs: some vector holds an element and its negation side by side.
    assert!(
        vectors
            .iter()
            .any(|v| v.windows(2).any(|p| p[1] == -p[0] && p[0] != 0.0))
    );
}

/// An instrumented equality: for |x| > 2^20, sin, cos and tan equal the values rebuilt from
/// `payne::reduce_pio2_large(x)` and the quadrant table, with the reduced r (|r| < π/4, so Cody–Waite leaves it as is)
/// fed back through the public functions. Near 2^20 both reductions may agree; for the large exponents (up to 2^1023)
/// only Payne–Hanek gives this r, so agreement there shows that path was taken.
#[test]
fn l02_large_args_take_payne_path() {
    let args = l02_args(&file("L-02", "inputs.json"));
    let mut n = 0;
    for &x in args.iter().filter(|x| x.abs() > TRIG_DOMAIN) {
        let (r, q) = reduce_pio2_large(x);
        assert_eq!(
            (r * FRAC_2_PI).round(),
            0.0,
            "x = {x:e}: r = {r:e} is not inside ±π/4"
        );
        let (s, c) = (sin(r), cos(r));
        let (ws, wc) = match q & 3 {
            0 => (s, c),
            1 => (c, -s),
            2 => (-s, -c),
            _ => (-c, s),
        };
        assert_eq!(sin(x).to_bits(), ws.to_bits(), "sin, x = {x:e}");
        assert_eq!(cos(x).to_bits(), wc.to_bits(), "cos, x = {x:e}");
        let wt = if q & 1 == 0 { s / c } else { -(c / s) };
        assert_eq!(tan(x).to_bits(), wt.to_bits(), "tan, x = {x:e}");
        n += 1;
    }
    assert_eq!(n, 5_000);
}

#[test]
fn l02_nan_inf_return_nan() {
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(sin(x).is_nan() && cos(x).is_nan() && tan(x).is_nan(), "{x}");
        let (s, c) = sin_cos(x);
        assert!(s.is_nan() && c.is_nan(), "sin_cos({x})");
    }
}

#[test]
fn l02_sin_cos_matches_sin_and_cos() {
    for x in l02_args(&file("L-02", "inputs.json")) {
        let (s, c) = sin_cos(x);
        assert_eq!(
            (s.to_bits(), c.to_bits()),
            (sin(x).to_bits(), cos(x).to_bits()),
            "x = {x:e}"
        );
    }
}

/// A property, not a parity claim (recorded, not gated): how many |x| ≤ 2^20 corpus arguments have sin(-x) == -sin(x)
/// bitwise. The origin's reduction and cores are sign-symmetric, so all 5,000 are expected; the count is printed.
#[test]
fn l02_trig_periodicity_sanity() {
    let small: Vec<f64> = l02_args(&file("L-02", "inputs.json"))
        .into_iter()
        .filter(|x| x.abs() <= TRIG_DOMAIN)
        .collect();
    let odd = small
        .iter()
        .filter(|&&x| sin(-x).to_bits() == (-sin(x)).to_bits())
        .count();
    println!(
        "{{\"lift\":\"L-02\",\"property\":\"sin odd\",\"arguments\":{},\"hold\":{odd}}}",
        small.len()
    );
    assert_eq!(small.len(), 5_000);
}

/// B3D-WP-14-03: the sum golden is `impl Add for Dd` applied left to right from `Dd::ZERO`, `(hi, lo)` compared
/// bitwise. Written out here as a plain loop, it equals the origin's frozen sums on every vector; and the order is part
/// of the claim, since summing right to left disagrees with the origin on this corpus.
#[test]
fn l02_sum_golden_dd_left_to_right() {
    let sums = ints(&file("L-02", "origin.json"), "sums");
    let vectors = l02_vectors(&file("L-02", "inputs.json"));
    let mut reversed_differs = 0;
    for (k, v) in vectors.iter().enumerate() {
        let want = (sums[2 * k], sums[2 * k + 1]);
        let mut acc = Dd::ZERO;
        for &x in v {
            acc = acc + Dd::from_f64(x);
        }
        assert_eq!(dd_bits(acc), want, "sum vector {k}");
        let mut rev = Dd::ZERO;
        for &x in v.iter().rev() {
            rev = rev + Dd::from_f64(x);
        }
        reversed_differs += usize::from(dd_bits(rev) != want);
    }
    assert!(reversed_differs > 0);
}

#[test]
fn l02_inputs_drawn_under_seedroot_domain() {
    assert_eq!(l02_inputs_json(), file("L-02", "inputs.json"));
}

#[test]
fn l02_golden_files_p8_canonical() {
    for name in ["inputs.json", "origin.json", "generator.json"] {
        let text = file("L-02", name);
        let value = crate::canonical::decode(text.as_bytes()).expect(name);
        assert_eq!(
            crate::canonical::encode(&value).expect(name),
            text.as_bytes(),
            "{name} is not canonical P-8"
        );
    }
}

/// B3D-WP-14-60: generator.json holds exactly argv, toolchain, stdout_blake3 and archive_tree, and stdout_blake3 is
/// origin.json's BLAKE3 (check-lifts' `L-02/origin_generator` results row reads the same file).
#[test]
fn l02_generator_json_matches_origin() {
    let g = file("L-02", "generator.json");
    let crate::canonical::Value::Object(fields) =
        crate::canonical::decode(g.as_bytes()).expect("generator.json")
    else {
        panic!("generator.json is not an object")
    };
    let keys: Vec<&str> = fields.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(keys, ["archive_tree", "argv", "stdout_blake3", "toolchain"]);
    let s = |k: &str| match fields.iter().find(|(n, _)| n == k) {
        Some((_, crate::canonical::Value::Str(v))) => v.clone(),
        other => panic!("`{k}`: {other:?}"),
    };
    assert_eq!(
        s("stdout_blake3"),
        hash_bytes(file("L-02", "origin.json").as_bytes()).to_hex()
    );
    assert_eq!(s("toolchain"), "nightly-2026-07-06");
    let tree = s("archive_tree");
    assert!(tree.len() == 40 && tree.bytes().all(|b| b.is_ascii_hexdigit()));
    assert!(g.contains("\"argv\":[\"bash\",\"crates/xtask/golden_gen/run.sh\",\"L-02\"]"));
}

#[test]
fn l02_mod_rs_lines() {
    let m = source("src/lift/mod.rs");
    for decl in [
        "#[rustfmt::skip]\npub mod det;\n",
        "#[rustfmt::skip]\npub mod eft;\n",
        "#[rustfmt::skip]\npub(crate) mod dd;\n",
        "#[rustfmt::skip]\n#[allow(dead_code)]\npub(crate) mod payne;\n",
    ] {
        assert!(m.contains(decl), "mod.rs lacks {decl:?}");
    }
    assert!(!m.contains("Provenance:"));
}

#[test]
fn l02_target_headers_name_their_origin() {
    for (rel, origin) in [
        ("src/lift/det.rs", "crates/fs-math/src/det.rs"),
        (
            "src/lift/det/extended.rs",
            "crates/fs-math/src/det/extended.rs",
        ),
        ("src/lift/dd.rs", "crates/fs-math/src/dd.rs"),
        ("src/lift/eft.rs", "crates/fs-math/src/eft.rs"),
        ("src/lift/payne.rs", "crates/fs-math/src/payne.rs"),
    ] {
        let text = source(rel);
        let head: Vec<&str> = text.lines().take(4).collect();
        assert_eq!(
            head[0],
            format!(
                "//! Provenance: frankensim {origin} @ f2cc89fb856c8a187c5ff93f786ab399ffb9fa87"
            ),
            "{rel}"
        );
        assert_eq!(
            head[2..],
            [
                "//! Changes: registries/lifts.toml L-02",
                "//! Excluded: none"
            ],
            "{rel}"
        );
        // No path names an fs-math module at the crate root: every one goes through `crate::lift::`.
        for (n, line) in text.lines().enumerate() {
            for name in ["payne", "dd", "eft", "det"] {
                assert!(
                    !line.contains(&format!("crate::{name}")),
                    "{rel}:{}: crate::{name}",
                    n + 1
                );
            }
        }
    }
}

#[test]
fn draw_rule_matches_its_doc() {
    // The SeedRoot bytes are derive_key("FFOREST-SEEDROOT-1") over the domain; check against an independent
    // streaming derivation so the rule is not just the function restated.
    let mut h = DomainHasher::new(SEEDROOT);
    h.update(b"GATE-LIFT-01/");
    h.update(b"L-03/v1");
    let root = h.finalize().0;
    let d = Draws::under("GATE-LIFT-01/L-03/v1");
    assert_eq!(d.seed.to_le_bytes(), root[..8]);
    assert_eq!(d.tile.to_le_bytes(), root[8..12]);
    assert_eq!(d.kernel, 0);
}
