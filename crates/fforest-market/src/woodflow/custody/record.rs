//! Bounded canonical diagnostics; these are not FMT-LOT-1 admission receipts.
use super::*;
use fforest_core::canonical::{Value, obj, variant};

#[derive(Default)]
struct Budget {
    used: usize,
}
impl Budget {
    fn value(&mut self, value: Value) -> Result<Value, HaulError> {
        self.charge(canonical::encode(&value)?.len())?;
        Ok(value)
    }
    fn charge(&mut self, count: usize) -> Result<(), HaulError> {
        self.used = self
            .used
            .checked_add(count)
            .filter(|n| *n <= MAX_CUSTODY_RECORD_BYTES)
            .ok_or_else(|| limit("custody.record"))?;
        Ok(())
    }
}
fn encode(value: Value) -> Result<Vec<u8>, HaulError> {
    let bytes = canonical::encode(&value)?;
    if bytes.len() > MAX_CUSTODY_RECORD_BYTES {
        return Err(limit("custody.record"));
    }
    Ok(bytes)
}
fn quantity(value: &MeasuredQty) -> Value {
    let definition = value.unit_definition();
    obj([
        ("measurand", value.measurand().to_value()),
        (
            "unit_definition",
            obj([
                ("id", definition.id.to_value()),
                ("dimension", definition.dimension.to_value()),
                ("si", definition.si.to_value()),
                ("bases", definition.bases.to_value()),
            ]),
        ),
        (
            "exact_fraction",
            canonical::hex_bytes(&value.fraction().to_bytes()),
        ),
    ])
}
fn evidence(value: &HaulEvidence) -> Value {
    obj([
        ("source", value.source.digest.to_value()),
        ("class", value.class.to_value()),
    ])
}
fn stage(value: CustodyStage) -> Value {
    Value::str(match value {
        CustodyStage::Landing => "Landing",
        CustodyStage::Yard => "Yard",
        CustodyStage::MillYard => "MillYard",
    })
}
fn location(value: &CustodyLocation) -> Value {
    obj([
        ("node", value.node.to_value()),
        ("stage", stage(value.stage)),
    ])
}
fn context(value: &CustodyContext) -> Value {
    obj([
        ("world", value.world.to_value()),
        ("coordinate", quantity(&value.coordinate)),
    ])
}
fn cohort(value: &CustodyCohort) -> Value {
    obj([
        ("origin", value.origin.to_value()),
        ("quantity", quantity(&value.quantity)),
        ("cut_at", value.cut_at.to_value()),
        ("created_at", value.created_at.to_value()),
        ("available_at", value.available_at.to_value()),
        ("source", evidence(&value.source)),
    ])
}
fn lot(value: &CustodyLot, budget: &mut Budget) -> Result<Value, HaulError> {
    let mut cohorts = Vec::with_capacity(value.cohorts.len());
    for row in &value.cohorts {
        cohorts.push(budget.value(cohort(row))?);
    }
    // Cohorts dominate the variable-size payload. Other definitions are
    // included as a separately charged record, with no unbounded duplication.
    let metadata = obj([
        ("id", value.id.to_value()),
        ("world", value.world.to_value()),
        ("product", value.product.to_value()),
        ("quantity", quantity(&value.quantity)),
        ("location", location(&value.location)),
        ("created_at", value.created_at.to_value()),
        ("state_valid_from", value.state_valid_from.to_value()),
        ("tickets", value.tickets.to_value()),
        ("evidence", value.evidence.to_value()),
    ]);
    budget.charge(canonical::encode(&metadata)?.len())?;
    Ok(obj([
        ("id", value.id.to_value()),
        ("world", value.world.to_value()),
        ("product", value.product.to_value()),
        ("quantity", quantity(&value.quantity)),
        ("location", location(&value.location)),
        ("created_at", value.created_at.to_value()),
        ("state_valid_from", value.state_valid_from.to_value()),
        ("cohorts", Value::Array(cohorts)),
        ("tickets", value.tickets.to_value()),
        ("evidence", value.evidence.to_value()),
    ]))
}
fn route(value: &CustodyRoute) -> Value {
    obj([
        ("digest", value.digest.to_value()),
        ("from", value.from.to_value()),
        ("to", value.to.to_value()),
        ("source", evidence(&value.evidence)),
    ])
}
fn disposal(value: CustodyDisposalKind) -> Value {
    Value::str(match value {
        CustodyDisposalKind::SalvageSale => "SalvageSale",
        CustodyDisposalKind::PermittedBurnOrLeave => "PermittedBurnOrLeave",
        CustodyDisposalKind::Casualty => "Casualty",
    })
}
fn rejection(value: CustodyRejectReason) -> Value {
    Value::str(match value {
        CustodyRejectReason::SpecMismatch => "SpecMismatch",
        CustodyRejectReason::Defect => "Defect",
        CustodyRejectReason::Stain => "Stain",
        CustodyRejectReason::QuotaFull => "QuotaFull",
        CustodyRejectReason::GateClosed => "GateClosed",
    })
}
fn action(value: &CustodyAction, budget: &mut Budget) -> Result<Value, HaulError> {
    Ok(match value {
        CustodyAction::Move {
            lot,
            to,
            route: path,
        } => variant(
            "Move",
            obj([
                ("lot", lot.to_value()),
                ("to", location(to)),
                ("route", route(path)),
            ]),
        ),
        CustodyAction::Split { lot, children } => {
            let mut ordered: Vec<_> = children.iter().collect();
            ordered.sort_by_key(|child| child.id);
            let mut rows = Vec::with_capacity(ordered.len());
            for child in ordered {
                let cohorts = if let Some(cohorts) = &child.cohorts {
                    let mut ordered: Vec<_> = cohorts.iter().collect();
                    ordered.sort_by_key(|row| row.origin);
                    let mut rows = Vec::with_capacity(ordered.len());
                    for row in ordered {
                        rows.push(budget.value(obj([
                            ("origin", row.origin.to_value()),
                            ("quantity", quantity(&row.quantity)),
                        ]))?);
                    }
                    Value::Array(rows)
                } else {
                    Value::Null
                };
                let metadata = obj([
                    ("id", child.id.to_value()),
                    ("quantity", quantity(&child.quantity)),
                ]);
                budget.charge(canonical::encode(&metadata)?.len())?;
                rows.push(obj([
                    ("id", child.id.to_value()),
                    ("quantity", quantity(&child.quantity)),
                    ("cohorts", cohorts),
                ]));
            }
            variant(
                "Split",
                obj([("lot", lot.to_value()), ("children", Value::Array(rows))]),
            )
        }
        CustodyAction::Merge { lots, out } => {
            let mut ordered = lots.clone();
            ordered.sort();
            variant(
                "Merge",
                obj([("lots", ordered.to_value()), ("out", out.to_value())]),
            )
        }
        CustodyAction::Scale { lot, ticket } => variant(
            "Scale",
            obj([("lot", lot.to_value()), ("ticket", ticket.to_value())]),
        ),
        CustodyAction::Reject { lot, reason } => variant(
            "Reject",
            obj([("lot", lot.to_value()), ("reason", rejection(*reason))]),
        ),
        CustodyAction::AcceptedDelivery {
            lot,
            route: path,
            acceptance,
        } => variant(
            "AcceptedDelivery",
            obj([
                ("lot", lot.to_value()),
                ("route", route(path)),
                ("acceptance", evidence(acceptance)),
            ]),
        ),
        CustodyAction::Dispose {
            lot,
            kind,
            route: path,
        } => variant(
            "Dispose",
            obj([
                ("lot", lot.to_value()),
                ("kind", disposal(*kind)),
                ("route", route(path)),
            ]),
        ),
    })
}
fn event(value: &CustodyEvent, budget: &mut Budget) -> Result<Value, HaulError> {
    let action = action(&value.action, budget)?;
    // The additional charge for the complete action is conservative: nested
    // arrays were already bounded before their parent Value was constructed.
    budget.value(obj([
        ("id", value.id.to_value()),
        ("world", value.world.to_value()),
        ("at", value.at.to_value()),
        ("available_at", value.available_at.to_value()),
        ("source", evidence(&value.evidence)),
        ("action", action),
    ]))
}
fn exit(value: &CustodyExit, budget: &mut Budget) -> Result<Value, HaulError> {
    let kind = match value.kind {
        CustodyExitKind::Delivered => Value::str("Delivered"),
        CustodyExitKind::Disposed(kind) => variant("Disposed", disposal(kind)),
    };
    budget.charge(
        canonical::encode(&obj([
            ("event", value.event.to_value()),
            ("at", value.at.to_value()),
            ("kind", kind.clone()),
            ("route", route(&value.route)),
            (
                "acceptance",
                value.acceptance.as_ref().map_or(Value::Null, evidence),
            ),
        ]))?
        .len(),
    )?;
    Ok(obj([
        ("lot", lot(&value.lot, budget)?),
        ("event", value.event.to_value()),
        ("at", value.at.to_value()),
        ("kind", kind),
        ("route", route(&value.route)),
        (
            "acceptance",
            value.acceptance.as_ref().map_or(Value::Null, evidence),
        ),
    ]))
}
pub(super) fn opening_preflight(lots: &[CustodyLot]) -> Result<(), HaulError> {
    let mut budget = Budget::default();
    for value in lots {
        // The opening state retains both source records and active stock.
        // Bound that duplication before cloning the supplied roster.
        let bytes = value.p8_bytes()?;
        budget.charge(
            bytes
                .len()
                .checked_mul(2)
                .ok_or_else(|| limit("custody.opening"))?,
        )?;
    }
    Ok(())
}
pub(super) fn batch(value: &CustodyBatch) -> Result<Vec<u8>, HaulError> {
    let mut budget = Budget::default();
    let mut rows = Vec::with_capacity(value.events.len());
    for row in &value.events {
        rows.push(event(row, &mut budget)?);
    }
    encode(obj([
        ("version", 1_u8.to_value()),
        ("method", Value::str("custody-batch-v1")),
        ("world", value.world.to_value()),
        ("through", value.through.to_value()),
        ("as_of", value.as_of.to_value()),
        ("events", Value::Array(rows)),
    ]))
}
impl CustodyLot {
    pub fn p8_bytes(&self) -> Result<Vec<u8>, HaulError> {
        encode(obj([
            ("version", 1_u8.to_value()),
            ("method", Value::str("supplied-custody-lot-v1")),
            ("lot", lot(self, &mut Budget::default())?),
        ]))
    }
    pub fn digest(&self) -> Result<Digest32, HaulError> {
        Ok(Digest32::derive(
            "fforest-market/woodflow/custody-lot-v1",
            &self.p8_bytes()?,
        ))
    }
}
impl CustodyState {
    pub fn p8_bytes(&self) -> Result<Vec<u8>, HaulError> {
        let mut budget = Budget::default();
        let mut origins = Vec::new();
        let mut active = Vec::new();
        let mut history = Vec::new();
        let mut exits = Vec::new();
        for row in self.origins.values() {
            origins.push(lot(row, &mut budget)?);
        }
        for row in self.active.values() {
            active.push(lot(row, &mut budget)?);
        }
        for row in &self.history {
            history.push(event(row, &mut budget)?);
        }
        for row in &self.exits {
            exits.push(exit(row, &mut budget)?);
        }
        // Existing supplied openings and receive_harvest_custody snapshots keep
        // their exact v1 bytes. The additional stock-admission history selects
        // v2; mixed histories retain both receipts through later replay.
        let has_harvests = !self.harvest_admissions.is_empty();
        let mut fields = vec![
            (
                "version",
                (if has_harvests { 2_u8 } else { 1_u8 }).to_value(),
            ),
            (
                "method",
                Value::str(if has_harvests {
                    "supplied-custody-state-v2"
                } else {
                    "supplied-custody-state-v1"
                }),
            ),
            (
                "label",
                Value::str(
                    "supplied physical replay; no ownership, access, acceptance or disposal authority",
                ),
            ),
            ("context", context(&self.context)),
            ("at", self.at.to_value()),
            ("as_of", self.as_of.to_value()),
            ("origins", Value::Array(origins)),
            ("active", Value::Array(active)),
            ("seen_lots", self.seen_lots.to_value()),
            ("seen_events", self.seen_events.to_value()),
            ("history", Value::Array(history)),
            ("exits", Value::Array(exits)),
            ("evidence", self.evidence.to_value()),
        ];
        if !self.harvest_receipts.is_empty() {
            let mut receipts = Vec::new();
            for receipt in self.harvest_receipts.values() {
                receipts.push(budget.value(canonical::decode(&receipt.bytes)?)?);
            }
            fields.push(("harvest_receipts", Value::Array(receipts)));
        }
        if has_harvests {
            let mut admissions = Vec::with_capacity(self.harvest_admissions.len());
            for receipt in self.harvest_admissions.values() {
                budget.charge(receipt.p8_bytes().len())?;
                admissions.push(canonical::decode(receipt.p8_bytes())?);
            }
            fields.push(("harvest_admissions", Value::Array(admissions)));
        }
        encode(obj(fields))
    }
    pub fn digest(&self) -> Result<Digest32, HaulError> {
        Ok(Digest32::derive(
            if self.harvest_admissions.is_empty() {
                "fforest-market/woodflow/custody-state-v1"
            } else {
                "fforest-market/woodflow/custody-state-v2"
            },
            &self.p8_bytes()?,
        ))
    }
}
fn balance(value: &CustodyBalance) -> Value {
    obj([
        ("product", value.product.to_value()),
        ("opening", quantity(&value.opening)),
        ("delivered", quantity(&value.delivered)),
        ("disposed", quantity(&value.disposed)),
        ("closing", quantity(&value.closing)),
    ])
}
impl CustodyTransition {
    pub fn p8_bytes(&self) -> Result<Vec<u8>, HaulError> {
        let next = self.next.p8_bytes()?;
        let mut budget = Budget::default();
        budget.charge(next.len())?;
        budget.charge(self.input_bytes.len())?;
        encode(obj([
            ("version", 1_u8.to_value()),
            ("method", Value::str("custody-transition-v1")),
            ("opening", self.opening.to_value()),
            ("input", self.input.to_value()),
            ("input_data", canonical::decode(&self.input_bytes)?),
            ("next_state", canonical::decode(&next)?),
            (
                "balances",
                Value::Array(self.balances.iter().map(balance).collect()),
            ),
            ("opening_quantity", quantity(&self.opening_quantity)),
            ("delivered", quantity(&self.delivered)),
            ("disposed", quantity(&self.disposed)),
            ("closing_quantity", quantity(&self.closing_quantity)),
        ]))
    }
    pub fn digest(&self) -> Result<Digest32, HaulError> {
        Ok(Digest32::derive(
            "fforest-market/woodflow/custody-transition-v1",
            &self.p8_bytes()?,
        ))
    }
}
