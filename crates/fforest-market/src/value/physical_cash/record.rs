use super::*;
use fforest_core::canonical::obj;

#[allow(clippy::too_many_arguments)]
pub(super) fn inputs(
    request: &PhysicalCashRequest<'_>,
    cuts: &[&CutSale<'_>],
    costs: &[&ActionCost],
    carry_rows: &[&IntervalCarry],
    physical: Value,
    context: &MarketContext<'_>,
    rounding: &Rounding,
) -> Result<Vec<u8>, ValuationError> {
    let mut bytes_used = request.regime.p8_bytes().len();
    let mut sales = Vec::with_capacity(cuts.len());
    for cut in cuts {
        bytes_used = bytes_used.saturating_add(cut.harvest.inputs_p8().len());
        if bytes_used > MAX_CASH_INPUT_BYTES {
            return Err(limit("retained physical and merchandising inputs"));
        }
        let mut prices: Vec<_> = cut.owner_prices.iter().collect();
        prices.sort_by_key(|p| p.product);
        let mut settlements = cut.settlements.to_vec();
        settlements.sort_by_key(|p| p.at);
        sales.push(obj([
            ("event", cut.event.to_value()),
            ("harvest", cut.harvest.digest().to_value()),
            (
                "harvest_inputs",
                canonical::decode(cut.harvest.inputs_p8())?,
            ),
            ("source", source(cut.source)),
            (
                "owner_prices",
                Value::Array(
                    prices
                        .into_iter()
                        .map(|p| price(p, context))
                        .collect::<Result<_, _>>()?,
                ),
            ),
            (
                "settlements",
                Value::Array(
                    settlements
                        .iter()
                        .map(|p| obj([("at", p.at.to_value()), ("share", p.share.to_value())]))
                        .collect(),
                ),
            ),
        ]));
    }
    bounded(
        &obj([
            ("method", Value::str("physical-scenario-owner-cash-v1")),
            (
                "scope",
                Value::str(
                    "supplied scenario proceeds; no invoice, actual receipt, title or continuation inference",
                ),
            ),
            ("regime", request.regime.digest().to_value()),
            ("physical_known_at", request.regime.as_known_at().to_value()),
            ("physical_record", physical),
            ("cash_support", request.cash_basis.support.to_value()),
            ("cash_per", Value::Null),
            (
                "stand_acres",
                quantity_record(request.stand_acres, context.quantities).map_err(product_error)?,
            ),
            ("money_unit", request.money_template.unit.to_value()),
            (
                "money_scale",
                context
                    .currency_units
                    .scale(&request.money_template.unit)?
                    .to_value(),
            ),
            (
                "money_basis",
                context
                    .money_bases
                    .get(request.money_template.basis)?
                    .to_value(),
            ),
            ("condition", request.condition.0.to_value()),
            ("scenario_draw", request.draw.to_value()),
            ("source", source(request.source)),
            ("as_known_at", request.as_known_at.to_value()),
            ("horizon_end", request.horizon_end.to_value()),
            ("rounding", rounding.to_value()),
            (
                "payment_allocation",
                Value::str(
                    "HalfEven cumulative shares of rounded aggregate gross; consecutive differences",
                ),
            ),
            ("cuts", Value::Array(sales)),
            (
                "action_costs",
                Value::Array(
                    costs
                        .iter()
                        .map(|c| {
                            obj([
                                ("event", c.event.to_value()),
                                ("at", c.at.to_value()),
                                ("amount", c.amount.to_value()),
                                ("source", source(&c.source)),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "carry",
                match &request.carry {
                    PhysicalCarry::Excluded { source: input } => obj([("Excluded", source(input))]),
                    PhysicalCarry::Included(_) => obj([(
                        "Included",
                        Value::Array(
                            carry_rows
                                .iter()
                                .map(|c| {
                                    obj([
                                        ("from", c.from.to_value()),
                                        ("to", c.to.to_value()),
                                        ("amount", c.amount.to_value()),
                                        ("source", source(&c.source)),
                                    ])
                                })
                                .collect(),
                        ),
                    )]),
                },
            ),
        ]),
        MAX_CASH_INPUT_BYTES,
    )
}

pub(super) fn result(value: &PhysicalCashProjection) -> Result<Vec<u8>, ValuationError> {
    bounded(
        &obj([
            ("method", Value::str("physical-scenario-owner-cash-v1")),
            ("calibration", Value::str("NotCalibrated")),
            ("inputs", value.inputs.to_value()),
            ("input_data", canonical::decode(&value.input_bytes)?),
            (
                "cuts",
                Value::Array(
                    value
                        .cuts
                        .iter()
                        .map(|cut| {
                            obj([
                                ("event", cut.event.to_value()),
                                ("cut_at", cut.cut_at.to_value()),
                                ("harvest", cut.harvest.to_value()),
                                (
                                    "products",
                                    Value::Array(
                                        cut.products
                                            .iter()
                                            .map(|p| {
                                                obj([
                                                    ("product", p.product.to_value()),
                                                    ("quantity", fraction(p.quantity.fraction())),
                                                    (
                                                        "exact_owner_proceeds",
                                                        fraction(&p.exact_proceeds),
                                                    ),
                                                    ("price_source", source(&p.price.source)),
                                                    ("evidence", p.evidence.to_value()),
                                                ])
                                            })
                                            .collect(),
                                    ),
                                ),
                                ("aggregate_sale", cut.gross.to_value()),
                                ("sale_rounding", cut.rounding.to_value()),
                                (
                                    "payments",
                                    Value::Array(
                                        cut.payments
                                            .iter()
                                            .map(|p| {
                                                obj([
                                                    ("at", p.at.to_value()),
                                                    ("share", p.share.to_value()),
                                                    ("amount", p.amount.to_value()),
                                                    (
                                                        "cumulative_rounding",
                                                        p.cumulative_rounding.to_value(),
                                                    ),
                                                ])
                                            })
                                            .collect(),
                                    ),
                                ),
                                ("evidence", cut.evidence.to_value()),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "cash",
                Value::Array(
                    value
                        .cash
                        .lines()
                        .iter()
                        .map(|line| {
                            obj([
                                ("at", line.cash.settlement_at.to_value()),
                                ("amount", line.cash.amount.to_value()),
                                ("available_at", line.available_at.to_value()),
                                ("source", line.source.reference.digest.to_value()),
                                ("evidence", line.source.class.to_value()),
                                (
                                    "tag",
                                    match line.tag {
                                        CashTag::Scenario { draw } => {
                                            obj([("Scenario", draw.to_value())])
                                        }
                                        CashTag::Realized { .. } => {
                                            unreachable!("projection only creates scenario cash")
                                        }
                                    },
                                ),
                                (
                                    "purpose",
                                    Value::str(if line.purpose == CashPurpose::Carry {
                                        "Carry"
                                    } else {
                                        "Operating"
                                    }),
                                ),
                            ])
                        })
                        .collect(),
                ),
            ),
            ("evidence", value.evidence.to_value()),
            ("work_used", value.work_used.to_value()),
        ]),
        MAX_CASH_RECORD_BYTES,
    )
}
fn price(p: &ProductOwnerPrice, context: &MarketContext<'_>) -> Result<Value, ValuationError> {
    Ok(obj([
        ("product", p.product.to_value()),
        ("amount", p.amount.to_value()),
        (
            "per",
            quantity_record(&p.per, context.quantities).map_err(product_error)?,
        ),
        ("source", source(&p.source)),
    ]))
}
fn source(source: &ProjectionSource) -> Value {
    obj([
        ("reference", source.reference.digest.to_value()),
        ("class", source.class.to_value()),
        ("available_at", source.available_at.to_value()),
    ])
}
fn fraction(value: &WideFrac) -> Value {
    canonical::hex_bytes(&value.to_bytes())
}
fn bounded(value: &Value, maximum: usize) -> Result<Vec<u8>, ValuationError> {
    let bytes = canonical::encode(value)?;
    if bytes.len() > maximum {
        return Err(limit("canonical projection bytes"));
    }
    Ok(bytes)
}
