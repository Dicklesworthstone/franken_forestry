//! Reprice a Sim comparison with prior manual or replayed settlements.
//! Only observed operating rates can change. No stock or ledger writes.
mod cut;
#[cfg(test)]
#[path = "../../../../fforest-market/tests/support/property.rs"]
mod property;
use super::{CashReserve, document, field, parse_terms, read, reserve};
pub(super) use cut::verified_sample;
pub use cut::{prepare_settlements, settlement_variance};
use fforest_core::{
    canonical::{Canonical, Value, obj, require_fields},
    money::{
        RoundingRule,
        fa_laws::FA_PIN_REVISION,
        wide::{WideFrac, WideInt, WorkBudget},
    },
    units::ProductClass,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

pub(super) struct Feedback {
    observations: Value,
    reserve: CashReserve,
    source: Option<Value>,
}

pub(super) fn posterior(args: &[String]) -> Result<(Option<Feedback>, &[String]), String> {
    match args {
        [flag, file, opening, source, snapshot, rules, at, rest @ ..]
            if flag == "--settlement-feedback" && source == "--settlement-source" =>
        {
            let reserve = reserve(opening)?;
            let (observations, source) = verified_sample(file, snapshot, rules, at)?;
            Ok((
                Some(Feedback {
                    observations,
                    reserve,
                    source: Some(source),
                }),
                rest,
            ))
        }
        _ => split(args),
    }
}

pub(super) fn split(args: &[String]) -> Result<(Option<Feedback>, &[String]), String> {
    match args {
        [flag, file, opening, rest @ ..] if flag == "--settlement-feedback" => {
            let reserve = reserve(opening)?;
            Ok((
                Some(Feedback {
                    observations: document(Path::new(file))?,
                    reserve,
                    source: None,
                }),
                rest,
            ))
        }
        [flag, ..] if flag == "--settlement-feedback" => {
            Err("expected --settlement-feedback SETTLEMENTS.json CENTS_AC".into())
        }
        _ => Ok((None, args)),
    }
}

// Accept only the signed, scale-two form emitted by the pinned FA
// Amount::try_render. No trimming, decimal rescaling or floating point.
fn cents(text: &str) -> Result<i128, String> {
    let invalid = "expected a nonzero FA amount such as -12.34 USD";
    let amount = text.strip_suffix(" USD").ok_or(invalid)?;
    let unsigned = amount.strip_prefix('-').unwrap_or(amount);
    let (whole, fraction) = unsigned.split_once('.').ok_or(invalid)?;
    if whole.is_empty()
        || (whole.len() > 1 && whole.starts_with('0'))
        || fraction.len() != 2
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return Err(invalid.into());
    }
    amount
        .replace('.', "")
        .parse::<i128>()
        .ok()
        .filter(|n| *n != 0)
        .ok_or_else(|| invalid.into())
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Activity {
    Thin,
    Plant,
    Carry,
    Stumpage(String),
}

impl Activity {
    fn parse(row: &Value) -> Result<Self, String> {
        let kind = Self::kind(row)?;
        let mut keys = vec!["id", "kind", "amount", kind.unit()];
        if matches!(kind, Self::Stumpage(_)) {
            keys.push("product");
        }
        require_fields(row, &keys).map_err(|e| e.to_string())?;
        Ok(kind)
    }

    fn kind(row: &Value) -> Result<Self, String> {
        Ok(match field(row, "kind")?.as_str() {
            Some("thin") => Self::Thin,
            Some("plant") => Self::Plant,
            Some("carry") => Self::Carry,
            Some("stumpage") => {
                read::<ProductClass>(row, "product")?;
                Self::Stumpage(read(row, "product")?)
            }
            _ => return Err("expected thin, plant, carry or stumpage".into()),
        })
    }

    fn unit(&self) -> &'static str {
        match self {
            Self::Thin => "acres",
            Self::Plant => "trees",
            Self::Carry => "acre_years",
            Self::Stumpage(_) => "ft3",
        }
    }

    fn rate<'a>(&self, terms: &'a mut Value) -> Result<(&'a mut Value, String), String> {
        let key = match self {
            Self::Thin => "thin_cents_per_acre",
            Self::Plant => "plant_cents_per_tree",
            Self::Carry => "annual_carry_cents_per_acre",
            Self::Stumpage(product) => {
                let quotes = entry(terms, "cents_per_ccf")?;
                return Ok((entry(quotes, product)?, format!("cents_per_ccf.{product}")));
            }
        };
        Ok((entry(terms, key)?, key.into()))
    }
}

fn entry<'a>(v: &'a mut Value, key: &str) -> Result<&'a mut Value, String> {
    let Value::Object(fields) = v else {
        return Err("expected terms object".into());
    };
    fields
        .iter_mut()
        .find(|(k, _)| k == key)
        .map(|(_, value)| value)
        .ok_or_else(|| format!("missing operating quote for {key}"))
}

#[derive(Default)]
struct Pool {
    exposure: i128,
    settled: i128,
    ids: BTreeSet<String>,
}

fn pools(input: &Value) -> Result<BTreeMap<Activity, Pool>, String> {
    require_fields(input, &["scope", "fa_revision", "fa_unit", "rows"])
        .map_err(|e| e.to_string())?;
    if field(input, "scope")?.as_str() != Some("Sim")
        || field(input, "fa_revision")?.as_str() != Some(FA_PIN_REVISION)
        || field(input, "fa_unit")?.as_str() != Some("USD@v0")
    {
        return Err("expected Sim settlements in USD@v0 at the pinned FA revision".into());
    }
    let rows = field(input, "rows")?
        .as_array()
        .filter(|r| (1..=4096).contains(&r.len()))
        .ok_or("expected 1 to 4096 settlements")?;
    let mut ids = BTreeSet::new();
    let mut groups = BTreeMap::<Activity, Pool>::new();
    for row in rows {
        let id = field(row, "id")?.as_str().ok_or("expected settlement id")?;
        if id.is_empty()
            || id.len() > 128
            || id.trim() != id
            || id.chars().any(char::is_control)
            || !ids.insert(id)
        {
            return Err("invalid or duplicate settlement id".into());
        }
        let activity = Activity::parse(row).map_err(|e| format!("{id}: {e}"))?;
        let amount = cents(
            field(row, "amount")?
                .as_str()
                .ok_or("expected FA amount text")?,
        )
        .map_err(|e| format!("{id}: {e}"))?;
        if (amount > 0) != matches!(activity, Activity::Stumpage(_)) {
            return Err(format!(
                "{id}: expected a positive sale or negative expense"
            ));
        }
        let quantity = read::<u64>(row, activity.unit())?;
        if quantity == 0 {
            return Err(format!("{id}: expected positive {}", activity.unit()));
        }
        let pool = groups.entry(activity).or_default();
        // At most 4096 positive u64 quantities fit comfortably in i128.
        pool.exposure += i128::from(quantity);
        pool.settled = pool
            .settled
            .checked_add(amount)
            .ok_or("settlement total overflow")?;
        pool.ids.insert(id.to_owned());
    }
    Ok(groups)
}

// Keep the multiply wide even when the final cent amount fits in i128.
fn rounded(a: i128, b: i128, denominator: i128) -> Result<i128, String> {
    let mut work = WorkBudget::default();
    WideInt::from_i128(a)
        .mul(&WideInt::from_i128(b), &mut work)
        .and_then(|n| WideFrac::new(n, WideInt::from_i128(denominator), &mut work))
        .and_then(|v| v.round(RoundingRule::HalfEven, &mut work))
        .map_err(|e| e.to_string())
}

fn update(terms: &Value, input: &Value) -> Result<(Value, Value), String> {
    parse_terms(terms)?;
    let mut updated = terms.clone();
    let mut changes = Vec::new();
    for (activity, pool) in pools(input)? {
        let (rate, name) = activity.rate(&mut updated)?;
        let old = u64::from_value(rate).map_err(|_| format!("{name} needs an explicit rate"))?;
        // Quotes are positive costs per unit or proceeds per 100 ft³.
        // Compare like exposures, rounding once per group in both directions.
        let factor = if matches!(activity, Activity::Stumpage(_)) {
            100
        } else {
            -1
        };
        let forecast = rounded(i128::from(old), pool.exposure, factor)?;
        let new = u64::try_from(rounded(pool.settled, factor, pool.exposure)?)
            .map_err(|_| format!("{name} outside the rate range"))?;
        *rate = new.to_value();
        changes.push(obj([
            ("term", Value::str(name)),
            (
                "ids",
                Value::Array(pool.ids.into_iter().map(Value::str).collect()),
            ),
            ("unit", Value::str(activity.unit())),
            ("quantity", pool.exposure.to_value()),
            ("forecast_cents", forecast.to_value()),
            ("settled_cents", pool.settled.to_value()),
            (
                "variance_cents",
                pool.settled
                    .checked_sub(forecast)
                    .ok_or("variance overflow")?
                    .to_value(),
            ),
            ("old_rate_cents", old.to_value()),
            ("new_rate_cents", new.to_value()),
        ]));
    }
    Ok((updated, Value::Array(changes)))
}

// Keep the purchase rule fixed but allow treatments to adapt to the new
// prices. The least opening for each rule already includes contingent fees.
fn survey_change(before: &Value, after: &Value) -> Result<Value, String> {
    let opening = read::<u128>(after, "opening_cents")?;
    let old = field(before, "best_policies")?
        .as_array()
        .ok_or("missing prior policies")?;
    let new = field(after, "best_policies")?
        .as_array()
        .ok_or("missing revised policies")?;
    let policies = field(after, "policies")?
        .as_array()
        .ok_or("missing policy comparison")?;
    let mut held = Vec::new();
    for name in old {
        let row = policies
            .iter()
            .find(|row| row.get("policy") == Some(name))
            .ok_or("missing prior purchase rule")?;
        let required = read::<u128>(row, "minimum_opening_cents")?;
        held.push(obj([
            ("policy", name.clone()),
            ("still_optimal", Value::Bool(new.contains(name))),
            ("funded", field(row, "funded")?.clone()),
            (
                "additional_opening_cents",
                required.saturating_sub(opening).to_value(),
            ),
        ]));
    }
    Ok(obj([
        ("original_best", field(before, "best_policies")?.clone()),
        ("revised_best", field(after, "best_policies")?.clone()),
        ("original_purchases_at_revised_rates", Value::Array(held)),
    ]))
}

fn followup_summary(report: &Value) -> Result<Value, String> {
    let result = field(field(report, "comparison")?, "survey_followup")?;
    let stop = field(field(result, "stop")?, "decision")?;
    let next = field(result, "next_check")?;
    Ok(obj([
        ("action", field(result, "action")?.clone()),
        ("stop_choice", field(stop, "choice")?.clone()),
        ("check", next.get("check").cloned().unwrap_or(Value::Null)),
        (
            "maximum_fee_cents",
            next.get("maximum_fee_cents")
                .cloned()
                .unwrap_or(Value::Null),
        ),
    ]))
}

impl Feedback {
    pub(super) fn check_opening(
        &self,
        opening: fforest_core::time::ForestTime,
    ) -> Result<(), String> {
        if let Some(source) = &self.source
            && read::<fforest_core::time::ForestTime>(source, "cutoff")? > opening
        {
            return Err("settlement cutoff exceeds the inventory cut".into());
        }
        Ok(())
    }

    pub(super) fn compare(
        self,
        terms: &Value,
        value: impl Fn(&Value, CashReserve) -> Result<Value, String>,
    ) -> Result<Value, String> {
        let (updated, changes) = update(terms, &self.observations)?;
        let baseline = value(terms, self.reserve)?;
        let repriced = value(&updated, self.reserve)?;
        let mut extra = Vec::new();
        let basis = if self.source.is_some() {
            "Sim sensitivity only, prepared settlements replayed against the supplied index, pooled HalfEven rates"
        } else {
            "Sim sensitivity only, caller-selected prior settlements, pooled HalfEven rates"
        };
        if let Some(old) = baseline
            .get("comparison")
            .and_then(|c| c.get("funded_volume_plan"))
        {
            let new = field(field(&repriced, "comparison")?, "funded_volume_plan")?;
            extra.push(("survey_change", survey_change(old, new)?));
            if field(&baseline, "comparison")?
                .get("survey_followup")
                .is_some()
            {
                extra.push((
                    "followup_change",
                    obj([
                        ("original", followup_summary(&baseline)?),
                        ("revised", followup_summary(&repriced)?),
                    ]),
                ));
            }
            extra.push((
                "settlement_source",
                self.source
                    .unwrap_or_else(|| obj([("mode", Value::str("caller_selected"))])),
            ));
        } else if let Some(source) = self.source {
            extra.push(("settlement_source", source));
        }
        // Posterior comparisons expose rounded means. Never infer an exact
        // probability of winning from a difference of displayed means.
        let difference = |result: &Value| -> Result<i128, String> {
            if let Some(pair) = result.get("comparison") {
                read(field(pair, "a_minus_b")?, "mean_cents")
            } else {
                read(result, "a_minus_b_pv_cents_per_acre")
            }
        };
        let before = difference(&baseline)?;
        let after = difference(&repriced)?;
        let leader = |d: i128| {
            Value::str(if d > 0 {
                "a"
            } else if d < 0 {
                "b"
            } else {
                "tie"
            })
        };
        Ok(obj([
            ("basis", Value::str(basis)),
            (
                "measure",
                Value::str(if baseline.get("comparison").is_some() {
                    "rounded mean A minus B PV cents/ac"
                } else {
                    "A minus B PV cents/ac"
                }),
            ),
            ("before_cents", before.to_value()),
            ("after_cents", after.to_value()),
            (
                "change_cents",
                after
                    .checked_sub(before)
                    .ok_or("change overflow")?
                    .to_value(),
            ),
            ("leader_before", leader(before)),
            ("leader_after", leader(after)),
            ("pools", changes),
            ("original_terms", terms.clone()),
            ("updated_terms", updated),
            ("baseline", baseline),
            ("repriced", repriced),
        ]
        .into_iter()
        .chain(extra)))
    }
}

// Use the identical projections and marks for both solves. Keep all
// monetary effects at property scale, after the planner's one rounding.
pub(super) fn replan(
    pairs: &[super::MappedPair<'_>],
    limits: &super::HarvestLimits,
    prior: &super::HarvestPlan,
    terms: &Value,
    observations: &Value,
    price_target: Option<super::HarvestPriceTarget>,
) -> Result<Value, String> {
    let (updated, changes) = update(terms, observations)?;
    let super::Terms::Stock(prices) = parse_terms(&updated)? else {
        return Err("expected terminal_stock".into());
    };
    let revised: Vec<_> = pairs
        .iter()
        .map(|p| super::StandTerms {
            cents_per_ccf: prices.cents_per_ccf.clone(),
            thin_cents_per_acre: prices.thin_cents_per_acre,
            plant_cents_per_tree: prices.plant_cents_per_tree,
            carry: prices.carry,
            ..p.terms.clone()
        })
        .collect();
    let offers: Vec<_> = pairs
        .iter()
        .zip(&revised)
        .map(|(p, terms)| super::MappedPair { terms, ..*p })
        .collect();
    let (plan, held) =
        fforest_market::value::stand_cash::replan_mapped(&offers, limits, prior, 100_000)
            .map_err(|e| e.to_string())?;
    let effect = match (&prior.selected, held, &plan.selected) {
        (None, None, None) => Value::Null,
        (Some(old), Some(fixed), Some(new)) => {
            let gain = new
                .allocation
                .pv_cents
                .checked_sub(fixed)
                .filter(|n| *n >= 0)
                .ok_or("invalid replanning gain")?;
            let changed = old
                .assignments
                .iter()
                .zip(&new.assignments)
                .filter(|(a, b)| a.2 != b.2)
                .map(|(a, _)| a.0.to_value())
                .collect();
            obj([
                ("changed_stands", Value::Array(changed)),
                ("original_plan_updated_pv_cents", fixed.to_value()),
                (
                    "rate_change_cents",
                    fixed
                        .checked_sub(old.allocation.pv_cents)
                        .ok_or("rate change overflow")?
                        .to_value(),
                ),
                ("replanning_gain_cents", gain.to_value()),
            ])
        }
        _ => return Err("price update changed feasibility".into()),
    };
    let mut fields = vec![
        (
            "basis",
            Value::str("Sim sensitivity only, whole-property PV in USD cents"),
        ),
        ("pools", changes),
        ("updated_terms", updated),
        ("updated_harvest_plan", super::plan_report(&plan)?),
        ("effect", effect),
    ];
    if let Some(target) = price_target {
        fields.push((
            super::target_key(target, true),
            super::target_report(&offers, limits, None, &[], target, None, 100_000)?,
        ));
    }
    Ok(obj(fields))
}

fn commitment_report(
    paid: fforest_market::value::stand_cash::CapacityCommitment,
) -> Result<Value, String> {
    use fforest_market::value::stand_cash::CapacityChoice;
    let offer = paid.held.offer;
    let status = match &paid.replanned {
        None => "no_funded_replacement",
        Some(_) if paid.replanning_gain_cents.is_none() => "forced_repair",
        Some(new) if new.assignments == paid.held.assignments => "retained",
        Some(_) => "optional_change",
    };
    let schedule = |choice: CapacityChoice| -> Result<Value, String> {
        let net = choice
            .net_pv_cents
            .round(RoundingRule::HalfEven, &mut WorkBudget::default())
            .map_err(|e| e.to_string())?;
        Ok(obj([
            (
                "assignments",
                super::schedule_assignments(&choice.assignments),
            ),
            ("net_pv_cents", net.to_value()),
            ("cash", choice.cash.report),
        ]))
    };
    Ok(obj([
        ("annual_capacity_ft3", offer.annual_capacity_ft3.to_value()),
        ("upfront_cents", i128::from(offer.upfront_cents).to_value()),
        ("status", Value::str(status)),
        ("held", schedule(paid.held)?),
        ("rate_change_cents", paid.rate_change_cents.to_value()),
        (
            "additional_opening_cents",
            paid.additional_opening_cents.to_value(),
        ),
        (
            "replanned",
            paid.replanned
                .map(schedule)
                .transpose()?
                .unwrap_or(Value::Null),
        ),
        (
            "replanning_gain_cents",
            paid.replanning_gain_cents.to_value(),
        ),
        (
            "flexibility_value_cents",
            paid.flexibility_value_cents.to_value(),
        ),
    ]))
}

fn regret_report(study: fforest_market::value::stand_cash::HarvestRegret) -> Result<Value, String> {
    use fforest_market::value::stand_cash::{CapacityChoice, RegretPlan};
    let cents = |v: &WideFrac| {
        v.round(RoundingRule::HalfEven, &mut WorkBudget::default())
            .map_err(|e| e.to_string())
    };
    let report = |choice: &CapacityChoice| -> Result<Value, String> {
        let fee = i128::from(choice.offer.upfront_cents);
        let required = choice
            .cash
            .required_cents
            .checked_add(fee)
            .ok_or("opening plus fee overflow")?;
        Ok(obj([
            (
                "annual_capacity_ft3",
                choice.offer.annual_capacity_ft3.to_value(),
            ),
            ("upfront_cents", fee.to_value()),
            ("required_opening_cents", required.to_value()),
            (
                "assignments",
                super::schedule_assignments(&choice.assignments),
            ),
            ("net_pv_cents", cents(&choice.net_pv_cents)?.to_value()),
        ]))
    };
    let plan = |p: &RegretPlan| -> Result<Value, String> {
        let worst = match p.regret_cents[0]
            .cmp(&p.regret_cents[1], &mut WorkBudget::default())
            .map_err(|e| e.to_string())?
        {
            std::cmp::Ordering::Less => "revised",
            std::cmp::Ordering::Equal => "both",
            std::cmp::Ordering::Greater => "original",
        };
        Ok(obj([
            ("original", report(&p.choices[0])?),
            ("revised", report(&p.choices[1])?),
            (
                "original_regret_cents",
                cents(&p.regret_cents[0])?.to_value(),
            ),
            (
                "revised_regret_cents",
                cents(&p.regret_cents[1])?.to_value(),
            ),
            ("worst_case", Value::str(worst)),
            ("worst_regret_cents", cents(&p.worst_cents)?.to_value()),
            ("matches_both_optima", p.worst_cents.is_zero().to_value()),
        ]))
    };
    let [original, revised] = &study.benchmarks;
    let flipped = original
        .as_ref()
        .zip(revised.as_ref())
        .map(|(a, b)| a.offer != b.offer || a.assignments != b.assignments);
    let status = if flipped.is_none() {
        "missing_funded_benchmark"
    } else if study.flexible.is_none() {
        "no_common_capacity_offer"
    } else if study.fixed.is_none() {
        "requires_flexible_assignments"
    } else {
        "fixed_and_flexible"
    };
    Ok(obj([
        ("status", Value::str(status)),
        (
            "basis",
            Value::str(
                "Sim, two operating cases, no probabilities, after-fee property PV in USD cents",
            ),
        ),
        (
            "original_best",
            original
                .as_ref()
                .map(report)
                .transpose()?
                .unwrap_or(Value::Null),
        ),
        (
            "revised_best",
            revised
                .as_ref()
                .map(report)
                .transpose()?
                .unwrap_or(Value::Null),
        ),
        ("benchmark_choice_changes", flipped.to_value()),
        (
            "fixed",
            study
                .fixed
                .as_ref()
                .map(plan)
                .transpose()?
                .unwrap_or(Value::Null),
        ),
        (
            "flexible",
            study
                .flexible
                .as_ref()
                .map(plan)
                .transpose()?
                .unwrap_or(Value::Null),
        ),
        (
            "worst_regret_reduction_cents",
            study
                .flexibility_cents
                .as_ref()
                .map(cents)
                .transpose()?
                .to_value(),
        ),
        (
            "strict_reduction",
            study
                .flexibility_cents
                .as_ref()
                .map(|x| !x.is_zero())
                .to_value(),
        ),
        ("search_nodes", study.search_nodes.to_value()),
    ]))
}

pub(super) fn funded_replan(
    pairs: &[super::MappedPair<'_>],
    limits: &super::HarvestLimits,
    funding: fforest_market::value::stand_cash::PropertyFunding,
    terms: &Value,
    observations: &Value,
    ranges: super::FundingRanges<'_>,
    max_nodes: u64,
) -> Result<(fforest_market::value::stand_cash::FundedHarvest, Value), String> {
    let (updated, changes) = update(terms, observations)?;
    let super::Terms::Stock(prices) = parse_terms(&updated)? else {
        return Err("expected terminal_stock".into());
    };
    let revision = fforest_market::value::stand_cash::replan_funded_study(
        pairs,
        limits,
        funding,
        &prices,
        ranges.capacity,
        max_nodes,
    )
    .map_err(|e| e.to_string())?;
    let old = revision.original.plan.selected.as_ref();
    let new = revision.revised.plan.selected.as_ref();
    let changed = old.zip(new).map(|(a, b)| {
        a.assignments
            .iter()
            .zip(&b.assignments)
            .filter(|(x, y)| x.2 != y.2)
            .map(|(x, _)| x.0.to_value())
            .collect::<Vec<_>>()
    });
    let status = match (old, new, revision.gain_cents) {
        (None, None, _) => "still_blocked",
        (None, Some(_), _) => "newly_feasible",
        (Some(_), None, _) => "no_funded_replacement",
        (Some(_), Some(_), None) => "forced_repair",
        (Some(_), Some(_), Some(_)) if changed.as_ref().is_some_and(Vec::is_empty) => "retained",
        (Some(_), Some(_), Some(_)) => "optional_change",
    };
    let held = if let Some((prior, held)) = old.zip(revision.held) {
        let top_up = held
            .cash
            .required_cents
            .checked_sub(i128::from(funding.opening_cents))
            .ok_or("top-up overflow")?
            .max(0);
        let rate_delta = held
            .revised_pv_cents
            .checked_sub(prior.allocation.pv_cents)
            .ok_or("fixed assignment value overflow")?;
        obj([
            (
                "assignments",
                super::schedule_assignments(&prior.assignments),
            ),
            ("pv_cents", held.revised_pv_cents.to_value()),
            ("rate_change_cents", rate_delta.to_value()),
            ("additional_opening_cents", top_up.to_value()),
            ("cash", held.cash.report),
        ])
    } else {
        Value::Null
    };
    let mut fields = vec![
        (
            "basis",
            Value::str("Sim property, prior settlements, nominal USD cents"),
        ),
        ("pools", changes),
        ("updated_terms", updated),
        ("status", Value::str(status)),
        ("held", held),
        ("changed_stands", changed.map_or(Value::Null, Value::Array)),
        ("replanning_gain_cents", revision.gain_cents.to_value()),
        (
            "updated_funded_harvest",
            super::funded_report(
                revision.revised,
                funding,
                super::opening_report(
                    pairs,
                    limits,
                    funding.floor_cents,
                    ranges,
                    Some(&prices),
                    max_nodes,
                )?,
            )?,
        ),
    ];
    let bids = match ranges.capacity {
        super::CapacityStudy::Offers(bids) => bids,
        _ => &[],
    };
    if ranges.minimax {
        let study = fforest_market::value::stand_cash::harvest_regret(
            pairs, limits, funding, &prices, bids, max_nodes,
        )
        .map_err(|e| e.to_string())?;
        fields.push(("minimax_regret", regret_report(study)?));
    }
    if let Some(target) = ranges.price_target {
        fields.push((
            super::target_key(target, true),
            super::target_report(
                pairs,
                limits,
                Some(funding),
                bids,
                target,
                Some(&prices),
                max_nodes,
            )?,
        ));
    }
    if matches!(ranges.capacity, super::CapacityStudy::Offers(_)) {
        fields.push((
            "capacity_commitment",
            revision
                .capacity_commitment
                .map(commitment_report)
                .transpose()?
                .unwrap_or(Value::Null),
        ));
    }
    Ok((revision.original, obj(fields)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fforest_core::canonical;

    const SAMPLE: &str = include_str!("../settlements.json");

    fn decode(s: &str) -> Value {
        canonical::decode(s.trim_end().as_bytes()).unwrap()
    }

    #[test]
    fn a_lost_cent_forces_repair_even_when_the_held_harvest_has_more_value() {
        use fforest_market::{
            regime::CashItem,
            value::stand_cash::{HarvestLimits, ProductFlow, plan_funded_mapped},
        };
        use property::*;
        let terms = decode(
            r#"{"annual_carry_cents_per_acre":"excluded","cents_per_ccf":{"ChipNSaw":100,"Sawlog":100},"obligation_cents_per_acre":0,"plant_cents_per_tree":0,"rate_bps":0,"terminal_stock":{"cents_per_ccf":{},"non_timber_cents_per_acre":0},"thin_cents_per_acre":100}"#,
        );
        let inputs = |price: &str| {
            obj([
                ("scope", Value::str("Sim")),
                ("fa_unit", Value::str("USD@v0")),
                ("fa_revision", Value::str(FA_PIN_REVISION)),
                (
                    "rows",
                    Value::Array(vec![obj([
                        ("id", Value::str("older-sale")),
                        ("kind", Value::str("stumpage")),
                        ("product", Value::str("Sawlog")),
                        ("amount", Value::str(price)),
                        (
                            "ft3",
                            Value::Int(if price == "0.01 USD" { 1000 } else { 100 }),
                        ),
                    ])]),
                ),
            ])
        };
        let mut x = Parcel::new(1, 2026, 2027, 100);
        x.a.events.remove(1);
        let mut y = Parcel::new(2, 2028, 2029, 151);
        y.a.events[2].item = CashItem::Removal {
            product: ProductClass::ChipNSaw,
        };
        y.a.removals[3].0.swap(0, 1);
        for p in [&mut x, &mut y] {
            p.terms.thin_cents_per_acre = 100;
            p.terms.cents_per_ccf.push((ProductClass::ChipNSaw, 100));
        }
        let limits = |minimum| HarvestLimits {
            separation: vec![],
            required_regimes: vec![],
            annual_capacity_ft3: 200,
            products: vec![ProductFlow {
                year: 3,
                product: ProductClass::ChipNSaw,
                minimum_ft3: minimum,
                maximum_ft3: 200,
            }],
        };
        for (name, opening, minimum, price, status) in [
            ("lost_cent", 0, 0, "0.99 USD", "forced_repair"),
            ("restored", 1, 0, "0.99 USD", "retained"),
            ("unchanged", 0, 0, "1.00 USD", "retained"),
            ("no_replacement", 0, 1, "0.99 USD", "no_funded_replacement"),
            ("impossible", 0, 160, "0.99 USD", "still_blocked"),
            ("tie", 0, 0, "0.01 USD", "forced_repair"),
        ] {
            let (original, result) = funded_replan(
                &[x.offer(), y.offer()],
                &limits(minimum),
                funds(opening, 0),
                &terms,
                &inputs(price),
                Default::default(),
                100,
            )
            .unwrap();
            assert_eq!(field(&result, "status").unwrap().as_str(), Some(status));
            let gain = field(&result, "replanning_gain_cents").unwrap();
            if status == "retained" {
                assert_eq!(gain.as_str(), Some("0"));
            } else {
                assert_eq!(gain, &Value::Null);
            }
            let original_ids = original
                .plan
                .selected
                .as_ref()
                .map(|s| s.assignments.clone());
            if name == "lost_cent" {
                assert_eq!(original_ids, Some(vec![x.choose(true), y.choose(true)]));
                let held = field(&result, "held").unwrap();
                assert_eq!(read::<i128>(held, "pv_cents").unwrap(), 150);
                assert_eq!(read::<i128>(held, "additional_opening_cents").unwrap(), 1);
                let cash = field(held, "cash").unwrap();
                assert_eq!(field(cash, "first_gap_at").unwrap(), &at(2028).to_value());
                assert_eq!(read::<i128>(cash, "first_gap_cents").unwrap(), 1);
            }
            let pv = original
                .plan
                .selected
                .as_ref()
                .map(|s| s.allocation.pv_cents);
            let receipt = obj([("before", pv.to_value()), ("change", result)]);
            println!(
                "PROPERTY {name} {}",
                String::from_utf8(canonical::encode(&receipt).unwrap()).unwrap()
            );
        }
        let lost = inputs("0.99 USD");
        let refused = funded_replan(
            &[x.offer(), y.offer()],
            &limits(0),
            funds(0, 0),
            &terms,
            &lost,
            Default::default(),
            0,
        )
        .err()
        .unwrap();
        assert!(refused.contains("search limit"), "{refused}");
        println!(
            "PROPERTY limit {}",
            String::from_utf8(canonical::encode(&Value::str(refused)).unwrap()).unwrap()
        );
        let mut reduced = terms.clone();
        *entry(entry(&mut reduced, "cents_per_ccf").unwrap(), "Sawlog").unwrap() = Value::Int(99);
        x.terms.cents_per_ccf[0].1 = 99;
        y.terms.cents_per_ccf[0].1 = 99;
        let (start, recovered) = funded_replan(
            &[x.offer(), y.offer()],
            &limits(1),
            funds(0, 0),
            &reduced,
            &inputs("1.00 USD"),
            Default::default(),
            100,
        )
        .unwrap();
        assert!(start.plan.selected.is_none());
        assert_eq!(
            field(&recovered, "status").unwrap().as_str(),
            Some("newly_feasible")
        );
        assert_eq!(field(&recovered, "held").unwrap(), &Value::Null);
        println!(
            "PROPERTY newly_feasible {}",
            String::from_utf8(canonical::encode(&recovered).unwrap()).unwrap()
        );
        x.terms.cents_per_ccf[0].1 = 100;
        y.terms.cents_per_ccf[0].1 = 100;
        // Bring the buyer and crew to the same date. At the original prices
        // even a 99-cent opening cannot fund the 100-cent payment.
        x.a.events[1].at = at(2028);
        x.a.removals.swap(1, 2);
        let together = fforest_market::value::stand_cash::pooled_cash(
            &[x.offer(), y.offer()],
            &[x.choose(true), y.choose(true)],
            funds(0, 0),
        )
        .unwrap();
        assert_eq!(together.required_cents, 100);
        println!(
            "PROPERTY same_day {}",
            String::from_utf8(canonical::encode(&together.report).unwrap()).unwrap()
        );
        for n in [99, 100] {
            let got =
                plan_funded_mapped(&[x.offer(), y.offer()], &limits(0), funds(n, 0), 100).unwrap();
            assert_eq!(
                got.plan.selected.unwrap().assignments,
                vec![x.choose(true), y.choose(n == 100)]
            );
        }
    }

    #[test]
    fn feedback_groups_by_exposure_and_preserves_every_other_assumption() {
        for original in [
            include_str!("../stock_terms.json"),
            include_str!("../terms.json"),
        ] {
            let mut sample = decode(SAMPLE);
            let terms = decode(original);
            let (new, changes) = update(&terms, &sample).unwrap();
            let mut expected = terms.clone();
            *entry(&mut expected, "thin_cents_per_acre").unwrap() = Value::Int(6000);
            *entry(entry(&mut expected, "cents_per_ccf").unwrap(), "ChipNSaw").unwrap() =
                Value::Int(5500);
            assert_eq!(new, expected);
            assert_eq!(terms, decode(original));
            let groups = changes.as_array().unwrap();
            assert_eq!(groups.len(), 2);
            for (group, old, settled, variance) in [
                (&groups[0], -80000, -60000, 20000),
                (&groups[1], 45000, 55000, 10000),
            ] {
                assert_eq!(read::<i128>(group, "forecast_cents").unwrap(), old);
                assert_eq!(read::<i128>(group, "settled_cents").unwrap(), settled);
                assert_eq!(read::<i128>(group, "variance_cents").unwrap(), variance);
            }
            let Value::Array(rows) = entry(&mut sample, "rows").unwrap() else {
                unreachable!()
            };
            rows.reverse();
            assert_eq!(update(&terms, &sample).unwrap(), (new, changes));
        }
    }

    #[test]
    fn feedback_rejects_malformed_or_ambiguous_settlements() {
        let terms = decode(include_str!("../stock_terms.json"));
        for (key, replacement) in [
            ("Sim", "Real"),
            (FA_PIN_REVISION, "latest"),
            ("USD@v0", "USD@v1"),
            ("crew-1", "load-2"),
            ("crew-1", ""),
            ("crew-1", " crew-1"),
            ("thin", "carry"),
            ("thin", "unknown"),
            ("ChipNSaw", "Unknown"),
            ("ChipNSaw", "Biomass"),
            ("\"acres\":2", "\"acres\":0"),
            ("\"acres\":2", "\"acres\":-2"),
            ("\"ft3\":100", "\"ft3\":100,\"grade\":1"),
            ("-160.00", "160.00"),
            ("100.00 USD", "-100.00 USD"),
            ("-160.00", "-1701411834604692317316873037158841057.28"),
            ("-160.00", "-18446744073709551616.00"),
            ("\"-160.00 USD\"", "16000"),
        ] {
            let bad = SAMPLE.replace(key, replacement);
            assert_ne!(bad, SAMPLE);
            assert!(update(&terms, &decode(&bad)).is_err(), "{bad}");
        }
        for invalid in [
            "-0.00 USD",
            "0.00 USD",
            "1 USD",
            ".01 USD",
            "01.20 USD",
            "1.2 USD",
            "1.111 USD",
            "+1.00 USD",
            "1.00 USD ",
            "1e2.00 USD",
            "1.00 EUR",
            "1.00 USD@v0",
        ] {
            assert!(cents(invalid).is_err(), "{invalid}");
        }
        let mut empty = decode(SAMPLE);
        *entry(&mut empty, "rows").unwrap() = Value::Array(Vec::new());
        assert!(update(&terms, &empty).is_err());
        assert!(split(&["--settlement-feedback".into()]).is_err());
        assert!(split(&["--settlement-feedback".into(), "file".into(), "-1".into()]).is_err());
    }

    #[test]
    fn feedback_pools_before_rounding_and_keeps_products_separate() {
        let mut terms = decode(include_str!("../stock_terms.json"));
        let mut sample = decode(SAMPLE);
        let rows = decode(
            r#"[{"acre_years":2,"amount":"-2.01 USD","id":"c","kind":"carry"},{"amount":"-2.03 USD","id":"p","kind":"plant","trees":2},{"amount":"0.01 USD","ft3":160,"id":"x","kind":"stumpage","product":"Sawlog"},{"amount":"0.02 USD","ft3":40,"id":"y","kind":"stumpage","product":"Sawlog"},{"amount":"5.05 USD","ft3":25,"id":"z","kind":"stumpage","product":"ChipNSaw"}]"#,
        );
        *entry(&mut sample, "rows").unwrap() = rows;
        let (new, _) = update(&terms, &sample).unwrap();
        assert_eq!(
            read::<u64>(&new, "annual_carry_cents_per_acre").unwrap(),
            100
        );
        assert_eq!(read::<u64>(&new, "plant_cents_per_tree").unwrap(), 102);
        let prices = field(&new, "cents_per_ccf").unwrap();
        assert_eq!(read::<u64>(prices, "Sawlog").unwrap(), 2);
        assert_eq!(read::<u64>(prices, "ChipNSaw").unwrap(), 2020);
        *entry(&mut terms, "annual_carry_cents_per_acre").unwrap() = Value::str("excluded");
        assert!(update(&terms, &sample).is_err());
        assert_eq!(rounded(i128::MAX, 100, 100).unwrap(), i128::MAX);
    }

    #[test]
    fn feedback_replanning_separates_a_rate_loss_from_recoverable_value() {
        let scratch = crate::support::TestDir::new("feedback-property");
        let root = scratch.path().join("property");
        let base = root.to_str().unwrap();
        crate::execute(&[base.to_owned(), "--two-stands".into()]).unwrap();
        let original = document(&root.join("example.json")).unwrap();
        let a = read::<String>(&original, "regime").unwrap();
        let b = read::<String>(field(&original, "unthinned").unwrap(), "regime").unwrap();
        let terms = decode(include_str!("../stock_terms.json"));
        let (expensive, _) = update(&terms, &decode(SAMPLE)).unwrap();
        let write = |name: &str, v: &Value| {
            let path = scratch.path().join(name);
            std::fs::write(&path, canonical::encode(v).unwrap()).unwrap();
            path.to_str().unwrap().to_owned()
        };
        let old = write("higher.json", &expensive);
        let new = write("original.json", &terms);
        let sample = write(
            "lower.json",
            &decode(
                &SAMPLE
                    .replace("-440.00", "-640.00")
                    .replace("450.00", "350.00"),
            ),
        );
        let run = |file: &str, extra: &[&str]| {
            let mut options = vec!["2y".to_owned(), a.clone(), b.clone()];
            options.extend(extra.iter().map(|s| s.to_string()));
            super::super::compare_ownership(base, file, &options)
        };
        let feedback = "--settlement-feedback";
        let cap = "--annual-cap-ft3";
        assert!(run(&old, &[feedback, &sample]).is_err());
        let report = run(&old, &[feedback, &sample, cap, "300"]).unwrap();
        let change = field(&report, "settlement_feedback").unwrap();
        assert_eq!(field(change, "updated_terms").unwrap(), &terms);
        let effect = field(change, "effect").unwrap();
        assert_eq!(
            field(effect, "changed_stands").unwrap(),
            &Value::Array(vec![Value::str("S1")])
        );
        // A ChipNSaw minimum forces the old mixed schedule at the new rates.
        let forced = run(
            &new,
            &[cap, "300", "--flow-ft3", "0", "ChipNSaw", "1", "300"],
        )
        .unwrap();
        let chosen = |v: &Value| {
            field(field(v, "harvest_plan").unwrap(), "selected")
                .unwrap()
                .clone()
        };
        let first = chosen(&report);
        let fixed = chosen(&forced);
        assert_eq!(field(&first, "assignments"), field(&fixed, "assignments"));
        let held = read::<i128>(&fixed, "pv_cents").unwrap();
        let before = read::<i128>(&first, "pv_cents").unwrap();
        let after = read::<i128>(&chosen(&run(&new, &[cap, "300"]).unwrap()), "pv_cents").unwrap();
        assert!(held < after && after < before);
        assert_eq!(
            read::<i128>(effect, "original_plan_updated_pv_cents").unwrap(),
            held
        );
        assert_eq!(
            read::<i128>(effect, "rate_change_cents").unwrap(),
            held - before
        );
        assert_eq!(
            read::<i128>(effect, "replanning_gain_cents").unwrap(),
            after - held
        );
    }

    #[test]
    fn a_common_carry_revision_can_price_out_confirmation() {
        let scratch = crate::support::TestDir::new("survey-feedback");
        let root = scratch.path().join("forest-store");
        let terms = scratch.path().join("terms.json");
        let mut args = crate::stocked_comparison(&root, &terms).to_vec();
        let samples = scratch.path().join("carry.json");
        let mut input = decode(SAMPLE);
        *entry(&mut input, "rows").unwrap() =
            decode(r#"[{"acre_years":10,"amount":"-10.10 USD","id":"annual","kind":"carry"}]"#);
        std::fs::write(&samples, canonical::encode(&input).unwrap()).unwrap();
        args.extend(
            [
                "--settlement-feedback",
                samples.to_str().unwrap(),
                "1900",
                "--check-budget",
                "1700",
                "--check-volume",
                "Sawlog",
                "1000",
                "950000",
                "700000",
                "100",
                "--check-volume",
                "Sawlog",
                "1000",
                "1000000",
                "1000000",
                "1600",
            ]
            .map(str::to_owned),
        );
        let run = |args: &[String]| {
            super::super::posterior_comparison(
                root.to_str().unwrap(),
                terms.to_str().unwrap(),
                args,
            )
        };
        let report = run(&args).unwrap();
        let change = field(&report, "survey_change").unwrap();
        assert_eq!(
            field(change, "original_best").unwrap(),
            &decode(r#"["one_then_two_if_positive"]"#)
        );
        assert_eq!(
            field(change, "revised_best").unwrap(),
            &decode(r#"["two"]"#)
        );
        let original = &field(change, "original_purchases_at_revised_rates")
            .unwrap()
            .as_array()
            .unwrap()[0];
        assert!(!read::<bool>(original, "funded").unwrap());
        assert!(!read::<bool>(original, "still_optimal").unwrap());
        assert_eq!(
            read::<u128>(original, "additional_opening_cents").unwrap(),
            2
        );
        assert_eq!(
            field(&report, "leader_before"),
            field(&report, "leader_after")
        );
        assert_eq!(
            field(&report, "settlement_source").unwrap(),
            &decode(r#"{"mode":"caller_selected"}"#)
        );
        args[7] = "200".into();
        let short = run(&args).unwrap();
        assert_eq!(
            field(field(&short, "survey_change").unwrap(), "revised_best").unwrap(),
            &Value::Array(vec![])
        );
        args.truncate(8);
        args.extend(["--price-range", "Sawlog", "100", "500"].map(str::to_owned));
        assert!(run(&args).is_err());
        assert!(!root.join("forest/columns").exists());
    }

    #[test]
    fn feedback_replays_matched_posterior_and_changes_the_hold_shortfall() {
        let scratch = crate::support::TestDir::new("feedback");
        let root = scratch.path().join("forest-store");
        let terms = scratch.path().join("terms.json");
        let options = crate::stocked_comparison(&root, &terms);
        let original = std::fs::read(&terms).unwrap();
        let samples = scratch.path().join("sample.json");
        let mut input = decode(SAMPLE);
        let Value::Array(rows) = entry(&mut input, "rows").unwrap() else {
            unreachable!()
        };
        rows.push(decode(
            r#"{"acre_years":10,"amount":"-9.90 USD","id":"annual","kind":"carry"}"#,
        ));
        std::fs::write(&samples, canonical::encode(&input).unwrap()).unwrap();
        let run = |path: &Path, extra: &[&str]| {
            let mut args = options.to_vec();
            args.extend(extra.iter().map(|s| s.to_string()));
            super::super::posterior_comparison(
                root.to_str().unwrap(),
                path.to_str().unwrap(),
                &args,
            )
        };
        let file = samples.to_str().unwrap();
        assert!(
            run(
                &terms,
                &[
                    "--settlement-feedback",
                    file,
                    "199",
                    "--cash-reserve",
                    "100"
                ]
            )
            .is_err()
        );
        let report = run(&terms, &["--settlement-feedback", file, "199"]).unwrap();
        let replay = scratch.path().join("replay.json");
        std::fs::write(
            &replay,
            canonical::encode(field(&report, "updated_terms").unwrap()).unwrap(),
        )
        .unwrap();
        let mut draws = Vec::new();
        for (scenario, file, risk) in [("baseline", &terms, 1_000_000), ("repriced", &replay, 0)] {
            let result = field(&report, scenario).unwrap();
            let direct = run(file, &["--cash-reserve", "199"]).unwrap();
            assert_eq!(
                canonical::encode(result).unwrap(),
                canonical::encode(&direct).unwrap()
            );
            let comparison = field(result, "comparison").unwrap();
            let b = field(field(comparison, "cash_reserve").unwrap(), "b").unwrap();
            assert_eq!(read::<u32>(b, "shortfall_ppm").unwrap(), risk);
            let pairs = field(comparison, "positive_mass_pairs")
                .unwrap()
                .as_array()
                .unwrap();
            assert_eq!(pairs.len(), 512);
            draws.push(
                pairs
                    .iter()
                    .map(|p| ["r", "particle", "conditional_weight"].map(|k| p.get(k).unwrap()))
                    .collect::<Vec<_>>(),
            );
        }
        assert_eq!(draws[0], draws[1]);
        assert_ne!(read::<i128>(&report, "change_cents").unwrap(), 0);
        assert_eq!(std::fs::read(terms).unwrap(), original);
        assert!(!root.join("forest/columns").exists());
    }
}
