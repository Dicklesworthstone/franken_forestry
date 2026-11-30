use super::{Value, decode, encode, format_f64, parse_lenient};

fn golden_value() -> Value {
    Value::object([
        ("a", Value::Int(1)),
        (
            "b",
            Value::Array(vec![
                Value::Float(1e-6),
                Value::Float(1e-7),
                Value::Float(1e20),
                Value::Float(1e21),
            ]),
        ),
        ("big", Value::str(i128::MAX.to_string())),
        ("z", Value::Float(-0.0)),
        ("ä", Value::str("line\n\"q\"\\/\u{1}")),
    ])
}

const GOLDEN: &str = r#"{"a":1,"b":[0.000001,1e-7,100000000000000000000,1e+21],"big":"170141183460469231731687303715884105727","z":0,"ä":"line\n\"q\"\\/\u0001"}"#;

#[test]
fn p8_golden_137_bytes() {
    let bytes = encode(&golden_value()).unwrap();
    assert_eq!(std::str::from_utf8(&bytes).unwrap(), GOLDEN);
    assert_eq!(bytes.len(), 137);
    assert_eq!(
        crate::sha256::hex(&bytes),
        "920109c9f96a160cf4866ee3d446e1ef5f03d856323067474fba24241210bb83"
    );
    // The golden decodes and re-encodes to itself (`-0.0` and `1e20` come back as the integer forms they print as).
    assert_eq!(encode(&decode(GOLDEN.as_bytes()).unwrap()).unwrap(), bytes);
}

#[test]
fn p8_rejects_noncanonical_218() {
    for bad in [
        "{\"a\": 1}",           // insignificant whitespace
        "{\"a\":1}\n",          // trailing newline
        "\u{feff}{\"a\":1}",    // BOM
        "{\"b\":1,\"a\":2}",    // unsorted keys
        "{\"a\":1,\"a\":2}",    // duplicate key
        "\"\\/\"",              // needless escape of `/`
        "\"\\u00e4\"",          // escaped printable character
        "\"\\u001F\"",          // uppercase hex
        "1.0",                  // integral float with a fraction
        "1E5",                  // uppercase exponent
        "1e5",                  // fixed-range number in exponent form
        "-0",                   // negative zero
        "01",                   // leading zero
        "1e-07",                // leading exponent zero
        "18446744073709551616", // integer above u64::MAX does not round-trip
        "\"\\ud800\"",          // unpaired surrogate
        "\"a\u{1}\"",           // raw control character
    ] {
        let err = decode(bad.as_bytes()).expect_err(bad);
        assert!(
            err.to_string()
                .starts_with("FFOREST-REF-218 DigestMismatch"),
            "{bad}: {err}"
        );
    }
    // NFC and NFD spellings stay distinct (no normalization).
    let nfc = decode("\"\u{e4}\"".as_bytes()).unwrap();
    let nfd = decode("\"a\u{308}\"".as_bytes()).unwrap();
    assert_ne!(nfc, nfd);
}

#[test]
fn p8_minus_zero() {
    assert_eq!(encode(&Value::Float(-0.0)).unwrap(), b"0");
    assert_eq!(encode(&Value::Float(0.0)).unwrap(), b"0");
    assert!(encode(&Value::Float(f64::NAN)).is_err());
    assert!(encode(&Value::Float(f64::INFINITY)).is_err());
    assert!(encode(&Value::Float(f64::NEG_INFINITY)).is_err());
}

#[test]
fn p8_i128_quoted() {
    // Native integers print bare; anything wider must travel as a quoted decimal string.
    assert_eq!(
        encode(&Value::Int(i128::from(u64::MAX))).unwrap(),
        b"18446744073709551615"
    );
    assert_eq!(
        encode(&Value::Int(i128::from(i64::MIN))).unwrap(),
        b"-9223372036854775808"
    );
    assert!(encode(&Value::Int(i128::from(u64::MAX) + 1)).is_err());
    assert!(encode(&Value::Int(i128::MAX)).is_err());
    let quoted = encode(&Value::str(i128::MAX.to_string())).unwrap();
    assert_eq!(quoted, b"\"170141183460469231731687303715884105727\"");
}

#[test]
fn es2015_number_forms() {
    for (x, want) in [
        (1.0, "1"),
        (-1.5, "-1.5"),
        (0.1, "0.1"),
        (123.456, "123.456"),
        (1e-6, "0.000001"),
        (1.5e-6, "0.0000015"),
        (1e-7, "1e-7"),
        (1.25e-7, "1.25e-7"),
        (1e20, "100000000000000000000"),
        (1e21, "1e+21"),
        (1.5e300, "1.5e+300"),
        (5e-324, "5e-324"),
        (f64::MAX, "1.7976931348623157e+308"),
        (9007199254740993.0, "9007199254740992"),
    ] {
        assert_eq!(format_f64(x).unwrap(), want, "{x:e}");
    }
}

#[test]
fn lenient_parse_reads_tool_json() {
    let v =
        parse_lenient(b" { \"packages\" : [ {\"name\": \"xtask\", \"x\": 1.0e0} ] }\n").unwrap();
    let pkg = &v.get("packages").unwrap().as_array().unwrap()[0];
    assert_eq!(pkg.get("name").and_then(Value::as_str), Some("xtask"));
    assert!(parse_lenient(b"{\"a\":1,\"a\":1}").is_err());
    assert_eq!(
        parse_lenient(b"\"\\ud83d\\ude00\"").unwrap(),
        Value::str("\u{1F600}")
    );
}

#[test]
fn round_trip_property() {
    // A deterministic sweep of mixed values: encode then decode reproduces the bytes.
    let mut state: u64 = 0x00FF_0007;
    let mut next = move || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    for _ in 0..2000 {
        let r = next();
        let s: String = (0..(r % 7))
            .map(|_| char::from_u32(((next() >> 8) % 0x2FF) as u32).unwrap_or('x'))
            .collect();
        let v = Value::object([
            (
                "f",
                Value::Float(f64::from_bits(next()).clamp(-1e300, 1e300)),
            ),
            ("i", Value::Int(i128::from(next() as i64))),
            ("s", Value::Str(s.clone())),
            (
                s.as_str(),
                Value::Array(vec![Value::Bool(r % 2 == 0), Value::Null]),
            ),
        ]);
        let Ok(bytes) = encode(&v) else { continue };
        assert_eq!(encode(&decode(&bytes).unwrap()).unwrap(), bytes);
    }
}

#[test]
fn es2015_midpoint_uses_even_decimal_significand() {
    let value = f64::from_bits(0x43143ff3c1cb0959);
    assert_eq!(format_f64(value).unwrap(), "1424953923781206.2");
    assert_eq!(format_f64(-value).unwrap(), "-1424953923781206.2");
    assert_eq!(encode(&Value::Float(value)).unwrap(), b"1424953923781206.2");
    // Both decimals parse to the same binary64; only the canonical one is legal.
    assert!(decode(b"1424953923781206.3").is_err());
    assert!(decode(b"1424953923781206.2").is_ok());
}

#[test]
fn p8_float_engine_matches_core_bytes_and_v8_oracle() {
    assert_eq!(
        include_bytes!("float.rs").as_slice(),
        include_bytes!("../../../fforest-core/src/canonical/float.rs").as_slice(),
    );
    let oracle = include_str!("../../../fforest-core/tests/fixtures/canonical/f64_v8.tsv");
    let mut count = 0;
    for row in oracle.lines().filter(|row| !row.starts_with('#')) {
        let (bits, expected) = row.split_once('\t').unwrap();
        let value = f64::from_bits(u64::from_str_radix(bits, 16).unwrap());
        assert_eq!(format_f64(value).unwrap(), expected, "{bits}");
        count += 1;
    }
    assert_eq!(count, 4096);
}
