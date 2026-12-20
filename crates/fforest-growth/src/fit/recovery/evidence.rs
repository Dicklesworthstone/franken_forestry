//! Cross-check the public summaries against their ordered replicate rosters.
use super::{
    ArmSummary, Digest32, Probe, RECOVER_MIN_PASSES, RECOVER_REPS_PER_ARM, Recover01Suite,
    ReplicateOutcome,
};

fn valid_rep(probe: Probe, row: &ReplicateOutcome) -> bool {
    let mortality = matches!(probe, Probe::Main | Probe::Mortality);
    if row.growth_receipt_digest == Digest32::default()
        || row.mortality_receipt_digest.is_some() != mortality
        || row.mortality_receipt_digest == Some(Digest32::default())
    {
        return false;
    }

    // A singular covariance or a failed fit can produce +infinity. This
    // records a miss (null on the wire), never a successful finite Wald test.
    if !(row.w_g >= 0.0 && row.w_m >= 0.0 && row.w == row.w_g + row.w_m)
        || (!mortality && row.w_m != 0.0)
        || (probe == Probe::Zero && row.w_g != 0.0)
        || !row.predicted_ref_ddbh_in.is_finite()
    {
        return false;
    }
    match (probe, row.foil_mean_ddbh) {
        (Probe::Zero, Some(value)) => value.is_finite() && value >= 0.0,
        (Probe::Zero, None) | (_, Some(_)) => false,
        (_, None) => true,
    }
}

fn complete_arm(arm: &ArmSummary, probe: Probe, n: usize) -> bool {
    if arm.probe != probe || arm.total != n || arm.replicates.len() != n {
        return false;
    }
    for (i, row) in arm.replicates.iter().enumerate() {
        if row.replicate as usize != i + 1 || !valid_rep(probe, row) {
            return false;
        }
    }
    let actual = super::ArmTotals::from_rows(probe, &arm.replicates);
    arm.converged_count == actual.converged_count
        && arm.recovered_count == actual.recovered_count
        && arm.per_coef_within_2se_counts == actual.per_coef_within_2se_counts
        && arm.foil_mean_ddbh_avg == actual.foil_mean_ddbh_avg
        && arm.foil_mean_ddbh_avg.is_none_or(f64::is_finite)
}

pub(super) fn complete(suite: &Recover01Suite, minimum: usize) -> bool {
    let n = suite.main.total;
    // Small, explicitly bounded smoke panels have their own denominator.
    // Never accept a partial panel under the registered 90-of-100 rule.
    let threshold = if n >= RECOVER_REPS_PER_ARM || minimum >= RECOVER_MIN_PASSES {
        n == RECOVER_REPS_PER_ARM && minimum == RECOVER_MIN_PASSES
    } else {
        (1..=n).contains(&minimum)
    };
    threshold
        && [
            (&suite.main, Probe::Main),
            (&suite.zero, Probe::Zero),
            (&suite.low, Probe::Low),
            (&suite.height, Probe::Height),
            (&suite.mortality, Probe::Mortality),
        ]
        .into_iter()
        .all(|(arm, probe)| complete_arm(arm, probe, n))
}
