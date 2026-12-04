//! §8.4 Claim-level conversion card application `map`, `map_registered`,
//! `map_edition`, and `units_map_json` routed strictly through
//! [`crate::derive::derive`] (BD-050; B3D-WP-01b-28, B3D-WP-01b-32).
//!
//! Never re-implements BD-049's `apply_card` / `apply_card_interval`: delegates
//! every numeric point/interval evaluation and 105/106/109/210 check to S0
//! `fforest-core::units`, enforces `ValidityBox` and `CardSupport` containment
//! (`210` at `domain.<field>`), preserves `MeasurandFamily` (`113`), and creates
//! the output `Claim` exclusively through [`crate::derive::derive`] with
//! `TransformKind::ConversionCard` (`provenance.transform = card.card_ref().0`,
//! NL-13 class meet, `card.source()` in `docs`).

use std::cmp::Ordering;
use std::collections::BTreeSet;

use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::data_contract::RowState;
use fforest_core::ids::{
    Anchor, CardId, CodeId, Digest32, EstimatorId, PolicyDigest, RoundingSiteId,
};
use fforest_core::money::wide::{WideFrac, WideInt, WorkBudget};
use fforest_core::money::{Rounding, RoundingRule};
use fforest_core::refusal::{REF_105, REF_106, REF_109, REF_110, REF_113, REF_210, REF_218, Refusal};
use fforest_core::time::SeasonMask;
use fforest_core::units::{
    AxisBound, AxisKey, BasisTag, CardApplyError, CardBinding, CardBook, CardForm, ConversionCard,
    DistSpec, ExactQty, Interval, MeasUnit, MeasuredQty, MeasurandMapping, MemCardBook,
    ProductClass, QtySpec, QuantityKind, Ratio, UnitRegistry, ValidityBox, apply_card,
    apply_card_interval, check_registered, moisture,
};

use crate::claim::assess::{AssessAt, AssessEvidence, ClaimAssessment, StateFacts, assess};
use crate::claim::interval::{ClaimInterval, IntervalEnds, compare_decimal};
use crate::claim::representation::Representation;
use crate::claim::{Claim, EdgeKind};
use crate::derive::{
    AssessmentContext, DeriveInput, DeriveSpec, Derived, Transform, TransformKind, VerbScope,
    derive,
};
use crate::measurand::MeasurandFamily;

/// Detailed output of [`map_with_context`], carrying the derived [`Claim`], its
/// computed [`ClaimAssessment`], and exact rational interval endpoints when the
/// input representation was a closed interval.
#[derive(Clone, Debug, PartialEq)]
pub struct MapOutcome {
    pub derived: Derived,
    pub exact_rational_bounds: Option<(Ratio, Ratio)>,
}

/// Request discriminator for [`map_request`] / `units_map_request_json` ensuring
/// raw typed-in numeric factors are always refused with `FFOREST-REF-109` (exit 3).
#[derive(Clone, Debug, PartialEq)]
pub enum MapRequest {
    Card(CardId),
    RawFactor(ExactQty),
}

/// Apply `card` to `claim` through [`derive`] (exact §8.4 signature;
/// B3D-WP-01b-28, B3D-WP-01b-32).
///
/// Registers `card` in a single-card book against the embedded unit registry,
/// validates `ValidityBox` and `CardSupport` containment, evaluates the exact
/// image via BD-049's `apply_card` / `apply_card_interval` (or exact §8.4
/// moisture law for wet-to-dry/dry-to-wet moisture cards), and constructs the
/// output `Claim` solely through `derive`.
pub fn map(claim: &Claim, card: &ConversionCard) -> Result<Claim, Refusal> {
    let mut book = MemCardBook::new();
    book.insert(card.clone());
    let registry = UnitRegistry::embedded()
        .map_err(|_| Refusal::at(REF_218, "units.registry").expect("fixed 218"))?;
    let outcome = map_with_context(claim, card, &book, &registry, None, None, None, None, None)?;
    Ok(outcome.derived.claim)
}

/// Verify `card_id` is registered with identical bytes in `book` (109 if absent
/// or modified), then apply it to `claim` through [`derive`].
pub fn map_registered(
    claim: &Claim,
    card_id: &CardId,
    book: &dyn CardBook,
) -> Result<Claim, Refusal> {
    let card = book
        .get(card_id)
        .ok_or_else(|| Refusal::at(REF_109, "card.registration").expect("fixed 109"))?;
    check_registered(book, card_id, card)?;
    let registry = UnitRegistry::embedded()
        .map_err(|_| Refusal::at(REF_218, "units.registry").expect("fixed 218"))?;
    let outcome = map_with_context(claim, card, book, &registry, None, None, None, None, None)?;
    Ok(outcome.derived.claim)
}

/// Apply a [`MapRequest`] against `book`: any raw numeric factor refuses
/// `FFOREST-REF-109` (exit 3; G-UNIT-3); a registered `CardId` delegates to
/// [`map_registered`].
pub fn map_request(
    claim: &Claim,
    request: &MapRequest,
    book: &dyn CardBook,
) -> Result<Claim, Refusal> {
    match request {
        MapRequest::Card(id) => map_registered(claim, id, book),
        MapRequest::RawFactor(_) => {
            Err(Refusal::at(REF_109, "card.raw_factor").expect("fixed 109"))
        }
    }
}

/// Apply a method-edition-only [`MeasurandMapping`] card (`REF_113` if `card`
/// changes quantity kind or bases rather than only `MethodEditionId`).
pub fn map_edition(
    claim: &Claim,
    card: &ConversionCard,
    book: &dyn CardBook,
) -> Result<Claim, Refusal> {
    let mapping = MeasurandMapping::new(card.clone())?;
    map_registered(claim, mapping.card().id(), book)
}

/// Full-context card conversion returning both the derived [`Claim`] and its
/// computed [`ClaimAssessment`] (plus exact rational interval endpoints when
/// available).
#[allow(clippy::too_many_arguments)]
pub fn map_with_context(
    claim: &Claim,
    card: &ConversionCard,
    book: &dyn CardBook,
    registry: &UnitRegistry,
    input_assessment: Option<&ClaimAssessment>,
    at: Option<AssessAt>,
    facts: Option<&StateFacts>,
    verb_scope: Option<&VerbScope>,
    target_family: Option<&MeasurandFamily>,
) -> Result<MapOutcome, Refusal> {
    claim.verify()?;
    check_registered(book, card.id(), card)?;

    // ValidityBox must declare >= 1 axis (§8.4).
    if card.validity().axes().is_empty() {
        return Err(Refusal::at(REF_210, "domain.validity").expect("fixed 210"));
    }

    // Rule 3 (NL-9): a ConversionCard never changes MeasurandFamily (else 113).
    let out_family = match target_family {
        Some(tf) if tf != &claim.family => {
            return Err(Refusal::at(REF_113, "family.transform").expect("fixed 113"));
        }
        _ => claim.family.clone(),
    };

    // Rule 1: measurand identity checks (109 kind, 105 bases/log-rule, 106 method-only).
    if card.from().kind != claim.measurand.kind {
        return Err(Refusal::at(REF_109, "quantity.measurand.kind").expect("fixed 109"));
    }
    if card.from().bases != claim.measurand.bases {
        return Err(Refusal::at(REF_105, "quantity.measurand.bases").expect("fixed 105"));
    }
    if card.from().method != claim.measurand.method {
        return Err(Refusal::at(REF_106, "quantity.measurand.method").expect("fixed 106"));
    }

    // OPEN-UNIT-1 fail-closed default (BD-036, §8.7): any recovery mapping
    // involving `LogScaleBoardFeet` whose `RuleEditionId` is unpinned (including
    // label-only editions or the embedded registry with no pinned tables)
    // refuses `FFOREST-REF-109` (`UnregisteredConversion`, exit 3) before any
    // domain or arithmetic evaluation.
    for measurand in [&claim.measurand, card.to()] {
        if measurand.kind == QuantityKind::LogScaleBoardFeet {
            for tag in &measurand.bases {
                if let BasisTag::Rule(edition) = tag
                    && !registry
                        .rule_edition(edition)
                        .is_some_and(|row| row.is_pinned())
                {
                    return Err(Refusal::at(REF_109, "card.rule_edition").expect("fixed 109"));
                }
            }
        }
    }

    // Validity box containment on every card axis (210 at domain.<axis>).
    check_validity_box_containment(claim, card)?;

    // Rule 2: CardSupport containment over product, season and diameter_class (210 at domain.<field>).
    check_support_containment(claim, card)?;

    // Category can never be mapped to a number (INV-CLAIM-3).
    if matches!(claim.repr, Representation::Category(_)) {
        return Err(Refusal::at(REF_110, "claim.representation.category").expect("fixed 110"));
    }

    // Determine output unit and construct admitted CardBinding (checks log-rule pin -> 109).
    // For exact §8.4 moisture-law cards with QuantityKind::Moisture (which has no
    // separate dimension row in embedded units.toml; fractions use MeasUnit(21)),
    // allow binding=None when the input/output unit is Dimensionless (21) and
    // validate input ranges directly against the card's declared validity box.
    let output_unit = resolve_output_unit(claim, card, registry)?;
    let moisture_law_no_dim = (is_wet_to_dry_moisture(card) || is_dry_to_wet_moisture(card))
        && card.from().kind == QuantityKind::Moisture
        && registry
            .row(claim.qty.unit)
            .is_some_and(|r| r.dimension == QuantityKind::Dimensionless)
        && registry
            .row(output_unit)
            .is_some_and(|r| r.dimension == QuantityKind::Dimensionless);
    let binding = if moisture_law_no_dim {
        None
    } else {
        Some(
            CardBinding::new(card, claim.qty.unit, output_unit, registry)
                .map_err(card_err_to_refusal)?,
        )
    };

    // Compute mapped representation and exact rational endpoints (when closed interval).
    let (mapped_repr, exact_rational_bounds, out_scale, exact_enclosure) =
        evaluate_representation(claim, card, binding.as_ref(), output_unit, book, registry)?;

    // Build dated assessment context for the single derive path.
    let default_at = AssessAt {
        as_of: claim.time.recorded.at.hi,
        anchor: Anchor::new(vec![]).expect("empty anchor"),
        policy: PolicyDigest(Digest32([0; 32])),
    };
    let effective_at = at
        .or_else(|| {
            input_assessment.map(|a| AssessAt {
                as_of: a.as_of(),
                anchor: a.anchor().clone(),
                policy: a.policy(),
            })
        })
        .unwrap_or(default_at);

    let default_facts = StateFacts {
        rows: RowState::Emitted,
        applicable: true,
        expires: None,
        landbase: claim.support.landbase,
        source_revised: false,
        conflicted: false,
        straddles: false,
    };
    let effective_facts = facts.unwrap_or(&default_facts);

    let owned_input_assess: ClaimAssessment;
    let in_assess: &ClaimAssessment = match input_assessment {
        Some(a) => a,
        None => {
            owned_input_assess = assess(
                claim,
                effective_at.clone(),
                &[],
                &AssessEvidence {
                    calibration: &[],
                    acts: &[],
                    facts: effective_facts,
                },
            )?;
            &owned_input_assess
        }
    };

    let default_verb = VerbScope {
        world: claim.world.clone(),
        tenant: None,
        scope: Digest32([0; 32]),
    };
    let effective_verb = verb_scope.unwrap_or(&default_verb);

    let certified_enclosure = if card.dispersion().is_some() && claim.enclosure_certified() {
        exact_enclosure
    } else {
        None
    };

    let estimator = if card.dispersion().is_some() {
        EstimatorId::new(card.id().0.as_str()).ok()
    } else {
        EstimatorId::new("composed").ok()
    };

    let transform = Transform {
        digest: card.card_ref().0,
        kind: TransformKind::ConversionCard(card.clone()),
        estimator,
        fallback: None,
        certified_enclosure,
    };

    // Preserve claim validity intersected with card validity when compatible.
    let out_validity = match claim.validity.intersection(card.validity()) {
        Ok(Some(v)) => v,
        _ => claim.validity.clone(),
    };

    let spec = DeriveSpec {
        subject: claim.subject,
        measurand: card.to().clone(),
        family: out_family,
        qty: QtySpec {
            unit: output_unit,
            bases: card.to().bases.clone(),
            scale: out_scale,
        },
        support: claim.support.clone(),
        additivity: claim.additivity.clone(),
        repr: mapped_repr,
        epistemic: claim.epistemic,
        absence: claim.absence,
        uu: claim.uu.clone(),
        validity: out_validity,
        origin: claim.origin.clone(),
        forecast: claim.forecast,
        time: claim.time.clone(),
        determinism: claim.determinism,
        supersedes: None,
        docs: vec![card.source().clone()],
    };

    let derived = derive(
        spec,
        &[DeriveInput::new(claim, in_assess, EdgeKind::Value)],
        &transform,
        effective_verb,
        &[],
        &AssessmentContext {
            at: effective_at,
            facts: effective_facts,
            own_calibration: &[],
        },
    )?;

    Ok(MapOutcome {
        derived,
        exact_rational_bounds,
    })
}

/// Library function backing the M0 `units map` verb row in `registries/verbs.toml`
/// (B3D-WP-01b-05, B3D-WP-01b-28).
///
/// At M0 both `dry_run = true` and `dry_run = false` evaluate through
/// [`map_registered`] and return canonical P-8 JSON bytes unpersisted (no I/O).
pub fn units_map_json(
    claim: &Claim,
    card_id: &CardId,
    book: &dyn CardBook,
    dry_run: bool,
) -> Result<Vec<u8>, Refusal> {
    let card = book
        .get(card_id)
        .ok_or_else(|| Refusal::at(REF_109, "card.registration").expect("fixed 109"))?;
    check_registered(book, card_id, card)?;
    let registry = UnitRegistry::embedded()
        .map_err(|_| Refusal::at(REF_218, "units.registry").expect("fixed 218"))?;
    let outcome = map_with_context(claim, card, book, &registry, None, None, None, None, None)?;
    encode_units_map_outcome(&outcome, card, dry_run)
}

/// Variant of [`units_map_json`] accepting a [`MapRequest`] so raw typed-in
/// factor requests refuse `FFOREST-REF-109` (exit 3) at the verb boundary.
pub fn units_map_request_json(
    claim: &Claim,
    request: &MapRequest,
    book: &dyn CardBook,
    dry_run: bool,
) -> Result<Vec<u8>, Refusal> {
    match request {
        MapRequest::Card(id) => units_map_json(claim, id, book, dry_run),
        MapRequest::RawFactor(_) => {
            Err(Refusal::at(REF_109, "card.raw_factor").expect("fixed 109"))
        }
    }
}

fn encode_units_map_outcome(
    outcome: &MapOutcome,
    card: &ConversionCard,
    dry_run: bool,
) -> Result<Vec<u8>, Refusal> {
    let out = &outcome.derived.claim;
    let assess_val: Value = canonical::from_bytes(&outcome.derived.assessment.p8_bytes())
        .map_err(|_| Refusal::at(REF_218, "units_map.encode").expect("fixed 218"))?;
    let repr_val: Value = out
        .repr
        .p8_bytes()
        .ok()
        .and_then(|b| canonical::from_bytes(&b).ok())
        .unwrap_or(Value::Null);
    let exact_bounds_val = match outcome.exact_rational_bounds {
        Some((lo, hi)) => obj([("hi", hi.to_value()), ("lo", lo.to_value())]),
        None => Value::Null,
    };
    let val = obj([
        ("assessment", assess_val),
        ("card_id", card.id().to_value()),
        ("card_ref", card.card_ref().to_value()),
        ("claim_id", out.id.to_value()),
        ("dry_run", dry_run.to_value()),
        ("evidence", out.evidence().to_value()),
        ("exact_rational_bounds", exact_bounds_val),
        ("family", Value::str(family_tag(&out.family))),
        ("measurand", out.measurand.to_value()),
        ("persisted", false.to_value()),
        ("provenance", out.provenance.to_value()),
        ("qty", out.qty.to_value()),
        ("repr", repr_val),
    ]);
    canonical::to_bytes(&val)
        .map_err(|_| Refusal::at(REF_218, "units_map.encode").expect("fixed 218"))
}

fn family_tag(f: &MeasurandFamily) -> &'static str {
    match f {
        MeasurandFamily::World => "World",
        MeasurandFamily::Contract { .. } => "Contract",
        MeasurandFamily::Counterfactual { .. } => "Counterfactual",
        MeasurandFamily::PopulationEffect { .. } => "PopulationEffect",
        MeasurandFamily::ModelContrast { .. } => "ModelContrast",
    }
}

fn axis_locator(axis: &AxisKey) -> String {
    let raw = match axis {
        AxisKey::Code(c) => c.0.as_str(),
        AxisKey::Measurand(m) => m.method.as_str(),
    };
    let mut clean = String::new();
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-') {
            clean.push(ch);
        } else {
            clean.push('_');
        }
    }
    if clean.is_empty() {
        clean.push_str("axis");
    }
    format!("domain.{clean}")
}

fn check_validity_box_containment(claim: &Claim, card: &ConversionCard) -> Result<(), Refusal> {
    for (axis, card_bound) in card.validity().axes() {
        let claim_bound = claim
            .validity
            .axes()
            .iter()
            .find(|(k, _)| k == axis)
            .map(|(_, b)| b);

        let Some(q_bound) = claim_bound else {
            return Err(Refusal::at(REF_210, axis_locator(axis)).expect("fixed 210"));
        };

        let contained = match (card_bound, q_bound) {
            (
                AxisBound::Range { lo: c_lo, hi: c_hi },
                AxisBound::Range { lo: q_lo, hi: q_hi },
            ) => {
                c_lo.unit == q_lo.unit
                    && c_hi.unit == q_hi.unit
                    && compare_decimal(*c_lo, *q_lo) != Ordering::Greater
                    && compare_decimal(*q_hi, *c_hi) != Ordering::Greater
            }
            (AxisBound::Codes(c_codes), AxisBound::Codes(q_codes)) => {
                q_codes.is_subset(c_codes)
            }
            _ => false,
        };
        if !contained {
            return Err(Refusal::at(REF_210, axis_locator(axis)).expect("fixed 210"));
        }
    }
    Ok(())
}

fn product_name(p: ProductClass) -> &'static str {
    match p {
        ProductClass::Sawlog => "Sawlog",
        ProductClass::ChipNSaw => "ChipNSaw",
        ProductClass::Panelwood => "Panelwood",
        ProductClass::Pulpwood => "Pulpwood",
        ProductClass::Pelletwood => "Pelletwood",
        ProductClass::Biomass => "Biomass",
    }
}

fn parse_season_code(code: &str) -> Option<u16> {
    match code.to_ascii_lowercase().as_str() {
        "jan" | "1" | "m01" => Some(1 << 0),
        "feb" | "2" | "m02" => Some(1 << 1),
        "mar" | "3" | "m03" => Some(1 << 2),
        "apr" | "4" | "m04" => Some(1 << 3),
        "may" | "5" | "m05" => Some(1 << 4),
        "jun" | "6" | "m06" => Some(1 << 5),
        "jul" | "7" | "m07" => Some(1 << 6),
        "aug" | "8" | "m08" => Some(1 << 7),
        "sep" | "9" | "m09" => Some(1 << 8),
        "oct" | "10" | "m10" => Some(1 << 9),
        "nov" | "11" | "m11" => Some(1 << 10),
        "dec" | "12" | "m12" => Some(1 << 11),
        "winter" => Some((1 << 11) | (1 << 0) | (1 << 1)),
        "spring" => Some((1 << 2) | (1 << 3) | (1 << 4)),
        "summer" => Some((1 << 5) | (1 << 6) | (1 << 7)),
        "fall" | "autumn" => Some((1 << 8) | (1 << 9) | (1 << 10)),
        "all" | "all_year" => Some(SeasonMask::ALL_YEAR.0),
        other => other
            .strip_prefix("mask:")
            .and_then(|s| s.parse::<u16>().ok())
            .filter(|m| (*m & !SeasonMask::ALL_YEAR.0) == 0 && *m != 0),
    }
}

fn find_code_axis<'a>(box_: &'a ValidityBox, name: &str) -> Option<&'a BTreeSet<CodeId>> {
    box_.axes().iter().find_map(|(k, b)| match (k, b) {
        (AxisKey::Code(cls), AxisBound::Codes(codes)) if cls.0 == name => Some(codes),
        _ => None,
    })
}

fn check_support_containment(claim: &Claim, card: &ConversionCard) -> Result<(), Refusal> {
    let sup = card.support();

    // Product containment (when card restricts product).
    if let Some(req_prod) = sup.product {
        let Some(codes) = find_code_axis(&claim.validity, "product") else {
            return Err(Refusal::at(REF_210, "domain.product").expect("fixed 210"));
        };
        let want = product_name(req_prod);
        if codes.is_empty()
            || !codes
                .iter()
                .all(|c| c.0.eq_ignore_ascii_case(want))
        {
            return Err(Refusal::at(REF_210, "domain.product").expect("fixed 210"));
        }
    }

    // Season containment (when card restricts season below ALL_YEAR).
    if sup.season != SeasonMask::ALL_YEAR {
        let Some(codes) = find_code_axis(&claim.validity, "season") else {
            return Err(Refusal::at(REF_210, "domain.season").expect("fixed 210"));
        };
        let mut claim_mask: u16 = 0;
        for c in codes {
            let Some(bits) = parse_season_code(&c.0) else {
                return Err(Refusal::at(REF_210, "domain.season").expect("fixed 210"));
            };
            claim_mask |= bits;
        }
        if claim_mask == 0 || (claim_mask & !sup.season.0) != 0 {
            return Err(Refusal::at(REF_210, "domain.season").expect("fixed 210"));
        }
    }

    // Diameter class containment (when card restricts diameter_class).
    if let Some(diam) = &sup.diameter_class {
        let found = claim.validity.axes().iter().find_map(|(k, b)| match (k, b) {
            (AxisKey::Measurand(m), AxisBound::Range { lo, hi })
                if m.kind == QuantityKind::Length =>
            {
                Some((*lo, *hi))
            }
            _ => None,
        });
        let Some((q_lo, q_hi)) = found else {
            return Err(Refusal::at(REF_210, "domain.diameter_class").expect("fixed 210"));
        };
        if q_lo.unit != diam.lo().unit
            || q_hi.unit != diam.hi().unit
            || compare_decimal(*diam.lo(), q_lo) == Ordering::Greater
            || compare_decimal(q_hi, *diam.hi()) == Ordering::Greater
        {
            let lo_s = format_exact_edge(*diam.lo());
            let hi_s = format_exact_edge(*diam.hi());
            return Err(Refusal::domain_range_edge("diameter_class", &lo_s, &hi_s)
                .unwrap_or_else(|_| Refusal::at(REF_210, "domain.diameter_class").expect("fixed 210")));
        }
    }

    Ok(())
}

fn resolve_output_unit(
    claim: &Claim,
    card: &ConversionCard,
    registry: &UnitRegistry,
) -> Result<MeasUnit, Refusal> {
    if let CardForm::Table(rows) = card.form() {
        return Ok(rows[0].1.unit);
    }
    if let Some(row) = registry.row(claim.qty.unit)
        && row.dimension == card.to().kind
    {
        return Ok(claim.qty.unit);
    }
    let default_id = match card.to().kind {
        QuantityKind::Mass => 1,
        QuantityKind::Length => 5,
        QuantityKind::Area => 8,
        QuantityKind::Volume => 11,
        QuantityKind::LumberBoardFeet => 14,
        QuantityKind::LogScaleBoardFeet => 16,
        QuantityKind::Carbon => 18,
        QuantityKind::Dimensionless | QuantityKind::Moisture => 21,
        _ => claim.qty.unit.0,
    };
    let candidate = MeasUnit(default_id);
    if registry.row(candidate).is_some_and(|r| {
        r.dimension == card.to().kind
            || (card.to().kind == QuantityKind::Moisture
                && r.dimension == QuantityKind::Dimensionless)
    }) {
        return Ok(candidate);
    }
    Err(Refusal::at(REF_109, "card.output.unit").expect("fixed 109"))
}

fn is_wet_to_dry_moisture(card: &ConversionCard) -> bool {
    matches!(
        card.from().kind,
        QuantityKind::Moisture | QuantityKind::Dimensionless
    ) && card.to().kind == card.from().kind
        && card.from().bases.contains(&BasisTag::WetBasis)
        && !card.from().bases.contains(&BasisTag::DryBasis)
        && card.to().bases.contains(&BasisTag::DryBasis)
        && !card.to().bases.contains(&BasisTag::WetBasis)
}

fn is_dry_to_wet_moisture(card: &ConversionCard) -> bool {
    matches!(
        card.from().kind,
        QuantityKind::Moisture | QuantityKind::Dimensionless
    ) && card.to().kind == card.from().kind
        && card.from().bases.contains(&BasisTag::DryBasis)
        && !card.from().bases.contains(&BasisTag::WetBasis)
        && card.to().bases.contains(&BasisTag::WetBasis)
        && !card.to().bases.contains(&BasisTag::DryBasis)
}

fn format_exact_edge(q: ExactQty) -> String {
    if q.scale == 0 {
        return q.mantissa.to_string();
    }
    let neg = q.mantissa < 0;
    let digits = q.mantissa.unsigned_abs().to_string();
    let s = usize::from(q.scale);
    let mut out = String::new();
    if neg {
        out.push('-');
    }
    if digits.len() <= s {
        out.push_str("0.");
        for _ in 0..(s - digits.len()) {
            out.push('0');
        }
        out.push_str(&digits);
    } else {
        let split = digits.len() - s;
        out.push_str(&digits[..split]);
        out.push('.');
        out.push_str(&digits[split..]);
    }
    out
}

fn card_input_range_edges(card: &ConversionCard) -> (String, String) {
    // Prefer declared validity axis for card.from(), else knot span.
    if let Some((lo, hi)) = card.validity().axes().iter().find_map(|(k, b)| match (k, b) {
        (AxisKey::Measurand(m), AxisBound::Range { lo, hi }) if m == card.from() => {
            Some((*lo, *hi))
        }
        _ => None,
    }) {
        return (format_exact_edge(lo), format_exact_edge(hi));
    }
    match card.form() {
        CardForm::Table(rows) => (
            format_exact_edge(rows.first().expect("non-empty").0),
            format_exact_edge(rows.last().expect("non-empty").0),
        ),
        CardForm::Curve { knots } => (
            format!("{}", knots.first().expect("non-empty").0),
            format!("{}", knots.last().expect("non-empty").0),
        ),
        CardForm::Constant(_) => ("-inf".to_string(), "inf".to_string()),
    }
}

fn range_edge_refusal(card: &ConversionCard) -> Refusal {
    let (lo, hi) = card_input_range_edges(card);
    Refusal::domain_range_edge("input", &lo, &hi)
        .unwrap_or_else(|_| Refusal::at(REF_210, "domain.input").expect("fixed 210"))
}

fn card_err_to_refusal(err: CardApplyError) -> Refusal {
    match err {
        CardApplyError::Refused(r) => r,
        CardApplyError::Quantity(u) => {
            if let Some(code) = u.code() {
                Refusal::at(code, "card.apply").expect("registered unit error code")
            } else {
                Refusal::at(REF_210, "domain.input").expect("fixed 210")
            }
        }
        CardApplyError::Arithmetic(_) => Refusal::at(REF_210, "domain.input").expect("fixed 210"),
    }
}

fn map_domain_210(err: CardApplyError, card: &ConversionCard) -> Refusal {
    match err {
        CardApplyError::Refused(r) if r.code() == REF_210 && r.where_().as_str() == "domain.input" => {
            range_edge_refusal(card)
        }
        other => card_err_to_refusal(other),
    }
}

fn exact_qty_to_ratio(q: ExactQty, work: &mut WorkBudget) -> Result<Ratio, Refusal> {
    let den = WideInt::from_u128(10)
        .pow(u128::from(q.scale), work)
        .map_err(|_| Refusal::at(REF_210, "domain.input").expect("fixed 210"))?;
    let frac = WideFrac::new(WideInt::from_i128(q.mantissa), den, work)
        .map_err(|_| Refusal::at(REF_210, "domain.input").expect("fixed 210"))?;
    let n = frac
        .numerator()
        .to_i128()
        .ok()
        .and_then(|v| i64::try_from(v).ok())
        .ok_or_else(|| Refusal::at(REF_210, "domain.input").expect("fixed 210"))?;
    let d = frac
        .denominator()
        .to_i128()
        .ok()
        .and_then(|v| u64::try_from(v).ok())
        .ok_or_else(|| Refusal::at(REF_210, "domain.input").expect("fixed 210"))?;
    Ratio::from_parts(n, d).map_err(|_| Refusal::at(REF_210, "domain.input").expect("fixed 210"))
}

/// Export a `MeasuredQty` into an exact decimal `ExactQty` if representable
/// without loss at scale ≤ 12, otherwise round outward using `rule` at scale `fallback_scale`.
fn export_outward_qty(
    mq: &MeasuredQty,
    rule: RoundingRule,
    fallback_scale: u8,
    registry: &UnitRegistry,
    work: &mut WorkBudget,
) -> Result<ExactQty, Refusal> {
    // If exact (no binary64 origin), attempt lossless decimal scales 0..=12 first.
    if !mq.has_binary64_origin() {
        for s in 0..=12u8 {
            if let Ok((val, None)) = mq.to_exact(s, None, registry, work) {
                return Ok(val.value());
            }
        }
    }
    let rounding = Rounding {
        rule,
        scale: fallback_scale,
        site: RoundingSiteId("claim.map.outward".to_string()),
    };
    let (val, _) = mq
        .to_exact(fallback_scale, Some(&rounding), registry, work)
        .map_err(card_err_to_refusal)?;
    Ok(val.value())
}

fn export_wide_outward(
    frac: &WideFrac,
    unit: MeasUnit,
    measurand: &fforest_core::units::MeasurandId,
    rule: RoundingRule,
    fallback_scale: u8,
    registry: &UnitRegistry,
    work: &mut WorkBudget,
) -> Result<ExactQty, Refusal> {
    let mq = MeasuredQty::from_fraction(frac.clone(), unit, measurand.clone(), registry)
        .map_err(card_err_to_refusal)?;
    export_outward_qty(&mq, rule, fallback_scale, registry, work)
}

fn wide_to_ratio(frac: &WideFrac) -> Option<Ratio> {
    let n = frac.numerator().to_i128().ok()?;
    let d = frac.denominator().to_i128().ok()?;
    let n = i64::try_from(n).ok()?;
    let d = u64::try_from(d).ok()?;
    Ratio::from_parts(n, d).ok()
}

fn card_is_monotone_increasing(card: &ConversionCard) -> Option<bool> {
    match card.form() {
        CardForm::Constant(factor) => {
            if factor.mantissa > 0 {
                Some(true)
            } else if factor.mantissa < 0 {
                Some(false)
            } else {
                None
            }
        }
        CardForm::Table(rows) => {
            if rows.len() < 2 {
                return None;
            }
            let mut inc = true;
            let mut dec = true;
            for w in rows.windows(2) {
                match compare_decimal(w[0].1, w[1].1) {
                    Ordering::Less => dec = false,
                    Ordering::Greater => inc = false,
                    Ordering::Equal => {}
                }
            }
            if inc && !dec {
                Some(true)
            } else if dec && !inc {
                Some(false)
            } else {
                None
            }
        }
        CardForm::Curve { knots } => {
            if knots.len() < 2 {
                return None;
            }
            let mut inc = true;
            let mut dec = true;
            for w in knots.windows(2) {
                if w[0].1 < w[1].1 {
                    dec = false;
                } else if w[0].1 > w[1].1 {
                    inc = false;
                }
            }
            if inc && !dec {
                Some(true)
            } else if dec && !inc {
                Some(false)
            } else {
                None
            }
        }
    }
}

fn check_moisture_input_range(card: &ConversionCard, val: ExactQty) -> Result<(), Refusal> {
    if let Some((lo, hi)) = card.validity().axes().iter().find_map(|(k, b)| match (k, b) {
        (AxisKey::Measurand(m), AxisBound::Range { lo, hi }) if m == card.from() => {
            Some((*lo, *hi))
        }
        _ => None,
    }) && (compare_decimal(val, lo) == Ordering::Less
        || compare_decimal(val, hi) == Ordering::Greater)
    {
        return Err(range_edge_refusal(card));
    }
    Ok(())
}

fn export_ratio_outward(
    ratio: Ratio,
    unit: MeasUnit,
    rule: RoundingRule,
    fallback_scale: u8,
    work: &mut WorkBudget,
) -> Result<ExactQty, Refusal> {
    let frac = WideFrac::from_ratio(ratio);
    for s in 0..=12u8 {
        let power = WideInt::from_u128(10)
            .pow(u128::from(s), work)
            .map_err(|_| Refusal::at(REF_210, "domain.input").expect("fixed 210"))?;
        let scaled = frac
            .mul(
                &WideFrac::new(power, WideInt::from_u128(1), work)
                    .map_err(|_| Refusal::at(REF_210, "domain.input").expect("fixed 210"))?,
                work,
            )
            .map_err(|_| Refusal::at(REF_210, "domain.input").expect("fixed 210"))?;
        let (whole, rem) = scaled
            .numerator()
            .div_rem(scaled.denominator(), work)
            .map_err(|_| Refusal::at(REF_210, "domain.input").expect("fixed 210"))?;
        if rem.is_zero()
            && let Ok(m) = whole.to_i128()
        {
            return Ok(ExactQty::new(m, s, unit));
        }
    }
    let power = WideInt::from_u128(10)
        .pow(u128::from(fallback_scale), work)
        .map_err(|_| Refusal::at(REF_210, "domain.input").expect("fixed 210"))?;
    let scaled = frac
        .mul(
            &WideFrac::new(power, WideInt::from_u128(1), work)
                .map_err(|_| Refusal::at(REF_210, "domain.input").expect("fixed 210"))?,
            work,
        )
        .map_err(|_| Refusal::at(REF_210, "domain.input").expect("fixed 210"))?;
    let mantissa = scaled
        .round(rule, work)
        .map_err(|_| Refusal::at(REF_210, "domain.input").expect("fixed 210"))?;
    Ok(ExactQty::new(mantissa, fallback_scale, unit))
}

#[allow(clippy::type_complexity)]
fn evaluate_representation(
    claim: &Claim,
    card: &ConversionCard,
    binding: Option<&CardBinding>,
    out_unit: MeasUnit,
    book: &dyn CardBook,
    registry: &UnitRegistry,
) -> Result<
    (
        Representation,
        Option<(Ratio, Ratio)>,
        Option<u8>,
        Option<Interval<ExactQty>>,
    ),
    Refusal,
> {
    let mut work = WorkBudget::default();
    let out_scale_hint = claim.qty.scale.unwrap_or(6).max(6);

    match &claim.repr {
        Representation::Refused(r) => {
            Ok((Representation::Refused(r.clone()), None, claim.qty.scale, None))
        }
        Representation::Category(_) => {
            Err(Refusal::at(REF_110, "claim.representation.category").expect("fixed 110"))
        }
        Representation::Projected { value, policy } => {
            if is_wet_to_dry_moisture(card) || is_dry_to_wet_moisture(card) {
                check_moisture_input_range(card, *value)?;
                if let Some(binding) = binding {
                    let mq = MeasuredQty::from_exact(
                        *value,
                        claim.measurand.clone(),
                        registry,
                        &mut work,
                    )
                    .map_err(card_err_to_refusal)?;
                    let _ = apply_card(card, &mq, binding, book, &mut work)
                        .map_err(|e| map_domain_210(e, card))?;
                }
                let r_in = exact_qty_to_ratio(*value, &mut work)?;
                let r_out = if is_wet_to_dry_moisture(card) {
                    moisture::dry_from_wet(r_in)
                } else {
                    moisture::wet_from_dry(r_in)
                }
                .map_err(|_| range_edge_refusal(card))?;
                let out_qty = export_ratio_outward(
                    r_out,
                    out_unit,
                    RoundingRule::HalfEven,
                    out_scale_hint,
                    &mut work,
                )?;
                let enc = Interval::new_exact(out_qty, out_qty).ok();
                return Ok((
                    Representation::Projected {
                        value: out_qty,
                        policy: policy.clone(),
                    },
                    Some((r_out, r_out)),
                    Some(out_qty.scale),
                    enc,
                ));
            }
            let binding = binding
                .ok_or_else(|| Refusal::at(REF_109, "card.binding").expect("fixed 109"))?;
            let mq = MeasuredQty::from_exact(*value, claim.measurand.clone(), registry, &mut work)
                .map_err(card_err_to_refusal)?;
            let eval = apply_card(card, &mq, binding, book, &mut work)
                .map_err(|e| map_domain_210(e, card))?;
            let out_qty = export_outward_qty(
                eval.quantity(),
                RoundingRule::HalfEven,
                out_scale_hint,
                registry,
                &mut work,
            )?;
            let enc = Interval::new_exact(out_qty, out_qty).ok();
            let rat = eval.quantity().ratio().ok().map(|r| (r, r));
            Ok((
                Representation::Projected {
                    value: out_qty,
                    policy: policy.clone(),
                },
                rat,
                Some(out_qty.scale),
                enc,
            ))
        }
        Representation::Interval(ci) => {
            match ci.ends() {
                IntervalEnds::Closed { lo, hi } => {
                    // Exact wet<->dry moisture law (monotone increasing on [0, 1) / [0, +inf)).
                    if is_wet_to_dry_moisture(card) || is_dry_to_wet_moisture(card) {
                        check_moisture_input_range(card, lo)?;
                        check_moisture_input_range(card, hi)?;
                        if let Some(binding) = binding {
                            let mq_lo = MeasuredQty::from_exact(
                                lo,
                                claim.measurand.clone(),
                                registry,
                                &mut work,
                            )
                            .map_err(card_err_to_refusal)?;
                            let mq_hi = MeasuredQty::from_exact(
                                hi,
                                claim.measurand.clone(),
                                registry,
                                &mut work,
                            )
                            .map_err(card_err_to_refusal)?;
                            let _ = apply_card(card, &mq_lo, binding, book, &mut work)
                                .map_err(|e| map_domain_210(e, card))?;
                            let _ = apply_card(card, &mq_hi, binding, book, &mut work)
                                .map_err(|e| map_domain_210(e, card))?;
                        }

                        let r_lo = exact_qty_to_ratio(lo, &mut work)?;
                        let r_hi = exact_qty_to_ratio(hi, &mut work)?;
                        let (out_r_lo, out_r_hi) = if is_wet_to_dry_moisture(card) {
                            (
                                moisture::dry_from_wet(r_lo)
                                    .map_err(|_| range_edge_refusal(card))?,
                                moisture::dry_from_wet(r_hi)
                                    .map_err(|_| range_edge_refusal(card))?,
                            )
                        } else {
                            (
                                moisture::wet_from_dry(r_lo)
                                    .map_err(|_| range_edge_refusal(card))?,
                                moisture::wet_from_dry(r_hi)
                                    .map_err(|_| range_edge_refusal(card))?,
                            )
                        };
                        let out_lo = export_ratio_outward(
                            out_r_lo,
                            out_unit,
                            RoundingRule::Floor,
                            out_scale_hint,
                            &mut work,
                        )?;
                        let out_hi = export_ratio_outward(
                            out_r_hi,
                            out_unit,
                            RoundingRule::Ceiling,
                            out_scale_hint,
                            &mut work,
                        )?;
                        let new_ci = ClaimInterval::new(
                            IntervalEnds::Closed {
                                lo: out_lo,
                                hi: out_hi,
                            },
                            ci.kind(),
                            ci.level(),
                            ci.metadata().clone(),
                            out_unit,
                        )
                        .map_err(|e| e.usage_refusal())?;
                        let enc = Interval::new_exact(out_lo, out_hi).ok();
                        return Ok((
                            Representation::Interval(new_ci),
                            Some((out_r_lo, out_r_hi)),
                            Some(out_lo.scale.max(out_hi.scale)),
                            enc,
                        ));
                    }

                    // Delegate directly to BD-049's exact interval image engine (includes interior knots!).
                    let binding = binding
                        .ok_or_else(|| Refusal::at(REF_109, "card.binding").expect("fixed 109"))?;
                    let mq_lo =
                        MeasuredQty::from_exact(lo, claim.measurand.clone(), registry, &mut work)
                            .map_err(card_err_to_refusal)?;
                    let mq_hi =
                        MeasuredQty::from_exact(hi, claim.measurand.clone(), registry, &mut work)
                            .map_err(card_err_to_refusal)?;
                    let eval = apply_card_interval(
                        card, &mq_lo, &mq_hi, binding, book, registry, &mut work,
                    )
                    .map_err(|e| map_domain_210(e, card))?;

                    let exact_rats = match (wide_to_ratio(eval.lower()), wide_to_ratio(eval.upper()))
                    {
                        (Some(a), Some(b)) => Some((a, b)),
                        _ => None,
                    };
                    let out_lo = export_wide_outward(
                        eval.lower(),
                        out_unit,
                        card.to(),
                        RoundingRule::Floor,
                        out_scale_hint,
                        registry,
                        &mut work,
                    )?;
                    let out_hi = export_wide_outward(
                        eval.upper(),
                        out_unit,
                        card.to(),
                        RoundingRule::Ceiling,
                        out_scale_hint,
                        registry,
                        &mut work,
                    )?;
                    let new_ci = ClaimInterval::new(
                        IntervalEnds::Closed {
                            lo: out_lo,
                            hi: out_hi,
                        },
                        ci.kind(),
                        ci.level(),
                        ci.metadata().clone(),
                        out_unit,
                    )
                    .map_err(|e| e.usage_refusal())?;
                    let enc = Interval::new_exact(out_lo, out_hi).ok();
                    Ok((
                        Representation::Interval(new_ci),
                        exact_rats,
                        Some(out_lo.scale.max(out_hi.scale)),
                        enc,
                    ))
                }
                IntervalEnds::Lower(bound) | IntervalEnds::Upper(bound) => {
                    // Unbounded ray: only linear Constant forms have a valid global image;
                    // bounded Table/Curve forms lack extrema over an unbounded ray -> refuse 210.
                    let binding = binding
                        .ok_or_else(|| Refusal::at(REF_109, "card.binding").expect("fixed 109"))?;
                    let CardForm::Constant(factor) = card.form() else {
                        return Err(range_edge_refusal(card));
                    };
                    if factor.mantissa == 0 {
                        return Err(Refusal::at(REF_210, "domain.input").expect("fixed 210"));
                    }
                    let mq = MeasuredQty::from_exact(
                        bound,
                        claim.measurand.clone(),
                        registry,
                        &mut work,
                    )
                    .map_err(card_err_to_refusal)?;
                    let eval = apply_card(card, &mq, binding, book, &mut work)
                        .map_err(|e| map_domain_210(e, card))?;
                    let is_lower = matches!(ci.ends(), IntervalEnds::Lower(_));
                    let out_is_lower = if factor.mantissa > 0 {
                        is_lower
                    } else {
                        !is_lower
                    };
                    let rule = if out_is_lower {
                        RoundingRule::Floor
                    } else {
                        RoundingRule::Ceiling
                    };
                    let out_bound =
                        export_outward_qty(eval.quantity(), rule, out_scale_hint, registry, &mut work)?;
                    let ends = if out_is_lower {
                        IntervalEnds::Lower(out_bound)
                    } else {
                        IntervalEnds::Upper(out_bound)
                    };
                    let new_ci = ClaimInterval::new(
                        ends,
                        ci.kind(),
                        ci.level(),
                        ci.metadata().clone(),
                        out_unit,
                    )
                    .map_err(|e| e.usage_refusal())?;
                    Ok((
                        Representation::Interval(new_ci),
                        None,
                        Some(out_bound.scale),
                        None,
                    ))
                }
            }
        }
        Representation::Closed(spec) => {
            let binding = binding
                .ok_or_else(|| Refusal::at(REF_109, "card.binding").expect("fixed 109"))?;
            match spec {
            DistSpec::Dirac { at, basis } => {
                let mq =
                    MeasuredQty::from_exact(*at, claim.measurand.clone(), registry, &mut work)
                        .map_err(card_err_to_refusal)?;
                let eval = apply_card(card, &mq, binding, book, &mut work)
                    .map_err(|e| map_domain_210(e, card))?;
                let out_qty = export_outward_qty(
                    eval.quantity(),
                    RoundingRule::HalfEven,
                    out_scale_hint,
                    registry,
                    &mut work,
                )?;
                let enc = Interval::new_exact(out_qty, out_qty).ok();
                Ok((
                    Representation::Closed(DistSpec::Dirac {
                        at: out_qty,
                        basis: *basis,
                    }),
                    eval.quantity().ratio().ok().map(|r| (r, r)),
                    Some(out_qty.scale),
                    enc,
                ))
            }
            DistSpec::Normal { mu, sd } => {
                let CardForm::Constant(_) = card.form() else {
                    return Err(Refusal::at(REF_210, "domain.input").expect("fixed 210"));
                };
                let mq_mu =
                    MeasuredQty::from_f64(*mu, claim.qty.unit, claim.measurand.clone(), registry, &mut work)
                        .map_err(card_err_to_refusal)?;
                let mq_one = MeasuredQty::from_ratio(
                    Ratio::ONE,
                    claim.qty.unit,
                    claim.measurand.clone(),
                    registry,
                )
                .map_err(card_err_to_refusal)?;
                let new_mu = apply_card(card, &mq_mu, binding, book, &mut work)
                    .map_err(|e| map_domain_210(e, card))?
                    .quantity()
                    .ratio()
                    .map_err(card_err_to_refusal)?
                    .as_f64();
                let scale_factor = apply_card(card, &mq_one, binding, book, &mut work)
                    .map_err(|e| map_domain_210(e, card))?
                    .quantity()
                    .ratio()
                    .map_err(card_err_to_refusal)?
                    .as_f64()
                    .abs();
                let new_sd = sd * scale_factor;
                if !new_mu.is_finite() || !new_sd.is_finite() {
                    return Err(Refusal::at(REF_210, "domain.input").expect("fixed 210"));
                }
                Ok((
                    Representation::Closed(DistSpec::Normal {
                        mu: new_mu,
                        sd: new_sd,
                    }),
                    None,
                    claim.qty.scale,
                    None,
                ))
            }
            DistSpec::Uniform { lo, hi } => {
                let CardForm::Constant(_) = card.form() else {
                    return Err(Refusal::at(REF_210, "domain.input").expect("fixed 210"));
                };
                let mq_lo = MeasuredQty::from_f64(
                    *lo,
                    claim.qty.unit,
                    claim.measurand.clone(),
                    registry,
                    &mut work,
                )
                .map_err(card_err_to_refusal)?;
                let mq_hi = MeasuredQty::from_f64(
                    *hi,
                    claim.qty.unit,
                    claim.measurand.clone(),
                    registry,
                    &mut work,
                )
                .map_err(card_err_to_refusal)?;
                let y0 = apply_card(card, &mq_lo, binding, book, &mut work)
                    .map_err(|e| map_domain_210(e, card))?
                    .quantity()
                    .ratio()
                    .map_err(card_err_to_refusal)?
                    .as_f64();
                let y1 = apply_card(card, &mq_hi, binding, book, &mut work)
                    .map_err(|e| map_domain_210(e, card))?
                    .quantity()
                    .ratio()
                    .map_err(card_err_to_refusal)?
                    .as_f64();
                if !y0.is_finite() || !y1.is_finite() {
                    return Err(Refusal::at(REF_210, "domain.input").expect("fixed 210"));
                }
                Ok((
                    Representation::Closed(DistSpec::Uniform {
                        lo: y0.min(y1),
                        hi: y0.max(y1),
                    }),
                    None,
                    claim.qty.scale,
                    None,
                ))
            }
            _ => Err(Refusal::at(REF_210, "domain.input").expect("fixed 210")),
        }
        }
        Representation::Quantiles(points) => {
            let binding = binding
                .ok_or_else(|| Refusal::at(REF_109, "card.binding").expect("fixed 109"))?;
            // Only strictly increasing forms preserve arbitrary quantile vectors without
            // joint draws; non-monotone or decreasing forms refuse 210.
            if card_is_monotone_increasing(card) != Some(true) {
                return Err(Refusal::at(REF_210, "domain.input").expect("fixed 210"));
            }
            let mut out = Vec::with_capacity(points.len());
            for &(p, x) in points {
                let mq = MeasuredQty::from_f64(
                    x,
                    claim.qty.unit,
                    claim.measurand.clone(),
                    registry,
                    &mut work,
                )
                .map_err(card_err_to_refusal)?;
                let eval = apply_card(card, &mq, binding, book, &mut work)
                    .map_err(|e| map_domain_210(e, card))?;
                let y = eval
                    .quantity()
                    .ratio()
                    .map_err(card_err_to_refusal)?
                    .as_f64();
                if !y.is_finite() {
                    return Err(Refusal::at(REF_210, "domain.input").expect("fixed 210"));
                }
                out.push((p, y));
            }
            Ok((Representation::Quantiles(out), None, claim.qty.scale, None))
        }
        Representation::Ensemble { space, artifact } => {
            // Preserve the RealizationSpaceId; content-address the transformed ensemble artifact.
            let mut preimage = Vec::with_capacity(64);
            preimage.extend_from_slice(&artifact.0);
            preimage.extend_from_slice(&card.card_ref().0.0);
            let mapped_artifact = Digest32::derive("FMT-CLAIM-2/map-ensemble", &preimage);
            Ok((
                Representation::Ensemble {
                    space: *space,
                    artifact: mapped_artifact,
                },
                None,
                claim.qty.scale,
                None,
            ))
        }
    }
}

#[cfg(test)]
mod tests;
