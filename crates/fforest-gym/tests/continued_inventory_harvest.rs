#[path = "fixtures/continued_episode.rs"]
mod continued_fixture;
#[path = "../examples/episode_cash/fixture.rs"]
mod fixture;
#[path = "fixtures/guarded_episode.rs"]
mod guarded_fixture;
#[path = "fixtures/inventory_harvest.rs"]
mod harvest_fixture;
#[path = "fixtures/inventory_episode.rs"]
mod inventory_fixture;

use continued_fixture::report_ctl;
use fforest_gym::score::episode::*;
use fixture::at;
use harvest_fixture::HarvestInventoryRun;
use inventory_fixture::advance;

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
