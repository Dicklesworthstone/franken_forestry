//! Known answers use b3sum --derive-key on raw SHA-256 bytes, the compact
//! evaluation array, and the sorted array of distinct hex lineage strings.
use super::{input, inputs};
use fforest_core::canonical;
use fforest_core::data_contract::{FIA_UNIT_INCHES, FiaHoldoutManifest, FiaPairCorpus};
use fforest_core::ids::Digest32;
use fforest_core::kernelctl::DeterminismClass;
use fforest_core::refusal::{REF_218, REF_717};
use fforest_core::units::{Known, QtyValue, Ratio};
use fforest_growth::families::DataLineage;
use fforest_growth::fit::cluster::Cr1Covariance;
use fforest_growth::fit::contract::FitReceipt;
use fforest_growth::fit::mfia::{
    Columns, EcoCoding, HEIGHT_TERMS, MfiaDesign, MfiaForm, Publication, Term,
};
use fforest_growth::fit::{
    GrowthEstimand, GrowthEstimatorKind, GrowthFitContract, HeightChangeRule, MortalityEstimand,
};
use fforest_growth::inventory::contrast::compute_data_overlap;
use fforest_growth::inventory::skill;

fn design(train: &FiaPairCorpus, held: &FiaHoldoutManifest) -> MfiaDesign {
    let dates: Vec<_> = train
        .evalids
        .iter()
        .map(|&(state, kind, id)| Publication {
            state,
            kind,
            id,
            published: train.as_of,
        })
        .collect();
    MfiaDesign::build(train, held, &dates, &inputs(train)).unwrap()
}

// A supplied structural fixture, not the output of a two-county fit.
fn sample(design: &MfiaDesign) -> FitReceipt {
    let inches = |v| QtyValue {
        v,
        unit: FIA_UNIT_INCHES,
        bases: Default::default(),
    };
    FitReceipt {
        contract: GrowthFitContract {
            estimand: GrowthEstimand::SurvivorConditional,
            mortality_estimand: MortalityEstimand::IndependentCensoring {
                assumption: "Synthetic removals are independent.".into(),
            },
            estimator: GrowthEstimatorKind::LatentEndpointEiv {
                meas_sd: inches(0.12),
                rounding: inches(0.1),
            },
            height_change_rule: HeightChangeRule::ExcludeAndCount,
            includes_nonpositive: true,
        },
        lineage: design.data_lineage().unwrap(),
        form: Digest32::derive("FormSpecHash", b"synthetic-form"),
        pairs: 2,
        stems: design.mortality().len() as u64,
        counties: 2,
        cv_nll_path: vec![2.5, 1.5],
        params: vec![0.75],
        cr1_cov: Cr1Covariance {
            dim: 1,
            clusters: 2,
            entries: vec![0.25],
        },
        recovery: None,
        determinism: DeterminismClass::BitwisePortable,
        converged: true,
    }
}

fn identity(d: &MfiaDesign, m: &FiaHoldoutManifest) -> Digest32 {
    let r = sample(d);
    d.provisional_id(m, &r, r.digest().unwrap()).unwrap().0
}

#[test]
fn mfia_fit_candidate_checks_the_decoded_split_before_spending_solver_budget() {
    use fforest_core::kernelctl::{KernelCtl, KernelStop, NeverCancel, WorkBudget};
    use fforest_core::rand::PhiloxKey;
    let (train, mut held, _) = input();
    let d = design(&train, &held);
    let ctl = KernelCtl {
        seed: PhiloxKey {
            seed: 2871,
            kernel: 1001,
            tile: 0,
        },
        now: train.as_of,
        budget: WorkBudget::ZERO,
        determinism: DeterminismClass::BitwisePortable,
        cancel: &NeverCancel,
    };
    let refusal = |m: &FiaHoldoutManifest| match d.fit_candidate(m, None, &ctl).unwrap_err() {
        KernelStop::Refused(r) => r.code(),
        other => panic!("expected a refusal before fitting, got {other:?}"),
    };
    held.entries[0].lineage = Digest32::derive("test-independent", b"another plot");
    assert_eq!(refusal(&held), REF_218);
    held.manifest_digest = held.compute_manifest_digest().unwrap();
    assert_eq!(refusal(&held), REF_218);
    held.entries[0].lineage = train.pairs[0].lineage;
    held.manifest_digest = held.compute_manifest_digest().unwrap();
    assert_eq!(refusal(&held), REF_717);
}

#[test]
fn mfia_selected_form_binds_receipt_width_and_identity() {
    let (train, held, _) = input();
    let d = design(&train, &held);
    let columns = |terms| Columns {
        terms,
        eco: EcoCoding::default(),
    };
    let mut a = columns(vec![Term::LogDiameter, Term::BasalArea]);
    let b = columns(HEIGHT_TERMS.to_vec());
    let c = columns(vec![Term::LargerBasalArea]);
    let z = columns(vec![]);
    let form = MfiaForm::from_columns(&a, &b, &c, &z).unwrap();
    let mut r = sample(&d);
    r.form = form.digest();
    let bind = |f: &MfiaForm, r: &FitReceipt| f.provisional_id(&d, &held, r, r.digest().unwrap());
    assert_eq!(bind(&form, &r).unwrap_err().code(), REF_218);
    let n = form.widths().into_iter().sum::<usize>();
    r.params = vec![0.25; n];
    r.cr1_cov.dim = n;
    r.cr1_cov.entries = vec![0.; n * n];
    let first = bind(&form, &r).unwrap();
    r.params[0] += 0.125;
    let second = bind(&form, &r).unwrap();
    assert_ne!(first, second);
    a.terms.reverse();
    let other = MfiaForm::from_columns(&a, &b, &c, &z).unwrap();
    assert_eq!(bind(&other, &r).unwrap_err().code(), REF_218);
    r.form = other.digest();
    assert_ne!(bind(&other, &r).unwrap(), second);
}

#[test]
fn mfia_lineage_tags() {
    let (mut train, held, _) = input();
    let d = design(&train, &held);
    let data = d.data_lineage().unwrap();
    let DataLineage::Fia {
        snapshot,
        ref evalids,
        evalids_hash,
    } = data
    else {
        panic!("expected FIA")
    };
    assert_eq!(
        snapshot.to_hex(),
        "d4964d9f5085a1e4255bbc675b107cb00b1665b7f0ea53fe0783d323411b1dd8"
    );
    assert_eq!(
        evalids_hash.to_hex(),
        "b9c61bc2000b3926b047562f9453335ab51406e828c6aa606526e0467235498c"
    );
    assert_eq!(d.evaluations(), train.evalids);
    assert_eq!(evalids.len(), 8);
    let bytes = canonical::to_bytes(&data).unwrap();
    assert_eq!(canonical::from_bytes::<DataLineage>(&bytes).unwrap(), data);
    train.evalids.reverse();
    let reversed = design(&train, &held);
    assert_eq!(reversed, d);
    assert_eq!(identity(&reversed, &held), identity(&d, &held));
    // Reassign the same two evaluation numbers to different purposes.
    let a = train.evalids[0].2;
    train.evalids[0].2 = train.evalids[1].2;
    train.evalids[1].2 = a;
    let swapped = design(&train, &held);
    let other = swapped.data_lineage().unwrap();
    assert_ne!(other, data);
    assert_eq!(
        compute_data_overlap(&[&data, &other]).unwrap(),
        Known::Is(Ratio::ONE)
    );
    assert_ne!(identity(&swapped, &held), identity(&d, &held));
    train.evalids[0].2 = a;
    let shared = design(&train, &held);
    let DataLineage::Fia { evalids, .. } = shared.data_lineage().unwrap() else {
        unreachable!()
    };
    assert_eq!(shared.evaluations().len(), 8);
    assert_eq!(evalids.len(), 7);
    assert_ne!(identity(&shared, &held), identity(&d, &held));
}

#[test]
fn mfia_lineage_set_digest() {
    let (mut train, held, _) = input();
    let base = design(&train, &held);
    let original = base.lineage_set_digest().unwrap();
    assert_eq!(
        original.to_hex(),
        "801f9a9352fd5f069f59eedbcae900dac3cfda87ef6984430820b9642d59750b"
    );
    train.pairs.reverse();
    assert_eq!(
        design(&train, &held).lineage_set_digest().unwrap(),
        original
    );
    train.pairs[1].lineage = train.pairs[0].lineage;
    let duplicate = design(&train, &held);
    let reduced = duplicate.lineage_set_digest().unwrap();
    assert_ne!(reduced, original);
    assert_eq!(sample(&duplicate), sample(&base));
    assert_ne!(identity(&duplicate, &held), identity(&base, &held));
    train.pairs.pop();
    assert_eq!(design(&train, &held).lineage_set_digest().unwrap(), reduced);
}

#[test]
fn mfia_candidate_id_blocks_shared_lineage() {
    let (train, mut held, _) = input();
    let d = design(&train, &held);
    let r = sample(&d);
    let hash = r.digest().unwrap();
    let original = d.provisional_id(&held, &r, hash).unwrap();
    assert_ne!(original.0, Digest32::default());
    held.entries[0].lineage = Digest32::derive("test-independent", b"another plot");
    assert_eq!(
        d.provisional_id(&held, &r, hash).unwrap_err().code(),
        REF_218
    );
    held.manifest_digest = held.compute_manifest_digest().unwrap();
    held.validate().unwrap();
    assert_eq!(
        d.provisional_id(&held, &r, hash).unwrap_err().code(),
        REF_218
    );
    held.entries[0].lineage = train.pairs[0].lineage;
    held.manifest_digest = held.compute_manifest_digest().unwrap();
    assert_eq!(
        d.provisional_id(&held, &r, hash).unwrap_err().code(),
        REF_717
    );
}

#[test]
fn mfia_candidate_id_none_inflation() {
    let (train, held, _) = input();
    let d = design(&train, &held);
    let r = sample(&d);
    let hash = r.digest().unwrap();
    let id = identity(&d, &held);
    let preimage = format!(
        r#"{{"fit_receipt":"{}","form":"{}","inflation":"2015d447727c4420da9efafccbd5149b3b838a79a6e502e04768643959583346","lineage_set":"801f9a9352fd5f069f59eedbcae900dac3cfda87ef6984430820b9642d59750b"}}"#,
        hash.to_hex(),
        r.form.to_hex()
    );
    assert_eq!(
        id,
        Digest32::derive("ModelCandidateId", preimage.as_bytes())
    );
    let lineages: Vec<_> = train.pairs.iter().map(|r| r.lineage).collect();
    assert_eq!(
        id,
        skill::reform_candidate_id(
            skill::FormSpecHash(r.form),
            hash,
            None,
            &lineages,
            Some(&held)
        )
        .unwrap()
        .0
    );
}

#[test]
fn mfia_rejects_stale_and_unusable_receipts() {
    let (train, held, _) = input();
    let d = design(&train, &held);
    let r = sample(&d);
    let mut stale = r.clone();
    stale.params[0] += 0.125;
    assert_eq!(
        d.provisional_id(&held, &stale, r.digest().unwrap())
            .unwrap_err()
            .code(),
        REF_218
    );
    for change in 0..12 {
        let mut bad = r.clone();
        match change {
            0 => bad.lineage = DataLineage::None,
            1 => bad.converged = false,
            2 => bad.form = Digest32::default(),
            3 => bad.pairs += 1,
            4 => bad.stems += 1,
            5 => bad.counties = 9,
            6 => bad.cr1_cov.clusters = 9,
            7 => bad.cv_nll_path.clear(),
            8 => bad.contract.includes_nonpositive = false,
            9 => bad.contract.estimator = GrowthEstimatorKind::PositiveOnlyFoil,
            10 => bad.contract.height_change_rule = HeightChangeRule::ExplicitCovariate,
            _ => bad.params.clear(),
        }
        let hash = bad.digest().unwrap();
        assert_eq!(
            d.provisional_id(&held, &bad, hash).unwrap_err().code(),
            REF_218,
            "{change}"
        );
    }
}
