//! Fixed-order Newton fits. The Wykoff residual is linear on its declared
//! log scale. For Poisson the offset is retained even in the intercept fit.
use super::super::cluster::{CountyScoreMap, Cr1Covariance, bread_from_neg_hessian, cr1};
use super::super::eiv::{MAX_NEWTON_ITERS, SCORE_CONVERGENCE_TOL};
use super::super::math::solve_linear;
use super::super::mortality::eval_stem_loglik;
use super::cv::{self, Selection};
use super::terms::{Columns, Predictors, Term};
use super::{ConditionId, bad};
use fforest_core::data_contract::CensoringRecord;
use fforest_core::kernelctl::{KernelStop, WorkMeter};
use fforest_core::lift::det;

#[derive(Clone, Debug, PartialEq)]
pub struct Regression {
    pub columns: Columns,
    /// Intercept first, in the original (unscaled) units.
    pub coefficients: Vec<f64>,
    pub covariance: Cr1Covariance,
    pub observations: usize,
    pub iterations: usize,
    pub max_abs_score: f64,
}

impl Regression {
    pub(super) fn linear(&self, x: Predictors<'_>) -> Result<f64, KernelStop> {
        predict(&self.columns, &self.coefficients, x)
    }
}

fn invalid() -> KernelStop {
    bad("growth.mfia.regression").into()
}

fn dot(left: &[f64], right: &[f64]) -> f64 {
    left.iter().zip(right).map(|(x, b)| x * b).sum()
}

fn predict(columns: &Columns, beta: &[f64], x: Predictors<'_>) -> Result<f64, KernelStop> {
    let row = columns.values(x)?;
    if row.len() != beta.len() {
        return Err(invalid());
    }
    let value = dot(&row, beta);
    if !value.is_finite() {
        return Err(invalid());
    }
    Ok(value)
}

#[derive(Clone, Copy)]
pub(super) enum Response {
    LogHeight(f64),
    Mortality {
        years: f64,
        censoring: CensoringRecord,
    },
    Count {
        y: f64,
        log_exposure: f64,
        log_factorial: f64,
    },
}

#[derive(Clone, Copy)]
pub(super) struct Observation<'a> {
    pub id: ConditionId,
    pub input: Predictors<'a>,
    pub response: Response,
    pub stems: usize,
}

impl Response {
    /// Negative log likelihood (half squared log residual for Wykoff),
    /// log likelihood score and observed information in predictor space.
    fn evaluate(self, eta: f64) -> Option<(f64, f64, f64)> {
        if !eta.is_finite() {
            return None;
        }
        let values = match self {
            Self::Mortality { years, censoring } => {
                let (ll, g, h) = eval_stem_loglik(eta, 0., years, censoring)?;
                (-ll, g, -h)
            }
            Self::LogHeight(y) => {
                let residual = y - eta;
                (0.5 * residual * residual, residual, 1.)
            }
            Self::Count {
                y,
                log_exposure,
                log_factorial,
            } => {
                let linear = eta + log_exposure;
                let mean = det::exp(linear);
                if mean <= 0.0 {
                    return None;
                }
                (mean - y * linear + log_factorial, y - mean, mean)
            }
        };
        let (loss, score, info) = values;
        (loss.is_finite() && score.is_finite() && info.is_finite()).then_some(values)
    }

    fn held(self, eta: f64) -> Result<(f64, f64), KernelStop> {
        let (loss, _, _) = self.evaluate(eta).ok_or_else(invalid)?;
        let point = match self {
            Self::LogHeight(_) => 4.5 + det::exp(eta),
            Self::Mortality { years, .. } => -det::expm1(-years * det::exp(eta)),
            Self::Count { log_exposure, .. } => det::exp(eta + log_exposure),
        };
        Ok((point, loss))
    }
}

struct Matrix {
    x: Vec<Vec<f64>>,
    scale: Vec<f64>,
}

impl Matrix {
    fn new(
        rows: &[Observation<'_>],
        train: &[usize],
        columns: &Columns,
    ) -> Result<Self, KernelStop> {
        let mut x: Vec<Vec<f64>> = train
            .iter()
            .map(|&i| columns.values(rows[i].input))
            .collect::<Result<_, _>>()?;
        let dim = x.first().ok_or_else(invalid)?.len();
        if dim > x.len() {
            return Err(bad("growth.mfia.underdetermined").into());
        }
        let mut scale = vec![0.0_f64; dim];
        for row in &x {
            for (s, v) in scale.iter_mut().zip(row) {
                *s = s.max(v.abs());
            }
        }
        if scale.contains(&0.) {
            return Err(bad("growth.mfia.rank").into());
        }
        for row in &mut x {
            for (v, s) in row.iter_mut().zip(&scale) {
                *v /= s;
            }
        }
        Ok(Self { x, scale })
    }

    fn evaluate(
        &self,
        rows: &[Observation<'_>],
        train: &[usize],
        beta: &[f64],
    ) -> Option<Evaluation> {
        let dim = beta.len();
        let mut loss = 0.;
        let mut score = vec![0.; dim];
        let mut info = vec![0.; dim * dim];
        for (x, &index) in self.x.iter().zip(train) {
            let (nll, g, h) = rows[index].response.evaluate(dot(x, beta))?;
            loss += nll;
            for (i, &xi) in x.iter().enumerate() {
                score[i] += g * xi;
                for (j, &xj) in x.iter().enumerate() {
                    info[i * dim + j] += h * xi * xj;
                }
            }
        }
        if !loss.is_finite() || score.iter().chain(&info).any(|x| !x.is_finite()) {
            return None;
        }
        let max_score = score
            .iter()
            .zip(&self.scale)
            .map(|(s, c)| (s * c).abs())
            .fold(0.0_f64, f64::max);
        Some(Evaluation {
            loss,
            score,
            info,
            max_score,
        })
    }

    fn covariance(
        &self,
        rows: &[Observation<'_>],
        train: &[usize],
        scaled: &[f64],
        info: &[f64],
    ) -> Result<Cr1Covariance, KernelStop> {
        let dim = scaled.len();
        let mut scores = CountyScoreMap::default();
        for (x, &i) in self.x.iter().zip(train) {
            let row = &rows[i];
            let (_, g, _) = row.response.evaluate(dot(x, scaled)).ok_or_else(invalid)?;
            let v = scores
                .0
                .entry(row.id.county)
                .or_insert_with(|| vec![0.; dim]);
            for (slot, &xi) in v.iter_mut().zip(x) {
                *slot += g * xi;
            }
        }
        let mut cov = cr1(&bread_from_neg_hessian(dim, info)?, &scores)?;
        for (i, v) in cov.entries.iter_mut().enumerate() {
            *v /= self.scale[i / dim] * self.scale[i % dim];
        }
        Ok(cov.validated()?)
    }
}

struct Evaluation {
    loss: f64,
    score: Vec<f64>,
    info: Vec<f64>,
    max_score: f64,
}

struct Estimate {
    columns: Columns,
    coefficients: Vec<f64>,
    iterations: usize,
    max_abs_score: f64,
    covariance: Option<Cr1Covariance>,
}

fn train_model(
    rows: &[Observation<'_>],
    train: &[usize],
    terms: &[Term],
    meter: &mut WorkMeter<'_>,
    with_cov: bool,
) -> Result<Estimate, KernelStop> {
    meter.checkpoint()?;
    let columns = Columns::new(
        terms,
        train
            .iter()
            .map(|&i| (&rows[i].input.site().eco, rows[i].stems)),
    );
    let x = Matrix::new(rows, train, &columns)?;
    let dim = x.scale.len();
    let mut beta = vec![0.; dim];
    let mut count = 0.;
    let mut exposure = 0.;
    let mut survival = 0.;
    for &i in train {
        match rows[i].response {
            Response::LogHeight(y) => beta[0] += y / (train.len() as f64),
            Response::Mortality { years, censoring } => {
                let (known, midpoint) = match censoring {
                    CensoringRecord::Uncensored => (years, years),
                    CensoringRecord::TimedRemoval { removal_y } => {
                        (removal_y.as_f64(), removal_y.as_f64())
                    }
                    CensoringRecord::UntimedRemoval => (0.5 * years, 0.5 * years),
                    CensoringRecord::IntervalDetected { lo_y, hi_y } => {
                        count += 1.;
                        (lo_y.as_f64(), lo_y.as_f64().midpoint(hi_y.as_f64()))
                    }
                    CensoringRecord::MissingStatus => return Err(invalid()),
                };
                // A midpoint approximation initializes the intercept only.
                // All subsequent evaluations use the exact event intervals.
                exposure += midpoint;
                survival += known;
            }
            Response::Count {
                y, log_exposure, ..
            } => {
                count += y;
                exposure += det::exp(log_exposure);
            }
        }
    }
    if matches!(rows[train[0]].response, Response::Mortality { .. })
        && (count == 0.0 || survival == 0.0)
    {
        return Err(bad("growth.mfia.mortality_support").into());
    }
    if exposure > 0.0 {
        if count <= 0.0 {
            return Err(bad("growth.mfia.no_entrants").into());
        }
        beta[0] = det::ln(count / exposure);
    }
    meter.step_solver_iters(1)?;
    let mut last = x.evaluate(rows, train, &beta).ok_or_else(invalid)?;
    for iteration in 0..=MAX_NEWTON_ITERS {
        meter.checkpoint()?;
        let step =
            solve_linear(dim, &last.info, &last.score).ok_or_else(|| bad("growth.mfia.rank"))?;
        if last.max_score <= SCORE_CONVERGENCE_TOL {
            let covariance = if with_cov {
                Some(x.covariance(rows, train, &beta, &last.info)?)
            } else {
                None
            };
            let coefficients: Vec<_> = beta.iter().zip(&x.scale).map(|(b, s)| b / s).collect();
            if coefficients.iter().any(|b| !b.is_finite()) {
                return Err(invalid());
            }
            meter.checkpoint()?;
            return Ok(Estimate {
                columns,
                coefficients,
                iterations: iteration,
                max_abs_score: last.max_score,
                covariance,
            });
        }
        if iteration == MAX_NEWTON_ITERS {
            break;
        }
        meter.step_solver_iters(1)?;
        let mut factor = 1.;
        let mut accepted = None;
        for _ in 0..32 {
            let proposal: Vec<_> = beta
                .iter()
                .zip(&step)
                .map(|(b, d)| b + factor * d)
                .collect();
            if let Some(next) = x.evaluate(rows, train, &proposal) {
                let tolerance = 64. * f64::EPSILON * (1. + last.loss.abs());
                if next.loss < last.loss
                    || (next.loss <= last.loss + tolerance && next.max_score < last.max_score)
                {
                    accepted = Some((proposal, next));
                    break;
                }
            }
            factor *= 0.5;
        }
        let Some((new_beta, next)) = accepted else {
            break;
        };
        beta = new_beta;
        last = next;
    }
    Err(bad("growth.mfia.nonconvergence").into())
}

pub(super) fn fit(
    rows: &[Observation<'_>],
    terms: &[Term],
    meter: &mut WorkMeter<'_>,
) -> Result<Regression, KernelStop> {
    let all: Vec<_> = (0..rows.len()).collect();
    let fit = train_model(rows, &all, terms, meter, true)?;
    Ok(Regression {
        columns: fit.columns,
        coefficients: fit.coefficients,
        covariance: fit.covariance.ok_or_else(invalid)?,
        observations: all.len(),
        iterations: fit.iterations,
        max_abs_score: fit.max_abs_score,
    })
}

pub(super) fn select(
    rows: &[Observation<'_>],
    candidates: &[Term],
    meter: &mut WorkMeter<'_>,
) -> Result<(Regression, Selection), KernelStop> {
    let ids: Vec<_> = rows.iter().map(|r| r.id).collect();
    let selection = cv::forward(&ids, candidates, meter, |terms, fold, meter| {
        let model = train_model(rows, &fold.train, terms, meter, false)?;
        fold.test
            .iter()
            .map(|&i| {
                let row = &rows[i];
                row.response
                    .held(predict(&model.columns, &model.coefficients, row.input)?)
            })
            .collect()
    })?;
    let model = fit(rows, &selection.terms(), meter)?;
    Ok((model, selection))
}
