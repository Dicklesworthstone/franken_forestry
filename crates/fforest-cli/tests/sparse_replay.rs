//! Integration tests for `ff-wp-16-tcb.12`: selective sparse recomputation vs cold replay,
//! default-disabled configuration, full invalidation on any dependency change, and stale detection.

use std::collections::BTreeMap;

use fforest_core::refusal;
use fforest_market::value::company_review::{
    ProjectionDeps, ReuseScreenDecision, SelectiveReuseConfig, evaluate_sparse_replay_screen,
    run_sparse_replay,
};

fn base_deps() -> ProjectionDeps {
    let mut inputs = BTreeMap::new();
    for i in 0..10 {
        inputs.insert(format!("stand_{i:02}"), 1_000 + i * 10);
    }
    ProjectionDeps {
        code_version: "v1".to_owned(),
        rules_edition: "rules-1".to_owned(),
        pin_digest: "pin-1".to_owned(),
        units_edition: "units-1".to_owned(),
        chronology_cut: 20260131,
        scenario_seed: 42,
        parent_digest: "parent-1".to_owned(),
        clearance_scope: "T1:W1:FS3".to_owned(),
        dependency_complete: true,
        revoked: false,
        inputs,
    }
}

#[test]
fn disabled_by_default_sparse_hit_single_dep_invalidation_and_stale_cache_refusal() {
    // Default config MUST keep selective reuse disabled!
    assert!(!SelectiveReuseConfig::default().enabled);

    let deps = base_deps();
    let cold = run_sparse_replay(SelectiveReuseConfig::default(), &deps, None).unwrap();
    assert!(cold.fallback_to_cold);
    assert_eq!(cold.cache_hits, 0);

    // Sparse edit (1 of 10 keys changed) with reuse enabled -> 9 hits, 1 miss, exact cold match!
    let mut sparse = deps.clone();
    sparse.inputs.insert("stand_03".to_owned(), 9_999);
    let enabled = SelectiveReuseConfig { enabled: true };
    let sp_out = run_sparse_replay(enabled, &sparse, Some(&cold.updated_cache)).unwrap();
    assert!(!sp_out.fallback_to_cold);
    assert_eq!(sp_out.cache_hits, 9);
    assert_eq!(sp_out.cache_misses, 1);

    // Changing ANY single closure dependency invalidates everything before output!
    let mutations: [fn(&mut ProjectionDeps); 10] = [
        |d| d.code_version = "v2".to_owned(),
        |d| d.rules_edition = "rules-2".to_owned(),
        |d| d.pin_digest = "pin-2".to_owned(),
        |d| d.units_edition = "units-2".to_owned(),
        |d| d.chronology_cut = 20260201,
        |d| d.scenario_seed = 43,
        |d| d.parent_digest = "parent-2".to_owned(),
        |d| d.clearance_scope = "T1:W2:FS3".to_owned(),
        |d| d.dependency_complete = false,
        |d| d.revoked = true,
    ];
    for mutate in mutations {
        let mut mutated = deps.clone();
        mutate(&mut mutated);
        let out = run_sparse_replay(enabled, &mutated, Some(&cold.updated_cache)).unwrap();
        assert!(out.fallback_to_cold);
        assert!(out.invalidated_all);
        assert_eq!(out.cache_hits, 0);
    }

    // Inject stale reused output -> independent cold comparison detects it and refuses 218!
    let mut corrupted = cold.updated_cache.clone();
    corrupted.key_outputs.insert("stand_00".to_owned(), -999_999);
    let err = run_sparse_replay(enabled, &deps, Some(&corrupted)).unwrap_err();
    assert_eq!(err.code(), refusal::REF_218);

    // Local screen check: 20 runs, 0 disagreements, 25% sparse faster, 5% dense slower -> Retain;
    // any disagreement or <20 runs -> Retire.
    assert_eq!(
        evaluate_sparse_replay_screen(20, 0, 1000, 750, 1000, 1050, true),
        ReuseScreenDecision::Retain
    );
    assert_eq!(
        evaluate_sparse_replay_screen(20, 1, 1000, 750, 1000, 1050, true),
        ReuseScreenDecision::Retire
    );
    assert_eq!(
        evaluate_sparse_replay_screen(19, 0, 1000, 750, 1000, 1050, true),
        ReuseScreenDecision::Retire
    );
}
