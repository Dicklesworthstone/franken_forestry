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
    AnnualCarry, StandPath, StandTerms, StandValue, value_stand_pair,
};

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

pub fn compare(base: &str, file: &str, columns: &[String]) -> Result<Value, String> {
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
    Ok(obj([
        (
            "scenario",
            Value::str("Assumed Sim stumpage, nominal pre-tax unlevered USD per acre"),
        ),
        ("basis", basis),
        ("terms", terms.declaration()),
        ("a", report(&a, left, va)?),
        ("b", report(&b, right, vb)?),
        ("a_minus_b_pv_cents_per_acre", diff.to_value()),
    ]))
}
