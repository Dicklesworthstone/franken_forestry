//! Data-lane compile-time evidence guards (`BD-096`, §33.4–§33.6, INV-DATA-4):
//! - G-DATA-ABS (`254`, exit 3): std-only WKT `POLYGON` / `MULTIPOLYGON` even-odd coverage mask
//!   membership (holes by ring parity, half-open edges, pure `f64` comparisons; B3D-WP-03-86),
//!   mandatory mask requirement for IDS/GEDI/SSURGO/NAIP, and zero-coercion ban that preserves
//!   quarantine `Redacted` without re-deciding it.
//! - Re-exports pure S0 G-DATA-OBS (`255`, `256`, `273`) and G-DATA-SYNTH (`259`) guards from
//!   `fforest_core::data_contract::obs_guard`.
//! - `mill_events` (`FMT-MILLEVT-1` validator, `272`), `mills` (`FMT-MILLU-1` 6-step builder,
//!   `BD-105`), and `corpus` (`FMT-CORPUS-1` MVC-0 public-only compiler/auditor, `BD-107`).

pub mod biophysical;
pub mod corpus;
pub mod daymet;
pub mod fiapair;
pub mod geo;
pub mod lbsrc;
pub mod mill_events;
pub mod mills;
pub mod oracle;

use fforest_core::data_contract::{
    CoverageMask, DataSourceRecord, EmittedCell, EmittedRow, RowState,
};
use fforest_core::refusal::{REF_254, Refusal};

pub use fforest_core::data_contract::obs_guard::{
    LandbaseProvenance, ObservationClaim, admits_measured_field, admits_stand_prior,
    check_independent_confirmations, independent_groups, require_real,
};

fn ref254(where_: &str) -> Refusal {
    Refusal::at(REF_254, where_).expect("owned refusal 254")
}

/// Std-only WKT `POLYGON` / `MULTIPOLYGON` even-odd point-in-polygon membership evaluator
/// (`BD-096`, B3D-WP-03-86). No epsilon tolerances; pure `f64` half-open edge rule
/// `(y1 > py) != (y2 > py)` with exact x-intercept comparison `px < x1 + (py - y1) * (x2 - x1) / (y2 - y1)`.
///
/// Holes are counted by ring parity: each polygon's outer ring and every inner hole ring toggle
/// parity; a point inside a polygon's outer ring and inside one of its holes has even parity
/// (outside). For `MULTIPOLYGON` or multiple WKT entries in `mask.covered`, a point is inside
/// the mask if it is inside ANY polygon (odd ring parity within that polygon).
pub mod mask {
    use fforest_core::data_contract::CoverageMask;

    /// Returns `true` iff `p = (x, y)` lies inside at least one polygon in `mask.covered`
    /// under the half-open even-odd ring-parity rule (holes excluded by parity).
    /// Malformed WKT entries or non-finite coordinates return `false` (fail-closed to `NotObservable`).
    pub fn inside(mask: &CoverageMask, p: (f64, f64)) -> bool {
        if !p.0.is_finite() || !p.1.is_finite() {
            return false;
        }
        for wkt in &mask.covered {
            if let Ok(polygons) = parse_wkt_polygons(wkt) {
                for rings in polygons {
                    let mut odd = false;
                    for ring in rings {
                        if ring_crosses_odd(&ring, p) {
                            odd = !odd;
                        }
                    }
                    if odd {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Standard half-open vertical ray-cast (lower/left inclusive, upper/right exclusive on axis-aligned boxes).
    fn ring_crosses_odd(ring: &[(f64, f64)], (px, py): (f64, f64)) -> bool {
        if ring.len() < 3 {
            return false;
        }
        let mut inside = false;
        let mut j = ring.len() - 1;
        for i in 0..ring.len() {
            let (xi, yi) = ring[i];
            let (xj, yj) = ring[j];
            // Half-open vertical span: includes `min(yi, yj) <= py < max(yi, yj)`, skips horizontal edges (`yi == yj`).
            let spans = (yi <= py && py < yj) || (yj <= py && py < yi);
            if spans {
                let x_hit = xi + (py - yi) * (xj - xi) / (yj - yi);
                // Strictly to the right of `px` gives left-edge inclusion (`px == x_left` -> `px < x_right` is true,
                // while `px == x_left` is `px <= x_left` -> wait: on a rectangle `[0, 10] x [0, 10]`:
                //   left edge x=0: `px=0` has `px <= 0` (crosses) and right edge x=10 has `px <= 10` (crosses) -> even (outside)!
                //   With strict `px < x_hit`:
                //     px=0 -> left (0 < 0 false), right (0 < 10 true) => 1 crossing => INSIDE!
                //     px=10 -> left (10 < 0 false), right (10 < 10 false) => 0 crossings => OUTSIDE!
                //     py=0 -> vertical edges span `[0, 10)` so py=0 INCLUDED!
                //     py=10 -> vertical edges span `[0, 10)` so py=10 EXCLUDED!
                if px < x_hit {
                    inside = !inside;
                }
            }
            j = i;
        }
        inside
    }

    type Ring = Vec<(f64, f64)>;
    type Polygon = Vec<Ring>;

    fn parse_wkt_polygons(input: &str) -> Result<Vec<Polygon>, ()> {
        let mut p = Parser::new(input);
        p.skip_ws();
        let word = p.take_word();
        p.skip_ws();
        let out = if word.eq_ignore_ascii_case("POLYGON") {
            if p.peek_empty() {
                p.consume_empty()?;
                Vec::new()
            } else {
                vec![p.parse_polygon_body()?]
            }
        } else if word.eq_ignore_ascii_case("MULTIPOLYGON") {
            if p.peek_empty() {
                p.consume_empty()?;
                Vec::new()
            } else {
                p.expect_byte(b'(')?;
                let mut polys = Vec::new();
                loop {
                    p.skip_ws();
                    polys.push(p.parse_polygon_body()?);
                    p.skip_ws();
                    if p.eat_byte(b',') {
                        continue;
                    }
                    p.expect_byte(b')')?;
                    break;
                }
                polys
            }
        } else {
            return Err(());
        };
        p.skip_ws();
        if p.pos != p.bytes.len() {
            return Err(());
        }
        Ok(out)
    }

    struct Parser<'a> {
        src: &'a str,
        bytes: &'a [u8],
        pos: usize,
    }

    impl<'a> Parser<'a> {
        fn new(src: &'a str) -> Self {
            Self {
                src,
                bytes: src.as_bytes(),
                pos: 0,
            }
        }

        fn skip_ws(&mut self) {
            while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
                self.pos += 1;
            }
        }

        fn take_word(&mut self) -> &'a str {
            let start = self.pos;
            while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_alphabetic() {
                self.pos += 1;
            }
            &self.src[start..self.pos]
        }

        fn peek_empty(&self) -> bool {
            self.src[self.pos..]
                .get(..5)
                .is_some_and(|s| s.eq_ignore_ascii_case("EMPTY"))
        }

        fn consume_empty(&mut self) -> Result<(), ()> {
            let w = self.take_word();
            if w.eq_ignore_ascii_case("EMPTY") {
                Ok(())
            } else {
                Err(())
            }
        }

        fn eat_byte(&mut self, b: u8) -> bool {
            if self.bytes.get(self.pos) == Some(&b) {
                self.pos += 1;
                true
            } else {
                false
            }
        }

        fn expect_byte(&mut self, b: u8) -> Result<(), ()> {
            if self.eat_byte(b) { Ok(()) } else { Err(()) }
        }

        fn parse_polygon_body(&mut self) -> Result<Polygon, ()> {
            self.expect_byte(b'(')?;
            let mut rings = Vec::new();
            loop {
                self.skip_ws();
                rings.push(self.parse_ring()?);
                self.skip_ws();
                if self.eat_byte(b',') {
                    continue;
                }
                self.expect_byte(b')')?;
                break;
            }
            Ok(rings)
        }

        fn parse_ring(&mut self) -> Result<Ring, ()> {
            self.expect_byte(b'(')?;
            let mut pts = Vec::new();
            loop {
                self.skip_ws();
                let x = self.parse_f64()?;
                self.skip_ws();
                let y = self.parse_f64()?;
                pts.push((x, y));
                self.skip_ws();
                if self.eat_byte(b',') {
                    continue;
                }
                self.expect_byte(b')')?;
                break;
            }
            if pts.len() < 4 || pts.first() != pts.last() {
                return Err(());
            }
            pts.pop(); // Remove duplicate closing vertex; ray-cast wraps `j = len - 1`.
            Ok(pts)
        }

        fn parse_f64(&mut self) -> Result<f64, ()> {
            let start = self.pos;
            while self.pos < self.bytes.len()
                && !self.bytes[self.pos].is_ascii_whitespace()
                && !matches!(self.bytes[self.pos], b',' | b')' | b'(')
            {
                self.pos += 1;
            }
            let tok = &self.src[start..self.pos];
            let v: f64 = tok.parse().map_err(|_| ())?;
            if v.is_finite() { Ok(v) } else { Err(()) }
        }
    }
}

/// Source families that MUST carry a `coverage_mask_ref` before compiling (`BD-096`, G-DATA-ABS).
pub fn requires_coverage_mask(source_id: &str) -> bool {
    let lower = source_id.to_ascii_lowercase();
    lower
        .split(['.', '_', '-'])
        .any(|seg| matches!(seg, "ids" | "gedi" | "ssurgo" | "naip"))
}

/// Verify that `record` carries a `coverage_mask_ref` if its family requires one (`254`),
/// and that `mask` matches `record.source_id` and `product_id` (a wrong mask is no mask -> `254`).
pub fn verify_mask_binding(
    record: &DataSourceRecord,
    product_id: Option<&str>,
    mask: Option<&CoverageMask>,
) -> Result<(), Refusal> {
    if requires_coverage_mask(&record.source_id) && record.coverage_mask_ref.is_none() {
        return Err(ref254("data.abs.missing_coverage_mask_ref"));
    }
    if let Some(m) = mask {
        if m.source_id != record.source_id {
            return Err(ref254("data.abs.mask_source_mismatch"));
        }
        if m.product_id.as_deref() != product_id {
            return Err(ref254("data.abs.mask_product_mismatch"));
        }
    } else if requires_coverage_mask(&record.source_id) {
        return Err(ref254("data.abs.missing_coverage_mask"));
    }
    Ok(())
}

/// Apply `mask` to `(EmittedRow, (x, y))` records in `mask.crs`.
///
/// - Any `Emitted` row whose coordinate lies OUTSIDE `mask.covered` becomes `RowState::NotObservable`
///   and its `Qty`/`Real` cells become `EmittedCell::Qty(None)` (never zero!).
/// - `RowState::Redacted` rows are preserved untouched (G-DATA-ABS NEVER re-decides quarantine's
///   `Redacted` classification!).
/// - `RowState::NotObservable` rows stay `NotObservable`.
pub fn apply_mask(rows: Vec<(EmittedRow, (f64, f64))>, mask: &CoverageMask) -> Vec<EmittedRow> {
    rows.into_iter()
        .map(|(mut row, pt)| {
            if row.state == RowState::Emitted && !mask::inside(mask, pt) {
                row.state = RowState::NotObservable;
                for cell in &mut row.cells {
                    if matches!(cell, EmittedCell::Qty(Some(_)) | EmittedCell::Real(_)) {
                        *cell = EmittedCell::Qty(None);
                    }
                }
            }
            row
        })
        .collect()
}

/// G-DATA-ABS zero-coercion and state-preservation check (`FFOREST-REF-254`, exit 3).
///
/// Refuses `254` if:
/// - `rows_in.len() != rows_out.len()`;
/// - any `NotObservable` input row was reclassified to `Emitted` or gained a numeric `Qty(Some(_))` / `Real(_)`;
/// - any `Redacted` input row was altered in state or had a `Qty(None)` cell coerced to a value
///   (including `0`);
/// - any individual `Qty(None)` cell in a non-emitted row was coerced to `Qty(Some(_))` or `Real(_)`.
pub fn check_absence(rows_in: &[EmittedRow], rows_out: &[EmittedRow]) -> Result<(), Refusal> {
    if rows_in.len() != rows_out.len() {
        return Err(ref254("data.abs.row_count_mismatch"));
    }
    for (rin, rout) in rows_in.iter().zip(rows_out.iter()) {
        if rin.row != rout.row || rin.cells.len() != rout.cells.len() {
            return Err(ref254("data.abs.row_shape_mismatch"));
        }
        match rin.state {
            RowState::Redacted => {
                if rout.state != RowState::Redacted {
                    return Err(ref254("data.abs.redacted_reclassified"));
                }
                for (cin, cout) in rin.cells.iter().zip(rout.cells.iter()) {
                    if matches!(cin, EmittedCell::Qty(None))
                        && matches!(cout, EmittedCell::Qty(Some(_)) | EmittedCell::Real(_))
                    {
                        return Err(ref254("data.abs.redacted_zero_coerced"));
                    }
                }
            }
            RowState::NotObservable => {
                if rout.state != RowState::NotObservable {
                    return Err(ref254("data.abs.not_observable_coerced"));
                }
                for (cin, cout) in rin.cells.iter().zip(rout.cells.iter()) {
                    if matches!(cin, EmittedCell::Qty(None))
                        && matches!(cout, EmittedCell::Qty(Some(_)) | EmittedCell::Real(_))
                    {
                        return Err(ref254("data.abs.not_observable_zero_coerced"));
                    }
                }
            }
            RowState::Emitted => {
                for (cin, cout) in rin.cells.iter().zip(rout.cells.iter()) {
                    if matches!(cin, EmittedCell::Qty(None))
                        && matches!(cout, EmittedCell::Qty(Some(_)) | EmittedCell::Real(_))
                    {
                        return Err(ref254("data.abs.cell_zero_coerced"));
                    }
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use fforest_core::authz::Label;
    use fforest_core::data_contract::{
        CoverageMask, DataSourceRecord, EmittedCell, EmittedRow, EvidenceMethod, LicenceTier,
        MvcTier, ProductRecord, RowState, Untrusted, decode,
    };
    use fforest_core::ids::{Digest32, MethodEditionId, Sha256};
    use fforest_core::lift::philox::philox4x32_10;
    use fforest_core::refusal::{REF_254, REF_256};
    use fforest_core::time::{ForestTime, RecordTime, TimeEvidence, TimeSource};
    use fforest_core::units::{BasisSet, ExactQty, MeasUnit, MeasurandId, QuantityKind};

    use super::*;

    const PROP_SEED: u64 = 0x5eed_0096_ca5e_0002;

    fn emitted_row(row: u64, mantissa: i128) -> EmittedRow {
        EmittedRow {
            row,
            state: RowState::Emitted,
            cells: vec![
                EmittedCell::Id(format!("id-{row}")),
                EmittedCell::Qty(Some(ExactQty::new(mantissa, 0, MeasUnit(1)))),
            ],
        }
    }

    fn mk_source(source_id: &str, mask_ref: Option<Digest32>) -> DataSourceRecord {
        DataSourceRecord {
            source_id: source_id.into(),
            canonical_url: "https://example.gov/data".into(),
            retrieved: RecordTime {
                lo: ForestTime::from_micros(1_772_323_200_000_000),
                hi: ForestTime::from_micros(1_772_323_200_000_000),
                evidence: TimeEvidence {
                    source: TimeSource::HostClock,
                    receipt: None,
                },
            },
            content_sha256: Sha256([0x12; 32]),
            terms_url: "https://example.gov/terms".into(),
            terms_sha256: Sha256([0x34; 32]),
            vintage_tag: "2025".into(),
            products: Vec::new(),
            coverage_mask_ref: mask_ref,
            licence: LicenceTier::T1PublicDomain,
            confidentiality: Label::public(),
            mvc_tier: MvcTier::Mvc0Wedge,
            dialect_id: "fx.v1".into(),
        }
    }

    #[test]
    fn ids_unflown_not_observable() {
        let mask: CoverageMask = decode(include_bytes!(
            "../../../../crates/fforest-core/tests/golden/data_contract/covmask_ids_extent.json"
        ))
        .unwrap();
        let out = apply_mask(
            vec![
                (emitted_row(1, 5), (225_000.0, 825_000.0)), // flown
                (emitted_row(2, 9), (100_000.0, 825_000.0)), // unflown
            ],
            &mask,
        );
        assert_eq!(out[0].state, RowState::Emitted);
        assert_eq!(out[1].state, RowState::NotObservable);
        assert_eq!(out[1].cells[1], EmittedCell::Qty(None));
    }

    #[test]
    fn gedi_north_of_51_6() {
        let mask: CoverageMask = decode(include_bytes!(
            "../../../../crates/fforest-core/tests/golden/data_contract/covmask_gedi.json"
        ))
        .unwrap();
        let out = apply_mask(
            vec![
                (emitted_row(1, 24), (-120.0, 51.5)),
                (emitted_row(2, 24), (-120.0, 51.7)),
            ],
            &mask,
        );
        assert_eq!(out[0].state, RowState::Emitted);
        assert_eq!(out[1].state, RowState::NotObservable);
        assert_eq!(out[1].cells[1], EmittedCell::Qty(None));
    }

    #[test]
    fn ssurgo_forprod_sparse() {
        let mask: CoverageMask = decode(include_bytes!(
            "../../../../crates/fforest-core/tests/golden/data_contract/covmask_ssurgo_forprod.json"
        ))
        .unwrap();
        let out = apply_mask(
            vec![
                (emitted_row(1, 80), (105_000.0, 905_000.0)), // covered poly 1
                (emitted_row(2, 80), (115_000.0, 905_000.0)), // gap between map units
                (emitted_row(3, 80), (125_000.0, 905_000.0)), // covered poly 2
            ],
            &mask,
        );
        assert_eq!(out[0].state, RowState::Emitted);
        assert_eq!(out[1].state, RowState::NotObservable);
        assert_eq!(out[1].cells[1], EmittedCell::Qty(None));
        assert_eq!(out[2].state, RowState::Emitted);
    }

    #[test]
    fn covmask_goldens_drive_masks() {
        let gedi: CoverageMask = decode(include_bytes!(
            "../../../../crates/fforest-core/tests/golden/data_contract/covmask_gedi.json"
        ))
        .unwrap();
        let ssurgo: CoverageMask = decode(include_bytes!(
            "../../../../crates/fforest-core/tests/golden/data_contract/covmask_ssurgo_forprod.json"
        ))
        .unwrap();
        let ids: CoverageMask = decode(include_bytes!(
            "../../../../crates/fforest-core/tests/golden/data_contract/covmask_ids_extent.json"
        ))
        .unwrap();

        assert!(mask::inside(&gedi, (0.0, 0.0)));
        assert!(!mask::inside(&gedi, (0.0, 52.0)));
        assert!(mask::inside(&ssurgo, (101_000.0, 901_000.0)));
        assert!(!mask::inside(&ssurgo, (112_000.0, 901_000.0)));
        assert!(mask::inside(&ids, (210_000.0, 810_000.0)));
        assert!(!mask::inside(&ids, (260_000.0, 810_000.0)));

        // Wrong mask (source_id or product_id mismatch) -> 254.
        let rec = mk_source(
            "nrcs.ssurgo.tx.2026",
            Some(Digest32::derive("TEST/mask", b"ssurgo")),
        );
        verify_mask_binding(&rec, Some("forprod"), Some(&ssurgo)).unwrap();
        assert_eq!(
            verify_mask_binding(&rec, Some("other"), Some(&ssurgo))
                .unwrap_err()
                .code(),
            REF_254
        );
        assert_eq!(
            verify_mask_binding(&rec, Some("forprod"), Some(&gedi))
                .unwrap_err()
                .code(),
            REF_254
        );
    }

    #[test]
    fn mask_hole_excluded() {
        let poly_with_hole = CoverageMask {
            source_id: "fx.ids.2025".into(),
            product_id: None,
            crs: "EPSG:5070".into(),
            covered: vec![
                "POLYGON((0 0,10 0,10 10,0 10,0 0),(3 3,7 3,7 7,3 7,3 3))".into(),
            ],
        };
        assert!(mask::inside(&poly_with_hole, (1.0, 1.0)));
        assert!(!mask::inside(&poly_with_hole, (5.0, 5.0))); // inside interior hole
        assert!(!mask::inside(&poly_with_hole, (11.0, 5.0)));

        let multi_with_hole = CoverageMask {
            source_id: "fx.ids.2025".into(),
            product_id: None,
            crs: "EPSG:5070".into(),
            covered: vec![
                "MULTIPOLYGON(((0 0,10 0,10 10,0 10,0 0),(2 2,8 2,8 8,2 8,2 2)),((20 0,30 0,30 10,20 10,20 0)))".into(),
            ],
        };
        assert!(mask::inside(&multi_with_hole, (1.0, 5.0)));
        assert!(!mask::inside(&multi_with_hole, (5.0, 5.0)));
        assert!(mask::inside(&multi_with_hole, (25.0, 5.0)));
    }

    #[test]
    fn mask_edge_half_open() {
        let m = CoverageMask {
            source_id: "fx.gedi.2025".into(),
            product_id: None,
            crs: "EPSG:4326".into(),
            covered: vec!["POLYGON((0 0,10 0,10 10,0 10,0 0))".into()],
        };
        // Lower and left edges included; upper and right edges excluded (adjacent tiles partition cleanly).
        assert!(mask::inside(&m, (0.0, 5.0)));
        assert!(mask::inside(&m, (5.0, 0.0)));
        assert!(mask::inside(&m, (0.0, 0.0)));
        assert!(!mask::inside(&m, (10.0, 5.0)));
        assert!(!mask::inside(&m, (5.0, 10.0)));
        assert!(!mask::inside(&m, (10.0, 10.0)));
    }

    #[test]
    fn method_per_product_only() {
        let p_sensor = ProductRecord {
            product_id: "gedi.l2a.rh98".into(),
            fields: vec!["rh98".into()],
            method: EvidenceMethod::SensorRetrieval,
            error_model: None,
            lineage: BTreeSet::from(["gedi.l2a".to_owned()]),
            native: None,
        };
        let p_model = ProductRecord {
            product_id: "gedi.l4a.agbd".into(),
            fields: vec!["agbd".into()],
            method: EvidenceMethod::ModelBasedEstimate,
            error_model: None,
            lineage: BTreeSet::from(["gedi.l2a".to_owned()]),
            native: None,
        };
        let mut src = mk_source("usgs.gedi.2026", Some(Digest32::derive("TEST", b"m")));
        src.products = vec![p_sensor, p_model];
        let meas = MeasurandId {
            kind: QuantityKind::Length,
            method: MethodEditionId("gedi-v2".into()),
            bases: BasisSet::new(),
        };
        let claim = ObservationClaim {
            measurand: &meas,
            single_pixel_stand_truth: false,
            evalid: None,
            multiple_evalids: false,
        };
        admits_measured_field(&src.products[0], "rh98", &claim).unwrap();
        assert_eq!(
            admits_measured_field(&src.products[1], "agbd", &claim)
                .unwrap_err()
                .code(),
            REF_256
        );
    }

    #[test]
    fn ldaf_star_stays_redacted() {
        let mask = CoverageMask {
            source_id: "ldaf.quarterly.2026".into(),
            product_id: None,
            crs: "EPSG:4326".into(),
            covered: vec!["POLYGON((-94 29,-89 29,-89 33,-94 33,-94 29))".into()],
        };
        let redacted = EmittedRow {
            row: 2,
            state: RowState::Redacted,
            cells: vec![
                EmittedCell::Id("area-2".into()),
                EmittedCell::Text(Untrusted("Pine Sawtimber".into())),
                EmittedCell::Qty(None),
            ],
        };
        // Even outside the mask, Redacted stays Redacted (never overwritten to NotObservable).
        let out = apply_mask(vec![(redacted.clone(), (-100.0, 40.0))], &mask);
        assert_eq!(out[0].state, RowState::Redacted);
        assert_eq!(out[0].cells[2], EmittedCell::Qty(None));
        check_absence(&[redacted], &out).unwrap();
    }

    #[test]
    fn zero_coercion_254() {
        // Trigger 1: mandatory IDS/GEDI/SSURGO/NAIP source missing `coverage_mask_ref`.
        for sid in [
            "usfs.ids.r8.2025",
            "usgs.gedi.l4a.2026",
            "nrcs.ssurgo.tx.2026",
            "usda.naip.ga.2025",
        ] {
            let src = mk_source(sid, None);
            let e = verify_mask_binding(&src, None, None).unwrap_err();
            assert_eq!(e.code(), REF_254);
            assert_eq!(e.exit().0, 3);
        }

        // Trigger 2: NotObservable coerced to 0 / Emitted.
        let r_na = EmittedRow {
            row: 1,
            state: RowState::NotObservable,
            cells: vec![EmittedCell::Qty(None)],
        };
        let r_zero_emitted = EmittedRow {
            row: 1,
            state: RowState::Emitted,
            cells: vec![EmittedCell::Qty(Some(ExactQty::new(0, 0, MeasUnit(1))))],
        };
        let e2 = check_absence(std::slice::from_ref(&r_na), &[r_zero_emitted]).unwrap_err();
        assert_eq!(e2.code(), REF_254);
        assert_eq!(e2.exit().0, 3);

        // Trigger 3: NotObservable keeping state but filling Qty(Some(0)).
        let r_zero_same_state = EmittedRow {
            row: 1,
            state: RowState::NotObservable,
            cells: vec![EmittedCell::Qty(Some(ExactQty::new(0, 0, MeasUnit(1))))],
        };
        assert_eq!(
            check_absence(&[r_na], &[r_zero_same_state])
                .unwrap_err()
                .code(),
            REF_254
        );

        // Trigger 4: Redacted coerced to 0 or reclassified to NotObservable.
        let r_red = EmittedRow {
            row: 2,
            state: RowState::Redacted,
            cells: vec![EmittedCell::Qty(None)],
        };
        let r_red_reclass = EmittedRow {
            row: 2,
            state: RowState::NotObservable,
            cells: vec![EmittedCell::Qty(None)],
        };
        assert_eq!(
            check_absence(&[r_red], &[r_red_reclass])
                .unwrap_err()
                .code(),
            REF_254
        );
    }

    #[test]
    fn adjacent_tiles_partition_prop_10k() {
        let tile_a = CoverageMask {
            source_id: "fx.t.2026".into(),
            product_id: None,
            crs: "EPSG:5070".into(),
            covered: vec!["POLYGON((0 0,10 0,10 10,0 10,0 0))".into()],
        };
        let tile_b = CoverageMask {
            source_id: "fx.t.2026".into(),
            product_id: None,
            crs: "EPSG:5070".into(),
            covered: vec!["POLYGON((10 0,20 0,20 10,10 10,10 0))".into()],
        };
        let key = [PROP_SEED as u32, (PROP_SEED >> 32) as u32];
        for case in 0u64..10_000 {
            let blk = philox4x32_10([case as u32, (case >> 32) as u32, 0, 0], key);
            // Include exact boundary integers regularly.
            let x = if case.is_multiple_of(5) {
                (blk[0] % 21) as f64
            } else {
                (blk[0] % 2000) as f64 * 0.01
            };
            let y = if case.is_multiple_of(7) {
                (blk[1] % 11) as f64
            } else {
                (blk[1] % 1000) as f64 * 0.01
            };
            let in_a = mask::inside(&tile_a, (x, y));
            let in_b = mask::inside(&tile_b, (x, y));
            // Half-open edges mean adjacent tiles NEVER overlap.
            assert!(!(in_a && in_b), "overlap at ({x},{y}) seed={PROP_SEED:#x}");
            let expected = (0.0..20.0).contains(&x) && (0.0..10.0).contains(&y);
            assert_eq!(in_a || in_b, expected, "gap at ({x},{y}) seed={PROP_SEED:#x}");
        }
    }
}
