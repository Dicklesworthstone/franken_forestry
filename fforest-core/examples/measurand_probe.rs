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
