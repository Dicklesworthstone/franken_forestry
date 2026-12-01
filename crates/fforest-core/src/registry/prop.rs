//! Property tests for the §30.6 registry reader (BD-028): round-trip, idempotence, metamorphic refusal and
//! two-reader agreement over 10⁴ generated documents. The generator is std only (SplitMix64) and the seed is
//! recorded below. This file is byte-identical in both readers, so each regenerates the same documents from the
//! same seed with its own copy of the generator.

use super::*;

/// The recorded seed for every property in this file.
const SEED: u64 = 0x0028_F0E5_7EED_0527;
const CASES: usize = 10_000;
/// FNV-1a 64 over the canonical bytes of the `CASES` documents generated from `SEED`. Both readers assert this one
/// value, so a pass in each shows they emit byte-identical canonical output for the same 10⁴ documents.
/// The ties-to-even correction changes one of 39,314 floats in this corpus: bits 0x431f6e39913c0695
/// are exactly 2211729451712933.25 and canonically spell 2211729451712933.2 (formerly .3). The old
/// writer reproduces 0x9B7A_1EB4_45AC_11FD; independently replacing its sole occurrence with V8's
/// JSON.stringify result and recomputing FNV-1a gives this corrected digest.
const AGREEMENT_DIGEST: u64 = 0xE64A_10A4_F13E_0F92;

struct Rng(u64);

impl Rng {
    /// SplitMix64.
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len() as u64) as usize]
    }
}

const CHARS: &[char] = &[
    'a', 'z', 'Q', '0', ' ', '"', '\\', '\'', '/', '#', '=', '[', ']', '{', '\t', '\n', '\r',
    '\u{8}', '\u{c}', '\u{0}', '\u{1f}', '\u{7f}', 'ä', '§', '€', '🌲',
];

fn gen_doc(rng: &mut Rng) -> Document {
    Document {
        root: gen_table(rng, 0, false),
    }
}

/// A table as `parse` builds it: own keys contiguous; a regular (`[header]`) table may have subtables before them.
fn gen_table(rng: &mut Rng, depth: u32, regular: bool) -> Table {
    let mut entries = Vec::new();
    let mut n = 0;
    if regular && rng.chance(30) {
        push_subtables(rng, depth, &mut entries, &mut n);
    }
    for _ in 0..rng.below(5) {
        n += 1;
        let key = if rng.chance(20) {
            format!("d{n}.k{}", rng.below(3))
        } else {
            format!("k{n}")
        };
        entries.push((key, gen_value(rng, 0)));
    }
    push_subtables(rng, depth, &mut entries, &mut n);
    Table { entries }
}

fn push_subtables(rng: &mut Rng, depth: u32, entries: &mut Vec<(String, Value)>, n: &mut u64) {
    if depth >= 3 {
        return;
    }
    for _ in 0..rng.below(3) {
        *n += 1;
        if rng.chance(50) {
            entries.push((
                format!("t{}", *n),
                Value::Table(gen_table(rng, depth + 1, true)),
            ));
        } else {
            let len = 1 + rng.below(3);
            let items = (0..len)
                .map(|_| Value::Table(gen_table(rng, depth + 1, false)))
                .collect();
            entries.push((format!("a{}", *n), Value::Array(items)));
        }
    }
}

fn gen_value(rng: &mut Rng, depth: u32) -> Value {
    match rng.below(if depth < 2 { 6 } else { 5 }) {
        0 => Value::Str((0..rng.below(8)).map(|_| *rng.pick(CHARS)).collect()),
        1 => Value::Int(match rng.below(4) {
            0 => rng.below(10) as i64,
            1 => -(rng.below(1000) as i64),
            2 => rng.next() as i64,
            _ => *rng.pick(&[i64::MIN, i64::MAX, 0, -1]),
        }),
        2 => Value::Float(gen_float(rng)),
        3 => Value::Bool(rng.chance(50)),
        4 => Value::Str(format!(
            "20{:02}-{:02}-{:02}",
            rng.below(100),
            1 + rng.below(12),
            1 + rng.below(28)
        )),
        _ => Value::Array(
            (0..rng.below(4))
                .map(|_| gen_value(rng, depth + 1))
                .collect(),
        ),
    }
}

fn gen_float(rng: &mut Rng) -> f64 {
    match rng.below(4) {
        0 => loop {
            let f = f64::from_bits(rng.next());
            if f.is_finite() {
                break f;
            }
        },
        1 => (rng.below(2000) as f64 - 1000.0) / 8.0,
        2 => 10f64.powi(rng.below(60) as i32 - 30),
        _ => *rng.pick(&[
            0.0,
            1e21,
            1e20,
            1e-7,
            0.000001,
            5e-324,
            f64::MAX,
            f64::MIN_POSITIVE,
            -2.5,
        ]),
    }
}

fn shown(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn prop_round_trip() {
    let mut rng = Rng(SEED);
    for case in 0..CASES {
        let doc = gen_doc(&mut rng);
        let bytes = to_canonical(&doc);
        let back =
            parse("prop", &bytes).unwrap_or_else(|v| panic!("case {case}: {v}\n{}", shown(&bytes)));
        assert_eq!(back, doc, "case {case}:\n{}", shown(&bytes));
    }
}

#[test]
fn prop_canonical_idempotent() {
    let mut rng = Rng(SEED);
    for case in 0..CASES {
        let once = to_canonical(&gen_doc(&mut rng));
        let doc = parse("prop", &once).unwrap_or_else(|v| panic!("case {case}: {v}"));
        assert_eq!(to_canonical(&doc), once, "case {case}");
    }
}

/// Excluded constructs, each as one whole `key = value` line with a key the generator never uses.
fn plants() -> Vec<(&'static str, Construct)> {
    vec![
        ("zz = { a = 1 }", Construct::InlineTable),
        ("zz = \"\"\"x\"\"\"", Construct::MultilineString),
        ("zz = '''x'''", Construct::MultilineString),
        ("zz = 1979-05-27", Construct::DateLiteral),
        ("zz = 07:32:00", Construct::DateLiteral),
        ("zz = 1979-05-27T07:32:00Z", Construct::DateLiteral),
        ("zz = inf", Construct::Inf),
        ("zz = +inf", Construct::Inf),
        ("zz = -inf", Construct::Inf),
        ("zz = nan", Construct::Nan),
        ("zz = -nan", Construct::Nan),
        ("\"zz\" = 1", Construct::QuotedKey),
        ("zz = 1_000", Construct::DigitSeparator),
        ("zz = 0xff", Construct::NonDecimalInteger),
        ("zz = 0o17", Construct::NonDecimalInteger),
        ("zz = 0b11", Construct::NonDecimalInteger),
        ("zz = +1", Construct::LeadingPlus),
        ("zz = +1.5", Construct::LeadingPlus),
    ]
}

#[test]
fn prop_metamorphic_excluded_construct_refuses_at_inserted_line() {
    let plants = plants();
    let mut rng = Rng(SEED);
    let mut duplicates = 0;
    for case in 0..CASES {
        let text = shown(&to_canonical(&gen_doc(&mut rng)));
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(
            parse("prop", text.as_bytes()).map(|_| ()),
            Ok(()),
            "case {case}: the base document is valid"
        );

        let (bad, construct) = rng.pick(&plants);
        let at = rng.below(lines.len() as u64 + 1) as usize;
        let mut mutated = lines.clone();
        mutated.insert(at, *bad);
        let v = parse("prop", (mutated.join("\n") + "\n").as_bytes())
            .expect_err("an excluded construct refuses");
        assert_eq!(
            (v.code, v.line, &v.construct),
            (527, at as u32 + 1, construct),
            "case {case}: {bad}"
        );

        // A repeated key line refuses as DuplicateKey at the repeat.
        let keys: Vec<usize> = (0..lines.len())
            .filter(|&i| !lines[i].starts_with('['))
            .collect();
        if !keys.is_empty() {
            let j = *rng.pick(&keys);
            let mut repeated = lines.clone();
            repeated.insert(j + 1, lines[j]);
            let v = parse("prop", (repeated.join("\n") + "\n").as_bytes())
                .expect_err("a repeated key refuses");
            assert_eq!(
                (v.line, &v.construct),
                (j as u32 + 2, &Construct::DuplicateKey),
                "case {case}"
            );
            duplicates += 1;
        }
    }
    assert!(
        duplicates > CASES / 2,
        "the duplicate-key arm ran in only {duplicates} cases"
    );
}

fn fnv1a(hash: &mut u64, bytes: &[u8]) {
    for b in bytes {
        *hash ^= u64::from(*b);
        *hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
    }
}

#[test]
fn corpus_shortest_decimal_tie_uses_even_significand() {
    // This exact binary value exposed the old writer's tie rounding in the agreement corpus.
    // Node/V8 JSON.stringify independently selects the even last digit for both signs.
    let value = f64::from_bits(0x431f_6e39_913c_0695);
    for (value, expected) in [
        (value, "value = 2211729451712933.2\n"),
        (-value, "value = -2211729451712933.2\n"),
    ] {
        let doc = Document {
            root: Table {
                entries: vec![("value".to_owned(), Value::Float(value))],
            },
        };
        let bytes = to_canonical(&doc);
        assert_eq!(bytes, expected.as_bytes());
        assert_eq!(parse("tie", &bytes).unwrap(), doc);
    }
}

#[test]
fn prop_two_reader_agreement_digest() {
    let mut rng = Rng(SEED);
    let mut hash = 0xCBF2_9CE4_8422_2325;
    for _ in 0..CASES {
        fnv1a(&mut hash, &to_canonical(&gen_doc(&mut rng)));
        fnv1a(&mut hash, &[0xFF]); // a document separator: 0xFF never occurs in UTF-8
    }
    assert_eq!(
        hash, AGREEMENT_DIGEST,
        "digest {hash:#018x} over {CASES} documents from seed {SEED:#x}"
    );
}
