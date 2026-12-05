//! Fixed teaching & repair guidance for G-UU (`FFOREST-REF-490`, BD-048).
//! No caller-supplied prose or command enters a refusal; decoding recomputes
//! `what`, `fix_hint`, `fix_cmd` and `requires_input` purely from the locator
//! and the active `VerbTable`.

use super::{
    ArgName, CommandRef, InputNeed, Locator, REF_490, RefusalCode, RefusalError, VerbTable, invalid,
};
use crate::ids::VerbId;

const PREFIX: &str = "uu/";

const VALID_REASONS: [&str; 10] = [
    "missing",
    "multiple",
    "unregistered_refclass",
    "eps_narrower",
    "eps_out_of_range",
    "h0_below_floor",
    "h0_out_of_range",
    "flipmargin_wrong_decision",
    "seedless_requires_flipmargin",
    "debit_below_floor",
];

const VALID_FAMILIES: [&str; 5] = [
    "World",
    "Contract",
    "Counterfactual",
    "PopulationEffect",
    "ModelContrast",
];

pub(super) fn locator(reason: &str, family: &str) -> Result<String, RefusalError> {
    if !VALID_REASONS.contains(&reason) {
        return Err(invalid("where", "unknown G-UU refusal reason"));
    }
    if !VALID_FAMILIES.contains(&family) {
        return Err(invalid("where", "unknown MeasurandFamily tag"));
    }
    Ok(format!("{PREFIX}{reason}/{family}"))
}

fn parse_locator(where_: &Locator) -> Result<Option<(&str, &str)>, RefusalError> {
    let Some(tail) = where_.as_str().strip_prefix(PREFIX) else {
        return Ok(None);
    };
    let Some((reason, family)) = tail.split_once('/') else {
        return Err(invalid("where", "malformed G-UU locator"));
    };
    if !VALID_REASONS.contains(&reason) || !VALID_FAMILIES.contains(&family) {
        return Err(invalid("where", "invalid G-UU locator fields"));
    }
    Ok(Some((reason, family)))
}

fn default_form_for_family(family: &str) -> &'static str {
    match family {
        "World" => "CatchAll (yield) or RefClass if registered else FlipMargin (prices, disturbance)",
        "Contract" => "FlipMargin (rules, listings)",
        "Counterfactual" => "FlipMargin (Counterfactuals)",
        "PopulationEffect" => "RefClass if registered else FlipMargin",
        "ModelContrast" => "RefClass if registered else FlipMargin",
        _ => "FlipMargin",
    }
}

pub(super) fn teaching(
    code: RefusalCode,
    where_: &Locator,
) -> Result<Option<(String, String)>, RefusalError> {
    if code != REF_490 {
        return Ok(None);
    }
    let Some((reason, family)) = parse_locator(where_)? else {
        return Ok(None);
    };
    let default_form = default_form_for_family(family);
    let what = match reason {
        "missing" => format!(
            "UnbudgetedUnknowns: decision-facing {family} claim lacks a UuTerm (G-UU)"
        ),
        "multiple" => format!(
            "UnbudgetedUnknowns: decision-facing {family} claim presents multiple UuTerms (G-UU)"
        ),
        "unregistered_refclass" => format!(
            "UnbudgetedUnknowns: RefClass UuTerm cites an unregistered RefClassId for {family} claim (G-UU)"
        ),
        "eps_narrower" => format!(
            "UnbudgetedUnknowns: RefClass UuTerm eps is narrower than its registered row for {family} claim (G-UU)"
        ),
        "eps_out_of_range" => format!(
            "UnbudgetedUnknowns: RefClass UuTerm eps is outside (0, 1) for {family} claim (G-UU)"
        ),
        "h0_below_floor" => format!(
            "UnbudgetedUnknowns: CatchAll UuTerm h0 is below the {family} floor h_min (G-UU)"
        ),
        "h0_out_of_range" => format!(
            "UnbudgetedUnknowns: CatchAll UuTerm h0 must satisfy h_min <= h0 < 1 for {family} claim (G-UU)"
        ),
        "flipmargin_wrong_decision" => format!(
            "UnbudgetedUnknowns: FlipMargin UuTerm decision digest does not match consuming DecisionCard for {family} claim (G-UU)"
        ),
        "seedless_requires_flipmargin" => format!(
            "UnbudgetedUnknowns: seedless FMT-REFCLASS-1 registry admits FlipMargin only for {family} claim (OPEN-CLAIM-2, G-UU)"
        ),
        "debit_below_floor" => format!(
            "UnbudgetedUnknowns: CatchAll debit would fall below {family} floor h_min (G-UU)"
        ),
        _ => unreachable!("validated reason"),
    };
    let fix_hint = match reason {
        "unregistered_refclass" => format!(
            "Select a registered RefClassId from `fforest claim refclass list` or use the default {family} form: {default_form}."
        ),
        "seedless_requires_flipmargin" => format!(
            "No reference classes are seeded (OPEN-CLAIM-2); supply FlipMargin for this DecisionCard (seeded {family} default: {default_form})."
        ),
        _ => format!(
            "Supply exactly one admissible UuTerm for this {family} claim (default form: {default_form})."
        ),
    };
    Ok(Some((what, fix_hint)))
}

pub(super) type UuRepair = (Option<CommandRef>, Vec<InputNeed>);

pub(super) fn repair(
    code: RefusalCode,
    where_: &Locator,
    verbs: &VerbTable,
) -> Result<Option<UuRepair>, RefusalError> {
    if code != REF_490 {
        return Ok(None);
    }
    let Some((reason, _family)) = parse_locator(where_)? else {
        return Ok(None);
    };
    if reason == "unregistered_refclass" && verbs.available("claim refclass list").is_ok() {
        return Ok(Some((
            Some(CommandRef {
                verb: VerbId("claim refclass list".to_owned()),
                argv: Vec::new(),
            }),
            Vec::new(),
        )));
    }
    Ok(Some((
        None,
        vec![InputNeed::Arg {
            name: ArgName("<term_author>".to_owned()),
            kind: None,
        }],
    )))
}
