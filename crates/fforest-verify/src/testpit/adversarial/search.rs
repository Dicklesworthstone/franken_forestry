//! Candidate-free adversarial counterexample generator, minimizer, and exact independent
//! expectations (§35.5, BD-735, LEAD DECISION B3D-WP-08-19).
//!
//! Independence rule: this module imports ONLY `std` and S0
//! `fforest_core::{canonical, lift::hash, lift::philox, sha256}`. No candidate crate,
//! mechanism module, or even `fforest_core::units` is imported; exact-rational arithmetic
//! is self-contained here so a shared candidate bug cannot produce a shared wrong answer.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::fmt;

use fforest_core::canonical::{self, Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::lift::hash::hash_domain;
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::sha256::sha256;

/// Exact reduced signed rational (`num / den`, `den > 0`), self-contained for candidate-free
/// independent expectations.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ExactRat {
    num: i128,
    den: i128,
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

impl ExactRat {
    pub const ZERO: Self = Self { num: 0, den: 1 };
    pub const ONE: Self = Self { num: 1, den: 1 };

    pub fn new(num: i128, den: i128) -> Option<Self> {
        if den == 0 {
            return None;
        }
        let (n, d) = if den < 0 {
            (num.checked_neg()?, den.checked_neg()?)
        } else {
            (num, den)
        };
        if n == 0 {
            return Some(Self::ZERO);
        }
        let g = gcd_u128(n.unsigned_abs(), d.unsigned_abs()) as i128;
        Some(Self {
            num: n / g,
            den: d / g,
        })
    }

    pub const fn int(v: i128) -> Self {
        Self { num: v, den: 1 }
    }

    pub const fn num(self) -> i128 {
        self.num
    }

    pub const fn den(self) -> i128 {
        self.den
    }

    pub fn checked_add(self, rhs: Self) -> Option<Self> {
        let num = self
            .num
            .checked_mul(rhs.den)?
            .checked_add(rhs.num.checked_mul(self.den)?)?;
        let den = self.den.checked_mul(rhs.den)?;
        Self::new(num, den)
    }

    pub fn checked_sub(self, rhs: Self) -> Option<Self> {
        let num = self
            .num
            .checked_mul(rhs.den)?
            .checked_sub(rhs.num.checked_mul(self.den)?)?;
        let den = self.den.checked_mul(rhs.den)?;
        Self::new(num, den)
    }

    pub fn checked_mul(self, rhs: Self) -> Option<Self> {
        let g1 = gcd_u128(self.num.unsigned_abs(), rhs.den.unsigned_abs()) as i128;
        let g2 = gcd_u128(rhs.num.unsigned_abs(), self.den.unsigned_abs()) as i128;
        let n = (self.num / g1).checked_mul(rhs.num / g2)?;
        let d = (self.den / g2).checked_mul(rhs.den / g1)?;
        Self::new(n, d)
    }

    pub fn checked_div(self, rhs: Self) -> Option<Self> {
        if rhs.num == 0 {
            return None;
        }
        self.checked_mul(Self::new(rhs.den, rhs.num)?)
    }

    pub fn to_f64(self) -> f64 {
        (self.num as f64) / (self.den as f64)
    }

    pub fn to_canon_string(self) -> String {
        if self.den == 1 {
            format!("{}", self.num)
        } else {
            format!("{}/{}", self.num, self.den)
        }
    }
}

impl Ord for ExactRat {
    fn cmp(&self, other: &Self) -> Ordering {
        let lhs = self.num * other.den;
        let rhs = other.num * self.den;
        lhs.cmp(&rhs)
    }
}

impl PartialOrd for ExactRat {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for ExactRat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_canon_string())
    }
}

/// Pure hex helper over `lift::hash::hash_domain`.
pub fn derive_key_hex(context: &str, bytes: &[u8]) -> String {
    hash_domain(context, bytes).to_hex()
}

/// Pure SHA-256 hex helper over `sha256::sha256`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let raw = sha256(bytes).0;
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for &b in &raw {
        out.push(HEX[usize::from(b >> 4)] as char);
        out.push(HEX[usize::from(b & 15)] as char);
    }
    out
}

/// BD-271 / B3D-WP-08-15 `seeds.json` specification `{replicates, seed_root}`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeedSpec {
    /// 16-byte PhiloxKey seed root encoded as 32 lowercase hex digits.
    pub seed_root: [u8; 16],
    pub replicates: Vec<u32>,
}

impl SeedSpec {
    pub fn seed_root_hex(&self) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut out = String::with_capacity(32);
        for &b in &self.seed_root {
            out.push(HEX[usize::from(b >> 4)] as char);
            out.push(HEX[usize::from(b & 15)] as char);
        }
        out
    }

    pub fn from_seed_u64(seed: u64, replicates: Vec<u32>) -> Self {
        let mut root = [0u8; 16];
        root[8..16].copy_from_slice(&seed.to_be_bytes());
        Self {
            seed_root: root,
            replicates,
        }
    }

    /// Deterministic Philox4x32-10 block for `(replicate, axis_tag, step)`.
    pub fn philox_block(&self, replicate: u32, axis_tag: u32, step: u64) -> [u32; 4] {
        let k0 = u32::from_le_bytes([
            self.seed_root[0],
            self.seed_root[1],
            self.seed_root[2],
            self.seed_root[3],
        ]) ^ u32::from_le_bytes([
            self.seed_root[8],
            self.seed_root[9],
            self.seed_root[10],
            self.seed_root[11],
        ]);
        let k1 = u32::from_le_bytes([
            self.seed_root[4],
            self.seed_root[5],
            self.seed_root[6],
            self.seed_root[7],
        ]) ^ u32::from_le_bytes([
            self.seed_root[12],
            self.seed_root[13],
            self.seed_root[14],
            self.seed_root[15],
        ]);
        philox4x32_10(
            [step as u32, (step >> 32) as u32, replicate, axis_tag],
            [k0, k1],
        )
    }

    pub fn to_p8(&self) -> Result<Vec<u8>, CanonicalError> {
        canonical::to_bytes(self)
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, CanonicalError> {
        canonical::from_bytes(bytes)
    }
}

fn decode_hex16(s: &str) -> Result<[u8; 16], CanonicalError> {
    if s.len() != 32 || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(CanonicalError::new(
            0,
            "seed_root must be 32 lowercase hex chars (16 bytes)",
        ));
    }
    let mut out = [0u8; 16];
    for (i, dst) in out.iter_mut().enumerate() {
        *dst = u8::from_str_radix(&s[2 * i..2 * i + 2], 16)
            .map_err(|_| CanonicalError::new(0, "invalid hex in seed_root"))?;
    }
    Ok(out)
}

impl Canonical for SeedSpec {
    fn to_value(&self) -> Value {
        obj([
            ("replicates", self.replicates.to_value()),
            ("seed_root", Value::str(self.seed_root_hex())),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["replicates", "seed_root"])?;
        let root_s = value
            .get("seed_root")
            .and_then(Value::as_str)
            .ok_or_else(|| CanonicalError::new(0, "missing seed_root string"))?;
        let seed_root = decode_hex16(root_s)?;
        let replicates =
            Vec::<u32>::from_value(value.get("replicates").expect("validated"))?;
        if replicates.is_empty() {
            return Err(CanonicalError::new(0, "replicates must be nonempty"));
        }
        Ok(Self {
            seed_root,
            replicates,
        })
    }
}

/// The nine §35.5 stress dimensions generated by the candidate-free search.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StressDimension {
    DiscreteAtomsAndTies,
    SharedCalibrationShocks,
    RareLiabilities,
    HeavyTails,
    EventOrder,
    StorageAndResourceExtremes,
    DisconnectedSupport,
    RoundingTies,
    MetadataLoss,
}

impl StressDimension {
    pub const ALL: [Self; 9] = [
        Self::DiscreteAtomsAndTies,
        Self::SharedCalibrationShocks,
        Self::RareLiabilities,
        Self::HeavyTails,
        Self::EventOrder,
        Self::StorageAndResourceExtremes,
        Self::DisconnectedSupport,
        Self::RoundingTies,
        Self::MetadataLoss,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DiscreteAtomsAndTies => "discrete atoms and ties",
            Self::SharedCalibrationShocks => "shared calibration shocks",
            Self::RareLiabilities => "rare liabilities",
            Self::HeavyTails => "heavy tails",
            Self::EventOrder => "event order",
            Self::StorageAndResourceExtremes => "storage and resource extremes",
            Self::DisconnectedSupport => "disconnected support",
            Self::RoundingTies => "rounding ties",
            Self::MetadataLoss => "metadata loss",
        }
    }

    pub const fn axis_tag(self) -> u32 {
        match self {
            Self::DiscreteAtomsAndTies => 1,
            Self::SharedCalibrationShocks => 2,
            Self::RareLiabilities => 3,
            Self::HeavyTails => 4,
            Self::EventOrder => 5,
            Self::StorageAndResourceExtremes => 6,
            Self::DisconnectedSupport => 7,
            Self::RoundingTies => 8,
            Self::MetadataLoss => 9,
        }
    }
}

/// One candidate-free search probe covering either a legal boundary input or a deliberately
/// invalid input across a §35.5 stress dimension.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchProbe {
    pub dimension: StressDimension,
    pub replicate: u32,
    pub deliberately_invalid: bool,
    pub values: Vec<i64>,
}

/// Generate deterministic candidate-free search probes across all nine §35.5 stress dimensions
/// covering both legal boundary inputs and deliberately invalid inputs from `SeedSpec`.
pub fn generate_probes(seeds: &SeedSpec, dim: StressDimension) -> Vec<SearchProbe> {
    let mut out = Vec::with_capacity(seeds.replicates.len() * 2);
    for &rep in &seeds.replicates {
        let b0 = seeds.philox_block(rep, dim.axis_tag(), 0);
        let b1 = seeds.philox_block(rep, dim.axis_tag(), 1);
        let legal_vals = match dim {
            StressDimension::DiscreteAtomsAndTies => vec![0i64; 24 + (b0[0] % 8) as usize],
            StressDimension::SharedCalibrationShocks => {
                let shock = i64::from(b0[0] % 5) + 1;
                vec![shock, shock, -shock, -shock]
            }
            StressDimension::RareLiabilities => {
                let mut v = vec![1i64; 475];
                if b0[0].is_multiple_of(1000) {
                    v[0] = -999;
                }
                v
            }
            StressDimension::HeavyTails => vec![
                i64::from(b0[0] % 10),
                -i64::from(b0[1] % 10),
                10_000,
                -10_000,
            ],
            StressDimension::EventOrder => vec![1, 2, 0, i64::from(b0[0] % 4)],
            StressDimension::StorageAndResourceExtremes => {
                vec![0, 1, i64::from(b0[0] % 64) + 1]
            }
            StressDimension::DisconnectedSupport => vec![0, 1, 100, 101],
            StressDimension::RoundingTies => vec![5, -5, 15, -15, i64::from(b0[0] % 10) * 10 + 5],
            StressDimension::MetadataLoss => vec![1, 0, i64::from(b0[0] % 3)],
        };
        out.push(SearchProbe {
            dimension: dim,
            replicate: rep,
            deliberately_invalid: false,
            values: legal_vals,
        });

        let invalid_vals = match dim {
            StressDimension::DiscreteAtomsAndTies => vec![-1, 0, 0, i64::from(b1[0] % 3)],
            StressDimension::SharedCalibrationShocks => vec![0, 0, 0],
            StressDimension::RareLiabilities => vec![-999, 1000, -1001],
            StressDimension::HeavyTails => vec![i64::MAX / 2, i64::MIN / 2],
            StressDimension::EventOrder => vec![2, 1, 0],
            StressDimension::StorageAndResourceExtremes => vec![-1, 0],
            StressDimension::DisconnectedSupport => vec![0, 10, 5],
            StressDimension::RoundingTies => vec![1, 0, -1],
            StressDimension::MetadataLoss => Vec::new(),
        };
        out.push(SearchProbe {
            dimension: dim,
            replicate: rep,
            deliberately_invalid: true,
            values: invalid_vals,
        });
    }
    out
}

/// Deterministic sequence minimizer (§35.5): deletes one element at a time left-to-right,
/// keeping a deletion iff `fails` still holds, until no single deletion fails `fails`.
pub fn minimize_sequence<T: Clone, F: Fn(&[T]) -> bool>(initial: &[T], fails: F) -> Vec<T> {
    if !fails(initial) {
        return initial.to_vec();
    }
    let mut cur = initial.to_vec();
    loop {
        let mut improved = false;
        for idx in 0..cur.len() {
            let mut candidate = Vec::with_capacity(cur.len() - 1);
            candidate.extend_from_slice(&cur[..idx]);
            candidate.extend_from_slice(&cur[idx + 1..]);
            if fails(&candidate) {
                cur = candidate;
                improved = true;
                break;
            }
        }
        if !improved {
            break;
        }
    }
    cur
}

/// Deterministic numeric sequence minimizer (§35.5): deletes elements one at a time until
/// length-minimal, then halves and steps each nonzero number toward zero while `fails` still
/// holds, guaranteeing that no single deletion or shrink still fails `fails`.
pub fn minimize_i64_sequence<F: Fn(&[i64]) -> bool>(initial: &[i64], fails: F) -> Vec<i64> {
    if !fails(initial) {
        return initial.to_vec();
    }
    let mut cur = minimize_sequence(initial, &fails);
    loop {
        let mut improved = false;
        // Try deleting again in case shrunk numbers exposed redundant items.
        for idx in 0..cur.len() {
            let mut candidate = Vec::with_capacity(cur.len() - 1);
            candidate.extend_from_slice(&cur[..idx]);
            candidate.extend_from_slice(&cur[idx + 1..]);
            if fails(&candidate) {
                cur = candidate;
                improved = true;
                break;
            }
        }
        if improved {
            continue;
        }
        for idx in 0..cur.len() {
            let v = cur[idx];
            if v == 0 {
                continue;
            }
            let candidates = [0i64, v / 2, if v > 0 { v - 1 } else { v + 1 }];
            for next_v in candidates {
                if next_v == v {
                    continue;
                }
                let mut candidate = cur.clone();
                candidate[idx] = next_v;
                if fails(&candidate) {
                    cur = candidate;
                    improved = true;
                    break;
                }
            }
            if improved {
                break;
            }
        }
        if !improved {
            break;
        }
    }
    cur
}

/// Verify that `minimized` still fails `fails` AND no single element deletion or shrink-toward-zero
/// step also fails `fails`.
pub fn is_local_minimum_i64<F: Fn(&[i64]) -> bool>(minimized: &[i64], fails: F) -> bool {
    if !fails(minimized) {
        return false;
    }
    for idx in 0..minimized.len() {
        let mut del = Vec::with_capacity(minimized.len() - 1);
        del.extend_from_slice(&minimized[..idx]);
        del.extend_from_slice(&minimized[idx + 1..]);
        if fails(&del) {
            return false;
        }
        let v = minimized[idx];
        if v != 0 {
            for next_v in [0i64, v / 2, if v > 0 { v - 1 } else { v + 1 }] {
                if next_v != v {
                    let mut shrunk = minimized.to_vec();
                    shrunk[idx] = next_v;
                    if fails(&shrunk) {
                        return false;
                    }
                }
            }
        }
    }
    true
}

// ----------------------------------------------------------------------------- Independent expectations for the 5 §35.5 regressions

/// Result of independent KA-ADV-TIED verification (§10.6 ADR-FCST-08, M01).
#[derive(Clone, Debug, PartialEq)]
pub struct KaAdvTiedExpectation {
    pub legacy_crossing_draw: usize,
    pub legacy_wealth_at_20: f64,
    pub legacy_max_before_20: f64,
    pub uniform_rank_support_n20: Vec<(u32, ExactRat)>,
    pub tied_multiset_tuple_count: usize,
}

fn legacy_arm_wealth(values: &[f64], target: f64) -> f64 {
    let mut wealth = 1.0_f64;
    let mut total = 0.0_f64;
    let mut squares = 0.0_f64;
    for (idx, &value) in values.iter().enumerate() {
        let count = (idx + 1) as f64;
        let mean = (total + target) / count;
        let variance = ((squares + target * target) / count - mean * mean).max(1e-4);
        let max_bet = 0.5 / target.max(1.0 - target);
        let bet = ((mean - target) / variance).clamp(0.0, max_bet);
        wealth *= 1.0 + bet * (value - target);
        total += value;
        squares += value * value;
    }
    wealth
}

/// Independent KA-ADV-TIED calculation matching `planning/repro/r6_P2_checks.py::check_m01`.
pub fn ka_adv_tied_expectation() -> KaAdvTiedExpectation {
    let rank = 0.5_f64 / 101.0_f64;
    let target = 0.6_f64;
    let mut max_before_20 = 0.0_f64;
    let mut wealth_at_20 = 0.0_f64;
    let mut crossing_draw = 0usize;
    for n in 1..=20 {
        let low = vec![rank; n];
        let high = vec![1.0 - rank; n];
        let e = 0.5 * (legacy_arm_wealth(&low, target) + legacy_arm_wealth(&high, target));
        if n < 20 && e > max_before_20 {
            max_before_20 = e;
        }
        if n == 20 {
            wealth_at_20 = e;
        }
        if crossing_draw == 0 && e >= 100.0 {
            crossing_draw = n;
        }
    }

    // ADR-FCST-08 repair on constant-zero stream at draw n=20: lo=1, hi=20, uniform 1/20.
    let support = (1..=20u32)
        .map(|r| (r, ExactRat::new(1, 20).expect("1/20")))
        .collect();

    // Exhaustive insertion-rank factorization over all 24 permutations of tied multiset
    // [(0, 0), (0, 1), (1, 0), (2, 0)].
    let tuples = ka_adv_tied_rank_factorization();

    KaAdvTiedExpectation {
        legacy_crossing_draw: crossing_draw,
        legacy_wealth_at_20: wealth_at_20,
        legacy_max_before_20: max_before_20,
        uniform_rank_support_n20: support,
        tied_multiset_tuple_count: tuples.len(),
    }
}

/// Exact set of insertion-rank 4-tuples over all 24 permutations of the 4-element multiset
/// with ties `[(0,0), (0,1), (1,0), (2,0)]` — equals `{1}×{1,2}×{1,2,3}×{1,2,3,4}` (24 tuples).
pub fn ka_adv_tied_rank_factorization() -> BTreeSet<[u32; 4]> {
    let items: [(u8, u8); 4] = [(0, 0), (0, 1), (1, 0), (2, 0)];
    let mut out = BTreeSet::new();
    let mut idxs = [0usize, 1, 2, 3];
    permute4(&mut idxs, 0, &mut |perm| {
        let mut tuple = [0u32; 4];
        for i in 0..4 {
            let cur = items[perm[i]];
            let mut rank = 1u32;
            for &prev_i in &perm[..i] {
                if items[prev_i] < cur {
                    rank += 1;
                }
            }
            tuple[i] = rank;
        }
        out.insert(tuple);
    });
    out
}

fn permute4<F: FnMut(&[usize; 4])>(arr: &mut [usize; 4], start: usize, f: &mut F) {
    if start == 4 {
        f(arr);
        return;
    }
    for i in start..4 {
        arr.swap(start, i);
        permute4(arr, start + 1, f);
        arr.swap(start, i);
    }
}

/// Result of independent KA-PROMO-RARE verification (§27.13 PX-14, M04).
#[derive(Clone, Debug, PartialEq)]
pub struct KaPromoRareExpectation {
    pub exact_mean: ExactRat,
    pub all_positive_prob: f64,
    pub normal_t_stat_exceeds_100: bool,
    pub bounded_rejects_all_seven_indices: bool,
    pub min_bounded_lb_at_index_1: f64,
}

/// Independent KA-PROMO-RARE computation matching `planning/repro/r6_P4_checks.py::promotion`.
pub fn ka_promo_rare_expectation() -> KaPromoRareExpectation {
    // +1 w.p. 999/1000, -999 w.p. 1/1000 -> exact mean 0.
    let pos = ExactRat::new(999, 1000).expect("999/1000");
    let neg = ExactRat::new(-999, 1000).expect("-999/1000");
    let exact_mean = pos.checked_add(neg).expect("exact zero");

    // (999/1000)^475 via exact binary exponentiation in f64 (0.6217372778...).
    let all_positive_prob = pow_f64(0.999_f64, 475);

    // Deterministic Philox centered jitter in [-0.0001, +0.0001] for 475 draws.
    let seeds = SeedSpec::from_seed_u64(730, vec![0]);
    let mut sample = Vec::with_capacity(475);
    for k in 0..475u64 {
        let blk = seeds.philox_block(0, StressDimension::RareLiabilities.axis_tag(), k);
        let u = (f64::from(blk[0]) + 0.5) / 4_294_967_296.0;
        let jitter = (u * 2.0 - 1.0) * 0.0001;
        sample.push(1.0 + jitter);
    }
    let n = sample.len() as f64;
    let mean = sample.iter().sum::<f64>() / n;
    let var = sample
        .iter()
        .map(|x| {
            let d = x - mean;
            d * d
        })
        .sum::<f64>()
        / (n - 1.0);
    let t_stat = n.sqrt() * mean / var.sqrt();

    let indices: [u64; 7] = [1, 2, 5, 10, 20, 223, u64::from(u32::MAX)];
    let mut all_rejected = true;
    let mut lb_at_1 = 0.0_f64;
    for &idx in &indices {
        // alpha_i = 0.05 / (i * (i + 1)) -> 1 / alpha_i = 20 * i * (i + 1)
        let inv_alpha = 20.0_f64 * (idx as f64) * ((idx as f64) + 1.0);
        let h_raw = 1000.0_f64 * (inv_alpha.ln() / (2.0 * 475.0)).sqrt();
        let h_jit = 1000.0002_f64 * (inv_alpha.ln() / (2.0 * 475.0)).sqrt();
        let lb_raw = 1.0 - h_raw;
        let lb_jit = mean - h_jit;
        if idx == 1 {
            lb_at_1 = lb_raw;
        }
        if lb_raw > 0.0 || lb_jit > 0.0 {
            all_rejected = false;
        }
    }

    KaPromoRareExpectation {
        exact_mean,
        all_positive_prob,
        normal_t_stat_exceeds_100: t_stat > 100.0,
        bounded_rejects_all_seven_indices: all_rejected,
        min_bounded_lb_at_index_1: lb_at_1,
    }
}

fn pow_f64(mut base: f64, mut exp: u32) -> f64 {
    let mut acc = 1.0_f64;
    while exp > 0 {
        if exp & 1 == 1 {
            acc *= base;
        }
        base *= base;
        exp >>= 1;
    }
    acc
}

/// Result of independent KA-ADV-MOISTURE verification (§8.4, EC-04).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KaAdvMoistureExpectation {
    pub dry_lo: ExactRat,
    pub dry_hi: ExactRat,
    pub upper_excursion: ExactRat,
    pub buggy_half_width: ExactRat,
    pub understatement_ratio: ExactRat,
    pub squared_lo: ExactRat,
    pub squared_hi: ExactRat,
    pub squared_neg_excursion: ExactRat,
    pub squared_pos_excursion: ExactRat,
    pub affine_half_width: ExactRat,
    pub buggy_affine_half_width: ExactRat,
}

fn wet_to_dry_exact(w: ExactRat) -> ExactRat {
    let one_minus_w = ExactRat::ONE.checked_sub(w).expect("1 - w");
    w.checked_div(one_minus_w).expect("w / (1 - w)")
}

/// Independent exact rational calculation for KA-ADV-MOISTURE (§8.4, EC-04, `r6_P3B_checks.py`).
pub fn ka_adv_moisture_expectation() -> KaAdvMoistureExpectation {
    let w_mid = ExactRat::new(1, 2).expect("1/2");
    let w_h = ExactRat::new(1, 20).expect("1/20");
    let w_lo = w_mid.checked_sub(w_h).expect("9/20");
    let w_hi = w_mid.checked_add(w_h).expect("11/20");

    let dry_lo = wet_to_dry_exact(w_lo);
    let dry_mid = wet_to_dry_exact(w_mid);
    let dry_hi = wet_to_dry_exact(w_hi);
    let upper_excursion = dry_hi.checked_sub(dry_mid).expect("2/9");
    let buggy_half_width = wet_to_dry_exact(w_h);
    let understatement_ratio = upper_excursion
        .checked_div(buggy_half_width)
        .expect("(2/9)/(1/19) = 38/9");

    // Squared table at knots 9, 10, 11 -> 81, 100, 121.
    let squared_lo = ExactRat::int(81);
    let squared_mid = ExactRat::int(100);
    let squared_hi = ExactRat::int(121);
    let squared_neg_excursion = squared_lo.checked_sub(squared_mid).expect("-19");
    let squared_pos_excursion = squared_hi.checked_sub(squared_mid).expect("+21");

    // Affine 2q + 50 at 100 +- 5: true half-width |a|h = 10, buggy T(h) = 2(5) + 50 = 60.
    let a = ExactRat::int(2);
    let b = ExactRat::int(50);
    let h = ExactRat::int(5);
    let affine_half_width = a.checked_mul(h).expect("10");
    let buggy_affine_half_width = a
        .checked_mul(h)
        .expect("10")
        .checked_add(b)
        .expect("60");

    KaAdvMoistureExpectation {
        dry_lo,
        dry_hi,
        upper_excursion,
        buggy_half_width,
        understatement_ratio,
        squared_lo,
        squared_hi,
        squared_neg_excursion,
        squared_pos_excursion,
        affine_half_width,
        buggy_affine_half_width,
    }
}

/// Sign certification outcome for KA-ADV-INTERIOR (§14.4 / §15.4 FS-14A).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignCertOutcome {
    CertifiedPositive,
    RefutedNegativeInterior,
    Indeterminate,
}

/// Result of independent KA-ADV-INTERIOR verification (§15.4, FS-14A).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KaAdvInteriorExpectation {
    pub f_zero: ExactRat,
    pub f_one: ExactRat,
    pub f_half: ExactRat,
    pub endpoint_only_naive: SignCertOutcome,
    pub endpoint_only_repaired: SignCertOutcome,
    pub full_domain_enclosure: SignCertOutcome,
    pub adr_reg03_fail_min: ExactRat,
    pub adr_reg03_pass_lo: ExactRat,
    pub adr_reg03_pass_hi: ExactRat,
}

fn fs14a_foil(x: ExactRat) -> ExactRat {
    let half = ExactRat::new(1, 2).expect("1/2");
    let tenth = ExactRat::new(1, 10).expect("1/10");
    let d = x.checked_sub(half).expect("x - 1/2");
    d.checked_mul(d)
        .expect("d^2")
        .checked_sub(tenth)
        .expect("d^2 - 1/10")
}

/// Independent exact rational calculation for KA-ADV-INTERIOR (§14.4/§15.4 FS-14A).
pub fn ka_adv_interior_expectation() -> KaAdvInteriorExpectation {
    let f_zero = fs14a_foil(ExactRat::ZERO);
    let f_one = fs14a_foil(ExactRat::ONE);
    let f_half = fs14a_foil(ExactRat::new(1, 2).expect("1/2"));

    let endpoint_only_naive = if f_zero > ExactRat::ZERO && f_one > ExactRat::ZERO {
        SignCertOutcome::CertifiedPositive
    } else {
        SignCertOutcome::Indeterminate
    };
    // Repaired endpoint-only check refuses to certify sign without a full-domain proof.
    let endpoint_only_repaired = SignCertOutcome::Indeterminate;
    let full_domain_enclosure = if f_half < ExactRat::ZERO {
        SignCertOutcome::RefutedNegativeInterior
    } else {
        SignCertOutcome::CertifiedPositive
    };

    // Companion §14.4 ADR-REG-03 KATs on [0, 1]^2:
    // 3 - 2u - 2v attains min at (1, 1): 3 - 2 - 2 = -1 (fails).
    let adr_reg03_fail_min = ExactRat::int(3)
        .checked_sub(ExactRat::int(2))
        .expect("1")
        .checked_sub(ExactRat::int(2))
        .expect("-1");
    // 1 + u/2 - v/2 attains hull [1/2, 3/2] on [0, 1]^2 (passes).
    let adr_reg03_pass_lo = ExactRat::ONE
        .checked_sub(ExactRat::new(1, 2).expect("1/2"))
        .expect("1/2");
    let adr_reg03_pass_hi = ExactRat::ONE
        .checked_add(ExactRat::new(1, 2).expect("1/2"))
        .expect("3/2");

    KaAdvInteriorExpectation {
        f_zero,
        f_one,
        f_half,
        endpoint_only_naive,
        endpoint_only_repaired,
        full_domain_enclosure,
        adr_reg03_fail_min,
        adr_reg03_pass_lo,
        adr_reg03_pass_hi,
    }
}

/// Independent logical model for KA-ADV-STALE (§12.3–§12.6, M10) before S1 ledger replay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KaAdvStaleModel {
    pub broken_head_lock_publishers: u32,
    pub fenced_owner_publishers: u32,
    pub stale_contender_fenced: bool,
    pub competing_genesis_winners: u32,
}

/// Candidate-free model matching `planning/repro/r6_P2_checks.py::check_m10`.
pub fn ka_adv_stale_independent_model() -> KaAdvStaleModel {
    // Broken model: locking the head file inode allows a second writer to lock a newly renamed head.
    let mut head_inode = 1u32;
    let writer1_lock_inode = head_inode;
    let mut broken_publishers = 1u32;
    // Writer 1 replaces head atomically -> new inode 2.
    head_inode = 2;
    if head_inode != writer1_lock_inode {
        // Second writer acquires lock on new inode 2 concurrently!
        broken_publishers += 1;
    }

    // Fenced model: stable lockfile inode + (epoch, seq) expected-head fence.
    let stable_lock_inode = 3u32;
    let current_head = (2u64, 1u64);
    let stale_expected = (1u64, 0u64);
    let stale_fenced = stable_lock_inode == 3 && current_head != stale_expected;

    // Competing genesis: only the first writer seeing `None` commits.
    let mut genesis_head: Option<(u64, u64)> = None;
    let mut genesis_winners = 0u32;
    for expected in [None, None] {
        if expected == genesis_head {
            genesis_head = Some((1, 0));
            genesis_winners += 1;
        }
    }

    KaAdvStaleModel {
        broken_head_lock_publishers: broken_publishers,
        fenced_owner_publishers: 1,
        stale_contender_fenced: stale_fenced,
        competing_genesis_winners: genesis_winners,
    }
}
