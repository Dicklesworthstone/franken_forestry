#[path = "fixtures/continued_episode.rs"]
mod continued_fixture;
#[path = "../examples/episode_cash/fixture.rs"]
mod fixture;
#[path = "../examples/episode_cash/guarded.rs"]
mod guarded_fixture;
#[path = "fixtures/inventory_harvest.rs"]
mod harvest_fixture;
#[path = "fixtures/inventory_episode.rs"]
mod inventory_fixture;

use continued_fixture::report_ctl;
use fforest_core::{ids::NodeRef, money::wide::DEFAULT_WORK_LIMIT};
use fforest_gym::score::episode::*;
use fforest_market::woodflow::*;
use fixture::at;
use harvest_fixture::HarvestInventoryRun;
use inventory_fixture::{advance, haul_proof};

#[test]
fn a_real_post_h_tail_cut_joins_inherited_unsold_stock_and_both_settle_once() {
    let run = HarvestInventoryRun::new();
    assert_eq!(run.run.base.custody.harvest_receipts().len(), 1);
    assert_eq!(run.run.tail_custody.harvest_receipts().len(), 2);
    assert!(run.ingresses[0].state().at() > at(2031));
    let value = run.evaluate().unwrap();
    assert_eq!(value.source().terminal_inventory().unsold_wood.len(), 1);
    let ending = value.tail().operating().terminal_inventory();
    assert!(ending.unsold_wood.is_empty());
    assert!(ending.uninvoiced_deliveries.is_empty());
    assert!(ending.receivables.is_empty());
    assert!(value.compliant_total().is_some());
    assert_eq!(
        value
            .requirements()
            .unwrap()
            .resolved_source_obligations()
            .len(),
        1
    );
    run.with_requests(|source, tail| {
        assert_eq!(source.harvests.len(), 1);
        assert_eq!(tail.harvests.len(), 1);
        assert_ne!(
            source.harvests[0].ingress.occurrence(),
            tail.harvests[0].ingress.occurrence()
        );
        let expected: i128 = source
            .contracts
            .iter()
            .chain(tail.contracts)
            .flat_map(|contract| contract.cash.receipts())
            .map(|receipt| receipt.cash().amount.mantissa)
            .sum();
        assert_eq!(value.cash_pv().lower.mantissa, expected - 1_340_000);
        assert_eq!(
            value.total().unwrap().enclosure().lower.mantissa,
            expected - 840_000
        );
    });
}

#[test]
fn missing_or_duplicate_new_cut_receipts_cannot_hide_or_duplicate_tail_stock() {
    let run = HarvestInventoryRun::new();
    run.with_requests(|source, tail| {
        let missing = OperatingCashRequest {
            harvests: &[],
            ..tail.clone()
        };
        assert_eq!(
            run.run
                .evaluate_requests(
                    &report_ctl(2033),
                    source,
                    &missing,
                    &run.run.frozen(0, true),
                    false
                )
                .unwrap_err()
                .code()
                .0,
            218
        );
        let first = &tail.harvests[0];
        let repeated = [
            EpisodeHarvest {
                bucking: first.bucking,
                ingress: first.ingress,
            },
            EpisodeHarvest {
                bucking: first.bucking,
                ingress: first.ingress,
            },
        ];
        let duplicate = OperatingCashRequest {
            harvests: &repeated,
            ..tail.clone()
        };
        assert_eq!(
            run.run
                .evaluate_requests(
                    &report_ctl(2033),
                    source,
                    &duplicate,
                    &run.run.frozen(0, true),
                    false
                )
                .unwrap_err()
                .code()
                .0,
            214
        );
    });
}

#[test]
fn a_real_new_cut_cannot_be_scored_with_custody_that_only_retains_the_source_cut() {
    let run = HarvestInventoryRun::new();
    let missing = advance(&run.run, &run.run.base.custody, vec![]);
    run.with_requests(|source, tail| {
        let incomplete = OperatingCashRequest {
            custody: &missing,
            contracts: &[],
            ..tail.clone()
        };
        assert_eq!(
            run.run
                .evaluate_requests(
                    &report_ctl(2033),
                    source,
                    &incomplete,
                    &run.run.frozen(0, true),
                    false
                )
                .unwrap_err()
                .code()
                .0,
            218
        );
    });
}

#[test]
fn a_real_first_child_cut_at_h_is_ordered_after_the_exact_source_custody() {
    let run = HarvestInventoryRun::with_cut_year(2031);
    assert_eq!(run.ingresses[0].state().at(), at(2031));
    assert_eq!(
        run.ingresses[0].opening(),
        run.run.base.custody.digest().unwrap()
    );
    // The generic market cutoff remains strict; only this actual child-cut
    // chain supplies the missing same-time order for the continued evaluator.
    assert_eq!(
        run.run
            .tail_custody
            .check_replay_extension(&run.run.base.custody, DEFAULT_WORK_LIMIT)
            .unwrap_err()
            .code()
            .0,
        210
    );
    let value = run.evaluate().unwrap();
    assert!(value.compliant_total().is_some());
    assert!(
        value
            .tail()
            .operating()
            .terminal_inventory()
            .unsold_wood
            .is_empty()
    );
    assert!(
        value
            .tail()
            .operating()
            .terminal_inventory()
            .receivables
            .is_empty()
    );
    assert_eq!(
        value
            .requirements()
            .unwrap()
            .resolved_source_obligations()
            .len(),
        1
    );
}

#[test]
fn a_missing_or_repeated_h_ingress_cannot_create_an_implicit_custody_chain() {
    let run = HarvestInventoryRun::with_cut_year(2031);
    run.with_requests(|source, tail| {
        let missing = OperatingCashRequest {
            harvests: &[],
            ..tail.clone()
        };
        assert_eq!(
            run.run
                .evaluate_requests(
                    &report_ctl(2033),
                    source,
                    &missing,
                    &run.run.frozen(0, true),
                    false
                )
                .unwrap_err()
                .code()
                .0,
            210
        );
        let first = &tail.harvests[0];
        let copies = [
            EpisodeHarvest {
                bucking: first.bucking,
                ingress: first.ingress,
            },
            EpisodeHarvest {
                bucking: first.bucking,
                ingress: first.ingress,
            },
        ];
        let repeated = OperatingCashRequest {
            harvests: &copies,
            ..tail.clone()
        };
        assert_eq!(
            run.run
                .evaluate_requests(
                    &report_ctl(2033),
                    source,
                    &repeated,
                    &run.run.frozen(0, true),
                    false
                )
                .unwrap_err()
                .code()
                .0,
            218
        );
    });
}

#[test]
fn an_h_ingress_from_a_different_opening_snapshot_is_not_an_ordering_proof() {
    let run = HarvestInventoryRun::with_cut_year(2031);
    let alternate = replay_custody(
        &run.run.base.custody,
        &CustodyBatch {
            world: run.run.base.endpoint.basis.world.clone(),
            through: at(2031),
            as_of: at(2031).checked_add_days(1).unwrap(),
            events: vec![],
        },
        &run.run.base.market.units,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap()
    .into_next_state();
    let disconnected = receive_harvest_custody(
        &HarvestCustodyRequest {
            opening: &alternate,
            harvest: &run.harvests[0],
            landing: &NodeRef::new("landing").unwrap(),
            available_at: at(2031),
            as_of: alternate.as_of(),
            evidence: &haul_proof(),
        },
        &run.run.base.market.units,
        DEFAULT_WORK_LIMIT,
    )
    .unwrap();
    assert_ne!(
        disconnected.opening(),
        run.run.base.custody.digest().unwrap()
    );
    run.with_requests(|source, tail| {
        let harvests = [EpisodeHarvest {
            bucking: &run.harvests[0],
            ingress: &disconnected,
        }];
        let detached = OperatingCashRequest {
            harvests: &harvests,
            ..tail.clone()
        };
        assert_eq!(
            run.run
                .evaluate_requests(
                    &report_ctl(2033),
                    source,
                    &detached,
                    &run.run.frozen(0, true),
                    false
                )
                .unwrap_err()
                .code()
                .0,
            218
        );
    });
}

#[test]
fn a_proven_h_harvest_does_not_authorize_an_unordered_h_delivery() {
    let mut run = HarvestInventoryRun::with_cut_year(2031);
    let mut events =
        run.run.tail_custody.history()[run.run.base.custody.history().len()..].to_vec();
    events[0].at = at(2031);
    events[0].available_at = at(2031);
    run.run.tail_custody = advance(&run.run, run.ingresses[0].state(), events);
    assert_eq!(run.evaluate().unwrap_err().code().0, 210);
}

#[test]
fn an_h_ingress_cannot_borrow_a_different_dated_bucking_report() {
    let at_h = HarvestInventoryRun::with_cut_year(2031);
    let after_h = HarvestInventoryRun::new();
    at_h.with_requests(|source, tail| {
        let mismatched = [EpisodeHarvest {
            bucking: &after_h.harvests[0],
            ingress: &at_h.ingresses[0],
        }];
        let changed = OperatingCashRequest {
            harvests: &mismatched,
            ..tail.clone()
        };
        assert_eq!(
            at_h.run
                .evaluate_requests(
                    &report_ctl(2033),
                    source,
                    &changed,
                    &at_h.run.frozen(0, true),
                    false
                )
                .unwrap_err()
                .code()
                .0,
            214
        );
    });
}

#[test]
fn even_an_exact_h_custody_chain_must_match_the_actual_child_forest_cut() {
    let actual = HarvestInventoryRun::with_cut_year(2031);
    let foreign = HarvestInventoryRun::with_reference(2031, 225, Some(400));
    assert_eq!(
        actual.run.base.custody.digest().unwrap(),
        foreign.ingresses[0].opening()
    );
    assert_ne!(
        actual.harvests[0].harvest().source,
        foreign.harvests[0].harvest().source
    );
    assert!(
        actual.harvests[0].harvest().summary.removed_tpa
            > foreign.harvests[0].harvest().summary.removed_tpa
    );
    actual.with_requests(|source, tail| {
        foreign.with_requests(|_, foreign_tail| {
            let substituted = OperatingCashRequest {
                harvests: foreign_tail.harvests,
                custody: foreign_tail.custody,
                contracts: foreign_tail.contracts,
                ..tail.clone()
            };
            assert_eq!(
                actual
                    .run
                    .evaluate_requests(
                        &report_ctl(2033),
                        source,
                        &substituted,
                        &actual.run.frozen(0, true),
                        false
                    )
                    .unwrap_err()
                    .code()
                    .0,
                214
            );
        })
    });
}
