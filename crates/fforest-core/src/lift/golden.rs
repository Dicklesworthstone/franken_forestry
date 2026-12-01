//! Goldens of the fforest-core lifts (the FMT-LIFT-1 `golden` of rows L-01 and L-03). Forestry's own code, never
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
//!
//! The 160,000 L-03 blocks are compared through one BLAKE3 per key over their little-endian bytes (and each key's
//! first block in full), so `origin.json` stays small; any differing bit changes that key's digest.

use super::hash::{Blake3, DomainHasher, hash_bytes, hash_domain};
use super::philox::{philox4x32_10, philox4x32_10_batch};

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
