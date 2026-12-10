//! FS-1 treatment response card selection, causal target semantics, multi-treatment interaction
//! resolution, cohort-age/Reineke-SDI helpers, and `B3D-LEAD-21e` planting-density dose rules
//! (`BD-171`, `ADR-REG-04`, `INV-REG-5`, `INV-GROW-10`, `INV-GROW-16`, `B3D-WP-05a-10`,
//! `B3D-WP-05a-11`, `B3D-WP-05a-74`, `B3D-WP-05a-76`, `B3D-WP-05a-77`, `B3D-WP-05b-14`,
//! `B3D-LEAD-21e`).
//!
//! Strictly K0-bound and I/O-free: imports only `fforest-core` (S0), `super::growth`,
//! `super::elicit`, and `std` — never `state`, `families`, `inventory`, or `regen`.

use super::elicit::{CardLineage, validate_card_lineage};
use super::growth::{
    EffectiveDensity, InteractionRule, ResponseCard, ResponseForm, ResponseTarget, StandMetrics,
    TreatmentKind,
};
use fforest_core::canonical::{
    self, Canonical, Error as CanonicalError, Value, obj, require_fields,
};
use fforest_core::data_contract::{
    FIA_UNIT_INCHES, FIA_UNIT_TREES_PER_ACRE, SpeciesCode,
};
use fforest_core::ids::{CardRef, Digest32, MemberId, WorldKind};
use fforest_core::lift::det;
use fforest_core::refusal::{REF_105, REF_109, REF_143, REF_218, Refusal};
use fforest_core::units::{BasisSet, EvidenceClass, Interval, MeasUnit, QtyValue, Ratio};
use std::collections::BTreeSet;

/// Domain separation label for `GrowthCard` v1 `CardRef` digests (`B3D-WP-05a-10`).
pub const GROWTH_CARD_DOMAIN: &str = "GrowthCard";
/// Dimensionless `"1"` unit row from `registries/units.toml`.
pub const UNIT_DIMENSIONLESS: MeasUnit = MeasUnit(1);

fn ref_109(locator: &str) -> Refusal {
    Refusal::at(REF_109, locator).expect("registered REF_109")
}

fn ref_143(locator: &str) -> Refusal {
    Refusal::at(REF_143, locator).expect("registered REF_143")
}

fn ref_218(locator: &str) -> Refusal {
    Refusal::at(REF_218, locator).expect("registered REF_218")
}

fn read_field<T: Canonical>(value: &Value, key: &str) -> Result<T, CanonicalError> {
    let field = value
        .get(key)
        .ok_or_else(|| CanonicalError::new(0, format!("missing field `{key}`")))?;
    T::from_value(field)
}

/// Species-group declaration attached to a `Response` `GrowthCard` (`B3D-LEAD-21e`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpeciesGroupDef {
    pub name: String,
    pub species: Vec<SpeciesCode>,
}

impl Canonical for SpeciesGroupDef {
    fn to_value(&self) -> Value {
        obj([
            ("name", self.name.to_value()),
            ("species", self.species.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(value, &["name", "species"])?;
        Ok(Self {
            name: read_field(value, "name")?,
            species: read_field(value, "species")?,
        })
    }
}

/// Canonical P-8 JSON v1 `GrowthCard` envelope of kind `"Response"` (`B3D-WP-05a-10`).
///
/// `card_ref = CardRef(Digest32::derive("GrowthCard", &payload_without_card_ref))`.
#[derive(Clone, Debug, PartialEq)]
pub struct ResponseCardEnvelope {
    pub kind: String,
    pub card_ref: CardRef,
    pub lineage: CardLineage,
    pub species_groups: Vec<SpeciesGroupDef>,
    pub body: ResponseCard,
}

impl ResponseCardEnvelope {
    /// Compute canonical `CardRef = derive_key("GrowthCard", &payload_p8)` (`B3D-WP-05a-10`).
    #[allow(clippy::result_large_err)]
    pub fn compute_card_ref(
        body: &ResponseCard,
        lineage: &CardLineage,
        species_groups: &[SpeciesGroupDef],
    ) -> Result<CardRef, Refusal> {
        body.validate()?;
        validate_card_lineage(&body.evidence, lineage, false)?;
        let payload = obj([
            ("body", body.to_value()),
            ("kind", Value::str("Response")),
            ("lineage", lineage.to_value()),
            ("species_groups", species_groups.to_vec().to_value()),
        ]);
        let bytes =
            canonical::encode(&payload).map_err(|_| ref_218("growth.cards.envelope.encode"))?;
        Ok(CardRef(Digest32::derive(GROWTH_CARD_DOMAIN, &bytes)))
    }

    /// Construct a validated `Response` `GrowthCard` envelope with its content-addressed `CardRef`.
    #[allow(clippy::result_large_err)]
    pub fn new(
        body: ResponseCard,
        lineage: CardLineage,
        species_groups: Vec<SpeciesGroupDef>,
    ) -> Result<Self, Refusal> {
        let card_ref = Self::compute_card_ref(&body, &lineage, &species_groups)?;
        Ok(Self {
            kind: "Response".to_owned(),
            card_ref,
            lineage,
            species_groups,
            body,
        })
    }

    /// Encode this envelope to canonical P-8 JSON bytes after checking `card_ref`.
    #[allow(clippy::result_large_err)]
    pub fn to_p8_bytes(&self) -> Result<Vec<u8>, Refusal> {
        if self.kind != "Response" {
            return Err(ref_218("growth.cards.envelope.wrong_kind"));
        }
        let expected = Self::compute_card_ref(&self.body, &self.lineage, &self.species_groups)?;
        if expected != self.card_ref {
            return Err(ref_218("growth.cards.envelope.card_ref_mismatch"));
        }
        canonical::encode(&self.to_value()).map_err(|_| ref_218("growth.cards.envelope.to_p8"))
    }

    /// Decode and verify a `Response` `GrowthCard` envelope from P-8 bytes (`FFOREST-REF-218` on
    /// kind or `CardRef` mismatch).
    #[allow(clippy::result_large_err)]
    pub fn from_p8_bytes(bytes: &[u8]) -> Result<Self, Refusal> {
        let env: Self =
            canonical::from_bytes(bytes).map_err(|_| ref_218("growth.cards.envelope.from_p8"))?;
        if env.kind != "Response" {
            return Err(ref_218("growth.cards.envelope.wrong_kind"));
        }
        let expected = Self::compute_card_ref(&env.body, &env.lineage, &env.species_groups)?;
        if expected != env.card_ref {
            return Err(ref_218("growth.cards.envelope.card_ref_mismatch"));
        }
        Ok(env)
    }

    /// Convert into an admitted [`ResponseCardEntry`] for a [`CardSet`].
    #[allow(clippy::result_large_err)]
    pub fn into_entry(self) -> Result<ResponseCardEntry, Refusal> {
        let expected = Self::compute_card_ref(&self.body, &self.lineage, &self.species_groups)?;
        if expected != self.card_ref || self.kind != "Response" {
            return Err(ref_218("growth.cards.envelope.invalid_entry"));
        }
        Ok(ResponseCardEntry {
            card_ref: self.card_ref,
            card: self.body,
            lineage: self.lineage,
            species_groups: self.species_groups,
            fvs_origin: false,
        })
    }
}

impl Canonical for ResponseCardEnvelope {
    fn to_value(&self) -> Value {
        obj([
            ("body", self.body.to_value()),
            ("card_ref", self.card_ref.to_value()),
            ("kind", self.kind.to_value()),
            ("lineage", self.lineage.to_value()),
            ("species_groups", self.species_groups.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &["body", "card_ref", "kind", "lineage", "species_groups"],
        )?;
        Ok(Self {
            kind: read_field(value, "kind")?,
            card_ref: read_field(value, "card_ref")?,
            lineage: read_field(value, "lineage")?,
            species_groups: read_field(value, "species_groups")?,
            body: read_field(value, "body")?,
        })
    }
}

/// Origin class of a stand tree-list cohort for `B3D-WP-05a-11` age computation (K0-local so
/// `cards` never imports `state`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CohortOrigin {
    Planted,
    Natural,
    Ingrowth,
}

/// Caller-supplied cohort summary for `B3D-WP-05a-11` stand-age derivation.
#[derive(Clone, Debug, PartialEq)]
pub struct CohortSummary {
    pub origin: CohortOrigin,
    pub cohort_year: i32,
    pub live_tpa: QtyValue,
}

/// Stand age per `B3D-WP-05a-11`: `calendar_year(StandMeta.at) - earliest_cohort_year` across live
/// `Planted` or `Natural` records (`Ingrowth` excluded). Returns `None` if no live `Planted` or
/// `Natural` record exists (which causes `GrowthValidity::state_in_box` to fail `AgeMissing`).
pub fn stand_age_from_cohorts(at_year: i32, cohorts: &[CohortSummary]) -> Option<u16> {
    let earliest = cohorts
        .iter()
        .filter(|c| {
            matches!(c.origin, CohortOrigin::Planted | CohortOrigin::Natural)
                && c.live_tpa.v.is_finite()
                && c.live_tpa.v > 0.0
        })
        .map(|c| c.cohort_year)
        .min()?;
    let diff = at_year.checked_sub(earliest)?;
    u16::try_from(diff).ok()
}

/// Reineke stand density index `TPA * (QMD / 10)^1.605` via `L-02` `det::pow` (`B3D-WP-05a-11`).
/// Refuses `FFOREST-REF-109` on wrong units and `FFOREST-REF-218` on non-finite or negative values.
#[allow(clippy::result_large_err)]
pub fn reineke_sdi(tpa: &QtyValue, qmd_in: &QtyValue) -> Result<QtyValue, Refusal> {
    if tpa.unit != FIA_UNIT_TREES_PER_ACRE || qmd_in.unit != FIA_UNIT_INCHES {
        return Err(ref_109("growth.cards.reineke_sdi.unit_mismatch"));
    }
    if !tpa.v.is_finite() || !qmd_in.v.is_finite() || tpa.v < 0.0 || qmd_in.v < 0.0 {
        return Err(ref_218("growth.cards.reineke_sdi.invalid_value"));
    }
    let val = if tpa.v == 0.0 || qmd_in.v == 0.0 {
        0.0
    } else {
        tpa.v * det::pow(qmd_in.v / 10.0, 1.605)
    };
    if !val.is_finite() {
        return Err(ref_218("growth.cards.reineke_sdi.nonfinite_result"));
    }
    Ok(QtyValue {
        v: val,
        unit: FIA_UNIT_TREES_PER_ACRE,
        bases: BasisSet::new(),
    })
}

/// One planting-date `TreatmentHistory` entry passed into K0 `cards` as `(Option<SpeciesCode>, tpa)`
/// (`B3D-LEAD-21e`). Observed entries with no recorded species carry `species: None`.
#[derive(Clone, Debug, PartialEq)]
pub struct PlantingEntry {
    pub species: Option<SpeciesCode>,
    pub tpa: QtyValue,
}

/// Resolve planting-density doses for a `Response` card on one planting date (`B3D-LEAD-21e`):
/// - When `species_groups` is non-empty: returns one `(Some(group.name), summed_tpa)` per declared
///   group, summing only entries whose `species == Some(sp)` belongs to the group (`None` entries
///   never match any group, yielding `0` when only `None` entries are present).
/// - When `species_groups` is empty: returns one `(None, total_tpa)` summing every entry including
///   `None` entries.
///
/// Refuses `FFOREST-REF-109` if any entry is not in `FIA_UNIT_TREES_PER_ACRE`.
#[allow(clippy::result_large_err)]
pub fn resolve_planting_doses(
    entries: &[PlantingEntry],
    species_groups: &[SpeciesGroupDef],
) -> Result<Vec<(Option<String>, QtyValue)>, Refusal> {
    for entry in entries {
        if entry.tpa.unit != FIA_UNIT_TREES_PER_ACRE {
            return Err(ref_109("growth.cards.planting_dose.unit_mismatch"));
        }
        if !entry.tpa.v.is_finite() || entry.tpa.v < 0.0 {
            return Err(ref_218("growth.cards.planting_dose.invalid_tpa"));
        }
    }

    if species_groups.is_empty() {
        let total: f64 = entries.iter().map(|e| e.tpa.v).sum();
        return Ok(vec![(
            None,
            QtyValue {
                v: total,
                unit: FIA_UNIT_TREES_PER_ACRE,
                bases: BasisSet::new(),
            },
        )]);
    }

    let mut out = Vec::with_capacity(species_groups.len());
    for group in species_groups {
        let sum: f64 = entries
            .iter()
            .filter(|e| e.species.is_some_and(|sp| group.species.contains(&sp)))
            .map(|e| e.tpa.v)
            .sum();
        out.push((
            Some(group.name.clone()),
            QtyValue {
                v: sum,
                unit: FIA_UNIT_TREES_PER_ACRE,
                bases: BasisSet::new(),
            },
        ));
    }
    Ok(out)
}

/// One admitted response card entry inside a [`CardSet`].
#[derive(Clone, Debug, PartialEq)]
pub struct ResponseCardEntry {
    pub card_ref: CardRef,
    pub card: ResponseCard,
    pub lineage: CardLineage,
    pub species_groups: Vec<SpeciesGroupDef>,
    /// True iff this card was derived from FVS output (refused `FFOREST-REF-709` outside testpit).
    pub fvs_origin: bool,
}

/// Validated response-card library (`BD-171`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CardSet {
    entries: Vec<ResponseCardEntry>,
}

impl CardSet {
    /// Admit a set of response cards, verifying structural invariants (`218`), lineage-vs-evidence
    /// rules (`218`), and the FVS-output-as-evidence guard (`FFOREST-REF-709`).
    #[allow(clippy::result_large_err)]
    pub fn new(entries: Vec<ResponseCardEntry>) -> Result<Self, Refusal> {
        for entry in &entries {
            entry.card.validate()?;
            validate_card_lineage(&entry.card.evidence, &entry.lineage, entry.fvs_origin)?;
        }
        Ok(Self { entries })
    }

    pub fn entries(&self) -> &[ResponseCardEntry] {
        &self.entries
    }
}

/// Active prior application of a treatment on the stand, for repeated-dose saturation
/// (`B3D-WP-05a-77`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PriorApplication {
    pub treatment: TreatmentKind,
    pub elapsed_y: u16,
    pub duration_y: u16,
}

/// Caller-supplied stand facts at the treatment date (`BD-171`, `B3D-WP-05a-11`, `B3D-WP-05b-14`,
/// `B3D-LEAD-21e`). Pure K0 struct so `cards` never imports `state`.
#[derive(Clone, Debug, PartialEq)]
pub struct StandFacts {
    pub metrics: StandMetrics,
    /// Optional `(pre, post)` effective density for thinning/pruning release-box checks.
    pub removal: Option<(EffectiveDensity, EffectiveDensity)>,
    /// Active growth member ID (required for `ResponseTarget::ResidualOverReference`).
    pub active_member: Option<MemberId>,
    /// True iff the active member can evaluate counterfactual untreated BA/PBAL covariates
    /// (`ResponseTarget::TotalEffect`).
    pub supports_counterfactual_covariates: bool,
    /// Explicit treatment dose at the application date (`None` for undosed treatments).
    pub dose: Option<QtyValue>,
    /// Planting-date `(Option<SpeciesCode>, tpa)` entries for `PlantingDensity` (`B3D-LEAD-21e`).
    pub planting_entries: Vec<PlantingEntry>,
    /// Years elapsed since treatment application (0 at treatment date).
    pub years_since_treatment: u16,
    /// Prior applications of treatments already active on this stand (for saturation checks).
    pub prior_applications: Vec<PriorApplication>,
}

/// Wood-quality covariance response carried alongside volume response (`ADR-REG-04`, `FS-10`,
/// `INV-GROW-16`: names no price).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WoodQualityEffect {
    pub density_rel: f32,
    pub taper_rel: f32,
    pub branch_index: f32,
    pub quality_cov: Option<Digest32>,
}

/// Evaluated response input handed to a growth step (`StepOverride.response_at` / central value).
#[derive(Clone, Debug, PartialEq)]
pub enum ResponseInput {
    DdsMultiplier(f64),
    HtMultiplier(f64),
    SiteIndexShift(f64),
    SurvivalShift(f64),
    MaxDensityShift(f64),
    WoodQuality(WoodQualityEffect),
}

impl ResponseInput {
    /// Exact neutral value for a [`ResponseForm`] (`INV-GROW-10`: identity `1.0` / zero shift).
    pub fn neutral_for(form: &ResponseForm) -> Self {
        match form {
            ResponseForm::DdsMultiplierPath(_) => Self::DdsMultiplier(1.0),
            ResponseForm::HtMultiplierPath(_) => Self::HtMultiplier(1.0),
            ResponseForm::SiteIndexShift(_) => Self::SiteIndexShift(0.0),
            ResponseForm::SurvivalShift(_) => Self::SurvivalShift(0.0),
            ResponseForm::MaxDensityShift(_) => Self::MaxDensityShift(0.0),
            ResponseForm::WoodQualityShift { .. } => Self::WoodQuality(WoodQualityEffect {
                density_rel: 1.0,
                taper_rel: 1.0,
                branch_index: 1.0,
                quality_cov: None,
            }),
        }
    }

    /// True iff this response input is bit-identical to the neutral value (`INV-GROW-10`).
    pub fn is_neutral(&self) -> bool {
        match self {
            Self::DdsMultiplier(v) | Self::HtMultiplier(v) => v.to_bits() == 1.0_f64.to_bits(),
            Self::SiteIndexShift(v) | Self::SurvivalShift(v) | Self::MaxDensityShift(v) => {
                v.to_bits() == 0.0_f64.to_bits()
            }
            Self::WoodQuality(q) => {
                q.density_rel.to_bits() == 1.0_f32.to_bits()
                    && q.taper_rel.to_bits() == 1.0_f32.to_bits()
                    && q.branch_index.to_bits() == 1.0_f32.to_bits()
                    && q.quality_cov.is_none()
            }
        }
    }
}

/// Evaluate a piecewise-linear `(years_since_treatment, multiplier)` response path (`B3D-WP-05a-76`)
/// for a [`ResponseForm::DdsMultiplierPath`] or [`ResponseForm::HtMultiplierPath`] card form:
/// - For `t_y >= duration_y`, non-path forms, or empty points: exact identity `1.0`;
/// - Before the first knot: holds `points[0].1`;
/// - After the last knot (while `< duration_y`): holds `points.last().1`;
/// - Between knots: exact linear interpolation.
pub fn eval_multiplier_path(form: &ResponseForm, t_y: u16, duration_y: u16) -> f64 {
    let points = match form {
        ResponseForm::DdsMultiplierPath(pts) | ResponseForm::HtMultiplierPath(pts) => {
            pts.as_slice()
        }
        _ => return 1.0,
    };
    if t_y >= duration_y || points.is_empty() {
        return 1.0;
    }
    if t_y <= points[0].0 {
        return f64::from(points[0].1);
    }
    for win in points.windows(2) {
        let (t0, m0) = (win[0].0, f64::from(win[0].1));
        let (t1, m1) = (win[1].0, f64::from(win[1].1));
        if t_y == t0 {
            return m0;
        }
        if t_y == t1 {
            return m1;
        }
        if t_y > t0 && t_y < t1 {
            let frac = f64::from(t_y - t0) / f64::from(t1 - t0);
            return m0 + frac * (m1 - m0);
        }
    }
    f64::from(points[points.len() - 1].1)
}

/// Evaluate a band point `lo + λ·(hi − lo)` for `λ ∈ [0, 1]` (`ADR-GROW-04 (4)`).
/// Refuses `FFOREST-REF-218` when `λ < 0` or `λ > 1`.
#[allow(clippy::result_large_err)]
pub fn eval_band_point(band: &Interval, lambda: Ratio) -> Result<f64, Refusal> {
    let l = lambda.as_f64();
    if !l.is_finite() || !(0.0..=1.0).contains(&l) {
        return Err(ref_218("growth.cards.band.lambda_out_of_unit_interval"));
    }
    let val = band.lo() + l * (band.hi() - band.lo());
    if !val.is_finite() {
        return Err(ref_218("growth.cards.band.nonfinite_point"));
    }
    Ok(val)
}

/// Evaluate a [`ResponseCard`] at `(years_since_treatment, lambda)` respecting neutral identity
/// (`INV-GROW-10`) and repeated-dose saturation (`B3D-WP-05a-77`).
#[allow(clippy::result_large_err)]
pub fn eval_response_input(
    card: &ResponseCard,
    years_since_treatment: u16,
    lambda: Option<Ratio>,
    saturated: bool,
) -> Result<ResponseInput, Refusal> {
    card.validate()?;
    if saturated || years_since_treatment >= card.duration_y {
        return Ok(ResponseInput::neutral_for(&card.form));
    }

    if let Some(l) = lambda {
        let pt = eval_band_point(&card.band, l)?;
        return Ok(match &card.form {
            ResponseForm::DdsMultiplierPath(_) => {
                if pt == 1.0 {
                    ResponseInput::DdsMultiplier(1.0)
                } else {
                    ResponseInput::DdsMultiplier(pt)
                }
            }
            ResponseForm::HtMultiplierPath(_) => {
                if pt == 1.0 {
                    ResponseInput::HtMultiplier(1.0)
                } else {
                    ResponseInput::HtMultiplier(pt)
                }
            }
            ResponseForm::SiteIndexShift(_) => {
                if pt == 0.0 {
                    ResponseInput::SiteIndexShift(0.0)
                } else {
                    ResponseInput::SiteIndexShift(pt)
                }
            }
            ResponseForm::SurvivalShift(_) => {
                if pt == 0.0 {
                    ResponseInput::SurvivalShift(0.0)
                } else {
                    ResponseInput::SurvivalShift(pt)
                }
            }
            ResponseForm::MaxDensityShift(_) => {
                if pt == 0.0 {
                    ResponseInput::MaxDensityShift(0.0)
                } else {
                    ResponseInput::MaxDensityShift(pt)
                }
            }
            ResponseForm::WoodQualityShift {
                density_rel,
                taper_rel,
                branch_index,
            } => ResponseInput::WoodQuality(WoodQualityEffect {
                density_rel: *density_rel,
                taper_rel: *taper_rel,
                branch_index: *branch_index,
                quality_cov: card.quality_cov,
            }),
        });
    }

    Ok(match &card.form {
        ResponseForm::DdsMultiplierPath(_) => {
            let v = eval_multiplier_path(&card.form, years_since_treatment, card.duration_y);
            ResponseInput::DdsMultiplier(if v == 1.0 { 1.0 } else { v })
        }
        ResponseForm::HtMultiplierPath(_) => {
            let v = eval_multiplier_path(&card.form, years_since_treatment, card.duration_y);
            ResponseInput::HtMultiplier(if v == 1.0 { 1.0 } else { v })
        }
        ResponseForm::SiteIndexShift(s) => {
            let v = f64::from(*s);
            ResponseInput::SiteIndexShift(if v == 0.0 { 0.0 } else { v })
        }
        ResponseForm::SurvivalShift(s) => {
            let v = f64::from(*s);
            ResponseInput::SurvivalShift(if v == 0.0 { 0.0 } else { v })
        }
        ResponseForm::MaxDensityShift(s) => {
            let v = f64::from(*s);
            ResponseInput::MaxDensityShift(if v == 0.0 { 0.0 } else { v })
        }
        ResponseForm::WoodQualityShift {
            density_rel,
            taper_rel,
            branch_index,
        } => ResponseInput::WoodQuality(WoodQualityEffect {
            density_rel: *density_rel,
            taper_rel: *taper_rel,
            branch_index: *branch_index,
            quality_cov: card.quality_cov,
        }),
    })
}

/// Selected response card and its evaluated central input (`BD-171`).
#[derive(Clone, Debug, PartialEq)]
pub struct CardChoice {
    pub card_ref: CardRef,
    pub card: ResponseCard,
    pub lineage: CardLineage,
    pub evidence: EvidenceClass,
    /// True iff dependent contrasts must be rendered `Indeterminate` (`Assumed` card or
    /// `InteractionRule::UnidentifiedBand`).
    pub contrasts_indeterminate: bool,
    /// True iff the card is a Thin or Prune release-band-only card (removals come from the kernel).
    pub release_band_only: bool,
    /// True iff an active prior application of the same treatment within `duration_y` saturated
    /// this repeat (yielding the neutral identity input).
    pub saturated_by_prior: bool,
    /// For `PlantingDensity`: group-summed or ungrouped total planting doses (`B3D-LEAD-21e`).
    pub planting_group_doses: Vec<(Option<String>, QtyValue)>,
    /// Central response input at `stand.years_since_treatment`.
    pub central_input: ResponseInput,
}

impl CardChoice {
    /// Evaluate this selected card at a `StepOverride.response_at` band point `λ ∈ [0, 1]`.
    #[allow(clippy::result_large_err)]
    pub fn evaluate_at(&self, years_since_treatment: u16, lambda: Ratio) -> Result<ResponseInput, Refusal> {
        eval_response_input(&self.card, years_since_treatment, Some(lambda), self.saturated_by_prior)
    }
}

fn world_allows_evidence(world: &WorldKind, evidence: &EvidenceClass) -> bool {
    match evidence {
        // Agent drafts stay quarantined Assertions and never apply as response cards (§28.12).
        EvidenceClass::Assertion => false,
        // Assumed cards apply in Sim only; Replay, Shadow, and Real refuse 143 (B3D-WP-05a-74).
        EvidenceClass::Assumed => matches!(world, WorldKind::Sim { .. }),
        EvidenceClass::Elicited
        | EvidenceClass::ModelledCalibrated
        | EvidenceClass::ModelledUncalibrated
        | EvidenceClass::Transferred { .. }
        | EvidenceClass::Derived
        | EvidenceClass::Measured => true,
    }
}

fn target_applicable(target: &ResponseTarget, stand: &StandFacts) -> bool {
    match target {
        ResponseTarget::TotalEffect => stand.supports_counterfactual_covariates,
        ResponseTarget::ResidualOverReference { ref_model } => {
            stand.active_member.as_ref() == Some(ref_model)
        }
    }
}

/// Select the applicable [`ResponseCard`] for `(treatment, stand, world)` (`ADR-REG-04`,
/// `INV-REG-5`, `B3D-WP-05a-74`, `B3D-WP-05a-76`, `B3D-WP-05b-14`, `B3D-LEAD-21e`).
///
/// Refuses:
/// - `FFOREST-REF-109` / `FFOREST-REF-105` (exit 3) when an in-box card exists for the stand type
///   and treatment but the supplied dose uses a different unit, basis, or `Some`/`None` mismatch;
/// - `FFOREST-REF-143` (`NoResponseCard`, exit 3) when no eligible card covers stand type,
///   `GrowthValidity` box (including climate class and thinning release cell), `WorldKind`,
///   `ResponseTarget`, and dose.
#[allow(clippy::result_large_err)]
pub fn applicable_card(
    treatment: TreatmentKind,
    stand: &StandFacts,
    world: &WorldKind,
    cards: &CardSet,
) -> Result<CardChoice, Refusal> {
    let mut dose_unit_refusal: Option<Refusal> = None;

    for entry in cards.entries() {
        if entry.card.treatment != treatment {
            continue;
        }
        if !world_allows_evidence(world, &entry.card.evidence) {
            continue;
        }
        if entry.card.validity.state_in_box(&stand.metrics).is_err() {
            continue;
        }
        if matches!(treatment, TreatmentKind::Thin | TreatmentKind::Prune)
            && let Some((pre, post)) = stand.removal
            && entry.card.validity.removal_in_box(pre, post).is_err()
        {
            continue;
        }
        if !target_applicable(&entry.card.target, stand) {
            continue;
        }

        // Resolve planting-date doses for PlantingDensity (B3D-LEAD-21e) or match explicit dose
        // under B3D-WP-05a-03.
        let mut planting_group_doses = Vec::new();
        let effective_dose: Option<QtyValue> = if treatment == TreatmentKind::PlantingDensity
            && !stand.planting_entries.is_empty()
        {
            let resolved = resolve_planting_doses(&stand.planting_entries, &entry.species_groups)?;
            let matched = if let Some(ref card_dose) = entry.card.dose {
                resolved
                    .iter()
                    .find(|(_, q)| q.unit == card_dose.unit && q.v == card_dose.v)
                    .map(|(_, q)| q.clone())
                    .or_else(|| resolved.first().map(|(_, q)| q.clone()))
            } else {
                None
            };
            planting_group_doses = resolved;
            matched
        } else {
            stand.dose.clone()
        };

        match (&entry.card.dose, &effective_dose) {
            (None, None) => {}
            (Some(card_dose), Some(actual)) => {
                if let Err(err) = entry.card.check_dose(actual) {
                    if matches!(err.code(), REF_109 | REF_105) && dose_unit_refusal.is_none() {
                        dose_unit_refusal = Some(err);
                    }
                    continue;
                }
                if actual.v != card_dose.v {
                    continue;
                }
            }
            (Some(_), None) | (None, Some(_)) => {
                if dose_unit_refusal.is_none() {
                    dose_unit_refusal = Some(ref_109("growth.cards.response.dose_presence_mismatch"));
                }
                continue;
            }
        }

        let saturated_by_prior = stand
            .prior_applications
            .iter()
            .any(|p| p.treatment == treatment && p.elapsed_y < p.duration_y);
        let central_input = eval_response_input(
            &entry.card,
            stand.years_since_treatment,
            None,
            saturated_by_prior,
        )?;
        let contrasts_indeterminate = entry.card.evidence == EvidenceClass::Assumed
            || matches!(entry.card.interaction, InteractionRule::UnidentifiedBand);

        return Ok(CardChoice {
            card_ref: entry.card_ref,
            card: entry.card.clone(),
            lineage: entry.lineage.clone(),
            evidence: entry.card.evidence.clone(),
            contrasts_indeterminate,
            release_band_only: matches!(treatment, TreatmentKind::Thin | TreatmentKind::Prune),
            saturated_by_prior,
            planting_group_doses,
            central_input,
        });
    }

    if let Some(err) = dose_unit_refusal {
        return Err(err);
    }
    Err(ref_143("growth.cards.response.no_applicable_card"))
}

/// Apply a thinning response card without double-counting endogenous BA/PBAL release
/// (`ADR-REG-04`, `FS-10`, `B3D-WP-05a-76`):
/// - `TotalEffect`: neutralizes endogenous release via untreated counterfactual BA/PBAL covariates
///   and returns the card multiplier directly (e.g., `1.3`, never `1.3 * 1.3 = 1.69`); refuses
///   `FFOREST-REF-143` if the member cannot supply counterfactual covariates.
/// - `ResidualOverReference { ref_model }`: applies the residual multiplier on top of
///   `ref_model`'s endogenous release (e.g., `1.3 * 1.1 = 1.43`); refuses `FFOREST-REF-143` on any
///   other member.
#[allow(clippy::result_large_err)]
pub fn apply_thinning_response(
    endogenous_release: &QtyValue,
    card: &ResponseCard,
    years_since_treatment: u16,
    member: &MemberId,
    supports_counterfactual_covariates: bool,
) -> Result<QtyValue, Refusal> {
    card.validate()?;
    if endogenous_release.unit != UNIT_DIMENSIONLESS {
        return Err(ref_109("growth.cards.thinning.release_unit_not_dimensionless"));
    }
    if !endogenous_release.v.is_finite() || endogenous_release.v <= 0.0 {
        return Err(ref_218("growth.cards.thinning.invalid_endogenous_release"));
    }
    let mult = match eval_response_input(card, years_since_treatment, None, false)? {
        ResponseInput::DdsMultiplier(m) | ResponseInput::HtMultiplier(m) => m,
        _ => return Err(ref_218("growth.cards.thinning.card_not_multiplier")),
    };

    let combined = match &card.target {
        ResponseTarget::TotalEffect => {
            if !supports_counterfactual_covariates {
                return Err(ref_143("growth.cards.thinning.counterfactual_unsupported"));
            }
            // Counterfactual BA/PBAL neutralizes endogenous release: TotalEffect never multiplies
            // endogenous_release * mult.
            mult
        }
        ResponseTarget::ResidualOverReference { ref_model } => {
            if member != ref_model {
                return Err(ref_143("growth.cards.thinning.residual_wrong_ref_model"));
            }
            endogenous_release.v * mult
        }
    };

    Ok(QtyValue {
        v: combined,
        unit: UNIT_DIMENSIONLESS,
        bases: BasisSet::new(),
    })
}

/// One active treatment card participating in multi-treatment interaction resolution
/// (`B3D-WP-05a-77`).
#[derive(Clone, Debug, PartialEq)]
pub struct ActiveCardApplication {
    pub treatment: TreatmentKind,
    pub rule: InteractionRule,
    pub multiplier: QtyValue,
    pub band: Interval,
    pub elapsed_y: u16,
    pub duration_y: u16,
    pub evidence: EvidenceClass,
    pub survival_shift: Option<QtyValue>,
    pub quality_shift: Option<WoodQualityEffect>,
}

/// Resolved interaction rule applied across active treatments (`B3D-WP-05a-77`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResolvedInteraction {
    Single,
    JointCalibrated,
    AdditiveBand,
    UnidentifiedBand,
}

/// Combined multi-treatment response output (`ADR-REG-04`, `B3D-WP-05a-77`).
#[derive(Clone, Debug, PartialEq)]
pub struct CombinedResponse {
    pub rule_applied: ResolvedInteraction,
    /// Central point for `Single`, `JointCalibrated`, or `AdditiveBand`; `None` for
    /// `UnidentifiedBand` (which never reports a bare product without its hull).
    pub central_multiplier: Option<f64>,
    /// Central envelope (`[central, central]` for single/additive/joint; hull of
    /// `{additive, multiplicative, each single card}` for `UnidentifiedBand`).
    pub central_envelope: Interval,
    /// Full uncertainty band across active cards (Minkowski sum for `AdditiveBand`, calibrated
    /// band for `JointCalibrated`, envelope hull for `UnidentifiedBand`).
    pub band: Interval,
    /// Combined survival shift (preserving adverse survival interactions such as Haywood et al.
    /// 2003 factorial trials).
    pub survival_shift: f64,
    /// Preserved wood-quality effects from active cards.
    pub quality_effects: Vec<WoodQualityEffect>,
    /// Treatments whose repeated dose within `duration_y` saturated and added zero response.
    pub saturated_repeats: Vec<TreatmentKind>,
    /// True iff dependent contrasts must be rendered `Indeterminate`.
    pub contrasts_indeterminate: bool,
}

fn sorted_treatment_set(kinds: &[TreatmentKind]) -> Vec<TreatmentKind> {
    let set: BTreeSet<TreatmentKind> = kinds.iter().copied().collect();
    set.into_iter().collect()
}

/// Compose active treatment responses without silent multiplication (`ADR-REG-04`, `B3D-WP-05a-77`).
///
/// Rules:
/// - Repeated doses of the same treatment while an earlier application has `elapsed_y < duration_y`
///   saturate and add zero response; repeats after `elapsed_y >= duration_y` start a fresh path.
/// - `JointCalibrated { combo }` applies ONLY when the exact active treatment set matches `combo`;
///   any superset/subset (e.g., `{A, B, C}` when calibrated only for `{A, B}`) falls back to
///   `UnidentifiedBand` with `contrasts_indeterminate = true`.
/// - `AdditiveBand` computes `1 + Σ(m_i − 1)`, shifts `Σ s_i`, and Minkowski band
///   `[1 + Σ(lo_i − 1), 1 + Σ(hi_i − 1)]`.
/// - `UnidentifiedBand` returns the hull of `{additive, multiplicative, each single card}` with
///   `central_multiplier = None` and `contrasts_indeterminate = true` — never a bare product.
#[allow(clippy::result_large_err)]
pub fn combine_responses(apps: &[ActiveCardApplication]) -> Result<CombinedResponse, Refusal> {
    let mut effective: Vec<&ActiveCardApplication> = Vec::new();
    let mut active_kinds: BTreeSet<TreatmentKind> = BTreeSet::new();
    let mut saturated_repeats: Vec<TreatmentKind> = Vec::new();

    for app in apps {
        if app.multiplier.unit != UNIT_DIMENSIONLESS {
            return Err(ref_109("growth.cards.combine.multiplier_unit_mismatch"));
        }
        if !app.multiplier.v.is_finite()
            || !app.band.lo().is_finite()
            || !app.band.hi().is_finite()
        {
            return Err(ref_218("growth.cards.combine.nonfinite_input"));
        }
        if let Some(ref s) = app.survival_shift
            && (!s.v.is_finite() || s.unit != UNIT_DIMENSIONLESS)
        {
            return Err(ref_218("growth.cards.combine.invalid_survival_shift"));
        }
        if app.elapsed_y >= app.duration_y {
            // Expired prior application: no active effect (a subsequent repeat starts fresh).
            continue;
        }
        if !active_kinds.insert(app.treatment) {
            // Repeat of same treatment within active duration_y saturates (adds nothing).
            saturated_repeats.push(app.treatment);
            continue;
        }
        effective.push(app);
    }

    if effective.is_empty() {
        let unit_iv = Interval::new(1.0, 1.0).expect("valid unit interval");
        return Ok(CombinedResponse {
            rule_applied: ResolvedInteraction::Single,
            central_multiplier: Some(1.0),
            central_envelope: unit_iv,
            band: unit_iv,
            survival_shift: 0.0,
            quality_effects: Vec::new(),
            saturated_repeats,
            contrasts_indeterminate: false,
        });
    }

    let any_assumed = effective
        .iter()
        .any(|a| a.evidence == EvidenceClass::Assumed);
    let quality_effects: Vec<WoodQualityEffect> =
        effective.iter().filter_map(|a| a.quality_shift).collect();

    if effective.len() == 1 {
        let only = effective[0];
        let m = only.multiplier.v;
        let surv = only.survival_shift.as_ref().map_or(0.0, |s| s.v);
        return Ok(CombinedResponse {
            rule_applied: ResolvedInteraction::Single,
            central_multiplier: Some(m),
            central_envelope: Interval::new(m, m).expect("valid point interval"),
            band: only.band,
            survival_shift: surv,
            quality_effects,
            saturated_repeats,
            contrasts_indeterminate: any_assumed
                || matches!(only.rule, InteractionRule::UnidentifiedBand),
        });
    }

    let active_sorted: Vec<TreatmentKind> = active_kinds.iter().copied().collect();

    // 1. Exact JointCalibrated combo match (and ONLY exact combo match).
    if let Some(joint_card) = effective.iter().find(|a| match &a.rule {
        InteractionRule::JointCalibrated { combo } => {
            sorted_treatment_set(combo) == active_sorted
        }
        _ => false,
    }) {
        let m = joint_card.multiplier.v;
        let surv = joint_card.survival_shift.as_ref().map_or(0.0, |s| s.v);
        return Ok(CombinedResponse {
            rule_applied: ResolvedInteraction::JointCalibrated,
            central_multiplier: Some(m),
            central_envelope: Interval::new(m, m).expect("valid point interval"),
            band: joint_card.band,
            survival_shift: surv,
            quality_effects,
            saturated_repeats,
            contrasts_indeterminate: any_assumed,
        });
    }

    // 2. AdditiveBand when every active card declares AdditiveBand.
    if effective
        .iter()
        .all(|a| matches!(a.rule, InteractionRule::AdditiveBand))
    {
        let central = 1.0 + effective.iter().map(|a| a.multiplier.v - 1.0).sum::<f64>();
        let lo = 1.0 + effective.iter().map(|a| a.band.lo() - 1.0).sum::<f64>();
        let hi = 1.0 + effective.iter().map(|a| a.band.hi() - 1.0).sum::<f64>();
        let surv: f64 = effective
            .iter()
            .filter_map(|a| a.survival_shift.as_ref().map(|s| s.v))
            .sum();
        return Ok(CombinedResponse {
            rule_applied: ResolvedInteraction::AdditiveBand,
            central_multiplier: Some(central),
            central_envelope: Interval::new(central, central).expect("valid point interval"),
            band: Interval::new(lo, hi)
                .map_err(|_| ref_218("growth.cards.combine.additive_band_invalid"))?,
            survival_shift: surv,
            quality_effects,
            saturated_repeats,
            contrasts_indeterminate: any_assumed,
        });
    }

    // 3. UnidentifiedBand (including any JointCalibrated card whose combo does not equal the
    //    active treatment set): hull of {additive, multiplicative, each single card}; contrasts
    //    Indeterminate; never returns a bare product without the hull.
    let additive = 1.0 + effective.iter().map(|a| a.multiplier.v - 1.0).sum::<f64>();
    let multiplicative = effective.iter().fold(1.0_f64, |acc, a| acc * a.multiplier.v);
    let mut c_lo = additive.min(multiplicative);
    let mut c_hi = additive.max(multiplicative);
    for a in &effective {
        c_lo = c_lo.min(a.multiplier.v);
        c_hi = c_hi.max(a.multiplier.v);
    }

    let add_band_lo = 1.0 + effective.iter().map(|a| a.band.lo() - 1.0).sum::<f64>();
    let add_band_hi = 1.0 + effective.iter().map(|a| a.band.hi() - 1.0).sum::<f64>();
    let mul_band_lo = effective.iter().fold(1.0_f64, |acc, a| acc * a.band.lo());
    let mul_band_hi = effective.iter().fold(1.0_f64, |acc, a| acc * a.band.hi());
    let mut b_lo = add_band_lo.min(mul_band_lo).min(c_lo);
    let mut b_hi = add_band_hi.max(mul_band_hi).max(c_hi);
    for a in &effective {
        b_lo = b_lo.min(*a.band.lo());
        b_hi = b_hi.max(*a.band.hi());
    }

    let surv: f64 = effective
        .iter()
        .filter_map(|a| a.survival_shift.as_ref().map(|s| s.v))
        .sum();

    Ok(CombinedResponse {
        rule_applied: ResolvedInteraction::UnidentifiedBand,
        central_multiplier: None,
        central_envelope: Interval::new(c_lo, c_hi)
            .map_err(|_| ref_218("growth.cards.combine.central_hull_invalid"))?,
        band: Interval::new(b_lo, b_hi)
            .map_err(|_| ref_218("growth.cards.combine.band_hull_invalid"))?,
        survival_shift: surv,
        quality_effects,
        saturated_repeats,
        contrasts_indeterminate: true,
    })
}
