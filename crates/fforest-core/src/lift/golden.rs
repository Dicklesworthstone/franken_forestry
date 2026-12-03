//! Goldens of the fforest-core lifts (the FMT-LIFT-1 `golden` of rows L-01, L-02, L-03 and L-06). Forestry's own code,
//! never part of a lifted file; `xtask check-lifts` runs each golden alone with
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
//! - L-06: Owen seed k (k < 16) is word 0 | word 1 << 32 of draw k, and its 64 point indices are word 0 of draws
//!   16 + 64k + i (i < 64); every seed also covers points 0..1,024.
//!
//! The 160,000 L-03 blocks are compared through one BLAKE3 per key over their little-endian bytes (and each key's
//! first block in full), so `origin.json` stays small; any differing bit changes that key's digest. L-06 does the same
//! with f64 bits: one BLAKE3 per dimension count over all 10⁴ unscrambled points (550,000 coordinates in all), one per
//! corpus seed over its 1,088 scrambled points, and one per origin test fixture, with sample points in full.

use super::dd::Dd;
use super::det::{TRIG_DOMAIN, cos, sin, sin_cos, tan};
use super::hash::{Blake3, DomainHasher, hash_bytes, hash_domain};
use super::payne::reduce_pio2_large;
use super::philox::{philox4x32_10, philox4x32_10_batch};
use super::qmc::{MAX_SOBOL_DIM, Sobol};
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
        ("L-06", "inputs.json") => include_str!("../../tests/golden/lift/L-06/inputs.json"),
        ("L-06", "origin.json") => include_str!("../../tests/golden/lift/L-06/origin.json"),
        ("L-06", "generator.json") => include_str!("../../tests/golden/lift/L-06/generator.json"),
        ("L-06", "twelve_axis.json") => {
            include_str!("../../tests/golden/lift/L-06/twelve_axis.json")
        }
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
        "src/lift/qmc.rs" => include_str!("qmc.rs"),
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
/// `hash` and `derive_key` outputs. The keyed column is skipped: the lift has no keyed mode. Returns the cases compared.
fn l01_official_vectors() -> usize {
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
    cases
}

/// The row's golden: the official vectors, and every corpus input's `hash_bytes` and `hash_domain` equal to the
/// origin's at the pin, with the three files' digests pinned.
#[test]
fn l01_blake3_matches_origin() {
    let vectors = l01_official_vectors();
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
    // What the golden compared, for GATE-LIFT-01's registered denominators (`xtask check-lifts`, BD-446).
    println!(
        "GOLDEN-CASES L-01 cases={} inputs={} official_vectors={vectors}",
        vectors + corpus.len(),
        corpus.len()
    );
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
    // What the golden compared, for GATE-LIFT-01's registered denominators (`xtask check-lifts`, BD-446).
    println!(
        "GOLDEN-CASES L-03 cases={} draws_per_key={DRAWS} keys={}",
        keys.len() * DRAWS as usize,
        keys.len()
    );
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
    // What the golden compared, for GATE-LIFT-01's registered denominators (`xtask check-lifts`, BD-446).
    println!(
        "GOLDEN-CASES L-02 cases={} sum_vectors={} trig_args={} trig_args_above_trig_domain={}",
        vectors.len() + args.len(),
        vectors.len(),
        args.len(),
        args.iter().filter(|x| x.abs() > TRIG_DOMAIN).count()
    );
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

// ------------------------------------------------------------------------------------------------------------- L-06

const L06_DOMAIN: &str = "GATE-LIFT-01/L-06/v1";
const L06_SEEDS: u64 = 16;
const L06_INDICES: u64 = 64;
/// Points 0..L06_PREFIX of every corpus seed are scrambled before its drawn indices.
const L06_PREFIX: u32 = 1024;
/// Unscrambled points per dimension count, for each count 1..=10.
const L06_POINTS: u32 = 10_000;
const L06_INPUTS_B3: &str = "32f0834cc934670748a6b6157fea3418e49c06cd36d28c8596d634d659fa2d17";
const L06_ORIGIN_B3: &str = "08b748c29ffffef16f101e03559b1146b791d07b27302ebd196b17298a515b8e";
const L06_TWELVE_AXIS_B3: &str = "f64c81871a9a2c5ddaecfe6f219fad9118efec94d5d1a177f6acfdb906834a51";
/// The origin test fixtures' seeds (fs-rand qmc.rs at the pin): `owen_preserves_net_and_replays` scrambles under
/// 0xA11CE and 0xB0B; `caller_selected_owen_scramble_reuses_directions_exactly` under the third, at its seven indices.
const L06_SEED_A11CE: u64 = 0xA11CE;
const L06_SEED_B0B: u64 = 0xB0B;
const L06_SEED_REUSE: u64 = 0x4655_4c4c_5041_5448;
const L06_REUSE_INDICES: [u32; 7] = [0, 1, 2, 7, 31, 255, u32::MAX];
/// The origin's `Sobol::new` refusal of an 11th dimension.
const L06_DIM_11: &str =
    "dim 11 outside 1..=10 (embedded Joe-Kuo head; larger tables are a recorded follow-up)";

/// The canonical P-8 bytes of L-06's `inputs.json`.
fn l06_inputs_json() -> String {
    let d = Draws::under(L06_DOMAIN);
    let seeds = (0..L06_SEEDS).map(|k| {
        let w = d.draw(k);
        (u64::from(w[0]) | (u64::from(w[1]) << 32)).to_string()
    });
    let indices = (0..L06_SEEDS).map(|k| {
        let row: Vec<u32> = (0..L06_INDICES)
            .map(|i| d.draw(L06_SEEDS + L06_INDICES * k + i)[0])
            .collect();
        words(&row)
    });
    format!(
        "{{\"domain\":\"{L06_DOMAIN}\",\"indices\":{},\"kernel\":{},\"points\":{L06_POINTS},\"prefix\":{L06_PREFIX},\"seed\":{},\"seeds\":{},\"tile\":{}}}",
        list(indices),
        d.kernel,
        d.seed,
        list(seeds),
        d.tile
    )
}

/// The corpus: each Owen seed with its 64 point indices.
fn l06_corpus() -> Vec<(u64, Vec<u32>)> {
    let inputs = file("L-06", "inputs.json");
    let seeds = ints(&inputs, "seeds");
    let indices = ints(&inputs, "indices");
    assert_eq!((seeds.len(), indices.len()), (16, 16 * 64));
    seeds
        .into_iter()
        .zip(indices.chunks(64))
        .map(|(s, c)| {
            let c = c.iter().map(|&i| u32::try_from(i).expect("a u32 index"));
            (s, c.collect())
        })
        .collect()
}

/// BLAKE3 over the little-endian bytes of each coordinate's f64 bits, in order (the generator's digest).
fn l06_digest(xs: &[f64]) -> String {
    let mut h = Blake3::new();
    for x in xs {
        h.update(&x.to_bits().to_le_bytes());
    }
    h.finalize().to_hex()
}

fn l06_bits(xs: &[f64]) -> Vec<u64> {
    xs.iter().map(|x| x.to_bits()).collect()
}

/// Points `ns` of `sobol` under the caller-selected Owen `seed`, row-major.
fn l06_owen(sobol: &Sobol, seed: u64, ns: impl IntoIterator<Item = u32>) -> Vec<f64> {
    let mut buf = vec![0.0; sobol.dim()];
    let mut out = Vec::new();
    for n in ns {
        sobol.point_with_owen_scramble(n, &mut buf, seed);
        out.extend_from_slice(&buf);
    }
    out
}

/// One corpus seed's point indices: 0..1,024, then its 64 drawn indices.
fn l06_stream(indices: &[u32]) -> Vec<u32> {
    (0..L06_PREFIX).chain(indices.iter().copied()).collect()
}

/// The origin's `per_dimension_exact_stratification` over row-major `pts` of `dim` dimensions: for m = 1..=`max_m`,
/// the first 2^m points put exactly one point in each dyadic bin [i/2^m, (i+1)/2^m) of every dimension.
fn l06_check_per_dimension(pts: &[f64], dim: usize, max_m: u32) {
    for m in 1..=max_m {
        let count = 1u32 << m;
        let mut bins = vec![vec![0u32; count as usize]; dim];
        for p in pts.chunks(dim).take(count as usize) {
            for (d, &x) in p.iter().enumerate() {
                bins[d][(x * f64::from(count)) as usize] += 1;
            }
        }
        for (d, b) in bins.iter().enumerate() {
            assert!(
                b.iter().all(|&c| c == 1),
                "dim {} not (0,m,1)-stratified at m={m}: {b:?}",
                d + 1
            );
        }
    }
}

/// The origin's `leading_pair_elementary_intervals` over row-major two-dimensional `pts`: for m = 2..=8 the first 2^m
/// points hit every 2^a × 2^b box (a + b = m) exactly once.
fn l06_check_leading_pair(pts: &[f64]) {
    for m in 2..=8u32 {
        for a in 0..=m {
            let b = m - a;
            let (na, nb) = (1u32 << a, 1u32 << b);
            let mut boxes = vec![0u32; (na * nb) as usize];
            for p in pts.chunks(2).take(1 << m) {
                let ia = (p[0] * f64::from(na)) as u32;
                let ib = (p[1] * f64::from(nb)) as u32;
                boxes[(ia * nb + ib) as usize] += 1;
            }
            assert!(
                boxes.iter().all(|&c| c == 1),
                "(a={a}, b={b}) elementary intervals violated"
            );
        }
    }
}

/// (a) `Sobol::new(d).points(10,000)` for d = 1..=10 against the origin's digests (and point 9,999 of d = 10 in full),
/// with the origin's two unscrambled stratification fixtures run on the same points.
fn l06_unscrambled_matches(origin: &str) -> usize {
    let want = hexes(origin, "unscrambled_blake3");
    assert_eq!(want.len(), MAX_SOBOL_DIM);
    let mut dims = 0;
    for d in 1..=MAX_SOBOL_DIM {
        let pts = Sobol::new(d).points(L06_POINTS);
        assert_eq!(pts.len(), d * L06_POINTS as usize);
        assert_eq!(
            l06_digest(&pts),
            want[d - 1],
            "Sobol::new({d}): 10,000 points"
        );
        if d == 2 {
            l06_check_leading_pair(&pts);
        }
        if d == MAX_SOBOL_DIM {
            assert_eq!(
                l06_bits(&pts[pts.len() - d..]),
                ints(origin, "unscrambled_last_bits"),
                "point 9,999 of Sobol::new(10)"
            );
            l06_check_per_dimension(&pts, d, 8);
        }
        dims += 1;
    }
    dims
}

/// (b) The origin's `owen_preserves_net_and_replays` and `caller_selected_owen_scramble_reuses_directions_exactly`,
/// run on the lifted generator, and the points they read equal the origin's.
fn l06_owen_fixtures_match(origin: &str) {
    let plain = Sobol::new(4);
    let s1 = Sobol::scrambled(4, L06_SEED_A11CE);
    let s2 = Sobol::scrambled(4, L06_SEED_A11CE);
    let s3 = Sobol::scrambled(4, L06_SEED_B0B);
    let p1 = s1.points(128);
    // Stratification survives scrambling (nested uniform property), m = 1..=7.
    l06_check_per_dimension(&p1, 4, 7);
    let (a, b, c, p) = (
        s1.points(64),
        s2.points(64),
        s3.points(64),
        plain.points(64),
    );
    assert_eq!(l06_bits(&a), l06_bits(&b), "same seed must replay bitwise");
    assert_ne!(l06_bits(&a), l06_bits(&c), "seed-sensitive");
    assert_ne!(l06_bits(&a), l06_bits(&p), "differs from the plain net");
    assert_eq!(
        l06_digest(&p1),
        hexes(origin, "fixture_owen_a11ce_blake3")[0],
        "Sobol::scrambled(4, 0xA11CE) points 0..128"
    );
    assert_eq!(
        l06_digest(&c),
        hexes(origin, "fixture_owen_b0b_blake3")[0],
        "Sobol::scrambled(4, 0xB0B) points 0..64"
    );
    let directions = Sobol::new(6);
    let rebuilt = Sobol::scrambled(6, L06_SEED_REUSE);
    let want = ints(origin, "fixture_reuse_bits");
    assert_eq!(want.len(), 6 * L06_REUSE_INDICES.len());
    let mut reused = [0.0; 6];
    let mut again = [0.0; 6];
    for (k, &n) in L06_REUSE_INDICES.iter().enumerate() {
        directions.point_with_owen_scramble(n, &mut reused, L06_SEED_REUSE);
        rebuilt.point(n, &mut again);
        assert_eq!(
            reused.map(f64::to_bits),
            again.map(f64::to_bits),
            "index {n}"
        );
        assert_eq!(
            l06_bits(&reused),
            want[6 * k..6 * k + 6],
            "index {n}: the origin's"
        );
    }
}

/// (c) At every corpus seed, `point_with_owen_scramble` of `Sobol::new(10)` over the seed's stream equals the origin's
/// (one digest per seed, point 0 in full). Returns the streams.
fn l06_scrambled_matches(origin: &str) -> Vec<Vec<f64>> {
    let want = hexes(origin, "scrambled_blake3");
    let heads = ints(origin, "scrambled_head_bits");
    let corpus = l06_corpus();
    assert_eq!((want.len(), heads.len()), (16, 16 * MAX_SOBOL_DIM));
    let sobol = Sobol::new(MAX_SOBOL_DIM);
    corpus
        .iter()
        .enumerate()
        .map(|(k, (seed, indices))| {
            let pts = l06_owen(&sobol, *seed, l06_stream(indices));
            assert_eq!(pts.len(), (1024 + 64) * MAX_SOBOL_DIM);
            assert_eq!(
                l06_bits(&pts[..MAX_SOBOL_DIM]),
                heads[MAX_SOBOL_DIM * k..MAX_SOBOL_DIM * (k + 1)],
                "seed {k}: point 0"
            );
            assert_eq!(l06_digest(&pts), want[k], "seed {k}: 1,088 points");
            pts
        })
        .collect()
}

/// The row's golden (B3D-WP-14-04, -05): (a) the unscrambled points of `Sobol::new(d)`, d = 1..=10, 10⁴ each, equal
/// the origin's at the pin bitwise; (b) the origin's seeded stratification fixtures hold on the lifted generator and
/// read the origin's points; (c) the re-keyed Owen scramble equals the origin's bitwise at every corpus u64 seed.
/// Both corpus files' digests are pinned.
#[test]
fn l06_sobol_matches_origin() {
    let origin = file("L-06", "origin.json");
    assert_eq!(
        hash_bytes(file("L-06", "inputs.json").as_bytes()).to_hex(),
        L06_INPUTS_B3,
        "inputs.json digest"
    );
    assert_eq!(
        hash_bytes(origin.as_bytes()).to_hex(),
        L06_ORIGIN_B3,
        "origin.json digest"
    );
    let dims = l06_unscrambled_matches(&origin);
    l06_owen_fixtures_match(&origin);
    let streams = l06_scrambled_matches(&origin);
    let per_seed = streams.first().map_or(0, |s| s.len() / MAX_SOBOL_DIM);
    // What the golden compared, for GATE-LIFT-01's registered denominators (`xtask check-lifts`, BD-446).
    println!(
        "GOLDEN-CASES L-06 cases={} dims={dims} owen_points_per_seed={per_seed} owen_seeds={} points={L06_POINTS}",
        dims * L06_POINTS as usize + streams.len() * per_seed,
        streams.len()
    );
}

/// The origin test on the lifted generator, whose first 10⁴ points of `Sobol::new(10)` are the origin's.
#[test]
fn l06_per_dimension_exact_stratification() {
    let origin = file("L-06", "origin.json");
    let pts = Sobol::new(MAX_SOBOL_DIM).points(L06_POINTS);
    assert_eq!(
        l06_digest(&pts),
        hexes(&origin, "unscrambled_blake3")[MAX_SOBOL_DIM - 1]
    );
    l06_check_per_dimension(&pts, MAX_SOBOL_DIM, 8);
}

#[test]
fn l06_leading_pair_elementary_intervals() {
    let origin = file("L-06", "origin.json");
    let pts = Sobol::new(2).points(L06_POINTS);
    assert_eq!(l06_digest(&pts), hexes(&origin, "unscrambled_blake3")[1]);
    l06_check_leading_pair(&pts);
}

#[test]
fn l06_owen_preserves_net() {
    l06_owen_fixtures_match(&file("L-06", "origin.json"));
}

/// The same seed gives bitwise-equal scrambled points in two runs and in two evaluation layouts: one lane in index
/// order through `point_with_owen_scramble`, and four interleaved lanes (stream position i in lane i mod 4) evaluated
/// last lane first, each with its own `Sobol::scrambled` generator. Each stream is also the origin's. It prints one
/// `L06-OWEN-STABLE` line (a BLAKE3 over all 16 streams) so a caller can compare runs at different test-thread counts:
/// fforest-core may not spawn threads itself (check-caps runtime-only, INV-CX-1).
#[test]
fn l06_owen_own_seed_stable() {
    let first = l06_scrambled_matches(&file("L-06", "origin.json"));
    let mut all = Blake3::new();
    for (k, ((seed, indices), run1)) in l06_corpus().iter().zip(&first).enumerate() {
        let ns = l06_stream(indices);
        let run2 = l06_owen(&Sobol::new(MAX_SOBOL_DIM), *seed, ns.iter().copied());
        let mut lanes = vec![Vec::new(); ns.len()];
        for lane in (0..4).rev() {
            let sobol = Sobol::scrambled(MAX_SOBOL_DIM, *seed);
            for (i, &n) in ns.iter().enumerate().filter(|(i, _)| i % 4 == lane) {
                let mut buf = vec![0.0; MAX_SOBOL_DIM];
                sobol.point(n, &mut buf);
                lanes[i] = buf;
            }
        }
        assert_eq!(l06_bits(run1), l06_bits(&run2), "seed {k}: two runs");
        assert_eq!(
            l06_bits(run1),
            l06_bits(&lanes.concat()),
            "seed {k}: one lane vs four"
        );
        for x in run1 {
            all.update(&x.to_bits().to_le_bytes());
        }
    }
    println!(
        "L06-OWEN-STABLE {{\"seeds\":16,\"points_per_seed\":1088,\"blake3\":\"{}\"}}",
        all.finalize().to_hex()
    );
}

/// `owen_scramble`'s loop restated with the flip word drawn by `draw(c)`, c = (bit index << 32) | prefix.
fn l06_owen_with(x: u32, draw: impl Fn(u64) -> u32) -> u32 {
    let mut y = 0u32;
    for b in 0..32u32 {
        let bit_pos = 31 - b;
        let prefix = if b == 0 { 0 } else { x >> (bit_pos + 1) };
        let c = (u64::from(b) << 32) | u64::from(prefix);
        y |= (((x >> bit_pos) & 1) ^ (draw(c) & 1)) << bit_pos;
    }
    y
}

/// B3D-WP-14-05: the origin's draw, `Stream::at(StreamKey { seed, kernel: 0x0E11, tile: dim }, c)` =
/// philox4x32_10([c lo, c hi, tile, kernel], [seed lo, seed hi]) restated here, reproduces the origin's scrambled points
/// at every corpus seed (on point 0 and on each seed's 64 drawn indices), while a swapped word (tile and kernel, or the
/// seed's halves) does not; and the lifted scramble equals the origin's on every corpus stream.
#[test]
fn l06_owen_rekey_matches_origin_layout() {
    let origin = file("L-06", "origin.json");
    let streams = l06_scrambled_matches(&origin);
    let plain = Sobol::new(MAX_SOBOL_DIM);
    let mut buf = [0.0; MAX_SOBOL_DIM];
    let (mut checked, mut swapped_tile, mut swapped_seed) = (0usize, 0usize, 0usize);
    for ((seed, indices), stream) in l06_corpus().iter().zip(&streams) {
        let (lo, hi) = (*seed as u32, (*seed >> 32) as u32);
        // Stream position 0 is point 0; position 1,024 + i is drawn index i.
        let positions =
            core::iter::once((0usize, 0u32)).chain((1024usize..).zip(indices.iter().copied()));
        for (pos, n) in positions {
            plain.point(n, &mut buf);
            for (d, &u) in buf.iter().enumerate() {
                // The unscrambled digit string: the value is exactly x / 2^32.
                let x = (u * 4_294_967_296.0) as u32;
                let want = stream[pos * MAX_SOBOL_DIM + d].to_bits();
                let restated = |tile: u32, kernel: u32, key: [u32; 2]| -> u64 {
                    let y = l06_owen_with(x, |c| {
                        philox4x32_10([c as u32, (c >> 32) as u32, tile, kernel], key)[0]
                    });
                    (f64::from(y) / 4_294_967_296.0).to_bits()
                };
                let dim = d as u32;
                assert_eq!(
                    restated(dim, 0x0E11, [lo, hi]),
                    want,
                    "seed {seed}, point {n}, dim {}",
                    d + 1
                );
                swapped_tile += usize::from(restated(0x0E11, dim, [lo, hi]) != want);
                swapped_seed += usize::from(restated(dim, 0x0E11, [hi, lo]) != want);
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 16 * 65 * MAX_SOBOL_DIM);
    assert_eq!(
        (swapped_tile, swapped_seed),
        (checked, checked),
        "a swapped layout reproduces some origin coordinate"
    );
}

/// The re-key hunk's result: one draw through the L-03 lift with counter words `[idx lo, idx hi, dim, 0x0E11]` and key
/// words `[seed lo, seed hi]`, the origin's counter `idx = (b << 32) | prefix` kept, and no `Stream` or `StreamKey`.
#[test]
fn l06_rekey_inlines_philox_layout() {
    let text = source("src/lift/qmc.rs");
    let call = "        let flip = crate::lift::philox::philox4x32_10([idx as u32, (idx >> 32) as u32, dim, 0x0E11], [seed as u32, (seed >> 32) as u32])[0] & 1;\n";
    assert_eq!(text.matches(call).count(), 1);
    assert_eq!(text.matches("philox4x32_10").count(), 1);
    assert_eq!(
        text.matches("        let idx = (u64::from(b) << 32) | u64::from(prefix);\n")
            .count(),
        1
    );
    assert!(text.contains("fn owen_scramble(x: u32, seed: u64, dim: u32) -> u32 {\n"));
    assert!(text.contains("pub fn scrambled(dim: usize, seed: u64) -> Sobol {\n"));
    assert!(text.contains(
        "pub fn point_with_owen_scramble(&self, n: u32, out: &mut [f64], seed: u64) {\n"
    ));
    for token in ["Stream", "StreamKey", "cbc", "Cbc", "Lattice"] {
        assert!(!text.contains(token), "`{token}` in the lifted qmc.rs");
    }
    // The excluded imports are gone: the lift names nothing outside itself but `crate::lift::philox`.
    assert!(!text.lines().any(|l| l.trim_start().starts_with("use ")));
}

/// The 12-axis fixture's two Philox keys are the first two draws (words 0..2) under its own domain, and replaying them
/// gives its recorded axes 11–12 bitwise.
#[test]
fn l06_twelve_axis_keys_recorded() {
    let fx = file("L-06", "twelve_axis.json");
    assert_eq!(hash_bytes(fx.as_bytes()).to_hex(), L06_TWELVE_AXIS_B3);
    let domain = raw(&fx, "domain").trim_matches('"');
    assert_eq!(domain, "GATE-LIFT-01/L-06/twelve-axis/v1");
    let d = Draws::under(domain);
    let keys = l06_twelve_axis_keys(&fx);
    assert_eq!(keys.len(), 2);
    for (k, key) in keys.iter().enumerate() {
        assert_eq!(key[..], d.draw(k as u64)[..2], "key {k}");
    }
    let tail = ints(&fx, "tail_bits");
    let points = ints(&fx, "points");
    assert_eq!((points.len(), tail.len()), (8, 16));
    for (i, n) in points.iter().enumerate() {
        let n = u32::try_from(*n).expect("a u32 point");
        for (k, key) in keys.iter().enumerate() {
            assert_eq!(
                l06_philox_axis(n, *key).to_bits(),
                tail[2 * i + k],
                "point {n}, axis {}",
                11 + k
            );
        }
    }
}

fn l06_twelve_axis_keys(fx: &str) -> Vec<[u32; 2]> {
    ints(fx, "philox_keys")
        .chunks(2)
        .map(|c| [c[0], c[1]].map(|w| u32::try_from(w).expect("a u32 key word")))
        .collect()
}

/// A Philox axis of the 12-axis fixture at point n: u = (x + 1/2)·2⁻³², x = word 0 of philox4x32_10([n, 0, 0, 0], key).
fn l06_philox_axis(n: u32, key: [u32; 2]) -> f64 {
    (f64::from(philox4x32_10([n, 0, 0, 0], key)[0]) + 0.5) / 4_294_967_296.0
}

/// One point of the 12-axis growth fixture: the quasi-random axes from `sobol` (never more than MAX_SOBOL_DIM), the
/// rest from keyed Philox draws (ADJ X7, until UA-FSIM-13).
fn l06_twelve_axis_point(sobol: &Sobol, keys: &[[u32; 2]], n: u32) -> Vec<f64> {
    let mut p = vec![0.0; sobol.dim()];
    sobol.point(n, &mut p);
    p.extend(keys.iter().map(|&k| l06_philox_axis(n, k)));
    p
}

/// The 12-axis growth fixture (B3D-WP-14-05): axes 1–10 from `Sobol::scrambled(10, seed)` (the same as
/// `point_with_owen_scramble`; at point 0 the origin's scrambled point for corpus seed 0), axes 11–12 from `lift::philox`
/// under the fixture's keys, every coordinate in [0, 1). The generator is asked for 10 dimensions, never 11, and
/// `Sobol::new(11)` panics with the origin's message.
#[test]
fn l06_twelve_axis_fixture() {
    let fx = file("L-06", "twelve_axis.json");
    let origin = file("L-06", "origin.json");
    let axes = usize::try_from(ints(&fx, "axes")[0]).expect("axes");
    let qmc_axes = usize::try_from(ints(&fx, "qmc_axes")[0]).expect("qmc_axes");
    let seed = ints(&fx, "owen_seed")[0];
    let keys = l06_twelve_axis_keys(&fx);
    let asked = axes.min(MAX_SOBOL_DIM);
    assert_eq!((axes, qmc_axes, asked, keys.len()), (12, 10, 10, 2));
    let sobol = Sobol::scrambled(asked, seed);
    assert_eq!(sobol.dim(), MAX_SOBOL_DIM);
    let reuse = Sobol::new(MAX_SOBOL_DIM);
    let tail = ints(&fx, "tail_bits");
    let mut q = [0.0; MAX_SOBOL_DIM];
    for (i, n) in ints(&fx, "points").iter().enumerate() {
        let n = u32::try_from(*n).expect("a u32 point");
        let p = l06_twelve_axis_point(&sobol, &keys, n);
        assert_eq!(p.len(), axes);
        assert!(p.iter().all(|x| (0.0..1.0).contains(x)), "point {n}: {p:?}");
        reuse.point_with_owen_scramble(n, &mut q, seed);
        assert_eq!(
            l06_bits(&p[..qmc_axes]),
            l06_bits(&q),
            "point {n}: axes 1–10"
        );
        assert_eq!(
            l06_bits(&p[qmc_axes..]),
            tail[2 * i..2 * i + 2],
            "point {n}: axes 11–12"
        );
        if n == 0 {
            assert_eq!(seed, l06_corpus()[0].0);
            assert_eq!(
                l06_bits(&p[..qmc_axes]),
                ints(&origin, "scrambled_head_bits")[..qmc_axes],
                "point 0, axes 1–10: the origin's"
            );
        }
    }
    let err = std::panic::catch_unwind(|| Sobol::new(MAX_SOBOL_DIM + 1))
        .expect_err("Sobol::new(11) panics");
    assert_eq!(
        err.downcast_ref::<String>().map(String::as_str),
        Some(L06_DIM_11)
    );
    println!(
        "L06-TWELVE-AXIS {{\"axes\":{axes},\"qmc_axes\":{qmc_axes},\"philox_axes\":{},\"points\":8,\"sobol_11_panics\":true}}",
        keys.len()
    );
}

#[test]
#[should_panic(
    expected = "dim 11 outside 1..=10 (embedded Joe-Kuo head; larger tables are a recorded follow-up)"
)]
fn l06_new_11_panics() {
    let _ = Sobol::new(11);
}

#[test]
#[should_panic(expected = "output slice must match dim")]
fn l06_point_len_assert() {
    let mut out = [0.0; 3];
    Sobol::new(4).point(0, &mut out);
}

/// Property: every coordinate is in [0, 1): the unscrambled corpus (dims 1–10, 10⁴ points each), every corpus seed's
/// scrambled stream, and the last index 2³² − 1 with and without scrambling.
#[test]
fn l06_points_in_unit_interval() {
    let in_unit = |xs: &[f64]| xs.iter().all(|x| (0.0..1.0).contains(x));
    for d in 1..=MAX_SOBOL_DIM {
        assert!(
            in_unit(&Sobol::new(d).points(L06_POINTS)),
            "Sobol::new({d})"
        );
    }
    let sobol = Sobol::new(MAX_SOBOL_DIM);
    let mut buf = [0.0; MAX_SOBOL_DIM];
    for (seed, indices) in l06_corpus() {
        assert!(
            in_unit(&l06_owen(&sobol, seed, l06_stream(&indices))),
            "seed {seed}"
        );
        sobol.point_with_owen_scramble(u32::MAX, &mut buf, seed);
        assert!(in_unit(&buf));
    }
    sobol.point(u32::MAX, &mut buf);
    assert!(in_unit(&buf));
}

/// Metamorphic: scrambled and unscrambled generators share their direction vectors. The origin's
/// `caller_selected_owen_scramble_reuses_directions_exactly` (with the origin's points), `point_with_owen_scramble` on
/// one `Sobol::new(10)` equals `Sobol::scrambled(10, seed).point` at every corpus seed, and since a flip depends only on
/// the bits above it, any two points' first differing bit is the same before and after scrambling.
#[test]
fn l06_scrambled_reuses_directions() {
    l06_owen_fixtures_match(&file("L-06", "origin.json"));
    let plain = Sobol::new(MAX_SOBOL_DIM);
    let (mut a, mut b, mut u, mut v) = (
        [0.0; MAX_SOBOL_DIM],
        [0.0; MAX_SOBOL_DIM],
        [0.0; MAX_SOBOL_DIM],
        [0.0; MAX_SOBOL_DIM],
    );
    let word = |x: f64| (x * 4_294_967_296.0) as u32;
    for (seed, indices) in l06_corpus() {
        let scrambled = Sobol::scrambled(MAX_SOBOL_DIM, seed);
        for pair in indices.windows(2) {
            let (m, n) = (pair[0], pair[1]);
            plain.point_with_owen_scramble(m, &mut a, seed);
            scrambled.point(m, &mut b);
            assert_eq!(
                a.map(f64::to_bits),
                b.map(f64::to_bits),
                "seed {seed}, index {m}"
            );
            scrambled.point(n, &mut b);
            plain.point(m, &mut u);
            plain.point(n, &mut v);
            for d in 0..MAX_SOBOL_DIM {
                assert_eq!(
                    (word(a[d]) ^ word(b[d])).leading_zeros(),
                    (word(u[d]) ^ word(v[d])).leading_zeros(),
                    "seed {seed}, indices {m} and {n}, dim {}",
                    d + 1
                );
            }
        }
    }
}

#[test]
fn l06_inputs_drawn_under_seedroot_domain() {
    assert_eq!(l06_inputs_json(), file("L-06", "inputs.json"));
}

#[test]
fn l06_golden_files_p8_canonical() {
    for name in [
        "inputs.json",
        "origin.json",
        "generator.json",
        "twelve_axis.json",
    ] {
        let text = file("L-06", name);
        let value = crate::canonical::decode(text.as_bytes()).expect(name);
        assert_eq!(
            crate::canonical::encode(&value).expect(name),
            text.as_bytes(),
            "{name} is not canonical P-8"
        );
    }
}

/// B3D-WP-14-60: generator.json holds exactly argv, toolchain, stdout_blake3 and archive_tree, and stdout_blake3 is
/// origin.json's BLAKE3 (check-lifts' `L-06/origin_generator` results row reads the same file).
#[test]
fn l06_generator_json_matches_origin() {
    let g = file("L-06", "generator.json");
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
        hash_bytes(file("L-06", "origin.json").as_bytes()).to_hex()
    );
    assert_eq!(s("toolchain"), "nightly-2026-07-06");
    assert_eq!(
        s("archive_tree"),
        "a74928e5e67135f4d5436ccd67fbb3fb20f8fc0b"
    );
    assert!(g.contains("\"argv\":[\"bash\",\"crates/xtask/golden_gen/run.sh\",\"L-06\"]"));
}

#[test]
fn l06_mod_rs_line_not_lifted() {
    let m = source("src/lift/mod.rs");
    assert!(m.lines().any(|l| l == "pub mod qmc;"));
    assert!(m.contains("#[rustfmt::skip]\npub mod qmc;\n"));
    assert!(!m.contains("Provenance:"));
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
