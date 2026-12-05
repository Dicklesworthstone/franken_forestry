//! Exact G-CONS diagnostics. Context is encoded canonically in the locator;
//! decoding proves the stated numerical mismatch and reconstructs its prose.
//! Diagnostic unit metadata is not a new registry or Claim admission grant.

use super::{Locator, REF_101, Refusal, RefusalCode, RefusalError, invalid};
use crate::canonical::{self, Canonical, Error, Value, obj, require_fields};
use crate::money::wide::{MAX_LIMBS, WideFrac, WideInt, WorkBudget};
use crate::units::{BasisSet, ExactQty, ExactValue, QuantityKind, Ratio, UnitRegistry, UnitRow};
use std::cmp::Ordering;

const PREFIX: &str = "conservation/balance/";

/// The caller's balance category. It does not establish spatial support,
/// physical eligibility, an owner's specialised invariant, or commit authority.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConservationKind {
    Mass,
    Volume,
    RollForward,
    Coverage,
}

impl ConservationKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Mass => "Mass",
            Self::Volume => "Volume",
            Self::RollForward => "RollForward",
            Self::Coverage => "Coverage",
        }
    }
}
impl Canonical for ConservationKind {
    fn to_value(&self) -> Value {
        Value::str(self.as_str())
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        match value.as_str() {
            Some("Mass") => Ok(Self::Mass),
            Some("Volume") => Ok(Self::Volume),
            Some("RollForward") => Ok(Self::RollForward),
            Some("Coverage") => Ok(Self::Coverage),
            _ => Err(Error::new(0, "unknown conservation kind")),
        }
    }
}

/// Exact refusal diagnostics, including the complete retained unit definition.
/// Decoding this record does not admit its unit against a caller's registry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConservationContext {
    kind: ConservationKind,
    residual: WideFrac,
    tolerance: ExactQty,
    bases: BasisSet,
    definition: UnitRow,
}

impl ConservationContext {
    pub fn kind(&self) -> ConservationKind {
        self.kind
    }
    pub fn residual(&self) -> &WideFrac {
        &self.residual
    }
    pub fn tolerance(&self) -> ExactQty {
        self.tolerance
    }
    pub fn bases(&self) -> &BasisSet {
        &self.bases
    }
    pub fn unit_definition(&self) -> &UnitRow {
        &self.definition
    }

    fn checked(&self) -> Result<(), RefusalError> {
        if self.tolerance.mantissa < 0 {
            return Err(invalid(
                "where",
                "conservation tolerance must be nonnegative",
            ));
        }
        // Reuse unit-registry validation for the declared definition/basis
        // shape, then discard this local admission. JSON string/array syntax
        // emitted by P-8 is also valid for these TOML scalar fields.
        let quoted = |value: &Value| -> Result<String, RefusalError> {
            let bytes =
                canonical::encode(value).map_err(|_| invalid("where", "invalid unit metadata"))?;
            Ok(String::from_utf8(bytes).expect("canonical JSON is UTF-8"))
        };
        let tags: Vec<String> = self
            .definition
            .bases
            .iter()
            .map(ToString::to_string)
            .collect();
        let mut unit = format!(
            "version = 1\n[[unit]]\nid = {}\ndimension = {}\nbases = {}\n",
            self.definition.id.0,
            quoted(&self.definition.dimension.to_value())?,
            quoted(&tags.to_value())?,
        );
        if let Some(si) = self.definition.si {
            unit.push_str(&format!("si = {}\n", quoted(&si.to_value())?));
        }
        let registry = UnitRegistry::parse(unit.as_bytes())
            .map_err(|_| invalid("where", "invalid conservation unit definition"))?;
        registry
            .bind_exact(self.tolerance, self.bases.clone())
            .map_err(|_| invalid("where", "incompatible conservation unit or bases"))?;
        let mut work = WorkBudget::default();
        let tolerance = fraction(self.tolerance, &mut work)?;
        if self
            .residual
            .abs()
            .cmp(&tolerance, &mut work)
            .map_err(|_| invalid("where", "conservation comparison exceeds arithmetic limits"))?
            != Ordering::Greater
        {
            return Err(invalid(
                "where",
                "conservation context does not establish a residual above tolerance",
            ));
        }
        Ok(())
    }

    fn teaching(&self) -> Result<(String, String), RefusalError> {
        let mut work = WorkBudget::default();
        let residual = fraction_text(&self.residual, &mut work)?;
        let tolerance = fraction_text(&fraction(self.tolerance, &mut work)?, &mut work)?;
        let bases = String::from_utf8(
            canonical::to_bytes(&self.bases)
                .map_err(|_| invalid("where", "invalid conservation basis metadata"))?,
        )
        .expect("canonical JSON is UTF-8");
        let unit = format!(
            "unit {} ({}; bases {bases})",
            self.definition.id.0, self.definition.dimension
        );
        Ok((
            format!(
                "{} conservation residual {residual} in {unit} has absolute magnitude above tolerance {tolerance}.",
                self.kind.as_str()
            ),
            format!(
                "Open a reconciliation for the signed inputs-minus-outputs residual {residual} and tolerance {tolerance} in {unit} before committing. Preserve the failed balance and use the owner's specialised conservation diagnosis when one exists."
            ),
        ))
    }
}

impl Canonical for ConservationContext {
    fn to_value(&self) -> Value {
        obj([
            ("kind", self.kind.to_value()),
            ("residual", Value::str(hex(&self.residual.to_bytes()))),
            ("tolerance", self.tolerance.to_value()),
            ("bases", self.bases.to_value()),
            (
                "definition",
                obj([
                    ("id", self.definition.id.to_value()),
                    ("dimension", self.definition.dimension.to_value()),
                    ("si", self.definition.si.to_value()),
                    ("bases", self.definition.bases.to_value()),
                ]),
            ),
        ])
    }
    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &["kind", "residual", "tolerance", "bases", "definition"],
        )?;
        let encoded: String = field(value, "residual")?;
        if encoded.len() > 4 * (3 + 4 * MAX_LIMBS) {
            return Err(Error::new(
                0,
                "conservation fraction exceeds bounded representation",
            ));
        }
        let bytes = unhex(&encoded).map_err(canonical_error)?;
        let residual = WideFrac::from_bytes(&bytes, &mut WorkBudget::default())
            .map_err(|_| Error::new(0, "invalid exact conservation fraction"))?;
        let definition = value.get("definition").expect("checked fields");
        require_fields(definition, &["id", "dimension", "si", "bases"])?;
        let context = Self {
            kind: field(value, "kind")?,
            residual,
            tolerance: field(value, "tolerance")?,
            bases: field(value, "bases")?,
            definition: UnitRow {
                id: field(definition, "id")?,
                dimension: field::<QuantityKind>(definition, "dimension")?,
                si: field::<Option<Ratio>>(definition, "si")?,
                bases: field(definition, "bases")?,
            },
        };
        context.checked().map_err(canonical_error)?;
        Ok(context)
    }
}

impl Refusal {
    /// Check an explicit owner selection without emitting a refusal. Missing
    /// or incomplete owner envelopes are configuration errors, never a reason
    /// to silently replace the requested diagnosis with generic 101.
    pub fn check_conservation_code(
        owner: Option<RefusalCode>,
    ) -> Result<RefusalCode, RefusalError> {
        let code = owner.unwrap_or(REF_101);
        if !matches!(code.0, 101 | 130 | 165 | 173 | 701 | 711) {
            return Err(invalid(
                "code",
                "not a generic or specialised conservation code",
            ));
        }
        Self::builder_at(code, "conservation.balance")?;
        Ok(code)
    }

    /// The signed residual is exact and may exceed ExactQty's i128 mantissa.
    /// The tolerance supplies the already admitted unit definition and bases.
    pub fn conservation_residual(
        kind: ConservationKind,
        residual: &WideFrac,
        tolerance: &ExactValue,
        owner: Option<RefusalCode>,
    ) -> Result<Self, RefusalError> {
        let code = Self::check_conservation_code(owner)?;
        let context = ConservationContext {
            kind,
            residual: residual.clone(),
            tolerance: tolerance.value(),
            bases: tolerance.bases().clone(),
            definition: tolerance.unit_definition().clone(),
        };
        context.checked()?;
        let bytes = canonical::to_bytes(&context)
            .map_err(|_| invalid("where", "invalid conservation context"))?;
        Self::at(code, format!("{PREFIX}{}", hex(&bytes)))
    }

    /// Recover typed exact diagnostics. Ordinary catalogue-only refusals have
    /// no numeric context; the decoded record confers no registry authority.
    pub fn conservation_context(&self) -> Result<Option<ConservationContext>, RefusalError> {
        context(self.code(), self.where_())
    }
}

fn context(
    code: RefusalCode,
    where_: &Locator,
) -> Result<Option<ConservationContext>, RefusalError> {
    let Some(encoded) = where_.as_str().strip_prefix(PREFIX) else {
        return Ok(None);
    };
    if !matches!(code.0, 101 | 130 | 165 | 173 | 701 | 711) {
        return Err(invalid(
            "where",
            "conservation context requires a conservation refusal code",
        ));
    }
    let value = canonical::from_bytes(&unhex(encoded)?)
        .map_err(|_| invalid("where", "invalid canonical conservation context"))?;
    Ok(Some(value))
}

pub(super) fn teaching(
    code: RefusalCode,
    where_: &Locator,
) -> Result<Option<(String, String)>, RefusalError> {
    context(code, where_)?
        .map(|context| context.teaching())
        .transpose()
}

fn field<T: Canonical>(value: &Value, name: &str) -> Result<T, Error> {
    T::from_value(
        value
            .get(name)
            .ok_or_else(|| Error::new(0, format!("missing field {name}")))?,
    )
}
fn canonical_error(error: RefusalError) -> Error {
    Error::new(0, format!("invalid conservation context: {error}"))
}
fn fraction(value: ExactQty, work: &mut WorkBudget) -> Result<WideFrac, RefusalError> {
    let denominator = WideInt::from_u128(10)
        .pow(u128::from(value.scale), work)
        .map_err(|_| invalid("where", "conservation tolerance exceeds arithmetic limits"))?;
    WideFrac::new(WideInt::from_i128(value.mantissa), denominator, work)
        .map_err(|_| invalid("where", "invalid exact conservation tolerance"))
}
fn fraction_text(value: &WideFrac, work: &mut WorkBudget) -> Result<String, RefusalError> {
    let numerator = integer_text(value.numerator(), work)?;
    if value.denominator() == &WideInt::from_u128(1) {
        return Ok(numerator);
    }
    Ok(format!(
        "{numerator}/{}",
        integer_text(value.denominator(), work)?
    ))
}
fn integer_text(value: &WideInt, work: &mut WorkBudget) -> Result<String, RefusalError> {
    if value.is_zero() {
        return Ok("0".into());
    }
    let mut value_abs = value.abs();
    let mut digits = Vec::new();
    let ten = WideInt::from_u128(10);
    while !value_abs.is_zero() {
        let (quotient, remainder) = value_abs
            .div_rem(&ten, work)
            .map_err(|_| invalid("where", "conservation rendering exceeds arithmetic limits"))?;
        let digit = remainder
            .to_i128()
            .map_err(|_| invalid("where", "invalid decimal digit"))?;
        digits.push(b'0' + u8::try_from(digit).expect("division by ten remainder"));
        value_abs = quotient;
    }
    if value.is_negative() {
        digits.push(b'-');
    }
    digits.reverse();
    Ok(String::from_utf8(digits).expect("ASCII decimal digits"))
}
fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        text.push(char::from(DIGITS[usize::from(byte >> 4)]));
        text.push(char::from(DIGITS[usize::from(byte & 15)]));
    }
    text
}
fn unhex(text: &str) -> Result<Vec<u8>, RefusalError> {
    if !text.len().is_multiple_of(2) {
        return Err(invalid("where", "invalid conservation context hex"));
    }
    fn nibble(byte: u8) -> Result<u8, RefusalError> {
        match byte {
            b'0'..=b'9' => Ok(byte - b'0'),
            b'a'..=b'f' => Ok(byte - b'a' + 10),
            _ => Err(invalid(
                "where",
                "conservation context requires lowercase hexadecimal",
            )),
        }
    }
    text.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| Ok((nibble(pair[0])? << 4) | nibble(pair[1])?))
        .collect()
}
