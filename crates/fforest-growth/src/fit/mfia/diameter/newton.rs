//! Damped Newton estimation for an arbitrary set of M-FIA growth columns.
//! Each fold learns its own column scales and ecological reference level.
use super::likelihood::{Grid, Shocks};
use super::{expected_increment, invalid};
use crate::fit::cluster::CountyScoreMap;
use crate::fit::eiv::{
    EivConfig, EndpointLaw, LOG_SIGMA_MAX, LOG_SIGMA_MIN, MAX_NEWTON_ITERS, QuadratureTables,
    SCORE_CONVERGENCE_TOL, quadrature_tables,
};
use crate::fit::math::solve_linear;
use crate::fit::mfia::joint::CountyBlock;
use crate::fit::mfia::terms::Predictors;
use crate::fit::mfia::{Columns, StemObservation, Term, TreeTerms, bad};
use fforest_core::kernelctl::{KernelStop, WorkMeter};
use fforest_core::lift::det;

pub(super) struct Model {
    pub columns: Columns,
    pub beta: Vec<f64>,
    pub log_sigma: f64,
    pub block: Option<CountyBlock>,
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
    pub(super) fn sigma(&self) -> f64 {
        det::exp(self.log_sigma)
    }

    pub fn held(&self, row: &StemObservation, cfg: EivConfig) -> Result<(f64, f64), KernelStop> {
        let q = quadrature_tables();
        let grid = Grid::new(row, cfg, &q)?;
        let mut x = self
            .columns
            .values(Predictors::Tree(TreeTerms::from(row)))?;
        let mu = x.iter().zip(&self.beta).map(|(x, b)| x * b).sum();
        let point =
            expected_increment(row.initial_dbh_in, row.remper_y, mu, self.sigma(), cfg.law)?;
        let axes = axes(&self.columns);
        for (v, &a) in x.iter_mut().zip(&axes) {
            if a != 0 {
                *v = 1.;
            }
        }
        let eta = predictor(&axes, &x, &self.beta);
        let held = grid
            .evaluate(eta, &Shocks::new(self.sigma(), &q), &q)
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

// Near the MLE, derivatives from different stems nearly cancel. Round
// once more after carrying the residual from each addition. Keep the
// original iteration order for deterministic fitting.
#[derive(Default, Clone, Copy)]
struct Total {
    sum: f64,
    residual: f64,
}

impl Total {
    fn add(&mut self, term: f64) {
        let next = self.sum + term;
        self.residual += if self.sum.abs() >= term.abs() {
            (self.sum - next) + term
        } else {
            (term - next) + self.sum
        };
        self.sum = next;
    }
    fn value(self) -> f64 {
        self.sum + self.residual
    }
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
        let mut loss = Total::default();
        let mut score = vec![Total::default(); dim];
        let mut information = vec![0.; dim * dim];
        for r in &self.rows {
            let eta = predictor(&self.axes[..dim - 1], &r.factors, params);
            let d = r.grid.evaluate(eta, &shocks, &self.q)?;
            loss.add(d.nll);
            let group = county
                .0
                .entry(r.grid.stem.id.county)
                .or_insert_with(|| vec![0.; dim]);
            for (i, &a) in self.axes.iter().enumerate() {
                let g = d.score[a] * r.factors[i];
                score[i].add(g);
                group[i] += g;
                for (j, &b) in self.axes.iter().enumerate() {
                    information[i * dim + j] += d.information[a][b] * r.factors[i] * r.factors[j];
                }
            }
        }
        let loss = loss.value();
        let score: Vec<_> = score.into_iter().map(Total::value).collect();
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

/// With a latent endpoint, Newton can converge to a saddle even when
/// score dot step is positive. Require a positive quadratic model in
/// *all* directions, damping only the proposal. Neither the final test
/// nor the covariance ever sees a damped information matrix.
fn ascent(information: &[f64], score: &[f64]) -> Option<Vec<f64>> {
    let dim = score.len();
    let mut candidate = information.to_vec();
    let mut lambda = 0.;
    for _ in 0..15 {
        if positive(&candidate, dim)
            && let Some(step) = solve_linear(dim, &candidate, score)
        {
            let slope: f64 = step.iter().zip(score).map(|(x, s)| x * s).sum();
            if slope.is_finite() && slope > 0. {
                return Some(step);
            }
        }
        lambda = if lambda == 0. { 1e-5 } else { lambda * 10. };
        for i in 0..dim {
            let j = i * dim + i;
            candidate[j] = information[j] + lambda * (1. + information[j].abs());
        }
    }
    None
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
    let mut value = matrix.evaluate(&beta).ok_or_else(invalid)?;
    for iterations in 0..=MAX_NEWTON_ITERS {
        meter.checkpoint()?;
        if value.max_score <= SCORE_CONVERGENCE_TOL {
            if !positive(&value.information, dim) {
                return Err(invalid());
            }
            // The inverse must exist for each fold too. Only the final
            // refit needs to retain its county scores.
            let block = CountyBlock::new(&value.information, value.county, &matrix.scale)?;
            let log_sigma = beta.pop().ok_or_else(invalid)?;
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
                log_sigma,
                block: with_cov.then_some(block),
                iterations,
                max_score: value.max_score,
            });
        }
        if iterations == MAX_NEWTON_ITERS {
            break;
        }
        meter.step_solver_iters(1)?;
        let step = ascent(&value.information, &value.score).ok_or_else(invalid)?;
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
                // Same line-search allowance as the fixed-column endpoint
                // fitter. An indistinguishable loss still has to improve
                // the original-unit score. Only the score test above can
                // establish convergence.
                let roundoff = 1e-11 * (1. + value.loss.abs());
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
            eprintln!(
                "M-FIA backtracking stopped after {iterations} steps, score={}",
                value.max_score
            );
            break;
        };
        beta = new_beta;
        value = new_value;
    }
    #[cfg(test)]
    eprintln!(
        "M-FIA nonconvergence {terms:?}, n={}, score={} loss={}",
        train.len(),
        value.max_score,
        value.loss
    );
    Err(bad("growth.mfia.diameter_nonconvergence").into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mfia_ascent_rejects_saddle_despite_positive_directional_derivative() {
        let info = [2., 0., 0., -1.];
        let gradient = [3., 1.];
        let raw = solve_linear(2, &info, &gradient).unwrap();
        assert!(3. * raw[0] + raw[1] > 0. && raw[1] < 0.);
        let step = ascent(&info, &gradient).unwrap();
        assert!(step[0] > 0. && step[1] > 0.);
        assert!(!positive(&info, 2));
        assert_eq!(ascent(&info, &[0., 0.]), None);
        assert_eq!(ascent(&[2., 0., 0., 4.], &gradient).unwrap(), [1.5, 0.25]);
    }
}
