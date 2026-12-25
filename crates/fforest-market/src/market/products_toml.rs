//! `FMT-PRODUCT-1` (`registries/products.toml`) §30.6 TOML reader, canonical row hashing,
//! multi-product qualification, single-sale custody guard (`165`), treatment mismatch refusal
//! (`161`), and standard-edition supersession staling (`214`) (§17.4, §19.9, `BD-703`,
//! `B3D-WP-06b-12`, Gemini §4).
//!
//! Pure K2 module (`BitwisePortable`, zero `HashMap` iteration). Builds directly on the core
//! types in [`super::products`] without duplicating physical/commercial structures.

use super::products::{
    IntendedUseSpec, LogFacts, MaterialIdentity, MoistureBand, MoistureBasis, ProductEvidence,
    ProductRegistration, ProductRegistry, ProductSpec, SalesSku, StandardEdition,
};
use fforest_core::canonical::{self, Canonical, Value, obj};
use fforest_core::ids::{
    Digest32, EvidenceRef, GradeId, LotId, MethodEditionId, Sha256, SpeciesId, valid_key,
};
use fforest_core::money::wide::WorkBudget;
use fforest_core::refusal::RefusalCode;
use fforest_core::registry::{self, Table as TomlTable, Value as TomlValue};
use fforest_core::units::{
    BasisSet, BasisTag, EvidenceClass, ExactQty, MeasUnit, MeasurandId, MeasuredQty, ProductClass,
    QuantityKind, Ratio, RuleEditionId, UnitRegistry,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

/// Domain-separation context for `FMT-PRODUCT-1` row digests (§17.4).
pub const FMT_PRODUCT_DOMAIN: &str = "FMT-PRODUCT-1";

/// Domain-separation context for the sorted `FMT-PRODUCT-1` manifest digest.
pub const FMT_PRODUCT_MANIFEST_DOMAIN: &str = "FMT-PRODUCT-1/manifest";

/// Refusal code for treatment/use-category mismatch (`FFOREST-REF-161`, exit 3).
pub const REF_PRODUCT_PREREQ_UNMET: RefusalCode = RefusalCode(161);

/// Refusal code for selling the same physical volume twice (`FFOREST-REF-165`, exit 8).
pub const REF_PRODUCT_DOUBLE_SELL: RefusalCode = RefusalCode(165);

/// Refusal code for citing a superseded standard edition (`FFOREST-REF-214`, exit 6; 164 retired).
pub const REF_PRODUCT_STALE_EDITION: RefusalCode = RefusalCode(214);

/// Refusal code for invalid/malformed product registry rows (`FFOREST-REF-218`, exit 8).
pub const REF_PRODUCT_INVALID: RefusalCode = RefusalCode(218);

/// Refusal code for TOML outside the §30.6 subset (`FFOREST-REF-527`, exit 8).
pub const REF_PRODUCT_SUBSET: RefusalCode = RefusalCode(527);

/// Structured refusal from loading or checking `FMT-PRODUCT-1`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProductTomlError {
    pub code: RefusalCode,
    pub exit: u8,
    pub field: String,
    pub detail: String,
    pub fix_cmd: Option<String>,
    pub requires_input: Option<String>,
}

impl ProductTomlError {
    pub fn invalid(field: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            code: REF_PRODUCT_INVALID,
            exit: 8,
            field: field.into(),
            detail: detail.into(),
            fix_cmd: None,
            requires_input: None,
        }
    }

    pub fn subset(detail: impl Into<String>) -> Self {
        Self {
            code: REF_PRODUCT_SUBSET,
            exit: 8,
            field: "registry.toml".to_owned(),
            detail: detail.into(),
            fix_cmd: None,
            requires_input: None,
        }
    }

    pub fn prereq_unmet(field: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            code: REF_PRODUCT_PREREQ_UNMET,
            exit: 3,
            field: field.into(),
            detail: detail.into(),
            fix_cmd: None,
            requires_input: Some("quote holder: supply live prerequisite".to_owned()),
        }
    }

    pub fn double_sell(lot: LotId, detail: impl Into<String>) -> Self {
        Self {
            code: REF_PRODUCT_DOUBLE_SELL,
            exit: 8,
            field: "woodflow.custody.lot".to_owned(),
            detail: detail.into(),
            fix_cmd: Some(format!("fforest woodflow reconcile --lot {}", lot.0)),
            requires_input: None,
        }
    }

    pub fn stale_edition(
        card_kind: StaledCardKind,
        old_edition: &RuleEditionId,
        replacement: &RuleEditionId,
    ) -> Self {
        Self {
            code: REF_PRODUCT_STALE_EDITION,
            exit: 6,
            field: format!("card.{}.edition", card_kind.as_str()),
            detail: format!(
                "{} cites superseded edition '{}' (superseded by '{}')",
                card_kind.as_str(),
                old_edition.0,
                replacement.0
            ),
            fix_cmd: None,
            requires_input: None,
        }
    }
}

impl fmt::Display for ProductTomlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FFOREST-REF-{} (exit {}) [{}]: {}",
            self.code.0, self.exit, self.field, self.detail
        )
    }
}

impl std::error::Error for ProductTomlError {}

/// Card families staled (`FFOREST-REF-214`, exit 6) when a standard edition is superseded (`B3D-WP-06b-12`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum StaledCardKind {
    FixedOutletPrice,
    SaleContract,
    OutletOffer,
    PriceMatrix,
}

impl StaledCardKind {
    pub const ALL: [Self; 4] = [
        Self::FixedOutletPrice,
        Self::SaleContract,
        Self::OutletOffer,
        Self::PriceMatrix,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FixedOutletPrice => "FixedOutletPrice",
            Self::SaleContract => "SaleContract",
            Self::OutletOffer => "OutletOffer",
            Self::PriceMatrix => "PriceMatrix",
        }
    }
}

/// One decoded, hashed `[[product_spec]]` row from `registries/products.toml`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProductSpecRow {
    pub id: String,
    pub spec: ProductSpec,
    pub quantity_unit: MeasUnit,
    pub evidence: EvidenceClass,
    pub fixture: bool,
    pub digest: Digest32,
}

/// Validated `FMT-PRODUCT-1` registry loaded from `registries/products.toml`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProductTomlRegistry {
    standards: BTreeMap<RuleEditionId, StandardEdition>,
    rows: BTreeMap<String, ProductSpecRow>,
    skus: BTreeMap<String, String>,
    superseded: BTreeMap<RuleEditionId, RuleEditionId>,
    manifest_digest: Digest32,
}

/// Pure physical + commercial qualification check (`BD-703` Reader Rule 4).
///
/// A log qualifies iff its physical facts satisfy every present [`MaterialIdentity`] and
/// top-level [`ProductSpec`] bound (including `max_sed_mm` and `max_butt_dib_mm` per Gemini §4)
/// and its intended-use facts satisfy any present [`IntendedUseSpec`] (including `retention`
/// minimum, `penetration`, `acceptance`, and `certification`).
pub fn qualifies(log: &LogFacts, spec: &ProductSpec) -> bool {
    if !spec.species.is_empty() && !spec.species.contains(&log.species) {
        return false;
    }
    if spec.min_sed_mm.is_some_and(|n| log.sed_mm < n) {
        return false;
    }
    if spec.max_sed_mm.is_some_and(|n| log.sed_mm > n) {
        return false;
    }
    if spec.max_butt_dib_mm.is_some_and(|n| log.butt_dib_mm > n) {
        return false;
    }
    if spec.min_len_mm.is_some_and(|n| log.len_mm < n) {
        return false;
    }
    if let Some(g) = &spec.grade
        && log.visual_grade.as_ref() != Some(g)
    {
        return false;
    }

    if let Some(mat) = &spec.material {
        if !mat.species.is_empty() && !mat.species.contains(&log.species) {
            return false;
        }
        if mat.min_sed_mm.is_some_and(|n| log.sed_mm < n) {
            return false;
        }
        if mat.max_sed_mm.is_some_and(|n| log.sed_mm > n) {
            return false;
        }
        if mat.max_butt_dib_mm.is_some_and(|n| log.butt_dib_mm > n) {
            return false;
        }
        if mat.min_len_mm.is_some_and(|n| log.len_mm < n) {
            return false;
        }
        if let Some(max_sweep) = mat.max_sweep_mm_m {
            let Some(actual) = log.sweep_mm_m else {
                return false;
            };
            if ratio_gt(actual, max_sweep) {
                return false;
            }
        }
        if let Some(limit) = mat.defect_limit {
            let Some(actual) = log.defect_fraction else {
                return false;
            };
            if ratio_gt(actual, limit) {
                return false;
            }
        }
        if let Some(band) = &mat.mc_band {
            let Some(mc) = &log.moisture else {
                return false;
            };
            if mc.basis != band.basis
                || ratio_lt(mc.fraction, band.lo)
                || ratio_gt(mc.fraction, band.hi)
            {
                return false;
            }
        }
    }

    if let Some(sku) = &spec.sku {
        let u = &sku.use_spec;
        let requires_quality_edition = u.visual_grade.is_some()
            || u.structural_grade.is_some()
            || u.treatment_use_cat.is_some()
            || u.penetration.is_some()
            || u.acceptance.is_some();
        if requires_quality_edition && log.quality_edition.as_ref() != Some(&u.edition) {
            return false;
        }
        if let Some(g) = &u.visual_grade
            && log.visual_grade.as_ref() != Some(g)
        {
            return false;
        }
        if let Some(sg) = &u.structural_grade
            && log.structural_grade.as_ref() != Some(sg)
        {
            return false;
        }
        if let Some(uc) = &u.treatment_use_cat
            && log.treatment_use_cat.as_ref() != Some(uc)
        {
            return false;
        }
        if let Some(min_ret) = &u.retention {
            let Some(actual_ret) = &log.retention else {
                return false;
            };
            let mut work = WorkBudget::new(10_000).expect("retention comparison work budget");
            if actual_ret.unit() != min_ret.unit()
                || actual_ret.measurand() != min_ret.measurand()
                || !matches!(
                    actual_ret.fraction().cmp(min_ret.fraction(), &mut work),
                    Ok(std::cmp::Ordering::Equal | std::cmp::Ordering::Greater)
                )
            {
                return false;
            }
        }
        if let Some(pen) = &u.penetration
            && log.penetration.as_ref() != Some(pen)
        {
            return false;
        }
        if let Some(acc) = &u.acceptance
            && log.acceptance.as_ref() != Some(acc)
        {
            return false;
        }
        for cert in &u.certification {
            if !log.certification.contains(cert) {
                return false;
            }
        }
    }

    true
}

/// Exact comparison `a > b` for reduced [`Ratio`] values without overflow.
fn ratio_gt(a: Ratio, b: Ratio) -> bool {
    i128::from(a.num()) * i128::from(b.den()) > i128::from(b.num()) * i128::from(a.den())
}

/// Exact comparison `a < b` for reduced [`Ratio`] values without overflow.
fn ratio_lt(a: Ratio, b: Ratio) -> bool {
    i128::from(a.num()) * i128::from(b.den()) < i128::from(b.num()) * i128::from(a.den())
}

/// Check treatment/use-category match on an offer for a `SalesSku` (`BD-703` Reader Rule 6).
///
/// Refuses `FFOREST-REF-161` (exit 3) when the log's `treatment_use_cat` disagrees with either
/// the SKU's `use_spec.treatment_use_cat` or the offer's required use category.
pub fn check_offer_treatment(
    log: &LogFacts,
    row: &ProductSpecRow,
    offer_required_use_cat: Option<&str>,
) -> Result<(), ProductTomlError> {
    if let Some(sku) = &row.spec.sku
        && let Some(sku_cat) = &sku.use_spec.treatment_use_cat
        && log.treatment_use_cat.as_deref() != Some(sku_cat.as_str())
    {
        return Err(ProductTomlError::prereq_unmet(
            "offer.treatment_use_cat",
            format!(
                "log treatment {:?} does not match SKU '{}' treatment_use_cat '{}'",
                log.treatment_use_cat, sku.sku, sku_cat
            ),
        ));
    }
    if let Some(req_cat) = offer_required_use_cat
        && log.treatment_use_cat.as_deref() != Some(req_cat)
    {
        return Err(ProductTomlError::prereq_unmet(
            "offer.treatment_use_cat",
            format!(
                "log treatment {:?} does not match offer required treatment_use_cat '{}'",
                log.treatment_use_cat, req_cat
            ),
        ));
    }
    Ok(())
}

/// One physical volume assignment to a single DP arc and custody [`LotId`] (`B3D-WP-06b-12`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SaleAssignment {
    pub volume_id: Digest32,
    pub product_id: String,
    pub dp_arc_id: String,
    pub lot_id: LotId,
}

/// Pure single-sale custody tracker (`INV-WOOD-2`, `INV-WOOD-5`, `B3D-WP-06b-12`).
///
/// Although one log may qualify for multiple products via [`ProductTomlRegistry::qualifies_all`],
/// each physical volume may be sold on at most one DP arc and one custody [`LotId`]. A second
/// sale of the same volume refuses `FFOREST-REF-165` (`CustodyNotConserved`, exit 8).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SingleSaleLedger {
    sold: BTreeMap<Digest32, SaleAssignment>,
}

impl SingleSaleLedger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn sell(
        &mut self,
        volume_id: Digest32,
        row: &ProductSpecRow,
        log: &LogFacts,
        dp_arc_id: impl Into<String>,
        lot_id: LotId,
    ) -> Result<&SaleAssignment, ProductTomlError> {
        if let Some(existing) = self.sold.get(&volume_id) {
            return Err(ProductTomlError::double_sell(
                existing.lot_id,
                format!(
                    "volume {} already sold as '{}' on DP arc '{}' (lot {}); cannot double-sell as '{}'",
                    volume_id, existing.product_id, existing.dp_arc_id, existing.lot_id.0, row.id
                ),
            ));
        }
        if !qualifies(log, &row.spec) {
            return Err(ProductTomlError::prereq_unmet(
                "sale.qualifies",
                format!("log does not qualify for product '{}'", row.id),
            ));
        }
        let assignment = SaleAssignment {
            volume_id,
            product_id: row.id.clone(),
            dp_arc_id: dp_arc_id.into(),
            lot_id,
        };
        self.sold.insert(volume_id, assignment);
        Ok(&self.sold[&volume_id])
    }

    pub fn assignment(&self, volume_id: &Digest32) -> Option<&SaleAssignment> {
        self.sold.get(volume_id)
    }
}

impl ProductTomlRegistry {
    /// Parse and validate `FMT-PRODUCT-1` bytes under the §30.6 TOML subset.
    pub fn from_toml_bytes(
        file: &str,
        bytes: &[u8],
        units: &UnitRegistry,
    ) -> Result<Self, ProductTomlError> {
        let doc =
            registry::parse(file, bytes).map_err(|e| ProductTomlError::subset(e.to_string()))?;
        for (key, _) in &doc.root.entries {
            if key != "product_spec" && key != "standard_edition" {
                return Err(ProductTomlError::invalid(
                    format!("{file}.{key}"),
                    format!(
                        "unexpected top-level key '{key}' (expected [[standard_edition]] or [[product_spec]])"
                    ),
                ));
            }
        }

        let mut standards = BTreeMap::new();
        if let Some(raw_eds) = doc.root.get("standard_edition") {
            let TomlValue::Array(items) = raw_eds else {
                return Err(ProductTomlError::invalid(
                    "standard_edition",
                    "expected [[standard_edition]] array of tables",
                ));
            };
            for (idx, item) in items.iter().enumerate() {
                let TomlValue::Table(tbl) = item else {
                    return Err(ProductTomlError::invalid(
                        format!("standard_edition[{idx}]"),
                        "expected table",
                    ));
                };
                let ed = parse_standard_edition(tbl, idx)?;
                if standards.insert(ed.id.clone(), ed).is_some() {
                    return Err(ProductTomlError::invalid(
                        format!("standard_edition[{idx}].id"),
                        "duplicate [[standard_edition]] id",
                    ));
                }
            }
        }

        let Some(raw_specs) = doc.root.get("product_spec") else {
            return Err(ProductTomlError::invalid(
                "product_spec",
                "expected at least one [[product_spec]] row",
            ));
        };
        let TomlValue::Array(items) = raw_specs else {
            return Err(ProductTomlError::invalid(
                "product_spec",
                "expected [[product_spec]] array of tables",
            ));
        };
        if items.is_empty() {
            return Err(ProductTomlError::invalid(
                "product_spec",
                "expected at least one [[product_spec]] row",
            ));
        }

        let mut rows = BTreeMap::new();
        let mut skus = BTreeMap::new();
        let mut superseded = BTreeMap::new();
        let mut work = WorkBudget::new(100_000)
            .map_err(|e| ProductTomlError::invalid("work_budget", e.to_string()))?;

        for (idx, item) in items.iter().enumerate() {
            let TomlValue::Table(tbl) = item else {
                return Err(ProductTomlError::invalid(
                    format!("product_spec[{idx}]"),
                    "expected table",
                ));
            };
            let row = parse_product_spec_row(tbl, idx, &standards, units, &mut work)?;
            if let Some(sku) = &row.spec.sku {
                if skus.insert(sku.sku.clone(), row.id.clone()).is_some() {
                    return Err(ProductTomlError::invalid(
                        format!("product_spec[{}].sku.sku", row.id),
                        format!("duplicate SalesSku '{}'", sku.sku),
                    ));
                }
                if let Some(old) = &sku.use_spec.supersedes {
                    if !standards.contains_key(old) {
                        return Err(ProductTomlError::invalid(
                            format!("product_spec[{}].sku.use_spec.supersedes", row.id),
                            format!("unresolved superseded edition '{}'", old.0),
                        ));
                    }
                    if old == &sku.use_spec.edition {
                        return Err(ProductTomlError::invalid(
                            format!("product_spec[{}].sku.use_spec.supersedes", row.id),
                            "edition cannot supersede itself",
                        ));
                    }
                    if let Some(prev) = superseded.insert(old.clone(), sku.use_spec.edition.clone())
                        && prev != sku.use_spec.edition
                    {
                        return Err(ProductTomlError::invalid(
                            format!("product_spec[{}].sku.use_spec.supersedes", row.id),
                            format!("ambiguous supersession replacement for '{}'", old.0),
                        ));
                    }
                }
            }
            if rows.insert(row.id.clone(), row).is_some() {
                return Err(ProductTomlError::invalid(
                    format!("product_spec[{idx}].id"),
                    "duplicate [[product_spec]] id",
                ));
            }
        }

        // Resolve all substitutions against registered SalesSku.sku values.
        for row in rows.values() {
            if let Some(sku) = &row.spec.sku {
                for sub in &sku.substitutions {
                    if !skus.contains_key(sub) {
                        return Err(ProductTomlError::invalid(
                            format!("product_spec[{}].sku.substitutions", row.id),
                            format!("unresolved substitution SKU '{sub}'"),
                        ));
                    }
                }
            }
        }

        let manifest_val = obj([
            (
                "product_specs",
                Value::Array(
                    rows.iter()
                        .map(|(id, row)| {
                            obj([
                                ("id", Value::Str(id.clone())),
                                ("digest", row.digest.to_value()),
                            ])
                        })
                        .collect(),
                ),
            ),
        ]);
        let manifest_bytes = canonical::encode(&manifest_val)
            .map_err(|e| ProductTomlError::invalid("manifest", e.to_string()))?;
        let manifest_digest = Digest32::derive(FMT_PRODUCT_MANIFEST_DOMAIN, &manifest_bytes);

        Ok(Self {
            standards,
            rows,
            skus,
            superseded,
            manifest_digest,
        })
    }

    /// Sorted `[[product_spec]]` rows.
    pub fn rows(&self) -> impl Iterator<Item = &ProductSpecRow> {
        self.rows.values()
    }

    /// Look up one row by id.
    pub fn get(&self, id: &str) -> Option<&ProductSpecRow> {
        self.rows.get(id)
    }

    /// Look up one row by `SalesSku.sku`.
    pub fn by_sku(&self, sku: &str) -> Option<&ProductSpecRow> {
        self.skus.get(sku).and_then(|id| self.rows.get(id))
    }

    /// Overall `FMT-PRODUCT-1` manifest digest.
    pub fn manifest_digest(&self) -> Digest32 {
        self.manifest_digest
    }

    /// Map of superseded edition -> superseding replacement edition (`B3D-WP-06b-12`).
    pub fn superseded_editions(&self) -> &BTreeMap<RuleEditionId, RuleEditionId> {
        &self.superseded
    }

    /// Return every product row that `log` qualifies for (pure; never reserves or sells).
    pub fn qualifies_all(&self, log: &LogFacts) -> Vec<&ProductSpecRow> {
        self.rows
            .values()
            .filter(|row| qualifies(log, &row.spec))
            .collect()
    }

    /// Check whether a card citing `cited_edition` is stale because a loaded `use_spec.supersedes`
    /// names `cited_edition` (`B3D-WP-06b-12`). Refuses `FFOREST-REF-214` (exit 6); never emits 164.
    pub fn check_card_edition_current(
        &self,
        card_kind: StaledCardKind,
        cited_edition: &RuleEditionId,
    ) -> Result<(), ProductTomlError> {
        if let Some(replacement) = self.superseded.get(cited_edition) {
            return Err(ProductTomlError::stale_edition(
                card_kind,
                cited_edition,
                replacement,
            ));
        }
        Ok(())
    }

    /// Convert this loaded TOML registry into an in-process [`ProductRegistry`] for downstream
    /// woodflow/pricing consumers.
    pub fn into_product_registry(&self, units: &UnitRegistry) -> Result<ProductRegistry, ProductTomlError> {
        let regs: Vec<ProductRegistration> = self
            .rows
            .values()
            .map(|r| ProductRegistration {
                name: r.id.clone(),
                spec: r.spec.clone(),
                quantity_unit: r.quantity_unit,
                evidence: ProductEvidence {
                    source: EvidenceRef { digest: r.digest },
                    class: r.evidence.clone(),
                },
            })
            .collect();
        let eds: Vec<StandardEdition> = self.standards.values().cloned().collect();
        ProductRegistry::new_with_standards(regs, eds, units)
            .map_err(|e| ProductTomlError::invalid(e.field(), e.detail()))
    }
}

/// Compute P-8 JSON digest for one `[[product_spec]]` row under `derive_key("FMT-PRODUCT-1")`.
pub fn product_spec_row_digest(
    id: &str,
    spec: &ProductSpec,
    quantity_unit: MeasUnit,
    evidence: &EvidenceClass,
    fixture: bool,
) -> Result<Digest32, ProductTomlError> {
    let val = product_spec_row_to_value(id, spec, quantity_unit, evidence, fixture);
    let bytes = canonical::encode(&val)
        .map_err(|e| ProductTomlError::invalid("product_spec.canonical", e.to_string()))?;
    Ok(Digest32::derive(FMT_PRODUCT_DOMAIN, &bytes))
}

fn product_spec_row_to_value(
    id: &str,
    spec: &ProductSpec,
    quantity_unit: MeasUnit,
    evidence: &EvidenceClass,
    fixture: bool,
) -> Value {
    let material = match &spec.material {
        Some(m) => obj([
            ("class", m.class.to_value()),
            ("species", m.species.to_value()),
            ("min_sed_mm", m.min_sed_mm.to_value()),
            ("max_sed_mm", m.max_sed_mm.to_value()),
            ("max_butt_dib_mm", m.max_butt_dib_mm.to_value()),
            ("min_len_mm", m.min_len_mm.to_value()),
            ("max_sweep_mm_m", m.max_sweep_mm_m.to_value()),
            ("defect_limit", m.defect_limit.to_value()),
            (
                "mc_band",
                match &m.mc_band {
                    Some(b) => obj([
                        (
                            "basis",
                            Value::str(match b.basis {
                                MoistureBasis::WetMass => "WetMass",
                                MoistureBasis::DryMass => "DryMass",
                            }),
                        ),
                        ("lo", b.lo.to_value()),
                        ("hi", b.hi.to_value()),
                    ]),
                    None => Value::Null,
                },
            ),
        ]),
        None => Value::Null,
    };
    let sku = match &spec.sku {
        Some(s) => {
            let u = &s.use_spec;
            let ret_val = match &u.retention {
                Some(q) => obj([
                    ("unit", Value::Int(i128::from(q.unit().0))),
                    ("measurand", q.measurand().to_value()),
                    ("fraction", canonical::hex_bytes(&q.fraction().to_bytes())),
                ]),
                None => Value::Null,
            };
            obj([
                ("sku", Value::Str(s.sku.clone())),
                ("substitutions", s.substitutions.to_value()),
                (
                    "use_spec",
                    obj([
                        ("edition", Value::Str(u.edition.0.clone())),
                        ("visual_grade", u.visual_grade.to_value()),
                        ("structural_grade", u.structural_grade.to_value()),
                        ("treatment_use_cat", u.treatment_use_cat.to_value()),
                        ("retention", ret_val),
                        ("penetration", u.penetration.to_value()),
                        ("acceptance", u.acceptance.to_value()),
                        (
                            "supersedes",
                            u.supersedes
                                .as_ref()
                                .map_or(Value::Null, |r| Value::Str(r.0.clone())),
                        ),
                        (
                            "certification",
                            Value::Array(
                                u.certification
                                    .iter()
                                    .map(|r| Value::Str(r.0.clone()))
                                    .collect(),
                            ),
                        ),
                        ("scale_rule", u.scale_rule.to_value()),
                    ]),
                ),
            ])
        }
        None => Value::Null,
    };
    obj([
        ("id", Value::Str(id.to_owned())),
        ("class", spec.class.to_value()),
        ("species", spec.species.to_value()),
        ("grade", spec.grade.to_value()),
        ("min_sed_mm", spec.min_sed_mm.to_value()),
        ("max_sed_mm", spec.max_sed_mm.to_value()),
        ("max_butt_dib_mm", spec.max_butt_dib_mm.to_value()),
        ("min_len_mm", spec.min_len_mm.to_value()),
        ("basis", spec.basis.to_value()),
        ("material", material),
        ("sku", sku),
        ("quantity_unit", Value::Int(i128::from(quantity_unit.0))),
        ("evidence", evidence.to_value()),
        ("fixture", Value::Bool(fixture)),
    ])
}

fn reject_unknown(tbl: &TomlTable, allowed: &[&str], ctx: &str) -> Result<(), ProductTomlError> {
    for (k, _) in &tbl.entries {
        if !allowed.contains(&k.as_str()) {
            return Err(ProductTomlError::invalid(
                format!("{ctx}.{k}"),
                format!("unknown key '{k}'"),
            ));
        }
    }
    Ok(())
}

fn req_str<'a>(tbl: &'a TomlTable, key: &str, ctx: &str) -> Result<&'a str, ProductTomlError> {
    match tbl.get(key) {
        Some(TomlValue::Str(s)) => Ok(s.as_str()),
        Some(_) => Err(ProductTomlError::invalid(format!("{ctx}.{key}"), "expected string")),
        None => Err(ProductTomlError::invalid(format!("{ctx}.{key}"), "missing required string")),
    }
}

fn opt_str<'a>(tbl: &'a TomlTable, key: &str, ctx: &str) -> Result<Option<&'a str>, ProductTomlError> {
    match tbl.get(key) {
        Some(TomlValue::Str(s)) => Ok(Some(s.as_str())),
        Some(_) => Err(ProductTomlError::invalid(format!("{ctx}.{key}"), "expected string")),
        None => Ok(None),
    }
}

fn opt_u16(tbl: &TomlTable, key: &str, ctx: &str) -> Result<Option<u16>, ProductTomlError> {
    match tbl.get(key) {
        Some(TomlValue::Int(n)) => u16::try_from(*n)
            .map(Some)
            .map_err(|_| ProductTomlError::invalid(format!("{ctx}.{key}"), "u16 out of range")),
        Some(_) => Err(ProductTomlError::invalid(format!("{ctx}.{key}"), "expected integer")),
        None => Ok(None),
    }
}

fn opt_u32(tbl: &TomlTable, key: &str, ctx: &str) -> Result<Option<u32>, ProductTomlError> {
    match tbl.get(key) {
        Some(TomlValue::Int(n)) => u32::try_from(*n)
            .map(Some)
            .map_err(|_| ProductTomlError::invalid(format!("{ctx}.{key}"), "u32 out of range")),
        Some(_) => Err(ProductTomlError::invalid(format!("{ctx}.{key}"), "expected integer")),
        None => Ok(None),
    }
}

fn opt_ratio(tbl: &TomlTable, key: &str, ctx: &str) -> Result<Option<Ratio>, ProductTomlError> {
    match opt_str(tbl, key, ctx)? {
        Some(s) => s
            .parse::<Ratio>()
            .map(Some)
            .map_err(|e| ProductTomlError::invalid(format!("{ctx}.{key}"), format!("invalid Ratio '{s}': {e}"))),
        None => Ok(None),
    }
}

fn parse_product_class(s: &str, field: &str) -> Result<ProductClass, ProductTomlError> {
    match s {
        "Sawlog" => Ok(ProductClass::Sawlog),
        "ChipNSaw" => Ok(ProductClass::ChipNSaw),
        "Panelwood" => Ok(ProductClass::Panelwood),
        "Pulpwood" => Ok(ProductClass::Pulpwood),
        "Pelletwood" => Ok(ProductClass::Pelletwood),
        "Biomass" => Ok(ProductClass::Biomass),
        other => Err(ProductTomlError::invalid(
            field,
            format!("unknown ProductClass '{other}'"),
        )),
    }
}

fn parse_evidence_class(s: &str, field: &str) -> Result<EvidenceClass, ProductTomlError> {
    match s {
        "Assumed" => Ok(EvidenceClass::Assumed),
        "Derived" => Ok(EvidenceClass::Derived),
        "Measured" => Ok(EvidenceClass::Measured),
        "Elicited" => Ok(EvidenceClass::Elicited),
        "Assertion" => Ok(EvidenceClass::Assertion),
        "ModelledCalibrated" => Ok(EvidenceClass::ModelledCalibrated),
        "ModelledUncalibrated" => Ok(EvidenceClass::ModelledUncalibrated),
        other => Err(ProductTomlError::invalid(
            field,
            format!("unsupported FMT-PRODUCT-1 evidence label '{other}'"),
        )),
    }
}

fn parse_species_list(tbl: &TomlTable, key: &str, ctx: &str) -> Result<Vec<SpeciesId>, ProductTomlError> {
    let Some(raw) = tbl.get(key) else {
        return Ok(Vec::new());
    };
    let TomlValue::Array(items) = raw else {
        return Err(ProductTomlError::invalid(format!("{ctx}.{key}"), "expected string array"));
    };
    let mut out = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let TomlValue::Str(s) = item else {
            return Err(ProductTomlError::invalid(
                format!("{ctx}.{key}[{i}]"),
                "expected SpeciesId string",
            ));
        };
        let sp = SpeciesId::new(s.as_str()).map_err(|_| {
            ProductTomlError::invalid(format!("{ctx}.{key}[{i}]"), "invalid SpeciesId")
        })?;
        out.push(sp);
    }
    Ok(out)
}

fn parse_str_list(tbl: &TomlTable, key: &str, ctx: &str) -> Result<Vec<String>, ProductTomlError> {
    let Some(raw) = tbl.get(key) else {
        return Ok(Vec::new());
    };
    let TomlValue::Array(items) = raw else {
        return Err(ProductTomlError::invalid(format!("{ctx}.{key}"), "expected string array"));
    };
    let mut out = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let TomlValue::Str(s) = item else {
            return Err(ProductTomlError::invalid(
                format!("{ctx}.{key}[{i}]"),
                "expected string",
            ));
        };
        if !valid_key(s) {
            return Err(ProductTomlError::invalid(
                format!("{ctx}.{key}[{i}]"),
                "expected non-empty valid key",
            ));
        }
        out.push(s.clone());
    }
    Ok(out)
}

fn parse_measurand_subtable(tbl: &TomlTable, ctx: &str) -> Result<MeasurandId, ProductTomlError> {
    reject_unknown(tbl, &["kind", "method", "bases"], ctx)?;
    let kind_s = req_str(tbl, "kind", ctx)?;
    let kind = kind_s
        .parse::<QuantityKind>()
        .map_err(|_| ProductTomlError::invalid(format!("{ctx}.kind"), format!("unknown QuantityKind '{kind_s}'")))?;
    let method_s = req_str(tbl, "method", ctx)?;
    let method = MethodEditionId::new(method_s)
        .map_err(|_| ProductTomlError::invalid(format!("{ctx}.method"), "invalid MethodEditionId"))?;
    let mut bases = BasisSet::new();
    for s in parse_str_list(tbl, "bases", ctx)? {
        let tag = BasisTag::from_str(&s)
            .map_err(|_| ProductTomlError::invalid(format!("{ctx}.bases"), format!("invalid BasisTag '{s}'")))?;
        if !bases.insert(tag) {
            return Err(ProductTomlError::invalid(
                format!("{ctx}.bases"),
                format!("duplicate BasisTag '{s}'"),
            ));
        }
    }
    MeasurandId::new(kind, method, bases)
        .map_err(|e| ProductTomlError::invalid(ctx, format!("invalid MeasurandId: {e}")))
}

fn parse_standard_edition(tbl: &TomlTable, idx: usize) -> Result<StandardEdition, ProductTomlError> {
    let ctx = format!("standard_edition[{idx}]");
    reject_unknown(tbl, &["id", "family", "source", "sha256", "evidence"], &ctx)?;
    let id_s = req_str(tbl, "id", &ctx)?;
    if !valid_key(id_s) {
        return Err(ProductTomlError::invalid(format!("{ctx}.id"), "invalid RuleEditionId"));
    }
    let family = req_str(tbl, "family", &ctx)?.to_owned();
    let source = req_str(tbl, "source", &ctx)?.to_owned();
    let sha256 = match opt_str(tbl, "sha256", &ctx)? {
        Some(h) => Some(
            Sha256::from_hex_full(h)
                .map_err(|_| ProductTomlError::invalid(format!("{ctx}.sha256"), "invalid sha256 hex"))?,
        ),
        None => None,
    };
    let ev_s = opt_str(tbl, "evidence", &ctx)?.unwrap_or("Assumed");
    let class = parse_evidence_class(ev_s, &format!("{ctx}.evidence"))?;
    let digest = Digest32::derive(FMT_PRODUCT_DOMAIN, format!("std:{id_s}:{family}:{source}").as_bytes());
    Ok(StandardEdition {
        id: RuleEditionId(id_s.to_owned()),
        family,
        source,
        sha256,
        evidence: ProductEvidence {
            source: EvidenceRef { digest },
            class,
        },
    })
}

fn parse_material_subtable(tbl: &TomlTable, ctx: &str) -> Result<MaterialIdentity, ProductTomlError> {
    reject_unknown(
        tbl,
        &[
            "class",
            "species",
            "min_sed_mm",
            "max_sed_mm",
            "max_butt_dib_mm",
            "min_len_mm",
            "max_sweep_mm_m",
            "defect_limit",
            "mc_band",
        ],
        ctx,
    )?;
    let class = parse_product_class(req_str(tbl, "class", ctx)?, &format!("{ctx}.class"))?;
    let species = parse_species_list(tbl, "species", ctx)?;
    let min_sed_mm = opt_u16(tbl, "min_sed_mm", ctx)?;
    let max_sed_mm = opt_u16(tbl, "max_sed_mm", ctx)?;
    let max_butt_dib_mm = opt_u16(tbl, "max_butt_dib_mm", ctx)?;
    if let (Some(lo), Some(hi)) = (min_sed_mm, max_sed_mm)
        && lo > hi
    {
        return Err(ProductTomlError::invalid(
            format!("{ctx}.max_sed_mm"),
            "min_sed_mm must be <= max_sed_mm",
        ));
    }
    let min_len_mm = opt_u32(tbl, "min_len_mm", ctx)?;
    let max_sweep_mm_m = opt_ratio(tbl, "max_sweep_mm_m", ctx)?;
    let defect_limit = opt_ratio(tbl, "defect_limit", ctx)?;
    let mc_band = match tbl.get("mc_band") {
        Some(TomlValue::Table(sub)) => {
            let mctx = format!("{ctx}.mc_band");
            reject_unknown(sub, &["basis", "lo", "hi"], &mctx)?;
            let basis = match req_str(sub, "basis", &mctx)? {
                "WetMass" => MoistureBasis::WetMass,
                "DryMass" => MoistureBasis::DryMass,
                other => {
                    return Err(ProductTomlError::invalid(
                        format!("{mctx}.basis"),
                        format!("unknown MoistureBasis '{other}'"),
                    ));
                }
            };
            let lo = opt_ratio(sub, "lo", &mctx)?
                .ok_or_else(|| ProductTomlError::invalid(format!("{mctx}.lo"), "missing lo"))?;
            let hi = opt_ratio(sub, "hi", &mctx)?
                .ok_or_else(|| ProductTomlError::invalid(format!("{mctx}.hi"), "missing hi"))?;
            if ratio_gt(lo, hi) {
                return Err(ProductTomlError::invalid(format!("{mctx}.lo"), "lo must be <= hi"));
            }
            Some(MoistureBand { basis, lo, hi })
        }
        Some(_) => return Err(ProductTomlError::invalid(format!("{ctx}.mc_band"), "expected subtable")),
        None => None,
    };
    Ok(MaterialIdentity {
        class,
        species,
        min_sed_mm,
        max_sed_mm,
        max_butt_dib_mm,
        min_len_mm,
        max_sweep_mm_m,
        defect_limit,
        mc_band,
    })
}

fn parse_retention_subtable(
    tbl: &TomlTable,
    ctx: &str,
    units: &UnitRegistry,
    work: &mut WorkBudget,
) -> Result<MeasuredQty, ProductTomlError> {
    reject_unknown(tbl, &["mantissa", "scale", "unit", "measurand"], ctx)?;
    let mantissa = match tbl.get("mantissa") {
        Some(TomlValue::Int(n)) => i128::from(*n),
        _ => return Err(ProductTomlError::invalid(format!("{ctx}.mantissa"), "expected integer mantissa")),
    };
    let scale = match tbl.get("scale") {
        Some(TomlValue::Int(n)) => u8::try_from(*n)
            .map_err(|_| ProductTomlError::invalid(format!("{ctx}.scale"), "scale out of u8 range"))?,
        _ => return Err(ProductTomlError::invalid(format!("{ctx}.scale"), "expected integer scale")),
    };
    let unit = match tbl.get("unit") {
        Some(TomlValue::Int(n)) => MeasUnit(
            u32::try_from(*n)
                .map_err(|_| ProductTomlError::invalid(format!("{ctx}.unit"), "unit out of u32 range"))?,
        ),
        _ => return Err(ProductTomlError::invalid(format!("{ctx}.unit"), "expected integer unit")),
    };
    let Some(TomlValue::Table(m_tbl)) = tbl.get("measurand") else {
        return Err(ProductTomlError::invalid(
            format!("{ctx}.measurand"),
            "missing [retention.measurand] subtable",
        ));
    };
    let measurand = parse_measurand_subtable(m_tbl, &format!("{ctx}.measurand"))?;
    let exact = ExactQty::new(mantissa, scale, unit);
    MeasuredQty::from_exact(exact, measurand, units, work)
        .map_err(|e| ProductTomlError::invalid(ctx, format!("invalid retention MeasuredQty: {e}")))
}

fn parse_use_spec_subtable(
    tbl: &TomlTable,
    ctx: &str,
    standards: &BTreeMap<RuleEditionId, StandardEdition>,
    units: &UnitRegistry,
    work: &mut WorkBudget,
) -> Result<IntendedUseSpec, ProductTomlError> {
    reject_unknown(
        tbl,
        &[
            "edition",
            "visual_grade",
            "structural_grade",
            "treatment_use_cat",
            "retention",
            "penetration",
            "acceptance",
            "supersedes",
            "certification",
            "scale_rule",
        ],
        ctx,
    )?;
    let ed_s = req_str(tbl, "edition", ctx)?;
    let edition = RuleEditionId(ed_s.to_owned());
    if !standards.contains_key(&edition) {
        return Err(ProductTomlError::invalid(
            format!("{ctx}.edition"),
            format!("unresolved edition '{}'", edition.0),
        ));
    }
    let visual_grade = match opt_str(tbl, "visual_grade", ctx)? {
        Some(s) => Some(
            GradeId::new(s)
                .map_err(|_| ProductTomlError::invalid(format!("{ctx}.visual_grade"), "invalid GradeId"))?,
        ),
        None => None,
    };
    let structural_grade = opt_str(tbl, "structural_grade", ctx)?.map(str::to_owned);
    let treatment_use_cat = opt_str(tbl, "treatment_use_cat", ctx)?.map(str::to_owned);
    let retention = match tbl.get("retention") {
        Some(TomlValue::Table(sub)) => Some(parse_retention_subtable(
            sub,
            &format!("{ctx}.retention"),
            units,
            work,
        )?),
        Some(_) => return Err(ProductTomlError::invalid(format!("{ctx}.retention"), "expected subtable")),
        None => None,
    };
    let penetration = opt_str(tbl, "penetration", ctx)?.map(str::to_owned);
    let acceptance = opt_str(tbl, "acceptance", ctx)?.map(str::to_owned);
    let supersedes = opt_str(tbl, "supersedes", ctx)?.map(|s| RuleEditionId(s.to_owned()));
    let mut certification = Vec::new();
    let mut seen_certs = BTreeSet::new();
    for s in parse_str_list(tbl, "certification", ctx)? {
        let cid = RuleEditionId(s);
        if !standards.contains_key(&cid) {
            return Err(ProductTomlError::invalid(
                format!("{ctx}.certification"),
                format!("unresolved certification edition '{}'", cid.0),
            ));
        }
        if !seen_certs.insert(cid.clone()) {
            return Err(ProductTomlError::invalid(
                format!("{ctx}.certification"),
                format!("duplicate certification '{}'", cid.0),
            ));
        }
        certification.push(cid);
    }
    let Some(TomlValue::Table(sr_tbl)) = tbl.get("scale_rule") else {
        return Err(ProductTomlError::invalid(
            format!("{ctx}.scale_rule"),
            "missing [product_spec.sku.use_spec.scale_rule] subtable",
        ));
    };
    let scale_rule = parse_measurand_subtable(sr_tbl, &format!("{ctx}.scale_rule"))?;

    Ok(IntendedUseSpec {
        edition,
        visual_grade,
        structural_grade,
        treatment_use_cat,
        retention,
        penetration,
        acceptance,
        supersedes,
        certification,
        scale_rule,
    })
}

fn parse_product_spec_row(
    tbl: &TomlTable,
    idx: usize,
    standards: &BTreeMap<RuleEditionId, StandardEdition>,
    units: &UnitRegistry,
    work: &mut WorkBudget,
) -> Result<ProductSpecRow, ProductTomlError> {
    let ctx = format!("product_spec[{idx}]");
    reject_unknown(
        tbl,
        &[
            "id",
            "class",
            "species",
            "grade",
            "min_sed_mm",
            "max_sed_mm",
            "max_butt_dib_mm",
            "min_len_mm",
            "basis",
            "material",
            "sku",
            "quantity_unit",
            "evidence",
            "fixture",
        ],
        &ctx,
    )?;
    let id = req_str(tbl, "id", &ctx)?.to_owned();
    if !valid_key(&id) {
        return Err(ProductTomlError::invalid(format!("{ctx}.id"), "invalid product_spec id"));
    }
    let class = parse_product_class(req_str(tbl, "class", &ctx)?, &format!("{ctx}.class"))?;
    let species = parse_species_list(tbl, "species", &ctx)?;
    let grade = match opt_str(tbl, "grade", &ctx)? {
        Some(s) => Some(
            GradeId::new(s)
                .map_err(|_| ProductTomlError::invalid(format!("{ctx}.grade"), "invalid GradeId"))?,
        ),
        None => None,
    };
    let min_sed_mm = opt_u16(tbl, "min_sed_mm", &ctx)?;
    let max_sed_mm = opt_u16(tbl, "max_sed_mm", &ctx)?;
    let max_butt_dib_mm = opt_u16(tbl, "max_butt_dib_mm", &ctx)?;
    let min_len_mm = opt_u32(tbl, "min_len_mm", &ctx)?;
    let Some(TomlValue::Table(basis_tbl)) = tbl.get("basis") else {
        return Err(ProductTomlError::invalid(
            format!("{ctx}.basis"),
            "missing [product_spec.basis] subtable",
        ));
    };
    let basis = parse_measurand_subtable(basis_tbl, &format!("{ctx}.basis"))?;
    let material = match tbl.get("material") {
        Some(TomlValue::Table(sub)) => Some(parse_material_subtable(sub, &format!("{ctx}.material"))?),
        Some(_) => return Err(ProductTomlError::invalid(format!("{ctx}.material"), "expected subtable")),
        None => None,
    };
    let sku = match tbl.get("sku") {
        Some(TomlValue::Table(sub)) => {
            let sctx = format!("{ctx}.sku");
            reject_unknown(sub, &["sku", "substitutions", "use_spec"], &sctx)?;
            let sku_code = req_str(sub, "sku", &sctx)?.to_owned();
            if !valid_key(&sku_code) {
                return Err(ProductTomlError::invalid(format!("{sctx}.sku"), "invalid SKU string"));
            }
            let substitutions = parse_str_list(sub, "substitutions", &sctx)?;
            let Some(TomlValue::Table(us_tbl)) = sub.get("use_spec") else {
                return Err(ProductTomlError::invalid(
                    format!("{sctx}.use_spec"),
                    "missing [product_spec.sku.use_spec] subtable",
                ));
            };
            let use_spec =
                parse_use_spec_subtable(us_tbl, &format!("{sctx}.use_spec"), standards, units, work)?;
            Some(SalesSku {
                sku: sku_code,
                use_spec,
                substitutions,
            })
        }
        Some(_) => return Err(ProductTomlError::invalid(format!("{ctx}.sku"), "expected subtable")),
        None => None,
    };
    let quantity_unit = MeasUnit(u32::from(opt_u16(tbl, "quantity_unit", &ctx)?.unwrap_or(3)));
    if units.row(quantity_unit).is_none() {
        return Err(ProductTomlError::invalid(
            format!("{ctx}.quantity_unit"),
            format!("undeclared MeasUnit {}", quantity_unit.0),
        ));
    }
    let evidence = parse_evidence_class(
        opt_str(tbl, "evidence", &ctx)?.unwrap_or("Assumed"),
        &format!("{ctx}.evidence"),
    )?;
    let fixture = match tbl.get("fixture") {
        Some(TomlValue::Bool(b)) => *b,
        Some(_) => return Err(ProductTomlError::invalid(format!("{ctx}.fixture"), "expected bool")),
        None => false,
    };

    let spec = ProductSpec {
        class,
        species,
        grade,
        min_sed_mm,
        max_sed_mm,
        max_butt_dib_mm,
        min_len_mm,
        basis,
        material,
        sku,
    };
    let digest = product_spec_row_digest(&id, &spec, quantity_unit, &evidence, fixture)?;
    Ok(ProductSpecRow {
        id,
        spec,
        quantity_unit,
        evidence,
        fixture,
        digest,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHIPPED_PRODUCTS_TOML: &str = include_str!("../../../../registries/products.toml");

    fn units() -> UnitRegistry {
        UnitRegistry::embedded().expect("embedded UnitRegistry")
    }

    fn load_shipped() -> ProductTomlRegistry {
        ProductTomlRegistry::from_toml_bytes(
            "registries/products.toml",
            SHIPPED_PRODUCTS_TOML.as_bytes(),
            &units(),
        )
        .expect("shipped registries/products.toml must parse")
    }

    fn sample_pole_and_saw_toml() -> &'static str {
        r#"
[[standard_edition]]
id = "ansi-05.1-2017"
family = "pole-grading"
source = "ANSI O5.1-2017"
evidence = "Assumed"

[[standard_edition]]
id = "awpa-u1-2022"
family = "preservative-treatment"
source = "AWPA U1-2022"
evidence = "Assumed"

[[standard_edition]]
id = "awpa-u1-2026"
family = "preservative-treatment"
source = "AWPA U1-2026"
evidence = "Assumed"

[[product_spec]]
id = "pine.pole.uc4b"
class = "Sawlog"
species = ["PINUS-TAEDA"]
min_sed_mm = 305
min_len_mm = 9144
quantity_unit = 3
evidence = "Assumed"

[product_spec.basis]
kind = "Mass"
method = "scale-v1"
bases = ["Green", "OutsideBark"]

[product_spec.material]
class = "Sawlog"
species = ["PINUS-TAEDA"]
min_sed_mm = 305
min_len_mm = 9144
max_sweep_mm_m = "4/1"
defect_limit = "1/50"

[product_spec.sku]
sku = "SKU-POLE-UC4B"
substitutions = ["SKU-SAW-STD"]

[product_spec.sku.use_spec]
edition = "awpa-u1-2026"
supersedes = "awpa-u1-2022"
treatment_use_cat = "UC4B"
penetration = "85%-sapwood"
acceptance = "AWPA-M2-pass"
certification = ["ansi-05.1-2017"]

[product_spec.sku.use_spec.retention]
mantissa = 96
scale = 1
unit = 23

[product_spec.sku.use_spec.retention.measurand]
kind = "Density"
method = "awpa-assay-zone-v1"
bases = []

[product_spec.sku.use_spec.scale_rule]
kind = "Mass"
method = "scale-v1"
bases = ["Green", "OutsideBark"]

[[product_spec]]
id = "pine.sawtimber.std"
class = "Sawlog"
species = ["PINUS-TAEDA"]
min_sed_mm = 305
min_len_mm = 4877
quantity_unit = 3
evidence = "Assumed"

[product_spec.basis]
kind = "Mass"
method = "scale-v1"
bases = ["Green", "OutsideBark"]

[product_spec.material]
class = "Sawlog"
species = ["PINUS-TAEDA"]
min_sed_mm = 305
min_len_mm = 4877
max_sweep_mm_m = "10/1"
defect_limit = "1/20"

[product_spec.sku]
sku = "SKU-SAW-STD"
substitutions = []

[product_spec.sku.use_spec]
edition = "ansi-05.1-2017"
certification = []

[product_spec.sku.use_spec.scale_rule]
kind = "Mass"
method = "scale-v1"
bases = ["Green", "OutsideBark"]
"#
    }

    fn make_pole_log(retention_tenths: i128, use_cat: Option<&str>, units: &UnitRegistry) -> LogFacts {
        let mut work = WorkBudget::new(10_000).expect("work budget");
        let ret_meas = MeasurandId::new(
            QuantityKind::Density,
            MethodEditionId::new("awpa-assay-zone-v1").unwrap(),
            BasisSet::new(),
        )
        .unwrap();
        let retention = Some(
            MeasuredQty::from_exact(
                ExactQty::new(retention_tenths, 1, MeasUnit(23)),
                ret_meas,
                units,
                &mut work,
            )
            .unwrap(),
        );
        LogFacts {
            species: SpeciesId::new("PINUS-TAEDA").unwrap(),
            sed_mm: 360,
            butt_dib_mm: 430,
            len_mm: 10_668,
            sweep_mm_m: Some(Ratio::new(2, 1).unwrap()),
            defect_fraction: Some(Ratio::new(1, 100).unwrap()),
            moisture: None,
            quality_edition: Some(RuleEditionId("awpa-u1-2026".to_owned())),
            visual_grade: None,
            structural_grade: None,
            treatment_use_cat: use_cat.map(str::to_owned),
            retention,
            penetration: Some("85%-sapwood".to_owned()),
            acceptance: Some("AWPA-M2-pass".to_owned()),
            certification: vec![RuleEditionId("ansi-05.1-2017".to_owned())],
            evidence: ProductEvidence {
                source: EvidenceRef {
                    digest: Digest32([0x42; 32]),
                },
                class: EvidenceClass::Assumed,
            },
        }
    }

    #[test]
    fn roundtrip_rows_and_digest() {
        let reg1 = load_shipped();
        let reg2 = load_shipped();
        assert_eq!(reg1.manifest_digest(), reg2.manifest_digest());
        for row in reg1.rows() {
            let recomputed = product_spec_row_digest(
                &row.id,
                &row.spec,
                row.quantity_unit,
                &row.evidence,
                row.fixture,
            )
            .unwrap();
            assert_eq!(row.digest, recomputed);
        }
        // Bridging into in-process ProductRegistry succeeds cleanly.
        let in_proc = reg1.into_product_registry(&units()).unwrap();
        assert_eq!(in_proc.products().count(), 3);
    }

    #[test]
    fn duplicate_id_rejected() {
        let dup = format!("{SHIPPED_PRODUCTS_TOML}\n[[product_spec]]\nid = \"wedge.pulpwood.fixture\"\nclass = \"Pulpwood\"\nspecies = [\"PINUS-TAEDA\"]\n[product_spec.basis]\nkind = \"Mass\"\nmethod = \"m1\"\nbases = []\n");
        let err = ProductTomlRegistry::from_toml_bytes("dup.toml", dup.as_bytes(), &units())
            .unwrap_err();
        assert_eq!(err.code, REF_PRODUCT_INVALID);
    }

    #[test]
    fn unresolved_edition_rejected() {
        let bad = r#"
[[product_spec]]
id = "bad.ed"
class = "Sawlog"
[product_spec.basis]
kind = "Mass"
method = "m1"
bases = []
[product_spec.sku]
sku = "SKU-1"
substitutions = []
[product_spec.sku.use_spec]
edition = "missing-edition-v9"
[product_spec.sku.use_spec.scale_rule]
kind = "Mass"
method = "m1"
bases = []
"#;
        let err = ProductTomlRegistry::from_toml_bytes("bad_ed.toml", bad.as_bytes(), &units())
            .unwrap_err();
        assert_eq!(err.code, REF_PRODUCT_INVALID);
    }

    #[test]
    fn unresolved_substitution_rejected() {
        let bad = r#"
[[standard_edition]]
id = "ed-1"
family = "g"
source = "s"

[[product_spec]]
id = "bad.sub"
class = "Sawlog"
[product_spec.basis]
kind = "Mass"
method = "m1"
bases = []
[product_spec.sku]
sku = "SKU-1"
substitutions = ["SKU-DOES-NOT-EXIST"]
[product_spec.sku.use_spec]
edition = "ed-1"
[product_spec.sku.use_spec.scale_rule]
kind = "Mass"
method = "m1"
bases = []
"#;
        let err = ProductTomlRegistry::from_toml_bytes("bad_sub.toml", bad.as_bytes(), &units())
            .unwrap_err();
        assert_eq!(err.code, REF_PRODUCT_INVALID);
    }

    #[test]
    fn one_log_qualifies_multiple_products() {
        let u = units();
        let reg = ProductTomlRegistry::from_toml_bytes(
            "pole_saw.toml",
            sample_pole_and_saw_toml().as_bytes(),
            &u,
        )
        .unwrap();
        let log = make_pole_log(100, Some("UC4B"), &u);
        let hits = reg.qualifies_all(&log);
        let ids: Vec<&str> = hits.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids, vec!["pine.pole.uc4b", "pine.sawtimber.std"]);
    }

    #[test]
    fn no_double_sell_165() {
        let u = units();
        let reg = ProductTomlRegistry::from_toml_bytes(
            "pole_saw.toml",
            sample_pole_and_saw_toml().as_bytes(),
            &u,
        )
        .unwrap();
        let log = make_pole_log(100, Some("UC4B"), &u);
        let pole = reg.get("pine.pole.uc4b").unwrap();
        let saw = reg.get("pine.sawtimber.std").unwrap();
        let vol_id = Digest32([0x77; 32]);
        let mut ledger = SingleSaleLedger::new();
        ledger
            .sell(vol_id, pole, &log, "dp-arc-pole-01", LotId(Digest32([0x11; 32])))
            .expect("first sale must succeed");
        let err = ledger
            .sell(vol_id, saw, &log, "dp-arc-saw-02", LotId(Digest32([0x22; 32])))
            .unwrap_err();
        assert_eq!(err.code, REF_PRODUCT_DOUBLE_SELL);
        assert_eq!(err.exit, 8);
        assert!(
            err.fix_cmd
                .as_deref()
                .is_some_and(|c| c.starts_with("fforest woodflow reconcile --lot "))
        );
    }

    #[test]
    fn toml_keys_and_subtables() {
        let reg = load_shipped();
        let pulp = reg.get("wedge.pulpwood.fixture").unwrap();
        assert!(pulp.spec.material.is_some());
        assert!(pulp.spec.sku.is_some());
        assert!(pulp.spec.grade.is_none(), "absent Option decodes as None");
        assert!(pulp.spec.max_sed_mm.is_none());

        let misspelled = r#"
[[product_spec]]
id = "bad.typo"
class = "Pulpwood"
min_sed_mmm = 150
[product_spec.basis]
kind = "Mass"
method = "m1"
bases = []
"#;
        let err =
            ProductTomlRegistry::from_toml_bytes("typo.toml", misspelled.as_bytes(), &units())
                .unwrap_err();
        assert_eq!(err.code, REF_PRODUCT_INVALID);
    }

    #[test]
    fn retention_penetration_acceptance_qualify() {
        let u = units();
        let reg = ProductTomlRegistry::from_toml_bytes(
            "pole_saw.toml",
            sample_pole_and_saw_toml().as_bytes(),
            &u,
        )
        .unwrap();
        let pole = reg.get("pine.pole.uc4b").unwrap();

        let ok = make_pole_log(96, Some("UC4B"), &u);
        assert!(qualifies(&ok, &pole.spec));

        let low_ret = make_pole_log(95, Some("UC4B"), &u);
        assert!(!qualifies(&low_ret, &pole.spec));

        let mut bad_pen = ok.clone();
        bad_pen.penetration = Some("60%-sapwood".to_owned());
        assert!(!qualifies(&bad_pen, &pole.spec));

        let mut bad_acc = ok;
        bad_acc.acceptance = Some("AWPA-M2-fail".to_owned());
        assert!(!qualifies(&bad_acc, &pole.spec));
    }

    #[test]
    fn treatment_use_category_mismatch_161() {
        let u = units();
        let reg = ProductTomlRegistry::from_toml_bytes(
            "pole_saw.toml",
            sample_pole_and_saw_toml().as_bytes(),
            &u,
        )
        .unwrap();
        let pole = reg.get("pine.pole.uc4b").unwrap();
        let log_uc3b = make_pole_log(100, Some("UC3B"), &u);
        let err = check_offer_treatment(&log_uc3b, pole, Some("UC4B")).unwrap_err();
        assert_eq!(err.code, REF_PRODUCT_PREREQ_UNMET);
        assert_eq!(err.exit, 3);
        assert_eq!(
            err.requires_input.as_deref(),
            Some("quote holder: supply live prerequisite")
        );
    }

    #[test]
    fn standard_revision_supersedes_cards_214() {
        let u = units();
        let reg = ProductTomlRegistry::from_toml_bytes(
            "pole_saw.toml",
            sample_pole_and_saw_toml().as_bytes(),
            &u,
        )
        .unwrap();
        let old = RuleEditionId("awpa-u1-2022".to_owned());
        let current = RuleEditionId("awpa-u1-2026".to_owned());
        for kind in StaledCardKind::ALL {
            let err = reg.check_card_edition_current(kind, &old).unwrap_err();
            assert_eq!(err.code, REF_PRODUCT_STALE_EDITION);
            assert_ne!(err.code.0, 164, "retired 164 must never be emitted");
            assert_eq!(err.exit, 6);
            assert!(reg.check_card_edition_current(kind, &current).is_ok());
        }
    }

    #[test]
    fn m1_fixture_rows_assumed() {
        let reg = load_shipped();
        let rows: Vec<&ProductSpecRow> = reg.rows().collect();
        assert_eq!(rows.len(), 3, "M1 ships one fixture row per wedge product");
        let classes: BTreeSet<String> = rows
            .iter()
            .map(|r| format!("{:?}", r.spec.class))
            .collect();
        assert_eq!(
            classes,
            BTreeSet::from([
                "Pulpwood".to_owned(),
                "ChipNSaw".to_owned(),
                "Sawlog".to_owned(),
            ])
        );
        assert!(
            rows.iter()
                .all(|r| r.fixture && r.evidence == EvidenceClass::Assumed)
        );
    }

    #[test]
    fn outside_subset_527() {
        let inline = r#"
[[product_spec]]
id = "bad.inline"
class = "Pulpwood"
basis = { kind = "Mass", method = "m1", bases = [] }
"#;
        let err =
            ProductTomlRegistry::from_toml_bytes("inline.toml", inline.as_bytes(), &units())
                .unwrap_err();
        assert_eq!(err.code, REF_PRODUCT_SUBSET);
        assert_eq!(err.exit, 8);

        let date_lit = r#"
[[product_spec]]
id = "bad.date"
class = "Pulpwood"
dated = 2026-01-01
"#;
        let err =
            ProductTomlRegistry::from_toml_bytes("date.toml", date_lit.as_bytes(), &units())
                .unwrap_err();
        assert_eq!(err.code, REF_PRODUCT_SUBSET);
        assert_eq!(err.exit, 8);
    }

    #[test]
    fn prop_qualifies_monotone_in_bounds() {
        let reg = load_shipped();
        let cns = reg.get("wedge.chip_n_saw.fixture").unwrap();
        let base_log = LogFacts {
            species: SpeciesId::new("PINUS-TAEDA").unwrap(),
            sed_mm: 280,
            butt_dib_mm: 360,
            len_mm: 5200,
            sweep_mm_m: Some(Ratio::new(8, 1).unwrap()),
            defect_fraction: Some(Ratio::new(1, 20).unwrap()),
            moisture: None,
            quality_edition: Some(RuleEditionId("fixture-wedge-spec-v1".to_owned())),
            visual_grade: None,
            structural_grade: None,
            treatment_use_cat: None,
            retention: None,
            penetration: None,
            acceptance: None,
            certification: vec![RuleEditionId("fixture-cert-sfi-v1".to_owned())],
            evidence: ProductEvidence {
                source: EvidenceRef {
                    digest: Digest32([0x11; 32]),
                },
                class: EvidenceClass::Assumed,
            },
        };
        assert!(qualifies(&base_log, &cns.spec));
        for delta in [1u16, 10, 50, 100] {
            let mut loosened = cns.spec.clone();
            loosened.min_sed_mm = loosened.min_sed_mm.map(|v| v.saturating_sub(delta));
            loosened.max_sed_mm = loosened.max_sed_mm.map(|v| v.saturating_add(delta));
            loosened.max_butt_dib_mm = loosened.max_butt_dib_mm.map(|v| v.saturating_add(delta));
            loosened.min_len_mm = loosened.min_len_mm.map(|v| v.saturating_sub(u32::from(delta) * 10));
            if let Some(m) = loosened.material.as_mut() {
                m.min_sed_mm = m.min_sed_mm.map(|v| v.saturating_sub(delta));
                m.max_sed_mm = m.max_sed_mm.map(|v| v.saturating_add(delta));
                m.max_butt_dib_mm = m.max_butt_dib_mm.map(|v| v.saturating_add(delta));
                m.min_len_mm = m.min_len_mm.map(|v| v.saturating_sub(u32::from(delta) * 10));
            }
            assert!(
                qualifies(&base_log, &loosened),
                "loosening MaterialIdentity bounds by {delta} must never disqualify a log"
            );
        }
    }

    #[test]
    fn oversize_diameter_nonmonotone_value() {
        // Gemini §4: butt logs past headrig throat (max_butt_dib_mm = 610 mm / 24") are rejected by
        // sawtimber & CNS mills and routed to pulpwood, making realized value non-monotone in DBH.
        let reg = load_shipped();
        let price_cents_per_ton = |id: &str| match id {
            "wedge.sawtimber.fixture" => 2388i64,
            "wedge.chip_n_saw.fixture" => 1678i64,
            "wedge.pulpwood.fixture" => 518i64,
            _ => 0i64,
        };
        let best_price = |sed_mm: u16, butt_dib_mm: u16| -> (i64, Vec<String>) {
            let log = LogFacts {
                species: SpeciesId::new("PINUS-TAEDA").unwrap(),
                sed_mm,
                butt_dib_mm,
                len_mm: 5200,
                sweep_mm_m: Some(Ratio::new(4, 1).unwrap()),
                defect_fraction: Some(Ratio::new(1, 50).unwrap()),
                moisture: None,
                quality_edition: Some(RuleEditionId("fixture-wedge-spec-v1".to_owned())),
                visual_grade: None,
                structural_grade: None,
                treatment_use_cat: None,
                retention: None,
                penetration: None,
                acceptance: None,
                certification: vec![RuleEditionId("fixture-cert-sfi-v1".to_owned())],
                evidence: ProductEvidence {
                    source: EvidenceRef {
                        digest: Digest32([0x22; 32]),
                    },
                    class: EvidenceClass::Assumed,
                },
            };
            let matches = reg.qualifies_all(&log);
            let best = matches
                .iter()
                .map(|r| price_cents_per_ton(&r.id))
                .max()
                .unwrap_or(0);
            let ids = matches.into_iter().map(|r| r.id.clone()).collect();
            (best, ids)
        };

        let (p_small, ids_small) = best_price(260, 320); // CNS + pulp
        let (p_saw, ids_saw) = best_price(360, 500); // Sawtimber + pulp (past CNS 457mm butt limit)
        let (p_over, ids_over) = best_price(520, 680); // Past 610mm sawtimber throat -> pulp only!
        assert!(ids_small.contains(&"wedge.chip_n_saw.fixture".to_owned()));
        assert!(ids_saw.contains(&"wedge.sawtimber.fixture".to_owned()));
        assert!(!ids_saw.contains(&"wedge.chip_n_saw.fixture".to_owned()));
        assert_eq!(ids_over, vec!["wedge.pulpwood.fixture".to_owned()]);
        assert!(p_small < p_saw && p_saw > p_over, "stem value must be non-monotone across oversize throat");
    }
}
