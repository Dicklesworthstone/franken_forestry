//! Read-only comparison of two existing Sim compilations. Only the public
//! explanation supplies activities. Never consult live tree lists or rates.
use super::{Path, fs, run};
use fforest_core::{
    canonical::{self, Canonical, Value, obj, require_fields},
    ids::{Digest32, WorldKind},
    time::ForestTime,
    units::ProductClass,
};
use fforest_growth::state::ProductVec;
use fforest_market::value::stand_cash::{
    AnnualCarry, StandPath, StandPricePoint, StandTerms, StandValue, stand_price_bands,
    value_stand_pair,
};
use std::cmp::Ordering;

fn document(path: &Path) -> Result<Value, String> {
    let data = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    canonical::decode(data.strip_suffix(b"\n").unwrap_or(&data))
        .map_err(|e| format!("{}: {e}", path.display()))
}
fn field<'a>(v: &'a Value, key: &str) -> Result<&'a Value, String> {
    v.get(key).ok_or_else(|| format!("missing {key}"))
}
fn read<T: Canonical>(v: &Value, key: &str) -> Result<T, String> {
    T::from_value(field(v, key)?).map_err(|e| format!("{key}: {e}"))
}
fn column_id(name: &str) -> Result<Digest32, String> {
    let id = Digest32::from_hex_full(name.strip_prefix("COL-").ok_or("expected COL-<digest>")?)
        .map_err(|e| e.to_string())?;
    if format!("COL-{}", id.to_hex()) != name {
        return Err("noncanonical column id".into());
    }
    Ok(id)
}

fn terms(v: &Value) -> Result<StandTerms, String> {
    let carry = match field(v, "annual_carry_cents_per_acre")?.as_str() {
        Some("excluded") => AnnualCarry::Excluded,
        _ => AnnualCarry::CentsPerAcre(read(v, "annual_carry_cents_per_acre")?),
    };
    require_fields(
        v,
        &[
            "cents_per_ccf",
            "thin_cents_per_acre",
            "plant_cents_per_tree",
            "obligation_cents_per_acre",
            "annual_carry_cents_per_acre",
            "terminal_cents_per_acre",
            "rate_bps",
        ],
    )
    .map_err(|e| e.to_string())?;
    let mut prices = Vec::new();
    for (name, price) in field(v, "cents_per_ccf")?
        .as_object()
        .ok_or("expected product quotes")?
    {
        prices.push((
            ProductClass::from_value(&Value::str(name)).map_err(|e| e.to_string())?,
            u64::from_value(price).map_err(|e| e.to_string())?,
        ));
    }
    let mut marks = Vec::new();
    for (name, mark) in field(v, "terminal_cents_per_acre")?
        .as_object()
        .ok_or("expected terminal values by column")?
    {
        marks.push((
            column_id(name)?,
            i64::from_value(mark).map_err(|e| e.to_string())?,
        ));
    }
    Ok(StandTerms {
        cents_per_ccf: prices,
        thin_cents_per_acre: read(v, "thin_cents_per_acre")?,
        plant_cents_per_tree: read(v, "plant_cents_per_tree")?,
        obligation_cents_per_acre: read(v, "obligation_cents_per_acre")?,
        carry,
        terminal_cents_per_acre: marks
            .try_into()
            .map_err(|_| "expected exactly two terminal values")?,
        rate_bps: read(v, "rate_bps")?,
    })
}

fn load(base: &str, world: &str, name: &str) -> Result<(StandPath, Value, Value), String> {
    let column = column_id(name)?;
    let argv = [
        "forest", "regime", "explain", name, "--store", base, "--world", world, "--json",
    ]
    .map(str::to_owned);
    let result = run(&argv, None);
    if result.exit != 0 {
        return Err(result.stderr);
    }
    let explained = canonical::decode(result.stdout.strip_suffix(b"\n").unwrap_or(&result.stdout))
        .map_err(|e| e.to_string())?;
    let data = field(&explained, "payload")?;
    let basis = field(field(data, "production")?, "basis")?;
    let mut removals = Vec::new();
    for step in field(data, "step_witnesses")?
        .as_array()
        .ok_or("missing balances")?
    {
        let row: Vec<f64> = read(field(step, "balance")?, "removals")?;
        removals.push(ProductVec(
            row.try_into().map_err(|_| "expected six products")?,
        ));
    }
    let path = StandPath {
        column,
        regime: read(data, "regime_id")?,
        world: read(basis, "world")?,
        belief: read(basis, "belief")?,
        realization: read(basis, "realization")?,
        horizon_years: read(basis, "horizon_y")?,
        terminal_at: read::<ForestTime>(basis, "terminal_at")?,
        events: read(data, "cash_events")?,
        removals,
    };
    Ok((path, basis.clone(), field(data, "validity")?.clone()))
}

fn report(path: &StandPath, result: StandValue, validity: Value) -> Result<Value, String> {
    let v = result.valuation;
    Ok(obj([
        (
            "column",
            Value::str(format!("COL-{}", path.column.to_hex())),
        ),
        ("regime", path.regime.to_value()),
        ("validity", validity),
        ("payments", Value::Array(result.payments)),
        (
            "operating_pv_cents_per_acre",
            v.operating().amount.mantissa.to_value(),
        ),
        (
            "terminal_pv_cents_per_acre",
            v.continuation().amount.mantissa.to_value(),
        ),
        (
            "total_pv_cents_per_acre",
            v.total().amount.mantissa.to_value(),
        ),
        ("dcf_digest", v.digest().to_value()),
        (
            "dcf",
            canonical::decode(v.p8_bytes()).map_err(|e| e.to_string())?,
        ),
    ]))
}

fn price_range(
    a: &StandPath,
    b: &StandPath,
    terms: &StandTerms,
    (product, low, high): (&str, &str, &str),
) -> Result<Value, String> {
    let product = ProductClass::from_value(&Value::str(product)).map_err(|e| e.to_string())?;
    let cents = |s: &str| {
        s.parse::<u64>()
            .map_err(|_| format!("expected nonnegative cents per CCF, got {s}"))
    };
    let bands = stand_price_bands(a, b, terms, product, cents(low)?, cents(high)?)
        .map_err(|e| e.to_string())?;
    let diff = |point: StandPricePoint| {
        point
            .a_pv_cents_per_acre
            .checked_sub(point.b_pv_cents_per_acre)
            .ok_or("difference overflow")
    };
    let mut rows = Vec::new();
    for band in bands {
        let higher = match band.first.ordering() {
            Ordering::Greater => "a",
            Ordering::Less => "b",
            Ordering::Equal => "equal",
        };
        rows.push(obj([
            ("low_cents_per_ccf", band.first.cents_per_ccf.to_value()),
            ("high_cents_per_ccf", band.last.cents_per_ccf.to_value()),
            ("higher_pv", Value::str(higher)),
            (
                "a_minus_b_at_low_cents_per_acre",
                diff(band.first)?.to_value(),
            ),
            (
                "a_minus_b_at_high_cents_per_acre",
                diff(band.last)?.to_value(),
            ),
        ]));
    }
    Ok(obj([
        ("product", product.to_value()),
        ("bands", Value::Array(rows)),
    ]))
}

pub fn compare(base: &str, file: &str, args: &[String]) -> Result<Value, String> {
    let (columns, range) = match args {
        [flag, product, low, high, columns @ ..] if flag == "--price-range" => (
            columns,
            Some((product.as_str(), low.as_str(), high.as_str())),
        ),
        [flag, ..] if flag == "--price-range" => {
            return Err("expected --price-range PRODUCT LOW_CENTS HIGH_CENTS".into());
        }
        _ => (args, None),
    };
    let root = Path::new(base);
    let world = match WorldKind::from_value(&document(&root.join("forest/world.json"))?)
        .map_err(|e| e.to_string())?
    {
        WorldKind::Sim { world, .. } => format!("sim:W-{}", world.0.to_hex()),
        _ => return Err("expected Sim world".into()),
    };
    let (a, b) = match columns {
        [] => {
            let example = document(&root.join("example.json"))?;
            (
                read::<String>(&example, "column")?,
                read::<String>(field(&example, "unthinned")?, "column")?,
            )
        }
        [a, b] => (a.clone(), b.clone()),
        _ => return Err("pass either two COL- identifiers or neither".into()),
    };
    let terms = terms(&document(Path::new(file))?)?;
    let (a, basis, va) = load(base, &world, &a)?;
    let (b, other, vb) = load(base, &world, &b)?;
    if basis != other {
        return Err("incompatible projection bases".into());
    }
    let [left, right] = value_stand_pair(&a, &b, &terms).map_err(|e| e.to_string())?;
    let diff = left
        .valuation
        .total()
        .amount
        .mantissa
        .checked_sub(right.valuation.total().amount.mantissa)
        .ok_or("difference overflow")?;
    let mut fields = vec![
        (
            "scenario",
            Value::str("Assumed Sim stumpage, nominal pre-tax unlevered USD per acre"),
        ),
        ("basis", basis),
        ("terms", terms.declaration()),
        ("a", report(&a, left, va)?),
        ("b", report(&b, right, vb)?),
        ("a_minus_b_pv_cents_per_acre", diff.to_value()),
    ];
    if let Some(range) = range {
        fields.push(("price_range", price_range(&a, &b, &terms, range)?));
    }
    Ok(obj(fields))
}
