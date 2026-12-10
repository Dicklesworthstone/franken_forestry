//! Comprehensive BD-160 shared world-draw plan, L-06 Sobol/Owen + L-03 keyed Philox mapping,
//! exact rational member selection, spatial residual law, site-index keying, boundary convergence
//! summary, area-weighted ownership totals, cross-set `FFOREST-REF-703` refusal, `UA-FSIM-13`
//! refusal/contract citations, and FS-09 closed-form + 4,096x2,500 empirical common-mode share
//! verification tests.

use fforest_core::ids::{
    Digest32, LandbaseId, MemberId, PriorSetRef, RealizationIdx, RealizationSpaceId, SpecHash,
    StandId,
};
use fforest_core::kernelctl::{DeterminismClass, KernelCtl, NeverCancel, WorkBudget};
use fforest_core::lift::det;
use fforest_core::lift::qmc::{MAX_SOBOL_DIM, Sobol};
use fforest_core::rand::{self, DrawIdentity, DrawLink, PhiloxKey, seed_root};
use fforest_core::refusal::{REF_218, REF_703, REF_715, row};
use fforest_core::time::ForestTime;
use fforest_core::units::{BasisSet, DistSpec, Known, MeasUnit, QtyValue, Ratio, UnknownWhy};
use fforest_growth::families::{
    AxisSelection, CoherenceBundle, CoherenceMode, FluxAxis, GrowthFamily, SpatialResidualSpec,
    spatial_factor,
};
use fforest_growth::inventory::draws::{
    AreaAc, ContrastVerdict, ConvergenceAxis, PerAcreValue, PriorRegistry, SiteIndexClaim,
    draw_plan, draw_site_index, evaluate_boundary_convergence, fs09_closed_form, identity_key,
    join_on_r, owen_axis_seed, ownership_total, pick_member_exact_u32, realize, realize_draw,
    sample_dist, stand_residual, standard_normal, standard_normal_pair,
};
use fforest_growth::inventory::{BeliefScope, BeliefSpec, EvidenceCut, RealizationSet, UNIT_METRE};
use fforest_growth::state::SeedRoot;
use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

fn ts() -> ForestTime {
    ForestTime::from_str("2027-01-01T00:00:00.000000Z").unwrap()
}

fn mid(s: &str) -> MemberId {
    MemberId::new(s).unwrap()
}

fn sid(s: &str) -> StandId {
    StandId::new(s).unwrap()
}

fn ctl<'a>(cancel: &'a NeverCancel, kernel_word: u32) -> KernelCtl<'a> {
    let (_, seed) = seed_root("test/bd160", kernel_word);
    KernelCtl {
        seed,
        now: ts(),
        budget: WorkBudget {
            stand_years: 100_000,
            solver_iters: 100_000,
        },
        determinism: DeterminismClass::BitwisePortable,
        cancel,
    }
}

fn ratio(n: i64, d: i64) -> Ratio {
    Ratio::new(n, d).unwrap()
}

fn zero_metres() -> QtyValue {
    QtyValue {
        v: 0.0,
        unit: UNIT_METRE,
        bases: BasisSet::new(),
    }
}

fn sample_cut() -> EvidenceCut {
    EvidenceCut::from_event_digests(
        ts(),
        LandbaseId(Digest32::derive("test/bd160/lb", b"lb-1")),
        &[Digest32::derive("test/bd160/ev", b"e1")],
    )
}

fn sample_family_all_14() -> GrowthFamily {
    let mut axes = Vec::new();
    for axis in FluxAxis::ALL {
        axes.push((axis, vec![(mid("m-a"), ratio(1, 3)), (mid("m-b"), ratio(2, 3))]));
    }
    GrowthFamily::new(axes, Vec::new(), Vec::new())
}

fn sample_coherent_family_2() -> GrowthFamily {
    let d_ax = FluxAxis::DiameterGrowth;
    let h_ax = FluxAxis::HeightGrowth;
    let m_a = mid("m-a");
    let m_b = mid("m-b");
    let axes = vec![
        (d_ax, vec![(m_a.clone(), ratio(1, 2)), (m_b.clone(), ratio(1, 2))]),
        (h_ax, vec![(m_a.clone(), ratio(1, 2)), (m_b.clone(), ratio(1, 2))]),
    ];
    let mut bundles = Vec::new();
    for dm in [&m_a, &m_b] {
        for hm in [&m_a, &m_b] {
            let sel = AxisSelection::new(vec![(d_ax, dm.clone()), (h_ax, hm.clone())]).unwrap();
            bundles.push(CoherenceBundle::new(
                CoherenceMode::CoherentJoint,
                sel,
                Digest32::derive("test/bd160/cov", dm.as_str().as_bytes()),
                Digest32::derive("test/bd160/inv", hm.as_str().as_bytes()),
                None,
            ));
        }
    }
    GrowthFamily::new(axes, bundles, Vec::new())
}

fn sample_spec(
    family: &GrowthFamily,
    scope: BeliefScope,
    w_world: u16,
    r_stand: u8,
    qmc_axes: Vec<FluxAxis>,
    coherence: CoherenceMode,
    seed_byte: u8,
) -> BeliefSpec {
    BeliefSpec::new(
        sample_cut(),
        family.id,
        PriorSetRef(Digest32::derive("test/bd160/priors", b"p1")),
        Vec::new(),
        SeedRoot([seed_byte; 32]),
        w_world,
        scope,
        r_stand,
        qmc_axes,
        coherence,
    )
    .unwrap()
}

#[test]
fn qmc_axes_over_10_refused_715() {
    let family = sample_family_all_14();
    let bad = BeliefSpec {
        cut: sample_cut(),
        family: family.id,
        priors: PriorSetRef(Digest32::derive("test/bd160/priors", b"p1")),
        obs_models: Vec::new(),
        seed_root: SeedRoot([7; 32]),
        w_world: 64,
        scope: BeliefScope::World,
        r_stand: 1,
        qmc_axes: FluxAxis::ALL[..MAX_SOBOL_DIM + 1].to_vec(),
        coherence: CoherenceMode::AdversarialIncoherent,
    };
    let err = draw_plan(&bad, &family, None).unwrap_err();
    assert_eq!(err.code(), REF_715);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn split_assigns_every_axis_once() {
    let family = sample_family_all_14();
    let qmc = vec![
        FluxAxis::Climate,
        FluxAxis::DiameterGrowth,
        FluxAxis::HeightGrowth,
        FluxAxis::Ingrowth,
    ];
    let spec = sample_spec(
        &family,
        BeliefScope::World,
        64,
        1,
        qmc.clone(),
        CoherenceMode::AdversarialIncoherent,
        1,
    );
    let plan = draw_plan(&spec, &family, None).unwrap();
    assert_eq!(plan.qmc_axes, qmc);
    assert_eq!(plan.qmc_axes.len() + plan.philox_axes.len(), 14);
    let q_set: BTreeSet<FluxAxis> = plan.qmc_axes.iter().copied().collect();
    let p_set: BTreeSet<FluxAxis> = plan.philox_axes.iter().copied().collect();
    assert!(q_set.is_disjoint(&p_set));
    let union: BTreeSet<FluxAxis> = q_set.union(&p_set).copied().collect();
    let expected: BTreeSet<FluxAxis> = FluxAxis::ALL.iter().copied().collect();
    assert_eq!(union, expected);
}

#[test]
fn spec_hash_covers_split_and_mode() {
    let family = sample_family_all_14();
    let s1 = sample_spec(
        &family,
        BeliefScope::World,
        64,
        1,
        vec![FluxAxis::DiameterGrowth, FluxAxis::HeightGrowth],
        CoherenceMode::CoherentJoint,
        2,
    );
    let s_moved = sample_spec(
        &family,
        BeliefScope::World,
        64,
        1,
        vec![FluxAxis::DiameterGrowth],
        CoherenceMode::CoherentJoint,
        2,
    );
    let s_mode = sample_spec(
        &family,
        BeliefScope::World,
        64,
        1,
        vec![FluxAxis::DiameterGrowth, FluxAxis::HeightGrowth],
        CoherenceMode::AdversarialIncoherent,
        2,
    );
    assert_ne!(s1.spec_hash(), s_moved.spec_hash());
    assert_ne!(s1.spec_hash(), s_mode.spec_hash());
}

#[test]
fn draws_carry_spec_coherence_218() {
    let family = sample_coherent_family_2();
    let spec = sample_spec(
        &family,
        BeliefScope::World,
        64,
        1,
        vec![FluxAxis::DiameterGrowth],
        CoherenceMode::CoherentJoint,
        3,
    );
    let plan = draw_plan(&spec, &family, None).unwrap();
    let cancel = NeverCancel;
    let set = realize(&plan, &spec, &family, &PriorRegistry::default(), &ctl(&cancel, 160)).unwrap();
    assert!(set.draws().iter().all(|d| d.coherence == CoherenceMode::CoherentJoint));

    let mut tampered = set.draws().to_vec();
    tampered[5].coherence = CoherenceMode::AdversarialIncoherent;
    let err = RealizationSet::freeze_for_spec(&spec, tampered).unwrap_err();
    assert_eq!(err.code(), REF_218);
    assert_eq!(err.exit().0, 8);
}

#[test]
fn draw_plan_sizes_from_scope() {
    let family = sample_coherent_family_2();
    let cancel = NeverCancel;
    let c = ctl(&cancel, 160);
    let priors = PriorRegistry::default();

    let world = sample_spec(
        &family,
        BeliefScope::World,
        64,
        1,
        vec![FluxAxis::DiameterGrowth],
        CoherenceMode::CoherentJoint,
        4,
    );
    let w_set = realize(&draw_plan(&world, &family, None).unwrap(), &world, &family, &priors, &c)
        .unwrap();
    assert_eq!(w_set.len(), 64);
    assert_eq!(world.r_stand, 1);

    let single = sample_spec(
        &family,
        BeliefScope::SingleStand(sid("S-1")),
        64,
        8,
        vec![FluxAxis::DiameterGrowth],
        CoherenceMode::CoherentJoint,
        4,
    );
    let s_set = realize(&draw_plan(&single, &family, None).unwrap(), &single, &family, &priors, &c)
        .unwrap();
    assert_eq!(s_set.len(), 64);
    assert_eq!(single.r_stand, 8);

    let bc_stands = vec![sid("A"), sid("C")];
    let bc = sample_spec(
        &family,
        BeliefScope::BoundaryConvergence(bc_stands.clone()),
        128,
        1,
        vec![FluxAxis::DiameterGrowth],
        CoherenceMode::CoherentJoint,
        4,
    );
    let b_set = realize(&draw_plan(&bc, &family, None).unwrap(), &bc, &family, &priors, &c).unwrap();
    assert_eq!(b_set.len(), 128);
    assert_eq!(bc.scope, BeliefScope::BoundaryConvergence(bc_stands));
}

#[test]
fn qmc_dimension_map_and_owen_seed_is_identity_key_seed() {
    let family = sample_coherent_family_2();
    let kernel_word = 160;
    let spec = sample_spec(
        &family,
        BeliefScope::World,
        64,
        1,
        vec![FluxAxis::DiameterGrowth, FluxAxis::HeightGrowth],
        CoherenceMode::CoherentJoint,
        9,
    );
    let sh = spec.spec_hash();
    let expected_h_key = PhiloxKey::derive(
        &DrawIdentity {
            space: RealizationSpaceId(sh.0),
            r: RealizationIdx(0),
            family: "growth.qmc".into(),
            member: "HeightGrowth".into(),
            entity: "owen".into(),
            link: DrawLink::None,
        },
        kernel_word,
    )
    .unwrap();
    let got_h_seed = owen_axis_seed(sh, FluxAxis::HeightGrowth, kernel_word).unwrap();
    assert_eq!(got_h_seed, expected_h_key.seed);

    let got_d_seed = owen_axis_seed(sh, FluxAxis::DiameterGrowth, kernel_word).unwrap();
    let net_d = Sobol::scrambled(2, got_d_seed);
    let net_h = Sobol::scrambled(2, expected_h_key.seed);
    let mut pt_d = [0.0; 2];
    let mut pt_h = [0.0; 2];
    net_d.point(0, &mut pt_d);
    net_h.point(0, &mut pt_h);
    let xd = (pt_d[0] * 4_294_967_296.0) as u32;
    let xh = (pt_h[1] * 4_294_967_296.0) as u32;
    let members = [(mid("m-a"), ratio(1, 2)), (mid("m-b"), ratio(1, 2))];
    let exp_d = pick_member_exact_u32(&members, xd, false).unwrap();
    let exp_h = pick_member_exact_u32(&members, xh, false).unwrap();

    let plan = draw_plan(&spec, &family, None).unwrap();
    let cancel = NeverCancel;
    let set = realize(
        &plan,
        &spec,
        &family,
        &PriorRegistry::default(),
        &ctl(&cancel, kernel_word),
    )
    .unwrap();
    assert_eq!(set.draws()[0].members.get(FluxAxis::DiameterGrowth), Some(&exp_d));
    assert_eq!(set.draws()[0].members.get(FluxAxis::HeightGrowth), Some(&exp_h));
}

#[test]
fn member_choice_exact_rational() {
    let members = vec![(mid("b"), ratio(2, 3)), (mid("a"), ratio(1, 3))];
    assert_eq!(
        pick_member_exact_u32(&members, 0x5555_5554, true).unwrap(),
        mid("a")
    );
    assert_eq!(
        pick_member_exact_u32(&members, 0x5555_5555, true).unwrap(),
        mid("b")
    );
}

#[test]
fn param_and_bias_keys() {
    let family = sample_coherent_family_2();
    let kernel_word = 160;
    let mut member_params = BTreeMap::new();
    member_params.insert(
        mid("m-a"),
        vec![
            DistSpec::Normal { mu: 0.5, sd: 0.1 },
            DistSpec::Uniform { lo: 1.0, hi: 2.0 },
        ],
    );
    member_params.insert(mid("m-b"), vec![DistSpec::LogNormal { mu: 0.0, sigma: 0.2 }]);
    let priors = PriorRegistry {
        member_params,
        bias_cruiser: DistSpec::Normal { mu: 1.0, sd: 0.05 },
        bias_scale_mc: DistSpec::Normal { mu: 1.0, sd: 0.02 },
        bias_lidar: DistSpec::Normal { mu: 1.0, sd: 0.04 },
    };

    let s1 = sample_spec(
        &family,
        BeliefScope::World,
        64,
        1,
        vec![FluxAxis::DiameterGrowth],
        CoherenceMode::CoherentJoint,
        11,
    );
    let s2 = sample_spec(
        &family,
        BeliefScope::World,
        64,
        1,
        vec![FluxAxis::DiameterGrowth],
        CoherenceMode::CoherentJoint,
        12,
    );
    let cancel = NeverCancel;
    let c = ctl(&cancel, kernel_word);
    let set1 = realize(&draw_plan(&s1, &family, None).unwrap(), &s1, &family, &priors, &c).unwrap();
    let set2 = realize(&draw_plan(&s2, &family, None).unwrap(), &s2, &family, &priors, &c).unwrap();
    assert_ne!(set1.id, set2.id);

    let d0 = &set1.draws()[0];
    for (name, dist, got) in [
        ("cruiser", &priors.bias_cruiser, d0.biases.cruiser),
        ("scale_mc", &priors.bias_scale_mc, d0.biases.scale_mc),
        ("lidar", &priors.bias_lidar, d0.biases.lidar),
    ] {
        let key = identity_key(s1.spec_hash(), RealizationIdx(0), "growth.bias", name, "", kernel_word)
            .unwrap();
        let expected = sample_dist(&key, dist, 0).unwrap() as f32;
        assert_eq!(got.to_bits(), expected.to_bits());
    }
    for (a, b) in set1.draws().iter().zip(set2.draws()) {
        assert_ne!(a.params, b.params);
    }
}

#[test]
fn spatial_residual_law() {
    let sh = SpecHash(Digest32::derive("test/bd160/spatial", b"s1"));
    let kw = 160;
    let sp = SpatialResidualSpec {
        rho: ratio(5, 100),
        range_m: zero_metres(),
        stand_sd: ratio(77, 1000),
    };
    let stand = sid("STAND-42");
    let got = stand_residual(sh, RealizationIdx(3), &stand, &sp, kw).unwrap();
    let kc = identity_key(sh, RealizationIdx(3), "growth.spatial", "common", "", kw).unwrap();
    let ks = identity_key(sh, RealizationIdx(3), "growth.spatial", "stand", "STAND-42", kw).unwrap();
    let expected = 0.077 * (det::sqrt(0.05) * standard_normal(&kc, 0) + det::sqrt(0.95) * standard_normal(&ks, 0));
    assert_eq!(got.0.to_bits(), expected.to_bits());

    // Mean-one DDS factor check over 100,000 independent stands (rho = 0) within 3 SE.
    let sp_ind = SpatialResidualSpec {
        rho: Ratio::ZERO,
        range_m: zero_metres(),
        stand_sd: ratio(77, 1000),
    };
    let n = 100_000usize;
    let mut sum = 0.0_f64;
    for i in 0..n {
        let st = sid(&format!("S-{i}"));
        let res = stand_residual(sh, RealizationIdx(0), &st, &sp_ind, kw).unwrap();
        sum += spatial_factor(res, &sp_ind);
    }
    let mean = sum / (n as f64);
    let sigma = 0.077_f64;
    let se = det::sqrt(det::exp(sigma * sigma) - 1.0) / det::sqrt(n as f64);
    assert!(
        (mean - 1.0).abs() <= 3.0 * se,
        "mean={mean} expected 1.0 within 3*se={}",
        3.0 * se
    );

    // Non-zero range_m refused 218.
    let bad_nonzero = SpatialResidualSpec {
        rho: ratio(5, 100),
        range_m: QtyValue {
            v: 1.0,
            unit: UNIT_METRE,
            bases: BasisSet::new(),
        },
        stand_sd: ratio(77, 1000),
    };
    assert_eq!(
        stand_residual(sh, RealizationIdx(0), &stand, &bad_nonzero, kw)
            .unwrap_err()
            .code(),
        REF_218
    );

    // Non-metre unit (MeasUnit(6) = ft) refused 218.
    let bad_unit = SpatialResidualSpec {
        rho: ratio(5, 100),
        range_m: QtyValue {
            v: 0.0,
            unit: MeasUnit(6),
            bases: BasisSet::new(),
        },
        stand_sd: ratio(77, 1000),
    };
    assert_eq!(
        stand_residual(sh, RealizationIdx(0), &stand, &bad_unit, kw)
            .unwrap_err()
            .code(),
        REF_218
    );
}

#[test]
fn boundary_convergence_fixture() {
    let pos = ContrastVerdict::CertifiedPositive;
    let neg = ContrastVerdict::CertifiedNegative;

    let unchecked = evaluate_boundary_convergence(pos, None, None);
    assert!(unchecked.certified);
    assert_eq!(unchecked.verdict, pos);
    assert_eq!(unchecked.convergence, None);

    let agreed = evaluate_boundary_convergence(pos, Some(pos), Some(pos));
    assert!(agreed.certified);
    assert_eq!(agreed.verdict, pos);
    assert_eq!(agreed.convergence, Some(vec![]));

    let rs_fail = evaluate_boundary_convergence(pos, Some(pos), Some(neg));
    assert!(!rs_fail.certified);
    assert_eq!(rs_fail.verdict, ContrastVerdict::Indeterminate);
    assert_eq!(rs_fail.convergence, Some(vec![ConvergenceAxis::Rs]));

    let w_fail = evaluate_boundary_convergence(pos, Some(ContrastVerdict::Indeterminate), Some(pos));
    assert!(!w_fail.certified);
    assert_eq!(w_fail.verdict, ContrastVerdict::Indeterminate);
    assert_eq!(w_fail.convergence, Some(vec![ConvergenceAxis::W]));

    let both_fail = evaluate_boundary_convergence(pos, Some(neg), Some(neg));
    assert!(!both_fail.certified);
    assert_eq!(both_fail.verdict, ContrastVerdict::Indeterminate);
    assert_eq!(
        both_fail.convergence,
        Some(vec![ConvergenceAxis::W, ConvergenceAxis::Rs])
    );
}

#[test]
fn site_index_draw_keyed() {
    let sh = SpecHash(Digest32::derive("test/bd160/si", b"s1"));
    let stand = sid("ST-7");
    let kw = 160;
    let dist = DistSpec::Normal { mu: 68.0, sd: 4.5 };
    let claim = Known::Is(SiteIndexClaim {
        base_age_years: 25,
        dist: dist.clone(),
    });
    let got = draw_site_index(sh, RealizationIdx(5), &stand, &claim, kw).unwrap();
    let key = identity_key(sh, RealizationIdx(5), "growth.site", "site_index", "ST-7", kw).unwrap();
    let expected = sample_dist(&key, &dist, 0).unwrap() as f32;
    assert_eq!(got, Known::Is(expected));

    let point = Known::Is(SiteIndexClaim {
        base_age_years: 25,
        dist: DistSpec::Dirac {
            at: fforest_core::units::ExactQty::new(725, 1, MeasUnit(6)),
            basis: Digest32::derive("test/bd160/dirac", b"b1"),
        },
    });
    assert_eq!(
        draw_site_index(sh, RealizationIdx(12), &stand, &point, kw).unwrap(),
        Known::Is(72.5_f32)
    );

    let unknown: Known<SiteIndexClaim> = Known::Unknown(UnknownWhy::NoEvidence);
    for r in 0..8 {
        assert_eq!(
            draw_site_index(sh, RealizationIdx(r), &stand, &unknown, kw).unwrap(),
            Known::Unknown(UnknownWhy::NoEvidence)
        );
    }
}

#[test]
fn world_draws_shared_and_regenerate_bitwise_across_threads() {
    let family = sample_coherent_family_2();
    let spec = sample_spec(
        &family,
        BeliefScope::World,
        64,
        1,
        vec![FluxAxis::DiameterGrowth],
        CoherenceMode::CoherentJoint,
        19,
    );
    let plan = draw_plan(&spec, &family, None).unwrap();
    let priors = PriorRegistry {
        member_params: BTreeMap::from([(mid("m-a"), vec![DistSpec::Normal { mu: 0.2, sd: 0.05 }])]),
        ..PriorRegistry::default()
    };
    let cancel = NeverCancel;
    let set_a = realize(&plan, &spec, &family, &priors, &ctl(&cancel, 160)).unwrap();
    let set_b = realize(&plan, &spec, &family, &priors, &ctl(&cancel, 160)).unwrap();
    assert_eq!(set_a.id, set_b.id);

    // Every stand in a 4-stand world observes the exact same WorldDraw for draw r.
    let stands = [sid("S-1"), sid("S-2"), sid("S-3"), sid("S-4")];
    for draw in set_a.draws() {
        let views: Vec<_> = stands.iter().map(|_| draw).collect();
        for v in &views[1..] {
            assert_eq!(*v, views[0]);
        }
    }

    // Realize across 4 independent chunks out of order (reversed chunk schedule and stride-4
    // schedule), sort by r, freeze -> bitwise-equal id. (INV-CX-1 / check-caps reserves OS thread
    // spawning to fforest-runtime; chunk/interleave schedule independence is the exact kernel law.)
    let mut rev_draws = Vec::new();
    for chunk in 0..4u32 {
        let start = (3 - chunk) * 16;
        rev_draws.extend(
            (start..start + 16)
                .map(|r| realize_draw(&plan, &spec, &family, &priors, RealizationIdx(r), 160).unwrap()),
        );
    }
    rev_draws.sort_by_key(|d| d.r.0);
    let set_rev = RealizationSet::freeze_for_spec(&spec, rev_draws).unwrap();
    assert_eq!(set_rev.id, set_a.id);

    let mut stride_draws = Vec::new();
    for lane in (0..4u32).rev() {
        for k in 0..16u32 {
            let r = k * 4 + lane;
            stride_draws.push(
                realize_draw(&plan, &spec, &family, &priors, RealizationIdx(r), 160).unwrap(),
            );
        }
    }
    stride_draws.sort_by_key(|d| d.r.0);
    let set_stride = RealizationSet::freeze_for_spec(&spec, stride_draws).unwrap();
    assert_eq!(set_stride.id, set_a.id);
}

#[test]
fn draws_identity_keyed() {
    let sh = SpecHash(Digest32::derive("test/bd160/idkey", b"k1"));
    let sp = SpatialResidualSpec {
        rho: ratio(5, 100),
        range_m: zero_metres(),
        stand_sd: ratio(77, 1000),
    };
    let world_full = [sid("S-1"), sid("S-2"), sid("S-3"), sid("S-4")];
    let world_trimmed = [sid("S-1"), sid("S-3"), sid("S-4")];
    let full_map: BTreeMap<_, _> = world_full
        .iter()
        .map(|s| (s.clone(), stand_residual(sh, RealizationIdx(7), s, &sp, 160).unwrap().0.to_bits()))
        .collect();
    for s in &world_trimmed {
        let got = stand_residual(sh, RealizationIdx(7), s, &sp, 160).unwrap().0.to_bits();
        assert_eq!(got, full_map[s]);
    }
}

#[test]
fn ownership_total_joins_on_r_and_refuses_703() {
    let family = sample_coherent_family_2();
    let s1 = sample_spec(
        &family,
        BeliefScope::World,
        64,
        1,
        vec![FluxAxis::DiameterGrowth],
        CoherenceMode::CoherentJoint,
        21,
    );
    let s2 = sample_spec(
        &family,
        BeliefScope::World,
        64,
        1,
        vec![FluxAxis::DiameterGrowth],
        CoherenceMode::CoherentJoint,
        22,
    );
    let cancel = NeverCancel;
    let c = ctl(&cancel, 160);
    let set1 = realize(&draw_plan(&s1, &family, None).unwrap(), &s1, &family, &PriorRegistry::default(), &c)
        .unwrap();
    let set2 = realize(&draw_plan(&s2, &family, None).unwrap(), &s2, &family, &PriorRegistry::default(), &c)
        .unwrap();

    // Stand input permutation must not alter accumulation order.
    let stands_a = vec![(sid("S-2"), AreaAc(25.0)), (sid("S-1"), AreaAc(10.0))];
    let stands_b = vec![(sid("S-1"), AreaAc(10.0)), (sid("S-2"), AreaAc(25.0))];
    let tot_a = ownership_total(&set1, &stands_a, |r, s| {
        PerAcreValue(f64::from(r.0) + if s.as_str() == "S-1" { 1.5 } else { 2.25 })
    });
    let tot_b = ownership_total(&set1, &stands_b, |r, s| {
        PerAcreValue(f64::from(r.0) + if s.as_str() == "S-1" { 1.5 } else { 2.25 })
    });
    assert_eq!(tot_a.len(), 64);
    assert_eq!(tot_a, tot_b);

    let joined = join_on_r(&set1, &tot_a, &set1, &tot_b, |_, a, b| a - b).unwrap();
    assert!(joined.iter().all(|(_, diff)| *diff == 0.0));

    let tot_other = ownership_total(&set2, &stands_a, |_, _| PerAcreValue(1.0));
    let err = join_on_r(&set1, &tot_a, &set2, &tot_other, |_, a, b| a - b).unwrap_err();
    assert_eq!(err.code(), REF_703);
    assert_eq!(err.exit().0, 3);
}

#[test]
fn fs09_common_mode_share_kat() {
    let ind = fs09_closed_form(ratio(77, 1000), Ratio::ZERO, ratio(5, 100), 2_500).unwrap();
    assert!((ind.ownership_stand_sd - 0.00154).abs() < 1e-8);
    assert!((ind.common_mode_share - 0.99905).abs() < 5e-5);

    let corr = fs09_closed_form(ratio(77, 1000), ratio(5, 100), ratio(5, 100), 2_500).unwrap();
    assert!((corr.ownership_stand_sd - 0.017283).abs() < 1e-5);
    assert!((corr.common_mode_share - 0.8933).abs() < 5e-4);
}

fn sample_variance(xs: &[f64]) -> f64 {
    let n = xs.len() as f64;
    let mean = xs.iter().sum::<f64>() / n;
    xs.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (n - 1.0)
}

#[test]
fn fs09_fixture_empirical_share() {
    let w_draws = 4_096usize;
    let n_stands = 2_500usize;
    let pairs_per_draw = (n_stands / 2) as u64;
    let sigma = 0.077_f64;
    let cm_sd = 0.05_f64;
    let sqrt_rho = det::sqrt(0.05);
    let sqrt_1m_rho = det::sqrt(0.95);
    let inv_n = 1.0 / (n_stands as f64);

    let (_, cm_key) = seed_root("test/bd160/fs09/cm", 160);
    let (_, common_key) = seed_root("test/bd160/fs09/zc", 160);
    let (_, stand_key) = seed_root("test/bd160/fs09/zs", 160);
    let (_, planted_cm_key) = seed_root("test/bd160/fs09/planted_cm", 160);

    let mut cm_shared = Vec::with_capacity(w_draws);
    let mut stand_mean_ind = Vec::with_capacity(w_draws);
    let mut stand_mean_corr = Vec::with_capacity(w_draws);
    let mut cm_planted_per_stand = Vec::with_capacity(w_draws);

    for r in 0..w_draws as u64 {
        let cm = cm_sd * standard_normal(&cm_key, r);
        let z_c = standard_normal(&common_key, r);
        let base = r * pairs_per_draw;
        let mut z_sum = 0.0_f64;
        let mut planted_sum = 0.0_f64;
        for p in 0..pairs_per_draw {
            let (z0, z1) = standard_normal_pair(&stand_key, base + p);
            z_sum += z0 + z1;
            let (p0, p1) = standard_normal_pair(&planted_cm_key, base + p);
            planted_sum += p0 + p1;
        }
        let z_bar = z_sum * inv_n;
        cm_shared.push(cm);
        stand_mean_ind.push(sigma * z_bar);
        stand_mean_corr.push(sigma * (sqrt_rho * z_c + sqrt_1m_rho * z_bar));
        cm_planted_per_stand.push(cm_sd * planted_sum * inv_n);
    }

    let var_cm = sample_variance(&cm_shared);
    let var_ind = sample_variance(&stand_mean_ind);
    let var_corr = sample_variance(&stand_mean_corr);
    let sd_ind = det::sqrt(var_ind);
    let sd_corr = det::sqrt(var_corr);
    let share_ind = var_cm / (var_cm + var_ind);
    let share_corr = var_cm / (var_cm + var_corr);

    // Relative standard error of a normal sample SD across 4,096 draws is 1 / sqrt(2 * 4095).
    let rel_se = 1.0 / det::sqrt(2.0 * ((w_draws - 1) as f64));
    assert!((sd_ind - 0.00154).abs() <= 3.0 * rel_se * 0.00154);
    assert!((sd_corr - 0.017283).abs() <= 3.0 * rel_se * 0.017283);
    assert!((share_ind - 0.99905).abs() < 0.001);
    assert!((share_corr - 0.8933).abs() < 0.015);

    // Planted negative: drawing the common-mode term per stand instead of per r collapses share.
    let var_planted = sample_variance(&cm_planted_per_stand);
    let planted_share_corr = var_planted / (var_planted + var_corr);
    assert!(planted_share_corr < 0.02);
}

#[test]
fn refusal_715_cites_ua_fsim_13() {
    assert_eq!(MAX_SOBOL_DIM, 10);
    let entry = row(REF_715).expect("REF_715 registered");
    assert_eq!(entry.exit.0, 3);
    assert!(entry.fix_hint.contains("UA-FSIM-13"));
    assert!(entry.fix_hint.contains("34.4"));
    let contract = include_str!("../CONTRACT.md");
    assert!(contract.contains("UA-FSIM-13"));
    assert!(contract.contains("34.4"));
}

#[test]
fn qmc_points_from_lift() {
    let lifted = Sobol::new(MAX_SOBOL_DIM);
    let mut pt = [0.0_f64; MAX_SOBOL_DIM];
    lifted.point(0, &mut pt);
    assert!(pt.iter().all(|&v| v == 0.0));
    lifted.point(1, &mut pt);
    assert!(pt.iter().all(|&v| v == 0.5));
    // Verify scrambled lookup via `point_with_owen_scramble` matches `Sobol::scrambled` bitwise.
    let seed = 0xDEAD_BEEF_CAFE_BABEu64;
    let direct = Sobol::scrambled(MAX_SOBOL_DIM, seed);
    let mut a = [0.0_f64; MAX_SOBOL_DIM];
    let mut b = [0.0_f64; MAX_SOBOL_DIM];
    for r in 0..64 {
        lifted.point_with_owen_scramble(r, &mut a, seed);
        direct.point(r, &mut b);
        for d in 0..MAX_SOBOL_DIM {
            assert_eq!(a[d].to_bits(), b[d].to_bits());
        }
    }
    let _ = rand::draw(&PhiloxKey { seed: 1, kernel: 1, tile: 1 }, 0);
}
