//! Explicit supplied-arc scenarios; no taper, grading or log-rule renderer.
//! cargo run -p fforest-market --example bucking_probe
use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    ids::{Digest32, EvidenceRef, MarketNodeId, MethodEditionId, RoundingSiteId},
    money::{
        FaUnitRef, FaUnitScales, Financing, Money, MoneyBasis, MoneyBasisBook, PriceLevel,
        Rounding, RoundingRule, TaxBasis,
        wide::{DEFAULT_WORK_LIMIT, WideFrac},
    },
    units::{
        Basis, EvidenceClass, MassGreen, MeasUnit, MeasurandId, MeasuredQty, QuantityKind, Ratio,
        UnitRegistry,
    },
};
use fforest_market::{
    market::WorldConditionId,
    woodflow::{
        HaulEvidence,
        bucking::{
            BuckArc, BuckArcInput, BuckDestination, BuckingContext, SuppliedStem, optimize_bucking,
        },
    },
};

fn id(label: &str) -> Digest32 {
    Digest32::derive("bucking-probe-fixture", label.as_bytes())
}
fn proof(label: &str) -> HaulEvidence {
    HaulEvidence {
        source: EvidenceRef { digest: id(label) },
        class: EvidenceClass::Assumed,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let quantities = UnitRegistry::embedded()?;
    let usd = FaUnitRef {
        code: "USD".into(),
        version: 0,
    };
    let currencies = FaUnitScales::from_rows([(usd.clone(), 2)])?;
    let mut bases = MoneyBasisBook::default();
    let basis = bases.intern(MoneyBasis {
        level: PriceLevel::Nominal,
        tax: TaxBasis::PreTax,
        financing: Financing::Unlevered,
    })?;
    let measurand = MeasurandId::new(
        QuantityKind::Mass,
        MethodEditionId::new("fixture-supplied-tonnes")?,
        MassGreen::tags(),
    )?;
    let context = BuckingContext {
        condition: WorldConditionId(id("supplied-prescribed-sort-world")),
        quantities: &quantities,
        money_bases: &bases,
        currency_units: &currencies,
    };
    let rounding = Rounding {
        rule: RoundingRule::HalfEven,
        scale: 2,
        site: RoundingSiteId::new("bucking.probe.cash")?,
    };
    let mut arcs = Vec::new();
    for (n, (from, to, minor)) in [
        (0, 1, 700),
        (0, 2, 1800),
        (0, 3, 2300),
        (1, 4, 2200),
        (2, 4, 800),
        (3, 4, 0),
    ]
    .into_iter()
    .enumerate()
    {
        arcs.push(BuckArc::new(
            BuckArcInput {
                id: id(&format!("arc-{n}")),
                from_mm: from,
                to_mm: to,
                destination: if (from, to) == (3, 4) {
                    None
                } else {
                    Some(BuckDestination {
                        outlet: MarketNodeId::new("fixture-mill")?,
                        product: id("caller-qualified-product"),
                    })
                },
                quantity: MeasuredQty::from_fraction(
                    WideFrac::integer(1),
                    MeasUnit(4),
                    measurand.clone(),
                    &quantities,
                )?,
                netback: Money::from_minor_units(minor, usd.clone(), basis, &bases, &currencies)?,
                evidence: proof(&format!("arc-source-{n}")),
            },
            &context,
        )?);
    }
    for (name, weight) in [
        ("plan-toy", Ratio::ONE),
        ("exact-weight-three-halves", Ratio::new(3, 2)?),
    ] {
        let stem = SuppliedStem {
            stem: id("physical-stem-1"),
            draw: 0,
            weight,
            start_mm: 0,
            terminal_mm: 4,
            arcs: arcs.clone(),
            evidence: proof("supplied-geometry"),
        };
        let report = optimize_bucking(&[stem], &context, DEFAULT_WORK_LIMIT)?;
        let optimal = report.stems()[0].optimal();
        let greedy = report.stems()[0].greedy();
        let (optimal_cash, _) =
            optimal
                .value()
                .to_money(&rounding, &context, DEFAULT_WORK_LIMIT)?;
        let (greedy_cash, _) = greedy
            .value()
            .to_money(&rounding, &context, DEFAULT_WORK_LIMIT)?;
        let out = obj([
            ("scenario", Value::str(name)),
            ("condition", report.condition().0.to_value()),
            (
                "label",
                Value::str(
                    "supplied-arc prescribed-sort diagnostic; no verified grade or dispatch authority",
                ),
            ),
            ("weight", weight.to_value()),
            ("dp_minor_units", optimal_cash.mantissa.to_value()),
            ("greedy_minor_units", greedy_cash.mantissa.to_value()),
            (
                "chosen_arcs",
                Value::Array(
                    optimal
                        .arcs()
                        .iter()
                        .map(|arc| arc.source().to_value())
                        .collect(),
                ),
            ),
            ("evidence", report.evidence().to_value()),
            ("inputs", report.inputs().to_value()),
            ("result", report.digest()?.to_value()),
        ]);
        println!("{}", String::from_utf8(canonical::encode(&out)?)?);
    }
    Ok(())
}
