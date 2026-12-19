//! Read-only values from public Sim verbs. Use inventory for the current
//! opening, saved explanations for a stand, and live projections for the property.
mod feedback;
use super::{Path, fs, run};
pub use feedback::{prepare_settlements, settlement_variance};
use fforest_core::{
    canonical::{self, Canonical, Value, obj, require_fields},
    ids::{Digest32, RegimeId, StandId, WorldKind},
    time::ForestTime,
    units::{ExactQty, ProductClass},
};
use fforest_growth::state::{PRODUCTS, ProductVec};
use fforest_landbase::UNIT_SQUARE_METRE;
use fforest_market::value::stand_cash::{
    AnnualCarry, CapacityMenu, CapacityOffer, CapacityStudy, CashReserve, HarvestAllocation,
    HarvestLimits, HarvestPlan, HarvestPriceGoal, HarvestPriceTarget, HarvestSeparation,
    MappedPair, MappedQuote, OfferOutcome, OpeningStock, PriceDecision, PriceTrial, ProductFlow,
    PropertyFunding, StandPath, StandPricePoint, StandTerms, StandValue, StockMarks, StockTerms,
    VolumeCheck, VolumePlan, capacity_bands, compare_mapped, compare_posterior, mapped_price_bands,
    plan_funded_study, plan_mapped, posterior_price_bands, price_for_pv, stand_price_bands,
    value_opening, value_stand_pair,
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

fn opening_quotes(file: &str) -> Result<Vec<(ProductClass, u64)>, String> {
    let terms = document(Path::new(file))?;
    require_fields(&terms, &["cents_per_ccf"]).map_err(|e| e.to_string())?;
    quotes(&terms)
}

pub fn posterior_value(base: &str, file: &str, args: &[String]) -> Result<Value, String> {
    let [flag, id] = args else {
        return Err("expected --stand ID".into());
    };
    if flag != "--stand" {
        return Err("expected --stand ID".into());
    }
    let stand = StandId::new(id.as_str()).map_err(|e| e.to_string())?;
    let root = Path::new(base);
    fforest_cli::forest::sim_posterior_value(
        root,
        &sim_world(root)?,
        &stand,
        &opening_quotes(file)?,
    )
    .map_err(|e| e.detail)
}

pub fn inventory_value(base: &str, file: &str, args: &[String]) -> Result<Value, String> {
    let selected = match args {
        [] => None,
        [flag, id] if flag == "--stand" => {
            Some(StandId::new(id.as_str()).map_err(|e| e.to_string())?)
        }
        _ => return Err("expected optional --stand ID".into()),
    };
    let prices = opening_quotes(file)?;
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
        if stand.get("posterior").is_some() {
            return Err("inventory valuation requires a single opening".into());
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
    match parse_terms(v)? {
        Terms::Fixed(terms) => Ok((terms, None)),
        Terms::Stock(prices) => {
            let (terms, stock) = prices.for_pair(closing).map_err(|e| e.to_string())?;
            Ok((terms, Some(stock)))
        }
    }
}

enum Terms {
    Fixed(StandTerms),
    Stock(StockTerms),
}

fn parse_terms(v: &Value) -> Result<Terms, String> {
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
    let cents_per_ccf = quotes(v)?;
    let thin_cents_per_acre = read(v, "thin_cents_per_acre")?;
    let plant_cents_per_tree = read(v, "plant_cents_per_tree")?;
    let obligation_cents_per_acre = read(v, "obligation_cents_per_acre")?;
    let rate_bps = read(v, "rate_bps")?;
    if let Some(spec) = v.get("terminal_stock") {
        require_fields(spec, &["cents_per_ccf", "non_timber_cents_per_acre"])
            .map_err(|e| e.to_string())?;
        Ok(Terms::Stock(StockTerms {
            cents_per_ccf,
            thin_cents_per_acre,
            plant_cents_per_tree,
            obligation_cents_per_acre,
            carry,
            rate_bps,
            closing_cents_per_ccf: quotes(spec)?,
            non_timber_cents_per_acre: read(spec, "non_timber_cents_per_acre")?,
        }))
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
        Ok(Terms::Fixed(StandTerms {
            cents_per_ccf,
            thin_cents_per_acre,
            plant_cents_per_tree,
            obligation_cents_per_acre,
            carry,
            rate_bps,
            terminal_cents_per_acre: marks
                .try_into()
                .map_err(|_| "expected exactly two terminal values")?,
        }))
    }
}

fn volume_check(args: &[String]) -> Result<VolumeCheck, String> {
    match args {
        [option, product, volume, sensitivity, specificity, cost] if option == "--check-volume" => {
            Ok(VolumeCheck {
                product: ProductClass::from_value(&Value::str(product)).map_err(|e| e.to_string())?,
                min_ft3_ac: volume.parse().map_err(|_| "expected whole cubic feet per acre")?,
                sensitivity_ppm: sensitivity.parse().map_err(|_| "expected sensitivity in ppm")?,
                specificity_ppm: specificity.parse().map_err(|_| "expected specificity in ppm")?,
                cost_cents_per_acre: cost.parse().map_err(|_| "expected nonnegative cents per acre")?,
            })
        }
        _ => Err("expected --check-volume PRODUCT MIN_FT3_AC SENSITIVITY_PPM SPECIFICITY_PPM COST_CENTS_AC".into()),
    }
}

enum Comparison {
    Fixed,
    Check(VolumeCheck),
    Plan(VolumePlan),
    Range(PriceRange),
}

fn reserve(s: &str) -> Result<CashReserve, String> {
    Ok(CashReserve {
        cents_per_acre: s
            .parse()
            .map_err(|_| "expected a nonnegative cash reserve in cents per acre")?,
    })
}

fn analysis(options: &[String]) -> Result<Comparison, String> {
    match options {
        [] => Ok(Comparison::Fixed),
        [flag, ..] if flag == "--check-volume" => volume_check(options).map(Comparison::Check),
        [flag, budget, rest @ ..] if flag == "--check-budget" => {
            if rest.len() != 12 {
                return Err("expected --check-budget CENTS_AC followed by two --check-volume specifications".into());
            }
            let (one, two) = rest.split_at(6);
            Ok(Comparison::Plan(VolumePlan {
                checks: [volume_check(one)?, volume_check(two)?],
                budget_cents_per_acre: budget
                    .parse()
                    .map_err(|_| "expected nonnegative budget in cents per acre")?,
            }))
        }
        _ => match parse_range(options)? {
            (Some(range), []) => Ok(Comparison::Range(range)),
            _ => Err("expected one price range, one volume check or one budgeted pair".into()),
        },
    }
}

fn survey_request(
    options: &[String],
    funded: bool,
) -> Result<(Comparison, [Option<bool>; 2]), String> {
    let start = options
        .iter()
        .position(|s| s == "--observed")
        .unwrap_or(options.len());
    let request = analysis(&options[..start])?;
    let mut observed = [None, None];
    for chunk in options[start..].chunks(3) {
        let [flag, check, result] = chunk else {
            return Err("expected --observed one|two positive|negative".into());
        };
        if !funded || flag != "--observed" {
            return Err("expected --observed after a funded survey".into());
        }
        let i = match (&request, check.as_str()) {
            (Comparison::Plan(_) | Comparison::Check(_), "one") => 0,
            (Comparison::Plan(_), "two") => 1,
            _ => return Err("observed check must name a supplied check, one or two".into()),
        };
        let positive = match result.as_str() {
            "positive" => true,
            "negative" => false,
            _ => return Err("expected positive or negative check result".into()),
        };
        if observed[i].replace(positive).is_some() {
            return Err("duplicate observed check".into());
        }
    }
    Ok((request, observed))
}

pub fn posterior_comparison(base: &str, file: &str, args: &[String]) -> Result<Value, String> {
    let [flag, id, horizon, a, b, rest @ ..] = args else {
        return Err("expected --stand ID HORIZON REGIME_A REGIME_B".into());
    };
    if flag != "--stand" {
        return Err("expected --stand ID".into());
    }
    let (feedback, rest) = feedback::posterior(rest)?;
    let (cash, rest) = match rest {
        [flag, amount, tail @ ..] if flag == "--cash-reserve" && feedback.is_none() => {
            (Some(reserve(amount)?), tail)
        }
        [flag, ..] if flag == "--cash-reserve" => {
            return Err("expected one opening cash amount in cents per acre".into());
        }
        _ => (None, rest),
    };
    let (analysis, observed) = survey_request(rest, cash.is_some() || feedback.is_some())?;
    if (cash.is_some() || feedback.is_some()) && matches!(analysis, Comparison::Range(_)) {
        return Err("a price range cannot be combined with stand funding".into());
    }
    let assumptions = document(Path::new(file))?;
    let stock = |terms: &Value| match parse_terms(terms)? {
        Terms::Stock(prices) => Ok(prices),
        Terms::Fixed(_) => Err("posterior comparisons require terminal_stock quotes".to_string()),
    };
    let prices = stock(&assumptions)?;
    let root = Path::new(base);
    let stand = StandId::new(id.as_str()).map_err(|e| e.to_string())?;
    let pair =
        fforest_cli::forest::sim_posterior_pair(root, &sim_world(root)?, &stand, horizon, [a, b])
            .map_err(|e| e.detail)?;
    let [left, right] = &pair.projections;
    let funded = |prices: &StockTerms, reserve: CashReserve| {
        match analysis {
            Comparison::Fixed => reserve.compare_posterior(left, right, prices),
            Comparison::Check(test) => {
                test.compare_after(left, right, prices, reserve, observed[0])
            }
            Comparison::Plan(plan) => plan.compare_after(left, right, prices, reserve, observed),
            Comparison::Range(_) => return Err("unexpected funded price range".to_string()),
        }
        .map_err(|e| e.to_string())
    };
    if let Some(request) = feedback {
        request.check_opening(left.as_of)?;
        return request.compare(&assumptions, |terms, reserve| {
            let result = funded(&stock(terms)?, reserve)?;
            Ok(posterior_report(
                pair.source.clone(),
                terms.clone(),
                result,
                None,
            ))
        });
    }
    if let Some(reserve) = cash {
        return Ok(posterior_report(
            pair.source,
            assumptions,
            funded(&prices, reserve)?,
            None,
        ));
    }
    let mut bands = None;
    let comparison = match analysis {
        Comparison::Fixed => compare_posterior(left, right, &prices),
        Comparison::Check(test) => test.compare(left, right, &prices),
        Comparison::Plan(plan) => plan.compare(left, right, &prices),
        Comparison::Range(range) => {
            let (base, rows) =
                posterior_price_bands(left, right, &prices, range.quote, range.low, range.high)
                    .map_err(|e| e.to_string())?;
            bands = Some(range.report(rows));
            Ok(base)
        }
    }
    .map_err(|e| e.to_string())?;
    Ok(posterior_report(
        pair.source,
        assumptions,
        comparison,
        bands,
    ))
}

fn posterior_report(
    source: Value,
    assumptions: Value,
    comparison: Value,
    bands: Option<(&'static str, Value)>,
) -> Value {
    obj([
        (
            "basis",
            Value::str(
                "Sim nominal USD per acre before tax and financing, annual 30/360 discounting",
            ),
        ),
        ("source", source),
        ("terms", assumptions),
        ("comparison", comparison),
    ]
    .into_iter()
    .chain(bands))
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

struct HarvestRequest {
    limits: HarvestLimits,
    low: Option<u64>,
    offers: Vec<CapacityOffer>,
    price_target: Option<HarvestPriceTarget>,
    minimax: bool,
}

fn harvest_limits(args: &[String]) -> Result<HarvestRequest, String> {
    let cubic = |v: &str| {
        v.parse::<u64>()
            .map_err(|_| format!("invalid whole cubic feet {v}"))
    };
    let (low, capacity, mut rest) = match args {
        [flag, n, rest @ ..] if flag == "--annual-cap-ft3" => (None, n, rest),
        [flag, lo, hi, rest @ ..] if flag == "--capacity-range-ft3" => (Some(cubic(lo)?), hi, rest),
        _ => return Err("expected --annual-cap-ft3 N or --capacity-range-ft3 LOW HIGH".into()),
    };
    let mut products = Vec::new();
    let mut separation = Vec::new();
    let mut required_regimes = Vec::new();
    let mut price_target = None;
    let mut minimax = false;
    let mut offers = Vec::new();
    while !rest.is_empty() {
        if let [flag, cap, fee, remaining @ ..] = rest
            && flag == "--capacity-offer"
        {
            if low.is_some() {
                return Err("--capacity-offer requires --annual-cap-ft3".into());
            }
            offers.push(CapacityOffer {
                annual_capacity_ft3: cubic(cap)?,
                upfront_cents: fee
                    .parse()
                    .map_err(|_| format!("invalid upfront cents {fee}"))?,
            });
            rest = remaining;
            continue;
        }
        if !offers.is_empty() || rest[0] == "--capacity-offer" {
            return Err("expected --capacity-offer FT3 UPFRONT_CENTS after harvest limits".into());
        }
        if rest[0] == "--minimax-regret" {
            if minimax {
                return Err("duplicate --minimax-regret".into());
            }
            minimax = true;
            rest = &rest[1..];
            continue;
        }
        if matches!(rest[0].as_str(), "--price-for-pv" | "--price-to-cut") {
            if price_target.is_some() {
                return Err("expected one of --price-for-pv or --price-to-cut".into());
            }
            let (product, goal, ceiling, remaining) = match rest {
                [flag, product, target, ceiling, remaining @ ..] if flag == "--price-for-pv" => (
                    product,
                    HarvestPriceGoal::AtLeastCents(target.parse().map_err(|_| "expected whole-property PV in cents")?),
                    ceiling,
                    remaining,
                ),
                [flag, product, ceiling, remaining @ ..] if flag == "--price-to-cut" => (
                    product, HarvestPriceGoal::BeatRetention, ceiling, remaining,
                ),
                _ => return Err("expected --price-for-pv PRODUCT TARGET_CENTS MAX_CENTS_PER_CCF or --price-to-cut PRODUCT MAX_CENTS_PER_CCF".into()),
            };
            price_target = Some(HarvestPriceTarget {
                product: ProductClass::from_value(&Value::str(product))
                    .map_err(|e| e.to_string())?,
                goal,
                max_cents_per_ccf: ceiling
                    .parse()
                    .map_err(|_| "expected a nonnegative price ceiling in cents per CCF")?,
            });
            rest = remaining;
            continue;
        }
        if rest[0] == "--require-regime" {
            let [_, stand, regime, remaining @ ..] = rest else {
                return Err("expected --require-regime STAND REGIME_ID".into());
            };
            required_regimes.push((
                StandId::new(stand.as_str()).map_err(|e| e.to_string())?,
                RegimeId::from_value(&Value::str(regime)).map_err(|e| e.to_string())?,
            ));
            rest = remaining;
            continue;
        }
        if rest[0] == "--separate-harvest" {
            let [_, first, second, years, remaining @ ..] = rest else {
                return Err("expected --separate-harvest STAND_A STAND_B YEARS".into());
            };
            separation.push(HarvestSeparation {
                first: StandId::new(first.as_str()).map_err(|e| e.to_string())?,
                second: StandId::new(second.as_str()).map_err(|e| e.to_string())?,
                minimum_years: years
                    .parse()
                    .map_err(|_| format!("invalid separation years {years}"))?,
            });
            rest = remaining;
            continue;
        }
        let [flag, year, product, min, max, remaining @ ..] = rest else {
            return Err("expected --flow-ft3 YEAR PRODUCT MIN MAX".into());
        };
        if flag != "--flow-ft3" {
            return Err("expected --flow-ft3 YEAR PRODUCT MIN MAX".into());
        }
        products.push(ProductFlow {
            year: year.parse().map_err(|_| "invalid year offset")?,
            product: ProductClass::from_value(&Value::str(product)).map_err(|e| e.to_string())?,
            minimum_ft3: cubic(min)?,
            maximum_ft3: cubic(max)?,
        });
        rest = remaining;
    }
    Ok(HarvestRequest {
        limits: HarvestLimits {
            annual_capacity_ft3: cubic(capacity)?,
            products,
            separation,
            required_regimes,
        },
        low,
        offers,
        price_target,
        minimax,
    })
}

fn target_key(target: HarvestPriceTarget, updated: bool) -> &'static str {
    match (target.goal, updated) {
        (HarvestPriceGoal::AtLeastCents(_), false) => "price_for_pv",
        (HarvestPriceGoal::AtLeastCents(_), true) => "updated_price_for_pv",
        (HarvestPriceGoal::BeatRetention, false) => "price_to_cut",
        (HarvestPriceGoal::BeatRetention, true) => "updated_price_to_cut",
    }
}

fn target_report(
    pairs: &[MappedPair<'_>],
    limits: &HarvestLimits,
    funding: Option<PropertyFunding>,
    offers: &[CapacityOffer],
    target: HarvestPriceTarget,
    revised: Option<&StockTerms>,
    max_nodes: u64,
) -> Result<Value, String> {
    let threshold = price_for_pv(pairs, limits, funding, offers, target, revised, max_nodes)
        .map_err(|e| e.to_string())?;
    let choice = |s: PriceDecision| {
        obj([
            (
                "annual_capacity_ft3",
                s.offer.annual_capacity_ft3.to_value(),
            ),
            (
                "upfront_cents",
                i128::from(s.offer.upfront_cents).to_value(),
            ),
            (
                "required_opening_cents",
                s.required_opening_cents.to_value(),
            ),
            ("net_pv_cents", s.net_pv_cents.to_value()),
            ("net_pv_floor_cents", s.net_pv_floor_cents.to_value()),
            ("removes_product", s.removes_product.to_value()),
            ("assignments", schedule_assignments(&s.assignments)),
        ])
    };
    let trial = |t: PriceTrial| {
        obj([
            ("cents_per_ccf", t.cents_per_ccf.to_value()),
            ("meets_goal", t.meets_goal.to_value()),
            (
                "gain_vs_retention_cents",
                t.gain_vs_retention_cents.to_value(),
            ),
            ("selected", t.selected.map_or(Value::Null, choice)),
        ])
    };
    let status = if target.goal == HarvestPriceGoal::BeatRetention && threshold.retention.is_none()
    {
        "no_feasible_retention_plan"
    } else if threshold.minimum.is_some() {
        "target_met"
    } else if target.goal == HarvestPriceGoal::BeatRetention {
        "no_improvement_at_ceiling"
    } else if threshold
        .last_miss
        .as_ref()
        .is_some_and(|t| t.selected.is_some())
    {
        "below_target_at_ceiling"
    } else {
        "no_feasible_plan_at_ceiling"
    };
    let mut fields = vec![
        ("status", Value::str(status)),
        ("product", target.product.to_value()),
        ("max_cents_per_ccf", target.max_cents_per_ccf.to_value()),
        ("funding_checked", funding.is_some().to_value()),
        ("minimum", threshold.minimum.map_or(Value::Null, trial)),
        ("last_miss", threshold.last_miss.map_or(Value::Null, trial)),
        ("evaluations", threshold.evaluations.to_value()),
        ("search_nodes", threshold.search_nodes.to_value()),
    ];
    fields.push(match target.goal {
        HarvestPriceGoal::AtLeastCents(amount) => ("target_cents", amount.to_value()),
        HarvestPriceGoal::BeatRetention => {
            ("retention", threshold.retention.map_or(Value::Null, choice))
        }
    });
    Ok(obj(fields))
}

fn schedule_assignments(choices: &[(StandId, RegimeId, Digest32)]) -> Value {
    Value::Array(
        choices
            .iter()
            .map(|(stand, regime, column)| {
                obj([
                    ("stand", stand.to_value()),
                    ("regime", regime.to_value()),
                    ("column", column.to_value()),
                ])
            })
            .collect(),
    )
}

fn plan_report(plan: &HarvestPlan) -> Result<Value, String> {
    use fforest_core::money::{
        RoundingRule,
        wide::{WideFrac, WorkBudget},
    };
    use fforest_market::regime::rows::Method;
    let mut work = WorkBudget::default();
    let mut flows = |allocation: &HarvestAllocation| -> Result<Value, String> {
        allocation
            .flows
            .iter()
            .map(|row| {
                let used = row
                    .total_ft3
                    .mul(&WideFrac::integer(1000), &mut work)
                    .map_err(|e| e.to_string())?;
                let round =
                    |rule, work: &mut WorkBudget| used.round(rule, work).map_err(|e| e.to_string());
                Ok(obj([
                    ("at", row.at.to_value()),
                    ("year", row.year.to_value()),
                    ("product", row.product.to_value()),
                    ("minimum_ft3", row.minimum_ft3.to_value()),
                    ("maximum_ft3", row.maximum_ft3.to_value()),
                    (
                        "used_thousandths_ft3_floor",
                        round(RoundingRule::Floor, &mut work)?.to_value(),
                    ),
                    (
                        "used_thousandths_ft3_ceiling",
                        round(RoundingRule::Ceiling, &mut work)?.to_value(),
                    ),
                    ("within_limits", row.within_limits.to_value()),
                ]))
            })
            .collect::<Result<Vec<_>, String>>()
            .map(Value::Array)
    };
    let selected = if let Some(s) = &plan.selected {
        let method = match s.method {
            Method::Independent => "independent",
            Method::ExactSearch => "exact_search",
        };
        obj([
            ("method", Value::str(method)),
            ("assignments", schedule_assignments(&s.assignments)),
            ("pv_cents", s.allocation.pv_cents.to_value()),
            ("flows", flows(&s.allocation)?),
        ])
    } else {
        Value::Null
    };
    let mut fields = vec![
        (
            "status",
            Value::str(if plan.selected.is_some() {
                "optimal_for_offered_pairs"
            } else {
                "infeasible_for_offered_pairs"
            }),
        ),
        ("all_a_feasible", plan.all_a_feasible.to_value()),
        ("all_b_feasible", plan.all_b_feasible.to_value()),
        ("independent_pv_cents", plan.independent.pv_cents.to_value()),
        ("independent_flows", flows(&plan.independent)?),
        ("search_nodes", plan.search_nodes.to_value()),
        ("selected", selected),
    ];
    if !plan.required_regimes.is_empty() {
        let required = plan
            .required_regimes
            .iter()
            .map(|(id, regime)| obj([("stand", id.to_value()), ("regime", regime.to_value())]));
        fields.push(("required_regimes", Value::Array(required.collect())));
    }
    if !plan.independent.separation.is_empty() {
        let checks = plan
            .independent
            .separation
            .iter()
            .enumerate()
            .map(|(i, check)| {
                obj([
                    ("first", check.rule.first.to_value()),
                    ("second", check.rule.second.to_value()),
                    ("minimum_years", check.rule.minimum_years.to_value()),
                    ("independent_within_limits", check.within_limits.to_value()),
                    (
                        "selected_within_limits",
                        plan.selected
                            .as_ref()
                            .map(|s| s.allocation.separation[i].within_limits)
                            .to_value(),
                    ),
                ])
            });
        fields.push(("separation", Value::Array(checks.collect())));
    }
    Ok(obj(fields))
}

fn capacity_report(
    bands: &[fforest_market::value::stand_cash::CapacityBand],
    funded: bool,
) -> Value {
    Value::Array(
        bands
            .iter()
            .map(|band| {
                let mut row = vec![
                    ("first_ft3", band.first_ft3.to_value()),
                    ("last_ft3", band.last_ft3.to_value()),
                    ("pv_cents", band.pv_cents.to_value()),
                    ("assignments", schedule_assignments(&band.assignments)),
                ];
                if funded {
                    row.push(("required_cents", band.required_cents.to_value()));
                }
                obj(row)
            })
            .collect(),
    )
}

fn offer_report(menu: CapacityMenu, opening: Option<Value>) -> Value {
    let identify = |offer: CapacityOffer| {
        [
            ("annual_capacity_ft3", offer.annual_capacity_ft3.to_value()),
            ("upfront_cents", i128::from(offer.upfront_cents).to_value()),
        ]
    };
    let alternatives = menu
        .alternatives
        .into_iter()
        .map(|(offer, outcome)| {
            let mut fields = identify(offer).to_vec();
            let status = match outcome {
                OfferOutcome::BelowFloorAfterFee => "below_floor_after_fee",
                OfferOutcome::NoFundedSchedule => "no_funded_schedule",
                OfferOutcome::Funded {
                    required_cents,
                    net_pv_cents,
                    gain_vs_base_cents,
                } => {
                    fields.extend([
                        ("required_cents", required_cents.to_value()),
                        ("net_pv_cents", net_pv_cents.to_value()),
                        ("gain_vs_base_cents", gain_vs_base_cents.to_value()),
                    ]);
                    "funded"
                }
            };
            fields.push(("status", Value::str(status)));
            obj(fields)
        })
        .collect();
    let selected = menu.selected.map_or(Value::Null, |choice| {
        let mut fields = identify(choice.offer).to_vec();
        fields.push(("assignments", schedule_assignments(&choice.assignments)));
        fields.push(("cash", choice.cash.report));
        obj(fields)
    });
    let mut fields = vec![
        ("alternatives", Value::Array(alternatives)),
        ("selected", selected),
    ];
    if let Some(rows) = opening {
        fields.push(("opening_range", rows));
    }
    obj(fields)
}

#[derive(Default)]
struct OpeningReports {
    base: Option<Value>,
    offers: Option<Value>,
}

fn funded_report(
    funded: fforest_market::value::stand_cash::FundedHarvest,
    budget: fforest_market::value::stand_cash::PropertyFunding,
    range: OpeningReports,
) -> Result<Value, String> {
    let mut fields = vec![
        ("plan", plan_report(&funded.plan)?),
        ("cash", funded.cash.map_or(Value::Null, |cash| cash.report)),
        ("impossible_at", funded.impossible_at.to_value()),
        ("opening_cents", i128::from(budget.opening_cents).to_value()),
        ("floor_cents", i128::from(budget.floor_cents).to_value()),
    ];
    if let Some(rows) = range.base {
        fields.push(("opening_range", rows));
    }
    if let Some(menu) = funded.capacity_offers {
        fields.push(("capacity_offers", offer_report(menu, range.offers)));
    }
    if let Some(bands) = funded.capacity_range {
        fields.push(("capacity_range", capacity_report(&bands, true)));
        let quote = funded.capacity_upgrade.map_or(Value::Null, |q| {
            obj([
                (
                    "max_upfront_cents",
                    i128::from(q.max_upfront_cents).to_value(),
                ),
                (
                    "remaining_opening_cents",
                    i128::from(q.remaining_opening_cents).to_value(),
                ),
                ("required_cents", q.required_cents.to_value()),
                ("net_gain_cents", q.net_gain_cents.to_value()),
                ("assignments", schedule_assignments(&q.assignments)),
            ])
        });
        fields.push(("capacity_upgrade", quote));
    }
    Ok(obj(fields))
}

fn opening_report(
    pairs: &[MappedPair<'_>],
    limits: &HarvestLimits,
    floor_cents: u64,
    ranges: FundingRanges<'_>,
    prices: Option<&StockTerms>,
    max_nodes: u64,
) -> Result<OpeningReports, String> {
    use fforest_market::value::stand_cash::{PropertyFunding, offer_opening_bands, opening_bands};
    let Some((low, opening_cents)) = ranges.opening else {
        return Ok(OpeningReports::default());
    };
    let upper = PropertyFunding {
        opening_cents,
        floor_cents,
    };
    let bands =
        opening_bands(pairs, limits, upper, low, prices, max_nodes).map_err(|e| e.to_string())?;
    let rows = bands
        .into_iter()
        .map(|b| {
            obj([
                ("first_cents", i128::from(b.first_cents).to_value()),
                ("last_cents", i128::from(b.last_cents).to_value()),
                ("pv_cents", b.pv_cents.to_value()),
                ("assignments", schedule_assignments(&b.assignments)),
            ])
        })
        .collect();
    let offers = if let CapacityStudy::Offers(bids) = ranges.capacity {
        let bands = offer_opening_bands(pairs, limits, upper, low, prices, bids, max_nodes)
            .map_err(|e| e.to_string())?;
        Some(Value::Array(
            bands
                .into_iter()
                .map(|band| {
                    let selection = band.selected.map_or(Value::Null, |s| {
                        obj([
                            (
                                "annual_capacity_ft3",
                                s.offer.annual_capacity_ft3.to_value(),
                            ),
                            (
                                "upfront_cents",
                                i128::from(s.offer.upfront_cents).to_value(),
                            ),
                            (
                                "required_opening_cents",
                                i128::from(s.required_opening_cents).to_value(),
                            ),
                            ("net_pv_cents", s.net_pv_cents.to_value()),
                            ("assignments", schedule_assignments(&s.assignments)),
                        ])
                    });
                    obj([
                        ("first_cents", i128::from(band.first_cents).to_value()),
                        ("last_cents", i128::from(band.last_cents).to_value()),
                        ("selected", selection),
                    ])
                })
                .collect(),
        ))
    } else {
        None
    };
    Ok(OpeningReports {
        base: Some(Value::Array(rows)),
        offers,
    })
}

fn property_funding(
    file: &str,
) -> Result<fforest_market::value::stand_cash::PropertyFunding, String> {
    let v = document(Path::new(file))?;
    require_fields(
        &v,
        &["version", "unit", "scope", "opening_cents", "floor_cents"],
    )
    .map_err(|e| e.to_string())?;
    if field(&v, "version")?.as_int() != Some(1)
        || field(&v, "unit")?.as_str() != Some("USD@v0")
        || field(&v, "scope")?.as_str() != Some("Sim property")
    {
        return Err("expected version 1 Sim property funding in USD@v0 cents".into());
    }
    let cents = |key| {
        field(&v, key)?
            .as_int()
            .and_then(|n| u64::try_from(n).ok())
            .ok_or_else(|| format!("{key} must be whole nonnegative property cents"))
    };
    Ok(fforest_market::value::stand_cash::PropertyFunding {
        opening_cents: cents("opening_cents")?,
        floor_cents: cents("floor_cents")?,
    })
}

#[test]
fn property_budget_rejects_wrong_basis_or_loss_of_precision() {
    let scratch = crate::support::TestDir::new("property-budget");
    let path = scratch.path().join("funding.json");
    let valid = include_str!("funding.json");
    let parse = |data: &str| {
        fs::write(&path, data).unwrap();
        property_funding(path.to_str().unwrap())
    };
    let terms = parse(valid).unwrap();
    assert_eq!((terms.opening_cents, terms.floor_cents), (2000, 100));
    assert_eq!(
        parse(&valid.replace("2000", "18446744073709551615"))
            .unwrap()
            .opening_cents,
        u64::MAX
    );
    for (key, bad) in [
        ("Sim property", "Sim per acre"),
        ("USD@v0", "USD@v1"),
        ("2000", "-1"),
        ("100", "-1"),
        ("2000", "0.01"),
        ("2000", "\"2000\""),
        ("2000", "18446744073709551616"),
        ("version\":1", "version\":2"),
        ("100,", "100,\"floor_cents\":100,"),
        ("100,", "100,\"other\":1,"),
    ] {
        let invalid = valid.replace(key, bad);
        assert_ne!(invalid, valid);
        assert!(parse(&invalid).is_err(), "{invalid}");
    }
}

#[derive(Default, Clone, Copy)]
struct FundingRanges<'a> {
    capacity: CapacityStudy<'a>,
    opening: Option<(u64, u64)>,
    price_target: Option<HarvestPriceTarget>,
    minimax: bool,
}

fn has_capacity(args: &[String]) -> bool {
    args.first()
        .is_some_and(|s| matches!(s.as_str(), "--annual-cap-ft3" | "--capacity-range-ft3"))
}

pub fn compare_ownership(base: &str, file: &str, args: &[String]) -> Result<Value, String> {
    let [horizon, regime_a, regime_b, options @ ..] = args else {
        return Err("expected HORIZON REGIME_A REGIME_B".into());
    };
    let (opening_range, options) = match options {
        [rest @ .., flag, low, high] if flag == "--opening-range-cents" => {
            let cents = |s: &str| {
                s.parse::<u64>()
                    .map_err(|_| format!("invalid opening cents {s}"))
            };
            let (low, high) = (cents(low)?, cents(high)?);
            if low > high {
                return Err("opening range starts above its end".into());
            }
            (Some((low, high)), rest)
        }
        _ => (None, options),
    };
    let (funding, options) = match options {
        [rest @ .., flag, path]
            if flag == "--property-funding"
                && (has_capacity(rest)
                    || rest.first().is_some_and(|s| s == "--settlement-feedback")) =>
        {
            (Some(property_funding(path)?), rest)
        }
        _ => (None, options),
    };
    if opening_range.is_some() && funding.is_none() {
        return Err("expected --property-funding FILE before --opening-range-cents".into());
    }
    let (observations, options) = match options {
        [flag, file, source, snapshot, rules, at, rest @ ..]
            if flag == "--settlement-feedback" && source == "--settlement-source" =>
        {
            if funding.is_none() || !has_capacity(rest) {
                return Err(
                    "expected a capacity and --property-funding FILE with --settlement-source"
                        .into(),
                );
            }
            (
                Some(feedback::verified_sample(file, snapshot, rules, at)?),
                rest,
            )
        }
        [flag, file, rest @ ..]
            if flag == "--settlement-feedback"
                && (rest.first().is_some_and(|s| s == "--annual-cap-ft3")
                    || (funding.is_some() && has_capacity(rest))) =>
        {
            let source = obj([("mode", Value::str("caller_selected"))]);
            (Some((document(Path::new(file))?, source)), rest)
        }
        [flag, ..] if flag == "--settlement-feedback" => {
            return Err(
                "expected --settlement-feedback SETTLEMENTS.json --annual-cap-ft3 N".into(),
            );
        }
        _ => (None, options),
    };
    let scheduling = has_capacity(options);
    let limits = scheduling.then(|| harvest_limits(options)).transpose()?;
    if limits.as_ref().is_some_and(|r| r.minimax) && (funding.is_none() || observations.is_none()) {
        return Err(
            "--minimax-regret requires --settlement-feedback and --property-funding".into(),
        );
    }
    if funding.is_none() && limits.as_ref().is_some_and(|r| !r.offers.is_empty()) {
        return Err("--capacity-offer requires --property-funding FILE".into());
    }
    let (range, extra) = parse_range(if scheduling { &[] } else { options })?;
    if !extra.is_empty() {
        return Err("expected at most one price range after the two regimes".into());
    }
    let assumptions = document(Path::new(file))?;
    field(&assumptions, "terminal_stock")?;
    let world = sim_world(Path::new(base))?;
    let inventory = inventory_report(base, &world, None)?;
    if let Some((_, source)) = &observations
        && let Some(at) = source.get("cutoff")
        && ForestTime::from_value(at).map_err(|e| e.to_string())?
            > super::cut_time(Path::new(base), field(&inventory, "evidence_cut")?)?
    {
        return Err("settlement cutoff exceeds the inventory cut".into());
    }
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
    let mut fields = Vec::new();
    let result = if let Some(HarvestRequest {
        limits,
        low,
        offers,
        price_target,
        minimax,
    }) = limits
    {
        let plan = if let Some(low) = low {
            let (plan, bands) =
                capacity_bands(&pairs, &limits, low, 100_000).map_err(|e| e.to_string())?;
            fields.push(("capacity_range", capacity_report(&bands, false)));
            plan
        } else {
            plan_mapped(&pairs, &limits, 100_000).map_err(|e| e.to_string())?
        };
        if let Some(target) = price_target {
            fields.push((
                target_key(target, false),
                target_report(&pairs, &limits, funding, &offers, target, None, 100_000)?,
            ));
        }
        if let Some(budget) = funding {
            let replay = plan
                .selected
                .as_ref()
                .map(|winner| {
                    fforest_market::value::stand_cash::pooled_cash(
                        &pairs,
                        &winner.assignments,
                        budget,
                    )
                    .map(|cash| cash.report)
                    .map_err(|e| e.to_string())
                })
                .transpose()?;
            fields.push(("physical_plan_cash", replay.unwrap_or(Value::Null)));
            let capacity = if let Some(low) = low {
                CapacityStudy::Range(low)
            } else if offers.is_empty() {
                CapacityStudy::Fixed
            } else {
                CapacityStudy::Offers(&offers)
            };
            let ranges = FundingRanges {
                capacity,
                opening: opening_range,
                price_target,
                minimax,
            };
            let funded = if let Some((input, source)) = observations {
                let (prior, change) = feedback::funded_replan(
                    &pairs,
                    &limits,
                    budget,
                    &assumptions,
                    &input,
                    ranges,
                    100_000,
                )?;
                fields.push(("settlement_source", source));
                fields.push(("settlement_feedback", change));
                prior
            } else {
                plan_funded_study(&pairs, &limits, budget, capacity, 100_000)
                    .map_err(|e| e.to_string())?
            };
            let rows = opening_report(&pairs, &limits, budget.floor_cents, ranges, None, 100_000)?;
            fields.push(("funded_harvest", funded_report(funded, budget, rows)?));
        } else if let Some((input, _)) = observations {
            fields.push((
                "settlement_feedback",
                feedback::replan(&pairs, &limits, &plan, &assumptions, &input, price_target)?,
            ));
        }
        fields.push(("harvest_plan", plan_report(&plan)?));
        plan.comparison
    } else if let Some(range) = range {
        let (result, bands) = mapped_price_bands(&pairs, range.quote, range.low, range.high)
            .map_err(|e| e.to_string())?;
        let mut rows = Vec::with_capacity(bands.len());
        for band in bands {
            let delta = |[a, b]: [i128; 2]| a.checked_sub(b).ok_or("ownership difference overflow");
            rows.push(band_row(
                band.first.cents_per_ccf,
                band.last.cents_per_ccf,
                ["a_minus_b_at_low_cents", "a_minus_b_at_high_cents"],
                delta(band.first.pv_cents)?,
                delta(band.last.pv_cents)?,
            ));
        }
        fields.push(range.report(rows));
        result
    } else {
        compare_mapped(&pairs).map_err(|e| e.to_string())?
    };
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
    fields.extend([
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
    ]);
    Ok(obj(fields))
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

struct PriceRange {
    quote: MappedQuote,
    low: u64,
    high: u64,
}

impl PriceRange {
    fn report(self, rows: Vec<Value>) -> (&'static str, Value) {
        let (key, product) = match self.quote {
            MappedQuote::Removal(p) => ("price_range", p),
            MappedQuote::Closing(p) => ("stock_price_range", p),
            MappedQuote::Shared(p) => ("shared_price_range", p),
        };
        (
            key,
            obj([
                ("product", product.to_value()),
                ("bands", Value::Array(rows)),
            ]),
        )
    }
}

fn parse_range(args: &[String]) -> Result<(Option<PriceRange>, &[String]), String> {
    let Some(flag) = args.first().filter(|s| s.starts_with('-')) else {
        return Ok((None, args));
    };
    let select = match flag.as_str() {
        "--price-range" => MappedQuote::Removal,
        "--stock-price-range" => MappedQuote::Closing,
        "--shared-price-range" => MappedQuote::Shared,
        _ => return Err(format!("unknown price option {flag}")),
    };
    let [_, product, low, high, rest @ ..] = args else {
        return Err(format!("expected {flag} PRODUCT LOW_CENTS HIGH_CENTS"));
    };
    let product = ProductClass::from_value(&Value::str(product)).map_err(|e| e.to_string())?;
    let cents = |s: &str| {
        s.parse::<u64>()
            .map_err(|_| format!("expected nonnegative cents per CCF, got {s}"))
    };
    let (low, high) = (cents(low)?, cents(high)?);
    if low > high {
        return Err("price range starts above its end".into());
    }
    Ok((
        Some(PriceRange {
            quote: select(product),
            low,
            high,
        }),
        rest,
    ))
}

fn band_row(low: u64, high: u64, [low_key, high_key]: [&str; 2], first: i128, last: i128) -> Value {
    let higher = match first.cmp(&0) {
        Ordering::Greater => "a",
        Ordering::Less => "b",
        Ordering::Equal => "equal",
    };
    obj([
        ("low_cents_per_ccf", low.to_value()),
        ("high_cents_per_ccf", high.to_value()),
        ("higher_pv", Value::str(higher)),
        (low_key, first.to_value()),
        (high_key, last.to_value()),
    ])
}

fn price_range(
    a: &StandPath,
    b: &StandPath,
    terms: &StandTerms,
    stock: Option<&StockMarks>,
    range: PriceRange,
) -> Result<(&'static str, Value), String> {
    let bands = match (stock, range.quote) {
        (Some(marks), quote) => marks.quote_bands(a, b, terms, quote, range.low, range.high),
        (None, MappedQuote::Removal(p)) => stand_price_bands(a, b, terms, p, range.low, range.high),
        (None, MappedQuote::Closing(_)) => {
            return Err("--stock-price-range requires terminal_stock".into());
        }
        (None, MappedQuote::Shared(_)) => {
            return Err("--shared-price-range requires terminal_stock".into());
        }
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
        rows.push(band_row(
            band.first.cents_per_ccf,
            band.last.cents_per_ccf,
            [
                "a_minus_b_at_low_cents_per_acre",
                "a_minus_b_at_high_cents_per_acre",
            ],
            diff(band.first)?,
            diff(band.last)?,
        ));
    }
    Ok(range.report(rows))
}

pub fn compare(base: &str, file: &str, args: &[String]) -> Result<Value, String> {
    let (feedback, args) = feedback::split(args)?;
    let (range, funding, columns) = match args {
        _ if feedback.is_some() => (None, None, args),
        [flag, amount, rest @ ..] if flag == "--cash-reserve" => {
            (None, Some(reserve(amount)?), rest)
        }
        [flag] if flag == "--cash-reserve" => return Err("expected --cash-reserve CENTS_AC".into()),
        _ => {
            let (range, rest) = parse_range(args)?;
            (range, None, rest)
        }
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
    let assumptions = document(Path::new(file))?;
    if let Some(request) = feedback {
        return request.compare(&assumptions, |prices, reserve| {
            saved_report(&left_stand, &right_stand, prices, Some(reserve), None)
        });
    }
    saved_report(&left_stand, &right_stand, &assumptions, funding, range)
}

fn saved_report(
    left_stand: &ProjectedStand,
    right_stand: &ProjectedStand,
    assumptions: &Value,
    funding: Option<CashReserve>,
    range: Option<PriceRange>,
) -> Result<Value, String> {
    let a = &left_stand.path;
    let b = &right_stand.path;
    let (terms, stock) = terms(
        assumptions,
        [
            (a.column, left_stand.closing),
            (b.column, right_stand.closing),
        ],
    )?;
    let ([left, right], reserve_report) = if let Some(r) = funding {
        let (values, report) = r
            .value_pair(a, b, &terms, stock.as_ref())
            .map_err(|e| e.to_string())?;
        (values, Some(("cash_reserve", report)))
    } else {
        let values = match &stock {
            Some(marks) => marks.value_pair(a, b, &terms),
            None => value_stand_pair(a, b, &terms),
        }
        .map_err(|e| e.to_string())?;
        (values, None)
    };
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
        ("basis", left_stand.basis.clone()),
        ("terms", terms.declaration()),
        ("a", report(a, left, left_stand.validity.clone())?),
        ("b", report(b, right, right_stand.validity.clone())?),
        ("a_minus_b_pv_cents_per_acre", diff.to_value()),
    ];
    fields.extend(reserve_report);
    if let Some(marks) = &stock {
        fields.push(("terminal_stock", marks.declaration()));
    }
    if let Some(range) = range {
        fields.push(price_range(a, b, &terms, stock.as_ref(), range)?);
    }
    Ok(obj(fields))
}
