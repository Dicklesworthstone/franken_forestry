//! Damped Newton estimation for an arbitrary set of M-FIA growth columns.
//! Each fold learns its own column scales and ecological reference level.
use super::likelihood::{Grid, Shocks};
use super::{expected_increment, invalid};
use crate::fit::cluster::{CountyScoreMap, Cr1Covariance, bread_from_neg_hessian, cr1};
use crate::fit::eiv::{
    EivConfig, EndpointLaw, LOG_SIGMA_MAX, LOG_SIGMA_MIN, MAX_NEWTON_ITERS, QuadratureTables,
    SCORE_CONVERGENCE_TOL, quadrature_tables, solve_free_newton,
};
use crate::fit::math::solve_linear;
use crate::fit::mfia::terms::Predictors;
use crate::fit::mfia::{Columns, StemObservation, Term, TreeTerms, bad};
use fforest_core::kernelctl::{KernelStop, WorkMeter};
use fforest_core::lift::det;

pub(super) struct Model {
    pub columns: Columns,
    pub beta: Vec<f64>,
    pub sigma: f64,
    pub covariance: Option<Cr1Covariance>,
    pub iterations: usize,
    pub max_score: f64,
}

/// Map the design to (constant, log diameter, squared diameter).
/// The design always starts with an intercept, and the group of
/// ecological dummy columns can be empty.
fn axes(columns: &Columns) -> Vec<usize> {
    let mut axes = vec![0];
    for term in &columns.terms {
        match term {
            Term::LogDiameter => axes.push(1),
            Term::DiameterSquared => axes.push(2),
            Term::EcoUnit => axes.extend(std::iter::repeat_n(0, columns.eco.indicators.len())),
            _ => axes.push(0),
        }
    }
    axes
}

fn predictor(axes: &[usize], factors: &[f64], beta: &[f64]) -> [f64; 3] {
    let mut eta = [0.; 3];
    for ((&k, &x), &b) in axes.iter().zip(factors).zip(beta) {
        eta[k] += x * b;
    }
    eta
}

impl Model {
    pub fn held(&self, row: &StemObservation, cfg: EivConfig) -> Result<(f64, f64), KernelStop> {
        let q = quadrature_tables();
        let grid = Grid::new(row, cfg, &q)?;
        let mut x = self
            .columns
            .values(Predictors::Tree(TreeTerms::from(row)))?;
        let mu = x.iter().zip(&self.beta).map(|(x, b)| x * b).sum();
        let point = expected_increment(row.initial_dbh_in, row.remper_y, mu, self.sigma, cfg.law)?;
        let axes = axes(&self.columns);
        for (v, &a) in x.iter_mut().zip(&axes) {
            if a != 0 {
                *v = 1.;
            }
        }
        let eta = predictor(&axes, &x, &self.beta);
        let held = grid
            .evaluate(eta, &Shocks::new(self.sigma, &q), &q)
            .ok_or_else(invalid)?;
        Ok((point, held.nll))
    }
}

struct Row<'a> {
    grid: Grid<'a>,
    factors: Vec<f64>,
}

struct Matrix<'a> {
    rows: Vec<Row<'a>>,
    /// Last column is ln σ, with scale 1.
    scale: Vec<f64>,
    axes: Vec<usize>,
    q: QuadratureTables,
}

struct Evaluation {
    loss: f64,
    score: Vec<f64>,
    information: Vec<f64>,
    county: CountyScoreMap,
    max_score: f64,
}

impl<'a> Matrix<'a> {
    fn prepare(
        stems: &[&'a StemObservation],
        train: &[usize],
        columns: &Columns,
        cfg: EivConfig,
    ) -> Result<(Self, Vec<f64>), KernelStop> {
        let EndpointLaw::AdrGrow07InsideBark { bark_ratio } = cfg.law else {
            return Err(invalid());
        };
        let q = quadrature_tables();
        let mut rows = Vec::with_capacity(train.len());
        let mut axes = axes(columns);
        let n = axes.len();
        if train.len() <= n {
            return Err(bad("growth.mfia.underdetermined").into());
        }
        let mut scale = vec![0.0_f64; n];
        let mut observed = Vec::with_capacity(train.len());
        for &i in train {
            let stem = stems[i];
            let grid = Grid::new(stem, cfg, &q)?;
            let factors = columns.values(Predictors::Tree(TreeTerms::from(stem)))?;
            if factors.len() != n {
                return Err(invalid());
            }
            for (max, x) in scale.iter_mut().zip(&factors) {
                *max = max.max(x.abs());
            }
            // Approximate the response only to start Newton. Neither the
            // likelihood nor its denominator drops or floors a measurement.
            let d = stem.initial_dbh_in;
            let dg = (grid.closing - d) * 5. / stem.remper_y;
            let dds = dg.max(0.) * (2. * d + dg) * bark_ratio * bark_ratio;
            observed.push(det::ln(dds.max(0.25)));
            rows.push(Row { grid, factors });
        }
        if scale.contains(&0.) {
            return Err(bad("growth.mfia.rank").into());
        }
        let mut normal = vec![0.; n * n];
        let mut rhs = vec![0.; n];
        for (r, &y) in rows.iter_mut().zip(&observed) {
            for (x, s) in r.factors.iter_mut().zip(&scale) {
                *x /= s;
            }
            for (i, &x) in r.factors.iter().enumerate() {
                rhs[i] += x * y;
                for (j, &z) in r.factors.iter().enumerate() {
                    normal[i * n + j] += x * z;
                }
            }
        }
        let mut start = solve_linear(n, &normal, &rhs).ok_or_else(|| bad("growth.mfia.rank"))?;
        let mut rss = 0.;
        for (r, &y) in rows.iter_mut().zip(&observed) {
            let residual = y - r
                .factors
                .iter()
                .zip(&start)
                .map(|(x, b)| x * b)
                .sum::<f64>();
            rss += residual * residual;
            // Re-evaluate the two diameter terms at each integration node.
            for (j, &a) in axes.iter().enumerate() {
                if a != 0 {
                    r.factors[j] = 1. / scale[j];
                }
            }
            r.factors.push(1.);
        }
        let sd = det::sqrt(rss / (rows.len() - n) as f64).clamp(0.20, 0.80);
        start.push(det::ln(sd));
        axes.push(3);
        scale.push(1.);
        Ok((
            Self {
                rows,
                scale,
                axes,
                q,
            },
            start,
        ))
    }

    fn evaluate(&self, params: &[f64]) -> Option<Evaluation> {
        let dim = self.scale.len();
        if !params.iter().all(|b| b.is_finite())
            || !(LOG_SIGMA_MIN..=LOG_SIGMA_MAX).contains(&params[dim - 1])
        {
            return None;
        }
        let shocks = Shocks::new(det::exp(params[dim - 1]), &self.q);
        let mut county = CountyScoreMap::default();
        let mut loss = 0.;
        let mut score = vec![0.; dim];
        let mut information = vec![0.; dim * dim];
        for r in &self.rows {
            let eta = predictor(&self.axes[..dim - 1], &r.factors, params);
            let d = r.grid.evaluate(eta, &shocks, &self.q)?;
            loss += d.nll;
            let group = county
                .0
                .entry(r.grid.stem.id.county)
                .or_insert_with(|| vec![0.; dim]);
            for (i, &a) in self.axes.iter().enumerate() {
                let g = d.score[a] * r.factors[i];
                score[i] += g;
                group[i] += g;
                for (j, &b) in self.axes.iter().enumerate() {
                    information[i * dim + j] += d.information[a][b] * r.factors[i] * r.factors[j];
                }
            }
        }
        if !loss.is_finite() || !information.iter().chain(&score).all(|x| x.is_finite()) {
            return None;
        }
        let max_score = score
            .iter()
            .zip(&self.scale)
            .map(|(s, c)| (s * c).abs())
            .fold(0.0, f64::max);
        Some(Evaluation {
            loss,
            score,
            information,
            county,
            max_score,
        })
    }
}

/// Reject a stationary saddle as well as singular observed information.
/// This check operates on a scaled copy and never regularizes the report.
fn positive(matrix: &[f64], dim: usize) -> bool {
    let mut l = vec![0.; dim * dim];
    for i in 0..dim {
        for j in 0..=i {
            let mut a = matrix[i * dim + j];
            for k in 0..j {
                a -= l[i * dim + k] * l[j * dim + k];
            }
            if i == j {
                if a <= 0. || !a.is_finite() {
                    return false;
                }
                l[i * dim + i] = det::sqrt(a);
            } else {
                l[i * dim + j] = a / l[j * dim + j];
            }
        }
    }
    true
}

pub(super) fn fit(
    stems: &[&StemObservation],
    train: &[usize],
    terms: &[Term],
    cfg: EivConfig,
    meter: &mut WorkMeter<'_>,
    with_cov: bool,
) -> Result<Model, KernelStop> {
    meter.step_solver_iters(1)?;
    let columns = Columns::new(
        terms,
        train.iter().map(|&i| (&stems[i].condition.site.eco, 1)),
    );
    let (matrix, mut beta) = Matrix::prepare(stems, train, &columns, cfg)?;
    let dim = beta.len();
    let free: Vec<_> = (0..dim).collect();
    let mut value = matrix.evaluate(&beta).ok_or_else(invalid)?;
    for iterations in 0..=MAX_NEWTON_ITERS {
        meter.checkpoint()?;
        if value.max_score <= SCORE_CONVERGENCE_TOL {
            if !positive(&value.information, dim) {
                return Err(invalid());
            }
            let bread = bread_from_neg_hessian(dim, &value.information)?;
            let covariance = if with_cov {
                let mut cov = cr1(&bread, &value.county)?;
                for (i, v) in cov.entries.iter_mut().enumerate() {
                    *v /= matrix.scale[i / dim] * matrix.scale[i % dim];
                }
                Some(cov.validated()?)
            } else {
                None
            };
            let sigma = det::exp(beta.pop().ok_or_else(invalid)?);
            for (b, s) in beta.iter_mut().zip(&matrix.scale) {
                *b /= s;
            }
            if !beta.iter().all(|b| b.is_finite()) {
                return Err(invalid());
            }
            meter.checkpoint()?;
            return Ok(Model {
                columns,
                beta,
                sigma,
                covariance,
                iterations,
                max_score: value.max_score,
            });
        }
        if iterations == MAX_NEWTON_ITERS {
            break;
        }
        meter.step_solver_iters(1)?;
        let step =
            solve_free_newton(dim, &value.information, &value.score, &free).ok_or_else(invalid)?;
        let mut accepted = None;
        let mut factor = 1.;
        for _ in 0..32 {
            meter.checkpoint()?;
            let proposal: Vec<_> = beta
                .iter()
                .zip(&step)
                .map(|(b, s)| b + factor * s)
                .collect();
            if let Some(next) = matrix.evaluate(&proposal) {
                let roundoff = 64. * f64::EPSILON * (1. + value.loss.abs());
                if next.loss < value.loss
                    || (next.loss <= value.loss + roundoff && next.max_score < value.max_score)
                {
                    accepted = Some((proposal, next));
                    break;
                }
            }
            factor *= 0.5;
        }
        let Some((new_beta, new_value)) = accepted else {
            #[cfg(test)]
            eprintln!("backtracking {iterations} {step:?}");
            break;
        };
        beta = new_beta;
        value = new_value;
    }
    #[cfg(test)]
    eprintln!("failure {terms:?} {} {:?} {:?} {beta:?} {}", train.len(), matrix.scale, value.score, value.max_score);
    Err(bad("growth.mfia.diameter_nonconvergence").into())
}
