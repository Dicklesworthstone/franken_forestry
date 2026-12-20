//! Validate the public county covariance boundary before indexing dense arrays.
use fforest_core::canonical::{self, Canonical};
use fforest_core::ids::Fips;
use fforest_core::refusal::REF_218;
use fforest_growth::fit::cluster::{CountyScoreMap, Cr1Covariance, Matrix, ParamVector, cr1};
use std::collections::BTreeMap;

fn covariance(entries: Vec<f64>) -> Cr1Covariance {
    Cr1Covariance {
        dim: 2,
        clusters: 3,
        entries,
    }
}

fn scores() -> CountyScoreMap {
    CountyScoreMap(BTreeMap::from([
        (Fips::new("48001").unwrap(), vec![2., -1.]),
        (Fips::new("48003").unwrap(), vec![-1., 0.]),
        (Fips::new("48005").unwrap(), vec![-1., 1.]),
    ]))
}

#[test]
fn cr1_overflowing_wire_dimension_refuses() {
    // 2^32 squared is zero under 64-bit wrapping multiplication.
    let bytes = br#"{"clusters":3,"dim":4294967296,"entries":[]}"#;
    assert!(canonical::from_bytes::<Cr1Covariance>(bytes).is_err());
}

#[test]
fn cr1_overflowing_native_dimension_refuses() {
    let dim = 1usize << (usize::BITS / 2);
    assert!(
        Matrix {
            dim,
            entries: vec![]
        }
        .validated()
        .is_err()
    );
    assert!(
        Cr1Covariance {
            dim,
            clusters: 3,
            entries: vec![]
        }
        .validated()
        .is_err()
    );
}

#[test]
fn cr1_incomplete_bread_before_multiplication() {
    let mut bread = Matrix {
        dim: 2,
        entries: vec![1., 0., 0.],
    };
    assert_eq!(cr1(&bread, &scores()).unwrap_err().code(), REF_218);
    bread.entries = vec![1., 0., 0., 1., 1.];
    assert_eq!(cr1(&bread, &scores()).unwrap_err().code(), REF_218);
    bread.dim = usize::MAX;
    assert_eq!(cr1(&bread, &scores()).unwrap_err().code(), REF_218);
}

#[test]
fn cr1_incomplete_covariance_has_no_standard_error() {
    assert!(covariance(vec![1.]).se(1).is_err());
    assert!(covariance(vec![1.]).se(0).is_err());
}

#[test]
fn cr1_invalid_tail_cannot_be_hidden_by_submatrix() {
    assert!(covariance(vec![1., 0., 0., f64::NAN]).submatrix(1).is_err());
    assert!(covariance(vec![1.]).submatrix(2).is_err());
}

#[test]
fn cr1_negative_variance_and_asymmetry_refuse() {
    for entries in [vec![-1., 0., 0., 1.], vec![1., 0.2, 0.1, 1.]] {
        let bad = covariance(entries);
        assert!(bad.clone().validated().is_err());
        assert!(canonical::to_bytes(&bad).is_err());
        let bytes = canonical::encode(&bad.to_value()).unwrap();
        assert!(canonical::from_bytes::<Cr1Covariance>(&bytes).is_err());
        assert!(
            bad.wald_stat(&ParamVector(vec![0., 1.]), &ParamVector(vec![0., 0.]))
                .is_err()
        );
    }
}

#[test]
fn cr1_wald_checks_cluster_count_and_all_entries() {
    let mut c = covariance(vec![1., 0., 0., 1.]);
    c.clusters = 1;
    assert!(
        c.wald_stat(&ParamVector(vec![1., 0.]), &ParamVector(vec![0., 0.]))
            .is_err()
    );
    c.clusters = 3;
    c.entries.pop();
    assert!(
        c.wald_stat(&ParamVector(vec![1., 0.]), &ParamVector(vec![0., 0.]))
            .is_err()
    );
}

#[test]
fn cr1_valid_joint_covariance_round_trip() {
    // Scores give a meat matrix [6,-3; -3,2]. Bread scales the first row by 1/2.
    let bread = Matrix {
        dim: 2,
        entries: vec![0.5, 0., 0., 1.],
    };
    let c = cr1(&bread, &scores()).unwrap();
    assert_eq!(c, covariance(vec![2.25, -2.25, -2.25, 3.]));
    assert_eq!(c.se(0).unwrap(), 1.5);
    assert_eq!(c.submatrix(1).unwrap().entries, [2.25]);
    let bytes = canonical::to_bytes(&c).unwrap();
    assert_eq!(canonical::from_bytes::<Cr1Covariance>(&bytes).unwrap(), c);
    let wald = c
        .wald_stat(&ParamVector(vec![1.5, 0.]), &ParamVector(vec![0., 0.]))
        .unwrap();
    assert!((wald - 4.).abs() < 1e-12);
    let zero = covariance(vec![0.; 4]).validated().unwrap();
    assert_eq!(zero.se(0).unwrap(), 0.);
    assert!(
        zero.wald_stat(&ParamVector(vec![1., 0.]), &ParamVector(vec![0., 0.]))
            .is_err()
    );
}
