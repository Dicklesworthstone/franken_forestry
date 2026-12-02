//! Canonical diagnostic records. These are not registered FMT-CAPPROG-1 claims
//! or continuation credentials; no context-free decoder admits a valuation.
use super::{
    Carry, CashDenominator, ExactCashValue, LevValue, RotationCash, RotationSchedule, TerminalCash,
    ValuationEvidence,
};
use fforest_core::{
    canonical::{self, Canonical, Value, obj, variant},
    ids::{Digest32, EvidenceRef},
    money::{MoneyBasis, RateClaim},
};

fn carry(carry: &Carry) -> Value {
    match carry {
        Carry::Excluded => Value::str("Excluded"),
        Carry::Included { annual } => variant(
            "Included",
            obj([
                ("annual", annual.to_value()),
                ("timing", Value::str("EndOfYear")),
            ]),
        ),
    }
}

pub(super) fn denominator(per: &Option<CashDenominator>) -> Value {
    per.as_ref().map_or(Value::Null, |per| {
        let quantity = per.quantity();
        let definition = quantity.unit_definition();
        obj([
            ("measurand", per.measurand().to_value()),
            ("quantity", quantity.value().to_value()),
            ("bases", quantity.bases().to_value()),
            (
                "unit_definition",
                obj([
                    ("id", definition.id.to_value()),
                    ("dimension", definition.dimension.to_value()),
                    ("si", definition.si.to_value()),
                    ("bases", definition.bases.to_value()),
                ]),
            ),
        ])
    })
}

fn evidence_ref(reference: &EvidenceRef) -> Value {
    obj([("digest", reference.digest.to_value())])
}

pub(super) fn inputs(
    schedule: &RotationSchedule,
    ordered: &[&RotationCash],
    rate: &RateClaim,
    basis: &MoneyBasis,
    scale: u8,
    evidence: &ValuationEvidence,
) -> Result<Vec<u8>, canonical::Error> {
    canonical::encode(&obj([
        ("method", Value::str("recurring-cash-lev-v1")),
        ("years", schedule.years.to_value()),
        (
            "cash",
            Value::Array(
                ordered
                    .iter()
                    .map(|cash| {
                        obj([
                            ("year", cash.year.to_value()),
                            ("amount", cash.amount.to_value()),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("carry", carry(&schedule.carry)),
        ("rate", rate.to_value()),
        ("money_basis", basis.to_value()),
        ("accounting_unit_scale", scale.to_value()),
        (
            "provenance",
            obj([
                ("support", evidence.cash_basis.support.to_value()),
                ("per", denominator(&evidence.cash_basis.per)),
                ("cash", evidence_ref(&evidence.cash)),
                ("cash_class", evidence.cash_class.to_value()),
                ("rate", evidence_ref(&evidence.rate)),
                ("rate_class", evidence.rate_class.to_value()),
            ]),
        ),
    ]))
}

pub(super) fn exact_cash(value: &ExactCashValue) -> Value {
    obj([
        ("support", value.cash_basis.support.to_value()),
        ("per", denominator(&value.cash_basis.per)),
        ("unit", value.unit.to_value()),
        ("basis", value.basis.to_value()),
        ("scale", value.scale.to_value()),
        (
            "exact_major_units",
            canonical::hex_bytes(&value.value.to_bytes()),
        ),
    ])
}

impl LevValue {
    pub fn p8_bytes(&self) -> Result<Vec<u8>, canonical::Error> {
        canonical::encode(&obj([
            ("method", Value::str("recurring-cash-lev-v1")),
            ("label", Value::str("cash identity; not an appraisal")),
            ("inputs", self.inputs.to_value()),
            ("input_data", canonical::decode(&self.input_bytes)?),
            ("evidence", self.evidence.to_value()),
            (
                "terminal_cash",
                canonical::hex_bytes(&self.terminal_cash.to_bytes()),
            ),
            (
                "cycle_denominator",
                canonical::hex_bytes(&self.cycle_denominator.to_bytes()),
            ),
            (
                "capitalized_carry",
                canonical::hex_bytes(&self.capitalized_carry.to_bytes()),
            ),
            ("value", exact_cash(&self.value)),
            ("work_limit", self.work_limit.to_value()),
            ("work_used", self.work_used.to_value()),
        ]))
    }
    pub fn digest(&self) -> Result<Digest32, canonical::Error> {
        Ok(Digest32::derive(
            "fforest-market/value/lev-result-v1",
            &self.p8_bytes()?,
        ))
    }
}

impl TerminalCash {
    pub fn p8_bytes(&self) -> Result<Vec<u8>, canonical::Error> {
        canonical::encode(&obj([
            ("method", Value::str("terminal-cash-to-match-v1")),
            (
                "label",
                Value::str("additional terminal cash on every rotation; not an appraisal"),
            ),
            ("candidate", self.candidate.to_value()),
            ("target", self.target.to_value()),
            ("years", self.years.to_value()),
            ("evidence", self.evidence.to_value()),
            ("amount", exact_cash(&self.amount)),
            ("work_limit", self.work_limit.to_value()),
            ("work_used", self.work_used.to_value()),
        ]))
    }
    pub fn digest(&self) -> Result<Digest32, canonical::Error> {
        Ok(Digest32::derive(
            "fforest-market/value/terminal-cash-result-v1",
            &self.p8_bytes()?,
        ))
    }
}
