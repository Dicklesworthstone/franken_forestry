//! Philox-seeded 4 x 100,000-case property tests for BD-047 (`fforest_claim::absence::props`).
//!
//! B3 test seed: `BLAKE3 derive_key("WP01-TEST/absence")` first 8 bytes, kernel 0, tile 0.

use super::*;
use fforest_core::ids::Digest32;
use fforest_core::lift::philox::philox4x32_10;
use fforest_core::time::{Days, ForestTime, TimeInterval};
use fforest_core::units::{DecayLaw, Ratio};

struct PhiloxRng {
    key: [u32; 2],
    counter: u64,
    buf: [u32; 4],
    idx: usize,
}

impl PhiloxRng {
    fn new(stream_offset: u64) -> Self {
        let d = Digest32::derive("WP01-TEST/absence", b"");
        let k0 = u32::from_le_bytes([d.0[0], d.0[1], d.0[2], d.0[3]]);
        let k1 = u32::from_le_bytes([d.0[4], d.0[5], d.0[6], d.0[7]]);
        Self {
            key: [k0, k1],
            counter: stream_offset,
            buf: [0; 4],
            idx: 4,
        }
    }

    fn next_u32(&mut self) -> u32 {
        if self.idx >= 4 {
            let lo = self.counter as u32;
            let hi = (self.counter >> 32) as u32;
            self.counter += 1;
            self.buf = philox4x32_10([lo, hi, 0, 0], self.key);
            self.idx = 0;
        }
        let v = self.buf[self.idx];
        self.idx += 1;
        v
    }

    fn unit_ratio(&mut self, max_den: u64) -> Ratio {
        let den = (u64::from(self.next_u32()) % max_den) + 1;
        let num = u64::from(self.next_u32()) % (den + 1);
        Ratio::from_parts(num as i64, den).unwrap()
    }

    fn open_unit_ratio(&mut self, max_den: u64) -> Ratio {
        // Strictly in (0, 1): den in [2, max_den], num in [1, den - 1].
        let den = (u64::from(self.next_u32()) % (max_den - 1)) + 2;
        let num = (u64::from(self.next_u32()) % (den - 1)) + 1;
        Ratio::from_parts(num as i64, den).unwrap()
    }

    fn half_open_ratio(&mut self, max_den: u64) -> Ratio {
        // In [0, 1): den in [1, max_den], num in [0, den - 1].
        let den = (u64::from(self.next_u32()) % max_den) + 1;
        let num = u64::from(self.next_u32()) % den;
        Ratio::from_parts(num as i64, den).unwrap()
    }
}

#[test]
fn posterior_monotone_and_bounded() {
    let mut rng = PhiloxRng::new(0);
    for _ in 0..100_000 {
        let prior = rng.open_unit_ratio(1_000);
        let q1 = rng.unit_ratio(1_000);
        let q2 = rng.unit_ratio(1_000);
        let f = rng.half_open_ratio(1_000);
        let (q_lo, q_hi) = if q1 <= q2 { (q1, q2) } else { (q2, q1) };

        if q_lo > Ratio::ZERO {
            let m_lo = ObservationModel::new(q_lo, f, None).unwrap();
            let p_lo = posterior_after_negative(prior, &m_lo).unwrap();
            assert!((Ratio::ZERO..=Ratio::ONE).contains(&p_lo));
            if f <= q_lo {
                assert!(p_lo <= prior, "p_lo={p_lo} > prior={prior}");
            }
            if q_hi > Ratio::ZERO {
                let m_hi = ObservationModel::new(q_hi, f, None).unwrap();
                let p_hi = posterior_after_negative(prior, &m_hi).unwrap();
                assert!((Ratio::ZERO..=Ratio::ONE).contains(&p_hi));
                assert!(p_hi <= p_lo, "non-monotone: q_lo={q_lo} p_lo={p_lo} q_hi={q_hi} p_hi={p_hi}");
            }
        } else {
            let m_zero = ObservationModel::new(Ratio::ZERO, f, None).unwrap();
            assert_eq!(
                posterior_after_negative(prior, &m_zero),
                Err(AbsenceError::UninformativeSensitivity)
            );
        }
    }
}

#[test]
fn transition_maps_unit_interval() {
    let mut rng = PhiloxRng::new(1_000_000);
    for _ in 0..100_000 {
        let p = rng.unit_ratio(1_000);
        let eps = rng.unit_ratio(1_000);
        let gam = rng.unit_ratio(1_000);
        let next = propagate(p, eps, gam).unwrap();
        assert!((Ratio::ZERO..=Ratio::ONE).contains(&next));
        let one_minus_eps = Ratio::ONE.checked_sub(eps).unwrap();
        let (lo, hi) = if gam <= one_minus_eps {
            (gam, one_minus_eps)
        } else {
            (one_minus_eps, gam)
        };
        assert!(
            next >= lo && next <= hi,
            "next={next} outside [{lo}, {hi}] for p={p}, eps={eps}, gam={gam}"
        );
    }
}

#[test]
fn belief_independent_of_clearance() {
    let mut rng = PhiloxRng::new(2_000_000);
    for _ in 0..100_000 {
        let prior = rng.open_unit_ratio(1_000);
        let q = rng.open_unit_ratio(1_000);
        let f = rng.half_open_ratio(1_000);
        let model = ObservationModel::new(q, f, None).unwrap();
        let q_min_a = rng.unit_ratio(100);
        let q_min_b = rng.unit_ratio(100);
        let cov_a = rng.unit_ratio(100);
        let cov_b = rng.unit_ratio(100);
        let pol_a = ClearancePolicy::new(q_min_a, cov_a, DecayLaw::StepAfterSeasons(1)).unwrap();
        let pol_b = ClearancePolicy::new(q_min_b, cov_b, DecayLaw::LinearToZero(Days(30))).unwrap();
        let facts = ClearanceFacts {
            observed: TimeInterval::new(ForestTime::from_micros(10), ForestTime::from_micros(20))
                .unwrap(),
            clearance_expires: ForestTime::from_micros(100),
            extent_and_season_match: true,
            observation: SurveyObservation::NoDetection,
            coverage: Coverage::new(80, 100).unwrap(),
        };
        let _ = clearance(&facts, &model, &pol_a, ForestTime::from_micros(50));
        let p_a = posterior_after_negative(prior, &model).unwrap();
        let _ = clearance(&facts, &model, &pol_b, ForestTime::from_micros(150));
        let p_b = posterior_after_negative(prior, &model).unwrap();
        assert_eq!(p_a, p_b);
    }
}

#[test]
fn a0_a1_never_absent() {
    let mut rng = PhiloxRng::new(3_000_000);
    let policy =
        ClearancePolicy::with_default_q_min(Ratio::new(4, 5).unwrap(), DecayLaw::StepAfterSeasons(1))
            .unwrap();
    for _ in 0..100_000 {
        let bits = rng.next_u32();
        let in_extent = (bits & 1) != 0;
        let in_season = (bits & 2) != 0;
        let effort_recorded = (bits & 4) != 0;
        let q_mode = (bits >> 3) & 3;
        let q_detect = match q_mode {
            0 => None,
            1 => Some(Ratio::ZERO),
            _ => Some(rng.open_unit_ratio(1_000)),
        };
        let observation = if (bits & 32) != 0 {
            SurveyObservation::SubThresholdDetection
        } else {
            SurveyObservation::NoDetection
        };
        let ef = EffortFacts {
            in_extent,
            in_season,
            effort_recorded,
            q_detect,
            observation,
        };
        let cls = classify(&ef).unwrap();
        if matches!(cls, AbsenceClass::A0 | AbsenceClass::A1) {
            // Must never be A2/A3, and clearance must refuse 122.
            assert_ne!(cls, AbsenceClass::A2);
            assert_ne!(cls, AbsenceClass::A3);
            let q = q_detect.unwrap_or(Ratio::ZERO);
            let model = ObservationModel::new(q, Ratio::ZERO, None).unwrap();
            let cf = ClearanceFacts {
                observed: TimeInterval::new(
                    ForestTime::from_micros(1),
                    ForestTime::from_micros(2),
                )
                .unwrap(),
                clearance_expires: ForestTime::from_micros(100),
                extent_and_season_match: in_extent && in_season,
                observation,
                coverage: Coverage::new(100, 100).unwrap(),
            };
            let err = clearance(&cf, &model, &policy, ForestTime::from_micros(10)).unwrap_err();
            assert_eq!(err.code().0, 122);
            if q == Ratio::ZERO {
                assert_eq!(
                    posterior_after_negative(Ratio::new(1, 2).unwrap(), &model),
                    Err(AbsenceError::UninformativeSensitivity)
                );
            }
        }
    }
}
