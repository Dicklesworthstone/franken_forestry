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
