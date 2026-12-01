//! Immutable empirical conversion cards and their FMT-CONVCARD-1 identities.
//!
//! A card binds its source, support, validity domain and evidence to the exact
//! canonical bytes. It does not apply a conversion, grant source admission or
//! upgrade evidence. S0 numeric application is separate work in BD-049;
//! propagating evidence through claims belongs to the BD-050 derivation engine.

use std::cmp::Ordering;
use std::fmt;

use super::{
    DistSpec, DistSpecError, EvidenceClass, ExactQty, Interval, MappingIndex, MappingKey,
    MeasurandId, UnitsError, ValidityBox,
};
use crate::canonical::{self, Canonical, Error, Value, obj, require_fields, variant};
use crate::ids::{CardId, CardRef, CodeId, Digest32, DocRef, RegionId};
use crate::refusal::Refusal;
use crate::time::SeasonMask;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum ProductClass {
    Sawlog,
    ChipNSaw,
    Panelwood,
    Pulpwood,
    Pelletwood,
    Biomass,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CardSupport {
    pub species_group: CodeId,
    pub product: Option<ProductClass>,
    pub region: RegionId,
    pub diameter_class: Option<Interval<ExactQty>>,
    pub season: SeasonMask,
    pub mill: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CardForm {
    Constant(ExactQty),
    Table(Vec<(ExactQty, ExactQty)>),
    Curve { knots: Vec<(f64, f64)> },
}

/// A checked card has no mutable accessors. Editing a source, evidence class,
/// domain or numeric value requires constructing a new content address.
#[derive(Clone, Debug, PartialEq)]
pub struct ConversionCard {
    id: CardId,
    from: MeasurandId,
    to: MeasurandId,
    support: CardSupport,
    form: CardForm,
    dispersion: Option<DistSpec>,
    evidence: EvidenceClass,
    validity: ValidityBox,
    source: DocRef,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CardError {
    EmptyBox,
    EmptyForm,
    NotAscending { at: usize },
    DuplicateInput { at: usize },
    NonFinite { at: usize },
    MixedUnits { at: usize },
    InvertedDiameter,
    BadDispersion(DistSpecError),
    InvalidData(Error),
}

impl CardError {
    pub const fn code(&self) -> u16 {
        218
    }
    pub const fn exit_code(&self) -> u8 {
        8
    }
}
impl From<Error> for CardError {
    fn from(value: Error) -> Self {
        Self::InvalidData(value)
    }
}
impl fmt::Display for CardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyBox => f.write_str("a conversion card requires at least one validity axis"),
            Self::EmptyForm => f.write_str("a conversion card table or curve requires a row"),
            Self::NotAscending { at } => write!(f, "card input rows are not ascending at {at}"),
            Self::DuplicateInput { at } => write!(f, "card input row {at} repeats a coordinate"),
            Self::NonFinite { at } => write!(f, "card knot {at} is not finite"),
            Self::MixedUnits { at } => write!(f, "card row {at} changes its input or output unit"),
            Self::InvertedDiameter => {
                f.write_str("card diameter bounds must be ordered in one unit")
            }
            Self::BadDispersion(error) => write!(f, "invalid card dispersion: {error}"),
            Self::InvalidData(error) => write!(f, "invalid card data: {error}"),
        }
    }
}
impl std::error::Error for CardError {}

impl Interval<ExactQty> {
    /// Exact same-unit endpoint comparison without imposing an order on raw
    /// `ExactQty` values. Declared decimal scales remain unchanged.
    pub fn new_exact(lo: ExactQty, hi: ExactQty) -> Result<Self, UnitsError> {
        if matches!(lo.cmp_value(&hi), Ok(Ordering::Less | Ordering::Equal)) {
            Ok(Self { lo, hi })
        } else {
            Err(UnitsError::InvalidInterval)
        }
    }
}

impl CardForm {
    pub fn check(&self) -> Result<(), CardError> {
        match self {
            Self::Constant(_) => Ok(()),
            Self::Table(rows) => {
                let Some(first) = rows.first() else {
                    return Err(CardError::EmptyForm);
                };
                for (at, (input, output)) in rows.iter().enumerate() {
                    if input.unit != first.0.unit || output.unit != first.1.unit {
                        return Err(CardError::MixedUnits { at });
                    }
                    if at != 0 {
                        match rows[at - 1]
                            .0
                            .cmp_value(input)
                            .expect("checked input units")
                        {
                            Ordering::Less => {}
                            Ordering::Equal => return Err(CardError::DuplicateInput { at }),
                            Ordering::Greater => return Err(CardError::NotAscending { at }),
                        }
                    }
                }
                Ok(())
            }
            Self::Curve { knots } => {
                if knots.is_empty() {
                    return Err(CardError::EmptyForm);
                }
                for (at, &(x, y)) in knots.iter().enumerate() {
                    if !x.is_finite() || !y.is_finite() {
                        return Err(CardError::NonFinite { at });
                    }
                    if at != 0 {
                        if knots[at - 1].0 == x {
                            return Err(CardError::DuplicateInput { at });
                        }
                        if knots[at - 1].0 > x {
                            return Err(CardError::NotAscending { at });
                        }
                    }
                }
                Ok(())
            }
        }
    }
}

impl ConversionCard {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: CardId,
        from: MeasurandId,
        to: MeasurandId,
        support: CardSupport,
        form: CardForm,
        dispersion: Option<DistSpec>,
        evidence: EvidenceClass,
        validity: ValidityBox,
        source: DocRef,
    ) -> Result<Self, CardError> {
        let card = Self {
            id,
            from,
            to,
            support,
            form,
            dispersion,
            evidence,
            validity,
            source,
        };
        card.check()?;
        Ok(card)
    }

    fn check(&self) -> Result<(), CardError> {
        if self.validity.axes().is_empty() {
            return Err(CardError::EmptyBox);
        }
        CardId::from_value(&self.id.to_value())?;
        self.from.validate()?;
        self.to.validate()?;
        if let Some(diameter) = &self.support.diameter_class {
            if !matches!(
                diameter.lo().cmp_value(diameter.hi()),
                Ok(Ordering::Less | Ordering::Equal)
            ) {
                return Err(CardError::InvertedDiameter);
            }
        }
        CardSupport::from_value(&self.support.to_value())?;
        DocRef::from_value(&self.source.to_value())?;
        self.form.check()?;
        if let Some(spec) = &self.dispersion {
            spec.check().map_err(CardError::BadDispersion)?;
        }
        Ok(())
    }

    pub fn id(&self) -> &CardId {
        &self.id
    }
    pub fn from(&self) -> &MeasurandId {
        &self.from
    }
    pub fn to(&self) -> &MeasurandId {
        &self.to
    }
    pub fn support(&self) -> &CardSupport {
        &self.support
    }
    pub fn form(&self) -> &CardForm {
        &self.form
    }
    pub fn dispersion(&self) -> Option<&DistSpec> {
        self.dispersion.as_ref()
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
    pub fn validity(&self) -> &ValidityBox {
        &self.validity
    }
    pub fn source(&self) -> &DocRef {
        &self.source
    }

    pub fn p8_bytes(&self) -> Vec<u8> {
        canonical::to_bytes(self).expect("immutable checked conversion card")
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, CardError> {
        canonical::from_bytes(bytes).map_err(CardError::InvalidData)
    }

    pub fn card_ref(&self) -> CardRef {
        CardRef(Digest32::derive("FMT-CONVCARD-1", &self.p8_bytes()))
    }
}

/// A conversion card changing only its measurement method edition. The index
/// stores its exact direction; this wrapper infers no reverse mapping.
#[derive(Clone, Debug, PartialEq)]
pub struct MeasurandMapping(ConversionCard);

impl MeasurandMapping {
    pub fn new(card: ConversionCard) -> Result<Self, Refusal> {
        let mapping = Self(card);
        mapping.register(&mut MappingIndex::new())?;
        Ok(mapping)
    }

    pub fn card(&self) -> &ConversionCard {
        &self.0
    }
    pub fn card_ref(&self) -> CardRef {
        self.0.card_ref()
    }
    pub fn register(&self, index: &mut MappingIndex) -> Result<(), Refusal> {
        index.register(MappingKey {
            from: self.0.from.clone(),
            to: self.0.to.clone(),
            card: self.card_ref(),
        })
    }
}

fn read<T: Canonical>(value: &Value, field: &str) -> Result<T, Error> {
    T::from_value(
        value
            .get(field)
            .ok_or_else(|| Error::new(0, format!("missing card field {field}")))?,
    )
}

impl Canonical for ProductClass {
    fn to_value(&self) -> Value {
        Value::str(match self {
            Self::Sawlog => "Sawlog",
            Self::ChipNSaw => "ChipNSaw",
            Self::Panelwood => "Panelwood",
            Self::Pulpwood => "Pulpwood",
            Self::Pelletwood => "Pelletwood",
            Self::Biomass => "Biomass",
        })
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        match value.as_str() {
            Some("Sawlog") => Ok(Self::Sawlog),
            Some("ChipNSaw") => Ok(Self::ChipNSaw),
            Some("Panelwood") => Ok(Self::Panelwood),
            Some("Pulpwood") => Ok(Self::Pulpwood),
            Some("Pelletwood") => Ok(Self::Pelletwood),
            Some("Biomass") => Ok(Self::Biomass),
            _ => Err(Error::new(0, "unknown ProductClass variant")),
        }
    }
}

impl Canonical for SeasonMask {
    fn to_value(&self) -> Value {
        self.0.to_value()
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        let mask = Self(u16::from_value(value)?);
        if mask.is_valid() {
            Ok(mask)
        } else {
            Err(Error::new(
                0,
                "SeasonMask contains bits outside the twelve months",
            ))
        }
    }
}

impl Canonical for Interval<ExactQty> {
    fn to_value(&self) -> Value {
        obj([("lo", self.lo().to_value()), ("hi", self.hi().to_value())])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["lo", "hi"])?;
        Self::new_exact(read(value, "lo")?, read(value, "hi")?)
            .map_err(|error| Error::new(0, format!("invalid exact interval: {error}")))
    }
}

impl Canonical for CardSupport {
    fn to_value(&self) -> Value {
        obj([
            ("species_group", self.species_group.to_value()),
            ("product", self.product.to_value()),
            ("region", self.region.to_value()),
            ("diameter_class", self.diameter_class.to_value()),
            ("season", self.season.to_value()),
            ("mill", self.mill.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "species_group",
                "product",
                "region",
                "diameter_class",
                "season",
                "mill",
            ],
        )?;
        Ok(Self {
            species_group: read(value, "species_group")?,
            product: read(value, "product")?,
            region: read(value, "region")?,
            diameter_class: read(value, "diameter_class")?,
            season: read(value, "season")?,
            mill: read(value, "mill")?,
        })
    }
}

impl Canonical for CardForm {
    fn to_value(&self) -> Value {
        match self {
            Self::Constant(value) => variant("Constant", value.to_value()),
            Self::Table(rows) => variant(
                "Table",
                Value::Array(
                    rows.iter()
                        .map(|(a, b)| Value::Array(vec![a.to_value(), b.to_value()]))
                        .collect(),
                ),
            ),
            Self::Curve { knots } => variant(
                "Curve",
                obj([(
                    "knots",
                    Value::Array(
                        knots
                            .iter()
                            .map(|(a, b)| Value::Array(vec![a.to_value(), b.to_value()]))
                            .collect(),
                    ),
                )]),
            ),
        }
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        let variants = value
            .as_object()
            .filter(|fields| fields.len() == 1)
            .ok_or_else(|| Error::new(0, "CardForm must be a one-key variant object"))?;
        let (name, payload) = &variants[0];
        fn rows<T: Canonical>(value: &Value) -> Result<Vec<(T, T)>, Error> {
            value
                .as_array()
                .ok_or_else(|| Error::new(0, "card rows must be an array"))?
                .iter()
                .map(|row| {
                    let pair = row
                        .as_array()
                        .filter(|row| row.len() == 2)
                        .ok_or_else(|| Error::new(0, "card row must be a pair"))?;
                    Ok((T::from_value(&pair[0])?, T::from_value(&pair[1])?))
                })
                .collect()
        }
        let form = match name.as_str() {
            "Constant" => Self::Constant(ExactQty::from_value(payload)?),
            "Table" => Self::Table(rows(payload)?),
            "Curve" => {
                require_fields(payload, &["knots"])?;
                Self::Curve {
                    knots: rows(payload.get("knots").expect("validated field set"))?,
                }
            }
            _ => return Err(Error::new(0, "unknown CardForm variant")),
        };
        form.check()
            .map_err(|error| Error::new(0, error.to_string()))?;
        Ok(form)
    }
}

impl Canonical for ConversionCard {
    fn to_value(&self) -> Value {
        obj([
            ("id", self.id.to_value()),
            ("from", self.from.to_value()),
            ("to", self.to.to_value()),
            ("support", self.support.to_value()),
            ("form", self.form.to_value()),
            ("dispersion", self.dispersion.to_value()),
            ("evidence", self.evidence.to_value()),
            ("validity", self.validity.to_value()),
            ("source", self.source.to_value()),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "id",
                "from",
                "to",
                "support",
                "form",
                "dispersion",
                "evidence",
                "validity",
                "source",
            ],
        )?;
        Self::new(
            read(value, "id")?,
            read(value, "from")?,
            read(value, "to")?,
            read(value, "support")?,
            read(value, "form")?,
            read(value, "dispersion")?,
            read(value, "evidence")?,
            read(value, "validity")?,
            read(value, "source")?,
        )
        .map_err(|error| Error::new(0, error.to_string()))
    }
}

#[cfg(test)]
mod tests;
