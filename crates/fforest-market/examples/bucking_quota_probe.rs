//! Explicit finite-slate scenarios; no geometry, grade or dispatch authority.
//! cargo run -p fforest-market --example bucking_quota_probe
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
            slate_quota::{
                BuckingQuota, PatternSlate, QuotaLimits, QuotaRequest, optimize_bucking_quotas,
            },
        },
    },
};

fn id(label: &str) -> Digest32 {
    Digest32::derive("bucking-quota-probe-fixture", label.as_bytes())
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
        MethodEditionId::new("fixture-supplied-green-tonnes")?,
        MassGreen::tags(),
    )?;
    let context = BuckingContext {
        condition: WorldConditionId(id("quota-comparison-world")),
        quantities: &quantities,
        money_bases: &bases,
        currency_units: &currencies,
    };
    let quantity = |n| {
        MeasuredQty::from_fraction(
            WideFrac::integer(n),
            MeasUnit(4),
            measurand.clone(),
            &quantities,
        )
    };
    let saw = BuckDestination {
        outlet: MarketNodeId::new("fixture-mill")?,
        product: id("caller-qualified-sawlog"),
    };
    let pulp = BuckDestination {
        outlet: saw.outlet.clone(),
        product: id("caller-qualified-pulp"),
    };
    let mut stems = Vec::new();
    for label in ["stem-A", "stem-B"] {
        let mut arcs = Vec::new();
        for (name, destination, minor) in
            [("sawlog", saw.clone(), 2900), ("pulp", pulp.clone(), 2300)]
        {
            arcs.push(BuckArc::new(
                BuckArcInput {
                    id: id(name),
                    from_mm: 0,
                    to_mm: 1000,
                    destination: Some(destination),
                    quantity: quantity(1)?,
                    netback: Money::from_minor_units(
                        minor,
                        usd.clone(),
                        basis,
                        &bases,
                        &currencies,
                    )?,
                    evidence: proof(&format!("{name}-supplied-qualification-and-economics")),
                },
                &context,
            )?);
        }
        stems.push(SuppliedStem {
            stem: id(label),
            draw: 0,
            weight: Ratio::ONE,
            start_mm: 0,
            terminal_mm: 1000,
            arcs,
            evidence: proof(&format!("{label}-supplied-geometry")),
        });
    }
    let slates: Vec<_> = stems
        .iter()
        .map(|stem| PatternSlate {
            stem,
            paths: vec![vec![id("sawlog")], vec![id("pulp")]],
            evidence: proof("explicit-complete-pattern-slate"),
        })
        .collect();
    let rounding = Rounding {
        rule: RoundingRule::HalfEven,
        scale: 2,
        site: RoundingSiteId::new("bucking.quota.probe.cash")?,
    };
    let unconstrained = optimize_bucking(&stems, &context, DEFAULT_WORK_LIMIT)?;
    let (unconstrained_cash, _) =
        unconstrained.by_draw()[0]
            .optimal
            .to_money(&rounding, &context, DEFAULT_WORK_LIMIT)?;
    for capacity in [0, 1, 2] {
        let quotas = [
            BuckingQuota {
                destination: saw.clone(),
                capacity: quantity(capacity)?,
                evidence: proof("supplied-sawlog-quota"),
            },
            BuckingQuota {
                destination: pulp.clone(),
                capacity: quantity(2)?,
                evidence: proof("supplied-pulp-quota"),
            },
        ];
        let report = optimize_bucking_quotas(
            &QuotaRequest {
                slates: &slates,
                quotas: &quotas,
            },
            &context,
            QuotaLimits::default(),
        )?;
        let draw = &report.by_draw()[0];
        let (cash, _) = draw
            .value()
            .to_money(&rounding, &context, DEFAULT_WORK_LIMIT)?;
        let selected = draw
            .selected()
            .iter()
            .map(|selected| {
                obj([
                    ("stem", selected.pattern().stem().to_value()),
                    (
                        "path",
                        Value::Array(
                            selected
                                .pattern()
                                .arcs()
                                .iter()
                                .map(|arc| arc.source().to_value())
                                .collect(),
                        ),
                    ),
                    ("slate_inputs", selected.slate_inputs().to_value()),
                ])
            })
            .collect();
        let out = obj([
            (
                "scenario",
                Value::str("two supplied stems competing for one shared outlet/product quota"),
            ),
            (
                "scope",
                Value::str(
                    "exact joint optimum over supplied complete-pattern slates; no verified grade or dispatch authority",
                ),
            ),
            ("condition", report.condition().0.to_value()),
            ("sawlog_capacity", capacity.to_value()),
            (
                "unconstrained_minor_units",
                unconstrained_cash.mantissa.to_value(),
            ),
            ("joint_minor_units", cash.mantissa.to_value()),
            ("selected", Value::Array(selected)),
            ("search_nodes", report.search_nodes().to_value()),
            ("evidence", report.evidence().to_value()),
            ("inputs", report.inputs().to_value()),
            ("result", report.digest()?.to_value()),
        ]);
        println!("{}", String::from_utf8(canonical::encode(&out)?)?);
    }
    Ok(())
}
