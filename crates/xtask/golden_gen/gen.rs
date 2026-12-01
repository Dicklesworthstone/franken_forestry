//! Origin-side golden generator for the §31.7 lifts L-01 (fs-blake3), L-02 (fs-math det, dd, eft, payne) and L-03
//! (fs-rand philox), B3D-WP-14-04 and B3D-WP-14-60. std only; not a workspace member. `run.sh` builds it with rustc
//! against the origin crates compiled from a `git archive` export of the FF-SIM-00 pin, on the pin's own
//! rust-toolchain channel, and it writes the lift's `origin.json` (canonical P-8 JSON) to stdout.
//!
//! usage: gen <L-01|L-02|L-03> <inputs.json>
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

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [lift, inputs] = args.as_slice() else {
        fail("usage: gen <L-01|L-02|L-03> <inputs.json>")
    };
    let text = std::fs::read_to_string(inputs).unwrap_or_else(|e| fail(&format!("{inputs}: {e}")));
    let out = match lift.as_str() {
        "L-01" => l01(&text),
        "L-02" => l02(&text),
        "L-03" => l03(&text),
        other => fail(&format!("no generator for {other}")),
    };
    std::io::stdout()
        .write_all(out.as_bytes())
        .unwrap_or_else(|e| fail(&format!("stdout: {e}")));
}
