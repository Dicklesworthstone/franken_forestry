//! Mutate the evidence after the summary has been constructed.
use super::*;

fn panel(total: usize) -> Recover01Suite {
    Recover01Suite {
        main: synthetic_arm(Probe::Main, total, total, None),
        zero: synthetic_arm(Probe::Zero, total, total, Some(0.20)),
        low: synthetic_arm(Probe::Low, total, total, None),
        height: synthetic_arm(Probe::Height, total, total, None),
        mortality: synthetic_arm(Probe::Mortality, total, 0, None),
    }
}

fn malformed(suite: &Recover01Suite, minimum: usize) {
    let eval = evaluate_recover01_pass_rule(suite, minimum);
    assert_eq!(eval.verdict, Recover01Verdict::Fail);
    assert_eq!(
        measurement_block_p8(suite, &eval).unwrap_err().code(),
        REF_218
    );
}

#[test]
fn stale_pass_cannot_be_paired_with_a_different_experiment() {
    let mut suite = panel(100);
    let passing = evaluate_recover01_pass_rule(&suite, 90);
    assert_eq!(passing.verdict, Recover01Verdict::Pass);
    suite.low = synthetic_arm(Probe::Low, 100, 89, None);
    let failed = evaluate_recover01_pass_rule(&suite, 90);
    assert_eq!(failed.verdict, Recover01Verdict::Fail);
    // The genuine 89/100 must stay exportable.
    let failed_bytes = measurement_block_p8(&suite, &failed).unwrap();
    let doc = canonical::decode(failed_bytes.as_bytes()).unwrap();
    let results = doc.get("results").unwrap();
    assert_eq!(results.get("verdict"), Some(&Value::str("Fail")));
    assert_eq!(
        measurement_block_p8(&suite, &passing).unwrap_err().code(),
        REF_218
    );
    let mut edited = failed;
    edited.height_recovered -= 1;
    assert!(measurement_block_p8(&suite, &edited).is_err());
}

#[test]
fn complete_means_five_ordered_arms_with_the_declared_denominator() {
    let clean = panel(100);
    for change in 0..7 {
        let mut suite = clean.clone();
        match change {
            0 => suite.main.replicates[7].replicate = 7,
            1 => suite.mortality.replicates.truncate(99),
            2 => suite.low.replicates.swap(2, 3),
            3 => suite.height = suite.low.clone(),
            4 => suite.zero.total += 1,
            5 => suite.mortality = synthetic_arm(Probe::Mortality, 99, 98, None),
            _ => suite.zero.replicates[0].replicate = 0,
        }
        malformed(&suite, 90);
    }
}

#[test]
fn full_threshold_cannot_be_shrunk_or_applied_to_ninety_perfect_rows() {
    malformed(&panel(100), 89);
    malformed(&panel(90), 90);
    malformed(&panel(3), 0);
    let smoke = panel(3);
    let eval = evaluate_recover01_pass_rule(&smoke, 2);
    assert_eq!(eval.verdict, Recover01Verdict::Pass);
    assert_eq!(eval.mortality_recovered_diagnostic, 0);
    assert!(measurement_block_p8(&smoke, &eval).is_ok());
}

#[test]
fn published_totals_must_be_derived_from_their_actual_rows() {
    let clean = panel(100);
    for change in 0..7 {
        let mut suite = clean.clone();
        match change {
            0 => suite.main.converged_count -= 1,
            1 => suite.height.recovered_count += 1,
            2 => suite.mortality.per_coef_within_2se_counts[2] += 1,
            3 => suite.zero.foil_mean_ddbh_avg = Some(0.30),
            4 => suite.main.replicates[1].converged = false,
            5 => suite.low.replicates[2].per_coef_within_2se[0] = false,
            _ => suite.zero.replicates[3].predicted_ref_ddbh_in = 0.10,
        }
        malformed(&suite, 90);
    }
}

#[test]
fn each_replicate_needs_its_controls_receipts_and_joint_statistic() {
    let clean = panel(100);
    for change in 0..9 {
        let mut suite = clean.clone();
        match change {
            0 => suite.main.replicates[0].growth_receipt_digest = Digest32::default(),
            1 => suite.mortality.replicates[0].mortality_receipt_digest = None,
            2 => suite.low.replicates[0].mortality_receipt_digest = Some(Digest32([1; 32])),
            3 => suite.main.replicates[0].w = 0.0,
            4 => suite.zero.replicates[0].foil_mean_ddbh = None,
            5 => suite.zero.replicates[0].foil_mean_ddbh = Some(f64::NAN),
            6 => suite.height.replicates[0].foil_mean_ddbh = Some(0.4),
            7 => suite.main.replicates[0].w_g = -1.0,
            _ => suite.main.replicates[0].mortality_receipt_digest = Some(Digest32::default()),
        }
        malformed(&suite, 90);
    }
}

#[test]
fn nonconvergence_is_a_measured_miss_and_coefficient_counts_can_be_replayed() {
    let mut suite = panel(100);
    let mut rows = suite.main.replicates;
    rows[0].converged = false;
    rows[0].w = f64::INFINITY;
    rows[0].w_m = f64::INFINITY;
    rows[0].per_coef_within_2se[6] = false;
    suite.main = ArmSummary::from_outcomes(Probe::Main, rows);
    let eval = evaluate_recover01_pass_rule(&suite, 90);
    assert_eq!(eval.verdict, Recover01Verdict::Pass);
    assert_eq!(eval.main_recovered, 99);
    let block = measurement_block_p8(&suite, &eval).unwrap();
    let doc = canonical::decode(block.as_bytes()).unwrap();
    let arm = doc.get("results").unwrap().get("main").unwrap();
    let reps = arm.get("replicates").unwrap().as_array().unwrap();
    assert_eq!(reps[0].get("recovered"), Some(&Value::Bool(false)));
    assert_eq!(reps[0].get("w"), Some(&Value::Null));
    for (i, &expected) in suite.main.per_coef_within_2se_counts.iter().enumerate() {
        let count = reps
            .iter()
            .filter(|row| {
                row.get("per_coef_within_2se").unwrap().as_array().unwrap()[i] == Value::Bool(true)
            })
            .count();
        assert_eq!(count, expected);
    }
}
