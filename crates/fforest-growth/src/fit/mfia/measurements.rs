//! Bind the exact ordered inputs to each fitted equation. A publisher can
//! reissue corrected measurements under an unchanged inventory identifier.
//! Bound peak P-8 scratch space by hashing batches of 256 rows in order.
use super::{ConditionId, ConditionTerms, MfiaDesign, SiteTerms};
use fforest_core::canonical::{Canonical, Value, obj};
use fforest_core::ids::Digest32;
use fforest_core::refusal::Refusal;

fn id(x: ConditionId) -> Value {
    Value::Array(vec![
        x.county.to_value(),
        x.pair_id.to_value(),
        u32::from(x.previous_id).to_value(),
    ])
}
fn site(x: &SiteTerms) -> Value {
    Value::Array(vec![
        x.slope.to_value(),
        x.slope_cos_aspect.to_value(),
        x.slope_sin_aspect.to_value(),
        x.eco.to_value(),
        x.water_mm_y.to_value(),
    ])
}
fn terms(x: &ConditionTerms) -> Value {
    Value::Array(vec![
        site(&x.site),
        x.si_ft.to_value(),
        x.ba_ft2_ac.to_value(),
    ])
}

#[allow(clippy::result_large_err)]
fn batches<T>(rows: &[T], row: impl Fn(&T) -> Value) -> Result<Value, Refusal> {
    let mut out = Vec::new();
    for part in rows.chunks(256) {
        let bytes = fforest_core::canonical::encode(&Value::Array(part.iter().map(&row).collect()))
            .map_err(|_| super::bad("growth.mfia.design_batch"))?;
        out.push(Digest32::derive("MfiaDesignBatch", &bytes).to_value());
    }
    Ok(Value::Array(out))
}

impl MfiaDesign {
    /// Includes the interval and censoring data, every predictor, observed
    /// heights and entrant measurements, and each training county's range.
    /// Population, cut, selection, protocol and support are bound separately.
    #[allow(clippy::result_large_err)]
    pub fn design_digest(&self) -> Result<Digest32, Refusal> {
        let ranges = self
            .initial_by_county
            .iter()
            .map(|(county, (lo, hi))| {
                Value::Array(vec![county.to_value(), lo.to_value(), hi.to_value()])
            })
            .collect();
        let v = obj([
            ("ranges", Value::Array(ranges)),
            (
                "stems",
                batches(&self.stems, |s| {
                    Value::Array(vec![
                        id(s.id),
                        terms(&s.condition),
                        s.remper_y.to_value(),
                        s.initial_dbh_in.to_value(),
                        s.final_dbh_in.to_value(),
                        s.ln_crown_fraction.to_value(),
                        s.relht.to_value(),
                        s.pbal_ft2_ac.to_value(),
                        s.censoring.to_value(),
                    ])
                })?,
            ),
            (
                "heights",
                batches(&self.heights, |h| {
                    Value::Array(vec![
                        id(h.id),
                        site(&h.site),
                        h.site_tree.to_value(),
                        h.dbh_in.to_value(),
                        h.height_ft.to_value(),
                    ])
                })?,
            ),
            (
                "ingrowth",
                batches(&self.ingrowth, |r| {
                    Value::Array(vec![
                        id(r.id),
                        (r.initial_loblolly as u64).to_value(),
                        terms(&r.terms),
                        r.exposure_y.to_value(),
                        (r.count as u64).to_value(),
                    ])
                })?,
            ),
            (
                "entrant_dbh_in",
                batches(&self.entrant_dbh_in, Canonical::to_value)?,
            ),
        ]);
        let bytes = fforest_core::canonical::encode(&v)
            .map_err(|_| super::bad("growth.mfia.design_digest"))?;
        Ok(Digest32::derive("MfiaDesign", &bytes))
    }
}
