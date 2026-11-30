//! Measurement identity and explicit, directional edition mappings (BD-034).
//!
//! Matching dimensions or display names never makes two method editions the
//! same measurand. This index records admitted card references; it does not
//! execute a card, infer compatibility, or select the newest edition.

use super::{BasisSet, QuantityKind};
use crate::canonical::{Canonical, Error, Value, obj, require_fields};
use crate::ids::{CardRef, MethodEditionId};
use crate::refusal::{REF_113, REF_218, Refusal};
use std::collections::BTreeMap;
use std::fmt::Write;

/// What was measured, by which exact method edition, on which basis.
///
/// Ordering is declaration order: kind, method, then the frozen basis order.
/// Construction and canonical storage validate the embedded identifier keys;
/// neither performs a method-registry lookup or normalizes an edition name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MeasurandId {
    pub kind: QuantityKind,
    pub method: MethodEditionId,
    pub bases: BasisSet,
}

impl MeasurandId {
    pub fn new(
        kind: QuantityKind,
        method: MethodEditionId,
        bases: BasisSet,
    ) -> Result<Self, Error> {
        let value = Self {
            kind,
            method,
            bases,
        };
        value.validate()?;
        Ok(value)
    }

    /// Also checks public tuple values assembled without their constructors.
    pub fn validate(&self) -> Result<(), Error> {
        MethodEditionId::from_value(&self.method.to_value())?;
        BasisSet::from_value(&self.bases.to_value())?;
        Ok(())
    }

    pub fn differs_only_in_method(&self, other: &Self) -> bool {
        self.kind == other.kind && self.bases == other.bases && self.method != other.method
    }
}

impl Canonical for MeasurandId {
    fn to_value(&self) -> Value {
        obj([
            ("kind", self.kind.to_value()),
            ("method", self.method.to_value()),
            ("bases", self.bases.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["kind", "method", "bases"])?;
        Self::new(
            QuantityKind::from_value(value.get("kind").expect("validated fields"))?,
            MethodEditionId::from_value(value.get("method").expect("validated fields"))?,
            BasisSet::from_value(value.get("bases").expect("validated fields"))?,
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MappingKey {
    pub from: MeasurandId,
    pub to: MeasurandId,
    pub card: CardRef,
}

/// A caller-owned index. Card admission and numeric conversion remain separate
/// operations: presence here permits looking up exactly this directed mapping.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MappingIndex(BTreeMap<(MeasurandId, MeasurandId), CardRef>);

impl MappingIndex {
    pub fn new() -> Self {
        Self::default()
    }

    /// Reject duplicate pairs, including re-registering an identical card.
    /// Refusal leaves the original mapping unchanged.
    pub fn register(&mut self, key: MappingKey) -> Result<(), Refusal> {
        validate_pair(&key.from, &key.to)?;
        if !key.from.differs_only_in_method(&key.to) {
            return Err(edition_refusal(&key.from, &key.to, None));
        }
        let pair = (key.from, key.to);
        if let Some(existing) = self.0.get(&pair) {
            return Err(edition_refusal(
                &pair.0,
                &pair.1,
                Some((*existing, key.card)),
            ));
        }
        self.0.insert(pair, key.card);
        Ok(())
    }

    pub fn get(&self, from: &MeasurandId, to: &MeasurandId) -> Option<CardRef> {
        self.0.get(&(from.clone(), to.clone())).copied()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EditionMix {
    Same,
    Mapped(CardRef),
    /// The caller must apply its dimension, basis and family guards. This is
    /// not permission to combine the values.
    NotEditionOnly,
}

/// Check exact identity before considering a registered, direct `a -> b` card.
/// There is no implicit inverse, transitive mapping, or numeric conversion.
pub fn check_edition_mix(
    a: &MeasurandId,
    b: &MeasurandId,
    index: &MappingIndex,
) -> Result<EditionMix, Refusal> {
    validate_pair(a, b)?;
    if a == b {
        Ok(EditionMix::Same)
    } else if !a.differs_only_in_method(b) {
        Ok(EditionMix::NotEditionOnly)
    } else if let Some(card) = index.get(a, b) {
        Ok(EditionMix::Mapped(card))
    } else {
        Err(edition_refusal(a, b, None))
    }
}

fn validate_pair(a: &MeasurandId, b: &MeasurandId) -> Result<(), Refusal> {
    for (side, value) in [("from", a), ("to", b)] {
        if value.validate().is_err() {
            return Err(Refusal::at(REF_218, format!("measurand.{side}"))
                .expect("fixed catalogue code and locator"));
        }
    }
    Ok(())
}

fn edition_refusal(
    from: &MeasurandId,
    to: &MeasurandId,
    duplicates: Option<(CardRef, CardRef)>,
) -> Refusal {
    let mut locator = format!(
        "measurand.from={}.to={}",
        locator_key(from.method.as_str()),
        locator_key(to.method.as_str())
    );
    if let Some((existing, proposed)) = duplicates {
        write!(locator, ".existing={}.proposed={}", existing.0, proposed.0)
            .expect("writing to String");
    }
    Refusal::at(REF_113, locator).expect("fixed catalogue code and escaped locator")
}

// Identifier keys may contain spaces, periods and non-ASCII UTF-8. Preserve
// them losslessly without allowing those bytes to change locator structure.
fn locator_key(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-') {
            out.push(char::from(byte));
        } else {
            write!(out, "%{byte:02X}").expect("writing to String");
        }
    }
    out
}

#[cfg(test)]
mod tests;
