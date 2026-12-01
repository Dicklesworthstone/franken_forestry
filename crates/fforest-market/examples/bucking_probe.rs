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
            BuckArc, BuckArcInput, BuckDestination, BuckQuota, BuckingContext, QuotaOutcome,
            SuppliedStem, optimize_bucking, optimize_bucking_with_quotas,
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
    let saw = BuckDestination {
        outlet: MarketNodeId::new("fixture-mill")?,
        product: id("sawlog"),
    };
    let one =
        MeasuredQty::from_fraction(WideFrac::integer(1), MeasUnit(4), measurand, &quantities)?;
    let mut alternatives = Vec::new();
    for (name, destination, price) in [
        ("sawlog", saw.clone(), 2900),
        (
            "pulp",
            BuckDestination {
                product: id("pulp"),
                ..saw.clone()
            },
            2300,
        ),
    ] {
        alternatives.push(BuckArc::new(
            BuckArcInput {
                id: id(name),
                from_mm: 0,
                to_mm: 1,
                destination: Some(destination),
                quantity: one.clone(),
                netback: Money::from_minor_units(price, usd.clone(), basis, &bases, &currencies)?,
                evidence: proof("supplied-alternatives"),
            },
            &context,
        )?);
    }
    let stems = ["stem-one", "stem-two"].map(|name| SuppliedStem {
        stem: id(name),
        draw: 0,
        weight: Ratio::ONE,
        start_mm: 0,
        terminal_mm: 1,
        arcs: alternatives.clone(),
        evidence: proof("supplied-stems"),
    });
    let quota = BuckQuota {
        destination: saw,
        capacity: one,
        evidence: proof("sawlog-cap"),
    };
    let reports = optimize_bucking_with_quotas(&stems, &[quota], &context, DEFAULT_WORK_LIMIT)?;
    let QuotaOutcome::Optimal {
        patterns, value, ..
    } = &reports[0].outcome
    else {
        return Err("two-stem quota fixture must be feasible".into());
    };
    let (cash, _) = value.to_money(&rounding, &context, DEFAULT_WORK_LIMIT)?;
    let pattern_ids = patterns
        .iter()
        .map(|pattern| pattern.digest().map(|digest| digest.to_value()))
        .collect::<Result<Vec<_>, _>>()?;
    let out = obj([
        ("scenario", Value::str("two-stems-one-sawlog-unit")),
        ("joint_minor_units", cash.mantissa.to_value()),
        ("inputs", reports[0].inputs.to_value()),
        ("patterns", Value::Array(pattern_ids)),
    ]);
    println!("{}", String::from_utf8(canonical::encode(&out)?)?);
    Ok(())
}
