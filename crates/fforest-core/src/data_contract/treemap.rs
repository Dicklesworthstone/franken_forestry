//! S0 TreeMap stand prior wire DTO crossing ingest -> main (BD-700; B3D-WP-05a-65).
//!
//! `mix` and `lists` are strictly sorted by `tm_id` with no duplicates; unsorted
//! or duplicate entries refuse 218 and are never re-sorted on decode.
//! Each `tpa: f32` must be finite; P-8 writes its exact `f64` widening.

use crate::{
    canonical::{self, Canonical, Error, Value, obj, require_fields},
    data_contract::SpeciesCode,
    ids::StandId,
    refusal::{REF_218, Refusal},
    time::VintageRef,
};

#[derive(Clone, Debug, PartialEq)]
pub struct TreeMapStandPrior {
    pub stand: StandId,
    pub vintage: VintageRef,
    /// `(tm_id, area_cm2)`, strictly sorted by `tm_id`, no duplicates.
    pub mix: Vec<(u32, u32)>,
    /// Per `tm_id` (strictly sorted by `tm_id`, no duplicates): `(species, 1-in DBH class, tpa)`.
    #[allow(clippy::type_complexity)]
    pub lists: Vec<(u32, Vec<(SpeciesCode, u8, f32)>)>,
}

impl TreeMapStandPrior {
    pub fn validate(&self) -> Result<(), Error> {
        StandId::from_value(&self.stand.to_value())?;
        VintageRef::from_value(&self.vintage.to_value())?;
        for pair in self.mix.windows(2) {
            if pair[0].0 >= pair[1].0 {
                return Err(Error::new(
                    0,
                    "TreeMapStandPrior.mix must be strictly sorted by tm_id with no duplicates",
                ));
            }
        }
        for pair in self.lists.windows(2) {
            if pair[0].0 >= pair[1].0 {
                return Err(Error::new(
                    0,
                    "TreeMapStandPrior.lists must be strictly sorted by tm_id with no duplicates",
                ));
            }
        }
        for (_, entries) in &self.lists {
            for (_, _, tpa) in entries {
                if !tpa.is_finite() {
                    return Err(Error::new(
                        0,
                        "TreeMapStandPrior tpa must be finite",
                    ));
                }
            }
        }
        Ok(())
    }

    pub fn check(self) -> Result<Self, Refusal> {
        self.validate().map_err(|_| {
            Refusal::at(REF_218, "data_contract.tree_map_stand_prior").expect("fixed refusal 218")
        })?;
        Ok(self)
    }

    pub fn to_p8(&self) -> Result<Vec<u8>, Refusal> {
        canonical::to_bytes(self).map_err(|_| {
            Refusal::at(REF_218, "data_contract.tree_map_stand_prior").expect("fixed refusal 218")
        })
    }

    pub fn from_p8(bytes: &[u8]) -> Result<Self, Refusal> {
        canonical::from_bytes(bytes).map_err(|_| {
            Refusal::at(REF_218, "data_contract.tree_map_stand_prior").expect("fixed refusal 218")
        })
    }
}

impl Canonical for TreeMapStandPrior {
    fn to_value(&self) -> Value {
        let mix = Value::Array(
            self.mix
                .iter()
                .map(|(tm_id, area_cm2)| Value::Array(vec![tm_id.to_value(), area_cm2.to_value()]))
                .collect(),
        );
        let lists = Value::Array(
            self.lists
                .iter()
                .map(|(tm_id, entries)| {
                    let rows = Value::Array(
                        entries
                            .iter()
                            .map(|(sp, dbh_cls, tpa)| {
                                let widened = f64::from(*tpa);
                                let norm = if widened == 0.0 { 0.0 } else { widened };
                                Value::Array(vec![
                                    sp.to_value(),
                                    dbh_cls.to_value(),
                                    Value::Float(norm),
                                ])
                            })
                            .collect(),
                    );
                    Value::Array(vec![tm_id.to_value(), rows])
                })
                .collect(),
        );
        obj([
            ("lists", lists),
            ("mix", mix),
            ("stand", self.stand.to_value()),
            ("vintage", self.vintage.to_value()),
        ])
    }

    fn from_value(v: &Value) -> Result<Self, Error> {
        require_fields(v, &["lists", "mix", "stand", "vintage"])?;
        let mix_arr = v
            .get("mix")
            .and_then(Value::as_array)
            .ok_or_else(|| Error::new(0, "TreeMapStandPrior.mix must be an array"))?;
        let mut mix = Vec::with_capacity(mix_arr.len());
        for row in mix_arr {
            let elems = row
                .as_array()
                .filter(|a| a.len() == 2)
                .ok_or_else(|| Error::new(0, "TreeMapStandPrior.mix entry must be a 2-tuple"))?;
            mix.push((u32::from_value(&elems[0])?, u32::from_value(&elems[1])?));
        }

        let lists_arr = v
            .get("lists")
            .and_then(Value::as_array)
            .ok_or_else(|| Error::new(0, "TreeMapStandPrior.lists must be an array"))?;
        let mut lists = Vec::with_capacity(lists_arr.len());
        for row in lists_arr {
            let elems = row
                .as_array()
                .filter(|a| a.len() == 2)
                .ok_or_else(|| Error::new(0, "TreeMapStandPrior.lists entry must be a 2-tuple"))?;
            let tm_id = u32::from_value(&elems[0])?;
            let stem_arr = elems[1]
                .as_array()
                .ok_or_else(|| Error::new(0, "TreeMapStandPrior.lists stem list must be array"))?;
            let mut stems = Vec::with_capacity(stem_arr.len());
            for s in stem_arr {
                let se = s
                    .as_array()
                    .filter(|a| a.len() == 3)
                    .ok_or_else(|| Error::new(0, "TreeMapStandPrior stem entry must be 3-tuple"))?;
                let sp = SpeciesCode::from_value(&se[0])?;
                let cls = u8::from_value(&se[1])?;
                let raw = f64::from_value(&se[2])?;
                if !raw.is_finite() {
                    return Err(Error::new(0, "TreeMapStandPrior tpa must be finite"));
                }
                let tpa = raw as f32;
                if !tpa.is_finite() || f64::from(tpa) != raw {
                    return Err(Error::new(
                        0,
                        "TreeMapStandPrior tpa is not an exact f32 widening",
                    ));
                }
                stems.push((sp, cls, tpa));
            }
            lists.push((tm_id, stems));
        }

        let out = Self {
            stand: StandId::from_value(v.get("stand").expect("checked"))?,
            vintage: VintageRef::from_value(v.get("vintage").expect("checked"))?,
            mix,
            lists,
        };
        out.validate()?;
        Ok(out)
    }
}
