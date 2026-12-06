//! Pure S0 G-DATA-OBS (`255`, `256`, `273`) and G-DATA-SYNTH (`259`) guards
//! (`BD-096`, §33.4–§33.6, INV-DATA-4).
//!
//! Shared between `fforest-ingest::compile` and `main` (std-only, zero I/O).

use std::collections::BTreeSet;

use crate::canonical::{Canonical, Error, Value, obj, require_fields};
use crate::ids::EvalId;
use crate::refusal::{REF_255, REF_256, REF_259, REF_273, Refusal};
use crate::units::MeasurandId;

use super::licence_check::locator_segment;
use super::{EvidenceMethod, ProductRecord, ValidationCorpusManifest, admits_measured};

/// Provenance flags carried by a compiled Landbase entering a real-data gate (`BD-096`, `259`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LandbaseProvenance {
    pub landbase_id: String,
    pub synthetic: bool,
    /// True when produced on a `Transferred` oracle lane (never admitted as real gate truth).
    pub transferred: bool,
}

impl Canonical for LandbaseProvenance {
    fn to_value(&self) -> Value {
        obj([
            ("landbase_id", self.landbase_id.to_value()),
            ("synthetic", self.synthetic.to_value()),
            ("transferred", self.transferred.to_value()),
        ])
    }

    fn from_value(value: &Value) -> Result<Self, Error> {
        require_fields(value, &["landbase_id", "synthetic", "transferred"])?;
        Ok(Self {
            landbase_id: String::from_value(value.get("landbase_id").expect("checked"))?,
            synthetic: bool::from_value(value.get("synthetic").expect("checked"))?,
            transferred: bool::from_value(value.get("transferred").expect("checked"))?,
        })
    }
}

/// Claim context passed to [`admits_measured_field`] for G-DATA-OBS checks (`255`, `256`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservationClaim<'a> {
    pub measurand: &'a MeasurandId,
    /// True when a single imputed pixel (e.g. one 30 m TreeMap cell) is offered as stand truth.
    pub single_pixel_stand_truth: bool,
    /// Single pinned FIA `EVALID` bound to a `DesignBasedEstimate`.
    pub evalid: Option<&'a EvalId>,
    /// True when multiple EVALIDs were pooled without a panel model.
    pub multiple_evalids: bool,
}

/// G-DATA-OBS field-level admission check (`255` before `256`, exit 3).
///
/// - Refuses `FFOREST-REF-255` if `product.method == Imputation` and `claim.single_pixel_stand_truth`.
/// - Refuses `FFOREST-REF-256` if `field` is absent from a non-empty `product.fields` list,
///   if `product.method` is `ModelBasedEstimate`/`Imputation`/`Simulation`, or if
///   `DesignBasedEstimate` lacks a single pinned `evalid`.
pub fn admits_measured_field(
    product: &ProductRecord,
    field: &str,
    claim: &ObservationClaim<'_>,
) -> Result<(), Refusal> {
    let seg = locator_segment(&product.product_id);
    if product.method == EvidenceMethod::Imputation && claim.single_pixel_stand_truth {
        return Err(
            Refusal::at(REF_255, format!("data.obs.single_pixel_imputation.{seg}"))
                .expect("owned refusal 255"),
        );
    }
    if !product.fields.is_empty() && !product.fields.iter().any(|f| f == field) {
        return Err(Refusal::at(
            REF_256,
            format!("data.obs.undeclared_field.{seg}.{}", locator_segment(field)),
        )
        .expect("owned refusal 256"));
    }
    admits_measured(product.method)?;
    if product.method == EvidenceMethod::DesignBasedEstimate
        && (claim.evalid.is_none() || claim.multiple_evalids)
    {
        return Err(
            Refusal::at(REF_256, format!("data.obs.design_estimate_evalid.{seg}"))
                .expect("owned refusal 256"),
        );
    }
    Ok(())
}

/// Admit a spatial imputation product strictly as a stand-polygon prior (never `Measured`).
///
/// A single-pixel cell offered as stand truth refuses `FFOREST-REF-255` (exit 3); a stand-polygon
/// aggregate (`single_pixel_stand_truth == false`) passes as a prior (callers still record it as
/// prior evidence, never `Measured`).
pub fn admits_stand_prior(
    product: &ProductRecord,
    single_pixel_stand_truth: bool,
) -> Result<(), Refusal> {
    if product.method == EvidenceMethod::Imputation && single_pixel_stand_truth {
        return Err(Refusal::at(
            REF_255,
            format!(
                "data.obs.single_pixel_imputation.{}",
                locator_segment(&product.product_id)
            ),
        )
        .expect("owned refusal 255"));
    }
    Ok(())
}

/// Partition `products` into connected components under shared calibration/training `lineage`
/// (reflexive/symmetric/transitive closure of non-empty `lineage` intersection or direct
/// `product_id` reference in `lineage`). Returned groups are sorted deterministically by their
/// lexicographically smallest `product_id`.
pub fn independent_groups(products: &[&ProductRecord]) -> Vec<BTreeSet<String>> {
    let n = products.len();
    if n == 0 {
        return Vec::new();
    }
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    fn unite(parent: &mut [usize], a: usize, b: usize) {
        let ra = find(parent, a);
        let rb = find(parent, b);
        if ra != rb {
            if ra < rb {
                parent[rb] = ra;
            } else {
                parent[ra] = rb;
            }
        }
    }

    for i in 0..n {
        for j in (i + 1)..n {
            let a = products[i];
            let b = products[j];
            let shares = a.product_id == b.product_id
                || !a.lineage.is_disjoint(&b.lineage)
                || a.lineage.contains(&b.product_id)
                || b.lineage.contains(&a.product_id);
            if shares {
                unite(&mut parent, i, j);
            }
        }
    }

    let mut buckets: std::collections::BTreeMap<usize, BTreeSet<String>> =
        std::collections::BTreeMap::new();
    for (i, p) in products.iter().enumerate() {
        let root = find(&mut parent, i);
        buckets.entry(root).or_default().insert(p.product_id.clone());
    }
    let mut groups: Vec<BTreeSet<String>> = buckets.into_values().collect();
    groups.sort_by(|a, b| a.iter().cmp(b.iter()));
    groups
}

/// Check that `claimed_confirmations` does not exceed the number of independent lineage groups
/// (`FFOREST-REF-273`, exit 3).
pub fn check_independent_confirmations(
    products: &[&ProductRecord],
    claimed_confirmations: usize,
) -> Result<Vec<BTreeSet<String>>, Refusal> {
    let groups = independent_groups(products);
    if claimed_confirmations > groups.len() {
        return Err(Refusal::at(
            REF_273,
            format!(
                "data.obs.shared_lineage.claimed_{claimed_confirmations}_max_{}",
                groups.len()
            ),
        )
        .expect("owned refusal 273"));
    }
    Ok(groups)
}

/// G-DATA-SYNTH (`FFOREST-REF-259`, exit 8): reject any `synthetic: true` validation corpus
/// manifest or any synthetic / `Transferred` oracle-lane Landbase at real-data gates.
pub fn require_real(
    manifest: &ValidationCorpusManifest,
    landbases: &[LandbaseProvenance],
) -> Result<(), Refusal> {
    if manifest.synthetic {
        return Err(Refusal::at(
            REF_259,
            format!(
                "data.synth.manifest.{}",
                locator_segment(&manifest.corpus_id)
            ),
        )
        .expect("owned refusal 259"));
    }
    for lb in landbases {
        if lb.synthetic || lb.transferred {
            return Err(Refusal::at(
                REF_259,
                format!("data.synth.landbase.{}", locator_segment(&lb.landbase_id)),
            )
            .expect("owned refusal 259"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_contract::{LicenceSet, MvcTier, NativeSupport, decode, encode};
    use crate::ids::{Digest32, MethodEditionId};
    use crate::lift::philox::philox4x32_10;
    use crate::units::{BasisSet, QuantityKind};

    const PROP_SEED: u64 = 0x5eed_0096_0b50_0001;

    fn dummy_measurand(kind: QuantityKind, method: &str) -> MeasurandId {
        MeasurandId {
            kind,
            method: MethodEditionId(method.into()),
            bases: BasisSet::new(),
        }
    }

    fn mk_product(
        id: &str,
        fields: &[&str],
        method: EvidenceMethod,
        lineage: &[&str],
        native: Option<NativeSupport>,
    ) -> ProductRecord {
        ProductRecord {
            product_id: id.into(),
            fields: fields.iter().map(|s| (*s).to_owned()).collect(),
            method,
            error_model: Some(Digest32::derive("TEST/error-model", id.as_bytes())),
            lineage: lineage.iter().map(|s| (*s).to_owned()).collect(),
            native,
        }
    }

    #[test]
    fn obs_method_split() {
        let rh98 = mk_product(
            "gedi.l2a.rh98",
            &["rh98"],
            EvidenceMethod::SensorRetrieval,
            &["gedi.l2a"],
            Some(NativeSupport {
                cell_m: 25.0,
                positional_rmse_m: Some(10.0),
            }),
        );
        let l4a = mk_product(
            "gedi.l4a.agbd",
            &["agbd"],
            EvidenceMethod::ModelBasedEstimate,
            &["gedi.l2a", "gedi.cal_plots"],
            Some(NativeSupport {
                cell_m: 25.0,
                positional_rmse_m: Some(10.0),
            }),
        );
        let l4b = mk_product(
            "gedi.l4b.agbd",
            &["agbd"],
            EvidenceMethod::ModelBasedEstimate,
            &["gedi.l4a", "gedi.l2a", "gedi.cal_plots"],
            Some(NativeSupport {
                cell_m: 1000.0,
                positional_rmse_m: None,
            }),
        );
        let nsvb = mk_product(
            "fia.nsvb.biomass",
            &["drybio_ag"],
            EvidenceMethod::ModelBasedEstimate,
            &["fia.nsvb"],
            None,
        );
        let dbh = mk_product(
            "fia.tree.dbh",
            &["dia"],
            EvidenceMethod::DirectMeasurement,
            &["fia.plot"],
            None,
        );

        let m_len = dummy_measurand(QuantityKind::Length, "gedi-l2a-v2");
        let m_mass = dummy_measurand(QuantityKind::Mass, "biomass-v1");
        let claim_ok = ObservationClaim {
            measurand: &m_len,
            single_pixel_stand_truth: false,
            evalid: None,
            multiple_evalids: false,
        };
        let claim_mass = ObservationClaim {
            measurand: &m_mass,
            single_pixel_stand_truth: false,
            evalid: None,
            multiple_evalids: false,
        };

        admits_measured_field(&rh98, "rh98", &claim_ok).unwrap();
        admits_measured_field(&dbh, "dia", &claim_ok).unwrap();

        let e_l4a = admits_measured_field(&l4a, "agbd", &claim_mass).unwrap_err();
        assert_eq!(e_l4a.code(), REF_256);
        assert_eq!(e_l4a.exit().0, 3);

        let e_nsvb = admits_measured_field(&nsvb, "drybio_ag", &claim_mass).unwrap_err();
        assert_eq!(e_nsvb.code(), REF_256);
        assert_eq!(e_nsvb.exit().0, 3);

        // L4A and L4B counted as 2 confirmations refuse 273; 1 passes.
        let e_dup = check_independent_confirmations(&[&l4a, &l4b], 2).unwrap_err();
        assert_eq!(e_dup.code(), REF_273);
        assert_eq!(e_dup.exit().0, 3);
        assert_eq!(check_independent_confirmations(&[&l4a, &l4b], 1).unwrap().len(), 1);
        assert_eq!(
            check_independent_confirmations(&[&l4a, &l4b, &dbh], 2)
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn single_pixel_treemap_255() {
        let tm = mk_product(
            "usfs.treemap.2023",
            &["cn", "ba"],
            EvidenceMethod::Imputation,
            &["fia.plot", "landfire.2023"],
            Some(NativeSupport {
                cell_m: 30.0,
                positional_rmse_m: Some(15.0),
            }),
        );
        let m = dummy_measurand(QuantityKind::Area, "ba-v1");
        let single_px = ObservationClaim {
            measurand: &m,
            single_pixel_stand_truth: true,
            evalid: None,
            multiple_evalids: false,
        };
        let stand_agg = ObservationClaim {
            measurand: &m,
            single_pixel_stand_truth: false,
            evalid: None,
            multiple_evalids: false,
        };
        let e255 = admits_measured_field(&tm, "ba", &single_px).unwrap_err();
        assert_eq!(e255.code(), REF_255);
        assert_eq!(e255.exit().0, 3);

        // Stand-polygon aggregate passes as a prior, still refuses 256 if offered as Measured.
        admits_stand_prior(&tm, false).unwrap();
        assert_eq!(admits_stand_prior(&tm, true).unwrap_err().code(), REF_255);
        let e256 = admits_measured_field(&tm, "ba", &stand_agg).unwrap_err();
        assert_eq!(e256.code(), REF_256);
    }

    #[test]
    fn design_based_one_evalid() {
        let eval = mk_product(
            "usfs.fia.evalidator",
            &["volcfnet"],
            EvidenceMethod::DesignBasedEstimate,
            &["fia.plot"],
            None,
        );
        let m = dummy_measurand(QuantityKind::Volume, "fia-vol-v1");
        let eid = EvalId("132023".into());
        let ok = ObservationClaim {
            measurand: &m,
            single_pixel_stand_truth: false,
            evalid: Some(&eid),
            multiple_evalids: false,
        };
        admits_measured_field(&eval, "volcfnet", &ok).unwrap();

        let missing = ObservationClaim {
            evalid: None,
            ..ok.clone()
        };
        assert_eq!(
            admits_measured_field(&eval, "volcfnet", &missing)
                .unwrap_err()
                .code(),
            REF_256
        );
        let pooled = ObservationClaim {
            multiple_evalids: true,
            ..ok
        };
        assert_eq!(
            admits_measured_field(&eval, "volcfnet", &pooled)
                .unwrap_err()
                .code(),
            REF_256
        );
    }

    #[test]
    fn product_record_round_trip() {
        let p = mk_product(
            "gedi.l2a.rh98",
            &["rh98", "quality_flag"],
            EvidenceMethod::SensorRetrieval,
            &["gedi.l2a", "gedi.l1b"],
            Some(NativeSupport {
                cell_m: 25.0,
                positional_rmse_m: Some(10.2),
            }),
        );
        let bytes = encode(&p).unwrap();
        let decoded: ProductRecord = decode(&bytes).unwrap();
        assert_eq!(decoded, p);
        assert_eq!(encode(&decoded).unwrap(), bytes);
    }

    #[test]
    fn synthetic_real_gate_259() {
        let real_manifest = ValidationCorpusManifest {
            corpus_id: "mvc0-real".into(),
            tier: MvcTier::Mvc0Wedge,
            synthetic: false,
            sources: Vec::new(),
            licences: LicenceSet::empty(),
            notice_bundle_sha256: None,
            compiled_landbase_digests: Vec::new(),
            analog_mill_universe: None,
            terrain_thresholds: None,
            pair_corpora: Vec::new(),
        };
        let real_lb = LandbaseProvenance {
            landbase_id: "lb-real".into(),
            synthetic: false,
            transferred: false,
        };
        require_real(&real_manifest, &[real_lb]).unwrap();

        let mut synth_manifest = real_manifest.clone();
        synth_manifest.synthetic = true;
        let err_m = require_real(&synth_manifest, &[]).unwrap_err();
        assert_eq!(err_m.code(), REF_259);
        assert_eq!(err_m.exit().0, 8);

        let transferred_lb = LandbaseProvenance {
            landbase_id: "lb-oracle".into(),
            synthetic: false,
            transferred: true,
        };
        let err_lb = require_real(&real_manifest, &[transferred_lb]).unwrap_err();
        assert_eq!(err_lb.code(), REF_259);
        assert_eq!(err_lb.exit().0, 8);

        // Missing `synthetic` field on wire refuses 218 on decode.
        let raw = encode(&real_manifest).unwrap();
        let txt = String::from_utf8(raw).unwrap();
        let stripped = txt.replace(",\"synthetic\":false", "");
        assert!(decode::<ValidationCorpusManifest>(stripped.as_bytes()).is_err());
    }

    #[test]
    fn independent_groups_prop_10k() {
        let key = [PROP_SEED as u32, (PROP_SEED >> 32) as u32];
        let tags = ["l0", "l1", "l2", "l3", "l4", "l5"];
        for case in 0u64..10_000 {
            let blk = philox4x32_10([case as u32, (case >> 32) as u32, 0, 0], key);
            let count = (blk[0] % 6) as usize + 1;
            let mut prods = Vec::with_capacity(count);
            for i in 0..count {
                let bits = (blk[(i / 2) % 4] >> ((i % 2) * 8)) & 0x3f;
                let mut lin = BTreeSet::new();
                for (t, tag) in tags.iter().enumerate() {
                    if (bits >> t) & 1 == 1 {
                        lin.insert((*tag).to_owned());
                    }
                }
                prods.push(ProductRecord {
                    product_id: format!("p{i}"),
                    fields: vec!["x".into()],
                    method: EvidenceMethod::DirectMeasurement,
                    error_model: None,
                    lineage: lin,
                    native: None,
                });
            }
            let fwd: Vec<&ProductRecord> = prods.iter().collect();
            let rev: Vec<&ProductRecord> = prods.iter().rev().collect();
            let g_fwd = independent_groups(&fwd);
            let g_rev = independent_groups(&rev);
            // Permutation invariance.
            assert_eq!(g_fwd, g_rev, "seed={PROP_SEED:#x} case={case}");
            // Exact partition of product ids.
            let total: usize = g_fwd.iter().map(BTreeSet::len).sum();
            assert_eq!(total, count, "seed={PROP_SEED:#x} case={case}");
            // Shared lineage implies same component.
            for i in 0..count {
                for j in (i + 1)..count {
                    if !prods[i].lineage.is_disjoint(&prods[j].lineage) {
                        let same = g_fwd
                            .iter()
                            .any(|g| g.contains(&prods[i].product_id) && g.contains(&prods[j].product_id));
                        assert!(same, "seed={PROP_SEED:#x} case={case}");
                    }
                }
            }
            // Bounds check for 273.
            assert!(check_independent_confirmations(&fwd, g_fwd.len()).is_ok());
            assert_eq!(
                check_independent_confirmations(&fwd, g_fwd.len() + 1)
                    .unwrap_err()
                    .code(),
                REF_273
            );
        }
    }
}
