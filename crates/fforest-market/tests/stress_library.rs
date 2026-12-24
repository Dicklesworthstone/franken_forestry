//! Integration tests for `ff-wp-11-a07.1` (`BD-908`): named stress-scenario library
//! and cross-participant margin-incidence report.

use fforest_claim::EvidenceClass;
use fforest_core::refusal;
use fforest_market::market::stress_library::{
    BindingStage, Fs1FixtureBasket, MechanismCatalog, OutletState, Participant,
    StressScenarioLibrary, evaluate_stress_scenario,
};

const TEST_KEY: [u8; 32] = [0x33; 32];

#[test]
fn seven_scenarios_produce_deterministic_incidence_and_pass_sign_patterns() {
    let library = StressScenarioLibrary::m2_default();
    let catalog = MechanismCatalog::m2_default();
    let basket = Fs1FixtureBasket::sabine_pine_fixture();

    let expected_ids = [
        "housing_downturn",
        "lumber_panel_rally",
        "delivered_sawlog_spike",
        "local_pulp_mill_closes",
        "competing_300mmbf_sawmill_opens",
        "rival_sawmill_closes",
        "diesel_freight_surge",
    ];
    for id in expected_ids {
        let a = evaluate_stress_scenario(&library, &catalog, &basket, id, &TEST_KEY).unwrap();
        let b = evaluate_stress_scenario(&library, &catalog, &basket, id, &TEST_KEY).unwrap();
        assert_eq!(a.canonical_bytes(), b.canonical_bytes());
        assert_eq!(a.keyed_draw_digest, b.keyed_draw_digest);
        assert_eq!(a.evidence_class, EvidenceClass::ModelledUncalibrated);
        assert!(a.all_sign_checks_passed(), "failed sign check in {id}");
        assert_eq!(a.rows.len(), 6);
    }

    // Unknown M3 scenario (BD-475 hurricane) is refused cleanly before M3 registration.
    let err = evaluate_stress_scenario(&library, &catalog, &basket, "cat4_hurricane", &TEST_KEY)
        .expect_err("unregistered M3 scenario must refuse 210");
    assert_eq!(err.code(), Some(refusal::code(210)));
}

#[test]
fn pulp_closure_distinguishes_only_outlet_vs_surviving_local_outlet() {
    let library = StressScenarioLibrary::m2_default();
    let catalog = MechanismCatalog::m2_default();

    let mut single_outlet = Fs1FixtureBasket::sabine_pine_fixture();
    single_outlet.local_pulp_outlets = 1;
    let r_single = evaluate_stress_scenario(
        &library,
        &catalog,
        &single_outlet,
        "local_pulp_mill_closes",
        &TEST_KEY,
    )
    .unwrap();
    assert!(matches!(
        r_single.pulpwood_outlet_state,
        OutletState::NoOutlet { .. }
    ));

    let mut multi_outlet = Fs1FixtureBasket::sabine_pine_fixture();
    multi_outlet.local_pulp_outlets = 2;
    let r_multi = evaluate_stress_scenario(
        &library,
        &catalog,
        &multi_outlet,
        "local_pulp_mill_closes",
        &TEST_KEY,
    )
    .unwrap();
    assert_eq!(
        r_multi.pulpwood_outlet_state,
        OutletState::Open { active_outlets: 1 }
    );
    assert_eq!(r_multi.binding_stage, BindingStage::PulpChipOutlet);
    assert!(r_multi.row(Participant::OsbMill).unwrap().annual_cash_delta_cents > 0);
    assert!(r_multi.row(Participant::KraftMill).unwrap().annual_cash_delta_cents > 0);
}
