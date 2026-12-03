//! The L-04 golden (the FMT-LIFT-1 `golden` of row L-04) and the forestry tests of the lifted `eproc` (BD-443).
//! Forestry's own code, never part of a lifted file; `xtask check-lifts` runs the golden alone with
//! `cargo test -p fforest-verify --locked -- --exact monitors::eproc_golden::l04_paths_match_origin`.
//!
//! The corpus lives under `crates/fforest-verify/tests/golden/lift/L-04/` (B3D-WP-14-04, B3D-WP-14-60): `inputs.json`
//! drawn here, `origin.json` written by `crates/xtask/golden_gen/gen.rs` from a `git archive` export of the pin, and
//! `generator.json` recording how. Draw rule (the generator's doc repeats it):
//! - `seed` and `tile` are the first 12 bytes, little-endian, of BLAKE3 derive_key("FFOREST-SEEDROOT-1") over the
//!   domain "GATE-LIFT-01/L-04/v1" (B3D-WP-05a-49); `kernel` is 0; draw j is
//!   philox4x32_10([j lo, j hi, tile, kernel], [seed lo, seed hi]).
//! - 1,000 paths in six blocks: `betting` 0..250 (`BettingEProcess`), `pairwise` 250..400 (`PairwiseRace`),
//!   `gaussian` 400..550 (`GaussianMixtureCs`), `bernoulli` 550..700 (`bernoulli::BernoulliMixtureCs`), `drift`
//!   700..850 (`hardening::DriftMonitor`) and `coverage` 850..1000 (`hardening::CoverageClaim`).
//! - Path p's length (1..=300), `alpha` (0.001..=0.499) and three kind parameters come from draw p (`l04_params`);
//!   inputs.json freezes the kinds, the lengths and the four parameters' f64 bits.
//! - Observation t of path p comes from draw (p + 1)·2^32 + t, and drift training sample i from draw
//!   (p + 1)·2^32 + 2^16 + i (`Path::run`).
//! - After each observation the path's outputs go into a BLAKE3 hasher as little-endian bytes (`Trace`); origin.json
//!   holds each path's digest and the e-value arithmetic over the paths' ends: `combine_product`, `combine_average`,
//!   `e_to_p` and `e_benjamini_hochberg` (α = 0.05) of the betting block's final log e-values, `fcr_flag` (budget 0.1)
//!   of the coverage claims, and `admission_alpha(0.1, 150)`.

use super::eproc::bernoulli::{BernoulliCsError, BernoulliMixtureCs};
use super::eproc::hardening::{CoverageClaim, DriftMonitor, admission_alpha, fcr_flag};
use super::eproc::{
    BettingEProcess, GaussianMixtureCs, LossSpan, PairwiseInputError, PairwiseRace,
    combine_average, combine_product, e_benjamini_hochberg, e_to_p,
};
use fforest_core::lift::det;
use fforest_core::lift::hash::{Blake3, hash_bytes, hash_domain};
use fforest_core::lift::philox::philox4x32_10;

const SEEDROOT: &str = "FFOREST-SEEDROOT-1";
const DOMAIN: &str = "GATE-LIFT-01/L-04/v1";
const PATHS: usize = 1_000;
const INPUTS_B3: &str = "69af0500034c72a8bd0c050cfdbae0ff5411300568e837327bc3017ac4da4d14";
const ORIGIN_B3: &str = "6d65b5bfd17763b8568a08db414918b7d13aa2552884d5db4760a9a970f7f564";
const GENERATOR_B3: &str = "090b37cc3a47bf3790eea674be4ffdb18813a5b69e1c4b0b6b0cee96db2c11f8";
const TWO_M53: f64 = 1.0 / 9_007_199_254_740_992.0;
const TWO_M24: f64 = 1.0 / 16_777_216.0;

// The corpus and the sources the tests read are embedded at compile time, so the tests read no files at run time.
fn file(name: &str) -> &'static str {
    match name {
        "inputs.json" => include_str!("../../tests/golden/lift/L-04/inputs.json"),
        "origin.json" => include_str!("../../tests/golden/lift/L-04/origin.json"),
        "generator.json" => include_str!("../../tests/golden/lift/L-04/generator.json"),
        "eproc.rs" => include_str!("eproc.rs"),
        "eproc/bernoulli.rs" => include_str!("eproc/bernoulli.rs"),
        "eproc/hardening.rs" => include_str!("eproc/hardening.rs"),
        "mod.rs" => include_str!("mod.rs"),
        "CONTRACT.md" => include_str!("../../CONTRACT.md"),
        "Cargo.lock" => include_str!("../../../../Cargo.lock"),
        _ => panic!("no embedded file {name}"),
    }
}

/// The JSON array or scalar after `"<key>":` in `text`, as its raw text.
fn raw<'t>(text: &'t str, key: &str) -> &'t str {
    let tag = format!("\"{key}\":");
    let at = text.find(&tag).unwrap_or_else(|| panic!("no `{key}`"));
    let rest = &text[at + tag.len()..];
    let end = if rest.starts_with('[') {
        rest.find(']').map(|i| i + 1)
    } else {
        rest.find([',', '}'])
    };
    &rest[..end.unwrap_or(rest.len())]
}

fn ints(text: &str, key: &str) -> Vec<u64> {
    raw(text, key)
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().expect("a u64"))
        .collect()
}

fn one(text: &str, key: &str) -> u64 {
    match ints(text, key)[..] {
        [v] => v,
        _ => panic!("`{key}` is not one number"),
    }
}

fn strings(text: &str, key: &str) -> Vec<String> {
    let body = raw(text, key);
    body[1..body.len() - 1]
        .split(',')
        .filter(|s| !s.is_empty())
        .map(|s| s.trim_matches('"').to_owned())
        .collect()
}

fn list(xs: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", xs.into_iter().collect::<Vec<_>>().join(","))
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

/// A draw's 53 bits as a double in [0, 1).
fn unit(w: [u32; 4]) -> f64 {
    ((u64::from(w[1]) << 21) | u64::from(w[2] >> 11)) as f64 * TWO_M53
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Betting,
    Pairwise,
    Gaussian,
    Bernoulli,
    Drift,
    Coverage,
}

const BLOCKS: [(Kind, usize); 6] = [
    (Kind::Betting, 250),
    (Kind::Pairwise, 150),
    (Kind::Gaussian, 150),
    (Kind::Bernoulli, 150),
    (Kind::Drift, 150),
    (Kind::Coverage, 150),
];

impl Kind {
    fn of(p: usize) -> Kind {
        let mut end = 0;
        for (kind, n) in BLOCKS {
            end += n;
            if p < end {
                return kind;
            }
        }
        panic!("path {p} lies past the corpus")
    }

    fn name(self) -> &'static str {
        match self {
            Kind::Betting => "betting",
            Kind::Pairwise => "pairwise",
            Kind::Gaussian => "gaussian",
            Kind::Bernoulli => "bernoulli",
            Kind::Drift => "drift",
            Kind::Coverage => "coverage",
        }
    }
}

/// Path p's length and parameters `[alpha, a, b, c]` from draw p:
/// - betting: a = null mean (0.001..=0.999), b = the observations' success rate;
/// - pairwise: a = loss span (0.125..=125), b = the chance A's loss is the lower;
/// - gaussian: a = sigma (0.01..=4), b = rho (0.01..=10), c = the observations' centre (−10..=10);
/// - bernoulli: a = success rate, b = the tested null probability (both 0..=1, ends included);
/// - drift: a = training size (1..=200), b = shift (−1..=1), c = scale (0.01..=4) of the monitored stream;
/// - coverage: a = miss rate (0..=1).
fn l04_params(p: usize, w: [u32; 4]) -> (u64, [f64; 4]) {
    let length = 1 + u64::from((w[0] & 0xFFFF) % 300);
    let alpha = f64::from(1 + (w[0] >> 16) % 499) / 1000.0;
    let rate = |x: u32| f64::from(x % 1001) / 1000.0;
    let [a, b, c] = match Kind::of(p) {
        Kind::Betting => [f64::from(1 + w[1] % 999) / 1000.0, rate(w[2]), 0.0],
        Kind::Pairwise => [f64::from(1 + w[1] % 1000) / 8.0, rate(w[2]), 0.0],
        Kind::Gaussian => [
            f64::from(1 + w[1] % 400) / 100.0,
            f64::from(1 + w[2] % 1000) / 100.0,
            (f64::from(w[3] % 2001) - 1000.0) / 100.0,
        ],
        Kind::Bernoulli => [rate(w[1]), rate(w[2]), 0.0],
        Kind::Drift => [
            f64::from(1 + w[1] % 200),
            (f64::from(w[2] % 2001) - 1000.0) / 1000.0,
            f64::from(1 + w[3] % 400) / 100.0,
        ],
        Kind::Coverage => [rate(w[1]), 0.0, 0.0],
    };
    (length, [alpha, a, b, c])
}

/// The canonical P-8 bytes of L-04's `inputs.json`.
fn l04_inputs_json() -> String {
    let d = Draws::under(DOMAIN);
    let (mut kinds, mut lengths, mut params) = (Vec::new(), Vec::new(), Vec::new());
    for p in 0..PATHS {
        let (length, ps) = l04_params(p, d.draw(p as u64));
        kinds.push(format!("\"{}\"", Kind::of(p).name()));
        lengths.push(length.to_string());
        params.extend(ps.iter().map(|x| x.to_bits().to_string()));
    }
    format!(
        "{{\"domain\":\"{DOMAIN}\",\"kernel\":{},\"kinds\":{},\"lengths\":{},\"params\":{},\"seed\":{},\"tile\":{}}}",
        d.kernel,
        list(kinds),
        list(lengths),
        list(params),
        d.seed,
        d.tile
    )
}

/// The little-endian byte trace of one path, hashed as it grows.
struct Trace(Blake3);

impl Trace {
    fn f(&mut self, x: f64) {
        self.0.update(&x.to_bits().to_le_bytes());
    }
    fn u(&mut self, n: u64) {
        self.0.update(&n.to_le_bytes());
    }
    fn tag(&mut self, t: u8) {
        self.0.update(&[t]);
    }
}

fn code(e: BernoulliCsError) -> u8 {
    match e {
        BernoulliCsError::InvalidAlpha => 0,
        BernoulliCsError::InvalidProbability => 1,
        BernoulliCsError::SampleLimit => 2,
        BernoulliCsError::NumericalRange => 3,
    }
}

fn pairwise_error(t: &mut Trace, e: PairwiseInputError) {
    let (tag, x, y) = match e {
        PairwiseInputError::InvalidLossSpan { span_bits } => (1, span_bits, 0),
        PairwiseInputError::NonFiniteLoss {
            loss_a_bits,
            loss_b_bits,
        } => (2, loss_a_bits, loss_b_bits),
        PairwiseInputError::NonFiniteDifference {
            loss_a_bits,
            loss_b_bits,
        } => (3, loss_a_bits, loss_b_bits),
        PairwiseInputError::DifferenceOutOfRange {
            difference_bits,
            span_bits,
        } => (4, difference_bits, span_bits),
    };
    t.tag(tag);
    t.u(x);
    t.u(y);
}

/// One registered path, read back from `inputs.json`.
struct Path {
    p: usize,
    kind: Kind,
    length: u64,
    params: [f64; 4],
}

fn paths(inputs: &str) -> (Draws, Vec<Path>) {
    let d = Draws {
        seed: one(inputs, "seed"),
        tile: u32::try_from(one(inputs, "tile")).expect("tile is a u32"),
        kernel: u32::try_from(one(inputs, "kernel")).expect("kernel is a u32"),
    };
    let (kinds, lengths, params) = (
        strings(inputs, "kinds"),
        ints(inputs, "lengths"),
        ints(inputs, "params"),
    );
    assert_eq!(
        (kinds.len(), lengths.len(), params.len()),
        (PATHS, PATHS, 4 * PATHS)
    );
    let paths = (0..PATHS)
        .map(|p| {
            let kind = Kind::of(p);
            assert_eq!(kinds[p], kind.name(), "path {p}'s kind");
            let f = |k: usize| f64::from_bits(params[4 * p + k]);
            Path {
                p,
                kind,
                length: lengths[p],
                params: [f(0), f(1), f(2), f(3)],
            }
        })
        .collect();
    (d, paths)
}

/// What one path leaves for the e-value arithmetic.
enum End {
    LogE(f64),
    Claim(CoverageClaim),
    Other,
}

impl Path {
    /// Feeds the path's observations to its lifted monitor; returns the trace digest and the path's end.
    fn run(&self, d: &Draws) -> (String, End) {
        let mut t = Trace(Blake3::new());
        let [alpha, a, b, c] = self.params;
        let w = |s: u64| d.draw(((self.p as u64 + 1) << 32) | s);
        let end = match self.kind {
            Kind::Betting => {
                let mut e = BettingEProcess::new(a);
                for s in 0..self.length {
                    let w = w(s);
                    let u = unit(w);
                    let x = match w[0] % 8 {
                        0..=2 => f64::from(u8::from(u < b)),
                        3..=5 => u,
                        6 => b,
                        _ => a,
                    };
                    t.f(e.observe(x));
                    t.f(e.e_value());
                    t.tag(u8::from(e.rejects_at(alpha)));
                    t.u(e.len());
                }
                End::LogE(e.log_e_value())
            }
            Kind::Pairwise => {
                let mut race =
                    PairwiseRace::new(LossSpan::new(a).expect("a drawn span is positive"));
                for s in 0..self.length {
                    let w = w(s);
                    let base = f64::from(w[3] as i32) / 16.0;
                    let (loss_a, loss_b) = match w[0] % 16 {
                        15 => (base, base + 1.5 * a),
                        14 => (f64::NAN, base),
                        13 => (-f64::MAX, f64::MAX),
                        12 => (base, base + a),
                        _ => {
                            let gap = a * (f64::from(w[0] >> 8) * TWO_M24);
                            if unit(w) < b {
                                (base, base + gap)
                            } else {
                                (base, base - gap)
                            }
                        }
                    };
                    match race.observe(loss_a, loss_b) {
                        Ok(()) => t.tag(0),
                        Err(e) => pairwise_error(&mut t, e),
                    }
                    t.f(race.log_e_value());
                    t.tag(u8::from(race.a_beats_b(alpha)));
                }
                End::Other
            }
            Kind::Gaussian => {
                let mut cs = GaussianMixtureCs::new(a, b, alpha);
                for s in 0..self.length {
                    let w = w(s);
                    let x = if w[0] % 16 == 15 {
                        c
                    } else {
                        c + a * (2.0 * unit(w) - 1.0) * 1.5
                    };
                    cs.observe(x);
                    match cs.interval() {
                        Some((mean, radius)) => {
                            t.tag(1);
                            t.f(mean);
                            t.f(radius);
                        }
                        None => t.tag(0),
                    }
                    t.f(cs.e_value_for(0.0));
                    t.f(cs.e_value_for(c));
                    t.u(cs.len());
                }
                End::Other
            }
            Kind::Bernoulli => {
                let mut cs =
                    BernoulliMixtureCs::new(alpha).expect("a drawn alpha lies inside (0,1)");
                for s in 0..self.length {
                    let w = w(s);
                    match cs.observe(unit(w) < a) {
                        Ok(()) => t.tag(0),
                        Err(e) => t.tag(1 + code(e)),
                    }
                    match cs.log_e_value(b) {
                        Ok(v) => {
                            t.tag(0);
                            t.f(v);
                        }
                        Err(e) => t.tag(1 + code(e)),
                    }
                    match cs.interval() {
                        Ok(None) => t.tag(0),
                        Ok(Some(iv)) => {
                            t.tag(1);
                            t.f(iv.mean);
                            t.f(iv.lo);
                            t.f(iv.hi);
                            t.u(iv.n);
                        }
                        Err(e) => t.tag(2 + code(e)),
                    }
                    t.u(cs.successes());
                    t.u(cs.len());
                }
                End::Other
            }
            Kind::Drift => {
                let train: Vec<f64> = (0..a as u64)
                    .map(|i| 2.0 * unit(w((1 << 16) + i)) - 1.0)
                    .collect();
                let mut monitor = DriftMonitor::new(train.clone(), alpha);
                for s in 0..self.length {
                    let w = w(s);
                    let x = if w[0] % 16 == 15 {
                        train[w[1] as usize % train.len()]
                    } else {
                        b + c * (2.0 * unit(w) - 1.0)
                    };
                    let v = monitor.observe(x);
                    t.tag(u8::from(v.drifted));
                    t.u(v.samples_at_detection);
                    t.f(v.validity_scale);
                    t.f(monitor.log_e_value());
                }
                End::Other
            }
            Kind::Coverage => {
                let mut claim = CoverageClaim::new(&format!("claim-{}", self.p), alpha);
                for s in 0..self.length {
                    claim.observe(unit(w(s)) >= a);
                    t.f(claim.log_e_value());
                    t.f(claim.miss_rate());
                }
                End::Claim(claim)
            }
        };
        (t.0.finalize().to_hex(), end)
    }
}

/// The lifted side of `origin.json`: the paths' trace digests, and every field in key order.
fn lifted_outputs(inputs: &str) -> (Vec<String>, Vec<(&'static str, String)>) {
    let (d, paths) = paths(inputs);
    let (mut traces, mut finals, mut claims) = (Vec::new(), Vec::new(), Vec::new());
    for path in &paths {
        let (digest, end) = path.run(&d);
        traces.push(digest);
        match end {
            End::LogE(l) => finals.push(l),
            End::Claim(claim) => claims.push(claim),
            End::Other => {}
        }
    }
    let bits = |x: f64| x.to_bits().to_string();
    let indices = |xs: Vec<usize>| list(xs.into_iter().map(|i| i.to_string()));
    let fields = vec![
        ("admission_alpha", bits(admission_alpha(0.1, claims.len()))),
        ("betting_average", bits(combine_average(&finals))),
        ("betting_ebh", indices(e_benjamini_hochberg(&finals, 0.05))),
        ("betting_p", list(finals.iter().map(|&l| bits(e_to_p(l))))),
        ("betting_product", bits(combine_product(&finals))),
        ("coverage_fcr", indices(fcr_flag(&claims, 0.1))),
        ("traces", list(traces.iter().map(|t| format!("\"{t}\"")))),
    ];
    (traces, fields)
}

/// The row's golden: the 1,000 registered paths through the lifted monitors (and the e-value arithmetic over their
/// ends) equal the origin's outputs at the pin bit for bit, with both corpus files' digests pinned.
#[test]
fn l04_paths_match_origin() {
    let (inputs, origin) = (file("inputs.json"), file("origin.json"));
    assert_eq!(
        hash_bytes(inputs.as_bytes()).to_hex(),
        INPUTS_B3,
        "inputs.json digest"
    );
    assert_eq!(
        hash_bytes(origin.as_bytes()).to_hex(),
        ORIGIN_B3,
        "origin.json digest"
    );
    let (got, lifted) = lifted_outputs(inputs);
    let want = strings(origin, "traces");
    assert_eq!(
        (want.len(), got.len()),
        (PATHS, PATHS),
        "exactly 1,000 paths"
    );
    let (_, paths) = paths(inputs);
    for (path, (w, g)) in paths.iter().zip(want.iter().zip(&got)) {
        assert_eq!(
            g,
            w,
            "path {} ({}, {} steps, params {:?})",
            path.p,
            path.kind.name(),
            path.length,
            path.params
        );
    }
    for (key, value) in &lifted {
        assert_eq!(value, raw(origin, key), "`{key}`");
    }
    let json = format!(
        "{{{}}}",
        lifted
            .iter()
            .map(|(k, v)| format!("\"{k}\":{v}"))
            .collect::<Vec<_>>()
            .join(",")
    );
    assert_eq!(json, origin, "origin.json bytes");
    // What the golden compared, for GATE-LIFT-01's registered denominators (`xtask check-lifts`, BD-446).
    println!("GOLDEN-CASES L-04 cases={} paths={}", got.len(), got.len());
}

#[test]
fn l04_archive_has_exactly_1000_paths() {
    let (inputs, origin) = (file("inputs.json"), file("origin.json"));
    let traces = strings(origin, "traces");
    assert_eq!(traces.len(), PATHS);
    let (_, paths) = paths(inputs);
    // Short paths can repeat one another exactly (the same few outcomes give the same outputs), so a digest may
    // recur, but only among paths of one kind: each kind's step record has its own layout.
    let mut first = std::collections::BTreeMap::new();
    for (path, t) in paths.iter().zip(&traces) {
        assert!(
            t.len() == 64 && t.bytes().all(|b| b.is_ascii_hexdigit()),
            "path {}: {t}",
            path.p
        );
        let kind = *first.entry(t).or_insert(path.kind);
        assert_eq!(
            kind, path.kind,
            "path {} repeats another kind's trace",
            path.p
        );
    }
    let count = |kind: Kind| paths.iter().filter(|p| p.kind == kind).count();
    assert_eq!(
        BLOCKS.map(|(kind, _)| count(kind)),
        [250, 150, 150, 150, 150, 150]
    );
    assert!(paths.iter().all(|p| (1..=300).contains(&p.length)));
    assert_eq!(ints(origin, "betting_p").len(), count(Kind::Betting));
}

#[test]
fn l04_archive_digest_pinned() {
    for (name, want) in [
        ("inputs.json", INPUTS_B3),
        ("origin.json", ORIGIN_B3),
        ("generator.json", GENERATOR_B3),
    ] {
        assert_eq!(hash_bytes(file(name).as_bytes()).to_hex(), want, "{name}");
    }
}

#[test]
fn l04_inputs_drawn_under_seedroot_domain() {
    assert_eq!(l04_inputs_json(), file("inputs.json"));
}

/// The three targets name no FrankenSim crate: the three `fs_math::det` references go through L-02's
/// `fforest_core::lift::det`, and the excluded test module took `fs_rand` and `fs_obs` with it.
#[test]
fn l04_no_fs_math_symbol_in_targets() {
    for target in ["eproc.rs", "eproc/bernoulli.rs", "eproc/hardening.rs"] {
        for token in ["fs_math", "fs_rand", "fs_obs", "fs_surrogate"] {
            assert!(!file(target).contains(token), "{target} names `{token}`");
        }
    }
    let uses = |target: &str, s: &str| file(target).matches(s).count();
    assert_eq!(uses("eproc.rs", "\nuse fforest_core::lift::det;\n"), 1);
    assert_eq!(
        uses("eproc/bernoulli.rs", "\nuse fforest_core::lift::det;\n"),
        1
    );
    assert_eq!(
        uses(
            "eproc/hardening.rs",
            "-fforest_core::lift::det::ln(self.alpha)"
        ),
        1
    );
}

/// `BettingEProcess` and `GaussianMixtureCs` outputs equal a hand evaluation of their origin formulas through
/// `fforest_core::lift::det`, bit for bit.
#[test]
fn l04_det_calls_resolve_to_lift_det() {
    let m = 0.5;
    let mut e = BettingEProcess::new(m);
    let (mut n, mut sum, mut sum_sq, mut log_w) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for x in [1.0, 0.25, 0.9] {
        let mu = (sum + m) / (n + 1.0);
        let var = ((sum_sq + m * m) / (n + 1.0) - mu * mu).max(1e-4);
        let lambda = ((mu - m) / var).clamp(0.0, 0.5 / m.max(1.0 - m));
        log_w += det::ln(lambda.mul_add(x - m, 1.0));
        (n, sum, sum_sq) = (n + 1.0, sum + x, sum_sq + x * x);
        assert_eq!(
            e.observe(x).to_bits(),
            log_w.to_bits(),
            "log wealth after {x}"
        );
        assert_eq!(
            e.e_value().to_bits(),
            det::exp(log_w).to_bits(),
            "wealth after {x}"
        );
        assert_eq!(e.rejects_at(0.05), log_w >= -det::ln(0.05));
    }
    assert!(log_w != 0.0, "the hand evaluation went through det::ln");
    let (sigma, rho, alpha) = (0.5, 2.0, 0.05);
    let mut cs = GaussianMixtureCs::new(sigma, rho, alpha);
    for x in [0.3, -1.25, 2.0] {
        cs.observe(x);
    }
    let (t, s) = (3.0, 0.3 + -1.25 + 2.0);
    let v = t * sigma * sigma + rho;
    let radius = det::sqrt(v * (det::ln(v / rho) + 2.0 * det::ln(1.0 / alpha))) / t;
    let (mean, r) = cs.interval().expect("three observations");
    assert_eq!(
        (mean.to_bits(), r.to_bits()),
        ((s / t).to_bits(), radius.to_bits())
    );
    let null = 1.0;
    let d = s - null * t;
    let e1 = det::sqrt(rho / v) * det::exp(d * d / (2.0 * v));
    assert_eq!(cs.e_value_for(null).to_bits(), e1.to_bits());
}

/// Property: on bounded inputs (outcomes in [0, 1] with both ends, in-span paired losses) every e-value is ≥ 0 and
/// every log e-value finite, after each of 200 observations of 300 processes.
#[test]
fn l04_e_values_nonnegative_property() {
    let d = Draws::under("BD-443/e-value-property/v1");
    for k in 0..300u64 {
        let w0 = d.draw(k);
        let null = f64::from(1 + w0[1] % 999) / 1000.0;
        let mut e = BettingEProcess::new(null);
        let span = f64::from(1 + w0[2] % 64) / 4.0;
        let mut race = PairwiseRace::new(LossSpan::new(span).expect("positive span"));
        let mut claim = CoverageClaim::new("property", null);
        for s in 0..200u64 {
            let w = d.draw(((k + 1) << 32) | s);
            let x = match w[0] % 4 {
                0 => 0.0,
                1 => 1.0,
                _ => unit(w),
            };
            e.observe(x);
            race.observe(0.0, span * (2.0 * x - 1.0))
                .expect("an in-span difference");
            claim.observe(w[3].is_multiple_of(2));
            assert!(e.e_value() >= 0.0, "process {k} step {s}: e-value");
            for (what, l) in [
                ("betting", e.log_e_value()),
                ("race", race.log_e_value()),
                ("coverage", claim.log_e_value()),
            ] {
                assert!(
                    l.is_finite(),
                    "process {k} step {s}: {what} log e-value {l}"
                );
            }
        }
    }
}

/// Metamorphic: e-BH's rejection set at α₁ < α₂ is a subset of the set at α₂, on 300 drawn log e-value sets.
#[test]
fn l04_ebh_monotone_in_alpha() {
    let d = Draws::under("BD-443/ebh-monotone/v1");
    let alphas = [0.001, 0.005, 0.01, 0.05, 0.1, 0.2, 0.5, 0.9];
    let mut grew = 0;
    for k in 0..300u64 {
        let m = 1 + d.draw(k)[0] % 60;
        let log_e: Vec<f64> = (0..u64::from(m))
            .map(|i| {
                let w = d.draw(((k + 1) << 32) | i);
                match w[0] % 32 {
                    0 => f64::INFINITY,
                    1 => f64::NEG_INFINITY,
                    _ => 16.0 * unit(w) - 6.0,
                }
            })
            .collect();
        let sets: Vec<Vec<usize>> = alphas
            .iter()
            .map(|&a| e_benjamini_hochberg(&log_e, a))
            .collect();
        for (pair, (lo, hi)) in sets.iter().zip(&sets[1..]).enumerate() {
            assert!(
                lo.iter().all(|i| hi.contains(i)),
                "set {k}: rejections at α = {} are not within those at α = {}",
                alphas[pair],
                alphas[pair + 1]
            );
            grew += usize::from(hi.len() > lo.len());
        }
    }
    assert!(grew > 0, "some rejection set grows with α");
}

/// `monitors/mod.rs` is forestry's: it declares the lift with `pub mod eproc;` and carries no provenance header.
#[test]
fn l04_mod_rs_line_not_lifted() {
    let m = file("mod.rs");
    assert_eq!(m.matches("\n#[rustfmt::skip]\npub mod eproc;\n").count(), 1);
    assert!(!m.contains("Provenance:"));
}

/// lib.rs:35 `VERSION` is byte-identical in the target (line 39, after the header) and is fforest-verify's version,
/// as fforest-verify's CONTRACT.md says.
#[test]
fn l04_version_const_byte_identical() {
    let line = |n: usize| file("eproc.rs").lines().nth(n - 1).expect("the line");
    assert_eq!(
        line(35 + 4),
        "pub const VERSION: &str = env!(\"CARGO_PKG_VERSION\");"
    );
    assert_eq!(super::eproc::VERSION, env!("CARGO_PKG_VERSION"));
    assert!(
        file("CONTRACT.md").contains("`monitors::eproc::VERSION` is fforest-verify's own version")
    );
}

/// lib.rs:27–28 keeps the `conformal-hardening` gate byte for byte, and fforest-verify's default build turns it on.
#[test]
fn l04_hardening_gate_on_by_default() {
    let lines: Vec<&str> = file("eproc.rs").lines().collect();
    assert_eq!(
        lines[27 + 4 - 1..28 + 4],
        [
            "#[cfg(feature = \"conformal-hardening\")]",
            "pub mod hardening;"
        ]
    );
    // The default build has the gate on (a build without it would not compile this module, which uses hardening).
    const { assert!(cfg!(feature = "conformal-hardening")) };
}

/// fforest-verify gains no FrankenSim crate: the workspace lock lists no `fs-*` package.
#[test]
fn l04_verify_graph_has_no_frankensim_crate() {
    let lock = file("Cargo.lock");
    assert!(lock.contains("\nname = \"fforest-verify\"\n"));
    assert!(
        !lock.contains("\nname = \"fs-"),
        "a FrankenSim crate is in the lock"
    );
}
