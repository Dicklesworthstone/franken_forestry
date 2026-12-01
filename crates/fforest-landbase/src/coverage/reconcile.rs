use super::{CoverageIndex, UnitRef};
use fforest_core::ids::CellId;
use std::collections::BTreeMap;

/// One FMT-LB-1 coverage-table observation, in (cell, unit) order.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Coverage {
    pub cell: CellId,
    pub unit: UnitRef,
    pub area_cm2: u32,
}

/// Geometric area and its projection error, in integer square centimetres.
/// These are the numerical columns of an areas row; class and provenance
/// remain the responsibility of the loader.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct UnitArea {
    pub unit: UnitRef,
    pub area_cm2: u64,
    pub bound_cm2: u64,
}

#[derive(Debug, Eq, PartialEq)]
pub enum AreaError {
    CellMismatch {
        cell: CellId,
        unit: UnitRef,
        expected_cm2: u32,
        found: Option<u32>,
    },
    UnexpectedCell {
        cell: CellId,
        unit: UnitRef,
    },
    AreaMismatch {
        unit: UnitRef,
        expected_cm2: u64,
        expected_bound_cm2: u64,
    },
    UnexpectedArea(UnitRef),
    OutsideRange,
}

/// Converts a maximum linear distortion (ppm) to an outward area bound.
/// Ceil(A * ((1 + p / 1_000_000)^2 - 1)), in square centimetres.
pub fn projection_bound_cm2(area_cm2: u64, ppm: u32) -> Result<u64, AreaError> {
    let p = u128::from(ppm);
    let error = p * (2_000_000 + p);
    let numerator = u128::from(area_cm2)
        .checked_mul(error)
        .ok_or(AreaError::OutsideRange)?;
    u64::try_from(numerator.div_ceil(1_000_000_000_000)).map_err(|_| AreaError::OutsideRange)
}

impl CoverageIndex<'_> {
    /// Checks all independent coverage rows and the Stand and Parcel area
    /// totals (C2/C3). Both tables must be supplied in their canonical order.
    /// The per-cell scratch space scales with units present in that cell;
    /// whole-landbase totals are retained only for stands and parcels.
    pub fn verify_area_tables(
        &self,
        coverage: &[Coverage],
        areas: &[UnitArea],
        projection_ppm: u32,
    ) -> Result<(), AreaError> {
        let mut actual = coverage.iter().peekable();
        let mut totals = BTreeMap::<&UnitRef, u64>::new();
        for faces in self.atoms.chunk_by(|a, b| a.cell == b.cell) {
            let cell = faces[0].cell;
            let mut expected = BTreeMap::<&UnitRef, u32>::new();
            for face in faces.iter().filter(|face| face.area_cm2 > 0) {
                for (layer, &slot) in face.slots.iter().enumerate() {
                    for unit in &self.dictionaries.0[layer][slot as usize] {
                        *expected.entry(unit).or_default() += face.area_cm2;
                    }
                }
            }
            for (unit, sum) in expected {
                let found = actual
                    .peek()
                    .filter(|row| row.cell == cell && &row.unit == unit);
                if found.map(|row| row.area_cm2) != Some(sum) {
                    return Err(AreaError::CellMismatch {
                        cell,
                        unit: unit.clone(),
                        expected_cm2: sum,
                        found: found.map(|r| r.area_cm2),
                    });
                }
                actual.next();
                if matches!(unit, UnitRef::Stand(_) | UnitRef::Parcel(_)) {
                    let total = totals.entry(unit).or_default();
                    *total = total
                        .checked_add(u64::from(sum))
                        .ok_or(AreaError::OutsideRange)?;
                }
            }
        }
        if let Some(row) = actual.next() {
            return Err(AreaError::UnexpectedCell {
                cell: row.cell,
                unit: row.unit.clone(),
            });
        }
        let mut records = areas.iter();
        for (unit, expected_cm2) in totals {
            let expected_bound_cm2 = projection_bound_cm2(expected_cm2, projection_ppm)?;
            let matched = records.next().is_some_and(|record| {
                record.unit == *unit
                    && record.area_cm2 == expected_cm2
                    && record.bound_cm2 == expected_bound_cm2
            });
            if !matched {
                return Err(AreaError::AreaMismatch {
                    unit: unit.clone(),
                    expected_cm2,
                    expected_bound_cm2,
                });
            }
        }
        if let Some(extra) = records.next() {
            return Err(AreaError::UnexpectedArea(extra.unit.clone()));
        }
        Ok(())
    }
}
