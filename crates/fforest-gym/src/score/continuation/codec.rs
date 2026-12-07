//! Typed FMT-CAPPROG-1 continuation-table codec. Decoding a specification is
//! data recovery, not review authentication. A frozen record is restored only
//! by rerunning its checked constructor and comparing the recomputed bytes.

use super::*;
use fforest_core::canonical::{Error, Value, require_fields};

pub(super) fn error(_: Error) -> ContinuationError {
    invalid(
        218,
        "continuation.record",
        "invalid canonical continuation record",
    )
}

fn read<T: Canonical>(value: &Value, name: &str) -> Result<T, Error> {
    T::from_value(
        value
            .get(name)
            .ok_or_else(|| Error::new(0, "missing continuation record field"))?,
    )
}

fn expect_text(value: &Value, name: &str, expected: &str) -> Result<(), Error> {
    if value.get(name).and_then(Value::as_str) != Some(expected) {
        return Err(Error::new(0, "wrong continuation record meaning"));
    }
    Ok(())
}

fn family(value: &Value, kind: &str) -> Result<(), Error> {
    expect_text(value, "format", FORMAT_ID)?;
    expect_text(value, "kind", kind)?;
    if value.get("version").and_then(Value::as_int) != Some(1) {
        return Err(Error::new(0, "unsupported continuation record version"));
    }
    Ok(())
}

fn bounded_array(value: &Value, name: &str, cap: usize) -> Result<(), Error> {
    let array = value
        .get(name)
        .and_then(Value::as_array)
        .ok_or_else(|| Error::new(0, "expected continuation array"))?;
    if array.len() > cap {
        return Err(Error::new(0, "continuation array exceeds resource ceiling"));
    }
    Ok(())
}

impl Canonical for ContinuationAxis {
    fn to_value(&self) -> Value {
        canonical::obj([
            ("kind", Value::str(self.kind.name())),
            ("knots", self.knots.to_value()),
            ("direction", Value::str(self.direction.name())),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["kind", "knots", "direction"])?;
        bounded_array(value, "knots", MAX_CONTINUATION_KNOTS)?;
        let kind = match value.get("kind").and_then(Value::as_str) {
            Some("ManagementAgeYears") => AxisKind::ManagementAgeYears,
            Some("TreesPerAcre") => AxisKind::TreesPerAcre,
            Some("BasalAreaFt2PerAcre") => AxisKind::BasalAreaFt2PerAcre,
            _ => return Err(Error::new(0, "unknown physical continuation axis")),
        };
        let direction = match value.get("direction").and_then(Value::as_str) {
            Some("Increasing") => AxisDirection::Increasing,
            Some("Decreasing") => AxisDirection::Decreasing,
            Some("None") => AxisDirection::None,
            _ => return Err(Error::new(0, "unknown continuation direction")),
        };
        let knots: Vec<Ratio> = read(value, "knots")?;
        if knots.is_empty()
            || knots.iter().any(|v| *v < Ratio::ZERO)
            || knots.windows(2).any(|pair| pair[0] >= pair[1])
        {
            return Err(Error::new(
                0,
                "continuation knots must be nonnegative and strictly increasing",
            ));
        }
        Ok(Self {
            kind,
            knots,
            direction,
        })
    }
}

impl Canonical for ContinuationHeader {
    fn to_value(&self) -> Value {
        record::header(self)
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "source",
                "context",
                "known_at",
                "rate",
                "unit",
                "scale",
                "basis",
                "carry",
                "normalization",
                "handoff_obligation_costs",
            ],
        )?;
        expect_text(value, "normalization", "total-stand-money-at-handoff")?;
        expect_text(
            value,
            "handoff_obligation_costs",
            "Excluded; assign once as separate liabilities",
        )?;
        let source = value
            .get("source")
            .expect("exact header field set was checked");
        require_fields(source, &["reference", "class"])?;
        let carry = match value.get("carry").and_then(Value::as_str) {
            Some("Included") => CarryTreatment::Included,
            Some("Excluded") => CarryTreatment::Excluded,
            _ => return Err(Error::new(0, "unknown continuation carry convention")),
        };
        Ok(Self {
            source: ValueSource {
                reference: read(source, "reference")?,
                class: read(source, "class")?,
            },
            context: read(value, "context")?,
            known_at: read(value, "known_at")?,
            rate: read(value, "rate")?,
            unit: read(value, "unit")?,
            scale: read(value, "scale")?,
            basis: read(value, "basis")?,
            carry,
        })
    }
}

impl Canonical for ContinuationSpec {
    fn to_value(&self) -> Value {
        record::spec(self)
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &[
                "format",
                "kind",
                "version",
                "header",
                "axes",
                "corner_order",
                "corners",
                "corner_kind",
                "separable",
            ],
        )?;
        family(value, "ContinuationTable")?;
        expect_text(
            value,
            "corner_order",
            "row-major; last declared axis varies fastest",
        )?;
        bounded_array(value, "axes", MAX_CONTINUATION_AXES)?;
        bounded_array(value, "corners", MAX_CONTINUATION_CORNERS)?;
        let corner_kind = match value.get("corner_kind").and_then(Value::as_str) {
            Some("Exact") => CornerKind::Exact,
            Some("MonteCarlo") => CornerKind::MonteCarlo,
            _ => return Err(Error::new(0, "unknown continuation corner provenance")),
        };
        let result = Self {
            header: read(value, "header")?,
            axes: read(value, "axes")?,
            corners: read(value, "corners")?,
            corner_kind,
            separable: read(value, "separable")?,
        };
        result
            .shape()
            .map_err(|e| Error::new(0, format!("invalid continuation shape: {e}")))?;
        Ok(result)
    }
}

impl Canonical for ReviewedContinuationError {
    fn to_value(&self) -> Value {
        record::review(self)
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(
            value,
            &["statement", "artifact", "max_abs_error", "verification"],
        )?;
        expect_text(
            value,
            "verification",
            "statement binding only; external review and feasibility not authenticated",
        )?;
        let result = Self {
            statement: read(value, "statement")?,
            artifact: read(value, "artifact")?,
            max_abs_error: read(value, "max_abs_error")?,
        };
        if result.artifact == Digest32::default() || result.max_abs_error.mantissa < 0 {
            return Err(Error::new(0, "invalid continuation error-review premise"));
        }
        Ok(result)
    }
}

pub(super) fn frozen_inputs(
    bytes: &[u8],
) -> Result<(ContinuationSpec, Option<ReviewedContinuationError>), ContinuationError> {
    if bytes.len() > MAX_CONTINUATION_RECORD_BYTES {
        return Err(limited());
    }
    let value = canonical::decode(bytes).map_err(error)?;
    require_fields(
        &value,
        &[
            "format",
            "kind",
            "version",
            "scope",
            "inputs",
            "statement",
            "review",
            "checked_edges",
            "fallback",
        ],
    )
    .map_err(error)?;
    family(&value, "FrozenContinuationTable").map_err(error)?;
    // The caller recomputes all other fields and requires identical bytes.
    // A modified statement, edge count, scope or fallback cannot be trusted.
    Ok((
        read(&value, "inputs").map_err(error)?,
        read(&value, "review").map_err(error)?,
    ))
}
