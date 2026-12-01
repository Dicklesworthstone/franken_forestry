//! Stdin-only registered point-conversion probe (the numeric BD-049 slice).
//! Every example card/rule is explicitly synthetic; this is not a card corpus.
use fforest_core::canonical::{self, Canonical, Error, Value, obj, require_fields};
use fforest_core::ids::CardId;
use fforest_core::money::wide::WorkBudget;
use fforest_core::money::{Rounding, RoundingInput, RoundingRecord};
use fforest_core::refusal::{REF_109, Refusal};
use fforest_core::units::{
    CardApplyError, CardBinding, ConversionCard, MeasUnit, MeasurandId, MeasuredQty, Ratio,
    UnitRegistry, apply_card, check_registered,
};
use std::collections::BTreeMap;
use std::io::{self, Read, Write};

enum ProbeError {
    Canonical(Error),
    Apply(CardApplyError),
}
impl From<Error> for ProbeError {
    fn from(value: Error) -> Self {
        Self::Canonical(value)
    }
}
impl From<CardApplyError> for ProbeError {
    fn from(value: CardApplyError) -> Self {
        Self::Apply(value)
    }
}

fn field<T: Canonical>(value: &Value, name: &str) -> Result<T, Error> {
    T::from_value(
        value
            .get(name)
            .ok_or_else(|| Error::new(0, format!("missing field {name}")))?,
    )
}

fn registry() -> UnitRegistry {
    UnitRegistry::parse(
        concat!(
            include_str!("../../../registries/units.toml"),
            "\n",
            include_str!("../tests/fixtures/conversion_apply/log_rule_label_only.toml"),
        )
        .as_bytes(),
    )
    .expect("synthetic label fixture and embedded units are checked")
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut result = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        result.push(char::from(DIGITS[usize::from(byte >> 4)]));
        result.push(char::from(DIGITS[usize::from(byte & 15)]));
    }
    result
}

fn rounding_value(record: &RoundingRecord) -> Value {
    let input = match &record.input {
        RoundingInput::Fraction(bytes) => obj([("Fraction", hex(bytes).to_value())]),
        RoundingInput::Exact(value) => obj([("Exact", value.to_value())]),
        RoundingInput::F64Bits(bits) => obj([("F64Bits", bits.to_value())]),
    };
    obj([
        ("site", record.site.to_value()),
        ("rule", record.rule.to_value()),
        ("scale", record.scale.to_value()),
        ("input", input),
        ("output", record.output.to_value()),
    ])
}

fn request(bytes: &[u8]) -> Result<Value, ProbeError> {
    let request = canonical::decode(bytes)?;
    require_fields(&request, &["card", "book", "input", "binding", "export"])?;
    let card: ConversionCard = field(&request, "card")?;
    let registered: Vec<ConversionCard> = field(&request, "book")?;
    let mut book: BTreeMap<CardId, ConversionCard> = BTreeMap::new();
    for item in registered {
        if book.insert(item.id().clone(), item).is_some() {
            return Err(CardApplyError::Refused(
                Refusal::at(REF_109, "card.registration").expect("registration refusal"),
            )
            .into());
        }
    }
    check_registered(&book, card.id(), &card).map_err(CardApplyError::from)?;
    let input = request.get("input").expect("required field");
    require_fields(input, &["ratio", "unit", "measurand"])?;
    let registry = registry();
    let value = MeasuredQty::from_ratio(
        field::<Ratio>(input, "ratio")?,
        field::<MeasUnit>(input, "unit")?,
        field::<MeasurandId>(input, "measurand")?,
        &registry,
    )?;
    let binding = request.get("binding").expect("required field");
    require_fields(binding, &["input", "output"])?;
    let binding = CardBinding::new(
        &card,
        field(binding, "input")?,
        field(binding, "output")?,
        &registry,
    )?;
    let mut work = WorkBudget::default();
    let evaluation = apply_card(&card, &value, &binding, &book, &mut work)?;
    let q = evaluation.quantity();
    let export = request.get("export").expect("required field");
    let (exact, rounding) = if export == &Value::Null {
        (Value::Null, Value::Null)
    } else {
        require_fields(export, &["scale", "rounding"])?;
        let policy: Option<Rounding> = field(export, "rounding")?;
        let (value, record) = q.to_exact(
            field(export, "scale")?,
            policy.as_ref(),
            &registry,
            &mut work,
        )?;
        (
            value.value().to_value(),
            record.as_ref().map(rounding_value).unwrap_or(Value::Null),
        )
    };
    Ok(obj([
        ("card", evaluation.card_ref().to_value()),
        (
            "binding",
            obj([
                ("id", evaluation.binding_id().to_value()),
                (
                    "context",
                    canonical::decode(&evaluation.binding().p8_bytes())?,
                ),
            ]),
        ),
        (
            "quantity",
            obj([
                ("measurand", q.measurand().to_value()),
                ("unit", q.unit().to_value()),
                (
                    "ratio",
                    q.ratio()
                        .ok()
                        .map(|ratio| ratio.to_value())
                        .unwrap_or(Value::Null),
                ),
                ("fraction", hex(&q.fraction().to_bytes()).to_value()),
            ]),
        ),
        ("exact", exact),
        ("rounding", rounding),
    ]))
}

fn failure(error: ProbeError) -> (Value, u8) {
    let refusal = match error {
        ProbeError::Canonical(error) => Refusal::from(error),
        ProbeError::Apply(CardApplyError::Refused(refusal)) => refusal,
        ProbeError::Apply(CardApplyError::Arithmetic(error)) => {
            // Work/range limits are not discount or money refusal codes.
            return (
                obj([
                    ("error", "card_arithmetic".to_owned().to_value()),
                    ("detail", format!("{error:?}").to_value()),
                ]),
                5,
            );
        }
        ProbeError::Apply(CardApplyError::Quantity(error)) => {
            if let Some(code) = error.code() {
                Refusal::at(code, "conversion_apply_probe.quantity").expect("unit refusal")
            } else {
                return (
                    obj([
                        ("error", "quantity_representation".to_owned().to_value()),
                        ("detail", error.to_string().to_value()),
                    ]),
                    5,
                );
            }
        }
    };
    let exit = refusal.exit().0;
    (refusal.to_value(), exit)
}

fn main() {
    let mut bytes = Vec::new();
    if io::stdin().take(65_537).read_to_end(&mut bytes).is_err() {
        eprintln!("cannot read stdin");
        std::process::exit(5);
    }
    let result = if bytes.len() > 65_536 {
        Err(ProbeError::Canonical(Error::new(
            0,
            "probe request exceeds 64 KiB",
        )))
    } else {
        request(&bytes)
    };
    let (value, exit) = match result {
        Ok(value) => (value, 0),
        Err(error) => failure(error),
    };
    let bytes = canonical::encode(&value).expect("checked probe result");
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
