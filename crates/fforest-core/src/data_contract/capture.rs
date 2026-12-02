//! Checked owner-capture identities (§20.3, the ValueBridge part of BD-700).
//! These data-only records validate accounting, not physical claims, contract
//! authority, source evidence, accounting-unit admission or actual payment.

use crate::{
    canonical::{self, Canonical, Error, Value, obj, require_fields},
    ids::{ClaimRef, Digest32},
    money::Money,
    refusal::{self, Refusal},
    units::EvidenceClass,
};

const MAX_BYTES: usize = 65_536;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CaptureParty {
    Landowner,
    Logger,
    Hauler,
    Mill,
    Buyer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureMechanism {
    FixedStumpage,
    DeliveredSale,
    CompetitiveBid,
    QualityRevelation,
    ContingentIndex,
    SharingContract,
    MillPartnership,
    Integration,
}

macro_rules! tags {
    ($ty:ident, $($v:ident),+ $(,)?) => {
        impl Canonical for $ty {
            fn to_value(&self) -> Value { Value::str(match self { $(Self::$v => stringify!($v),)+ }) }
            fn from_value(v: &Value) -> Result<Self, Error> {
                match v.as_str() { $(Some(stringify!($v)) => Ok(Self::$v),)+ _ => Err(Error::new(0, concat!("invalid ", stringify!($ty)))) }
            }
        }
    };
}
tags!(CaptureParty, Landowner, Logger, Hauler, Mill, Buyer);
tags!(
    CaptureMechanism,
    FixedStumpage,
    DeliveredSale,
    CompetitiveBid,
    QualityRevelation,
    ContingentIndex,
    SharingContract,
    MillPartnership,
    Integration
);

/// Signed changes relative to the named baseline. Negative amounts explicitly
/// represent avoided costs; they are never silently clamped to zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaptureCosts {
    pub implementation: Money,
    pub transaction: Money,
    pub working_capital: Money,
    pub financing: Money,
    pub inventory_exposure: Money,
    pub counterparty_risk: Money,
}
impl CaptureCosts {
    pub fn amounts(&self) -> [&Money; 6] {
        [
            &self.implementation,
            &self.transaction,
            &self.working_capital,
            &self.financing,
            &self.inventory_exposure,
            &self.counterparty_risk,
        ]
    }
}

/// Untrusted inputs. The checked output has no mutable field access.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueBridgeInput {
    pub baseline: Digest32,
    pub mechanism: CaptureMechanism,
    pub physical: ClaimRef,
    pub total_surplus: Money,
    pub owner_allocation: Money,
    pub owner_cash: Money,
    pub costs_and_risk: CaptureCosts,
    pub net_after_costs_and_risk: Money,
    pub party_splits: Vec<(CaptureParty, Money)>,
    pub capture_evidence: EvidenceClass,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueBridge {
    data: ValueBridgeInput,
}

fn refuse(n: u16, field: impl Into<String>) -> Refusal {
    Refusal::at(refusal::code(n), field).expect("completed refusal and valid locator")
}
fn sum(values: impl IntoIterator<Item = i128>, field: &str) -> Result<i128, Refusal> {
    values.into_iter().try_fold(0_i128, |a, b| {
        a.checked_add(b).ok_or_else(|| refuse(111, field))
    })
}
fn equal(actual: i128, expected: i128, field: &str) -> Result<(), Refusal> {
    if actual == expected {
        return Ok(());
    }
    let residual = actual
        .checked_sub(expected)
        .ok_or_else(|| refuse(111, field))?;
    Err(refuse(
        101,
        format!("value_bridge.{field}.residual_minor={residual}"),
    ))
}
fn check_money(value: &Money, template: &Money) -> Result<(), Refusal> {
    if value.unit.code != template.unit.code {
        return Err(refuse(116, "value_bridge.currency"));
    }
    if value.unit != template.unit || value.basis != template.basis {
        return Err(refuse(115, "value_bridge.money_basis"));
    }
    if value.unit.code.len() > 4096 {
        return Err(refuse(242, "value_bridge.unit_size"));
    }
    Money::from_value(&value.to_value()).map_err(|_| refuse(218, "value_bridge.money"))?;
    Ok(())
}
impl ValueBridge {
    /// Sort a duplicate-free party roster and check every exact minor-unit
    /// identity. No arithmetic uses floating point or inferred currency scales.
    pub fn new(mut data: ValueBridgeInput) -> Result<Self, Refusal> {
        if data.party_splits.len() > 5 {
            return Err(refuse(101, "value_bridge.party_splits.duplicate_party"));
        }
        data.party_splits.sort_by_key(|(party, _)| *party);
        Self::checked(data, false)
    }
    fn checked(data: ValueBridgeInput, wire: bool) -> Result<Self, Refusal> {
        if data.party_splits.len() > 5 {
            return Err(refuse(101, "value_bridge.party_splits.duplicate_party"));
        }
        for pair in data.party_splits.windows(2) {
            if pair[0].0 == pair[1].0 {
                return Err(refuse(101, "value_bridge.party_splits.duplicate_party"));
            }
            if pair[0].0 > pair[1].0 {
                return Err(refuse(
                    if wire { 218 } else { 101 },
                    "value_bridge.party_splits.order",
                ));
            }
        }
        for m in [
            &data.total_surplus,
            &data.owner_allocation,
            &data.owner_cash,
            &data.net_after_costs_and_risk,
        ]
        .into_iter()
        .chain(data.costs_and_risk.amounts())
        .chain(data.party_splits.iter().map(|(_, m)| m))
        {
            check_money(m, &data.total_surplus)?;
        }
        equal(
            sum(
                data.party_splits.iter().map(|(_, m)| m.mantissa),
                "value_bridge.party_sum",
            )?,
            data.total_surplus.mantissa,
            "party_sum",
        )?;
        equal(
            data.party_splits
                .iter()
                .find(|(p, _)| *p == CaptureParty::Landowner)
                .map_or(0, |(_, m)| m.mantissa),
            data.owner_allocation.mantissa,
            "owner_allocation",
        )?;
        let costs = sum(
            data.costs_and_risk
                .amounts()
                .into_iter()
                .map(|m| m.mantissa),
            "value_bridge.cost_sum",
        )?;
        let net = data
            .owner_cash
            .mantissa
            .checked_sub(costs)
            .ok_or_else(|| refuse(111, "value_bridge.net"))?;
        equal(net, data.net_after_costs_and_risk.mantissa, "net")?;
        Ok(Self { data })
    }
    /// Strict P-8 decode retains structured refusal codes, including a
    /// numerical residual for identity failure. Wire parties are never sorted.
    pub fn from_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        if bytes.len() > MAX_BYTES {
            return Err(refuse(242, "value_bridge.bytes"));
        }
        let value = canonical::decode(bytes).map_err(|_| refuse(218, "value_bridge.p8"))?;
        if value
            .get("party_splits")
            .and_then(Value::as_array)
            .is_some_and(|p| p.len() > 5)
        {
            return Err(refuse(101, "value_bridge.party_splits.duplicate_party"));
        }
        let data = read_input(&value).map_err(|_| refuse(218, "value_bridge.fields"))?;
        let out = Self::checked(data, true)?;
        if canonical::encode(&out.to_value()).map_err(|_| refuse(218, "value_bridge.p8"))? != bytes
        {
            return Err(refuse(218, "value_bridge.canonical"));
        }
        Ok(out)
    }
    pub fn baseline(&self) -> Digest32 {
        self.data.baseline
    }
    pub fn mechanism(&self) -> CaptureMechanism {
        self.data.mechanism
    }
    pub fn physical(&self) -> ClaimRef {
        self.data.physical
    }
    pub fn total_surplus(&self) -> &Money {
        &self.data.total_surplus
    }
    pub fn owner_allocation(&self) -> &Money {
        &self.data.owner_allocation
    }
    pub fn owner_cash(&self) -> &Money {
        &self.data.owner_cash
    }
    pub fn costs_and_risk(&self) -> &CaptureCosts {
        &self.data.costs_and_risk
    }
    pub fn net_after_costs_and_risk(&self) -> &Money {
        &self.data.net_after_costs_and_risk
    }
    pub fn party_splits(&self) -> &[(CaptureParty, Money)] {
        &self.data.party_splits
    }
    pub fn capture_evidence(&self) -> &EvidenceClass {
        &self.data.capture_evidence
    }
}
fn read<T: Canonical>(v: &Value, key: &str) -> Result<T, Error> {
    T::from_value(
        v.get(key)
            .ok_or_else(|| Error::new(0, format!("missing {key}")))?,
    )
}
impl Canonical for CaptureCosts {
    fn to_value(&self) -> Value {
        obj([
            ("implementation", self.implementation.to_value()),
            ("transaction", self.transaction.to_value()),
            ("working_capital", self.working_capital.to_value()),
            ("financing", self.financing.to_value()),
            ("inventory_exposure", self.inventory_exposure.to_value()),
            ("counterparty_risk", self.counterparty_risk.to_value()),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(
            v,
            &[
                "implementation",
                "transaction",
                "working_capital",
                "financing",
                "inventory_exposure",
                "counterparty_risk",
            ],
        )?;
        Ok(Self {
            implementation: read(v, "implementation")?,
            transaction: read(v, "transaction")?,
            working_capital: read(v, "working_capital")?,
            financing: read(v, "financing")?,
            inventory_exposure: read(v, "inventory_exposure")?,
            counterparty_risk: read(v, "counterparty_risk")?,
        })
    }
}
fn read_input(v: &Value) -> Result<ValueBridgeInput, Error> {
    require_fields(
        v,
        &[
            "baseline",
            "mechanism",
            "physical",
            "total_surplus",
            "owner_allocation",
            "owner_cash",
            "costs_and_risk",
            "net_after_costs_and_risk",
            "party_splits",
            "capture_evidence",
        ],
    )?;
    let rows = v
        .get("party_splits")
        .and_then(Value::as_array)
        .ok_or_else(|| Error::new(0, "party_splits must be an array"))?;
    if rows.len() > 5 {
        return Err(Error::new(0, "FFOREST-REF-101: too many capture parties"));
    }
    let party_splits = rows
        .iter()
        .map(|r| {
            let pair = r
                .as_array()
                .filter(|p| p.len() == 2)
                .ok_or_else(|| Error::new(0, "expected party/amount pair"))?;
            Ok((
                CaptureParty::from_value(&pair[0])?,
                Money::from_value(&pair[1])?,
            ))
        })
        .collect::<Result<Vec<_>, Error>>()?;
    Ok(ValueBridgeInput {
        baseline: read(v, "baseline")?,
        mechanism: read(v, "mechanism")?,
        physical: read(v, "physical")?,
        total_surplus: read(v, "total_surplus")?,
        owner_allocation: read(v, "owner_allocation")?,
        owner_cash: read(v, "owner_cash")?,
        costs_and_risk: read(v, "costs_and_risk")?,
        net_after_costs_and_risk: read(v, "net_after_costs_and_risk")?,
        party_splits,
        capture_evidence: read(v, "capture_evidence")?,
    })
}
impl Canonical for ValueBridge {
    fn to_value(&self) -> Value {
        let d = &self.data;
        obj([
            ("baseline", d.baseline.to_value()),
            ("mechanism", d.mechanism.to_value()),
            ("physical", d.physical.to_value()),
            ("total_surplus", d.total_surplus.to_value()),
            ("owner_allocation", d.owner_allocation.to_value()),
            ("owner_cash", d.owner_cash.to_value()),
            ("costs_and_risk", d.costs_and_risk.to_value()),
            (
                "net_after_costs_and_risk",
                d.net_after_costs_and_risk.to_value(),
            ),
            (
                "party_splits",
                Value::Array(
                    d.party_splits
                        .iter()
                        .map(|(p, m)| Value::Array(vec![p.to_value(), m.to_value()]))
                        .collect(),
                ),
            ),
            ("capture_evidence", d.capture_evidence.to_value()),
        ])
    }
    fn from_value(v: &Value) -> Result<Self, Error> {
        Self::checked(read_input(v)?, true).map_err(|e| Error::new(0, e.to_string()))
    }
}
