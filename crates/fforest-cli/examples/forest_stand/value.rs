//! Read-only values from public Sim verbs. Use inventory for the current
//! opening and the saved explanations for the two-column comparison.
use super::{Path, fs, run};
use fforest_core::{
    canonical::{self, Canonical, Value, obj, require_fields},
    ids::{Digest32, RegimeId, StandId, WorldKind},
    time::ForestTime,
    units::{ExactQty, ProductClass},
};
use fforest_growth::state::{PRODUCTS, ProductVec};
use fforest_landbase::UNIT_SQUARE_METRE;
use fforest_market::value::stand_cash::{
    AnnualCarry, MappedPair, OpeningStock, StandPath, StandPricePoint, StandTerms, StandValue,
    StockMarks, compare_mapped, stand_price_bands, value_opening, value_stand_pair,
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

fn quotes(v: &Value) -> Result<Vec<(ProductClass, u64)>, String> {
    field(v, "cents_per_ccf")?
        .as_object()
        .ok_or("expected product quotes")?
        .iter()
        .map(|(name, price)| {
            Ok((
                ProductClass::from_value(&Value::str(name)).map_err(|e| e.to_string())?,
                u64::from_value(price).map_err(|e| e.to_string())?,
            ))
        })
        .collect()
}

fn sim_world(root: &Path) -> Result<String, String> {
    match WorldKind::from_value(&document(&root.join("forest/world.json"))?)
        .map_err(|e| e.to_string())?
    {
        WorldKind::Sim { world, .. } => Ok(format!("sim:W-{}", world.0.to_hex())),
        _ => Err("expected Sim world".into()),
    }
}

fn opening_rates(stand: &Value) -> Result<ProductVec, String> {
    let [volume] = field(stand, "measurements")?
        .as_array()
        .ok_or("expected measurements")?
    else {
        return Err("expected one volume measurement".into());
    };
    if field(volume, "quantity")?.as_str() != Some("vol")
        || field(volume, "unit")?.as_str() != Some("ft3/ac")
    {
        return Err("expected standing volume in ft3/ac".into());
    }
    let rows = field(volume, "by_product")?
        .as_array()
        .ok_or("expected product rows")?;
    if rows.len() != PRODUCTS.len() {
        return Err("incomplete product vector".into());
    }
    let mut rates = [0.0; PRODUCTS.len()];
    for ((rate, row), product) in rates.iter_mut().zip(rows).zip(PRODUCTS) {
        if read::<ProductClass>(row, "product")? != product {
            return Err("unexpected product order".into());
        }
        *rate = read(row, "value")?;
    }
    Ok(ProductVec(rates))
}

fn inventory_report(base: &str, world: &str, selected: Option<&StandId>) -> Result<Value, String> {
    let mut argv = vec![
        "forest",
        "inventory",
        "show",
        "--quantity",
        "vol",
        "--store",
        base,
        "--world",
        world,
        "--json",
    ];
    if let Some(id) = selected {
        argv.extend(["--stand", id.as_str(), "--support", "stand"]);
    } else {
        argv.extend(["--ownership", "--support", "ownership"]);
    }
    invoke(&argv)
}

fn invoke(argv: &[&str]) -> Result<Value, String> {
    let result = run(
        &argv.iter().copied().map(str::to_owned).collect::<Vec<_>>(),
        None,
    );
    if result.exit != 0 {
        return Err(result.stderr);
    }
    canonical::decode(result.stdout.strip_suffix(b"\n").unwrap_or(&result.stdout))
        .map_err(|e| e.to_string())
}

fn complete(inventory: &Value) -> Result<(), String> {
    if field(field(inventory, "ownership")?, "complete")?.as_bool() != Some(true)
        || !field(inventory, "missing_stands")?
            .as_array()
            .is_some_and(|s| s.is_empty())
    {
        return Err(
            "incomplete ownership inventory, supply every mapped stand at the same cut".into(),
        );
    }
    Ok(())
}

fn area(stand: &Value) -> Result<ExactQty, String> {
    let cm2 = field(stand, "gis_area_cm2")?
        .as_int()
        .ok_or("expected integer GIS area in cm²")?;
    Ok(ExactQty::new(cm2, 4, UNIT_SQUARE_METRE))
}

pub fn inventory_value(base: &str, file: &str, args: &[String]) -> Result<Value, String> {
    let selected = match args {
        [] => None,
        [flag, id] if flag == "--stand" => {
            Some(StandId::new(id.as_str()).map_err(|e| e.to_string())?)
        }
        _ => return Err("expected optional --stand ID".into()),
    };
    let terms = document(Path::new(file))?;
    require_fields(&terms, &["cents_per_ccf"]).map_err(|e| e.to_string())?;
    let prices = quotes(&terms)?;
    let world = sim_world(Path::new(base))?;
    let report = inventory_report(base, &world, selected.as_ref())?;
    let inventory = field(field(&report, "payload")?, "target")?;
    let stands = field(inventory, "stands")?
        .as_array()
        .ok_or("expected stands")?;
    let valuation = if let Some(id) = selected {
        let [stand] = stands else {
            return Err("expected one opening".into());
        };
        if read::<StandId>(stand, "stand")? != id {
            return Err("wrong stand".into());
        }
        value_opening(OpeningStock::PerAcre(opening_rates(stand)?), &prices)
    } else {
        complete(inventory)?;
        let mut mapped = Vec::with_capacity(stands.len());
        for stand in stands {
            mapped.push((read(stand, "stand")?, area(stand)?, opening_rates(stand)?));
        }
        value_opening(OpeningStock::Ownership(&mapped), &prices)
    }
    .map_err(|e| e.to_string())?;
    Ok(obj([
        ("world", Value::str(world)),
        ("evidence_cut", field(&report, "evidence_cut")?.clone()),
        ("inventory", inventory.clone()),
        ("valuation", valuation),
        (
            "basis",
            Value::str(
                "Sim opening at supplied nominal stumpage quotes, before costs, tax and financing",
            ),
        ),
    ]))
}

fn terms(
    v: &Value,
    closing: [(Digest32, ProductVec); 2],
) -> Result<(StandTerms, Option<StockMarks>), String> {
    let carry = match field(v, "annual_carry_cents_per_acre")?.as_str() {
        Some("excluded") => AnnualCarry::Excluded,
        _ => AnnualCarry::CentsPerAcre(read(v, "annual_carry_cents_per_acre")?),
    };
    let terminal = match (v.get("terminal_stock"), v.get("terminal_cents_per_acre")) {
        (Some(_), None) => "terminal_stock",
        (None, Some(_)) => "terminal_cents_per_acre",
        _ => return Err("supply exactly one of terminal_stock or terminal_cents_per_acre".into()),
    };
    require_fields(
        v,
        &[
            "cents_per_ccf",
            "thin_cents_per_acre",
            "plant_cents_per_tree",
            "obligation_cents_per_acre",
            "annual_carry_cents_per_acre",
            terminal,
            "rate_bps",
        ],
    )
    .map_err(|e| e.to_string())?;
    let (terminal_cents_per_acre, stock) = if let Some(spec) = v.get("terminal_stock") {
        require_fields(spec, &["cents_per_ccf", "non_timber_cents_per_acre"])
            .map_err(|e| e.to_string())?;
        let marks = StockMarks::new(
            closing,
            &quotes(spec)?,
            read(spec, "non_timber_cents_per_acre")?,
        )
        .map_err(|e| e.to_string())?;
        (marks.amounts(), Some(marks))
    } else {
        let mut marks = Vec::new();
        for (name, mark) in field(v, terminal)?
            .as_object()
            .ok_or("expected terminal values by column")?
        {
            marks.push((
                column_id(name)?,
                i64::from_value(mark).map_err(|e| e.to_string())?,
            ));
        }
        (
            marks
                .try_into()
                .map_err(|_| "expected exactly two terminal values")?,
            None,
        )
    };
    Ok((
        StandTerms {
            cents_per_ccf: quotes(v)?,
            thin_cents_per_acre: read(v, "thin_cents_per_acre")?,
            plant_cents_per_tree: read(v, "plant_cents_per_tree")?,
            obligation_cents_per_acre: read(v, "obligation_cents_per_acre")?,
            carry,
            terminal_cents_per_acre,
            rate_bps: read(v, "rate_bps")?,
        },
        stock,
    ))
}

struct ProjectedStand {
    path: StandPath,
    basis: Value,
    validity: Value,
    closing: ProductVec,
}

fn load(base: &str, world: &str, name: &str) -> Result<ProjectedStand, String> {
    let column = column_id(name)?;
    let explained = invoke(&[
        "forest", "regime", "explain", name, "--store", base, "--world", world, "--json",
    ])?;
    let data = field(&explained, "payload")?;
    from_projection(data, column, read(data, "regime_id")?)
}

fn from_projection(
    data: &Value,
    column: Digest32,
    regime: RegimeId,
) -> Result<ProjectedStand, String> {
    let basis = field(field(data, "production")?, "basis")?;
    // These are compiler outputs or digest-checked saved explanations.
    let steps = field(data, "step_witnesses")?
        .as_array()
        .ok_or("missing balances")?;
    let vector = |step: &Value, key| -> Result<ProductVec, String> {
        let row: Vec<f64> = read(field(step, "balance")?, key)?;
        Ok(ProductVec(
            row.try_into().map_err(|_| "expected six products")?,
        ))
    };
    let closing = vector(steps.last().ok_or("missing closing inventory")?, "closing")?;
    let removals = steps
        .iter()
        .map(|step| vector(step, "removals"))
        .collect::<Result<_, _>>()?;
    let path = StandPath {
        column,
        regime,
        world: read(basis, "world")?,
        belief: read(basis, "belief")?,
        realization: read(basis, "realization")?,
        horizon_years: read(basis, "horizon_y")?,
        terminal_at: read::<ForestTime>(basis, "terminal_at")?,
        events: read(data, "cash_events")?,
        removals,
    };
    Ok(ProjectedStand {
        path,
        basis: basis.clone(),
        validity: field(data, "validity")?.clone(),
        closing,
    })
}

pub fn compare_ownership(base: &str, file: &str, args: &[String]) -> Result<Value, String> {
    let [horizon, regime_a, regime_b] = args else {
        return Err("expected HORIZON REGIME_A REGIME_B".into());
    };
    let assumptions = document(Path::new(file))?;
    field(&assumptions, "terminal_stock")?;
    let world = sim_world(Path::new(base))?;
    let inventory = inventory_report(base, &world, None)?;
    let target = field(field(&inventory, "payload")?, "target")?;
    complete(target)?;
    let cut = field(&inventory, "evidence_cut")?
        .as_str()
        .ok_or("missing evidence cut")?;
    let stands = field(target, "stands")?
        .as_array()
        .ok_or("missing stands")?;
    let mut scenarios = Vec::with_capacity(stands.len());
    for stand in stands {
        let id = field(stand, "stand")?.as_str().ok_or("missing stand ID")?;
        let project = |regime: &str| -> Result<ProjectedStand, String> {
            let run = invoke(&[
                "forest",
                "growth",
                "project",
                "--stand",
                id,
                "--cut",
                cut,
                "--regime",
                regime,
                "--currency",
                "cubic",
                "--horizon",
                horizon,
                "--store",
                base,
                "--world",
                &world,
                "--json",
            ])
            .map_err(|e| format!("{id} regime {regime}: {e}"))?;
            let data = field(&run, "payload")?;
            let arm = from_projection(data, read(data, "receipt_digest")?, read(data, "regime")?)?;
            if field(&arm.basis, "belief")? != field(stand, "belief")?
                || field(data, "stand")? != field(stand, "stand")?
                || field(&run, "evidence_cut")? != field(&inventory, "evidence_cut")?
            {
                return Err(format!("inventory changed during projection of {id}"));
            }
            Ok(arm)
        };
        let a = project(regime_a)?;
        let b = project(regime_b)?;
        if a.basis != b.basis {
            return Err(format!("incompatible projections on {id}"));
        }
        let (terms, stock) = terms(
            &assumptions,
            [(a.path.column, a.closing), (b.path.column, b.closing)],
        )
        .map_err(|e| format!("{id}: {e}"))?;
        scenarios.push((
            area(stand)?,
            a,
            b,
            terms,
            stock.ok_or("expected terminal_stock")?,
        ));
    }
    let pairs: Vec<_> = scenarios
        .iter()
        .map(|(area, a, b, terms, stock)| MappedPair {
            area: *area,
            a: &a.path,
            b: &b.path,
            terms,
            stock,
        })
        .collect();
    let result = compare_mapped(&pairs).map_err(|e| e.to_string())?;
    let [left, right] = result.totals_cents;
    let diff = left
        .checked_sub(right)
        .ok_or("ownership difference overflow")?;
    let mut rows = Vec::with_capacity(stands.len());
    for ((area, a, b, _, stock), [va, vb]) in scenarios.into_iter().zip(result.stands) {
        rows.push(obj([
            ("stand", a.path.belief.stand.to_value()),
            ("gis_area_cm2", Value::Int(area.mantissa)),
            ("basis", a.basis),
            ("terminal_stock", stock.declaration()),
            ("a", report(&a.path, va, a.validity)?),
            ("b", report(&b.path, vb, b.validity)?),
        ]));
    }
    Ok(obj([
        (
            "scenario",
            Value::str(
                "Separate Sim stand projections, nominal pre-tax unlevered USD. No market interaction or policy ranking.",
            ),
        ),
        ("world", Value::str(world)),
        ("evidence_cut", Value::str(cut)),
        ("ownership", field(target, "ownership")?.clone()),
        ("terms", assumptions),
        ("stands", Value::Array(rows)),
        ("a_pv_cents", left.to_value()),
        ("b_pv_cents", right.to_value()),
        ("a_minus_b_pv_cents", diff.to_value()),
    ]))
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
    stock: Option<&StockMarks>,
    (product, low, high): (&str, &str, &str),
) -> Result<Value, String> {
    let product = ProductClass::from_value(&Value::str(product)).map_err(|e| e.to_string())?;
    let cents = |s: &str| {
        s.parse::<u64>()
            .map_err(|_| format!("expected nonnegative cents per CCF, got {s}"))
    };
    let (low, high) = (cents(low)?, cents(high)?);
    let bands = match stock {
        Some(marks) => marks.price_bands(a, b, terms, product, low, high),
        None => stand_price_bands(a, b, terms, product, low, high),
    }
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
        [flag, product, low, high, columns @ ..]
            if matches!(flag.as_str(), "--price-range" | "--stock-price-range") =>
        {
            (
                columns,
                Some((
                    flag.as_str(),
                    (product.as_str(), low.as_str(), high.as_str()),
                )),
            )
        }
        [flag, ..] if matches!(flag.as_str(), "--price-range" | "--stock-price-range") => {
            return Err(format!("expected {flag} PRODUCT LOW_CENTS HIGH_CENTS"));
        }
        _ => (args, None),
    };
    let root = Path::new(base);
    let world = sim_world(root)?;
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
    let left_stand = load(base, &world, &a)?;
    let right_stand = load(base, &world, &b)?;
    if left_stand.basis != right_stand.basis {
        return Err("incompatible projection bases".into());
    }
    let a = &left_stand.path;
    let b = &right_stand.path;
    let (terms, stock) = terms(
        &document(Path::new(file))?,
        [
            (a.column, left_stand.closing),
            (b.column, right_stand.closing),
        ],
    )?;
    let [left, right] = match &stock {
        Some(marks) => marks.value_pair(a, b, &terms),
        None => value_stand_pair(a, b, &terms),
    }
    .map_err(|e| e.to_string())?;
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
        ("basis", left_stand.basis),
        ("terms", terms.declaration()),
        ("a", report(a, left, left_stand.validity)?),
        ("b", report(b, right, right_stand.validity)?),
        ("a_minus_b_pv_cents_per_acre", diff.to_value()),
    ];
    if let Some(marks) = &stock {
        fields.push(("terminal_stock", marks.declaration()));
    }
    if let Some((flag, range)) = range {
        let (key, closing) = if flag == "--stock-price-range" {
            (
                "stock_price_range",
                Some(
                    stock
                        .as_ref()
                        .ok_or("--stock-price-range requires terminal_stock")?,
                ),
            )
        } else {
            ("price_range", None)
        };
        fields.push((key, price_range(a, b, &terms, closing, range)?));
    }
    Ok(obj(fields))
}
