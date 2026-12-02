use fforest_core::{
    canonical::{self, Canonical, Value},
    data_contract::{
        CaptureCosts, CaptureMechanism as Mechanism, CaptureParty as Party, ValueBridge,
        ValueBridgeInput,
    },
    ids::{ClaimId, ClaimRef, Digest32},
    money::{FaUnitRef, Money, MoneyBasisId},
    units::EvidenceClass,
};

fn id(n: u8) -> Digest32 {
    Digest32::derive("value-bridge-test", &[n])
}
fn money(n: i128) -> Money {
    Money {
        unit: FaUnitRef {
            code: "USD".into(),
            version: 0,
        },
        basis: MoneyBasisId(id(1)),
        mantissa: n,
    }
}
fn costs(n: i128) -> CaptureCosts {
    CaptureCosts {
        implementation: money(n),
        transaction: money(0),
        working_capital: money(0),
        financing: money(0),
        inventory_exposure: money(0),
        counterparty_risk: money(0),
    }
}
fn input() -> ValueBridgeInput {
    ValueBridgeInput {
        baseline: id(2),
        mechanism: Mechanism::SharingContract,
        physical: ClaimRef {
            id: ClaimId(id(3)),
            assessment: None,
        },
        total_surplus: money(30_000_000),
        owner_allocation: money(15_000_000),
        owner_cash: money(15_000_000),
        costs_and_risk: costs(7_500_000),
        net_after_costs_and_risk: money(7_500_000),
        party_splits: vec![
            (Party::Hauler, money(15_000_000)),
            (Party::Landowner, money(15_000_000)),
        ],
        capture_evidence: EvidenceClass::Assumed,
    }
}
fn replace(v: &mut Value, key: &str, new: Value) {
    let Value::Object(fields) = v else {
        panic!("object")
    };
    fields.iter_mut().find(|(k, _)| k == key).unwrap().1 = new;
}

#[test]
fn plan_capture_cases_keep_surplus_allocation_cash_and_costs_separate() {
    for (mechanism, owner, cost, net) in [
        (Mechanism::FixedStumpage, 0, 0, 0),
        (Mechanism::SharingContract, 15_000_000, 7_500_000, 7_500_000),
        (Mechanism::DeliveredSale, 30_000_000, 7_500_000, 22_500_000),
    ] {
        let mut x = input();
        x.mechanism = mechanism;
        x.owner_allocation = money(owner);
        x.owner_cash = money(owner);
        x.costs_and_risk = costs(cost);
        x.net_after_costs_and_risk = money(net);
        x.party_splits = vec![
            (Party::Landowner, money(owner)),
            (Party::Hauler, money(30_000_000 - owner)),
        ];
        let b = ValueBridge::new(x).unwrap();
        assert_eq!(b.net_after_costs_and_risk().mantissa, net);
        let bytes = canonical::to_bytes(&b).unwrap();
        assert_eq!(ValueBridge::from_p8(&bytes).unwrap(), b);
        assert_eq!(canonical::from_bytes::<ValueBridge>(&bytes).unwrap(), b);
    }
}
#[test]
fn transfers_conserve_zero_total_and_absent_owner_means_zero_allocation() {
    let mut x = input();
    x.total_surplus = money(0);
    x.owner_allocation = money(400);
    x.owner_cash = money(0);
    x.costs_and_risk = costs(0);
    x.net_after_costs_and_risk = money(0);
    x.party_splits = vec![(Party::Landowner, money(400)), (Party::Buyer, money(-400))];
    assert_eq!(ValueBridge::new(x).unwrap().total_surplus().mantissa, 0);
    let mut x = input();
    x.owner_allocation = money(0);
    x.party_splits = vec![(Party::Hauler, money(30_000_000))];
    assert_eq!(ValueBridge::new(x).unwrap().owner_allocation().mantissa, 0);
}
#[test]
fn constructors_sort_but_decoders_reject_unsorted_parties() {
    let b = ValueBridge::new(input()).unwrap();
    assert_eq!(b.party_splits()[0].0, Party::Landowner);
    let mut value = b.to_value();
    let mut rows = value
        .get("party_splits")
        .unwrap()
        .as_array()
        .unwrap()
        .to_vec();
    rows.reverse();
    replace(&mut value, "party_splits", Value::Array(rows));
    assert_eq!(
        ValueBridge::from_p8(&canonical::encode(&value).unwrap())
            .unwrap_err()
            .code()
            .0,
        218
    );
}
#[test]
fn every_conservation_identity_and_duplicate_party_is_checked() {
    let mut x = input();
    x.party_splits.push((Party::Hauler, money(0)));
    assert_eq!(ValueBridge::new(x).unwrap_err().code().0, 101);
    let mut x = input();
    x.total_surplus.mantissa -= 1;
    let e = ValueBridge::new(x).unwrap_err();
    assert_eq!(e.code().0, 101);
    assert!(e.where_().as_str().contains("residual_minor=1"));
    let mut x = input();
    x.owner_allocation.mantissa += 1;
    assert_eq!(ValueBridge::new(x).unwrap_err().code().0, 101);
    let mut x = input();
    x.net_after_costs_and_risk.mantissa -= 1;
    assert_eq!(ValueBridge::new(x).unwrap_err().code().0, 101);
    let b = ValueBridge::new(input()).unwrap();
    let mut v = b.to_value();
    replace(&mut v, "owner_cash", money(0).to_value());
    assert_eq!(
        ValueBridge::from_p8(&canonical::encode(&v).unwrap())
            .unwrap_err()
            .code()
            .0,
        101
    );
}
#[test]
fn zero_costs_and_all_party_amounts_still_require_the_same_money_coordinate() {
    let mut x = input();
    x.costs_and_risk.financing.unit.code = "CAD".into();
    assert_eq!(ValueBridge::new(x).unwrap_err().code().0, 116);
    let mut x = input();
    x.costs_and_risk.financing.unit.version = 1;
    assert_eq!(ValueBridge::new(x).unwrap_err().code().0, 115);
    let mut x = input();
    x.party_splits[0].1.basis = MoneyBasisId(id(9));
    assert_eq!(ValueBridge::new(x).unwrap_err().code().0, 115);
}
#[test]
fn checked_overflow_returns_no_bridge() {
    let mut x = input();
    x.party_splits = vec![
        (Party::Landowner, money(i128::MAX)),
        (Party::Hauler, money(1)),
    ];
    assert_eq!(ValueBridge::new(x).unwrap_err().code().0, 111);
    let mut x = input();
    x.costs_and_risk.implementation = money(i128::MAX);
    x.costs_and_risk.transaction = money(1);
    assert_eq!(ValueBridge::new(x).unwrap_err().code().0, 111);
}
#[test]
fn all_mechanisms_and_parties_have_strict_canonical_tags() {
    for m in [
        Mechanism::FixedStumpage,
        Mechanism::DeliveredSale,
        Mechanism::CompetitiveBid,
        Mechanism::QualityRevelation,
        Mechanism::ContingentIndex,
        Mechanism::SharingContract,
        Mechanism::MillPartnership,
        Mechanism::Integration,
    ] {
        assert_eq!(
            canonical::from_bytes::<Mechanism>(&canonical::to_bytes(&m).unwrap()).unwrap(),
            m
        );
    }
    for p in [
        Party::Landowner,
        Party::Logger,
        Party::Hauler,
        Party::Mill,
        Party::Buyer,
    ] {
        assert_eq!(
            canonical::from_bytes::<Party>(&canonical::to_bytes(&p).unwrap()).unwrap(),
            p
        );
    }
    assert!(canonical::from_bytes::<Party>(b"\"hauler\"").is_err());
}
#[test]
fn signed_cost_savings_remain_explicit_and_extra_fields_refuse() {
    let mut x = input();
    x.costs_and_risk = costs(-500);
    x.net_after_costs_and_risk = money(15_000_500);
    let b = ValueBridge::new(x).unwrap();
    assert_eq!(b.costs_and_risk().implementation.mantissa, -500);
    let mut v = b.to_value();
    let Value::Object(fields) = &mut v else {
        panic!()
    };
    fields.push(("phantom_surplus".into(), Value::Int(1)));
    assert_eq!(
        ValueBridge::from_p8(&canonical::encode(&v).unwrap())
            .unwrap_err()
            .code()
            .0,
        218
    );
}
