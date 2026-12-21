//! Check the public measurement arguments against equations in the original
//! units. The coefficients are valid for this synthetic panel only.
use super::{fitted_panel, height, near};
use crate::fit::eiv::quadrature_tables;
use crate::fit::mfia::{ConditionShare, DbhIn, DiameterShock, ExposureYears, TreeTerms};
use fforest_core::lift::{det, hash::hash_bytes};

#[test]
#[ignore = "release comparison against the four retained M-FIA documents"]
fn fitted_predictions_in_recorded_units() {
    let (design, _, candidate) = fitted_panel();
    // The BLAKE3 names under docs/delivery/artifacts predate the type
    // change. Bind the exact fit before expanding any of its equations.
    let records = candidate.records();
    for (document, expected) in [
        (
            &records.receipt,
            "cbd195475f656208c1fb22b78176a596b7f683e7ffba2c6e0ad27bab82afcd12",
        ),
        (
            &records.cv_nll_path,
            "73c4a1d9ac1c105e998c196c16fa86fedcfbacd2100819306c5b1497e81e89dc",
        ),
        (
            &records.params,
            "eb3fb13a87f82917abe7d5ca0f34b39bdee53e59d9b041b457905f471173f1d6",
        ),
        (
            &records.cr1_cov,
            "456cf95f85e4bba09e21c7e3670914e5d0400b25646dc6ee113ed38e2bc55c17",
        ),
    ] {
        assert_eq!(hash_bytes(document).to_hex(), expected);
    }
    let fit = candidate.fit();
    let b = fit.params();
    assert_eq!(fit.form().widths(), [5, 8, 4, 2]);
    let years = ExposureYears(0.625);
    let q = quadrature_tables();
    let growth = fit.diameter();
    super::check_growth_inputs(growth, TreeTerms::from(design.growth().next().unwrap()));
    let bark = f64::from(0.91_f32);
    let mut survivors = 0;
    for row in design.growth() {
        let tree = TreeTerms::from(row);
        let d = tree.dbh_in;
        let c = tree.condition;
        let eta = b[0] + b[1] * det::ln(d) + b[2] * c.ba_ft2_ac + b[3] * c.si_ft;
        let mut gain = 0.;
        for (z, weight) in q.gh32_normal_nodes.iter().zip(q.gh32_normal_weights) {
            let squared = det::exp(eta + det::exp(b[4]) * z);
            near(
                growth.dds5_in2(tree, DiameterShock(*z)).unwrap(),
                squared,
                1e-12 * squared.max(1.),
            );
            // Convert the five-year gain back to outside-bark inches,
            // then scale the diameter difference to the elapsed time.
            let inside = d * bark;
            gain += weight * (det::sqrt(inside * inside + squared) - inside) / bark;
        }
        near(
            growth.increment_in(tree, years).unwrap(),
            gain * 0.625 / 5.,
            1e-11,
        );
        survivors += 1;
    }
    assert_eq!(survivors, 859);
    assert_eq!(design.mortality().len(), 1920);
    for row in design.mortality() {
        let tree = TreeTerms::from(row);
        let rate = det::exp(
            b[13]
                + b[14] * tree.dbh_in * tree.dbh_in
                + b[15] * tree.pbal_ft2_ac
                + b[16] * tree.ln_crown_fraction,
        );
        near(
            fit.mortality().probability(tree, years).unwrap(),
            -det::expm1(-rate * 0.625),
            1e-12,
        );
    }
    assert_eq!(design.heights().len(), 320);
    for row in design.heights() {
        let start = DbhIn(row.dbh_in);
        let end = DbhIn(row.dbh_in + 0.25);
        let initial = height(&row.site, start.0);
        near(
            fit.height().height_ft(&row.site, start).unwrap(),
            initial,
            1e-10,
        );
        near(
            fit.height().increment_ft(&row.site, start, end).unwrap(),
            height(&row.site, end.0) - initial,
            1e-10,
        );
    }
    assert_eq!(design.ingrowth().len(), 320);
    for row in design.ingrowth() {
        let added = fit
            .ingrowth()
            .predict(&row.terms, years, ConditionShare(0.375))
            .unwrap();
        let rate = det::exp(b[17] + b[18] * row.terms.ba_ft2_ac);
        near(added.expected_subplot_count, rate * 0.625 * 0.375, 1e-12);
    }
    // Carry the same units through a mixed stand, including the fifth-year
    // recruitment boundary and split intervals.
    super::project::check_fit(fit);
    println!(
        "M-FIA {} matched 4 documents, {survivors} survivors, 1920 risks, 320 height pairs and 320 counts",
        candidate.id().0.to_hex(),
    );
}
