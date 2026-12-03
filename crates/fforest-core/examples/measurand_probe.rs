//! Direct-library BD-034 probe; stdin/stdout only, no registry or storage I/O.
use fforest_core::canonical::{self, Canonical, Error, Value, obj, require_fields};
use fforest_core::ids::CardRef;
use fforest_core::refusal::{REF_110, Refusal};
use fforest_core::units::{EditionMix, MappingIndex, MappingKey, MeasurandId, check_edition_mix};
use std::io::{self, Read, Write};

fn run(op: &str, input: &[u8]) -> Result<Value, Refusal> {
    if op == "encode" {
        return Ok(canonical::from_bytes::<MeasurandId>(input)?.to_value());
    }
    let value = canonical::decode(input)?;
    let fields: &[&str] = if op == "compare" {
        &["from", "to"]
    } else {
        &["from", "to", "card"]
    };
    require_fields(&value, fields)?;
    let from = MeasurandId::from_value(value.get("from").expect("validated fields"))?;
    let to = MeasurandId::from_value(value.get("to").expect("validated fields"))?;
    if op == "compare" {
        return Ok(obj([("equal", (from == to).to_value())]));
    }
    let card = Option::<CardRef>::from_value(value.get("card").expect("validated fields"))?;
    let mut index = MappingIndex::new();
    if let Some(card) = card {
        index.register(MappingKey {
            from: from.clone(),
            to: to.clone(),
            card,
        })?;
    }
    if op == "register" {
        let card = card.ok_or_else(|| Error::new(0, "register requires a card"))?;
        return Ok(obj([("registered", card.to_value())]));
    }
    let (status, mapped) = match check_edition_mix(&from, &to, &index)? {
        EditionMix::Same => ("Same", None),
        EditionMix::Mapped(card) => ("Mapped", Some(card)),
        EditionMix::NotEditionOnly => ("NotEditionOnly", None),
    };
    Ok(obj([
        ("status", Value::str(status)),
        ("card", mapped.to_value()),
    ]))
}

fn main() {
    let mut input = Vec::new();
    if io::stdin().take(65_537).read_to_end(&mut input).is_err() {
        eprintln!("cannot read stdin");
        std::process::exit(5);
    }
    if input.iter().all(|b| b.is_ascii_whitespace()) {
        std::process::exit(if run_batch() { 0 } else { 8 });
    }
    let result = if input.len() > 65_536 {
        Err(Refusal::from(Error::new(0, "probe input exceeds 64 KiB")))
    } else {
        request(&input)
    };
    let (value, exit) = match result {
        Ok(value) => (value, 0),
        Err(refusal) => (refusal.to_value(), refusal.exit().0),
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
    let golden = include_bytes!("../tests/golden/units/measurand_plain.json");
    let cases: &[(&str, &str, &[u8], u8)] = &[
        ("encode", "encode", include_bytes!("../tests/fixtures/measurand/encode.json"), 0),
        ("compare", "compare", include_bytes!("../tests/fixtures/measurand/compare.json"), 0),
        ("mapped", "mix", include_bytes!("../tests/fixtures/measurand/mapped.json"), 0),
        ("unmapped", "mix", include_bytes!("../tests/fixtures/measurand/unmapped.json"), 3),
        ("kind_change", "register", include_bytes!("../tests/fixtures/measurand/kind_change.json"), 3),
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
            Err(r) => (r.to_value(), r.exit().0),
        };
        let enc = canonical::encode(&val).expect("encode result");
        let (expected_s, observed_s, ok) = match *step {
            "encode" => (
                core::str::from_utf8(golden).unwrap().to_owned(),
                String::from_utf8_lossy(&enc).into_owned(),
                enc.as_slice() == golden && exit == *want_exit,
            ),
            "compare" => (
                r#"{"equal":false}"#.to_owned(),
                String::from_utf8_lossy(&enc).into_owned(),
                enc.as_slice() == br#"{"equal":false}"# && exit == *want_exit,
            ),
            "mapped" => {
                let want = format!(r#"{{"card":"{}","status":"Mapped"}}"#, "11".repeat(32));
                let obs = String::from_utf8_lossy(&enc).into_owned();
                let pass = obs == want && exit == *want_exit;
                (want, obs, pass)
            }
            _ => {
                let code = val
                    .get("code")
                    .and_then(|v| String::from_value(v).ok())
                    .unwrap_or_default();
                let pass = code == "FFOREST-REF-113" && exit == *want_exit;
                ("FFOREST-REF-113".to_owned(), code, pass)
            }
        };
        all_ok &= ok;
        let line = canonical::encode(&obj([
            ("bead", Value::str("BD-034")),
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

// S0 examples use stdin/stdout only, like the kernel they exercise. The
// operation is explicit data, never an ambient environment or argument read.
fn request(bytes: &[u8]) -> Result<Value, Refusal> {
    let request = canonical::decode(bytes)?;
    require_fields(&request, &["op", "input"])?;
    let op = String::from_value(request.get("op").expect("validated fields"))?;
    if !matches!(op.as_str(), "encode" | "compare" | "mix" | "register") {
        return Err(Refusal::at(REF_110, "probe.op").expect("fixed usage refusal"));
    }
    let payload = canonical::encode(request.get("input").expect("validated fields"))?;
    run(&op, &payload)
}
