//! P-8 receipts for supplied likelihood and prediction inputs.
use super::*;
use fforest_core::canonical::{Value, obj, variant};

fn source(s: &Source) -> Value {
    obj([
        ("reference", s.reference.to_value()),
        ("available_at", s.available_at.to_value()),
        ("evidence", s.evidence.to_value()),
    ])
}

fn contract(c: &PosteriorContract) -> Value {
    obj([
        ("population", c.population.to_value()),
        ("likelihood_definition", c.likelihood_definition.to_value()),
        ("volume_edition", c.volume_edition.to_value()),
        (
            "target",
            Value::str("net-merchantable-ft3-per-acre-per-growth-year"),
        ),
        ("support", Value::str("county")),
    ])
}

fn reason(r: UnsupportedReason) -> Value {
    Value::str(match r {
        UnsupportedReason::UnknownEcoUnit => "UnknownEcoUnit",
        UnsupportedReason::MissingCrosswalk => "MissingCrosswalk",
        UnsupportedReason::MissingCovariate => "MissingCovariate",
        UnsupportedReason::OutsideValidity => "OutsideValidity",
    })
}

fn score(s: &MemberScore) -> Value {
    obj([
        ("member", s.member.to_value()),
        ("model", s.model.to_value()),
        ("contract", contract(&s.contract)),
        ("source", source(&s.source)),
        (
            "likelihood",
            match s.likelihood {
                ConditionLikelihood::Finite {
                    growth,
                    mortality,
                    ingrowth,
                } => variant(
                    "Finite",
                    obj([
                        ("growth", growth.to_value()),
                        ("mortality", mortality.to_value()),
                        ("ingrowth", ingrowth.to_value()),
                    ]),
                ),
                ConditionLikelihood::Impossible => Value::str("Impossible"),
                ConditionLikelihood::Unsupported(r) => variant("Unsupported", reason(r)),
            },
        ),
    ])
}

pub(super) fn condition(row: &ScoredCondition, scores: &[&MemberScore]) -> Value {
    // Treatment-code slots have no ordering semantics for cutting exclusion;
    // retain their exact supplied array so the source row is fully bound.
    obj([
        ("method", Value::str("supplied-growth-score-v1")),
        ("pair", row.pair.to_value()),
        ("condition", row.condition.to_value()),
        ("lineage", row.lineage.to_value()),
        ("county", row.county.to_value()),
        ("observed_from", row.observed_from.to_value()),
        ("observed_through", row.observed_through.to_value()),
        ("available_at", row.available_at.to_value()),
        ("has_removed_stem", row.has_removed_stem.to_value()),
        ("treatment_codes", row.treatment_codes.to_vec().to_value()),
        (
            "scores",
            Value::Array(scores.iter().map(|s| score(s)).collect()),
        ),
    ])
}

fn prior(p: &MemberPrior) -> Value {
    obj([
        ("member", p.member.to_value()),
        ("model", source(&p.model)),
        ("contract", contract(&p.contract)),
        ("prior", p.prior.to_value()),
    ])
}

fn row(r: &ConditionReceipt) -> Value {
    obj([
        ("pair", r.pair.to_value()),
        ("condition", r.condition.to_value()),
        ("lineage", r.lineage.to_value()),
        ("county", r.county.to_value()),
        ("input", r.input.to_value()),
        (
            "disposition",
            match &r.disposition {
                ConditionDisposition::Used => Value::str("Used"),
                ConditionDisposition::CutExcluded => Value::str("CutExcluded"),
                ConditionDisposition::CommonSupportExcluded(missing) => variant(
                    "CommonSupportExcluded",
                    Value::Array(
                        missing
                            .iter()
                            .map(|(m, r)| obj([("member", m.to_value()), ("reason", reason(*r))]))
                            .collect(),
                    ),
                ),
            },
        ),
    ])
}

fn member(m: &PosteriorMember) -> Value {
    obj([
        ("member", m.member.to_value()),
        ("model", m.model.to_value()),
        ("model_available_at", m.model_available_at.to_value()),
        ("prior", m.prior.to_value()),
        (
            "summed_log_likelihood",
            m.summed_log_likelihood
                .map_or(Value::str("Impossible"), |v| v.to_value()),
        ),
        ("weight", m.weight.to_value()),
    ])
}

pub(super) fn posterior(
    p: &SuppliedPosterior,
    request: &PosteriorRequest,
    priors: &[&MemberPrior],
    holdout: &BTreeSet<Digest32>,
) -> Value {
    obj([
        ("method", Value::str("supplied-growth-posterior-v1")),
        ("contract", contract(&p.contract)),
        ("as_of", p.as_of.to_value()),
        ("available_at", p.available_at.to_value()),
        ("training_cut", source(&request.training_cut)),
        ("holdout_manifest", source(&request.holdout_manifest)),
        ("holdout_lineages", holdout.to_value()),
        (
            "priors",
            Value::Array(priors.iter().map(|p| prior(p)).collect()),
        ),
        ("conditions", Value::Array(p.rows.iter().map(row).collect())),
        (
            "members",
            Value::Array(p.members.iter().map(member).collect()),
        ),
        ("common_support_counties", p.counties.to_value()),
        ("used_conditions", (p.used as u64).to_value()),
        ("cut_excluded", (p.cut_excluded as u64).to_value()),
        (
            "common_support_excluded",
            (p.support_excluded as u64).to_value(),
        ),
        ("prior_only", p.prior_only().to_value()),
        ("log_normalizer", p.log_normalizer.to_value()),
        ("evidence", p.evidence.to_value()),
        ("determinism", POSTERIOR_DETERMINISM.to_value()),
        ("charged_solver_iters", p.charged_solver_iters.to_value()),
        ("calibrated", false.to_value()),
    ])
}

fn normal(p: &NormalPrediction) -> Value {
    obj([
        ("member", p.member.to_value()),
        ("model", p.model.to_value()),
        ("contract", contract(&p.contract)),
        ("training_cut", p.training_cut.to_value()),
        ("county", p.county.to_value()),
        ("from", p.from.to_value()),
        ("through", p.through.to_value()),
        ("source", source(&p.source)),
        ("inflation_source", source(&p.inflation_source)),
        ("mean_ft3_ac_y", p.mean_ft3_ac_y.to_value()),
        ("residual_sd_ft3_ac_y", p.residual_sd_ft3_ac_y.to_value()),
        ("inflation", p.inflation.to_value()),
    ])
}

fn quantile(q: NumericalQuantile) -> Value {
    obj([
        ("probability", q.probability.to_value()),
        ("lo", q.lo.to_value()),
        ("hi", q.hi.to_value()),
        ("point", q.point.to_value()),
    ])
}

pub(super) fn prediction(
    p: &PredictiveMixture,
    request: &PredictiveRequest,
    predictions: &[&NormalPrediction],
    available: ForestTime,
) -> Value {
    obj([
        ("method", Value::str("supplied-growth-normal-mixture-v1")),
        ("posterior", p.posterior.to_value()),
        ("contract", contract(&request.contract)),
        ("county", request.county.to_value()),
        ("as_of", request.as_of.to_value()),
        ("available_at", available.to_value()),
        ("from", request.from.to_value()),
        ("through", request.through.to_value()),
        (
            "members",
            Value::Array(predictions.iter().map(|p| normal(p)).collect()),
        ),
        ("mean_ft3_ac_y", p.mean_ft3_ac_y.to_value()),
        ("lower_quantile", quantile(p.lower)),
        ("upper_quantile", quantile(p.upper)),
        (
            "model_probability",
            Ratio::new(4, 5).expect("constant ratio").to_value(),
        ),
        ("quantile_iterations", 200u16.to_value()),
        ("numeric_bracket_only", true.to_value()),
        ("evidence", p.evidence.to_value()),
        ("determinism", POSTERIOR_DETERMINISM.to_value()),
        ("charged_solver_iters", p.charged_solver_iters.to_value()),
        ("calibrated", false.to_value()),
    ])
}
