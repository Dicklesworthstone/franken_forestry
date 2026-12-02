//! Checked, supplied stochastic price scenarios (§19.7–19.9, part of BD-198).
//!
//! States retain unrounded binary64 prices and logs, plus exact monetary
//! provenance for the supplied opening and true identity transitions. Monetary
//! export is separate, so rounded cents never feed the next transition. The
//! Gaussian laws are model assumptions; finite Philox sampling and floating
//! arithmetic do not make them exact or calibrated financial forecasts.

mod normal;
mod record;

use super::{
    ExactPrice, MarketContext, MarketError, MonetaryContext, NotCalibrated, PriceBasis,
    PriceExport, WorldConditionId,
};
use fforest_claim::claim::evidence;
use fforest_core::{
    ids::{Digest32, EvidenceRef},
    lift::{det, philox::philox4x32_10},
    money::{
        Money, Rounding,
        wide::{WideFrac, WideInt, WorkBudget},
    },
    refusal::{self, RefusalCode},
    time::{ForestTime, YearFraction},
    units::{EvidenceClass, Ratio},
};
use std::fmt;

pub const MAX_PROCESS_STEPS: usize = 65_536;
pub const MAX_PROCESS_INPUT_BYTES: usize = 1024 * 1024;
pub const MAX_PROCESS_RECORD_BYTES: usize = 64 * 1024 * 1024;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OuAnchor {
    LongRunLogMedian(Money),
    LongRunArithmeticMean(Money),
}

/// Exact declarations are retained even though the stochastic kernel
/// explicitly approximates them in binary64. Regime and seasonal sigma apply
/// to each sampled level, as specified by §19.7, not per square-root year.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PriceProcessSpec {
    MeanReverting {
        anchor: OuAnchor,
        half_life: YearFraction,
        sigma: Ratio,
        step: YearFraction,
    },
    NearRandomWalk {
        sigma: Ratio,
        step: YearFraction,
    },
    RegimeShift {
        levels: [Money; 2],
        p_stay: [Ratio; 2],
        sigma: Ratio,
        step: YearFraction,
    },
    Seasonal {
        base: Money,
        quarterly_mult: [Ratio; 4],
        sigma: Ratio,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProcessEvidence {
    pub source: EvidenceRef,
    pub class: EvidenceClass,
}

/// Already supplied draw key. This uses the §12.4 word layout also used by
/// the core lift goldens; it does not derive or admit a KernelCtl secret key,
/// identity tuple, replicate key, or registered kernel word.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SuppliedDrawKey {
    pub seed: u64,
    pub tile: u32,
    pub kernel: u32,
}
impl SuppliedDrawKey {
    pub fn draw(self, counter: u64) -> PriceDraw {
        PriceDraw::from_words(philox4x32_10(
            [
                counter as u32,
                (counter >> 32) as u32,
                self.tile,
                self.kernel,
            ],
            [self.seed as u32, (self.seed >> 32) as u32],
        ))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriceDraw {
    words: [u32; 4],
    normal: f64,
}
impl PriceDraw {
    fn from_words(words: [u32; 4]) -> Self {
        Self {
            words,
            normal: normal::normal(words[0]),
        }
    }
    pub fn words(&self) -> [u32; 4] {
        self.words
    }
    pub fn uniform(&self) -> f64 {
        normal::uniform(self.words[0])
    }
    pub fn normal(&self) -> f64 {
        self.normal
    }
    pub fn switch_uniform(&self) -> f64 {
        normal::uniform(self.words[1])
    }
}

/// Regime is the current regime before the next switch. Quarter is the next
/// quarter to sample (one through four). Scalar is required by OU/NRW.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProcessPosition {
    Scalar,
    Regime(u8),
    Quarter(u8),
}

/// Dated realization/release supplied by the scenario author. No civil-date
/// conversion from YearFraction is inferred. A realization can be released at
/// or after its effective time. Announced future market events are separate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PriceRelease {
    pub effective_at: ForestTime,
    pub available_at: ForestTime,
    pub source: EvidenceRef,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProcessPrice {
    process: Digest32,
    major_units: f64,
    exact_opening_money: Option<Money>,
}
impl ProcessPrice {
    /// Numerical process coordinate in major units per the retained PriceBasis.
    /// When exact_opening_money is present, monetary comparisons and settlement
    /// use that exact amount instead of this binary64 approximation.
    pub fn major_units(&self) -> f64 {
        self.major_units
    }
    pub fn process(&self) -> Digest32 {
        self.process
    }
    /// Supplied exact opening amount, retained only through true identity
    /// transitions. A generated price never acquires this provenance merely
    /// because its computed binary64 happens to equal the opening bits.
    pub fn exact_opening_money(&self) -> Option<&Money> {
        self.exact_opening_money.as_ref()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProcessState {
    price: ProcessPrice,
    log_price: f64,
    position: ProcessPosition,
    key: SuppliedDrawKey,
    next_counter: u64,
    previous_effective: Option<ForestTime>,
}
impl ProcessState {
    pub fn price(&self) -> &ProcessPrice {
        &self.price
    }
    pub fn position(&self) -> ProcessPosition {
        self.position
    }
    pub fn key(&self) -> SuppliedDrawKey {
        self.key
    }
    pub fn next_counter(&self) -> u64 {
        self.next_counter
    }
    pub fn previous_effective(&self) -> Option<ForestTime> {
        self.previous_effective
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DatedPrice {
    release: PriceRelease,
    counter: u64,
    draw: PriceDraw,
    sampled_position: ProcessPosition,
    state: ProcessState,
}
impl DatedPrice {
    pub fn release(&self) -> PriceRelease {
        self.release
    }
    pub fn counter(&self) -> u64 {
        self.counter
    }
    pub fn draw(&self) -> PriceDraw {
        self.draw
    }
    pub fn sampled_position(&self) -> ProcessPosition {
        self.sampled_position
    }
    pub fn price(&self) -> &ProcessPrice {
        self.state.price()
    }
    pub fn next_state(&self) -> &ProcessState {
        &self.state
    }
}

/// Released observation view. Neither accessors nor Debug disclose the RNG
/// key, draw, counter, hidden regime, or continuation state. The underlying
/// full path is still an author-side diagnostic, not a process-isolation wall.
#[derive(Clone, Copy)]
pub struct ReleasedPrice<'a> {
    row: &'a DatedPrice,
}
impl ReleasedPrice<'_> {
    pub fn release(&self) -> PriceRelease {
        self.row.release
    }
    pub fn price(&self) -> &ProcessPrice {
        self.row.price()
    }
}
impl fmt::Debug for ReleasedPrice<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReleasedPrice")
            .field("release", &self.release())
            .field("price", &self.price())
            .finish()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PricePath {
    process: PriceProcess,
    opening: ProcessState,
    observations: Vec<DatedPrice>,
}
impl PricePath {
    pub fn process(&self) -> &PriceProcess {
        &self.process
    }
    pub fn opening(&self) -> &ProcessState {
        &self.opening
    }
    pub fn observations(&self) -> &[DatedPrice] {
        &self.observations
    }
    pub fn final_state(&self) -> &ProcessState {
        self.observations
            .last()
            .map_or(&self.opening, DatedPrice::next_state)
    }
    pub fn as_known_at(&self, at: ForestTime) -> impl Iterator<Item = ReleasedPrice<'_>> {
        self.observations
            .iter()
            .filter(move |row| row.release.available_at <= at)
            .map(|row| ReleasedPrice { row })
    }
    pub fn p8_bytes(&self) -> Result<Vec<u8>, ProcessError> {
        record::path(self)
    }
    pub fn digest(&self) -> Result<Digest32, ProcessError> {
        Ok(Digest32::derive(
            "FFOREST-SUPPLIED-PRICE-PATH-2",
            &self.p8_bytes()?,
        ))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Compiled {
    Ou {
        target_log: f64,
        complement: f64,
        innovation: f64,
        stationary_variance: f64,
    },
    Walk {
        drift: f64,
        innovation: f64,
    },
    Regime {
        log_levels: [f64; 2],
        sigma: f64,
        correction: f64,
    },
    Seasonal {
        log_levels: [f64; 4],
        sigma: f64,
        correction: f64,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct PriceProcess {
    spec: PriceProcessSpec,
    price_basis: PriceBasis,
    opening: Money,
    opening_value: f64,
    money: MonetaryContext,
    condition: WorldConditionId,
    source: ProcessEvidence,
    evidence: EvidenceClass,
    compiled: Compiled,
    input_bytes: Vec<u8>,
    id: Digest32,
}

impl PriceProcess {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        spec: PriceProcessSpec,
        price_basis: PriceBasis,
        opening: Money,
        condition: WorldConditionId,
        source: ProcessEvidence,
        context: &MarketContext<'_>,
        work_limit: u64,
    ) -> Result<Self, ProcessError> {
        let mut work = WorkBudget::new(work_limit).map_err(MarketError::from)?;
        price_basis.check_registry(context.quantities)?;
        let money = MonetaryContext::new(&opening, context)?;
        let opening_value = money_value(&opening, &money, context)?;
        let level = |value: &Money| money_value(value, &money, context);
        let compiled = match &spec {
            PriceProcessSpec::MeanReverting {
                anchor,
                half_life,
                sigma,
                step,
            } => {
                let h = years(*half_life)?;
                let dt = years(*step)?;
                let sigma = volatility(*sigma)?;
                let kappa = std::f64::consts::LN_2 / h;
                let stationary_variance = sigma * sigma / (2.0 * kappa);
                finite(stationary_variance, "stationary variance")?;
                let (anchor, correction) = match anchor {
                    OuAnchor::LongRunLogMedian(m) => (level(m)?, 0.0),
                    OuAnchor::LongRunArithmeticMean(m) => (level(m)?, stationary_variance / 2.0),
                };
                let target_log = det::ln(anchor) - correction;
                // expm1 preserves a positive variance for small dt/half_life.
                let complement = -det::expm1(-kappa * dt);
                let innovation = sigma * det::sqrt(-det::expm1(-2.0 * kappa * dt) / (2.0 * kappa));
                finite(target_log, "OU target")?;
                finite(innovation, "OU innovation")?;
                Compiled::Ou {
                    target_log,
                    complement,
                    innovation,
                    stationary_variance,
                }
            }
            PriceProcessSpec::NearRandomWalk { sigma, step } => {
                let dt = years(*step)?;
                let sigma = volatility(*sigma)?;
                let variance = sigma * sigma * dt;
                finite(variance, "price-martingale variance")?;
                Compiled::Walk {
                    drift: -variance / 2.0,
                    innovation: sigma * det::sqrt(dt),
                }
            }
            PriceProcessSpec::RegimeShift {
                levels,
                p_stay,
                sigma,
                step,
            } => {
                years(*step)?;
                for p in p_stay {
                    probability(*p)?;
                }
                let sigma = volatility(*sigma)?;
                Compiled::Regime {
                    log_levels: [det::ln(level(&levels[0])?), det::ln(level(&levels[1])?)],
                    sigma,
                    correction: sigma * sigma / 2.0,
                }
            }
            PriceProcessSpec::Seasonal {
                base,
                quarterly_mult,
                sigma,
            } => {
                let sigma = volatility(*sigma)?;
                let base = level(base)?;
                let mut total = WideFrac::integer(0);
                let mut log_levels = [0.0; 4];
                for (q, multiplier) in quarterly_mult.iter().enumerate() {
                    if *multiplier <= Ratio::ZERO {
                        return Err(invalid("seasonal multiplier must be positive"));
                    }
                    total = total
                        .add(&WideFrac::from_ratio(*multiplier), &mut work)
                        .map_err(MarketError::from)?;
                    log_levels[q] = det::ln(base) + det::ln(multiplier.as_f64());
                }
                if total != WideFrac::integer(4) {
                    return Err(invalid("seasonal multipliers must average exactly one"));
                }
                Compiled::Seasonal {
                    log_levels,
                    sigma,
                    correction: sigma * sigma / 2.0,
                }
            }
        };
        let derived = evidence::meet(&EvidenceClass::Assumed, &source.class);
        let input_bytes = record::inputs(
            &spec,
            &price_basis,
            &opening,
            &money,
            condition,
            &source,
            &derived,
            context,
        )?;
        let id = Digest32::derive("FFOREST-SUPPLIED-PRICE-PROCESS-1", &input_bytes);
        Ok(Self {
            spec,
            price_basis,
            opening,
            opening_value,
            money,
            condition,
            source,
            evidence: derived,
            compiled,
            input_bytes,
            id,
        })
    }

    pub fn id(&self) -> Digest32 {
        self.id
    }
    pub fn spec(&self) -> &PriceProcessSpec {
        &self.spec
    }
    pub fn price_basis(&self) -> &PriceBasis {
        &self.price_basis
    }
    pub fn world_condition(&self) -> WorldConditionId {
        self.condition
    }
    pub fn source(&self) -> &ProcessEvidence {
        &self.source
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn calibration(&self) -> NotCalibrated {
        NotCalibrated
    }
    pub fn inputs_p8(&self) -> &[u8] {
        &self.input_bytes
    }
    pub fn is_martingale_control(&self) -> bool {
        matches!(self.spec, PriceProcessSpec::NearRandomWalk { .. })
    }
    pub fn step_years(&self) -> YearFraction {
        match self.spec {
            PriceProcessSpec::MeanReverting { step, .. }
            | PriceProcessSpec::NearRandomWalk { step, .. }
            | PriceProcessSpec::RegimeShift { step, .. } => step,
            PriceProcessSpec::Seasonal { .. } => {
                YearFraction::new_checked(1, 4).expect("quarter divides L")
            }
        }
    }

    /// Resume states are created only by this model. A first counter can select
    /// a supplied stream segment without guessing a replicate-key derivation.
    pub fn start(
        &self,
        key: SuppliedDrawKey,
        position: ProcessPosition,
        first_counter: u64,
    ) -> Result<ProcessState, ProcessError> {
        self.check_position(position)?;
        let log_price = finite(det::ln(self.opening_value), "opening log price")?;
        let mut price = self.price(self.opening_value)?;
        price.exact_opening_money = Some(self.opening.clone());
        Ok(ProcessState {
            price,
            log_price,
            position,
            key,
            next_counter: first_counter,
            previous_effective: None,
        })
    }

    pub fn advance(
        &self,
        state: &ProcessState,
        release: PriceRelease,
        context: &MarketContext<'_>,
    ) -> Result<DatedPrice, ProcessError> {
        self.check_context(context)?;
        self.advance_inner(state, release)
    }

    /// Entirely successful path or an error; the borrowed opening state is
    /// unchanged. max_steps can lower the fixed bound, never raise it.
    pub fn path(
        &self,
        start: &ProcessState,
        releases: &[PriceRelease],
        context: &MarketContext<'_>,
        max_steps: usize,
    ) -> Result<PricePath, ProcessError> {
        if max_steps > MAX_PROCESS_STEPS || releases.len() > max_steps {
            return Err(limit("price path exceeds its explicit step budget"));
        }
        self.check_context(context)?;
        self.check_state(start)?;
        let mut state = start.clone();
        let mut observations = Vec::with_capacity(releases.len());
        for release in releases {
            let observation = self.advance_inner(&state, *release)?;
            state = observation.state.clone();
            observations.push(observation);
        }
        Ok(PricePath {
            process: self.clone(),
            opening: start.clone(),
            observations,
        })
    }

    /// Analytic moments of the continuous law, not empirical calibration or
    /// exact moments of the finite uniform grid and binary64 implementation.
    pub fn stationary_mean(&self) -> Result<Option<ProcessPrice>, ProcessError> {
        match self.compiled {
            Compiled::Ou {
                target_log,
                stationary_variance,
                ..
            } => {
                let value = match &self.spec {
                    PriceProcessSpec::MeanReverting {
                        anchor: OuAnchor::LongRunArithmeticMean(m),
                        ..
                    } => raw_money(m, self.money.scale),
                    _ => det::exp(target_log + stationary_variance / 2.0),
                };
                Ok(Some(self.price(value)?))
            }
            _ => Ok(None),
        }
    }
    pub fn stationary_log_median(&self) -> Result<Option<ProcessPrice>, ProcessError> {
        match self.compiled {
            Compiled::Ou { target_log, .. } => {
                let value = match &self.spec {
                    PriceProcessSpec::MeanReverting {
                        anchor: OuAnchor::LongRunLogMedian(m),
                        ..
                    } => raw_money(m, self.money.scale),
                    _ => det::exp(target_log),
                };
                Ok(Some(self.price(value)?))
            }
            _ => Ok(None),
        }
    }

    /// One explicit HalfEven export. PriceExport retains the denominator and
    /// condition. Its fraction retains the supplied opening Money when that
    /// provenance survives; otherwise it represents the computed bits, not an
    /// exact analytic stochastic law. No rounded value re-enters this state.
    pub fn export(
        &self,
        price: &ProcessPrice,
        rounding: &Rounding,
        context: &MarketContext<'_>,
        work_limit: u64,
    ) -> Result<PriceExport, ProcessError> {
        let mut work = WorkBudget::new(work_limit).map_err(MarketError::from)?;
        let exact = self.exact_price(price, context, &mut work)?;
        Ok(exact.to_money(rounding, context, work.limit() - work.used())?)
    }

    /// Internal economic consumers multiply the computed price by quantity
    /// before exporting cash. Keep their exact arithmetic on one shared meter;
    /// rounding a unit price here would introduce a second settlement rounding.
    pub(crate) fn exact_price(
        &self,
        price: &ProcessPrice,
        context: &MarketContext<'_>,
        work: &mut WorkBudget,
    ) -> Result<ExactPrice, ProcessError> {
        self.check_context(context)?;
        self.check_price(price)?;
        let value = match price.exact_opening_money() {
            Some(amount) => WideFrac::new(
                WideInt::from_i128(amount.mantissa),
                WideInt::from_u128(10)
                    .pow(u128::from(self.money.scale), work)
                    .map_err(MarketError::from)?,
                work,
            )
            .map_err(MarketError::from)?,
            None => binary_fraction(price.major_units, work)?,
        };
        Ok(ExactPrice {
            condition: self.condition,
            calibration: NotCalibrated,
            price_basis: self.price_basis.clone(),
            money: self.money.clone(),
            value,
        })
    }

    fn price(&self, value: f64) -> Result<ProcessPrice, ProcessError> {
        positive(value, "generated price (no clipping or underflow-to-zero)")?;
        Ok(ProcessPrice {
            process: self.id,
            major_units: value,
            exact_opening_money: None,
        })
    }
    fn check_price(&self, value: &ProcessPrice) -> Result<(), ProcessError> {
        if value.process != self.id {
            return Err(mismatch("price belongs to a different process"));
        }
        positive(value.major_units, "state price")?;
        if value.exact_opening_money.as_ref().is_some_and(|amount| {
            amount != &self.opening || value.major_units.to_bits() != self.opening_value.to_bits()
        }) {
            return Err(mismatch(
                "exact opening provenance differs from the admitted opening",
            ));
        }
        Ok(())
    }
    fn check_context(&self, context: &MarketContext<'_>) -> Result<(), ProcessError> {
        self.price_basis.check_registry(context.quantities)?;
        self.money.check_current(context)?;
        Ok(())
    }
    fn check_state(&self, state: &ProcessState) -> Result<(), ProcessError> {
        self.check_price(&state.price)?;
        self.check_position(state.position)?;
        finite(state.log_price, "state log price")?;
        Ok(())
    }
    fn check_position(&self, position: ProcessPosition) -> Result<(), ProcessError> {
        match (self.compiled, position) {
            (Compiled::Ou { .. } | Compiled::Walk { .. }, ProcessPosition::Scalar)
            | (Compiled::Regime { .. }, ProcessPosition::Regime(0..=1))
            | (Compiled::Seasonal { .. }, ProcessPosition::Quarter(1..=4)) => Ok(()),
            _ => Err(invalid(
                "position must match the process: scalar, regime 0..1, or next quarter 1..4",
            )),
        }
    }
    fn advance_inner(
        &self,
        state: &ProcessState,
        release: PriceRelease,
    ) -> Result<DatedPrice, ProcessError> {
        self.check_state(state)?;
        if release.available_at < release.effective_at {
            return Err(invalid(
                "a generated price realization cannot be released before its effective time",
            ));
        }
        if state
            .previous_effective
            .is_some_and(|previous| release.effective_at <= previous)
        {
            return Err(invalid(
                "effective price dates must strictly increase across resumed paths",
            ));
        }
        let next_counter = state
            .next_counter
            .checked_add(1)
            .ok_or_else(|| limit("Philox counter exhausted"))?;
        let draw = state.key.draw(state.next_counter);
        self.transition(state, release, draw, next_counter)
    }
    fn transition(
        &self,
        state: &ProcessState,
        release: PriceRelease,
        draw: PriceDraw,
        next_counter: u64,
    ) -> Result<DatedPrice, ProcessError> {
        let z = finite(draw.normal, "Normal draw")?;
        let mut sampled_position = state.position;
        let mut position = state.position;
        let log_price = match self.compiled {
            Compiled::Ou {
                target_log,
                complement,
                innovation,
                ..
            } => state.log_price + complement * (target_log - state.log_price) + innovation * z,
            Compiled::Walk { drift, innovation } => state.log_price + drift + innovation * z,
            Compiled::Regime {
                log_levels,
                sigma,
                correction,
            } => {
                let ProcessPosition::Regime(k) = state.position else {
                    unreachable!("checked")
                };
                let PriceProcessSpec::RegimeShift { p_stay, .. } = &self.spec else {
                    unreachable!("compiled")
                };
                // Exact comparison of (out[1]+1/2)/2^32 with rational p_stay.
                // Products fit u128: 33+64 and 63+33 significant bits.
                let probability = p_stay[usize::from(k)];
                let stays = (2 * u128::from(draw.words[1]) + 1) * u128::from(probability.den())
                    < (probability.num() as u128) * (1_u128 << 33);
                let k = if stays { k } else { 1 - k };
                sampled_position = ProcessPosition::Regime(k);
                position = sampled_position;
                log_levels[usize::from(k)] - correction + sigma * z
            }
            Compiled::Seasonal {
                log_levels,
                sigma,
                correction,
            } => {
                let ProcessPosition::Quarter(q) = state.position else {
                    unreachable!("checked")
                };
                position = ProcessPosition::Quarter(q % 4 + 1);
                log_levels[usize::from(q - 1)] - correction + sigma * z
            }
        };
        finite(log_price, "transition log price")?;
        // Only a declared zero-volatility martingale is an identity step.
        // Preserve its exact monetary provenance as well as its numeric bits.
        // Equality of a generated price to opening bits proves no provenance.
        let price = if matches!(&self.spec, PriceProcessSpec::NearRandomWalk { sigma, .. } if *sigma == Ratio::ZERO)
        {
            state.price.clone()
        } else {
            self.price(det::exp(log_price))?
        };
        Ok(DatedPrice {
            release,
            counter: state.next_counter,
            draw,
            sampled_position,
            state: ProcessState {
                price,
                log_price,
                position,
                key: state.key,
                next_counter,
                previous_effective: Some(release.effective_at),
            },
        })
    }
}

/// The registered 178 row is not complete in core's Refusal catalogue. This
/// typed failure carries its code and role guidance, without fabricating a
/// full Refusal envelope or a ConfirmationTask freeze receipt.
pub fn require_martingale_control(
    timing_sensitive: bool,
    processes: &[PriceProcess],
    verb: Option<&str>,
) -> Result<(), ProcessError> {
    if let Some(verb) = verb {
        if verb.is_empty()
            || verb.len() > 1024
            || verb.trim() != verb
            || verb.chars().any(char::is_control)
        {
            return Err(mismatch("invalid timing verb description"));
        }
    }
    if timing_sensitive && !processes.iter().any(PriceProcess::is_martingale_control) {
        return Err(ProcessError::MissingMartingaleControl {
            verb: verb.map(str::to_owned),
        });
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProcessError {
    Market(MarketError),
    MissingMartingaleControl { verb: Option<String> },
}
impl ProcessError {
    pub fn code(&self) -> Option<RefusalCode> {
        match self {
            Self::Market(error) => error.code(),
            Self::MissingMartingaleControl { .. } => Some(RefusalCode(178)),
        }
    }
    pub fn required_role(&self) -> Option<&'static str> {
        matches!(self, Self::MissingMartingaleControl { .. }).then_some("qual:admin")
    }
}
impl From<MarketError> for ProcessError {
    fn from(error: MarketError) -> Self {
        Self::Market(error)
    }
}
impl fmt::Display for ProcessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Market(error) => error.fmt(f),
            Self::MissingMartingaleControl { verb } => write!(
                f,
                "FFOREST-REF-178: qual:admin must add a NearRandomWalk condition{}",
                verb.as_ref().map_or(String::new(), |v| format!(" for {v}"))
            ),
        }
    }
}
impl std::error::Error for ProcessError {}

fn invalid(detail: &str) -> ProcessError {
    MarketError::at(refusal::code(210), "market.process", detail).into()
}
fn mismatch(detail: &str) -> ProcessError {
    MarketError::at(refusal::code(218), "market.process", detail).into()
}
fn limit(detail: &str) -> ProcessError {
    MarketError::at(refusal::code(242), "market.process", detail).into()
}
fn finite(value: f64, detail: &str) -> Result<f64, ProcessError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(invalid(detail))
    }
}
fn positive(value: f64, detail: &str) -> Result<f64, ProcessError> {
    if value.is_finite() && value > 0.0 {
        Ok(value)
    } else {
        Err(invalid(detail))
    }
}
fn probability(value: Ratio) -> Result<(), ProcessError> {
    if (Ratio::ZERO..=Ratio::ONE).contains(&value) {
        Ok(())
    } else {
        Err(invalid("probability must be in [0,1]"))
    }
}
fn volatility(value: Ratio) -> Result<f64, ProcessError> {
    if value < Ratio::ZERO {
        Err(invalid("volatility cannot be negative"))
    } else {
        finite(value.as_f64(), "volatility")
    }
}
fn years(value: YearFraction) -> Result<f64, ProcessError> {
    // Numerical evaluation only: never constructs a timestamp or an identity.
    if value.num() <= 0 {
        return Err(invalid("half-life and step must be positive YearFractions"));
    }
    positive(value.num() as f64 / value.den() as f64, "year fraction")
}
fn raw_money(value: &Money, scale: u8) -> f64 {
    value.mantissa as f64 / det::powi(10.0, i32::from(scale))
}
fn money_value(
    value: &Money,
    money: &MonetaryContext,
    context: &MarketContext<'_>,
) -> Result<f64, ProcessError> {
    money.compatible(&MonetaryContext::new(value, context)?)?;
    positive(
        raw_money(value, money.scale),
        "all process prices and levels must be positive",
    )
}

/// Exact decomposition of computed bits for the existing monetary exporter.
/// No decimal parsing, cent rounding, or physical-unit coercion is involved.
fn binary_fraction(value: f64, work: &mut WorkBudget) -> Result<WideFrac, ProcessError> {
    positive(value, "exported price")?;
    let bits = value.to_bits();
    let raw_exponent = ((bits >> 52) & 0x7ff) as i32;
    let fraction = bits & ((1_u64 << 52) - 1);
    let (significand, exponent) = if raw_exponent == 0 {
        (fraction, -1074)
    } else {
        (fraction | (1_u64 << 52), raw_exponent - 1023 - 52)
    };
    let mut n = WideInt::from_u128(u128::from(significand));
    let mut d = WideInt::from_u128(1);
    if exponent >= 0 {
        n = n.shl(exponent as usize, work).map_err(MarketError::from)?;
    } else {
        d = d
            .shl((-exponent) as usize, work)
            .map_err(MarketError::from)?;
    }
    Ok(WideFrac::new(n, d, work).map_err(MarketError::from)?)
}

#[cfg(test)]
mod tests;
