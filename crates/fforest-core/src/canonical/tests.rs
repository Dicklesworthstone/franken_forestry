use super::{
    MAX_DEPTH, Value, decode, encode, format_f64, from_bytes, hex_bytes, obj, read_hex_bytes,
    require_fields, to_bytes, unit_variant, variant,
};
use std::collections::BTreeSet;

const GOLDEN: &[u8] = include_bytes!("../../tests/fixtures/canonical/p8_golden.json");
const FLOAT_ORACLE: &str = include_str!("../../tests/fixtures/canonical/f64_v8.tsv");

fn text(value: &Value) -> String {
    String::from_utf8(encode(value).unwrap()).unwrap()
}

#[test]
fn golden_137_bytes() {
    assert_eq!(GOLDEN.len(), 137);
    assert_eq!(encode(&decode(GOLDEN).unwrap()).unwrap(), GOLDEN);
    let value = obj([
        ("ä", Value::str("line\n\"q\"\\/\u{1}")),
        ("z", Value::Float(-0.0)),
        ("big", Value::BigInt(i128::MAX)),
        (
            "b",
            Value::Array(vec![
                Value::Float(1e-6),
                Value::Float(1e-7),
                Value::Float(1e20),
                Value::Float(1e21),
            ]),
        ),
        ("a", Value::Int(1)),
    ]);
    assert_eq!(encode(&value).unwrap(), GOLDEN);
}

#[test]
fn raw_utf8_key_order_and_no_unicode_normalization() {
    assert_eq!(
        text(&obj([
            ("ä", Value::Int(1)),
            ("z", Value::Int(2)),
            ("a", Value::Int(3))
        ])),
        "{\"a\":3,\"z\":2,\"ä\":1}"
    );
    assert_eq!(
        text(&obj([("😀", Value::Null), ("｡", Value::Null)])),
        "{\"｡\":null,\"😀\":null}"
    );
    let value = obj([("ä", Value::str("ä")), ("a\u{308}", Value::str("a\u{308}"))]);
    let encoded = encode(&value).unwrap();
    assert_eq!(
        encoded,
        "{\"a\u{308}\":\"a\u{308}\",\"ä\":\"ä\"}".as_bytes()
    );
    assert!(decode(&encoded).unwrap().get("ä").is_some());
    assert!(decode(&encoded).unwrap().get("a\u{308}").is_some());
}

#[test]
fn minimal_control_escapes_and_literal_non_ascii() {
    let s: String = (0..32).map(char::from).collect();
    let expected = r#""\u0000\u0001\u0002\u0003\u0004\u0005\u0006\u0007\b\t\n\u000b\f\r\u000e\u000f\u0010\u0011\u0012\u0013\u0014\u0015\u0016\u0017\u0018\u0019\u001a\u001b\u001c\u001d\u001e\u001f""#;
    assert_eq!(text(&Value::str(&s)), expected);
    assert_eq!(decode(expected.as_bytes()).unwrap(), Value::str(s));
    let literal = "\"/\\\u{7f}ä😀\u{2028}\u{2029}";
    let encoded = encode(&Value::str(literal)).unwrap();
    assert_eq!(decode(&encoded).unwrap().as_str(), Some(literal));
    assert!(!String::from_utf8(encoded).unwrap().contains("\\/"));
}

#[test]
fn duplicates_refuse_at_both_boundaries_without_overwriting() {
    let value = obj([("a", Value::Int(1)), ("a", Value::Int(2))]);
    assert_eq!(value.as_object().unwrap().len(), 2);
    assert_eq!(encode(&value).unwrap_err().code(), 218);
    for bad in [r#"{"a":1,"a":2}"#, r#"{"a":1,"\u0061":2}"#] {
        assert_eq!(decode(bad.as_bytes()).unwrap_err().code(), 218);
    }
}

#[test]
fn reject_noncanonical_or_malformed_json() {
    let cases = [
        "",
        " ",
        " null",
        "null ",
        "null\n",
        "\u{feff}null",
        "{\"b\":1,\"a\":2}",
        "{\"a\": 1}",
        "[1, 2]",
        r#""\/""#,
        r#""\u001F""#,
        r#""\u000A""#,
        r#""\u000a""#,
        r#""\u0020""#,
        r#""\u0061""#,
        r#""\ud800""#,
        r#""\udc00""#,
        r#""\ud83d\ude00""#,
        "\"raw\ncontrol\"",
        r#""\x00""#,
        "\"unfinished",
        "\"\\",
        "\"\\u",
        "\"\\u000",
        "\"\\u0ä\"",
        "NaN",
        "Infinity",
        "-Infinity",
        "1e309",
        "-1e309",
        "01",
        "-01",
        "+1",
        "-0",
        "1.0",
        "1E5",
        "1e05",
        "1e+05",
        "1e-07",
        "0.0000001",
        "1e20",
        "1000000000000000000000",
        "1e-9999",
        "[-]",
        "[1,]",
        "{\"a\":1,}",
        "{\"a\"1}",
        "{\"a\":}",
        "nulltrue",
        "[.1]",
        "[1.]",
        "[1e]",
        "[1e+]",
        "[true false]",
        "[",
        "{",
    ];
    for bad in cases {
        let error = decode(bad.as_bytes()).expect_err(bad);
        assert_eq!(error.code(), 218, "{bad}");
        assert_eq!(error.exit_code(), 8, "{bad}");
    }
    for bad in [
        vec![0xff],
        vec![b'"', 0xc0, 0x80, b'"'],
        vec![b'"', 0xed, 0xa0, 0x80, b'"'],
    ] {
        assert!(decode(&bad).is_err());
    }
}

#[test]
fn native_integers_are_exact_and_big_integers_are_quoted() {
    for value in [
        i64::MIN as i128,
        -1,
        0,
        9007199254740993,
        i64::MAX as i128,
        u64::MAX as i128,
    ] {
        let encoded = encode(&Value::Int(value)).unwrap();
        assert_eq!(decode(&encoded).unwrap().as_int(), Some(value));
    }
    assert!(encode(&Value::Int(i128::MIN)).is_err());
    assert!(encode(&Value::Int(i128::MAX)).is_err());
    for value in [i128::MIN, -1, 0, i128::MAX] {
        assert_eq!(to_bytes(&value).unwrap(), format!("\"{value}\"").as_bytes());
        assert_eq!(
            from_bytes::<i128>(&to_bytes(&value).unwrap()).unwrap(),
            value
        );
    }
    for value in [0_u128, u128::MAX] {
        assert_eq!(
            from_bytes::<u128>(&to_bytes(&value).unwrap()).unwrap(),
            value
        );
    }
    for bad in [
        r#""+1""#,
        r#""01""#,
        r#""-0""#,
        r#"" 1""#,
        "1",
        "null",
        r#""1.0""#,
        r#""170141183460469231731687303715884105728""#,
    ] {
        assert!(from_bytes::<i128>(bad.as_bytes()).is_err(), "{bad}");
    }
    assert!(from_bytes::<u128>(br#""-1""#).is_err());
    assert!(from_bytes::<u64>(b"18446744073709551616").is_err());
    assert!(from_bytes::<i64>(b"9223372036854775808").is_err());
    assert!(from_bytes::<f64>(b"9007199254740993").is_err());
    assert_eq!(
        from_bytes::<f64>(b"9007199254740992").unwrap(),
        9007199254740992.0
    );
}

#[test]
fn nonfinite_numbers_refuse_and_negative_zero_is_zero() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(format_f64(value).unwrap_err().code(), 218);
        assert_eq!(encode(&Value::Float(value)).unwrap_err().code(), 218);
    }
    assert_eq!(format_f64(-0.0).unwrap(), "0");
    assert_eq!(format_f64(0.0).unwrap(), "0");
}

#[test]
fn rfc8785_appendix_b_vectors() {
    // https://www.rfc-editor.org/rfc/rfc8785#appendix-B
    for (bits, expected) in [
        (0x0000000000000000, "0"),
        (0x8000000000000000, "0"),
        (0x0000000000000001, "5e-324"),
        (0x8000000000000001, "-5e-324"),
        (0x7fefffffffffffff, "1.7976931348623157e+308"),
        (0xffefffffffffffff, "-1.7976931348623157e+308"),
        (0x4340000000000000, "9007199254740992"),
        (0xc340000000000000, "-9007199254740992"),
        (0x4430000000000000, "295147905179352830000"),
        (0x44b52d02c7e14af5, "9.999999999999997e+22"),
        (0x44b52d02c7e14af6, "1e+23"),
        (0x44b52d02c7e14af7, "1.0000000000000001e+23"),
        (0x444b1ae4d6e2ef4e, "999999999999999700000"),
        (0x444b1ae4d6e2ef4f, "999999999999999900000"),
        (0x444b1ae4d6e2ef50, "1e+21"),
        (0x3eb0c6f7a0b5ed8c, "9.999999999999997e-7"),
        (0x3eb0c6f7a0b5ed8d, "0.000001"),
        (0x41b3de4355555553, "333333333.3333332"),
        (0x41b3de4355555554, "333333333.33333325"),
        (0x41b3de4355555555, "333333333.3333333"),
        (0x41b3de4355555556, "333333333.3333334"),
        (0x41b3de4355555557, "333333333.33333343"),
        (0xbecbf647612f3696, "-0.0000033333333333333333"),
        (0x43143ff3c1cb0959, "1424953923781206.2"),
    ] {
        assert_eq!(
            format_f64(f64::from_bits(bits)).unwrap(),
            expected,
            "{bits:016x}"
        );
        assert_eq!(
            format_f64(-f64::from_bits(bits)).unwrap(),
            if expected == "0" {
                "0".to_owned()
            } else if let Some(s) = expected.strip_prefix('-') {
                s.to_owned()
            } else {
                format!("-{expected}")
            },
            "{bits:016x} negative"
        );
    }
}

#[test]
fn seeded_v8_oracle_vectors() {
    let mut count = 0;
    for line in FLOAT_ORACLE.lines().filter(|line| !line.starts_with('#')) {
        let (bits, expected) = line.split_once('\t').unwrap();
        let bits = u64::from_str_radix(bits, 16).unwrap();
        assert_eq!(
            format_f64(f64::from_bits(bits)).unwrap(),
            expected,
            "{bits:016x}"
        );
        count += 1;
    }
    assert_eq!(count, 4096);
}

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e3779b97f4a7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

#[test]
fn ten_thousand_random_floats_round_trip_exactly() {
    let mut state = 0x50485f505f385f31;
    for _ in 0..10_000 {
        let bits = splitmix64(&mut state);
        let value = f64::from_bits(bits);
        if !value.is_finite() {
            continue;
        }
        let encoded = format_f64(value).unwrap();
        let parsed: f64 = encoded.parse().unwrap();
        assert_eq!(
            parsed.to_bits(),
            if value == 0.0 { 0 } else { bits },
            "{encoded}"
        );
        assert_eq!(format_f64(parsed).unwrap(), encoded);
    }
}

#[test]
fn binary_exponent_boundaries_and_subnormals() {
    for exponent in 0..2047_u64 {
        let center = exponent << 52;
        for bits in [center.saturating_sub(1), center, center + 1] {
            let value = f64::from_bits(bits);
            let encoded = format_f64(value).unwrap();
            assert_eq!(
                encoded.parse::<f64>().unwrap().to_bits(),
                bits,
                "{bits:016x}"
            );
        }
    }
}

#[test]
fn dto_forms_and_strict_fields() {
    assert_eq!(
        text(&variant(
            "Closed",
            variant(
                "Normal",
                obj([("sd", Value::Int(2)), ("mu", Value::Int(10))])
            )
        )),
        r#"{"Closed":{"Normal":{"mu":10,"sd":2}}}"#
    );
    assert_eq!(
        text(&variant("Interval", obj([("level", Value::str("4/5"))]))),
        r#"{"Interval":{"level":"4/5"}}"#
    );
    assert_eq!(text(&unit_variant("LogDiagnostic")), r#""LogDiagnostic""#);
    assert_eq!(
        text(&obj([("lo", Value::Int(10)), ("hi", Value::Int(20))])),
        r#"{"hi":20,"lo":10}"#
    );
    assert_eq!(to_bytes(&Option::<u64>::None).unwrap(), b"null");
    assert_eq!(text(&variant("Us", hex_bytes(b"TX"))), r#"{"Us":"5458"}"#);
    assert_eq!(
        to_bytes(&BTreeSet::from([3_i64, -2, 1])).unwrap(),
        b"[-2,1,3]"
    );
    assert!(from_bytes::<BTreeSet<i64>>(b"[1,-2,3]").is_err());
    assert!(from_bytes::<BTreeSet<i64>>(b"[1,1]").is_err());
    assert!(require_fields(&obj([("a", Value::Null), ("a", Value::Null)]), &["a", "b"]).is_err());
    assert!(require_fields(&obj([("x", Value::Null)]), &["a"]).is_err());
    assert!(require_fields(&Value::Null, &[]).is_err());
    assert!(require_fields(&obj([("a", Value::Null)]), &["a"]).is_ok());
}

#[test]
fn byte_hex_forms_are_lowercase_only() {
    let bytes: Vec<_> = (0..=255).collect();
    assert_eq!(read_hex_bytes(&hex_bytes(&bytes)).unwrap(), bytes);
    for bad in ["00AA", "abC0", "a", "0x00", "é", "gg"] {
        assert!(read_hex_bytes(&Value::str(bad)).is_err());
    }
    assert!(read_hex_bytes(&Value::Int(0)).is_err());
}

#[test]
fn bounded_nesting_is_symmetric_and_refuses_before_stack_exhaustion() {
    let max = format!("{}0{}", "[".repeat(MAX_DEPTH), "]".repeat(MAX_DEPTH));
    assert_eq!(
        encode(&decode(max.as_bytes()).unwrap()).unwrap(),
        max.as_bytes()
    );
    let excessive = format!(
        "{}0{}",
        "[".repeat(MAX_DEPTH + 1),
        "]".repeat(MAX_DEPTH + 1)
    );
    assert!(decode(excessive.as_bytes()).is_err());
    let mut value = Value::Int(0);
    for _ in 0..=MAX_DEPTH {
        value = Value::Array(vec![value]);
    }
    assert!(encode(&value).is_err());
}

fn tree(state: &mut u64, depth: usize) -> Value {
    let n = splitmix64(state);
    match if depth == 0 { n % 6 } else { n % 8 } {
        0 => Value::Null,
        1 => Value::Bool(n & 8 != 0),
        2 => Value::Int((n as i64) as i128),
        3 => Value::str(format!("s{}\nä\"\\\u{1}", n % 99)),
        4 => Value::BigInt(n as i128 * 1_000_000_000_000_000_000_i128),
        5 => Value::Float(f64::from_bits(n & 0x7fefffffffffffff)),
        6 => Value::Array((0..n % 4).map(|_| tree(state, depth - 1)).collect()),
        _ => obj([("z", tree(state, depth - 1)), ("a", tree(state, depth - 1))]),
    }
}

#[test]
fn random_value_trees_have_idempotent_canonical_bytes() {
    let mut state = 0x50485f50385f5452;
    for _ in 0..300 {
        let value = tree(&mut state, 4);
        let once = encode(&value).unwrap();
        let twice = encode(&decode(&once).unwrap()).unwrap();
        assert_eq!(once, twice);
    }
}

#[test]
fn canonical_mutations_never_silently_rewrite_to_original() {
    for fixture in [
        GOLDEN,
        br#"{"a":[null,true,false,-2],"b":"test"}"#.as_slice(),
    ] {
        let original = decode(fixture).unwrap();
        for at in 0..fixture.len() {
            for replacement in [b' ', b'\n', b'0', b'1', b'/', b'\\', b'"', b'{', 0xff] {
                if replacement == fixture[at] {
                    continue;
                }
                let mut mutated = fixture.to_vec();
                mutated[at] = replacement;
                if let Ok(other) = decode(&mutated) {
                    assert_ne!(other, original, "mutation at {at}");
                    assert_eq!(encode(&other).unwrap(), mutated);
                }
            }
        }
    }
}

#[test]
fn future_format_shapes_round_trip_without_sibling_types() {
    // Shape drive vectors only; actual schema DTOs remain their owners' work.
    let hex = "ab".repeat(32);
    let shapes = [
        obj([
            ("gate", Value::str("GATE-UNIT-01")),
            ("inputs", Value::Array(vec![Value::str(&hex)])),
            ("met", Value::Bool(true)),
        ]),
        obj([
            ("verb", Value::str("units list")),
            ("version", Value::Int(1)),
            ("world", Value::str("Sim")),
        ]),
        obj([
            (
                "nodes",
                Value::Array(vec![obj([
                    ("id", Value::str("analog-1")),
                    ("jurisdiction", variant("Us", hex_bytes(b"TX"))),
                ])]),
            ),
            ("version", Value::Int(1)),
        ]),
        obj([
            ("amount", Value::BigInt(i128::MAX)),
            ("basis", Value::str(&hex)),
            ("unit", Value::str("USD")),
        ]),
        obj([
            ("forecast", Value::str(&hex)),
            ("resolution", Value::Null),
            ("status", Value::str("missing")),
        ]),
    ];
    for value in shapes {
        let bytes = encode(&value).unwrap();
        assert_eq!(encode(&decode(&bytes).unwrap()).unwrap(), bytes);
    }
}

#[test]
fn typed_float_decode_never_changes_committed_number_bytes() {
    for input in [
        b"18446744073709551615".as_slice(), // u64::MAX would round to 2^64.
        b"9223372036854775807",             // i64::MAX would round to 2^63.
        b"-9223372036854775808",            // Exact f64, but different ES2015 spelling.
        b"9007199254740993",                // First positive integer above exact binary64 range.
    ] {
        assert!(decode(input).unwrap().as_int().is_some());
        let error = from_bytes::<f64>(input).unwrap_err();
        assert_eq!(error.code(), 218);
        assert_eq!(error.message, "non-canonical representation for this DTO");
    }
    for input in [
        b"1".as_slice(),
        b"9007199254740992",
        b"18446744073709552000", // Canonical binary64 spelling of 2^64.
        b"100000000000000000000",
    ] {
        let typed = from_bytes::<f64>(input).unwrap();
        assert_eq!(to_bytes(&typed).unwrap(), input);
    }
}

#[test]
fn bigint_value_variants_always_quote_and_normalize_to_strings() {
    for value in [i128::MIN, -1, 0, i128::MAX] {
        let bytes = to_bytes(&Value::BigInt(value)).unwrap();
        assert_eq!(bytes, format!("\"{value}\"").as_bytes());
        assert_eq!(decode(&bytes).unwrap(), Value::Str(value.to_string()));
        assert_eq!(from_bytes::<i128>(&bytes).unwrap(), value);
    }
    for value in [0, 1, u128::MAX] {
        let bytes = to_bytes(&Value::BigUInt(value)).unwrap();
        assert_eq!(bytes, format!("\"{value}\"").as_bytes());
        assert_eq!(decode(&bytes).unwrap(), Value::Str(value.to_string()));
        assert_eq!(from_bytes::<u128>(&bytes).unwrap(), value);
    }
}

#[test]
fn golden_sha256_uses_core_sha256() {
    let digest = crate::sha256::sha256(GOLDEN);
    assert_eq!(
        digest.to_hex(),
        "920109c9f96a160cf4866ee3d446e1ef5f03d856323067474fba24241210bb83"
    );
}

#[test]
fn footprint_ref_p8_goldens() {
    use crate::ids::{Digest32, FootprintGranularity, FootprintRef, LandbaseId};
    let lb = LandbaseId(Digest32([0x11; 32]));
    let atoms = Digest32([0x22; 32]);
    let faces = Digest32([0x33; 32]);
    let exact = FootprintRef {
        landbase: lb,
        atoms,
        granularity: FootprintGranularity::ExactFaces { faces },
    };
    let exact_bytes = to_bytes(&exact).unwrap();
    let want_exact = format!(
        "{{\"atoms\":\"{}\",\"granularity\":{{\"ExactFaces\":{{\"faces\":\"{}\"}}}},\"landbase\":\"{}\"}}",
        atoms.to_hex(),
        faces.to_hex(),
        lb.0.to_hex()
    );
    assert_eq!(exact_bytes, want_exact.as_bytes());
    assert_eq!(from_bytes::<FootprintRef>(&exact_bytes).unwrap(), exact);

    let env = FootprintRef {
        landbase: lb,
        atoms,
        granularity: FootprintGranularity::ConservativeEnvelope {
            faces,
            area_slack_cm2: 4200,
        },
    };
    let env_bytes = to_bytes(&env).unwrap();
    let want_env = format!(
        "{{\"atoms\":\"{}\",\"granularity\":{{\"ConservativeEnvelope\":{{\"area_slack_cm2\":4200,\"faces\":\"{}\"}}}},\"landbase\":\"{}\"}}",
        atoms.to_hex(),
        faces.to_hex(),
        lb.0.to_hex()
    );
    assert_eq!(env_bytes, want_env.as_bytes());
    assert_eq!(from_bytes::<FootprintRef>(&env_bytes).unwrap(), env);

    // Uppercase hex digest refuses 218.
    let bad_upper = want_exact.replacen("11", "AA", 1);
    assert_eq!(
        from_bytes::<FootprintRef>(bad_upper.as_bytes())
            .unwrap_err()
            .code(),
        218
    );
}

#[test]
fn principal_id_golden() {
    use crate::ids::{
        BaselineId, Digest32, InstitutionId, ModelId, PersonId, Principal, PrincipalId, RoleId,
        SemVer, SeriesId, SessionId,
    };
    let cases = [
        Principal::Model {
            id: ModelId::new("fvs-sn").unwrap(),
            version: SemVer {
                major: 1,
                minor: 2,
                patch: 3,
            },
        },
        Principal::Agent {
            program: "codex".into(),
            model: "gpt-5".into(),
            version: "2026.11".into(),
            session: SessionId::new("sess-1").unwrap(),
        },
        Principal::Human {
            person: PersonId::new("alice").unwrap(),
            role: RoleId::new("forester").unwrap(),
        },
        Principal::Reference {
            institution: InstitutionId::new("usfs").unwrap(),
            series: SeriesId::new("gtr-282").unwrap(),
        },
        Principal::Baseline {
            id: BaselineId::new("b0").unwrap(),
        },
    ];
    let mut ids = BTreeSet::new();
    for p in &cases {
        let bytes = to_bytes(p).unwrap();
        let pid = PrincipalId::of(p).unwrap();
        assert_eq!(pid.0, Digest32::derive("PrincipalId", &bytes));
        assert!(ids.insert(pid));
    }
    let mutated = Principal::Model {
        id: ModelId::new("fvs-sn").unwrap(),
        version: SemVer {
            major: 1,
            minor: 2,
            patch: 4,
        },
    };
    assert_ne!(PrincipalId::of(&mutated).unwrap(), PrincipalId::of(&cases[0]).unwrap());
}
