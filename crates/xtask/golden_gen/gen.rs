//! Origin-side golden generator for the §31.7 lifts L-01 (fs-blake3), L-02 (fs-math det, dd, eft, payne), L-03
//! (fs-rand philox), L-04 (fs-eproc), L-05 (fs-ivl predicates and expansion) and L-06 (fs-rand qmc), B3D-WP-14-04 and
//! B3D-WP-14-60. std only; not a workspace member. `run.sh` builds it with rustc against the origin crates compiled
//! from a `git archive` export of the FF-SIM-00 pin, on the pin's own rust-toolchain channel, and it writes the lift's
//! `origin.json` (canonical P-8 JSON) to stdout.
//!
//! usage: gen <L-01|L-02|L-03|L-04|L-05|L-06> <inputs.json>
//!
//! The draw rule (the forestry golden re-derives `inputs.json` with the lifted code and must get the same bytes):
//! - `seed` and `tile` are the first 12 bytes, little-endian, of BLAKE3 derive_key("FFOREST-SEEDROOT-1") over the
//!   corpus domain "GATE-LIFT-01/<lift id>/v1" (B3D-WP-05a-49); `kernel` is 0. inputs.json records all three.
//! - draw j = philox4x32_10([j lo, j hi, tile, kernel], [seed lo, seed hi]) (the §12.4 word layout).
//! - L-03: key k = words 0..2 of draw k (k < 16); counter base k = draw 16 + k; block (k, j) is
//!   philox4x32_10([base0 + j (wrapping), base1, base2, base3], key k) for j < 10,000.
//! - L-01: input i (i < 10,000) has the length inputs.json lists; its bytes are the next ones of the byte stream made
//!   of draws 10,000, 10,001, … (words 0..4, each little-endian), inputs taking consecutive, disjoint runs.
//! - L-02: sum vector v (v < 10,000) has the length inputs.json lists; element k of the concatenated vectors is
//!   `l02_element` of draw 10,000 + k and of the previous element of its vector; each vector is summed left to right
//!   in `Dd` through `impl Add for Dd` from `Dd::ZERO`. The trig arguments are the f64 bits inputs.json lists.
//! - L-04: path p (p < 1,000) runs the monitor of its block (`L04_BLOCKS`) with the length and the parameters
//!   `[alpha, a, b, c]` inputs.json lists; observation t comes from draw (p + 1)·2^32 + t and drift training sample i
//!   from draw (p + 1)·2^32 + 2^16 + i, and each step's outputs go into the path's BLAKE3 `Trace` (the forestry
//!   golden `crates/fforest-verify/src/monitors/eproc_golden.rs` documents every rule). origin.json holds the 1,000
//!   digests and the e-value arithmetic over the paths' ends.
//! - L-06: Owen seed k (k < 16) = word 0 | word 1 << 32 of draw k; its 64 point indices are word 0 of draws
//!   16 + 64k + i (i < 64). origin.json holds, as BLAKE3 over each coordinate's f64 bits (little-endian) in order:
//!   `Sobol::new(d).points(10,000)` for d = 1..=10 (with point 9,999 of d = 10 in full); per seed,
//!   `Sobol::new(10).point_with_owen_scramble` at points 0..1,024 then its 64 indices (with point 0 in full); and the
//!   origin test fixtures `Sobol::scrambled(4, 0xA11CE)` points 0..128 and `Sobol::scrambled(4, 0xB0B)` points 0..64,
//!   with `Sobol::new(6).point_with_owen_scramble` under 0x4655_4c4c_5041_5448 at its seven indices in full.
//! - L-05: predicate p (orient2d, incircle, orient3d, insphere, orient2d_sos, orient3d_sos) case i (i < `cases`)
//!   reads draws (p + 1)·2^32 + 5i … + 5i + 4 (`l05_case` gives the points). origin.json holds the sign (and stage)
//!   characters of every case and of the origin's fixtures (inputs.json lists their f64 bits), and one BLAKE3 over
//!   the drawn corpus.

use std::io::Write;

const DRAWS: u32 = 10_000;
const KEYS: usize = 16;
const INPUTS: u64 = 10_000;

/// The unsigned integers of the JSON array that follows `"<key>":` in `text`, flattened.
fn ints_after(text: &str, key: &str) -> Vec<u64> {
    let at = text
        .find(&format!("\"{key}\":"))
        .unwrap_or_else(|| fail(&format!("inputs.json has no `{key}`")));
    let rest = &text[at + key.len() + 3..];
    let end = if rest.starts_with('[') {
        let mut depth = 0i32;
        rest.char_indices()
            .find(|&(_, c)| {
                depth += match c {
                    '[' => 1,
                    ']' => -1,
                    _ => 0,
                };
                depth == 0
            })
            .map_or(rest.len(), |(i, _)| i + 1)
    } else {
        rest.find([',', '}']).unwrap_or(rest.len())
    };
    rest[..end]
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap_or_else(|_| fail(&format!("`{key}`: {s} is not a u64"))))
        .collect()
}

fn fail(msg: &str) -> ! {
    eprintln!("gen: {msg}");
    std::process::exit(2)
}

struct Stream {
    seed: u64,
    tile: u32,
    kernel: u32,
}

impl Stream {
    fn from_inputs(text: &str) -> Self {
        let one = |k: &str| match ints_after(text, k).as_slice() {
            [v] => *v,
            other => fail(&format!("`{k}` holds {} numbers, want 1", other.len())),
        };
        let small = |k: &str| u32::try_from(one(k)).unwrap_or_else(|_| fail(&format!("`{k}` exceeds u32")));
        Self {
            seed: one("seed"),
            tile: small("tile"),
            kernel: small("kernel"),
        }
    }

    fn draw(&self, j: u64) -> [u32; 4] {
        philox::philox4x32_10(
            [j as u32, (j >> 32) as u32, self.tile, self.kernel],
            [self.seed as u32, (self.seed >> 32) as u32],
        )
    }
}

fn words(rows: &[[u32; 4]]) -> String {
    let row = |r: &[u32; 4]| format!("[{},{},{},{}]", r[0], r[1], r[2], r[3]);
    format!("[{}]", rows.iter().map(row).collect::<Vec<_>>().join(","))
}

fn strings(xs: &[String]) -> String {
    format!(
        "[{}]",
        xs.iter().map(|x| format!("\"{x}\"")).collect::<Vec<_>>().join(",")
    )
}

fn l03(text: &str) -> String {
    let keys: Vec<[u32; 2]> = ints_after(text, "keys")
        .chunks(2)
        .map(|c| [c[0] as u32, c[1] as u32])
        .collect();
    let bases: Vec<[u32; 4]> = ints_after(text, "counter_bases")
        .chunks(4)
        .map(|c| [c[0] as u32, c[1] as u32, c[2] as u32, c[3] as u32])
        .collect();
    if keys.len() != KEYS || bases.len() != KEYS {
        fail("L-03 inputs.json wants 16 keys and 16 counter bases");
    }
    let mut first = Vec::new();
    let mut digests = Vec::new();
    for (key, base) in keys.iter().zip(&bases) {
        let mut h = fs_blake3::Blake3::new();
        for j in 0..DRAWS {
            let block = philox::philox4x32_10([base[0].wrapping_add(j), base[1], base[2], base[3]], *key);
            if j == 0 {
                first.push(block);
            }
            for w in block {
                h.update(&w.to_le_bytes());
            }
        }
        digests.push(h.finalize().to_hex());
    }
    format!(
        "{{\"first_blocks\":{},\"stream_blake3\":{}}}",
        words(&first),
        strings(&digests)
    )
}

fn l01(text: &str) -> String {
    let s = Stream::from_inputs(text);
    let lengths = ints_after(text, "lengths");
    if lengths.len() as u64 != INPUTS {
        fail("L-01 inputs.json wants 10000 lengths");
    }
    let domain = "GATE-LIFT-01/L-01/v1";
    let mut j = INPUTS;
    let mut pending: Vec<u8> = Vec::new();
    let (mut plain, mut derived) = (Vec::new(), Vec::new());
    for &len in &lengths {
        let len = usize::try_from(len).unwrap_or_else(|_| fail("length exceeds usize"));
        while pending.len() < len {
            for w in s.draw(j) {
                pending.extend_from_slice(&w.to_le_bytes());
            }
            j += 1;
        }
        let input: Vec<u8> = pending.drain(..len).collect();
        plain.push(fs_blake3::hash_bytes(&input).to_hex());
        derived.push(fs_blake3::hash_domain(domain, &input).to_hex());
    }
    format!(
        "{{\"hash_bytes\":{},\"hash_domain\":{}}}",
        strings(&plain),
        strings(&derived)
    )
}

/// The forestry golden's `l02_element`, restated (the two must agree for the corpus to be the same).
fn l02_element(w: [u32; 4], prev: Option<f64>) -> f64 {
    let mant = ((u64::from(w[1]) << 20) | u64::from(w[2] >> 12)) & ((1 << 52) - 1);
    let sign = u64::from(w[3] >> 31) << 63;
    let e = w[3] & 0x7FFF_FFFF;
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

fn nums(xs: &[u64]) -> String {
    format!(
        "[{}]",
        xs.iter().map(u64::to_string).collect::<Vec<_>>().join(",")
    )
}

fn l02(text: &str) -> String {
    use fs_math::dd::Dd;
    let s = Stream::from_inputs(text);
    let lengths = ints_after(text, "lengths");
    let args = ints_after(text, "trig_args");
    if lengths.len() as u64 != INPUTS || args.len() as u64 != INPUTS {
        fail("L-02 inputs.json wants 10000 lengths and 10000 trig_args");
    }
    let mut j = INPUTS;
    let mut sums = Vec::new();
    for &len in &lengths {
        let (mut acc, mut prev) = (Dd::ZERO, None);
        for _ in 0..len {
            let x = l02_element(s.draw(j), prev);
            j += 1;
            acc = acc + Dd::from_f64(x);
            prev = Some(x);
        }
        sums.extend([acc.hi.to_bits(), acc.lo.to_bits()]);
    }
    let (mut sin, mut cos, mut tan) = (Vec::new(), Vec::new(), Vec::new());
    for &b in &args {
        let x = f64::from_bits(b);
        sin.push(fs_math::det::sin(x).to_bits());
        cos.push(fs_math::det::cos(x).to_bits());
        tan.push(fs_math::det::tan(x).to_bits());
    }
    format!(
        "{{\"cos\":{},\"sin\":{},\"sums\":{},\"tan\":{}}}",
        nums(&cos),
        nums(&sin),
        nums(&sums),
        nums(&tan)
    )
}

/// The quoted strings of the JSON array after `"<key>":` in `text`.
fn strings_after(text: &str, key: &str) -> Vec<String> {
    let at = text
        .find(&format!("\"{key}\":["))
        .unwrap_or_else(|| fail(&format!("inputs.json has no `{key}` array")));
    let rest = &text[at + key.len() + 4..];
    let body = &rest[..rest.find(']').unwrap_or_else(|| fail(&format!("`{key}`: unterminated")))];
    body.split(',').filter(|s| !s.is_empty()).map(|s| s.trim_matches('"').to_owned()).collect()
}

/// The L-04 path blocks: kind name and path count, in path order.
const L04_BLOCKS: [(&str, usize); 6] =
    [("betting", 250), ("pairwise", 150), ("gaussian", 150), ("bernoulli", 150), ("drift", 150), ("coverage", 150)];
const TWO_M53: f64 = 1.0 / 9_007_199_254_740_992.0;
const TWO_M24: f64 = 1.0 / 16_777_216.0;

/// A draw's 53 bits as a double in [0, 1) (the forestry golden's `unit`).
fn unit(w: [u32; 4]) -> f64 {
    ((u64::from(w[1]) << 21) | u64::from(w[2] >> 11)) as f64 * TWO_M53
}

/// The forestry golden's `Trace`: one path's outputs as little-endian bytes into BLAKE3.
struct Trace(fs_blake3::Blake3);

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

fn bernoulli_code(e: fs_eproc::bernoulli::BernoulliCsError) -> u8 {
    use fs_eproc::bernoulli::BernoulliCsError as E;
    match e {
        E::InvalidAlpha => 0,
        E::InvalidProbability => 1,
        E::SampleLimit => 2,
        E::NumericalRange => 3,
    }
}

fn pairwise_error(t: &mut Trace, e: fs_eproc::PairwiseInputError) {
    use fs_eproc::PairwiseInputError as E;
    let (tag, x, y) = match e {
        E::InvalidLossSpan { span_bits } => (1, span_bits, 0),
        E::NonFiniteLoss { loss_a_bits, loss_b_bits } => (2, loss_a_bits, loss_b_bits),
        E::NonFiniteDifference { loss_a_bits, loss_b_bits } => (3, loss_a_bits, loss_b_bits),
        E::DifferenceOutOfRange { difference_bits, span_bits } => (4, difference_bits, span_bits),
    };
    t.tag(tag);
    t.u(x);
    t.u(y);
}

/// L-04: each registered path through the origin's monitor (the forestry golden's `Path::run`, restated), then the
/// e-value arithmetic over the paths' ends.
fn l04(text: &str) -> String {
    use fs_eproc::bernoulli::BernoulliMixtureCs;
    use fs_eproc::hardening::{CoverageClaim, DriftMonitor, admission_alpha, fcr_flag};
    use fs_eproc::{
        BettingEProcess, GaussianMixtureCs, LossSpan, PairwiseRace, combine_average, combine_product,
        e_benjamini_hochberg, e_to_p,
    };
    let s = Stream::from_inputs(text);
    let kinds = strings_after(text, "kinds");
    let lengths = ints_after(text, "lengths");
    let params = ints_after(text, "params");
    let want: Vec<&str> = L04_BLOCKS.iter().flat_map(|&(k, n)| std::iter::repeat_n(k, n)).collect();
    if kinds != want || lengths.len() != 1000 || params.len() != 4000 {
        fail("L-04 inputs.json wants the six kind blocks, 1000 lengths and 4000 params");
    }
    let (mut traces, mut finals, mut claims) = (Vec::new(), Vec::new(), Vec::new());
    for (p, kind) in kinds.iter().enumerate() {
        let mut t = Trace(fs_blake3::Blake3::new());
        let [alpha, a, b, c] = [0, 1, 2, 3].map(|k| f64::from_bits(params[4 * p + k]));
        let w = |step: u64| s.draw(((p as u64 + 1) << 32) | step);
        let steps = 0..lengths[p];
        match kind.as_str() {
            "betting" => {
                let mut e = BettingEProcess::new(a);
                for step in steps {
                    let w = w(step);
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
                finals.push(e.log_e_value());
            }
            "pairwise" => {
                let mut race = PairwiseRace::new(LossSpan::new(a).unwrap_or_else(|_| fail("non-positive span")));
                for step in steps {
                    let w = w(step);
                    let base = f64::from(w[3] as i32) / 16.0;
                    let (loss_a, loss_b) = match w[0] % 16 {
                        15 => (base, base + 1.5 * a),
                        14 => (f64::NAN, base),
                        13 => (-f64::MAX, f64::MAX),
                        12 => (base, base + a),
                        _ => {
                            let gap = a * (f64::from(w[0] >> 8) * TWO_M24);
                            if unit(w) < b { (base, base + gap) } else { (base, base - gap) }
                        }
                    };
                    match race.observe(loss_a, loss_b) {
                        Ok(()) => t.tag(0),
                        Err(e) => pairwise_error(&mut t, e),
                    }
                    t.f(race.log_e_value());
                    t.tag(u8::from(race.a_beats_b(alpha)));
                }
            }
            "gaussian" => {
                let mut cs = GaussianMixtureCs::new(a, b, alpha);
                for step in steps {
                    let w = w(step);
                    let x = if w[0] % 16 == 15 { c } else { c + a * (2.0 * unit(w) - 1.0) * 1.5 };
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
            }
            "bernoulli" => {
                let mut cs = BernoulliMixtureCs::new(alpha).unwrap_or_else(|_| fail("alpha outside (0,1)"));
                for step in steps {
                    let w = w(step);
                    match cs.observe(unit(w) < a) {
                        Ok(()) => t.tag(0),
                        Err(e) => t.tag(1 + bernoulli_code(e)),
                    }
                    match cs.log_e_value(b) {
                        Ok(v) => {
                            t.tag(0);
                            t.f(v);
                        }
                        Err(e) => t.tag(1 + bernoulli_code(e)),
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
                        Err(e) => t.tag(2 + bernoulli_code(e)),
                    }
                    t.u(cs.successes());
                    t.u(cs.len());
                }
            }
            "drift" => {
                let train: Vec<f64> = (0..a as u64).map(|i| 2.0 * unit(w((1 << 16) + i)) - 1.0).collect();
                let mut monitor = DriftMonitor::new(train.clone(), alpha);
                for step in steps {
                    let w = w(step);
                    let x = if w[0] % 16 == 15 { train[w[1] as usize % train.len()] } else { b + c * (2.0 * unit(w) - 1.0) };
                    let v = monitor.observe(x);
                    t.tag(u8::from(v.drifted));
                    t.u(v.samples_at_detection);
                    t.f(v.validity_scale);
                    t.f(monitor.log_e_value());
                }
            }
            _ => {
                let mut claim = CoverageClaim::new(&format!("claim-{p}"), alpha);
                for step in steps {
                    claim.observe(unit(w(step)) >= a);
                    t.f(claim.log_e_value());
                    t.f(claim.miss_rate());
                }
                claims.push(claim);
            }
        }
        traces.push(t.0.finalize().to_hex());
    }
    let bits = |x: f64| x.to_bits();
    let idx = |xs: Vec<usize>| nums(&xs.into_iter().map(|i| i as u64).collect::<Vec<_>>());
    format!(
        "{{\"admission_alpha\":{},\"betting_average\":{},\"betting_ebh\":{},\"betting_p\":{},\"betting_product\":{},\
         \"coverage_fcr\":{},\"traces\":{}}}",
        bits(admission_alpha(0.1, claims.len())),
        bits(combine_average(&finals)),
        idx(e_benjamini_hochberg(&finals, 0.05)),
        nums(&finals.iter().map(|&l| bits(e_to_p(l))).collect::<Vec<_>>()),
        bits(combine_product(&finals)),
        idx(fcr_flag(&claims, 0.1)),
        strings(&traces)
    )
}

/// BLAKE3 over the little-endian bytes of each f64's bits, in order.
fn f64_stream_digest(xs: impl IntoIterator<Item = f64>) -> String {
    let mut h = fs_blake3::Blake3::new();
    for x in xs {
        h.update(&x.to_bits().to_le_bytes());
    }
    h.finalize().to_hex()
}

fn bit_rows(rows: &[Vec<f64>]) -> String {
    let row = |r: &Vec<f64>| nums(&r.iter().map(|x| x.to_bits()).collect::<Vec<_>>());
    format!("[{}]", rows.iter().map(row).collect::<Vec<_>>().join(","))
}

/// The origin's fixture seeds (fs-rand qmc.rs tests `owen_preserves_net_and_replays` and
/// `caller_selected_owen_scramble_reuses_directions_exactly`) and the reuse test's indices.
const L06_SEED_A11CE: u64 = 0xA11CE;
const L06_SEED_B0B: u64 = 0xB0B;
const L06_SEED_REUSE: u64 = 0x4655_4c4c_5041_5448;
const L06_REUSE_INDICES: [u32; 7] = [0, 1, 2, 7, 31, 255, u32::MAX];

fn l06(text: &str) -> String {
    use fs_rand::qmc::{MAX_SOBOL_DIM, Sobol};
    let one = |k: &str| match ints_after(text, k).as_slice() {
        [v] => *v,
        other => fail(&format!("`{k}` holds {} numbers, want 1", other.len())),
    };
    let points = u32::try_from(one("points")).unwrap_or_else(|_| fail("`points` exceeds u32"));
    let prefix = u32::try_from(one("prefix")).unwrap_or_else(|_| fail("`prefix` exceeds u32"));
    let seeds = ints_after(text, "seeds");
    let indices: Vec<Vec<u32>> = ints_after(text, "indices")
        .chunks(64)
        .map(|c| c.iter().map(|&i| u32::try_from(i).unwrap_or_else(|_| fail("an index exceeds u32"))).collect())
        .collect();
    if MAX_SOBOL_DIM != 10 || seeds.len() != 16 || indices.len() != 16 || indices.iter().any(|r| r.len() != 64) {
        fail("L-06 wants MAX_SOBOL_DIM 10, 16 seeds and 16 × 64 indices");
    }
    // (a) Unscrambled: Sobol::new(d).points(points) for d in 1..=10, one digest each, and point points-1 of d = 10.
    let mut unscrambled = Vec::new();
    let mut last = Vec::new();
    for d in 1..=MAX_SOBOL_DIM {
        let pts = Sobol::new(d).points(points);
        unscrambled.push(f64_stream_digest(pts.iter().copied()));
        if d == MAX_SOBOL_DIM {
            last = pts[pts.len() - d..].to_vec();
        }
    }
    // (c) Scrambled: per seed, Sobol::new(10).point_with_owen_scramble at points 0..prefix, then the seed's 64
    // indices; one digest each, and point 0 in full.
    let s10 = Sobol::new(MAX_SOBOL_DIM);
    let mut scrambled = Vec::new();
    let mut heads = Vec::new();
    for (seed, idx) in seeds.iter().zip(&indices) {
        let mut buf = vec![0.0; MAX_SOBOL_DIM];
        let mut all = Vec::new();
        for n in (0..prefix).chain(idx.iter().copied()) {
            s10.point_with_owen_scramble(n, &mut buf, *seed);
            if n == 0 && all.is_empty() {
                heads.push(buf.clone());
            }
            all.extend_from_slice(&buf);
        }
        scrambled.push(f64_stream_digest(all));
    }
    // (b) The origin's seeded fixtures: scrambled(4, 0xA11CE) points 0..128 (its stratification runs m ≤ 7),
    // scrambled(4, 0xB0B) points 0..64 (its seed-sensitivity check), and new(6) with the reuse seed at its indices.
    let fixture = |dim: usize, seed: u64, n: u32| {
        let s = Sobol::scrambled(dim, seed);
        let mut buf = vec![0.0; dim];
        let mut all = Vec::new();
        for i in 0..n {
            s.point(i, &mut buf);
            all.extend_from_slice(&buf);
        }
        f64_stream_digest(all)
    };
    let reuse_gen = Sobol::new(6);
    let reuse: Vec<Vec<f64>> = L06_REUSE_INDICES
        .iter()
        .map(|&i| {
            let mut buf = vec![0.0; 6];
            reuse_gen.point_with_owen_scramble(i, &mut buf, L06_SEED_REUSE);
            buf
        })
        .collect();
    format!(
        "{{\"fixture_owen_a11ce_blake3\":\"{}\",\"fixture_owen_b0b_blake3\":\"{}\",\"fixture_reuse_bits\":{},\
         \"scrambled_blake3\":{},\"scrambled_head_bits\":{},\"unscrambled_blake3\":{},\"unscrambled_last_bits\":{}}}",
        fixture(4, L06_SEED_A11CE, 128),
        fixture(4, L06_SEED_B0B, 64),
        bit_rows(&reuse),
        strings(&scrambled),
        bit_rows(&heads),
        strings(&unscrambled),
        nums(&last.iter().map(|x| x.to_bits()).collect::<Vec<_>>())
    )
}

/// L-05's origin fixtures in inputs.json key order: (key, predicate, points per call, dimension).
const L05_FIXTURES: [(&str, &str, usize, usize); 9] = [
    ("circle_in", "incircle", 4, 2),
    ("circle_out", "incircle", 4, 2),
    ("cocircular", "incircle", 4, 2),
    ("collinear", "orient2d", 3, 2),
    ("coplanar", "orient3d", 4, 3),
    ("cospherical", "insphere", 5, 3),
    ("sphere_base", "orient3d", 4, 3),
    ("sphere_in", "insphere", 5, 3),
    ("sphere_out", "insphere", 5, 3),
];
/// L-05's drawn predicates in corpus order: (origin.json key, points per call, dimension). Predicate p's case i reads
/// the 20 words of draws (p + 1)·2^32 + 5i … + 5i + 4.
const L05_PREDICATES: [(&str, usize, usize); 6] = [
    ("orient2d", 3, 2),
    ("incircle", 4, 2),
    ("orient3d", 4, 3),
    ("insphere", 5, 3),
    ("orient2d_sos", 3, 2),
    ("orient3d_sos", 4, 3),
];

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

/// An exactly degenerate integer configuration from case words (the forestry golden's `l05_degenerate`, restated):
/// with `l(k) = w[k] % 41 − 20` and `s(k) = w[k] % 7 − 3`, three collinear points a, b, a + s(4)(b − a); four coplanar
/// points a, b, c, a + s(9)(b − a) + s(10)(c − a); four points of the radius-65 circle (`l05_shell`, point w[k] % 36)
/// translated by (l(8), l(9)); five points of the radius-3 sphere (point w[k] % 30) translated by (l(10), l(11), l(12)).
fn l05_degenerate(w: &[u32; 20], pts: usize, dim: usize) -> Vec<i64> {
    let l = |k: usize| i64::from((w[k] % 41) as i32 - 20);
    let s = |k: usize| i64::from((w[k] % 7) as i32 - 3);
    match (pts, dim) {
        (3, 2) => {
            let (a, b, t) = ([l(0), l(1)], [l(2), l(3)], s(4));
            vec![a[0], a[1], b[0], b[1], a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]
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

/// Case i's points (the forestry golden's `l05_case`, restated). Cases i ≡ 0, 1 (mod 4) are lattice points, coordinate
/// k being `w[k] % 41 − 20`; i ≡ 2 is `l05_degenerate` with each nonzero coordinate of the last point moved
/// `w[15] % 5 − 2` ulps (its f64 bits plus that), so a fifth stay degenerate and the rest sit one or two ulps off it,
/// inside the float filters' error bounds; i ≡ 3 is the float `(w[k] as i32)·2^−31`. The SoS indices are
/// `w[16 + k] << 2 | k`, distinct by construction.
fn l05_case(w: &[u32; 20], i: u64, pts: usize, dim: usize) -> (Vec<f64>, [u64; 4]) {
    let mut c: Vec<f64> = match i % 4 {
        2 => l05_degenerate(w, pts, dim).into_iter().map(|x| x as f64).collect(),
        3 => w[..pts * dim].iter().map(|&x| f64::from(x as i32) / 2_147_483_648.0).collect(),
        _ => w[..pts * dim].iter().map(|&x| f64::from((x % 41) as i32 - 20)).collect(),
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

fn l05_sign(s: fs_ivl::predicates::Sign) -> char {
    use fs_ivl::predicates::Sign;
    match s {
        Sign::Negative => '-',
        Sign::Zero => '0',
        Sign::Positive => '+',
    }
}

fn l05_stage(s: fs_ivl::predicates::Stage) -> char {
    use fs_ivl::predicates::Stage;
    match s {
        Stage::Filtered => 'F',
        Stage::Adaptive => 'A',
        Stage::Exact => 'E',
    }
}

/// One predicate call on flat coordinates: its sign and stage characters (a SoS call has no stage).
fn l05_call(name: &str, c: &[f64], idx: [u64; 4]) -> String {
    use fs_ivl::predicates as p;
    let p2 = |k: usize| [c[2 * k], c[2 * k + 1]];
    let p3 = |k: usize| [c[3 * k], c[3 * k + 1], c[3 * k + 2]];
    let (s, st) = match name {
        "orient2d" => p::orient2d_with_stage(p2(0), p2(1), p2(2)),
        "incircle" => p::incircle_with_stage(p2(0), p2(1), p2(2), p2(3)),
        "orient3d" => p::orient3d_with_stage(p3(0), p3(1), p3(2), p3(3)),
        "insphere" => p::insphere_with_stage(p3(0), p3(1), p3(2), p3(3), p3(4)),
        "orient2d_sos" => return l05_sign(p::orient2d_sos(p2(0), p2(1), p2(2), idx[0], idx[1], idx[2])).to_string(),
        "orient3d_sos" => return l05_sign(p::orient3d_sos(p3(0), p3(1), p3(2), p3(3), idx)).to_string(),
        other => fail(&format!("no L-05 predicate {other}")),
    };
    format!("{}{}", l05_sign(s), l05_stage(st))
}

/// L-05 (fs-ivl predicates and expansion): the origin's sign (and stage) per fixture and per drawn case, and one
/// BLAKE3 over the drawn corpus (each coordinate's f64 bits, then each SoS call's four indices, little-endian, in case
/// order) so the two restatements of the draw rule are checked to read the same points.
fn l05(text: &str) -> String {
    let s = Stream::from_inputs(text);
    let cases = match ints_after(text, "cases").as_slice() {
        [n] => *n,
        _ => fail("L-05 inputs.json wants one `cases`"),
    };
    let mut fixtures = String::new();
    for (key, pred, pts, dim) in L05_FIXTURES {
        let bits = ints_after(text, key);
        if bits.len() != pts * dim {
            fail(&format!("fixture `{key}` holds {} numbers, want {}", bits.len(), pts * dim));
        }
        let c: Vec<f64> = bits.iter().map(|&b| f64::from_bits(b)).collect();
        fixtures.push_str(&l05_call(pred, &c, [0; 4]));
    }
    let mut corpus = fs_blake3::Blake3::new();
    let mut fields = Vec::new();
    for (p, (name, pts, dim)) in L05_PREDICATES.iter().enumerate() {
        let base = (p as u64 + 1) << 32;
        let mut out = String::new();
        for i in 0..cases {
            let mut w = [0u32; 20];
            for d in 0..5 {
                w[4 * d..4 * d + 4].copy_from_slice(&s.draw(base + 5 * i + d as u64));
            }
            let (c, idx) = l05_case(&w, i, *pts, *dim);
            for x in &c {
                corpus.update(&x.to_bits().to_le_bytes());
            }
            if name.ends_with("_sos") {
                for k in &idx[..*pts] {
                    corpus.update(&k.to_le_bytes());
                }
            }
            out.push_str(&l05_call(name, &c, idx));
        }
        fields.push((*name, out));
    }
    fields.sort();
    let body: Vec<String> = fields.iter().map(|(k, v)| format!("\"{k}\":\"{v}\"")).collect();
    format!(
        "{{\"corpus_blake3\":\"{}\",\"fixtures\":\"{fixtures}\",{}}}",
        corpus.finalize().to_hex(),
        body.join(",")
    )
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [lift, inputs] = args.as_slice() else {
        fail("usage: gen <L-01|L-02|L-03|L-04|L-05|L-06> <inputs.json>")
    };
    let text = std::fs::read_to_string(inputs).unwrap_or_else(|e| fail(&format!("{inputs}: {e}")));
    let out = match lift.as_str() {
        "L-01" => l01(&text),
        "L-02" => l02(&text),
        "L-03" => l03(&text),
        "L-04" => l04(&text),
        "L-05" => l05(&text),
        "L-06" => l06(&text),
        other => fail(&format!("no generator for {other}")),
    };
    std::io::stdout()
        .write_all(out.as_bytes())
        .unwrap_or_else(|e| fail(&format!("stdout: {e}")));
}
