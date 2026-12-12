#[path = "fixtures/continued_episode.rs"]
mod continued_fixture;
#[path = "../examples/episode_cash/fixture.rs"]
mod fixture;
#[path = "../examples/episode_cash/guarded.rs"]
mod guarded_fixture;

use continued_fixture::{ContinuedRun, Options, report_ctl};
use fforest_core::money::wide::{DEFAULT_WORK_LIMIT, WideFrac};
use fforest_gym::score::{episode::*, terminal::*};
use fixture::id;

#[test]
fn an_actual_tail_can_finish_without_fabricating_support_after_resource_expiry() {
    let run = ContinuedRun::new(Options {
        harvest_resource_end: Some(2033),
        ..Options::default()
    });
    let frozen = run.frozen(0, true);
    run.with_requests(|source, _| {
        let value = evaluate_episode_value(
            &report_ctl(2031),
            source,
            &frozen,
            &run.base.market.bases,
            &run.base.market.currencies,
            &run.base.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        assert!(value.total().is_none());
        assert!(value.incomplete().iter().any(|reason| matches!(
            reason,
            IncompleteValue::HarvestResourceWindows { windows: 1 }
        )));
    });
    let value = run.evaluate(&frozen, true).unwrap();
    assert!(value.total().is_none());
    assert!(value.compliant_total().is_none());
    assert!(value.tail().incomplete().iter().any(|reason| matches!(
        reason,
        IncompleteValue::MissingHarvestResourceContinuation { resources: 1 }
    )));
    assert!(
        !value
            .tail()
            .incomplete()
            .iter()
            .any(|reason| matches!(reason, IncompleteValue::HarvestResourceWindows { .. }))
    );
    assert!(
        String::from_utf8_lossy(value.tail().p8_bytes())
            .contains("MissingHarvestResourceContinuation")
    );
    assert!(value.requirements().unwrap().is_compliant());
}

#[test]
fn unexpired_resource_windows_prevent_a_complete_separable_terminal_value() {
    let run = ContinuedRun::new(Options {
        harvest_resource_end: Some(2034),
        ..Options::default()
    });
    let value = run.evaluate(&run.frozen(0, true), true).unwrap();
    assert!(value.total().is_none());
    assert!(value.compliant_total().is_none());
    assert!(value.tail().incomplete().iter().any(|reason| matches!(
        reason,
        IncompleteValue::HarvestResourceWindows { windows: 1 }
    )));
    assert!(
        String::from_utf8_lossy(value.tail().p8_bytes()).contains("UnvaluedHarvestResourceWindows")
    );
}

#[test]
fn a_known_future_resource_window_is_not_dropped_from_terminal_coverage() {
    let run = ContinuedRun::new(Options {
        harvest_resource_start: 2032,
        harvest_resource_end: Some(2034),
        ..Options::default()
    });
    let frozen = run.frozen(0, true);
    run.with_requests(|source, _| {
        let value = evaluate_episode_value(
            &report_ctl(2031),
            source,
            &frozen,
            &run.base.market.bases,
            &run.base.market.currencies,
            &run.base.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap();
        assert!(value.incomplete().iter().any(|reason| matches!(
            reason,
            IncompleteValue::HarvestResourceWindows { windows: 1 }
        )));
        assert!(value.total().is_none());
    });
}

#[test]
fn actual_cut_cash_keeps_the_same_acreage_as_the_resource_charge() {
    let run = ContinuedRun::new(Options {
        cut: true,
        tail_plant: true,
        commerce: true,
        harvest_resource_end: Some(2033),
        ..Options::default()
    });
    let source = run.source.harvest_resources().unwrap();
    // The checked policy retains 20%: (100 - 20) stems/ac over 20 acres.
    assert_eq!(source.used(id(188)), Some(&WideFrac::integer(1_600)));
    assert_eq!(
        run.tail.harvest_resources().unwrap().used(id(188)),
        source.used(id(188))
    );
    let value = run.evaluate(&run.frozen(0, true), true).unwrap();
    assert!(value.total().is_none());
    assert!(value.compliant_total().is_none());
    assert!(value.requirements().unwrap().is_compliant());
    assert!(value.source().operating_enclosure().lower.mantissa > 0);
}

#[test]
fn a_smaller_resource_acreage_cannot_fund_a_larger_bucked_harvest() {
    let run = ContinuedRun::new(Options {
        cut: true,
        tail_plant: true,
        harvest_stand_acres: 10,
        harvest_resource_end: Some(2033),
        ..Options::default()
    });
    assert_eq!(
        run.source.harvest_resources().unwrap().used(id(188)),
        Some(&WideFrac::integer(800))
    );
    run.with_requests(|source, _| {
        let error = evaluate_operating_cash(
            &report_ctl(2031),
            source,
            &run.base.market.bases,
            &run.base.market.currencies,
            &run.base.market.units,
            DEFAULT_WORK_LIMIT,
        )
        .unwrap_err();
        assert_eq!(error.code().0, 214);
    });
    assert_eq!(
        run.evaluate(&run.frozen(0, true), true)
            .unwrap_err()
            .code()
            .0,
        214
    );
}

#[test]
fn a_larger_resource_acreage_also_refuses_inconsistent_bucking() {
    let run = ContinuedRun::new(Options {
        cut: true,
        tail_plant: true,
        harvest_stand_acres: 40,
        harvest_resource_end: Some(2033),
        ..Options::default()
    });
    assert_eq!(
        run.source.harvest_resources().unwrap().used(id(188)),
        Some(&WideFrac::integer(3_200))
    );
    assert_eq!(
        run.evaluate(&run.frozen(0, true), true)
            .unwrap_err()
            .code()
            .0,
        214
    );
}
