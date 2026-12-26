//! Stage-2 (`parse`) and stage-3 (`validate`) receipt rows (`BD-135` Scope §11a, `B3D-WP-04-61`).
//!
//! Strictly deterministic: sorted `inputs`, sorted `outputs`, sorted `counts` covering the five
//! stage-2/3 metrics (`crs_declared_only`, `dropped_deleted`, `dropped_zm_ordinates`,
//! `features_read`, `features_validated`), and `tolerances: [u32; 3]`. Zero wall-clock, host,
//! path, or tool-version fields.

use fforest_core::canonical::{Canonical, Error as CanonicalError, Value, obj, require_fields};
use fforest_core::ids::Digest32;

/// Canonical count names for `BD-135` stages 2 and 3 (`B3D-WP-04-61`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VectorStageCounts {
    pub crs_declared_only: u64,
    pub dropped_deleted: u64,
    pub dropped_zm_ordinates: u64,
    pub features_read: u64,
    pub features_validated: u64,
}

impl VectorStageCounts {
    /// Emit all five counts in strictly ascending lexicographical key order.
    pub fn sorted_pairs(&self) -> Vec<(String, u64)> {
        vec![
            ("crs_declared_only".to_owned(), self.crs_declared_only),
            ("dropped_deleted".to_owned(), self.dropped_deleted),
            ("dropped_zm_ordinates".to_owned(), self.dropped_zm_ordinates),
            ("features_read".to_owned(), self.features_read),
            ("features_validated".to_owned(), self.features_validated),
        ]
    }
}

/// One row of the `FMT-LB-1` `receipts` table (`B3D-WP-04-61`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StageReceiptRow {
    pub stage: u8,
    pub name: String,
    pub inputs: Vec<Digest32>,
    pub outputs: Vec<(String, Digest32)>,
    pub counts: Vec<(String, u64)>,
    pub tolerances: [u32; 3],
}

impl StageReceiptRow {
    /// Build a canonical stage-2 (`parse`) receipt row with sorted inputs and sorted counts.
    pub fn stage2_parse(
        mut inputs: Vec<Digest32>,
        counts: VectorStageCounts,
        tolerances: [u32; 3],
    ) -> Self {
        inputs.sort();
        inputs.dedup();
        Self {
            stage: 2,
            name: "parse".to_owned(),
            inputs,
            outputs: Vec::new(),
            counts: counts.sorted_pairs(),
            tolerances,
        }
    }

    /// Build a canonical stage-3 (`validate`) receipt row with sorted inputs and sorted counts.
    pub fn stage3_validate(
        mut inputs: Vec<Digest32>,
        counts: VectorStageCounts,
        tolerances: [u32; 3],
    ) -> Self {
        inputs.sort();
        inputs.dedup();
        Self {
            stage: 3,
            name: "validate".to_owned(),
            inputs,
            outputs: Vec::new(),
            counts: counts.sorted_pairs(),
            tolerances,
        }
    }
}

impl Canonical for StageReceiptRow {
    fn to_value(&self) -> Value {
        let inputs = Value::Array(self.inputs.iter().map(Canonical::to_value).collect());
        let outputs = Value::Array(
            self.outputs
                .iter()
                .map(|(k, d)| Value::Array(vec![Value::str(k.as_str()), d.to_value()]))
                .collect(),
        );
        let counts = Value::Array(
            self.counts
                .iter()
                .map(|(k, v)| Value::Array(vec![Value::str(k.as_str()), v.to_value()]))
                .collect(),
        );
        let tolerances = Value::Array(self.tolerances.iter().map(Canonical::to_value).collect());
        obj([
            ("counts", counts),
            ("inputs", inputs),
            ("name", self.name.to_value()),
            ("outputs", outputs),
            ("stage", self.stage.to_value()),
            ("tolerances", tolerances),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, CanonicalError> {
        require_fields(
            value,
            &["counts", "inputs", "name", "outputs", "stage", "tolerances"],
        )?;
        let stage = u8::from_value(
            value
                .get("stage")
                .ok_or_else(|| CanonicalError::new(0, "missing stage"))?,
        )?;
        let name = String::from_value(
            value
                .get("name")
                .ok_or_else(|| CanonicalError::new(0, "missing name"))?,
        )?;
        let inputs_arr = value
            .get("inputs")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "inputs array"))?;
        let mut inputs = Vec::with_capacity(inputs_arr.len());
        for item in inputs_arr {
            inputs.push(Digest32::from_value(item)?);
        }
        let outputs_arr = value
            .get("outputs")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "outputs array"))?;
        let mut outputs = Vec::with_capacity(outputs_arr.len());
        for item in outputs_arr {
            let pair = item
                .as_array()
                .filter(|p| p.len() == 2)
                .ok_or_else(|| CanonicalError::new(0, "output pair"))?;
            outputs.push((String::from_value(&pair[0])?, Digest32::from_value(&pair[1])?));
        }
        let counts_arr = value
            .get("counts")
            .and_then(Value::as_array)
            .ok_or_else(|| CanonicalError::new(0, "counts array"))?;
        let mut counts = Vec::with_capacity(counts_arr.len());
        for item in counts_arr {
            let pair = item
                .as_array()
                .filter(|p| p.len() == 2)
                .ok_or_else(|| CanonicalError::new(0, "count pair"))?;
            counts.push((String::from_value(&pair[0])?, u64::from_value(&pair[1])?));
        }
        let tol_arr = value
            .get("tolerances")
            .and_then(Value::as_array)
            .filter(|a| a.len() == 3)
            .ok_or_else(|| CanonicalError::new(0, "tolerances[3]"))?;
        let tolerances = [
            u32::from_value(&tol_arr[0])?,
            u32::from_value(&tol_arr[1])?,
            u32::from_value(&tol_arr[2])?,
        ];
        Ok(Self {
            stage,
            name,
            inputs,
            outputs,
            counts,
            tolerances,
        })
    }
}
