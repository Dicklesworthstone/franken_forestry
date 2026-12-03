//! Direct public-API BD-035 probe. Requests use stdin; registries are fixtures.
use fforest_core::canonical::{self, Canonical, Error, Value, obj, require_fields};
use fforest_core::refusal::{REF_110, Refusal};
use fforest_core::units::{
    BoardFeetError, DimensionBasis, Doyle, ExactQty, LogScaleBoardFeet, LumberBoardFeet, QtyValue,
    UnitRegistry,
};
use std::io::{self, Read, Write};

fn registry() -> UnitRegistry {
    UnitRegistry::parse(
        concat!(
            include_str!("../../../registries/units.toml"),
            "\n",
            include_str!("../tests/fixtures/boardfeet/label_only.toml"),
            "\n",
            include_str!("../tests/fixtures/boardfeet/scribner_label_only.toml")
        )
        .as_bytes(),
    )
    .expect("admitted synthetic label fixtures")
}

fn request(bytes: &[u8]) -> Result<Value, BoardFeetError> {
    let request = canonical::decode(bytes)?;
    require_fields(&request, &["op", "input"])?;
    let op = String::from_value(request.get("op").expect("required"))?;
    let input = request.get("input").expect("required");
    let registry = registry();
    match op.as_str() {
        "piece" => {
            require_fields(input, &["thickness", "width", "length"])?;
            let dimension = |key| ExactQty::from_value(input.get(key).expect("required"));
            let bf = LumberBoardFeet::from_piece_actual(
                dimension("thickness")?,
                dimension("width")?,
                dimension("length")?,
                &registry,
            )?;
            Ok(obj([
                ("lumber", canonical::decode(&bf.p8_bytes())?),
                ("solid_cubic_metres", bf.solid_volume()?.value().to_value()),
            ]))
        }
        "combine" => {
            require_fields(input, &["left", "right"])?;
            let a = QtyValue::from_value(input.get("left").expect("required"))?;
            let b = QtyValue::from_value(input.get("right").expect("required"))?;
            registry.validate_log_scale_basis(&a.bases)?;
            registry.validate_log_scale_basis(&b.bases)?;
            Ok(a.checked_add(&b, &registry)?.to_value())
        }
        "decode" | "to_physical" => {
            let log = LogScaleBoardFeet::<Doyle>::from_p8(&canonical::encode(input)?, &registry)?;
            if op == "to_physical" {
                Ok(log.to_physical(&registry)?.value().to_value())
            } else {
                Ok(canonical::decode(&log.p8_bytes())?)
            }
        }
        "nominal" => {
            let bf = LumberBoardFeet::from_p8(&canonical::encode(input)?, &registry)?;
            if !matches!(bf.basis(), DimensionBasis::Nominal { .. }) {
                return Err(
                    Error::new(0, "nominal probe requires stated nominal dimensions").into(),
                );
            }
            let refusal = bf.solid_volume().expect_err("fixture is nominal lumber");
            Ok(obj([
                ("lumber", canonical::decode(&bf.p8_bytes())?),
                (
                    "physical_refusal",
                    refusal.code().expect("nominal refusal code").to_value(),
                ),
            ]))
        }
        _ => Err(BoardFeetError::Refused(
            Refusal::at(REF_110, "boardfeet_probe.op").expect("usage refusal"),
        )),
    }
}

fn main() {
    let mut bytes = Vec::new();
    if io::stdin().take(65_537).read_to_end(&mut bytes).is_err() {
        eprintln!("cannot read stdin");
        std::process::exit(5);
    }
    if bytes.iter().all(|b| b.is_ascii_whitespace()) {
        std::process::exit(if run_batch() { 0 } else { 8 });
    }
    let result = if bytes.len() > 65_536 {
        Err(BoardFeetError::Canonical(Error::new(
            0,
            "probe input exceeds 64 KiB",
        )))
    } else {
        request(&bytes)
    };
    let (value, exit) = match result {
        Ok(value) => (value, 0),
        Err(error) => {
            let refusal = match error {
                BoardFeetError::Refused(refusal) => refusal,
                BoardFeetError::Canonical(error) => Refusal::from(error),
                BoardFeetError::Numeric(error) => {
                    let Some(code) = error.code() else {
                        eprintln!("{error}");
                        std::process::exit(5);
                    };
                    Refusal::at(code, "boardfeet_probe.operation").expect("registered unit refusal")
                }
            };
            (refusal.to_value(), refusal.exit().0)
        }
    };
    let bytes = canonical::encode(&value).expect("checked probe output");
    let mut output = io::stdout().lock();
    if output
        .write_all(&bytes)
        .and_then(|_| output.write_all(b"\n"))
        .is_err()
    {
        std::process::exit(5);
    }
    std::process::exit(i32::from(exit));
}

fn run_batch() -> bool {
    use fforest_core::sha256::sha256;
    let actual_g = canonical::decode(include_bytes!("../tests/golden/units/boardfeet_actual.json")).unwrap();
    let nominal_g = canonical::decode(include_bytes!("../tests/golden/units/boardfeet_nominal.json")).unwrap();
    let want_piece = canonical::encode(&obj([
        ("lumber", actual_g),
        (
            "solid_cubic_metres",
            canonical::decode(br#"{"mantissa":"2359737216","scale":12,"unit":11}"#).unwrap(),
        ),
    ]))
    .unwrap();
    let want_nominal = canonical::encode(&obj([
        ("lumber", nominal_g),
        ("physical_refusal", Value::str("FFOREST-REF-106")),
    ]))
    .unwrap();

    let cases: &[(&str, &str, &[u8], u8)] = &[
        ("piece", "piece", include_bytes!("../tests/fixtures/boardfeet/piece.json"), 0),
        ("combine", "combine", include_bytes!("../tests/fixtures/boardfeet/combine.json"), 3),
        ("to_physical", "to_physical", include_bytes!("../tests/fixtures/boardfeet/to_physical.json"), 3),
        ("missing_rule", "decode", include_bytes!("../tests/fixtures/boardfeet/missing_rule.json"), 3),
        ("nominal", "nominal", include_bytes!("../tests/fixtures/boardfeet/nominal.json"), 0),
    ];
    let mut all_ok = true;
    for (step, op, payload, want_exit) in cases {
        let req = canonical::encode(&obj([
            ("input", canonical::decode(payload).expect("fixture json")),
            ("op", Value::str(*op)),
        ]))
        .expect("encode request");
        let (val, exit) = match request(&req) {
            Ok(v) => (v, 0_u8),
            Err(error) => {
                let refusal = match error {
                    BoardFeetError::Refused(r) => r,
                    BoardFeetError::Canonical(e) => Refusal::from(e),
                    BoardFeetError::Numeric(e) => {
                        Refusal::at(e.code().unwrap(), "boardfeet_probe.operation").unwrap()
                    }
                };
                (refusal.to_value(), refusal.exit().0)
            }
        };
        let enc = canonical::encode(&val).expect("encode result");
        let (expected_s, observed_s, ok) = match *step {
            "piece" => (
                String::from_utf8_lossy(&want_piece).into_owned(),
                String::from_utf8_lossy(&enc).into_owned(),
                enc == want_piece && exit == *want_exit,
            ),
            "nominal" => (
                String::from_utf8_lossy(&want_nominal).into_owned(),
                String::from_utf8_lossy(&enc).into_owned(),
                enc == want_nominal && exit == *want_exit,
            ),
            _ => {
                let want_code = match *step {
                    "combine" => "FFOREST-REF-106",
                    "to_physical" => "FFOREST-REF-109",
                    _ => "FFOREST-REF-107",
                };
                let code = val
                    .get("code")
                    .and_then(|v| String::from_value(v).ok())
                    .unwrap_or_default();
                (want_code.to_owned(), code.clone(), code == want_code && exit == *want_exit)
            }
        };
        all_ok &= ok;
        let line = canonical::encode(&obj([
            ("bead", Value::str("BD-035")),
            ("exit_code", Value::Int(i128::from(exit))),
            ("expected", Value::str(expected_s)),
            ("input_sha256", Value::str(sha256(&req).to_string())),
            ("observed", Value::str(observed_s)),
            ("step", Value::str(*step)),
            ("verdict", Value::str(if ok { "pass" } else { "fail" })),
        ]))
        .expect("encode ndjson");
        println!("{}", core::str::from_utf8(&line).unwrap());
    }
    all_ok
}
