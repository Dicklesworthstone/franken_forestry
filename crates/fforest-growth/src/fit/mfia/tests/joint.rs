use super::{control, county, diameter, near, panel};
use crate::fit::cluster::CountyScoreMap;
use crate::fit::mfia::{MfiaFit, joint::CountyBlock};
use fforest_core::kernelctl::{CancelProbe, KernelCtl, KernelStop, WorkBudget};
use fforest_core::lift::det;
use std::collections::BTreeMap;

#[test]
fn mfia_joint_covariance_uses_shared_counties_and_original_units() {
    let a = CountyBlock::new(
        &[2., -1., -1., 2.],
        CountyScoreMap(BTreeMap::from([
            (county(1), vec![3., 0.]),
            (county(3), vec![-3., 0.]),
        ])),
        &[1., 2.],
    )
    .unwrap();
    let b = CountyBlock::new(
        &[0.5],
        CountyScoreMap(BTreeMap::from([
            (county(5), vec![-4.]),
            (county(3), vec![4.]),
        ])),
        &[4.],
    )
    .unwrap();
    near(a.covariance().unwrap().get(0, 0), 16., 1e-12);
    near(b.covariance().unwrap().get(0, 0), 16., 1e-12);
    let cov = CountyBlock::stack(&[a, b]).unwrap();
    assert_eq!((cov.clusters, cov.dim), (3, 3));
    // County influences in reported units:
    // 48001 (+2,+1/2,0), 48003 (-2,-1/2,+2), 48005 (0,0,-2).
    // Multiply the sum of outer products by 3/2.
    let expected = [12., 3., -6., 3., 0.75, -1.5, -6., -1.5, 12.];
    for (&v, w) in cov.entries.iter().zip(expected) {
        near(v, w, 1e-12);
    }
}

#[test]
fn mfia_joint_requires_consistent_scores_and_supported_scales() {
    let scores = CountyScoreMap(BTreeMap::from([
        (county(1), vec![1.]),
        (county(3), vec![-1.]),
    ]));
    assert!(CountyBlock::stack(&[]).is_err());
    assert!(CountyBlock::new(&[1.], CountyScoreMap::default(), &[1.]).is_err());
    for scale in [0., -1., f64::NAN, f64::INFINITY] {
        assert!(CountyBlock::new(&[1.], scores.clone(), &[scale]).is_err());
    }
    for info in [&[][..], &[0.], &[1., 2.]] {
        assert!(CountyBlock::new(info, scores.clone(), &[1.]).is_err());
    }
    for bad in [vec![], vec![0., 1.], vec![f64::INFINITY]] {
        let mut s = scores.clone();
        s.0.insert(county(1), bad);
        assert!(CountyBlock::new(&[1.], s, &[1.]).is_err());
    }
    let overflow = CountyBlock::new(&[1.], scores, &[f64::MAX]).unwrap();
    assert!(overflow.covariance().is_err());
}

#[test]
fn mfia_joint_control_stops_before_fitting_or_between_axes() {
    let d = diameter::tests::panel();
    let p = diameter::tests::protocol();
    let mut c = control();
    assert!(d.fit(None, &c).is_err());
    c.budget = WorkBudget::ZERO;
    assert!(matches!(
        d.fit(Some(&p), &c),
        Err(KernelStop::BudgetExhausted { at_step: 0 })
    ));
    struct Stop;
    impl CancelProbe for Stop {
        fn requested(&self) -> bool {
            true
        }
    }
    c.cancel = &Stop;
    assert!(matches!(
        d.fit(Some(&p), &c),
        Err(KernelStop::Cancelled { at_step: 0 })
    ));

    let d = panel();
    let mut c = control();
    let mut meter = c.meter();
    let (height, _) = d.height_with_meter(&mut meter).unwrap();
    let spent = c.budget.solver_iters - meter.remaining().solver_iters;
    assert!(spent > 0);
    assert_eq!(height, d.fit_height(&c).unwrap());
    c.budget.solver_iters = spent;
    let mut meter = c.meter();
    d.height_with_meter(&mut meter).unwrap();
    assert!(
        matches!(d.ingrowth_with_meter(&mut meter),Err(KernelStop::BudgetExhausted{at_step}) if at_step==spent)
    );
}

// Called by the full, opt-in selection run. All four synthetic rosters
// cover the same 40 counties, hence the same finite-sample correction.
pub(super) fn check_fit(f: &MfiaFit, ctl: &KernelCtl<'_>) {
    let joint = f.covariance();
    let blocks = [
        f.diameter().joint_covariance(),
        &f.height().fit().covariance,
        &f.mortality().fit().covariance,
        &f.ingrowth().fit().covariance,
    ];
    assert_eq!(joint.clusters, 40);
    assert_eq!(joint.dim, f.params().len());
    let widths = f.form().widths();
    assert_eq!(blocks.map(|b| b.dim), widths);
    let mut offset = 0;
    for b in blocks {
        assert_eq!(b.clusters, joint.clusters);
        for i in 0..b.dim {
            for j in 0..b.dim {
                assert_eq!(joint.get(i + offset, j + offset), b.get(i, j));
            }
        }
        offset += b.dim;
    }
    assert_eq!(offset, joint.dim);
    assert_eq!(
        det::exp(f.params()[widths[0] - 1]),
        f.diameter().sigma_zeta()
    );
    assert_eq!(
        &f.params()[..widths[0] - 1],
        f.diameter().fit().coefficients
    );
    let mortality = widths[0] + widths[1];
    assert_eq!(
        &f.params()[widths[0]..mortality],
        f.height().fit().coefficients
    );
    assert_eq!(
        &f.params()[mortality..mortality + widths[2]],
        f.mortality().fit().coefficients
    );
    assert_eq!(
        &f.params()[mortality + widths[2]..],
        f.ingrowth().fit().coefficients
    );
    let cross = joint.get(0, mortality);
    assert!(cross.is_finite() && cross != 0.);
    assert!((1..=ctl.budget.solver_iters).contains(&f.solver_iters()));
    println!(
        "MFIA_JOINT dim={} counties={} intercept_cross_cov={} solver_iters={}",
        joint.dim,
        joint.clusters,
        cross,
        f.solver_iters()
    );
}
