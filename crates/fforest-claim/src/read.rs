//! K0 library read functions backing the six M0 `fforest claim *` verbs (§7.6,
//! §9.6; BD-051).
//!
//! Pure std-only K0 functions returning canonical §10.6 P-8 JSON bytes: no I/O,
//! no ambient clocks, no world fallback. Every claim-reading path runs G-WORLD
//! and G-EXEC (plus G-AOA on `claim show`) before emitting output.

use fforest_core::canonical::{self, Canonical, Value, obj, variant};
use fforest_core::ids::{AgentId, RefClassId, WorldKind};
use fforest_core::refusal::{REF_110, REF_218, Refusal};
use fforest_core::time::ForestTime;

use crate::absence::{ObservationModel, SurveyLikelihood};
use crate::claim::Claim;
use crate::claim::assess::ClaimAssessment;
use crate::claim::state::{AbsenceClass, KnowledgeState};
use crate::claim::support::{
    self, Additivity, AmendmentProof, CheckOk, ExtBy, Operand, Support, SupportAtoms, SupportOp,
    WeightKind,
};
use crate::guards::read::{AoaSource, ClaimUse, Rendered, check_aoa, check_world, render_value};
use crate::uu::{RefClassRegistry, refclass_list_json, refclass_show_json};

/// View selector for `fforest claim show` (§7.6, B3D-WP-01a-56).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum View {
    /// Default view: `ClaimCard` built solely through `ClaimCard::render`
    /// (`range` populated exclusively for `Representation::Interval`).
    #[default]
    Card,
    /// Full view: includes the `ClaimCard`, `ClaimAssessment`, FMT-ASSESS-1
    /// digest (`ClaimRef.assessment`), `Representation`, and `WorldKind`.
    Full,
}

/// Parse `--view card|full` or the retired `--card` alias (§7.6).
pub fn parse_view_flag(flag: Option<&str>, card_alias: bool) -> Result<View, Refusal> {
    if card_alias {
        if let Some(v) = flag {
            if v != "card" {
                return Err(
                    Refusal::at(REF_110, "claim.show.view_conflict")
                        .expect("registered 110 refusal"),
                );
            }
        }
        return Ok(View::Card);
    }
    match flag {
        None | Some("card") => Ok(View::Card),
        Some("full") => Ok(View::Full),
        Some(_) => Err(Refusal::at(REF_110, "claim.show.view").expect("registered 110 refusal")),
    }
}

fn encode_p8(value: &Value, loc: &str) -> Result<Vec<u8>, Refusal> {
    canonical::encode(value)
        .map_err(|_| Refusal::at(REF_218, loc).expect("registered 218 refusal"))
}

fn assessment_value(assessment: &ClaimAssessment) -> Result<Value, Refusal> {
    canonical::from_bytes::<Value>(&assessment.p8_bytes())
        .map_err(|_| Refusal::at(REF_218, "claim.show.assessment").expect("registered 218"))
}

fn repr_value(claim: &Claim) -> Result<Value, Refusal> {
    let bytes = claim
        .repr
        .p8_bytes()
        .map_err(|_| Refusal::at(REF_218, "claim.show.repr").expect("registered 218"))?;
    canonical::from_bytes::<Value>(&bytes)
        .map_err(|_| Refusal::at(REF_218, "claim.show.repr").expect("registered 218"))
}

fn additivity_value(additivity: &Additivity) -> Value {
    match additivity {
        Additivity::Extensive { by } => variant(
            "Extensive",
            obj([(
                "by",
                Value::str(match by {
                    ExtBy::Area => "Area",
                    ExtBy::Mass => "Mass",
                    ExtBy::Volume => "Volume",
                    ExtBy::Count => "Count",
                    ExtBy::Money => "Money",
                }),
            )]),
        ),
        Additivity::Intensive { weight } => variant(
            "Intensive",
            obj([(
                "weight",
                Value::str(match weight {
                    WeightKind::Area => "Area",
                    WeightKind::Mass => "Mass",
                    WeightKind::Volume => "Volume",
                    WeightKind::Count => "Count",
                    WeightKind::Revenue => "Revenue",
                }),
            )]),
        ),
        Additivity::NonAdditive { rule } => {
            variant("NonAdditive", obj([("rule", rule.to_value())]))
        }
        Additivity::Population { evalid } => {
            variant("Population", obj([("evalid", evalid.to_value())]))
        }
        Additivity::Quantile => Value::str("Quantile"),
    }
}

/// K0 backend for `fforest claim show <id> [--as-of T] [--view card|full]`
/// (§7.6, B3D-WP-01a-56, B3D-WP-01a-57).
///
/// Enforces:
/// 1. `Claim::verify()` and assessment-ID / `as_of` matching;
/// 2. G-WORLD (`check_world` with `ClaimUse::Combined` -> 114 on mismatch);
/// 3. G-AOA (`check_aoa` -> 212 on Transferred absolute probability without `Inside`);
/// 4. G-EXEC (`render_value`: unusable states render state name only with no
///    numeric fields; `Refused` renders its carried refusal; `Known`/`Estimated`
///    renders `ClaimCard::render(claim, assessment)`).
pub fn claim_show_json(
    claim: &Claim,
    assessment: &ClaimAssessment,
    verb_world: &WorldKind,
    as_of: Option<ForestTime>,
    view: View,
    aoa: Option<&dyn AoaSource>,
) -> Result<Vec<u8>, Refusal> {
    claim.verify()?;
    if assessment.claim() != claim.id {
        return Err(
            Refusal::at(REF_110, "claim.show.assessment_mismatch")
                .expect("registered 110 refusal"),
        );
    }
    if let Some(t) = as_of {
        if assessment.as_of() != t {
            return Err(
                Refusal::at(REF_110, "claim.show.as_of_mismatch").expect("registered 110 refusal"),
            );
        }
    }

    // G-WORLD and G-AOA before rendering.
    check_world(claim, verb_world, ClaimUse::Combined)?;
    check_aoa(claim, aoa)?;

    // G-EXEC rendering (never recomputes BD-045 state precedence).
    let rendered = render_value(claim, assessment);
    let assessment_digest = assessment.digest();

    match (view, rendered) {
        (View::Card, Rendered::Value(card)) => Ok(card.p8_bytes()),
        (View::Card, Rendered::State(state)) => encode_p8(
            &obj([
                ("id", claim.id.to_value()),
                ("state", Value::str(state.as_str())),
            ]),
            "claim.show.state",
        ),
        (View::Card, Rendered::Refused(refusal)) => encode_p8(
            &obj([
                ("id", claim.id.to_value()),
                ("refusal", refusal.to_value()),
                ("state", Value::str(assessment.state().as_str())),
            ]),
            "claim.show.refused",
        ),
        (View::Full, Rendered::Value(card)) => {
            let card_val = canonical::from_bytes::<Value>(&card.p8_bytes())
                .map_err(|_| Refusal::at(REF_218, "claim.show.card").expect("registered 218"))?;
            encode_p8(
                &obj([
                    ("assessment", assessment_value(assessment)?),
                    ("assessment_digest", assessment_digest.to_value()),
                    ("card", card_val),
                    ("repr", repr_value(claim)?),
                    ("world", claim.world.to_value()),
                ]),
                "claim.show.full",
            )
        }
        (View::Full, Rendered::State(state)) => encode_p8(
            &obj([
                ("assessment", assessment_value(assessment)?),
                ("assessment_digest", assessment_digest.to_value()),
                ("id", claim.id.to_value()),
                ("state", Value::str(state.as_str())),
                ("world", claim.world.to_value()),
            ]),
            "claim.show.full_state",
        ),
        (View::Full, Rendered::Refused(refusal)) => encode_p8(
            &obj([
                ("assessment", assessment_value(assessment)?),
                ("assessment_digest", assessment_digest.to_value()),
                ("id", claim.id.to_value()),
                ("refusal", refusal.to_value()),
                ("state", Value::str(assessment.state().as_str())),
                ("world", claim.world.to_value()),
            ]),
            "claim.show.full_refused",
        ),
    }
}

fn absence_class_str(a: AbsenceClass) -> &'static str {
    match a {
        AbsenceClass::A0 => "A0",
        AbsenceClass::A1 => "A1",
        AbsenceClass::A2 => "A2",
        AbsenceClass::A3 => "A3",
        AbsenceClass::A4 => "A4",
    }
}

/// K0 backend for `fforest claim absence <subject> --agent <id>` (§7.6).
///
/// Returns extent, detection sensitivity `q`, and clearance decay date
/// (`clearance_expires`) from BD-047's `AbsenceClass` and FMT-SURVEYLIK-1
/// `SurveyLikelihood`. Under NL-11, `A0` and `A1` always render
/// `state: "not_observable"` (never "absent" or 0).
pub fn claim_absence_json(
    claim: &Claim,
    assessment: &ClaimAssessment,
    verb_world: &WorldKind,
    agent: &AgentId,
    survey: Option<&SurveyLikelihood>,
    obs_model: Option<&ObservationModel>,
) -> Result<Vec<u8>, Refusal> {
    claim.verify()?;
    if assessment.claim() != claim.id {
        return Err(
            Refusal::at(REF_110, "claim.absence.assessment_mismatch")
                .expect("registered 110 refusal"),
        );
    }
    AgentId::new(agent.as_str())
        .map_err(|_| Refusal::at(REF_110, "claim.absence.agent").expect("registered 110"))?;
    check_world(claim, verb_world, ClaimUse::Combined)?;

    let absence = claim.absence.unwrap_or(AbsenceClass::A0);
    // NL-11: A0 and A1 always render not_observable (or higher precedence like Redacted).
    let effective_state = if matches!(absence, AbsenceClass::A0 | AbsenceClass::A1) {
        assessment.state().join(KnowledgeState::NotObservable)
    } else {
        assessment.state()
    };

    let (extent, observed, effort, obs_model_digest, transition_model, decay_date, q_val) =
        if matches!(absence, AbsenceClass::A0 | AbsenceClass::A1) {
            (
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null,
            )
        } else if let Some(s) = survey {
            (
                s.footprint().to_value(),
                s.observed().to_value(),
                s.effort().to_value(),
                s.observation_model().to_value(),
                s.transition_model().to_value(),
                s.clearance_expires().to_value(),
                obs_model.map(|m| m.q.to_value()).unwrap_or(Value::Null),
            )
        } else {
            (
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null,
                Value::Null,
                obs_model.map(|m| m.q.to_value()).unwrap_or(Value::Null),
            )
        };

    encode_p8(
        &obj([
            ("absence_class", Value::str(absence_class_str(absence))),
            ("agent", agent.to_value()),
            ("claim_id", claim.id.to_value()),
            ("decay_date", decay_date),
            ("effort", effort),
            ("extent", extent),
            ("observation_model", obs_model_digest),
            ("observed", observed),
            ("q", q_val),
            ("state", Value::str(effective_state.as_str())),
            ("subject", claim.subject.to_value()),
            ("transition_model", transition_model),
        ]),
        "claim.absence.encode",
    )
}

/// K0 backend for `fforest claim refclass list` (§7.6; wraps BD-048).
pub fn claim_refclass_list_json(registry: &RefClassRegistry) -> Result<Vec<u8>, Refusal> {
    Ok(refclass_list_json(registry))
}

/// K0 backend for `fforest claim refclass show <id>` (§7.6; wraps BD-048).
pub fn claim_refclass_show_json(
    registry: &RefClassRegistry,
    id: &RefClassId,
) -> Result<Vec<u8>, Refusal> {
    refclass_show_json(registry, id)
}

/// K0 backend for `fforest claim support show <claim>` (§9.6).
///
/// Emits support, Landbase id, additivity, and cluster in canonical P-8 JSON
/// after enforcing G-WORLD.
pub fn claim_support_show_json(
    claim: &Claim,
    verb_world: &WorldKind,
) -> Result<Vec<u8>, Refusal> {
    claim.verify()?;
    check_world(claim, verb_world, ClaimUse::Combined)?;
    encode_p8(
        &obj([
            ("additivity", additivity_value(&claim.additivity)),
            ("claim_id", claim.id.to_value()),
            ("cluster", claim.support.cluster.to_value()),
            ("landbase", claim.support.landbase.to_value()),
            ("support", claim.support.to_value()),
        ]),
        "claim.support.show",
    )
}

fn support_op_str(op: SupportOp) -> &'static str {
    match op {
        SupportOp::Sum => "sum",
        SupportOp::Mean => "mean",
        SupportOp::Join => "join",
    }
}

/// K0 backend for `fforest claim support check <a> <b> --op sum|mean|join [--to <support>]`
/// (§9.6).
///
/// Dry run only: enforces G-WORLD on both operands, runs BD-043's
/// `support::check` (G-SUPPORT, G-LB, G-CONS), and returns the refusal it
/// would raise (`101`, `102`, `103`, `119`, `120`, etc.) together with the
/// lawful aggregation path in `next_actions`. Never derives or persists a claim.
pub fn claim_support_check_json(
    a: &Claim,
    b: &Claim,
    verb_world: &WorldKind,
    op: SupportOp,
    to: Option<&Support>,
    atoms: &dyn SupportAtoms,
    amend: Option<&dyn AmendmentProof>,
) -> Result<Vec<u8>, Refusal> {
    a.verify()?;
    b.verify()?;
    check_world(a, verb_world, ClaimUse::Combined)?;
    check_world(b, verb_world, ClaimUse::Combined)?;

    let ops = [
        Operand {
            support: &a.support,
            additivity: &a.additivity,
            measurand: &a.measurand,
            unit: a.qty.unit,
            bases: &a.qty.bases,
            evidence: a.evidence(),
        },
        Operand {
            support: &b.support,
            additivity: &b.additivity,
            measurand: &b.measurand,
            unit: b.qty.unit,
            bases: &b.qty.bases,
            evidence: b.evidence(),
        },
    ];

    match support::check(&ops, op, to, atoms, amend) {
        Ok(CheckOk::Lawful(lawful)) => encode_p8(
            &obj([
                ("dry_run", Value::Bool(true)),
                ("lawful", Value::Bool(true)),
                ("next_actions", Value::Array(Vec::new())),
                ("op", Value::str(support_op_str(op))),
                ("persisted", Value::Bool(false)),
                ("refusal", Value::Null),
                ("status", Value::str("lawful")),
                ("target", lawful.target().cloned().to_value()),
            ]),
            "claim.support.check.lawful",
        ),
        Ok(CheckOk::ReEstimate { from, to: dest }) => encode_p8(
            &obj([
                ("dry_run", Value::Bool(true)),
                ("from_landbase", from.to_value()),
                ("lawful", Value::Bool(false)),
                (
                    "next_actions",
                    Value::Array(vec![Value::str(
                        "Re-estimate operands on the destination Landbase before combining.",
                    )]),
                ),
                ("op", Value::str(support_op_str(op))),
                ("persisted", Value::Bool(false)),
                ("refusal", Value::Null),
                ("status", Value::str("re_estimate")),
                ("to_landbase", dest.to_value()),
            ]),
            "claim.support.check.reestimate",
        ),
        Err((refusal, path)) => {
            let actions: Vec<Value> = path.steps.into_iter().map(Value::str).collect();
            encode_p8(
                &obj([
                    ("dry_run", Value::Bool(true)),
                    ("lawful", Value::Bool(false)),
                    ("next_actions", Value::Array(actions)),
                    ("op", Value::str(support_op_str(op))),
                    ("persisted", Value::Bool(false)),
                    ("refusal", refusal.to_value()),
                    ("status", Value::str("refused")),
                    ("target", path.target.to_value()),
                ]),
                "claim.support.check.refused",
            )
        }
    }
}

#[cfg(test)]
mod tests;
