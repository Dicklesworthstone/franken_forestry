use fforest_core::canonical::{self, Canonical, Value};
use fforest_core::cas;
use fforest_core::data_contract::LicenceTier;
use fforest_core::ids::{Digest32, StudyId, Url};
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::snapshot::DocRef;
use fforest_core::units::{Interval, Ratio};
use fforest_verify::monitors::drift::{
    DiagnosticReason, DriftError, DriftLimits, DriftMonitor, DriftObservation,
    DriftRecord, DriftRegistration, DriftStep, DriftValidity, FixtureKey,
    MAX_AUDIT_BYTES, MAX_WORDS_PER_DRAW, RandomnessKind, RankAudit,
    RankProofAdmission, SelectionAdmission, draw_rank, fixture_key, material_blob,
    material_words, replay,
};
use fforest_verify::monitors::{MonitorKind, NullBasis, NullContract};
use std::cmp::Ordering;
use std::collections::BTreeMap;

fn r(n: i64, d: i64) -> Ratio { Ratio::new(n, d).unwrap() }
fn digest(n: u8) -> Digest32 { Digest32([n; 32]) }
fn settlement(ordinal: u32) -> Digest32 {
    Digest32::derive("FFOREST-DRIFT-TEST-SETTLEMENT", &ordinal.to_le_bytes())
}
fn registration(kind: RandomnessKind) -> DriftRegistration {
    DriftRegistration {
        study: StudyId(digest(10)),
        segment: digest(11),
        monitor: digest(12),
        epoch: 3,
        first_ordinal: 0,
        alpha: r(1, 100),
        allocation: digest(13),
        randomness: kind,
    }
}
fn contract(alpha: Ratio) -> NullContract {
    NullContract {
        monitor: MonitorKind::Drift,
        basis: NullBasis::RankExchangeability,
        order_and_scope: digest(1),
        filtration: digest(2),
        predictable_bets: digest(3),
        moment_or_exchangeability: digest(4),
        missingness: digest(5),
        randomization: digest(6),
        dependence: digest(7),
        validity_review: Some(DocRef::Stored {
            cas: digest(8),
            locator: Url::parse("https://example.invalid/synthetic-rank-review").unwrap(),
            licence: LicenceTier::T1PublicDomain,
        }),
        alpha: Some(alpha),
    }
}
// Synthetic review and explicit test words exercise admission plumbing only.
// They do not constitute a live entropy source or an analytical validity proof.
fn admission(reg: DriftRegistration, c: &NullContract, selection: SelectionAdmission) -> RankProofAdmission {
    RankProofAdmission::ReviewedExchangeability {
        registration: reg.binding(c).unwrap(),
        selection,
    }
}
fn configured(
    reg: DriftRegistration,
    selected: Option<SelectionAdmission>,
    limits: DriftLimits,
) -> DriftMonitor {
    let c = contract(reg.alpha);
    let proof = selected.map_or(RankProofAdmission::DiagnosticOnly, |s| admission(reg, &c, s));
    DriftMonitor::new(reg, c, proof, limits).unwrap()
}
fn diagnostic() -> DriftMonitor {
    configured(registration(RandomnessKind::IndependentEntropy), None, DriftLimits::default())
}
fn proof_backed() -> DriftMonitor {
    configured(
        registration(RandomnessKind::IndependentEntropy),
        Some(SelectionAdmission::StopAtMissingness),
        DriftLimits::default(),
    )
}
fn push(monitor: &mut DriftMonitor, value: f64, word: u64) -> DriftStep {
    let ordinal = monitor.next_ordinal().unwrap();
    monitor.advance(ordinal, settlement(ordinal), DriftObservation::Residual(value), &[word]).unwrap()
}
fn push_fixture(monitor: &mut DriftMonitor, value: f64) -> DriftStep {
    let ordinal = monitor.next_ordinal().unwrap();
    let reg = monitor.registration();
    let (_, lo, hi) = monitor.tie_range(value).unwrap();
    let key = fixture_key(reg.study, reg.segment, reg.epoch, ordinal).unwrap();
    let draw = draw_rank(lo, hi, &mut (0..).map(|i| key.word(i)), 64).unwrap();
    monitor.advance(
        ordinal, settlement(ordinal), DriftObservation::Residual(value), &draw.consumed,
    ).unwrap()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Q { n: u128, d: u128 }
fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 { (a, b) = (b, a % b); }
    a
}
impl Q {
    fn new(n: u128, d: u128) -> Self {
        let g = gcd(n, d);
        Self { n: n / g, d: d / g }
    }
    fn mul(self, other: Self) -> Self {
        let a = gcd(self.n, other.d);
        let b = gcd(other.n, self.d);
        Self::new((self.n / a) * (other.n / b), (self.d / b) * (other.d / a))
    }
    fn add(self, other: Self) -> Self {
        let g = gcd(self.d, other.d);
        Self::new(self.n * (other.d / g) + other.n * (self.d / g), (self.d / g) * other.d)
    }
    fn cmp_float(self, x: f64) -> Ordering {
        assert!(x.is_finite() && x >= 0.0);
        if x == 0.0 { return self.n.cmp(&0); }
        let bits = x.to_bits();
        let e = ((bits >> 52) & 2047) as i32 - 1023 - 52;
        let sig = (bits & ((1_u64 << 52) - 1)) | (1_u64 << 52);
        let mut left = self.n;
        let mut right = u128::from(sig) * self.d;
        if e >= 0 { right *= 1_u128 << e; } else { left *= 1_u128 << -e; }
        left.cmp(&right)
    }
}
fn enclosed(exact: Q, interval: Interval<f64>) {
    assert_ne!(exact.cmp_float(*interval.lo()), Ordering::Less, "{exact:?} below {interval:?}");
    assert_ne!(exact.cmp_float(*interval.hi()), Ordering::Greater, "{exact:?} above {interval:?}");
}
fn rational_arms(ranks: &[u32]) -> (Q, Q) {
    let mut up = Q::new(1, 1);
    let mut down = up;
    for (i, &rank) in ranks.iter().enumerate() {
        let n = i as u128 + 1;
        let rank = u128::from(rank);
        up = up.mul(Q::new(n + 2 * rank - 1, 2 * n));
        down = down.mul(Q::new(3 * n - 2 * rank + 1, 2 * n));
    }
    (up, down)
}

#[test]
fn tie_ranges_include_every_predecessor_and_signed_zero() {
    let mut m = diagnostic();
    let cases = [
        (0.0, (1, 1, 1)), (-0.0, (2, 1, 2)), (2.0, (3, 3, 3)),
        (1.0, (4, 3, 3)), (1.0, (5, 3, 4)), (-1.0, (6, 1, 1)),
    ];
    for (x, expected) in cases {
        assert_eq!(m.tie_range(x).unwrap(), expected);
        let step = push(&mut m, x, 0);
        let rank = step.rank.unwrap();
        assert_eq!((rank.n, rank.lo, rank.hi), expected);
        let audit = step.record.audit.unwrap();
        assert_eq!((audit.n, audit.lo, audit.hi, audit.rank), (rank.n, rank.lo, rank.hi, rank.rank));
        assert_eq!(audit.random_material, cas::root(step.record.material.as_ref().unwrap()).unwrap());
    }
    assert_eq!(m.residuals()[0].to_bits(), 0);
    assert_eq!(m.residuals()[1].to_bits(), 0);
}

#[test]
fn rejection_sampling_preserves_rejected_words_and_singleton_draws() {
    let mut words = [u64::MAX, 4, 999].into_iter();
    let draw = draw_rank(7, 9, &mut words, 8).unwrap();
    assert_eq!(draw.rank, 8);
    assert_eq!(draw.consumed, [u64::MAX, 4]);
    assert_eq!(words.next(), Some(999));
    let single = draw_rank(7, 7, &mut [u64::MAX].into_iter(), 1).unwrap();
    assert_eq!(single.rank, 7);
    assert_eq!(single.consumed, [u64::MAX]);
    assert_eq!(draw_rank(1, 2, &mut [u64::MAX].into_iter(), 1).unwrap().rank, 2);
    let seven = draw_rank(1, 7, &mut [u64::MAX - 1, u64::MAX, 5].into_iter(), 3).unwrap();
    assert_eq!(seven.consumed.len(), 3);
    assert_eq!(seven.rank, 6);
    assert_eq!(draw_rank(1, 3, &mut [u64::MAX].into_iter(), 8), Err(DriftError::EntropyExhausted));
    assert!(matches!(
        draw_rank(1, 3, &mut [u64::MAX, 0].into_iter(), 1),
        Err(DriftError::ResourceLimit(_))
    ));
    for (lo, hi) in [(0, 1), (2, 1)] {
        assert!(draw_rank(lo, hi, &mut [0].into_iter(), 1).is_err());
    }
}

#[test]
fn material_blob_is_little_endian_bounded_and_cas_addressed() {
    let blob = material_blob(&[1, u64::MAX]).unwrap();
    assert_eq!(blob, [vec![1, 0, 0, 0, 0, 0, 0, 0], vec![255; 8]].concat());
    assert_eq!(material_words(&blob).unwrap(), [1, u64::MAX]);
    assert!(material_words(&blob[..15]).is_err());
    assert!(material_blob(&vec![0; MAX_WORDS_PER_DRAW + 1]).is_err());
    assert!(material_words(&vec![0; MAX_WORDS_PER_DRAW * 8 + 1]).is_err());
    assert_ne!(cas::root(&blob).unwrap(), Digest32::derive("FMT-RANKAUDIT-1", &blob));
}

#[test]
fn rank_audit_p8_known_bytes_and_strict_decode() {
    let audit = RankAudit {
        settlement: digest(1), monitor: digest(0xab), epoch: 3, ordinal: 4, n: 5,
        lo: 2, hi: 4, rank: 3, random_material: digest(7),
    };
    let expected = format!(
        "{{\"epoch\":3,\"hi\":4,\"lo\":2,\"monitor\":\"{}\",\"n\":5,\"ordinal\":4,\"random_material\":\"{}\",\"rank\":3,\"settlement\":\"{}\",\"version\":1}}",
        "ab".repeat(32), "07".repeat(32), "01".repeat(32),
    );
    assert_eq!(audit.p8_bytes().unwrap(), expected.as_bytes());
    assert_eq!(RankAudit::from_p8(expected.as_bytes()).unwrap(), audit);
    assert_eq!(audit.digest().unwrap(), Digest32::derive("FMT-RANKAUDIT-1", expected.as_bytes()));
    for bad in [
        expected.replace("\"version\":1", "\"version\":2"),
        expected.replace("\"rank\":3", "\"rank\":5"),
        expected.replace("\"lo\":2", "\"lo\":0"),
        expected.replace("\"n\":5", "\"n\":0"),
        expected.replace("\"epoch\":3,", ""),
        expected.replace("\"epoch\":3", "\"epoch\":3,\"extra\":0"),
        expected.replace("\"epoch\":3", "\"epoch\":3,\"epoch\":3"),
        expected.replace(&"ab".repeat(32), &"AB".repeat(32)),
        format!(" {expected}"),
    ] {
        assert_eq!(RankAudit::from_p8(bad.as_bytes()).unwrap_err().code(), 218);
    }
    assert_eq!(RankAudit::from_p8(&vec![b' '; MAX_AUDIT_BYTES + 1]).unwrap_err().code(), 218);
    let mut bad = audit;
    bad.rank = 6;
    assert_eq!(bad.p8_bytes().unwrap_err().code(), 218);
}

#[test]
fn fixture_layout_binds_full_key_and_counter() {
    let reg = registration(RandomnessKind::PhiloxFixture);
    let key = fixture_key(reg.study, reg.segment, reg.epoch, 9).unwrap();
    let bytes = canonical::encode(&Value::Array(vec![
        reg.study.to_value(), reg.segment.to_value(), reg.epoch.to_value(),
        9_u32.to_value(), Value::str("drift-rank"),
    ])).unwrap();
    let hash = Digest32::derive("FFOREST-PHILOX-1/fixture", &bytes);
    assert_eq!(key.seed.to_le_bytes(), hash.0[..8]);
    assert_eq!(key.tile.to_le_bytes(), hash.0[8..12]);
    assert_eq!(key.kernel, 0);
    for index in [0_u64, 1, 1_u64 << 32, u64::MAX] {
        let out = philox4x32_10(
            [index as u32, (index >> 32) as u32, key.tile, 0],
            [key.seed as u32, (key.seed >> 32) as u32],
        );
        assert_eq!(key.word(index), u64::from(out[0]) | (u64::from(out[1]) << 32));
    }
    assert_eq!(FixtureKey { seed: 0, tile: 0, kernel: 0 }.word(0), 0xe169_c58d_6627_e8d5);
    for other in [
        fixture_key(StudyId(digest(99)), reg.segment, reg.epoch, 9).unwrap(),
        fixture_key(reg.study, digest(99), reg.epoch, 9).unwrap(),
        fixture_key(reg.study, reg.segment, reg.epoch + 1, 9).unwrap(),
        fixture_key(reg.study, reg.segment, reg.epoch, 10).unwrap(),
    ] {
        assert_ne!(key, other);
    }
}

fn permutations(items: &mut [u8], at: usize, visitor: &mut impl FnMut(&[u8])) {
    if at == items.len() { visitor(items); return; }
    for i in at..items.len() {
        items.swap(at, i);
        permutations(items, at + 1, visitor);
        items.swap(at, i);
    }
}
fn rank_choices(
    monitor: &DriftMonitor,
    values: &[f64],
    ranks: &mut Vec<u32>,
    probability: Q,
    out: &mut BTreeMap<Vec<u32>, Q>,
) {
    let at = ranks.len();
    if at == values.len() {
        out.entry(ranks.clone()).and_modify(|p| *p = p.add(probability)).or_insert(probability);
        return;
    }
    let (_, lo, hi) = monitor.tie_range(values[at]).unwrap();
    let weight = probability.mul(Q::new(1, u128::from(hi - lo + 1)));
    for rank in lo..=hi {
        let mut branch = monitor.clone();
        let step = push(&mut branch, values[at], u64::from(rank - lo));
        assert_eq!(step.rank.unwrap().rank, rank);
        ranks.push(rank);
        rank_choices(&branch, values, ranks, weight, out);
        ranks.pop();
    }
}

#[test]
fn exhaust_tied_permutations_exact_rank_law_and_unit_expected_wealth() {
    for values in [vec![0.0, 0.0, 1.0, 2.0], vec![0.0, 0.0, 0.0, 1.0, 1.0]] {
        let factorial: u128 = (1..=values.len() as u128).product();
        let mut labels: Vec<u8> = (0..values.len() as u8).collect();
        let mut probabilities = BTreeMap::new();
        permutations(&mut labels, 0, &mut |order| {
            let arrival: Vec<f64> = order.iter().map(|&i| values[i as usize]).collect();
            rank_choices(
                &diagnostic(), &arrival, &mut Vec::new(), Q::new(1, factorial), &mut probabilities,
            );
        });
        assert_eq!(probabilities.len(), factorial as usize);
        let mut expected_up = Q::new(0, 1);
        let mut expected_down = Q::new(0, 1);
        for (ranks, probability) in probabilities {
            assert_eq!(probability, Q::new(1, factorial));
            let (up, down) = rational_arms(&ranks);
            expected_up = expected_up.add(probability.mul(up));
            expected_down = expected_down.add(probability.mul(down));
        }
        assert_eq!(expected_up, Q::new(1, 1));
        assert_eq!(expected_down, Q::new(1, 1));
    }
}

#[test]
fn outward_rounding_encloses_exact_rational_paths() {
    for stream in 0..200_u32 {
        let mut reg = registration(RandomnessKind::PhiloxFixture);
        reg.study = StudyId(Digest32::derive("FFOREST-DRIFT-ENCLOSURE-FIXTURE", &stream.to_le_bytes()));
        let mut m = configured(reg, None, DriftLimits::default());
        let values = FixtureKey { seed: u64::from(stream) + 650, tile: 17, kernel: 1 };
        let mut ranks = Vec::new();
        for ordinal in 0..12 {
            let value = (values.word(ordinal) % 5) as f64;
            let step = push_fixture(&mut m, value);
            ranks.push(step.rank.unwrap().rank);
            let (up, down) = rational_arms(&ranks);
            enclosed(up, step.up);
            enclosed(down, step.down);
            enclosed(up.add(down).mul(Q::new(1, 2)), step.mean);
            let n = ranks.len() as u128;
            enclosed(Q::new(2 * u128::from(*ranks.last().unwrap()) - 1, 2 * n), step.rank.unwrap().u);
        }
    }
}

#[test]
fn increasing_and_decreasing_paths_have_known_wealth_and_cross_at_seventeen() {
    for direction in [1.0, -1.0] {
        let mut m = proof_backed();
        for n in 1..=17 {
            let step = push(&mut m, direction * f64::from(n), 0);
            if n == 8 {
                let (up, down) = if direction > 0.0 {
                    (Q::new(21505, 2304), Q::new(9, 256))
                } else {
                    (Q::new(9, 256), Q::new(21505, 2304))
                };
                enclosed(up, step.up);
                enclosed(down, step.down);
                enclosed(Q::new(10793, 2304), step.mean);
            }
            if n == 16 { enclosed(Q::new(9133418147, 95551488), step.mean); }
            if n < 17 { assert_eq!(step.first_crossing, None); }
        }
        assert_eq!(m.first_crossing(), Some(16));
        assert_eq!(m.first_proof_backed_crossing(), Some(16));
        enclosed(Q::new(13431485611, 95551488), m.mean());
    }
}

#[test]
fn only_lower_wealth_and_upper_threshold_can_cross() {
    let mut reg = registration(RandomnessKind::IndependentEntropy);
    reg.alpha = r(12, 13); // At n=3, exact mean is 13/12; enclosure straddles it.
    let mut m = configured(reg, None, DriftLimits::default());
    for n in 1..=3 { push(&mut m, f64::from(n), 0); }
    assert!(*m.mean().hi() >= m.threshold());
    assert!(*m.mean().lo() < m.threshold());
    assert!(!m.crossed());
    push(&mut m, 4.0, 0);
    assert!(m.crossed());
    let mut tiny = reg;
    tiny.alpha = Ratio::from_parts(1, u64::MAX).unwrap();
    assert_eq!(configured(tiny, None, DriftLimits::default()).threshold(), 2_f64.powi(64));
    let mut near_one = reg;
    near_one.alpha = Ratio::from_parts(i64::MAX - 1, i64::MAX as u64).unwrap();
    assert_eq!(configured(near_one, None, DriftLimits::default()).threshold(), 1.0_f64.next_up());
    assert_eq!(diagnostic().threshold(), 100.0);
}

#[test]
fn replay_is_identical_and_altered_evidence_refuses_219() {
    let reg = registration(RandomnessKind::IndependentEntropy);
    let c = contract(reg.alpha);
    let proof = admission(reg, &c, SelectionAdmission::StopAtMissingness);
    let mut m = DriftMonitor::new(reg, c.clone(), proof, DriftLimits::default()).unwrap();
    let mut original = Vec::new();
    for (ordinal, value) in [0.0, 0.0, 2.0, 1.0, 1.0, 5.0, 0.0].into_iter().enumerate() {
        original.push(push(&mut m, value, ordinal as u64));
    }
    let records: Vec<_> = original.iter().map(|s| s.record.clone()).collect();
    let again = replay(reg, c.clone(), proof, DriftLimits::default(), &records).unwrap();
    assert_eq!(again.steps, original);
    assert_eq!(again.monitor.residuals(), m.residuals());
    assert_eq!(again.monitor.first_crossing(), m.first_crossing());
    let mut variants = Vec::new();
    let mut bad = records.clone();
    bad[0].material.as_mut().unwrap()[0] ^= 1; // Singleton: same rank, changed bytes.
    variants.push(bad);
    let mut bad = records.clone();
    bad[1].audit.as_mut().unwrap().lo = 2;
    variants.push(bad);
    let mut bad = records.clone();
    bad[1].audit.as_mut().unwrap().rank = 1;
    variants.push(bad);
    let mut bad = records.clone();
    bad[1].audit.as_mut().unwrap().settlement = digest(99);
    variants.push(bad);
    let mut bad = records.clone();
    bad[1].settlement = digest(99);
    variants.push(bad);
    let mut bad = records.clone();
    bad[1].audit.as_mut().unwrap().random_material = digest(99);
    variants.push(bad);
    let mut bad = records.clone();
    bad[1].registration = digest(99);
    variants.push(bad);
    let mut bad = records.clone();
    bad[1].ordinal += 1;
    variants.push(bad);
    for bad in variants {
        let error = replay(reg, c.clone(), proof, DriftLimits::default(), &bad).unwrap_err();
        assert_eq!(error.code(), Some(219));
        assert!(error.to_refusal("test.drift.replay").unwrap().is_some());
    }
}

#[test]
fn keyed_fixture_replay_refuses_even_rehashed_substitute_words() {
    let reg = registration(RandomnessKind::PhiloxFixture);
    let c = contract(reg.alpha);
    let mut m = configured(reg, None, DriftLimits::default());
    let step = push_fixture(&mut m, 0.0);
    let mut forged = step.record;
    forged.material.as_mut().unwrap()[0] ^= 1;
    forged.audit.as_mut().unwrap().random_material = cas::root(forged.material.as_ref().unwrap()).unwrap();
    let error = replay(
        reg, c, RankProofAdmission::DiagnosticOnly, DriftLimits::default(), &[forged],
    ).unwrap_err();
    assert_eq!(error.code(), Some(219));
}

#[test]
fn immediate_retry_is_identical_and_cannot_substitute_a_draw() {
    let mut m = proof_backed();
    let first = push(&mut m, 0.0, 7);
    assert_eq!(
        m.advance(0, settlement(0), DriftObservation::Residual(-0.0), &[7]).unwrap(),
        first
    );
    assert_eq!(m.replay_record(&first.record).unwrap(), first);
    let before = (m.next_ordinal(), m.residuals().len(), m.up(), m.down());
    for (s, observation, words) in [
        (settlement(0), DriftObservation::Residual(0.0), vec![8]),
        (digest(99), DriftObservation::Residual(0.0), vec![7]),
        (settlement(0), DriftObservation::Residual(1.0), vec![7]),
    ] {
        assert_eq!(m.advance(0, s, observation, &words).unwrap_err().code(), Some(219));
    }
    assert_eq!((m.next_ordinal(), m.residuals().len(), m.up(), m.down()), before);
    let reg = m.registration();
    let c = m.contract().clone();
    let proof = admission(reg, &c, SelectionAdmission::StopAtMissingness);
    assert_eq!(
        replay(reg, c, proof, DriftLimits::default(), &[first.record.clone(), first.record]).unwrap_err().code(),
        Some(219),
    );
}

#[test]
fn unavailable_audit_or_material_permanently_downgrades_future_crossings() {
    for remove_audit in [false, true] {
        let reg = registration(RandomnessKind::IndependentEntropy);
        let c = contract(reg.alpha);
        let proof = admission(reg, &c, SelectionAdmission::StopAtMissingness);
        let mut m = proof_backed();
        let mut records: Vec<_> = (0..32).map(|i| push(&mut m, f64::from(i), 0).record).collect();
        if remove_audit { records[1].audit = None; } else { records[1].material = None; }
        let path = replay(reg, c, proof, DriftLimits::default(), &records).unwrap();
        assert!(path.monitor.crossed());
        assert_eq!(path.monitor.first_proof_backed_crossing(), None);
        assert!(matches!(path.monitor.validity(), DriftValidity::Diagnostic(_)));
        assert_eq!(path.monitor.proof_backed_crossing_for(reg.segment, reg.epoch), None);
    }
}

#[test]
fn missing_void_and_redacted_preserve_ordinals_and_require_selection_admission() {
    for missing in [DriftObservation::Missing, DriftObservation::Void, DriftObservation::Redacted] {
        for selection in [
            SelectionAdmission::StopAtMissingness,
            SelectionAdmission::Reviewed { missingness: digest(5) },
        ] {
            let reg = registration(RandomnessKind::IndependentEntropy);
            let mut m = configured(reg, Some(selection), DriftLimits::default());
            push(&mut m, 0.0, 0);
            let before = (m.up(), m.down());
            let absent = m.advance(1, settlement(1), missing, &[]).unwrap();
            assert_eq!(absent.rank, None);
            assert_eq!((m.up(), m.down()), before);
            assert_eq!(m.residuals().len(), 1);
            let next = push(&mut m, 1.0, 0);
            assert_eq!(next.record.ordinal, 2);
            assert_eq!(next.rank.unwrap().n, 2);
            assert_eq!(m.next_ordinal(), Some(3));
            match selection {
                SelectionAdmission::StopAtMissingness => assert_eq!(
                    m.validity(), DriftValidity::Diagnostic(DiagnosticReason::Missingness)
                ),
                _ => assert_eq!(m.validity(), DriftValidity::ProofBacked),
            }
            assert!(m.advance(4, settlement(4), DriftObservation::Missing, &[]).is_err());
        }
    }
}

#[test]
fn later_missingness_preserves_an_already_valid_historical_prefix_alarm() {
    let mut m = proof_backed();
    for i in 0..17 { push(&mut m, f64::from(i), 0); }
    let reg = m.registration();
    let crossing = m.proof_backed_crossing_for(reg.segment, reg.epoch).unwrap();
    assert_eq!(crossing.ordinal, 16);
    m.advance(17, settlement(17), DriftObservation::Missing, &[]).unwrap();
    assert!(matches!(m.validity(), DriftValidity::Diagnostic(_)));
    assert_eq!(m.proof_backed_crossing_for(reg.segment, reg.epoch), Some(crossing));
    assert_eq!(m.proof_backed_crossing_for(digest(99), reg.epoch), None);
    assert_eq!(m.proof_backed_crossing_for(reg.segment, reg.epoch + 1), None);
}

#[test]
fn proof_admission_binds_registration_contract_review_selection_and_source() {
    let reg = registration(RandomnessKind::IndependentEntropy);
    let c = contract(reg.alpha);
    let proof = admission(reg, &c, SelectionAdmission::StopAtMissingness);
    let mut changed = c.clone();
    changed.validity_review = None;
    let absent_review = admission(reg, &changed, SelectionAdmission::StopAtMissingness);
    assert!(matches!(
        DriftMonitor::new(reg, changed, absent_review, DriftLimits::default()),
        Err(DriftError::MissingReview)
    ));
    let mut changed = c.clone();
    changed.dependence = digest(99);
    assert!(matches!(
        DriftMonitor::new(reg, changed, proof, DriftLimits::default()),
        Err(DriftError::AdmissionMismatch)
    ));
    let mut changed_reg = reg;
    changed_reg.epoch += 1;
    assert!(matches!(
        DriftMonitor::new(changed_reg, c.clone(), proof, DriftLimits::default()),
        Err(DriftError::AdmissionMismatch)
    ));
    let bad_selection = admission(reg, &c, SelectionAdmission::Reviewed { missingness: digest(99) });
    assert!(matches!(
        DriftMonitor::new(reg, c.clone(), bad_selection, DriftLimits::default()),
        Err(DriftError::AdmissionMismatch)
    ));
    let mut changed = c.clone();
    changed.basis = NullBasis::ConditionalMoments;
    assert!(matches!(
        DriftMonitor::new(reg, changed, RankProofAdmission::DiagnosticOnly, DriftLimits::default()),
        Err(DriftError::UnsupportedBasis)
    ));
    let mut fixture_reg = reg;
    fixture_reg.randomness = RandomnessKind::PhiloxFixture;
    let fixture_proof = admission(fixture_reg, &c, SelectionAdmission::StopAtMissingness);
    let mut fixture = DriftMonitor::new(fixture_reg, c.clone(), fixture_proof, DriftLimits::default()).unwrap();
    for i in 0..20 { push_fixture(&mut fixture, f64::from(i)); }
    assert!(fixture.crossed());
    assert_eq!(fixture.validity(), DriftValidity::Diagnostic(DiagnosticReason::FixtureRandomness));
    assert_eq!(fixture.first_proof_backed_crossing(), None);
    let mut diagnostic_contract = c;
    diagnostic_contract.basis = NullBasis::Diagnostic;
    diagnostic_contract.alpha = None;
    let diag = DriftMonitor::new(reg, diagnostic_contract, RankProofAdmission::DiagnosticOnly, DriftLimits::default()).unwrap();
    assert_eq!(diag.validity(), DriftValidity::Diagnostic(DiagnosticReason::DiagnosticContract));
}

#[test]
fn rearm_requires_new_registration_and_never_carries_residuals_or_alarms() {
    let mut old = proof_backed();
    for i in 0..20 { push(&mut old, f64::from(i), 0); }
    let old_step = push(&mut old, 20.0, 0);
    let mut reg = old.registration();
    reg.epoch += 1;
    reg.monitor = digest(31);
    reg.allocation = digest(32);
    let mut fresh = configured(reg, Some(SelectionAdmission::StopAtMissingness), DriftLimits::default());
    assert_eq!(fresh.residuals(), []);
    assert_eq!((*fresh.up().lo(), *fresh.up().hi()), (1.0, 1.0));
    assert_eq!(fresh.first_crossing(), None);
    assert_ne!(fresh.binding(), old.binding());
    assert_eq!(fresh.replay_record(&old_step.record).unwrap_err().code(), Some(219));
    assert_eq!(push(&mut fresh, 0.0, 0).rank.unwrap().n, 1);
}

#[test]
fn invalid_values_and_ordinal_exhaustion_are_atomic() {
    let mut m = proof_backed();
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(m.advance(0, settlement(0), DriftObservation::Residual(bad), &[0]).is_err());
        assert!(m.residuals().is_empty());
        assert_eq!(m.next_ordinal(), Some(0));
    }
    assert!(m.advance(0, settlement(0), DriftObservation::Missing, &[0]).is_err());
    assert!(m.advance(0, settlement(0), DriftObservation::Residual(0.0), &[]).is_err());
    assert!(m.advance(0, settlement(0), DriftObservation::Residual(0.0), &[0, 1]).is_err());
    assert_eq!(m.next_ordinal(), Some(0));
    let mut reg = registration(RandomnessKind::IndependentEntropy);
    reg.first_ordinal = u32::MAX;
    let mut end = configured(reg, None, DriftLimits::default());
    push(&mut end, 0.0, 0);
    assert_eq!(end.next_ordinal(), None);
    assert!(end.advance(0, settlement(0), DriftObservation::Missing, &[]).is_err());
}

#[test]
fn resource_limits_cover_observations_updates_both_comparisons_and_material() {
    let base = DriftLimits::default();
    for limits in [
        DriftLimits { observations: 1, ..base },
        DriftLimits { updates: 1, ..base },
        DriftLimits { rank_comparisons: 1, ..base }, // second fold needs < and <=.
        DriftLimits { material_words: 1, ..base },
    ] {
        let mut m = configured(registration(RandomnessKind::IndependentEntropy), None, limits);
        push(&mut m, 0.0, 0);
        let before = (m.next_ordinal(), m.up(), m.down(), m.residuals().to_vec());
        assert!(matches!(
            m.advance(1, settlement(1), DriftObservation::Residual(1.0), &[0]),
            Err(DriftError::ResourceLimit(_))
        ));
        assert_eq!((m.next_ordinal(), m.up(), m.down(), m.residuals().to_vec()), before);
    }
    let limits = DriftLimits { rank_comparisons: 2, ..base };
    let mut m = configured(registration(RandomnessKind::IndependentEntropy), None, limits);
    push(&mut m, 0.0, 0);
    push(&mut m, 1.0, 0); // exactly two comparisons, not a duplicate prepare scan.
    assert_eq!(m.residuals().len(), 2);
    let mut missing = configured(
        registration(RandomnessKind::IndependentEntropy), None, DriftLimits { updates: 1, ..base },
    );
    missing.advance(0, settlement(0), DriftObservation::Void, &[]).unwrap();
    assert!(matches!(
        missing.advance(1, settlement(1), DriftObservation::Missing, &[]),
        Err(DriftError::ResourceLimit(_))
    ));
    assert!(DriftMonitor::new(
        registration(RandomnessKind::IndependentEntropy), contract(r(1,100)),
        RankProofAdmission::DiagnosticOnly, DriftLimits { words_per_draw: 0, ..base },
    ).is_err());
}

#[test]
fn overflow_and_underflow_keep_conservative_non_nan_bounds() {
    let mut m = diagnostic();
    for i in 0..2_000 { push(&mut m, f64::from(i), 0); }
    assert!(m.up().lo().is_finite());
    assert_eq!(*m.up().hi(), f64::INFINITY);
    assert_eq!(*m.down().lo(), 0.0);
    assert!(*m.down().hi() > 0.0);
    assert!(!m.mean().lo().is_nan() && !m.mean().hi().is_nan());
    assert!(*m.mean().lo() >= m.threshold());
}

fn legacy_wealth(value: f64, count: u32) -> f64 {
    let target: f64 = 0.6;
    let (mut wealth, mut total, mut squares) = (1.0, 0.0, 0.0);
    for n in 1..=count {
        let mean = (total + target) / f64::from(n);
        let variance = ((squares + target * target) / f64::from(n) - mean * mean).max(1e-4);
        let bet = ((mean - target) / variance).clamp(0.0, 0.5 / target.max(1.0 - target));
        wealth *= 1.0 + bet * (value - target);
        total += value;
        squares += value * value;
    }
    wealth
}
#[test]
fn old_stationary_false_alarm_is_reproduced_without_calling_lifted_drift() {
    for u in [0.5 / 101.0, 1.0 - 0.5 / 101.0] {
        for n in 1..=20 {
            let mean = (legacy_wealth(u, n) + legacy_wealth(1.0 - u, n)) * 0.5;
            if n < 20 { assert!(mean < 100.0); }
            else {
                assert!(mean >= 100.0);
                assert!((mean - 111.98989219670906).abs() < 1e-9);
            }
        }
    }
}

#[test]
fn repaired_constant_streams_use_full_tie_ranges_and_do_not_alarm() {
    for value in [0.0, 100.0, -1.0] {
        let mut m = configured(registration(RandomnessKind::PhiloxFixture), None, DriftLimits::default());
        for n in 1..=64 {
            let step = push_fixture(&mut m, value);
            let rank = step.rank.unwrap();
            assert_eq!((rank.n, rank.lo, rank.hi), (n, 1, n));
        }
        assert!(!m.crossed());
    }
}

#[test]
fn whole_stream_null_rates_for_zero_binary_rounded_count_and_mixed() {
    let mut alarms = [0_u32; 5];
    for family in 0..5_u32 {
        for stream in 0..400_u32 {
            let mut reg = registration(RandomnessKind::PhiloxFixture);
            let key_bytes = [family.to_le_bytes(), stream.to_le_bytes()].concat();
            reg.study = StudyId(Digest32::derive("FFOREST-DRIFT-NULL-FIXTURE", &key_bytes));
            let values = FixtureKey { seed: 650 + u64::from(stream), tile: family, kernel: 1 };
            let mut m = configured(reg, None, DriftLimits::default());
            for ordinal in 0..64_u64 {
                let word = values.word(ordinal * 16);
                let uniform = |word: u64| (word >> 11) as f64 / (1_u64 << 53) as f64;
                let value = match family {
                    0 => 0.0,
                    1 => (word & 1) as f64,
                    2 => {
                        // Rounded sum of independent uniforms: a tied stationary
                        // fixture, not a claim of exact Gaussian generation.
                        let sum: f64 = (0..12).map(|j| uniform(values.word(ordinal * 16 + j))).sum();
                        ((sum - 6.0) * 10.0).round() / 10.0
                    }
                    3 => (word % 5) as f64,
                    _ => if word & 1 == 0 { 0.0 } else { uniform(word) },
                };
                push_fixture(&mut m, value);
            }
            alarms[family as usize] += u32::from(m.crossed());
            assert_eq!(m.first_proof_backed_crossing(), None);
        }
    }
    println!("drift null alarms at 400 x 64, alpha=1/100: {alarms:?}");
    assert!(alarms.iter().all(|&n| n <= 10), "{alarms:?}");
}
