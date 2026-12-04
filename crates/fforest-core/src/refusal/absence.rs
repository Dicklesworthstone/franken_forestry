//! Fixed teaching guidance for G-ABS (`FFOREST-REF-122`, BD-047).
//! No caller-supplied prose enters a refusal; decoding recomputes `what` and
//! `fix_hint` strictly from the validated locator.

use super::{Locator, REF_122, RefusalCode, RefusalError, invalid};

const PREFIX: &str = "absence/";

pub(super) fn teaching(
    code: RefusalCode,
    where_: &Locator,
) -> Result<Option<(String, String)>, RefusalError> {
    if code != REF_122 {
        return Ok(None);
    }
    let Some(tail) = where_.as_str().strip_prefix(PREFIX) else {
        return Ok(None);
    };
    let reason = tail.split('/').next().unwrap_or("");
    let fix = match reason {
        "overflow" => {
            "Exact Ratio posterior overflow on over-precise input; supply a coarser exact ratio (never a float)."
        }
        "insufficient_sensitivity" => {
            "Resurvey with a protocol whose detection sensitivity satisfies q >= q_min before requesting operational clearance."
        }
        "insufficient_coverage" => {
            "Resurvey the unit footprint so covered integer cm^2 area meets or exceeds the policy min_coverage."
        }
        "expired" => {
            "Operational clearance has expired at the requested date; conduct a new survey with clearance_expires strictly after the decision date (historical likelihood remains intact)."
        }
        "unsupported_extent" => {
            "Survey extent or season does not cover the requested unit; resurvey within the target footprint and active season."
        }
        "joint_law_missing" => {
            "Supply a registered JointLawRow for the correlated repeat-visit group before inferring belief or requesting clearance."
        }
        "duplicate_joint_law" => {
            "Provide at most one JointLawRow per correlated_group digest."
        }
        "inconsistent_group" => {
            "Every visit in a correlated_group must share identical (q, f); reconcile the observation models before combining repeats."
        }
        "uninformative_sensitivity" => {
            "A1 survey has zero or unknown sensitivity and supplies no admitted negative likelihood; record a qualified survey with q > 0."
        }
        "impossible_observation" => {
            "Declared negative observation has zero probability under the prior and observation model; reconcile the survey model."
        }
        "probability" => {
            "Supply exact probabilities in [0, 1] for prior, detection sensitivity q, false-positive rate f, colonization and extinction."
        }
        "invalid_coverage" => {
            "Supply a nonzero unit area and surveyed area within the unit in exact integer cm^2 atoms."
        }
        "survey_not_complete" => {
            "Wait until the survey observation window has ended before evaluating operational clearance."
        }
        "invalid_expiry" => {
            "Set clearance_expires strictly after the end of the survey observation window."
        }
        "positive_detection" => {
            "A sub-threshold or positive detection (A3) cannot establish operational absence clearance."
        }
        "model_digest_mismatch" => {
            "Supply the ObservationModel whose FMT-SURVEYLIK-1/observation digest matches SurveyLikelihood.observation_model."
        }
        "unknown_coverage" => {
            "Resolve integer cm^2 coverage atoms for both the survey footprint and target unit; unknown coverage is never treated as cleared."
        }
        _ => return Err(invalid("where", "unknown G-ABS absence refusal reason")),
    };
    Ok(Some(("AbsenceNotEvidence".to_string(), fix.to_string())))
}
