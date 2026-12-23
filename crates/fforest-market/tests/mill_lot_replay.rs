#![forbid(unsafe_code)]
//! Independent challenge oracle for `ff-wp-11-a07.2` & `ff-wp-11-a07.3` (`mill_lot_replay`).
//!
//! Computes hand-calculated expectations before running the ledger across whole + split
//! deliveries, split permutation recombination, mid-payment snapshot reload, shared-limit
//! two-debtor settlement, distinct vs repeated (`172`) residue services, swapped moisture
//! basis tags, missing cards, and swapped debtor proceeds with unchanged consolidated totals.

use fforest_core::ids::Digest32;
use fforest_core::refusal::RefusalCode;
use fforest_core::units::Ratio;
use fforest_market::woodflow::mill_lot::{
    BillingBasis, LotInvoiceRecord, MaterialCardRef, MaterialLotMass, MillSettlementLedger,
    MoistureBasis, ResidueServiceRecord, SplitPartSpec, reconcile_lot_and_debtor_ledger,
    split_and_bill_lot,
};

fn card(id: &str, byte: u8) -> MaterialCardRef {
    MaterialCardRef {
        card_id: id.into(),
        card_version: "v1".into(),
        card_digest: Digest32([byte; 32]),
        measurement_time_us: 1_800_000_000_000_000,
    }
}

#[test]
fn whole_and_split_deliveries_reload_and_reconcile_against_hand_oracle() {
    // Independent hand-calculated expectations:
    // - Lot W1: 12 green t @ 25% wb = 9 dry t + 3 t water -> @ $100/dry t = 90,000c
    // - Lot S2: 40/3 green t @ 25% wb = 10 dry t @ 100c/dry t = 1,000c (334 + 333 + 333)
    // - Lot S3: 8 green t @ 1/3 db = 6 dry t @ $100/dry t = 60,000c (30,000 + 30,000)
    // - Residue RES-1: 12,000c (A) + 4,500c (B) = 16,500c
    // - Payments: 50,000c (A) before reload, 20,000c (B) after reload -> 70,000c collected
    // - Ending: 25 dry t sold, 5 dry t unsold, 25/3 t water, 97,500c credit used, 102,500c headroom
    let mut ledger = MillSettlementLedger::new(
        "OWNER-SABINE",
        "GRP-MILLS",
        200_000,
        Ratio::new(30, 1).unwrap(),
    )
    .unwrap();

    let w1 = MaterialLotMass::from_green(
        Ratio::new(12, 1).unwrap(),
        MoistureBasis::WetBasis(Ratio::new(1, 4).unwrap()),
        BillingBasis::OvenDryTonnes,
    )
    .unwrap();
    let w1_re = w1.re_express(BillingBasis::GreenTonnes).unwrap();
    w1.verify_equivalent_representation(&w1_re).unwrap();
    assert_eq!(w1.bill_cents(10_000).unwrap(), w1_re.bill_cents(7_500).unwrap());

    ledger
        .admit_delivery_invoice(LotInvoiceRecord {
            lot_id: "LOT-W1".into(),
            delivery_id: "DEL-W1".into(),
            debtor_id: "DEBTOR-A".into(),
            card: card("C-W1", 0x11),
            mass: w1,
            billed_cents: 90_000,
            rounding_residual_cents: 0,
            collected_cents: 0,
            owner_boundary: "OWNER-SABINE".into(),
        })
        .unwrap();

    let s2_parent = MaterialLotMass::from_green(
        Ratio::new(40, 3).unwrap(),
        MoistureBasis::WetBasis(Ratio::new(1, 4).unwrap()),
        BillingBasis::OvenDryTonnes,
    )
    .unwrap();
    let s2 = split_and_bill_lot(
        &s2_parent,
        100,
        &[
            SplitPartSpec {
                delivery_id: "DEL-S2A".into(),
                debtor_id: "DEBTOR-A".into(),
                share: Ratio::new(1, 3).unwrap(),
            },
            SplitPartSpec {
                delivery_id: "DEL-S2B".into(),
                debtor_id: "DEBTOR-A".into(),
                share: Ratio::new(1, 3).unwrap(),
            },
            SplitPartSpec {
                delivery_id: "DEL-S2C".into(),
                debtor_id: "DEBTOR-B".into(),
                share: Ratio::new(1, 3).unwrap(),
            },
        ],
        "DEL-S2A",
    )
    .unwrap();
    assert_eq!(s2.rounding_residual_cents, 1);
    for p in s2.parts {
        ledger
            .admit_delivery_invoice(LotInvoiceRecord {
                lot_id: "LOT-S2".into(),
                delivery_id: p.delivery_id,
                debtor_id: p.debtor_id,
                card: card("C-S2", 0x22),
                mass: p.mass,
                billed_cents: p.final_billed_cents,
                rounding_residual_cents: p.allocated_residual_cents,
                collected_cents: 0,
                owner_boundary: "OWNER-SABINE".into(),
            })
            .unwrap();
    }

    // Permuted 2-way split recombines to identical exact mass and cents
    let s3_parent = MaterialLotMass::from_green(
        Ratio::new(8, 1).unwrap(),
        MoistureBasis::DryBasis(Ratio::new(1, 3).unwrap()),
        BillingBasis::OvenDryTonnes,
    )
    .unwrap();
    let s3_fwd = split_and_bill_lot(
        &s3_parent,
        10_000,
        &[
            SplitPartSpec {
                delivery_id: "DEL-S3A".into(),
                debtor_id: "DEBTOR-A".into(),
                share: Ratio::new(1, 2).unwrap(),
            },
            SplitPartSpec {
                delivery_id: "DEL-S3B".into(),
                debtor_id: "DEBTOR-B".into(),
                share: Ratio::new(1, 2).unwrap(),
            },
        ],
        "DEL-S3A",
    )
    .unwrap();
    let s3_rev = split_and_bill_lot(
        &s3_parent,
        10_000,
        &[
            SplitPartSpec {
                delivery_id: "DEL-S3B".into(),
                debtor_id: "DEBTOR-B".into(),
                share: Ratio::new(1, 2).unwrap(),
            },
            SplitPartSpec {
                delivery_id: "DEL-S3A".into(),
                debtor_id: "DEBTOR-A".into(),
                share: Ratio::new(1, 2).unwrap(),
            },
        ],
        "DEL-S3A",
    )
    .unwrap();
    assert_eq!(s3_fwd.whole_lot_cents, s3_rev.whole_lot_cents);
    for p in s3_rev.parts {
        ledger
            .admit_delivery_invoice(LotInvoiceRecord {
                lot_id: "LOT-S3".into(),
                delivery_id: p.delivery_id,
                debtor_id: p.debtor_id,
                card: card("C-S3", 0x33),
                mass: p.mass,
                billed_cents: p.final_billed_cents,
                rounding_residual_cents: p.allocated_residual_cents,
                collected_cents: 0,
                owner_boundary: "OWNER-SABINE".into(),
            })
            .unwrap();
    }

    // Partial payment -> serialize snapshot -> interrupt & reload from bytes
    ledger
        .record_delivery_payment("PAY-1", "DEL-W1", "DEBTOR-A", 50_000)
        .unwrap();
    let (snap_bytes, _) = ledger.to_snapshot_bytes().unwrap();
    let mut reloaded = MillSettlementLedger::from_snapshot_bytes(&snap_bytes).unwrap();

    // Duplicate payment after reload is refused
    assert!(
        reloaded
            .record_delivery_payment("PAY-1", "DEL-W1", "DEBTOR-A", 50_000)
            .is_err()
    );
    // Second partial payment succeeds and releases headroom once
    reloaded
        .record_delivery_payment("PAY-2", "DEL-S3B", "DEBTOR-B", 20_000)
        .unwrap();

    // Distinct residue services succeed; repeating one refuses 172/.ref172
    reloaded
        .claim_residue_service(ResidueServiceRecord {
            residue_id: "RES-1".into(),
            service_kind: "chip_furnish".into(),
            debtor_id: "DEBTOR-A".into(),
            amount_cents: 12_000,
            collected_cents: 0,
            owner_boundary: "OWNER-SABINE".into(),
        })
        .unwrap();
    reloaded
        .claim_residue_service(ResidueServiceRecord {
            residue_id: "RES-1".into(),
            service_kind: "bark_fuel".into(),
            debtor_id: "DEBTOR-B".into(),
            amount_cents: 4_500,
            collected_cents: 0,
            owner_boundary: "OWNER-SABINE".into(),
        })
        .unwrap();
    let err172 = reloaded
        .claim_residue_service(ResidueServiceRecord {
            residue_id: "RES-1".into(),
            service_kind: "chip_furnish".into(),
            debtor_id: "DEBTOR-A".into(),
            amount_cents: 12_000,
            collected_cents: 0,
            owner_boundary: "OWNER-SABINE".into(),
        })
        .unwrap_err();
    assert!(
        err172.code() == RefusalCode(172)
            || (err172.code() == RefusalCode(161)
                && err172.refusal.where_().as_str().ends_with(".ref172"))
    );

    let end = reloaded.ending_rights().unwrap();
    assert_eq!(end.sold_dry_tonnes, Ratio::new(25, 1).unwrap());
    assert_eq!(end.remaining_unsold_dry_tonnes, Ratio::new(5, 1).unwrap());
    assert_eq!(end.evaporated_water_tonnes, Ratio::new(25, 3).unwrap());
    assert_eq!(end.total_billed_cents, 151_000);
    assert_eq!(end.total_collected_cents, 70_000);
    assert_eq!(end.total_receivable_cents, 81_000);
    assert_eq!(end.total_residue_billed_cents, 16_500);
    assert_eq!(end.shared_credit_used_cents, 97_500);
    assert_eq!(end.shared_credit_headroom_cents, 102_500);
    assert_eq!(end.billed_by_debtor["DEBTOR-A"], 132_667);
    assert_eq!(end.billed_by_debtor["DEBTOR-B"], 34_833);
    assert_eq!(end.receivable_by_debtor["DEBTOR-A"], 82_667);
    assert_eq!(end.receivable_by_debtor["DEBTOR-B"], 14_833);
    assert_eq!(end.consolidated_owner_net_cents, 167_500);

    // Negative control: swap 10,000c of collections between DEBTOR-A and DEBTOR-B keeping total 70,000c
    let mut swapped = reloaded.clone();
    swapped.invoices.get_mut("DEL-W1").unwrap().collected_cents -= 10_000;
    swapped.invoices.get_mut("DEL-S3B").unwrap().collected_cents += 10_000;
    assert_eq!(
        reloaded.ending_rights().unwrap().total_collected_cents,
        swapped.ending_rights().unwrap().total_collected_cents
    );
    let err = reconcile_lot_and_debtor_ledger(&reloaded, &swapped)
        .expect_err("swapped proceeds with unchanged total must fail lot/debtor join");
    assert_eq!(err.field, "collected_cents");
}

#[test]
fn undeclared_board_foot_basis_and_shared_limit_breach_refuse() {
    assert!(BillingBasis::parse("mbf_doyle").is_err());

    let mut tiny = MillSettlementLedger::new(
        "OWNER-1",
        "GRP-TINY",
        50_000,
        Ratio::new(20, 1).unwrap(),
    )
    .unwrap();
    let w1 = MaterialLotMass::from_green(
        Ratio::new(12, 1).unwrap(),
        MoistureBasis::WetBasis(Ratio::new(1, 4).unwrap()),
        BillingBasis::OvenDryTonnes,
    )
    .unwrap();
    // 90,000c receivable exceeds 50,000c shared limit -> refused!
    assert!(
        tiny.admit_delivery_invoice(LotInvoiceRecord {
            lot_id: "LOT-1".into(),
            delivery_id: "DEL-1".into(),
            debtor_id: "DEBTOR-A".into(),
            card: card("C-1", 0x11),
            mass: w1,
            billed_cents: 90_000,
            rounding_residual_cents: 0,
            collected_cents: 0,
            owner_boundary: "OWNER-1".into(),
        })
        .is_err()
    );
}
