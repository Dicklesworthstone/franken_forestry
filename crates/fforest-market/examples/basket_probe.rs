//! Historical receipt concentration joined to compiled roads and exact haul.
//! cargo run -p fforest-market --example basket_probe
#[allow(dead_code)]
#[path = "allocation_probe.rs"]
mod fixture;

use fforest_core::{
    ids::{Digest32, EvidenceRef, MarketNodeId, UnitId},
    money::wide::{DEFAULT_WORK_LIMIT, WideFrac},
    time::TimeInterval,
    units::{EvidenceClass, MeasUnit},
};
use fforest_market::market::basket::*;
use fixture::{Scenario, midnight};

fn id(label: &str) -> Digest32 {
    Digest32::derive("basket-probe", label.as_bytes())
}

fn evidence(label: &str) -> BasketEvidence {
    BasketEvidence {
        source: EvidenceRef { digest: id(label) },
        class: EvidenceClass::Assumed,
    }
}

fn fraction(value: &WideFrac) -> Result<String, Box<dyn std::error::Error>> {
    Ok(format!(
        "{}/{}",
        value.numerator().to_i128()?,
        value.denominator().to_i128()?
    ))
}

fn show(label: &str, snapshot: &BasketSnapshot) -> Result<(), Box<dyn std::error::Error>> {
    println!("\n{label}");
    for outlet in snapshot.outlets() {
        let receipts = outlet
            .receipts()
            .map(|q| fraction(q.fraction()))
            .transpose()?
            .unwrap_or_else(|| "unknown".into());
        println!(
            "node={}; state={:?}; original May receipts={receipts} green short tons",
            outlet.node().as_str(),
            outlet.reachability(),
        );
    }
    match snapshot.concentration() {
        ReceiptConcentration::Bounded(bounds) => {
            println!(
                "reachable retained mass={}; fringe mass={}; retained physical facilities={}",
                fraction(bounds.retained_mass().fraction())?,
                fraction(bounds.fringe_mass().fraction())?,
                bounds.retained_facilities(),
            );
            let truncated = bounds
                .truncated_retained()
                .map(fraction)
                .transpose()?
                .unwrap_or_else(|| "undefined".into());
            println!(
                "exact HHI (0..10,000): retained-only={truncated}; full bounds=[{}, {}]",
                fraction(bounds.lower())?,
                fraction(bounds.upper())?,
            );
        }
        ReceiptConcentration::UnknownReachability { nodes } => {
            let names: Vec<_> = nodes.iter().map(MarketNodeId::as_str).collect();
            println!(
                "HHI withheld: unresolved route reachability for {}",
                names.join(", ")
            );
        }
        other => println!("HHI unavailable: {other:?}"),
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let scenario = Scenario::new();
    // Reuse the actual road compilation; supply positive prices at every gate.
    // No allocation headroom or capacity declaration enters the basket.
    let pairs: Vec<_> = ["A", "B", "C"]
        .into_iter()
        .map(|node| scenario.pair(1, scenario.input(node, 1000, 1)))
        .collect();
    let routes: Vec<_> = pairs
        .iter()
        .map(|(economics, assessment)| BasketRoute {
            economics,
            assessment,
            available_at: midnight(6, 1),
            evidence: evidence("supplied-route-availability"),
        })
        .collect();
    let period = TimeInterval::new(midnight(5, 1), midnight(6, 1))?;
    let scope = BasketScope {
        unit: UnitId(1),
        product: scenario.scope.product,
        role: BasketProductRole::Primary,
        at: midnight(6, 1),
        as_of: midnight(6, 1),
        receipt_period: period,
        quantity_unit: MeasUnit(3),
        measurand: scenario.mass.clone(),
    };
    // A and B contain distinct receipt observations, not duplicated gate totals.
    let outlets: Vec<_> = [
        ("A", "mill-AB", 60),
        ("B", "mill-AB", 40),
        ("C", "mill-C", 100),
    ]
    .into_iter()
    .map(|(node, facility, receipts)| BasketOutlet {
        node: MarketNodeId::new(node).unwrap(),
        facility_group: id(facility),
        available_at: midnight(1, 1),
        opened_at: midnight(1, 1),
        receipts: Some(ReceiptObservation {
            product: scope.product,
            quantity: scenario.quantity(receipts),
            period,
            available_at: midnight(6, 1),
            evidence: evidence(&format!("{node}-May-receipts")),
        }),
        evidence: evidence("supplied-facility-roster"),
    })
    .collect();
    let fringe = FringeReceipts {
        unit: scope.unit,
        product: scope.product,
        quantity: scenario.quantity(50),
        cap_per_facility: scenario.quantity(25),
        period,
        available_at: midnight(6, 1),
        evidence: evidence("supplied-disjoint-reachable-fringe"),
    };
    let source = evidence("supplied-synthetic-basket");
    let request = BasketRequest {
        scope: &scope,
        source: &source,
        outlets: &outlets,
        routes: &routes,
        events: &[],
        fringe: Some(&fringe),
    };
    let baseline = analyze_basket(&request, &scenario.registry, DEFAULT_WORK_LIMIT)?;
    println!("Supplied synthetic scenario: June 1, 2026, using completed May historical receipts.");
    println!(
        "Three compiled one-mile routes; each supplied mill price is USD 10 per green short ton."
    );
    println!("A and B are gates of mill-AB (60+40 tons); C is mill-C (100 tons).");
    println!(
        "Disjoint reachable fringe: 50 tons total, at most 25 receipt tons per physical facility."
    );
    println!(
        "Share basis: {}; these observations and bounds do not establish capacity or market power.",
        baseline.share_basis()
    );
    show("Baseline", baseline.snapshot())?;
    let ReceiptConcentration::Bounded(bounds) = baseline.snapshot().concentration() else {
        panic!("complete supplied scenario must have receipt bounds");
    };
    assert_eq!(bounds.lower(), &WideFrac::integer(3200));
    assert_eq!(bounds.upper(), &WideFrac::integer(3400));

    let closure = stress_layer_one(
        &baseline,
        LayerOneShock::MillClosure(MarketNodeId::new("A")?),
        &scenario.registry,
        DEFAULT_WORK_LIMIT,
    )?;
    assert_eq!(closure.before(), baseline.snapshot());
    assert_eq!(
        closure
            .after()
            .reachable()
            .map(MarketNodeId::as_str)
            .collect::<Vec<_>>(),
        vec!["C"]
    );
    show(
        "Layer 1: close physical mill-AB through target A; prices stay fixed",
        closure.after(),
    )?;
    let ReceiptConcentration::Bounded(bounds) = closure.after().concentration() else {
        panic!("closure scenario must retain explicit fringe bounds");
    };
    assert_eq!(fraction(bounds.lower())?, "40000/9");
    assert_eq!(bounds.upper(), &WideFrac::integer(5000));

    // Omission is unknown evidence, not proof that C is unreachable.
    let partial = BasketRequest {
        routes: &routes[..2],
        ..request
    };
    let unresolved = analyze_basket(&partial, &scenario.registry, DEFAULT_WORK_LIMIT)?;
    assert!(matches!(
        unresolved.snapshot().concentration(),
        ReceiptConcentration::UnknownReachability { nodes }
            if nodes.len() == 1 && nodes[0].as_str() == "C"
    ));
    show(
        "Same historical observations, but C's route assessment is absent",
        unresolved.snapshot(),
    )?;
    println!(
        "The closure preserves original receipts and the baseline; no price response is predicted."
    );
    println!("Canonical baseline input identity: {}", baseline.inputs());
    Ok(())
}
