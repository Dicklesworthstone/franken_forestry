//! Explain signed operating cash without updating a rate or changing a cut.
use super::*;
use fforest_core::money::wide::WideError;
use fforest_market::value::stand_cash::{PropertyFunding, dated_property_cash};

pub fn settlement_variance(
    forecast: &str,
    snapshot: &str,
    args: &[String],
) -> Result<Value, String> {
    let [policy, at] = args else {
        return Err("expected variance rules and cutoff".into());
    };
    compare(
        &document(Path::new(forecast))?,
        &document(Path::new(snapshot))?,
        &document(Path::new(policy))?,
        ForestTime::from_micros(at.parse().map_err(|_| "invalid cutoff")?),
    )
}

fn add(sum: &mut i128, n: i128) -> Result<(), String> {
    *sum = sum.checked_add(n).ok_or("variance overflow")?;
    Ok(())
}

fn neg(n: i128) -> Result<i128, String> {
    n.checked_neg().ok_or_else(|| "variance overflow".into())
}

struct Amount {
    kind: Activity,
    units: i128,
    cents: i128,
    date: ForestTime,
}

impl Amount {
    fn label(&self) -> String {
        match &self.kind {
            Activity::Thin => "thin".into(),
            Activity::Plant => "plant".into(),
            Activity::Carry => "carry".into(),
            Activity::Stumpage(p) => format!("stumpage.{p}"),
        }
    }

    fn read(row: &Value, date: ForestTime) -> Result<Self, String> {
        let kind = Activity::parse(row)?;
        Ok(Self {
            units: i128::from(read::<u64>(row, kind.unit())?),
            cents: cents(text(row, "amount")?)?,
            kind,
            date,
        })
    }
}

// Compare exact implied rates. Round each reported component once. Keep
// the difference from the signed cash delta as a visible rounding residual.
fn components(old: &Amount, units: i128, actual: i128) -> Result<[i128; 3], WideError> {
    let mut work = WorkBudget::default();
    let frac = WideFrac::integer;
    let old_rate = frac(old.cents).div(&frac(old.units), &mut work)?;
    let new_rate = frac(actual).div(&frac(units), &mut work)?;
    let price = new_rate.sub(&old_rate, &mut work)?;
    let exposure = frac(units - old.units);
    let mut product = |a: &WideFrac, b: &WideFrac| {
        a.mul(b, &mut work)?
            .round(RoundingRule::HalfEven, &mut work)
    };
    Ok([
        product(&exposure, &old_rate)?,
        product(&frac(old.units), &price)?,
        product(&exposure, &price)?,
    ])
}

#[derive(Default)]
struct Day {
    planned: i128,
    realized: i128,
    repriced: i128,
    timing: i128,
    unmatched: i128,
}

struct Forecast {
    amount: Amount,
    parts: BTreeSet<String>,
}

fn array<'a>(doc: &'a Value, key: &str) -> Result<&'a [Value], String> {
    field(doc, key)?
        .as_array()
        .filter(|v| (1..=4096).contains(&v.len()))
        .ok_or_else(|| format!("expected 1 to 4096 {key}"))
}

pub(super) fn compare(
    forecast: &Value,
    snapshot: &Value,
    policy: &Value,
    cut: ForestTime,
) -> Result<Value, String> {
    require_fields(policy, &["forecast_sha256", "rules"]).map_err(|e| e.to_string())?;
    require_fields(
        forecast,
        &[
            "scope",
            "population",
            "authority",
            "geography",
            "fa_unit",
            "fa_revision",
            "cutoff",
            "opening_cents",
            "floor_cents",
            "lines",
        ],
    )
    .map_err(|e| e.to_string())?;
    let decision = read::<ForestTime>(forecast, "cutoff")?;
    if digest(forecast)? != text(policy, "forecast_sha256")?
        || decision >= cut
        || text(forecast, "scope")? != "Sim"
        || text(forecast, "fa_unit")? != "USD@v0"
        || text(forecast, "fa_revision")? != FA_PIN_REVISION
    {
        return Err("expected a frozen earlier Sim forecast in USD@v0".into());
    }
    let funding = PropertyFunding {
        opening_cents: read(forecast, "opening_cents")?,
        floor_cents: read(forecast, "floor_cents")?,
    };
    let mut kinds = BTreeSet::new();
    let mut actual = BTreeMap::new();
    let mut reasons = BTreeMap::new();
    let mut sample_pins = Vec::new();
    let rules = array(policy, "rules")?;
    let start = read::<ForestTime>(&rules[0], "from")?;
    for rule in rules {
        for k in ["authority", "population", "geography"] {
            if text(forecast, k)? != text(rule, k)? {
                return Err("different forecast population".into());
            }
        }
        if start <= decision
            || start != read::<ForestTime>(rule, "from")?
            || !kinds.insert(Activity::kind(rule)?)
        {
            return Err("non-prospective, inconsistent or duplicate comparison group".into());
        }
        let sample = prepare(snapshot, rule, cut)?;
        sample_pins.push(Value::str(digest(&sample)?));
        let mut dates = BTreeMap::new();
        for v in field(&sample, "coverage")?
            .as_array()
            .ok_or("missing coverage")?
        {
            let id = text(v, "occurrence")?.to_owned();
            let reason = text(v, "reason")?.to_owned();
            if reason == "included" {
                dates.insert(id, read::<ForestTime>(v, "effective_at")?);
            } else {
                reasons.insert(id, reason);
            }
        }
        let rows = field(&sample, "settlements")?;
        if rows != &Value::Null {
            for row in array(rows, "rows")? {
                let id = text(row, "id")?;
                let at = *dates.get(id).ok_or("missing effective date")?;
                if actual
                    .insert(id.to_owned(), Amount::read(row, at)?)
                    .is_some()
                {
                    return Err("overlapping outcome groups".into());
                }
            }
        }
    }
    let mut jobs = BTreeMap::new();
    let mut claims = BTreeMap::<String, usize>::new();
    let mut forecasts = Vec::new();
    let mut n_parts = 0;
    for line in array(forecast, "lines")? {
        require_fields(line, &["row", "at", "occurrences"]).map_err(|e| e.to_string())?;
        let row = field(line, "row")?;
        forecasts.push(row.clone());
        let amount = Amount::read(row, read(line, "at")?)?;
        if amount.date < start || amount.date > cut || !kinds.contains(&amount.kind) {
            return Err("forecast outside comparable population".into());
        }
        let mut parts = BTreeSet::new();
        for part in array(line, "occurrences")? {
            let id = part
                .as_str()
                .filter(|s| {
                    !s.is_empty()
                        && s.trim() == *s
                        && s.len() <= 128
                        && !s.chars().any(char::is_control)
                })
                .ok_or("invalid split occurrence")?;
            n_parts += 1;
            if n_parts > 4096 || !parts.insert(id.to_owned()) {
                return Err("too many parts or duplicate split".into());
            }
            *claims.entry(id.to_owned()).or_default() += 1;
        }
        jobs.insert(text(row, "id")?, Forecast { amount, parts });
    }
    // Includes duplicate IDs, exposure, amount sign and exact FA rendering.
    pools(&settlements(forecasts))?;

    let mut days = BTreeMap::<ForestTime, Day>::new();
    let mut consumed = BTreeSet::new();
    let mut planned = Vec::new();
    let mut realized = Vec::new();
    let mut details = Vec::new();
    let mut by_activity = BTreeMap::<String, [i128; 2]>::new();
    let mut counts = BTreeMap::<String, u64>::new();
    for (id, job) in jobs {
        let old = job.amount;
        let date = old.date;
        add(
            &mut by_activity.entry(old.label()).or_default()[0],
            old.cents,
        )?;
        add(&mut days.entry(date).or_default().planned, old.cents)?;
        planned.push((date, old.cents));
        let mut issue = None;
        let mut quantity = 0;
        let mut paid = 0;
        for part in &job.parts {
            if claims[part] > 1 {
                issue = Some("ambiguous");
                break;
            }
            match actual.get(part) {
                Some(v) if v.kind == old.kind => {
                    add(&mut quantity, v.units)?;
                    add(&mut paid, v.cents)?;
                }
                Some(_) => {
                    issue = Some("other_activity_or_product");
                    break;
                }
                None => {
                    issue = Some(reasons.get(part).map_or("missing", String::as_str));
                    break;
                }
            }
        }
        let reason = issue.unwrap_or("matched");
        *counts.entry(reason.to_owned()).or_default() += 1;
        let components = if issue.is_some() {
            add(
                &mut days.entry(date).or_default().unmatched,
                neg(old.cents)?,
            )?;
            Value::Null
        } else {
            let [volume, price, interaction] =
                components(&old, quantity, paid).map_err(|e| e.to_string())?;
            let change = paid.checked_sub(old.cents).ok_or("variance overflow")?;
            let mut residual = change;
            for v in [volume, price, interaction] {
                add(&mut residual, neg(v)?)?;
            }
            add(&mut days.entry(date).or_default().repriced, change)?;
            for part in &job.parts {
                let v = &actual[part];
                consumed.insert(part.clone());
                if v.date != date {
                    add(&mut days.entry(date).or_default().timing, neg(v.cents)?)?;
                    add(&mut days.entry(v.date).or_default().timing, v.cents)?;
                }
            }
            obj([
                ("actual_cents", paid.to_value()),
                ("actual_units", quantity.to_value()),
                ("exposure_cents", volume.to_value()),
                ("rate_cents", price.to_value()),
                ("interaction_cents", interaction.to_value()),
                ("rounding_cents", residual.to_value()),
                ("change_cents", change.to_value()),
            ])
        };
        details.push(obj([
            ("forecast_id", Value::str(id)),
            ("activity", Value::str(old.label())),
            ("unit", Value::str(old.kind.unit())),
            ("planned_at", date.to_value()),
            ("forecast_cents", old.cents.to_value()),
            ("forecast_units", old.units.to_value()),
            ("reason", Value::str(reason)),
            ("components", components),
            (
                "occurrences",
                Value::Array(job.parts.into_iter().map(Value::str).collect()),
            ),
        ]));
    }
    let mut unmatched = Vec::new();
    let mut resolved = Vec::new();
    for (id, v) in actual {
        add(&mut by_activity.entry(v.label()).or_default()[1], v.cents)?;
        let day = days.entry(v.date).or_default();
        add(&mut day.realized, v.cents)?;
        realized.push((v.date, v.cents));
        if !consumed.contains(&id) {
            add(&mut day.unmatched, v.cents)?;
        }
        let dest = if consumed.contains(&id) {
            &mut resolved
        } else {
            &mut unmatched
        };
        dest.push(obj([
            ("occurrence", Value::str(id)),
            ("activity", Value::str(v.label())),
            ("at", v.date.to_value()),
            ("units", v.units.to_value()),
            ("cents", v.cents.to_value()),
        ]));
    }
    let mut trace = Vec::new();
    let (mut total, mut timing) = (0, 0);
    for (at, day) in days {
        let delta = day
            .realized
            .checked_sub(day.planned)
            .ok_or("dated variance overflow")?;
        let mut explained = day.repriced;
        add(&mut explained, day.timing)?;
        add(&mut explained, day.unmatched)?;
        if delta != explained {
            return Err("unreconciled dated variance".into());
        }
        add(&mut total, delta)?;
        add(&mut timing, day.timing)?;
        trace.push(obj([
            ("at", at.to_value()),
            ("forecast_cents", day.planned.to_value()),
            ("actual_cents", day.realized.to_value()),
            ("matched_change_cents", day.repriced.to_value()),
            ("timing_cents", day.timing.to_value()),
            ("unmatched_cents", day.unmatched.to_value()),
            ("change_cents", delta.to_value()),
        ]));
    }
    let measure =
        |rows: &[_]| dated_property_cash(decision, funding, rows).map_err(|e| e.to_string());
    let first = measure(&planned)?;
    let last = measure(&realized)?;
    if timing != 0 || last.ending_units.checked_sub(first.ending_units) != Some(total) {
        return Err("unreconciled nominal cash".into());
    }
    let mut activity_totals = Vec::new();
    let mut sum = 0;
    for (activity, [old, new]) in by_activity {
        let delta = new.checked_sub(old).ok_or("activity variance overflow")?;
        add(&mut sum, delta)?;
        activity_totals.push(obj([
            ("activity", Value::str(activity)),
            ("forecast_cents", old.to_value()),
            ("actual_cents", new.to_value()),
            ("change_cents", delta.to_value()),
        ]));
    }
    if sum != total {
        return Err("unreconciled activity variance".into());
    }
    let complete = counts.get("matched") == Some(&(details.len() as u64)) && unmatched.is_empty();
    Ok(obj([
        (
            "scope",
            Value::str("Sim operating cash, covered sample only, USD@v0"),
        ),
        ("forecast_sha256", field(policy, "forecast_sha256")?.clone()),
        ("forecast_cut", decision.to_value()),
        ("outcome_cut", cut.to_value()),
        ("sample_sha256", Value::Array(sample_pins)),
        ("complete", complete.to_value()),
        (
            "counts",
            Value::object(counts.into_iter().map(|(k, n)| (k, n.to_value()))),
        ),
        ("jobs", Value::Array(details)),
        ("by_activity", Value::Array(activity_totals)),
        ("matched_actual", Value::Array(resolved)),
        ("unmatched_actual", Value::Array(unmatched)),
        ("dates", Value::Array(trace)),
        ("total_change_cents", total.to_value()),
        ("timing_cents", timing.to_value()),
        ("forecast_cash", first.report),
        (
            "observed_cash",
            if complete { last.report } else { Value::Null },
        ),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn implied_rates_keep_their_denominator_through_interaction() {
        let mut old = Amount {
            kind: Activity::Thin,
            units: 2,
            cents: -20,
            date: ForestTime::from_micros(0),
        };
        assert_eq!(components(&old, 3, -36).unwrap(), [-10, -4, -2]);
        old.cents = 20;
        assert_eq!(components(&old, 3, 36).unwrap(), [10, 4, 2]);
        old.cents = 1;
        // The three exact contributions (1/2, 1/3, 1/6) each round to
        // zero. Their signed sum leaves one cent for the residual.
        assert_eq!(components(&old, 3, 2).unwrap(), [0, 0, 0]);
        assert!(components(&old, 0, 1).is_err());
        let mut largest = i128::MAX;
        assert!(add(&mut largest, 1).is_err());
    }
}
