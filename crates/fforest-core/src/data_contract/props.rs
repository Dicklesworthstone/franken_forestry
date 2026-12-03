//! Deterministic Philox-seeded property tests for BD-700 (`fforest-core::data_contract::props`).

use crate::{
    canonical,
    data_contract::*,
    ids::{ClaimId, ClaimRef, Digest32, EventId, RequirementId, UnitId},
    lift::philox::philox4x32_10,
    money::{FaUnitRef, Financing, Money, MoneyBasis, PriceLevel, TaxBasis},
    time::ForestTime,
    units::EvidenceClass,
};

struct Rng {
    key: [u32; 2],
    counter: u64,
    buf: [u32; 4],
    idx: usize,
}

impl Rng {
    fn new(domain: &'static str) -> Self {
        let d = Digest32::derive(domain, b"");
        let k0 = u32::from_le_bytes([d.0[0], d.0[1], d.0[2], d.0[3]]);
        let k1 = u32::from_le_bytes([d.0[4], d.0[5], d.0[6], d.0[7]]);
        Self {
            key: [k0, k1],
            counter: 0,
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

    fn next_i128_bounded(&mut self, max_abs: i128) -> i128 {
        let hi = u64::from(self.next_u32());
        let lo = u64::from(self.next_u32());
        let raw = ((hi << 32) | lo) as i64;
        let span = max_abs * 2 + 1;
        let rem = (i128::from(raw)).rem_euclid(span);
        rem - max_abs
    }
}

fn basis_id() -> crate::money::MoneyBasisId {
    MoneyBasis {
        level: PriceLevel::Nominal,
        tax: TaxBasis::PreTax,
        financing: Financing::Unlevered,
    }
    .id()
    .unwrap()
}

fn usd(m: i128, basis: crate::money::MoneyBasisId) -> Money {
    Money {
        unit: FaUnitRef {
            code: "USD".into(),
            version: 0,
        },
        basis,
        mantissa: m,
    }
}

#[test]
fn random_cost_vectors_and_owner_cash_identity() {
    let mut rng = Rng::new("WP01-TEST/bd700-value-bridge-identity");
    let basis = basis_id();
    let baseline = Digest32::derive("BD-700/prop", b"base");
    let physical = ClaimRef {
        id: ClaimId(Digest32::derive("BD-700/prop", b"phys")),
        assessment: None,
    };

    for case in 0..2000_u32 {
        let costs_arr = [
            rng.next_i128_bounded(100_000_000),
            rng.next_i128_bounded(100_000_000),
            rng.next_i128_bounded(100_000_000),
            rng.next_i128_bounded(100_000_000),
            rng.next_i128_bounded(100_000_000),
            rng.next_i128_bounded(100_000_000),
        ];
        let owner_cash = rng.next_i128_bounded(500_000_000);
        let owner_alloc = rng.next_i128_bounded(500_000_000);
        let hauler_alloc = rng.next_i128_bounded(500_000_000);
        let total = owner_alloc + hauler_alloc;
        let sum_costs: i128 = costs_arr.iter().sum();
        let exact_net = owner_cash - sum_costs;
        let perturb = if case % 2 == 0 {
            0
        } else {
            let p = rng.next_i128_bounded(10);
            if p == 0 { 1 } else { p }
        };

        let input = ValueBridgeInput {
            baseline,
            mechanism: CaptureMechanism::SharingContract,
            physical,
            total_surplus: usd(total, basis),
            owner_allocation: usd(owner_alloc, basis),
            owner_cash: usd(owner_cash, basis),
            costs_and_risk: CaptureCosts {
                implementation: usd(costs_arr[0], basis),
                transaction: usd(costs_arr[1], basis),
                working_capital: usd(costs_arr[2], basis),
                financing: usd(costs_arr[3], basis),
                inventory_exposure: usd(costs_arr[4], basis),
                counterparty_risk: usd(costs_arr[5], basis),
            },
            net_after_costs_and_risk: usd(exact_net + perturb, basis),
            party_splits: vec![
                (CaptureParty::Landowner, usd(owner_alloc, basis)),
                (CaptureParty::Hauler, usd(hauler_alloc, basis)),
            ],
            capture_evidence: EvidenceClass::ModelledCalibrated,
        };

        let res = ValueBridge::new(input);
        if perturb == 0 {
            assert!(res.is_ok(), "case {case}: exact identity must pass");
        } else {
            let err = res.unwrap_err();
            assert_eq!(err.code().0, 101, "case {case}: perturb {perturb} must refuse 101");
        }
    }
}

#[test]
fn encode_decode_identity_on_valid_dtos() {
    let mut rng = Rng::new("WP01-TEST/bd700-encode-decode");
    let basis = basis_id();
    for i in 0..500_u32 {
        let notice = PlanLineStaleNotice {
            unit: UnitId(rng.next_u32()),
            requirement: RequirementId(Digest32::derive("BD-700/p-req", &i.to_le_bytes())),
            event: EventId(Digest32::derive("BD-700/p-evt", &i.to_le_bytes())),
            unit_epoch: u64::from(rng.next_u32()),
            at: ForestTime::from_micros(i64::from(rng.next_u32() as i32) * 1_000_000),
        };
        let nb = canonical::to_bytes(&notice).unwrap();
        assert_eq!(canonical::from_bytes::<PlanLineStaleNotice>(&nb).unwrap(), notice);

        let pref = if i % 2 == 0 {
            RiskPreference::MinimaxVsStatusQuo
        } else {
            RiskPreference::WeightedFamily {
                weights: crate::ids::WeightsDigest(Digest32::derive("BD-700/pw", &i.to_le_bytes())),
                grant: Digest32::derive("BD-700/pg", &i.to_le_bytes()),
            }
        };
        let pb = pref.p8_bytes().unwrap();
        assert_eq!(canonical::from_bytes::<RiskPreference>(&pb).unwrap(), pref);

        let alloc = rng.next_i128_bounded(10_000_000);
        let cost = rng.next_i128_bounded(1_000_000);
        let vb = ValueBridge::new(ValueBridgeInput {
            baseline: Digest32::derive("BD-700/pb", &i.to_le_bytes()),
            mechanism: CaptureMechanism::DeliveredSale,
            physical: ClaimRef {
                id: ClaimId(Digest32::derive("BD-700/pp", &i.to_le_bytes())),
                assessment: None,
            },
            total_surplus: usd(alloc, basis),
            owner_allocation: usd(alloc, basis),
            owner_cash: usd(alloc, basis),
            costs_and_risk: CaptureCosts {
                implementation: usd(cost, basis),
                transaction: usd(0, basis),
                working_capital: usd(0, basis),
                financing: usd(0, basis),
                inventory_exposure: usd(0, basis),
                counterparty_risk: usd(0, basis),
            },
            net_after_costs_and_risk: usd(alloc - cost, basis),
            party_splits: vec![(CaptureParty::Landowner, usd(alloc, basis))],
            capture_evidence: EvidenceClass::Measured,
        })
        .unwrap();
        let vbb = canonical::to_bytes(&vb).unwrap();
        assert_eq!(ValueBridge::from_p8(&vbb).unwrap(), vb);
        assert_eq!(canonical::from_bytes::<ValueBridge>(&vbb).unwrap(), vb);
    }
}

#[test]
fn party_splits_permutation_invariance() {
    let mut rng = Rng::new("WP01-TEST/bd700-party-perm");
    let basis = basis_id();
    let baseline = Digest32::derive("BD-700/perm", b"base");
    let physical = ClaimRef {
        id: ClaimId(Digest32::derive("BD-700/perm", b"phys")),
        assessment: None,
    };
    let parties = [
        CaptureParty::Landowner,
        CaptureParty::Logger,
        CaptureParty::Hauler,
        CaptureParty::Mill,
        CaptureParty::Buyer,
    ];

    for _ in 0..300 {
        let mut splits: Vec<(CaptureParty, Money)> = parties
            .iter()
            .map(|&p| (p, usd(rng.next_i128_bounded(1_000_000), basis)))
            .collect();
        let total: i128 = splits.iter().map(|(_, m)| m.mantissa).sum();
        let owner_alloc = splits[0].1.mantissa;
        let canonical_vb = ValueBridge::new(ValueBridgeInput {
            baseline,
            mechanism: CaptureMechanism::CompetitiveBid,
            physical,
            total_surplus: usd(total, basis),
            owner_allocation: usd(owner_alloc, basis),
            owner_cash: usd(owner_alloc, basis),
            costs_and_risk: CaptureCosts {
                implementation: usd(0, basis),
                transaction: usd(0, basis),
                working_capital: usd(0, basis),
                financing: usd(0, basis),
                inventory_exposure: usd(0, basis),
                counterparty_risk: usd(0, basis),
            },
            net_after_costs_and_risk: usd(owner_alloc, basis),
            party_splits: splits.clone(),
            capture_evidence: EvidenceClass::Measured,
        })
        .unwrap();
        let canonical_bytes = canonical::to_bytes(&canonical_vb).unwrap();

        // Fisher-Yates shuffle into several distinct permutations.
        for _ in 0..5 {
            for i in (1..splits.len()).rev() {
                let j = (rng.next_u32() as usize) % (i + 1);
                splits.swap(i, j);
            }
            let permuted = ValueBridge::new(ValueBridgeInput {
                baseline,
                mechanism: CaptureMechanism::CompetitiveBid,
                physical,
                total_surplus: usd(total, basis),
                owner_allocation: usd(owner_alloc, basis),
                owner_cash: usd(owner_alloc, basis),
                costs_and_risk: CaptureCosts {
                    implementation: usd(0, basis),
                    transaction: usd(0, basis),
                    working_capital: usd(0, basis),
                    financing: usd(0, basis),
                    inventory_exposure: usd(0, basis),
                    counterparty_risk: usd(0, basis),
                },
                net_after_costs_and_risk: usd(owner_alloc, basis),
                party_splits: splits.clone(),
                capture_evidence: EvidenceClass::Measured,
            })
            .unwrap();
            assert_eq!(canonical::to_bytes(&permuted).unwrap(), canonical_bytes);

            // And an intentional 101 sum violation stays 101 under any permutation.
            let bad = ValueBridge::new(ValueBridgeInput {
                baseline,
                mechanism: CaptureMechanism::CompetitiveBid,
                physical,
                total_surplus: usd(total + 1, basis),
                owner_allocation: usd(owner_alloc, basis),
                owner_cash: usd(owner_alloc, basis),
                costs_and_risk: CaptureCosts {
                    implementation: usd(0, basis),
                    transaction: usd(0, basis),
                    working_capital: usd(0, basis),
                    financing: usd(0, basis),
                    inventory_exposure: usd(0, basis),
                    counterparty_risk: usd(0, basis),
                },
                net_after_costs_and_risk: usd(owner_alloc, basis),
                party_splits: splits.clone(),
                capture_evidence: EvidenceClass::Measured,
            })
            .unwrap_err();
            assert_eq!(bad.code().0, 101);
        }
    }
}
