//! The golden of the L-05 lift (the FMT-LIFT-1 `golden` of row L-05). Forestry's own code, never part of a lifted
//! file; `xtask check-lifts` runs it alone with
//! `cargo test --lib -p fforest-geo --locked --manifest-path ingest/Cargo.toml -- --exact <golden>`.
//!
//! The corpus lives under `ingest/crates/fforest-geo/tests/golden/lift/L-05/` (B3D-WP-14-04, B3D-WP-14-60):
//! `inputs.json` drawn here, `origin.json` written by `crates/xtask/golden_gen/gen.rs` from a `git archive` export of
//! the pin, and `generator.json` recording how. inputs.json holds the origin's degenerate-orientation fixtures (§31.7:
//! fs-ivl predicates.rs tests `exact_degeneracies_are_zero` and `one_ulp_perturbations_resolve_with_known_truth`, as
//! f64 bits) and the draw parameters of the cases this lift adds beyond them. Draw rule (the generator restates it):
//! - `seed` and `tile` are the first 12 bytes, little-endian, of BLAKE3 derive_key("FFOREST-SEEDROOT-1") over the
//!   domain "GATE-LIFT-01/L-05/v1" (B3D-WP-05a-49); `kernel` is 0; draw j is
//!   philox4x32_10([j lo, j hi, tile, kernel], [seed lo, seed hi]) (the §12.4 word layout);
//! - predicate p of [`PREDICATES`] has 10⁴ cases; case i reads the 20 words of draws (p + 1)·2^32 + 5i … + 5i + 4,
//!   and [`l05_case`] turns them into points: a quarter general lattice points, a quarter exactly degenerate integer
//!   configurations one or two ulps off (or on) degeneracy, a quarter floats, and SoS indices that are distinct.
//!
//! origin.json holds, per predicate, the origin's sign (and stage) character of every case, the same for the
//! fixtures, and one BLAKE3 over the drawn corpus so both restatements of the rule provably read the same points.

use super::predicates::{
    Sign, Stage, incircle, incircle_with_stage, insphere, insphere_with_stage, orient2d,
    orient2d_sos, orient2d_with_stage, orient3d, orient3d_sos, orient3d_with_stage,
};
use fforest_core::lift::hash::{Blake3, hash_bytes, hash_domain};
use fforest_core::lift::philox::philox4x32_10;

const SEEDROOT: &str = "FFOREST-SEEDROOT-1";
const L05_DOMAIN: &str = "GATE-LIFT-01/L-05/v1";
/// Drawn cases per predicate.
const CASES: u64 = 10_000;
/// The drawn predicates in corpus order: (origin.json key, points per call, dimension).
const PREDICATES: [(&str, usize, usize); 6] = [
    ("orient2d", 3, 2),
    ("incircle", 4, 2),
    ("orient3d", 4, 3),
    ("insphere", 5, 3),
    ("orient2d_sos", 3, 2),
    ("orient3d_sos", 4, 3),
];
/// The fixtures that are exact degeneracies (`exact_degeneracies_are_zero`): each must be `Sign::Zero`.
const DEGENERATE: [&str; 4] = ["cocircular", "collinear", "coplanar", "cospherical"];

// BLAKE3 of the committed golden files, from `b3sum` when they were frozen. A change to either is a new GATE-LIFT-01
// run, never an edit here alone.
const L05_INPUTS_B3: &str = "e0c6778cf9401e2b63fbba88b3b0294db177b7433f81192cc0055ab1750c67d2";
const L05_ORIGIN_B3: &str = "4dd4abf9a003555680611a616f9f4f1988c7793caf8aab3480fa04e4f61c8bf0";

// The corpus is embedded at compile time, as the fforest-core lift goldens do (`include_str!` reads no file at run
// time).
fn file(name: &str) -> &'static str {
    match name {
        "inputs.json" => include_str!("../../tests/golden/lift/L-05/inputs.json"),
        "origin.json" => include_str!("../../tests/golden/lift/L-05/origin.json"),
        other => panic!("no L-05 golden file {other}"),
    }
}

/// The string value of `"<key>":"…"` in a canonical P-8 document.
fn string_field<'a>(text: &'a str, key: &str) -> &'a str {
    let tag = format!("\"{key}\":\"");
    let at = text
        .find(&tag)
        .unwrap_or_else(|| panic!("origin.json has no string `{key}`"))
        + tag.len();
    let len = text[at..]
        .find('"')
        .unwrap_or_else(|| panic!("`{key}` is unterminated"));
    &text[at..at + len]
}

/// The corpus domain's Philox stream.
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

    /// The 20 words of predicate `p`'s case `i`.
    fn case_words(&self, p: usize, i: u64) -> [u32; 20] {
        let base = (p as u64 + 1) << 32;
        let mut w = [0u32; 20];
        for d in 0..5 {
            w[4 * d..4 * d + 4].copy_from_slice(&self.draw(base + 5 * i + d as u64));
        }
        w
    }
}

/// The origin's fixtures in inputs.json key order: (key, predicate, flat coordinates), each call as the origin test
/// writes it.
fn fixtures() -> Vec<(&'static str, &'static str, Vec<f64>)> {
    // 1 + 2⁻⁴⁰, the origin test's exactly representable growth factor.
    let grow = 1.0 + 1.0 / 1_099_511_627_776.0;
    let (a, b, c) = ([5.0, 0.0], [3.0, 4.0], [-3.0, 4.0]);
    let circle = |d: [f64; 2]| [a, b, c, d].concat();
    let s4 = [
        [3.0, 0.0, 0.0],
        [0.0, 3.0, 0.0],
        [0.0, 0.0, 3.0],
        [-3.0, 0.0, 0.0],
    ];
    let sphere = |e: [f64; 3]| {
        let mut v = s4.concat();
        v.extend(e);
        v
    };
    vec![
        ("circle_in", "incircle", circle([0.0, -5.0 / 1.000_000_1])),
        ("circle_out", "incircle", circle([0.0, -5.0 * grow])),
        ("cocircular", "incircle", circle([0.0, -5.0])),
        (
            "collinear",
            "orient2d",
            [[0.0, 0.0], [1.0, 1.0], [2.0, 2.0]].concat(),
        ),
        (
            "coplanar",
            "orient3d",
            [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 1.0, 0.0]].concat(),
        ),
        ("cospherical", "insphere", sphere([0.0, -3.0, 0.0])),
        ("sphere_base", "orient3d", s4.concat()),
        ("sphere_in", "insphere", sphere([0.0, -2.999_999, 0.0])),
        ("sphere_out", "insphere", sphere([0.0, -3.0 * grow, 0.0])),
    ]
}

/// The canonical P-8 bytes of L-05's `inputs.json`.
fn l05_inputs_json() -> String {
    let d = Draws::under(L05_DOMAIN);
    let fx: Vec<String> = fixtures()
        .iter()
        .map(|(key, _, c)| {
            let bits: Vec<String> = c.iter().map(|x| x.to_bits().to_string()).collect();
            format!("\"{key}\":[{}]", bits.join(","))
        })
        .collect();
    format!(
        "{{\"cases\":{CASES},\"domain\":\"{L05_DOMAIN}\",\"fixtures\":{{{}}},\"kernel\":{},\"seed\":{},\"tile\":{}}}",
        fx.join(","),
        d.kernel,
        d.seed,
        d.tile
    )
}

/// The lattice points of x² + y² = 65² (36) or x² + y² + z² = 3² (30), x then y then z ascending.
fn l05_shell(dim: usize) -> Vec<Vec<i64>> {
    let (r, n) = if dim == 2 { (65i64, 4225) } else { (3, 9) };
    let mut out = Vec::new();
    for x in -r..=r {
        for y in -r..=r {
            if dim == 2 {
                if x * x + y * y == n {
                    out.push(vec![x, y]);
                }
            } else {
                for z in -r..=r {
                    if x * x + y * y + z * z == n {
                        out.push(vec![x, y, z]);
                    }
                }
            }
        }
    }
    out
}

/// An exactly degenerate integer configuration from case words: with `l(k) = w[k] % 41 − 20` and
/// `s(k) = w[k] % 7 − 3`, three collinear points a, b, a + s(4)(b − a); four coplanar points a, b, c,
/// a + s(9)(b − a) + s(10)(c − a); four points of the radius-65 circle ([`l05_shell`], point w[k] % 36) translated by
/// (l(8), l(9)); five points of the radius-3 sphere (point w[k] % 30) translated by (l(10), l(11), l(12)).
fn l05_degenerate(w: &[u32; 20], pts: usize, dim: usize) -> Vec<i64> {
    let l = |k: usize| i64::from((w[k] % 41) as i32 - 20);
    let s = |k: usize| i64::from((w[k] % 7) as i32 - 3);
    match (pts, dim) {
        (3, 2) => {
            let (a, b, t) = ([l(0), l(1)], [l(2), l(3)], s(4));
            vec![
                a[0],
                a[1],
                b[0],
                b[1],
                a[0] + t * (b[0] - a[0]),
                a[1] + t * (b[1] - a[1]),
            ]
        }
        (4, 3) => {
            let (a, b, c) = ([l(0), l(1), l(2)], [l(3), l(4), l(5)], [l(6), l(7), l(8)]);
            let (u, v) = (s(9), s(10));
            let mut out = [a, b, c].concat();
            out.extend((0..3).map(|j| a[j] + u * (b[j] - a[j]) + v * (c[j] - a[j])));
            out
        }
        _ => {
            let shell = l05_shell(dim);
            let at = if dim == 2 { 8 } else { 10 };
            let mut out = Vec::new();
            for &wk in &w[..pts] {
                let p = &shell[wk as usize % shell.len()];
                out.extend((0..dim).map(|j| p[j] + l(at + j)));
            }
            out
        }
    }
}

/// Case i's points and SoS indices. Cases i ≡ 0, 1 (mod 4) are lattice points, coordinate k being `w[k] % 41 − 20`;
/// i ≡ 2 is [`l05_degenerate`] with each nonzero coordinate of the last point moved `w[15] % 5 − 2` ulps (its f64 bits
/// plus that), so a fifth stay degenerate and the rest sit one or two ulps off it, inside the float filters' error
/// bounds; i ≡ 3 is the float `(w[k] as i32)·2^−31`. The SoS indices are `w[16 + k] << 2 | k`, distinct by
/// construction.
fn l05_case(w: &[u32; 20], i: u64, pts: usize, dim: usize) -> (Vec<f64>, [u64; 4]) {
    let mut c: Vec<f64> = match i % 4 {
        2 => l05_degenerate(w, pts, dim)
            .into_iter()
            .map(|x| x as f64)
            .collect(),
        3 => w[..pts * dim]
            .iter()
            .map(|&x| f64::from(x as i32) / 2_147_483_648.0)
            .collect(),
        _ => w[..pts * dim]
            .iter()
            .map(|&x| f64::from((x % 41) as i32 - 20))
            .collect(),
    };
    if i % 4 == 2 {
        let ulps = i64::from((w[15] % 5) as i32 - 2);
        for x in &mut c[(pts - 1) * dim..] {
            if *x != 0.0 {
                *x = f64::from_bits(x.to_bits().wrapping_add_signed(ulps));
            }
        }
    }
    let idx = [0, 1, 2, 3].map(|k: usize| (u64::from(w[16 + k]) << 2) | k as u64);
    (c, idx)
}

fn sign_char(s: Sign) -> char {
    match s {
        Sign::Negative => '-',
        Sign::Zero => '0',
        Sign::Positive => '+',
    }
}

fn stage_char(s: Stage) -> char {
    match s {
        Stage::Filtered => 'F',
        Stage::Adaptive => 'A',
        Stage::Exact => 'E',
    }
}

/// One lifted predicate call on flat coordinates: its sign and stage characters (a SoS call has no stage). The
/// unstaged entry point, which consumers call, must give the staged call's sign.
fn call(name: &str, c: &[f64], idx: [u64; 4]) -> String {
    let p2 = |k: usize| [c[2 * k], c[2 * k + 1]];
    let p3 = |k: usize| [c[3 * k], c[3 * k + 1], c[3 * k + 2]];
    let ((s, st), plain) = match name {
        "orient2d" => (
            orient2d_with_stage(p2(0), p2(1), p2(2)),
            orient2d(p2(0), p2(1), p2(2)),
        ),
        "incircle" => (
            incircle_with_stage(p2(0), p2(1), p2(2), p2(3)),
            incircle(p2(0), p2(1), p2(2), p2(3)),
        ),
        "orient3d" => (
            orient3d_with_stage(p3(0), p3(1), p3(2), p3(3)),
            orient3d(p3(0), p3(1), p3(2), p3(3)),
        ),
        "insphere" => (
            insphere_with_stage(p3(0), p3(1), p3(2), p3(3), p3(4)),
            insphere(p3(0), p3(1), p3(2), p3(3), p3(4)),
        ),
        "orient2d_sos" => {
            return sign_char(orient2d_sos(p2(0), p2(1), p2(2), idx[0], idx[1], idx[2]))
                .to_string();
        }
        "orient3d_sos" => {
            return sign_char(orient3d_sos(p3(0), p3(1), p3(2), p3(3), idx)).to_string();
        }
        other => panic!("no L-05 predicate {other}"),
    };
    assert_eq!(
        plain, s,
        "{name}({c:?}): the unstaged sign is the staged one"
    );
    format!("{}{}", sign_char(s), stage_char(st))
}

/// L-05's golden (§31.7 "origin's degenerate-orientation cases"; B3D-WP-14-04): the lifted predicates give the
/// origin's sign, and stage, at the pin on every origin fixture (the four exact degeneracies `Zero`) and on all 6 × 10⁴
/// drawn cases, and they read the generator's corpus. Both corpus files' digests are pinned.
#[test]
fn l05_predicates_match_origin() {
    let inputs = file("inputs.json");
    let origin = file("origin.json");
    assert_eq!(
        hash_bytes(inputs.as_bytes()).to_hex(),
        L05_INPUTS_B3,
        "inputs.json digest"
    );
    assert_eq!(
        hash_bytes(origin.as_bytes()).to_hex(),
        L05_ORIGIN_B3,
        "origin.json digest"
    );
    assert_eq!(l05_inputs_json(), inputs, "inputs.json is the draw rule's");

    let fx = fixtures();
    let want = string_field(origin, "fixtures");
    assert_eq!(want.len(), 2 * fx.len(), "origin.json fixtures");
    for (k, (key, pred, c)) in fx.iter().enumerate() {
        let got = call(pred, c, [0; 4]);
        assert_eq!(got, want[2 * k..2 * k + 2], "fixture {key}: {pred}({c:?})");
        if DEGENERATE.contains(key) {
            assert!(got.starts_with('0'), "fixture {key} is an exact degeneracy");
        }
    }

    let d = Draws::under(L05_DOMAIN);
    let mut corpus = Blake3::new();
    let mut cases = 0u64;
    for (p, &(name, pts, dim)) in PREDICATES.iter().enumerate() {
        let want = string_field(origin, name);
        let width = if name.ends_with("_sos") { 1 } else { 2 };
        assert_eq!(want.len(), width * CASES as usize, "origin.json {name}");
        for i in 0..CASES {
            let (c, idx) = l05_case(&d.case_words(p, i), i, pts, dim);
            for x in &c {
                corpus.update(&x.to_bits().to_le_bytes());
            }
            if width == 1 {
                for k in &idx[..pts] {
                    corpus.update(&k.to_le_bytes());
                }
            }
            let at = width * i as usize;
            let got = call(name, &c, idx);
            assert_eq!(
                got,
                want[at..at + width],
                "{name} case {i}: {c:?} indices {idx:?}"
            );
            cases += 1;
        }
    }
    assert_eq!(
        corpus.finalize().to_hex(),
        string_field(origin, "corpus_blake3"),
        "the drawn corpus is the generator's"
    );
    // What the golden compared, for GATE-LIFT-01's registered denominators (`xtask check-lifts`).
    println!(
        "GOLDEN-CASES L-05 cases={} fixtures={} per_predicate={CASES} predicates={}",
        cases + fx.len() as u64,
        fx.len(),
        PREDICATES.len()
    );
}

#[test]
fn l05_eft_resolves_to_lift() {
    use fforest_core::lift::eft::two_sum;

    let big = (1_u64 << 54) as f64;
    for (a, b, expected) in [
        (3.25, 1.5, (1.75, 0.0)),
        (big, 1.0, (big, -1.0)),
        (1.0, big, (-big, 1.0)),
    ] {
        assert_eq!(two_sum(a, -b), expected);
        assert_eq!(super::expansion::two_diff(a, b), expected);
    }
}

/// The offsets and coordinates fit exactly in f64. Every eighth triangle is
/// collinear, including after translation far from the origin.
fn lattice_triangles() -> impl Iterator<Item = [[f64; 2]; 3]> {
    let draws = Draws::under("GATE-LIFT-01/L-05/lattice/v1");
    (0..4096).map(move |i| {
        let w = draws.case_words(0, i);
        let point = |j: usize| [w[j], w[j + 1]].map(|x| f64::from(x as i32));
        let a = point(0);
        let b = point(2);
        let c = if i % 8 == 0 {
            [2.0 * b[0] - a[0], 2.0 * b[1] - a[1]]
        } else {
            point(4)
        };
        [a, b, c]
    })
}

#[test]
fn l05_orient2d_antisymmetric() {
    for [a, b, c] in lattice_triangles() {
        let det = (b[0] - a[0]) as i128 * (c[1] - a[1]) as i128
            - (b[1] - a[1]) as i128 * (c[0] - a[0]) as i128;
        let sign = orient2d(a, b, c);
        assert_eq!(
            sign_char(sign),
            match det.signum() {
                -1 => '-',
                0 => '0',
                _ => '+',
            }
        );
        assert_eq!(orient2d(b, a, c), sign.flip());
    }
}

#[test]
fn l05_translation_invariance_on_lattice() {
    let offset = (1_u64 << 50) as f64;
    for [a, b, c] in lattice_triangles() {
        let [p, q, r] = [a, b, c].map(|[x, y]| [x + offset, y - offset]);
        assert_eq!(orient2d(p, q, r), orient2d(a, b, c));
    }
}
