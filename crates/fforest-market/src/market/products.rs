//! Edition-pinned qualification of supplied log facts (the functional core of
//! BD-703). A registry is an explicit caller-supplied authority snapshot, not a
//! lookup of today's standards. No taper, grade, treatment or conversion is
//! inferred. These in-process records are not the FMT-PRODUCT-1 TOML reader.

use fforest_claim::claim::evidence;
use fforest_core::{
    canonical::{self, Canonical, Value, obj},
    ids::{Digest32, EvidenceRef, GradeId, Sha256, SpeciesId},
    money::wide::{WideFrac, WorkBudget},
    refusal::RefusalCode,
    units::{
        BasisTag, EvidenceClass, MeasUnit, MeasurandId, MeasuredQty, ProductClass, QuantityKind,
        Ratio, RuleEditionId, RuleEditionRow, UnitRegistry,
    },
};
use std::{collections::BTreeMap, fmt};

pub const MAX_PRODUCTS: usize = 256;
pub const MAX_PRODUCT_BYTES: usize = 64 * 1024;
pub const MAX_PRODUCT_REGISTRY_BYTES: usize = 8 * 1024 * 1024;
const MAX_FIELD: usize = 1024;
const MAX_ITEMS: usize = 64;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProductEvidence {
    pub source: EvidenceRef,
    pub class: EvidenceClass,
}

/// Supplied grading, treatment or certification authority. This is separate
/// from UnitRegistry's rule rows, which admit only log-scaling families.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StandardEdition {
    pub id: RuleEditionId,
    pub family: String,
    pub source: String,
    pub sha256: Option<Sha256>,
    pub evidence: ProductEvidence,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MoistureBasis {
    WetMass,
    DryMass,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MoistureBand {
    pub basis: MoistureBasis,
    pub lo: Ratio,
    pub hi: Ratio,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MoistureFact {
    pub basis: MoistureBasis,
    pub fraction: Ratio,
}

/// Every present bound must be met. An empty species list is unrestricted.
/// Sweep is millimetres per metre; defect is a fraction in [0,1]. Moisture
/// explicitly distinguishes water/wet mass from water/dry mass.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MaterialIdentity {
    pub class: ProductClass,
    pub species: Vec<SpeciesId>,
    pub min_sed_mm: Option<u16>,
    pub max_sed_mm: Option<u16>,
    pub max_butt_dib_mm: Option<u16>,
    pub min_len_mm: Option<u32>,
    pub max_sweep_mm_m: Option<Ratio>,
    pub defect_limit: Option<Ratio>,
    pub mc_band: Option<MoistureBand>,
}

/// Retention is an admitted measurement, including its assay method and basis.
/// Grade, penetration and acceptance identifiers use exact equality; there is
/// no assumed ordering of grades or interpretation of free-form standards.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IntendedUseSpec {
    pub edition: RuleEditionId,
    pub visual_grade: Option<GradeId>,
    pub structural_grade: Option<String>,
    pub treatment_use_cat: Option<String>,
    pub retention: Option<MeasuredQty>,
    pub penetration: Option<String>,
    pub acceptance: Option<String>,
    pub supersedes: Option<RuleEditionId>,
    pub certification: Vec<RuleEditionId>,
    pub scale_rule: MeasurandId,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SalesSku {
    pub sku: String,
    pub use_spec: IntendedUseSpec,
    /// Resolved references only. Substitution never bypasses qualification.
    pub substitutions: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProductSpec {
    pub class: ProductClass,
    pub species: Vec<SpeciesId>,
    pub grade: Option<GradeId>,
    pub min_sed_mm: Option<u16>,
    pub max_sed_mm: Option<u16>,
    pub max_butt_dib_mm: Option<u16>,
    pub min_len_mm: Option<u32>,
    pub basis: MeasurandId,
    pub material: Option<MaterialIdentity>,
    pub sku: Option<SalesSku>,
}

/// Registration retains the complete scale coordinate, beyond a measurand's
/// labels. `quantity_unit` does not create or execute a conversion.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProductRegistration {
    pub name: String,
    pub spec: ProductSpec,
    pub quantity_unit: MeasUnit,
    pub evidence: ProductEvidence,
}

/// A supplied log's usable dimensions exclude trim and kerf. Missing quality
/// observations remain unknown, so they cannot satisfy a required bound.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LogFacts {
    pub species: SpeciesId,
    pub sed_mm: u16,
    pub butt_dib_mm: u16,
    pub len_mm: u32,
    pub sweep_mm_m: Option<Ratio>,
    pub defect_fraction: Option<Ratio>,
    pub moisture: Option<MoistureFact>,
    /// Edition under which the supplied grade/treatment/acceptance labels were
    /// assessed. An identical label from another edition is not a regrading.
    pub quality_edition: Option<RuleEditionId>,
    pub visual_grade: Option<GradeId>,
    pub structural_grade: Option<String>,
    pub treatment_use_cat: Option<String>,
    pub retention: Option<MeasuredQty>,
    pub penetration: Option<String>,
    pub acceptance: Option<String>,
    pub certification: Vec<RuleEditionId>,
    pub evidence: ProductEvidence,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnmetRequirement {
    Species,
    Diameter,
    Length,
    Sweep,
    Defect,
    Moisture,
    VisualGrade,
    StructuralGrade,
    Treatment,
    Retention,
    Penetration,
    Acceptance,
    Certification,
    QualityEdition,
}

impl UnmetRequirement {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Species => "species",
            Self::Diameter => "diameter",
            Self::Length => "length",
            Self::Sweep => "sweep",
            Self::Defect => "defect",
            Self::Moisture => "moisture",
            Self::VisualGrade => "visual_grade",
            Self::StructuralGrade => "structural_grade",
            Self::Treatment => "treatment",
            Self::Retention => "retention",
            Self::Penetration => "penetration",
            Self::Acceptance => "acceptance",
            Self::Certification => "certification",
            Self::QualityEdition => "quality_edition",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Qualification {
    product: Digest32,
    registry: Digest32,
    facts: Digest32,
    inputs: Digest32,
    bytes: Vec<u8>,
    unmet: Vec<UnmetRequirement>,
    evidence: EvidenceClass,
}

/// Internal, immutable admission reused across candidate prices. Borrowing the
/// facts and unit registry prevents edits between validation and qualification.
pub(crate) struct CheckedLogFacts<'a> {
    log: &'a LogFacts,
    registry: &'a UnitRegistry,
    authority: Digest32,
    facts: Digest32,
    value: Value,
}
impl CheckedLogFacts<'_> {
    pub(crate) fn record(&self) -> &Value {
        &self.value
    }
}
impl Qualification {
    pub fn product(&self) -> Digest32 {
        self.product
    }
    pub fn registry(&self) -> Digest32 {
        self.registry
    }
    pub fn facts(&self) -> Digest32 {
        self.facts
    }
    pub fn inputs(&self) -> Digest32 {
        self.inputs
    }
    pub fn inputs_p8(&self) -> &[u8] {
        &self.bytes
    }
    pub fn qualifies(&self) -> bool {
        self.unmet.is_empty()
    }
    pub fn unmet(&self) -> &[UnmetRequirement] {
        &self.unmet
    }
    pub fn evidence(&self) -> &EvidenceClass {
        &self.evidence
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProductError {
    code: RefusalCode,
    field: String,
    detail: String,
}
impl ProductError {
    pub fn code(&self) -> RefusalCode {
        self.code
    }
    pub fn field(&self) -> &str {
        &self.field
    }
    pub fn detail(&self) -> &str {
        &self.detail
    }
    fn new(code: u16, field: &str, detail: impl Into<String>) -> Self {
        Self {
            code: RefusalCode(code),
            field: field.into(),
            detail: detail.into(),
        }
    }
}
impl fmt::Display for ProductError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "FFOREST-REF-{} {}: {}",
            self.code.0, self.field, self.detail
        )
    }
}
impl std::error::Error for ProductError {}
impl From<canonical::Error> for ProductError {
    fn from(e: canonical::Error) -> Self {
        Self::new(218, "products.canonical", e.to_string())
    }
}
impl From<fforest_core::units::CardApplyError> for ProductError {
    fn from(e: fforest_core::units::CardApplyError) -> Self {
        let code = match &e {
            fforest_core::units::CardApplyError::Refused(r) => r.code().0,
            fforest_core::units::CardApplyError::Arithmetic(e) => e.code().0,
            fforest_core::units::CardApplyError::Quantity(e) => e.code().map_or(111, |c| c.0),
        };
        Self::new(code, "products.quantity", e.to_string())
    }
}
impl From<fforest_core::money::wide::WideError> for ProductError {
    fn from(e: fforest_core::money::wide::WideError) -> Self {
        Self::new(e.code().0, "products.arithmetic", e.to_string())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegisteredProduct {
    id: Digest32,
    row: ProductRegistration,
    coordinate: MeasuredQty,
    bytes: Vec<u8>,
}
impl RegisteredProduct {
    pub fn id(&self) -> Digest32 {
        self.id
    }
    pub fn name(&self) -> &str {
        &self.row.name
    }
    pub fn spec(&self) -> &ProductSpec {
        &self.row.spec
    }
    pub fn evidence(&self) -> &ProductEvidence {
        &self.row.evidence
    }
    pub fn coordinate(&self) -> &MeasuredQty {
        &self.coordinate
    }
    pub fn inputs_p8(&self) -> &[u8] {
        &self.bytes
    }
}

/// Immutable supplied product and standard authority. All editions (including
/// certifications and superseded editions) resolve through its separate
/// supplied standards. Replacing a standard changes the product identity;
/// reusing changed quantity definitions refuses use of the old admission.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProductRegistry {
    products: BTreeMap<Digest32, RegisteredProduct>,
    names: BTreeMap<String, Digest32>,
    standards: BTreeMap<RuleEditionId, StandardEdition>,
    superseded: BTreeMap<RuleEditionId, RuleEditionId>,
    bytes: Vec<u8>,
    id: Digest32,
}

impl ProductRegistry {
    pub fn new(
        rows: Vec<ProductRegistration>,
        registry: &UnitRegistry,
    ) -> Result<Self, ProductError> {
        Self::new_with_standards(rows, vec![], registry)
    }

    pub fn new_with_standards(
        rows: Vec<ProductRegistration>,
        supplied_standards: Vec<StandardEdition>,
        registry: &UnitRegistry,
    ) -> Result<Self, ProductError> {
        if rows.is_empty() || rows.len() > MAX_PRODUCTS {
            return Err(ProductError::new(
                242,
                "products.rows",
                "supply 1..=256 product rows",
            ));
        }
        let mut products = BTreeMap::new();
        let mut names = BTreeMap::new();
        if supplied_standards.len() > 1024 {
            return Err(ProductError::new(
                242,
                "products.standards",
                "standards exceed 1024 rows",
            ));
        }
        let mut standards = BTreeMap::new();
        for row in supplied_standards {
            bounded(&row.id.0, "products.standard.id")?;
            bounded(&row.family, "products.standard.family")?;
            bounded(&row.source, "products.standard.source")?;
            proof_record(&row.evidence)?;
            if standards.insert(row.id.clone(), row).is_some() {
                return Err(ProductError::new(
                    218,
                    "products.standards",
                    "duplicate standard edition",
                ));
            }
        }
        let mut superseded = BTreeMap::new();
        let mut edition_edges = BTreeMap::new();
        let mut skus = BTreeMap::new();
        let mut bytes_used = 0usize;
        for mut row in rows {
            bounded(&row.name, "products.name")?;
            if names.contains_key(&row.name) {
                return Err(ProductError::new(
                    218,
                    "products.name",
                    "duplicate product name",
                ));
            }
            normalize_spec(&mut row.spec, registry, &standards)?;
            let coordinate = MeasuredQty::from_fraction(
                WideFrac::integer(0),
                row.quantity_unit,
                row.spec.basis.clone(),
                registry,
            )?;
            let definition = quantity_record(&coordinate, registry)?;
            if !matches!(
                row.spec.basis.kind,
                QuantityKind::Mass | QuantityKind::Volume | QuantityKind::LogScaleBoardFeet
            ) {
                return Err(ProductError::new(
                    107,
                    "products.basis",
                    "product quantities require mass, physical volume or imported log scale",
                ));
            }
            if matches!(
                row.spec.basis.kind,
                QuantityKind::Mass | QuantityKind::Volume
            ) && coordinate.unit_definition().si.is_none_or(|x| x.num() <= 0)
            {
                return Err(ProductError::new(
                    107,
                    "products.basis",
                    "physical product quantities require a positive SI definition",
                ));
            }
            let bytes = canonical::encode(&obj([
                ("version", 1u32.to_value()),
                ("name", row.name.to_value()),
                ("spec", spec_record(&row.spec, registry)?),
                ("standards", spec_standards(&row.spec, &standards)),
                ("quantity", definition),
                ("evidence", proof_record(&row.evidence)?),
            ]))?;
            if bytes.len() > MAX_PRODUCT_BYTES {
                return Err(ProductError::new(
                    242,
                    "products.row",
                    "product record exceeds 64 KiB",
                ));
            }
            bytes_used += bytes.len();
            if bytes_used > MAX_PRODUCT_REGISTRY_BYTES {
                return Err(ProductError::new(
                    242,
                    "products.registry",
                    "product records exceed 8 MiB",
                ));
            }
            let id = digest("FFOREST-SUPPLIED-PRODUCT-1", &bytes);
            if let Some(sku) = &row.spec.sku {
                if skus.insert(sku.sku.clone(), id).is_some() {
                    return Err(ProductError::new(
                        218,
                        "products.sku",
                        "duplicate sales SKU",
                    ));
                }
                if let Some(previous) = edition_edges.insert(
                    sku.use_spec.edition.clone(),
                    sku.use_spec.supersedes.clone(),
                ) {
                    if previous != sku.use_spec.supersedes {
                        return Err(ProductError::new(
                            218,
                            "products.supersedes",
                            "one edition has conflicting supersession declarations",
                        ));
                    }
                }
                if let Some(old) = &sku.use_spec.supersedes {
                    if let Some(other) =
                        superseded.insert(old.clone(), sku.use_spec.edition.clone())
                    {
                        if other != sku.use_spec.edition {
                            return Err(ProductError::new(
                                218,
                                "products.supersedes",
                                "ambiguous replacement editions",
                            ));
                        }
                    }
                }
            }
            names.insert(row.name.clone(), id);
            products.insert(
                id,
                RegisteredProduct {
                    id,
                    row,
                    coordinate,
                    bytes,
                },
            );
        }
        for product in products.values() {
            if let Some(sku) = &product.spec().sku {
                for substitute in &sku.substitutions {
                    if !skus.contains_key(substitute) {
                        return Err(ProductError::new(
                            218,
                            "products.substitution",
                            "unresolved substitution SKU",
                        ));
                    }
                }
            }
        }
        for first in superseded.keys() {
            let mut next = first;
            let mut count = 0;
            while let Some(replacement) = superseded.get(next) {
                count += 1;
                if count > superseded.len() {
                    return Err(ProductError::new(
                        218,
                        "products.supersedes",
                        "cyclic standard supersession",
                    ));
                }
                next = replacement;
            }
        }
        let bytes = canonical::encode(&obj([
            ("version", 1u32.to_value()),
            (
                "products",
                Value::Array(
                    products
                        .values()
                        .map(|x| canonical::decode(&x.bytes))
                        .collect::<Result<_, _>>()?,
                ),
            ),
            (
                "standards",
                Value::Array(standards.values().map(standard_record).collect()),
            ),
        ]))?;
        if bytes.len() > MAX_PRODUCT_REGISTRY_BYTES {
            return Err(ProductError::new(
                242,
                "products.registry",
                "complete product authority exceeds 8 MiB",
            ));
        }
        let id = digest("FFOREST-SUPPLIED-PRODUCT-REGISTRY-1", &bytes);
        Ok(Self {
            products,
            names,
            standards,
            superseded,
            bytes,
            id,
        })
    }

    pub fn id(&self) -> Digest32 {
        self.id
    }
    pub fn inputs_p8(&self) -> &[u8] {
        &self.bytes
    }
    pub fn get(&self, id: Digest32) -> Option<&RegisteredProduct> {
        self.products.get(&id)
    }
    pub fn named(&self, name: &str) -> Option<&RegisteredProduct> {
        self.names.get(name).and_then(|id| self.products.get(id))
    }
    pub fn products(&self) -> impl Iterator<Item = &RegisteredProduct> {
        self.products.values()
    }

    pub fn check_context(&self, registry: &UnitRegistry) -> Result<(), ProductError> {
        for product in self.products.values() {
            quantity_record(&product.coordinate, registry)?;
            if let Some(retention) = product
                .spec()
                .sku
                .as_ref()
                .and_then(|s| s.use_spec.retention.as_ref())
            {
                quantity_record(retention, registry)?;
            }
        }
        Ok(())
    }

    /// Check at use, not only on construction of a price or contract record.
    pub fn spec_current(&self, id: Digest32) -> Result<&RegisteredProduct, ProductError> {
        let product = self.products.get(&id).ok_or_else(|| {
            ProductError::new(218, "products.id", "unknown product content identity")
        })?;
        if let Some(sku) = &product.spec().sku {
            if std::iter::once(&sku.use_spec.edition)
                .chain(&sku.use_spec.certification)
                .any(|id| self.superseded.contains_key(id))
            {
                return Err(ProductError::new(
                    214,
                    "products.edition",
                    "product cites a superseded standard edition",
                ));
            }
        }
        Ok(product)
    }

    /// Evidence ceiling for a current product and every quality standard it
    /// requires. Downstream pricing and invoicing retain this dependency even
    /// when they consume supplied measurements instead of qualifying a log.
    pub fn effective_evidence(&self, id: Digest32) -> Result<EvidenceClass, ProductError> {
        let product = self.spec_current(id)?;
        let mut class = evidence::meet(&EvidenceClass::Derived, &product.evidence().class);
        if let Some(sku) = &product.spec().sku {
            for edition in std::iter::once(&sku.use_spec.edition).chain(&sku.use_spec.certification)
            {
                class = evidence::meet(&class, &self.standards[edition].evidence.class);
            }
        }
        Ok(class)
    }

    /// Full-fact pure qualification. More than one product may qualify; this
    /// is an eligibility result and does not create or consume a custody lot.
    pub fn qualify(
        &self,
        log: &LogFacts,
        product: Digest32,
        registry: &UnitRegistry,
        work: &mut WorkBudget,
    ) -> Result<Qualification, ProductError> {
        self.check_context(registry)?;
        let facts = self.check_facts(log, registry)?;
        self.qualify_after_context_check(&facts, product, work)
    }

    /// Caller must first check this immutable product registry against the
    /// borrowed quantity registry. This is deliberately not a public bypass.
    pub(crate) fn qualify_after_context_check(
        &self,
        checked: &CheckedLogFacts<'_>,
        product: Digest32,
        work: &mut WorkBudget,
    ) -> Result<Qualification, ProductError> {
        if checked.authority != self.id {
            return Err(ProductError::new(
                218,
                "products.facts.authority",
                "checked facts belong to another product authority",
            ));
        }
        let log = checked.log;
        let registry = checked.registry;
        let facts = checked.facts;
        let bytes = canonical::encode(&obj([
            ("version", 1u32.to_value()),
            ("registry", self.id.to_value()),
            ("product", product.to_value()),
            ("facts", checked.value.clone()),
        ]))?;
        if bytes.len() > MAX_PRODUCT_BYTES {
            return Err(ProductError::new(
                242,
                "products.qualification",
                "qualification input exceeds 64 KiB",
            ));
        }
        let inputs = digest("FFOREST-PRODUCT-QUALIFICATION-INPUT-1", &bytes);
        let admitted = self.spec_current(product)?;
        let spec = admitted.spec();
        let mut unmet = Vec::new();
        let mut add = |bad: bool, reason| {
            if bad && !unmet.contains(&reason) {
                unmet.push(reason);
            }
        };
        add(
            !spec.species.is_empty() && !spec.species.contains(&log.species),
            UnmetRequirement::Species,
        );
        add(
            spec.min_sed_mm.is_some_and(|n| log.sed_mm < n),
            UnmetRequirement::Diameter,
        );
        add(
            spec.max_sed_mm.is_some_and(|n| log.sed_mm > n)
                || spec.max_butt_dib_mm.is_some_and(|n| log.butt_dib_mm > n),
            UnmetRequirement::Diameter,
        );
        add(
            spec.min_len_mm.is_some_and(|n| log.len_mm < n),
            UnmetRequirement::Length,
        );
        add(
            spec.grade
                .as_ref()
                .is_some_and(|g| log.visual_grade.as_ref() != Some(g)),
            UnmetRequirement::VisualGrade,
        );
        if let Some(m) = &spec.material {
            add(
                !m.species.is_empty() && !m.species.contains(&log.species),
                UnmetRequirement::Species,
            );
            add(
                m.min_sed_mm.is_some_and(|n| log.sed_mm < n),
                UnmetRequirement::Diameter,
            );
            add(
                m.max_sed_mm.is_some_and(|n| log.sed_mm > n)
                    || m.max_butt_dib_mm.is_some_and(|n| log.butt_dib_mm > n),
                UnmetRequirement::Diameter,
            );
            add(
                m.min_len_mm.is_some_and(|n| log.len_mm < n),
                UnmetRequirement::Length,
            );
            add(
                m.max_sweep_mm_m
                    .is_some_and(|n| log.sweep_mm_m.is_none_or(|x| x > n)),
                UnmetRequirement::Sweep,
            );
            add(
                m.defect_limit
                    .is_some_and(|n| log.defect_fraction.is_none_or(|x| x > n)),
                UnmetRequirement::Defect,
            );
            add(
                m.mc_band.as_ref().is_some_and(|b| {
                    log.moisture.as_ref().is_none_or(|x| {
                        x.basis != b.basis || x.fraction < b.lo || x.fraction > b.hi
                    })
                }),
                UnmetRequirement::Moisture,
            );
        }
        if let Some(sku) = &spec.sku {
            let u = &sku.use_spec;
            let interpreted = spec.grade.is_some()
                || u.visual_grade.is_some()
                || u.structural_grade.is_some()
                || u.treatment_use_cat.is_some()
                || u.penetration.is_some()
                || u.acceptance.is_some();
            add(
                interpreted && log.quality_edition.as_ref() != Some(&u.edition),
                UnmetRequirement::QualityEdition,
            );
            add(
                u.visual_grade
                    .as_ref()
                    .is_some_and(|g| log.visual_grade.as_ref() != Some(g)),
                UnmetRequirement::VisualGrade,
            );
            add(
                u.structural_grade
                    .as_ref()
                    .is_some_and(|g| log.structural_grade.as_ref() != Some(g)),
                UnmetRequirement::StructuralGrade,
            );
            add(
                u.treatment_use_cat
                    .as_ref()
                    .is_some_and(|g| log.treatment_use_cat.as_ref() != Some(g)),
                UnmetRequirement::Treatment,
            );
            add(
                u.penetration
                    .as_ref()
                    .is_some_and(|g| log.penetration.as_ref() != Some(g)),
                UnmetRequirement::Penetration,
            );
            add(
                u.acceptance
                    .as_ref()
                    .is_some_and(|g| log.acceptance.as_ref() != Some(g)),
                UnmetRequirement::Acceptance,
            );
            add(
                !u.certification
                    .iter()
                    .all(|g| log.certification.contains(g)),
                UnmetRequirement::Certification,
            );
            if let Some(minimum) = &u.retention {
                let bad = if let Some(actual) = &log.retention {
                    same_coordinate(minimum, actual, registry)?;
                    actual.fraction().cmp(minimum.fraction(), work)? == std::cmp::Ordering::Less
                } else {
                    true
                };
                add(bad, UnmetRequirement::Retention);
            }
        }
        let mut class = evidence::meet(
            &EvidenceClass::Derived,
            &evidence::meet(&admitted.row.evidence.class, &log.evidence.class),
        );
        if let Some(sku) = &spec.sku {
            for id in std::iter::once(&sku.use_spec.edition).chain(&sku.use_spec.certification) {
                class = evidence::meet(&class, &self.standards[id].evidence.class);
            }
        }
        for id in &log.certification {
            class = evidence::meet(&class, &self.standards[id].evidence.class);
        }
        if let Some(id) = &log.quality_edition {
            class = evidence::meet(&class, &self.standards[id].evidence.class);
        }
        Ok(Qualification {
            product,
            registry: self.id,
            facts,
            inputs,
            bytes,
            unmet,
            evidence: class,
        })
    }

    /// Offer-time guard: an ineligible log is REF-161, including a treatment or
    /// intended-use mismatch. Call `qualify` when enumerating alternatives.
    pub fn require_qualification(
        &self,
        log: &LogFacts,
        product: Digest32,
        registry: &UnitRegistry,
        work: &mut WorkBudget,
    ) -> Result<Qualification, ProductError> {
        let result = self.qualify(log, product, registry, work)?;
        if !result.qualifies() {
            return Err(ProductError::new(
                161,
                "products.qualification",
                result
                    .unmet
                    .iter()
                    .map(|x| x.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
            ));
        }
        Ok(result)
    }

    pub(crate) fn check_facts<'a>(
        &self,
        log: &'a LogFacts,
        registry: &'a UnitRegistry,
    ) -> Result<CheckedLogFacts<'a>, ProductError> {
        let value = facts_record(log, registry, &self.standards)?;
        let bytes = canonical::encode(&value)?;
        if bytes.len() > MAX_PRODUCT_BYTES {
            return Err(ProductError::new(
                242,
                "products.facts",
                "log facts exceed 64 KiB",
            ));
        }
        let facts = digest("FFOREST-SUPPLIED-LOG-FACTS-1", &bytes);
        Ok(CheckedLogFacts {
            log,
            registry,
            authority: self.id,
            facts,
            value,
        })
    }
}

pub fn spec_current<'a>(
    spec: &RegisteredProduct,
    products: &'a ProductRegistry,
) -> Result<&'a RegisteredProduct, ProductError> {
    if let Some(sku) = &spec.spec().sku {
        if std::iter::once(&sku.use_spec.edition)
            .chain(&sku.use_spec.certification)
            .any(|id| products.superseded.contains_key(id))
        {
            return Err(ProductError::new(
                214,
                "products.edition",
                "product cites a superseded standard edition",
            ));
        }
    }
    products.spec_current(spec.id())
}

pub(crate) fn digest(domain: &str, bytes: &[u8]) -> Digest32 {
    Digest32(fforest_core::lift::hash::hash_domain(domain, bytes).0)
}

fn bounded(s: &str, field: &str) -> Result<(), ProductError> {
    if s.is_empty() || s.len() > MAX_FIELD || s.trim() != s || s.chars().any(char::is_control) {
        return Err(ProductError::new(
            if s.len() > MAX_FIELD { 242 } else { 218 },
            field,
            "supply a nonempty bounded label without surrounding whitespace or control characters",
        ));
    }
    Ok(())
}
fn strings(values: &mut Vec<String>, field: &str) -> Result<(), ProductError> {
    if values.len() > MAX_ITEMS {
        return Err(ProductError::new(242, field, "list exceeds 64 items"));
    }
    for v in values.iter() {
        bounded(v, field)?;
    }
    values.sort();
    if values.windows(2).any(|w| w[0] == w[1]) {
        return Err(ProductError::new(218, field, "duplicate list item"));
    }
    Ok(())
}
fn species(values: &mut Vec<SpeciesId>) -> Result<(), ProductError> {
    if values.len() > MAX_ITEMS {
        return Err(ProductError::new(
            242,
            "products.species",
            "species list exceeds 64 items",
        ));
    }
    for v in values.iter() {
        bounded(v.as_str(), "products.species")?;
        canonical::to_bytes(v)?;
    }
    values.sort();
    if values.windows(2).any(|w| w[0] == w[1]) {
        return Err(ProductError::new(
            218,
            "products.species",
            "duplicate species",
        ));
    }
    Ok(())
}
fn optional_text(value: &Option<String>, field: &str) -> Result<(), ProductError> {
    if let Some(x) = value {
        bounded(x, field)?;
    }
    Ok(())
}
fn ratio_nonnegative(value: Ratio, field: &str) -> Result<(), ProductError> {
    if value < Ratio::ZERO {
        return Err(ProductError::new(
            218,
            field,
            "negative bound or observation",
        ));
    }
    Ok(())
}
fn fraction(value: Ratio, field: &str) -> Result<(), ProductError> {
    if value < Ratio::ZERO || value > Ratio::ONE {
        return Err(ProductError::new(218, field, "fraction must be in [0,1]"));
    }
    Ok(())
}
fn standard(
    id: &RuleEditionId,
    rows: &BTreeMap<RuleEditionId, StandardEdition>,
) -> Result<(), ProductError> {
    bounded(&id.0, "products.edition")?;
    let row = rows.get(id).ok_or_else(|| {
        ProductError::new(
            107,
            "products.edition",
            "unresolved quality standard edition",
        )
    })?;
    bounded(&row.family, "products.standard.family")?;
    bounded(&row.source, "products.standard.source")?;
    Ok(())
}
fn normalize_spec(
    spec: &mut ProductSpec,
    registry: &UnitRegistry,
    standards: &BTreeMap<RuleEditionId, StandardEdition>,
) -> Result<(), ProductError> {
    species(&mut spec.species)?;
    spec.basis.validate()?;
    if spec.basis.method.as_str().len() > MAX_FIELD || spec.basis.bases.len() > MAX_ITEMS {
        return Err(ProductError::new(
            242,
            "products.basis",
            "measurement identity exceeds its bound",
        ));
    }
    if spec.min_sed_mm == Some(0) || spec.min_len_mm == Some(0) {
        return Err(ProductError::new(
            218,
            "products.geometry",
            "present minimum dimensions must be positive",
        ));
    }
    diameter_bounds(spec.min_sed_mm, spec.max_sed_mm, spec.max_butt_dib_mm)?;
    if let Some(g) = &spec.grade {
        if spec.sku.is_none() {
            return Err(ProductError::new(
                218,
                "products.grade",
                "a required interpreted grade needs an edition-pinned intended-use specification",
            ));
        }
        bounded(g.as_str(), "products.grade")?;
        canonical::to_bytes(g)?;
    }
    if let Some(m) = &mut spec.material {
        if m.class != spec.class {
            return Err(ProductError::new(
                218,
                "products.class",
                "material and product classes disagree",
            ));
        }
        species(&mut m.species)?;
        if m.min_sed_mm == Some(0) || m.min_len_mm == Some(0) {
            return Err(ProductError::new(
                218,
                "products.material.geometry",
                "present minimum dimensions must be positive",
            ));
        }
        diameter_bounds(m.min_sed_mm, m.max_sed_mm, m.max_butt_dib_mm)?;
        if let Some(x) = m.max_sweep_mm_m {
            ratio_nonnegative(x, "products.sweep")?;
        }
        if let Some(x) = m.defect_limit {
            fraction(x, "products.defect")?;
        }
        if let Some(b) = &m.mc_band {
            ratio_nonnegative(b.lo, "products.moisture")?;
            if b.hi < b.lo || (b.basis == MoistureBasis::WetMass && b.hi > Ratio::ONE) {
                return Err(ProductError::new(
                    218,
                    "products.moisture",
                    "invalid moisture interval",
                ));
            }
        }
    }
    if let Some(sku) = &mut spec.sku {
        bounded(&sku.sku, "products.sku")?;
        strings(&mut sku.substitutions, "products.substitutions")?;
        let u = &mut sku.use_spec;
        standard(&u.edition, standards)?;
        if let Some(id) = &u.supersedes {
            standard(id, standards)?;
            if id == &u.edition {
                return Err(ProductError::new(
                    218,
                    "products.supersedes",
                    "edition cannot supersede itself",
                ));
            }
        }
        if u.scale_rule != spec.basis {
            return Err(ProductError::new(
                105,
                "products.scale_rule",
                "intended-use scale and product measurand differ",
            ));
        }
        if let Some(g) = &u.visual_grade {
            bounded(g.as_str(), "products.visual_grade")?;
            canonical::to_bytes(g)?;
        }
        for value in [
            &u.structural_grade,
            &u.treatment_use_cat,
            &u.penetration,
            &u.acceptance,
        ] {
            optional_text(value, "products.intended_use")?;
        }
        if u.certification.len() > MAX_ITEMS {
            return Err(ProductError::new(
                242,
                "products.certification",
                "certification list exceeds its bound",
            ));
        }
        u.certification.sort();
        if u.certification.windows(2).any(|w| w[0] == w[1]) {
            return Err(ProductError::new(
                218,
                "products.certification",
                "duplicate certification",
            ));
        }
        for id in &u.certification {
            standard(id, standards)?;
        }
        if let Some(q) = &u.retention {
            quantity_record(q, registry)?;
        }
    }
    Ok(())
}

fn diameter_bounds(
    minimum: Option<u16>,
    maximum: Option<u16>,
    butt: Option<u16>,
) -> Result<(), ProductError> {
    if maximum == Some(0) || butt == Some(0) || minimum.zip(maximum).is_some_and(|(lo, hi)| lo > hi)
    {
        return Err(ProductError::new(
            218,
            "products.diameter",
            "invalid minimum/maximum log diameter bounds",
        ));
    }
    Ok(())
}

pub(crate) fn proof_record(proof: &ProductEvidence) -> Result<Value, ProductError> {
    canonical::to_bytes(&proof.class)?;
    Ok(obj([
        ("source", proof.source.digest.to_value()),
        ("class", proof.class.to_value()),
    ]))
}
fn quantity_rule_record(row: &RuleEditionRow) -> Value {
    obj([
        ("id", row.id.to_value()),
        ("family", row.family.to_value()),
        ("source", row.source.to_value()),
        ("sha256", row.sha256.to_value()),
    ])
}
fn standard_record(row: &StandardEdition) -> Value {
    obj([
        ("id", row.id.to_value()),
        ("family", row.family.to_value()),
        ("source", row.source.to_value()),
        ("sha256", row.sha256.to_value()),
        (
            "evidence",
            obj([
                ("source", row.evidence.source.digest.to_value()),
                ("class", row.evidence.class.to_value()),
            ]),
        ),
    ])
}

fn spec_standards(
    spec: &ProductSpec,
    standards: &BTreeMap<RuleEditionId, StandardEdition>,
) -> Value {
    let mut rows = BTreeMap::new();
    if let Some(sku) = &spec.sku {
        let u = &sku.use_spec;
        for id in std::iter::once(&u.edition)
            .chain(u.supersedes.iter())
            .chain(&u.certification)
        {
            rows.insert(id, standards.get(id).expect("validated standard"));
        }
    }
    Value::Array(rows.values().map(|r| standard_record(r)).collect())
}

/// Re-admit the original value, preserving the exact/binary-origin boundary and
/// the complete private log-rule and merchandising admission in MeasuredQty.
pub(crate) fn quantity_record(
    q: &MeasuredQty,
    registry: &UnitRegistry,
) -> Result<Value, ProductError> {
    if q.has_binary64_origin() {
        return Err(ProductError::new(
            121,
            "products.quantity",
            "explicitly quantize binary-origin inputs before qualification",
        ));
    }
    if q.fraction().is_negative() {
        return Err(ProductError::new(
            218,
            "products.quantity",
            "negative quantity or quality observation",
        ));
    }
    if q.measurand().method.as_str().len() > MAX_FIELD || q.measurand().bases.len() > MAX_ITEMS {
        return Err(ProductError::new(
            242,
            "products.quantity",
            "quantity metadata exceeds its bound",
        ));
    }
    let current = MeasuredQty::from_fraction(
        q.fraction().clone(),
        q.unit(),
        q.measurand().clone(),
        registry,
    )?;
    if &current != q {
        return Err(ProductError::new(
            109,
            "products.quantity",
            "admitted quantity definition changed",
        ));
    }
    let mut rules = Vec::new();
    let mut merch = Vec::new();
    for b in &q.measurand().bases {
        match b {
            BasisTag::Rule(id) => {
                bounded(&id.0, "products.quantity.rule")?;
                if let Some(row) = registry.rule_edition(id) {
                    bounded(&row.family, "products.quantity.rule")?;
                    bounded(&row.source, "products.quantity.rule")?;
                    rules.push(quantity_rule_record(row));
                }
            }
            BasisTag::Merch(id) => {
                bounded(&id.0, "products.quantity.merch")?;
                if let Some(row) = registry.merch_spec(id) {
                    if row.limits.len() + row.deductions.len() > MAX_ITEMS {
                        return Err(ProductError::new(
                            242,
                            "products.quantity.merch",
                            "merchandising metadata exceeds its bound",
                        ));
                    }
                    for s in row.limits.iter().chain(&row.deductions) {
                        bounded(s, "products.quantity.merch")?;
                    }
                    merch.push(obj([
                        ("id", row.id.to_value()),
                        ("rule_edition", row.rule_edition.to_value()),
                        ("limits", row.limits.to_value()),
                        ("deductions", row.deductions.to_value()),
                    ]));
                }
            }
            _ => {}
        }
    }
    let row = q.unit_definition();
    Ok(obj([
        ("measurand", q.measurand().to_value()),
        ("value", canonical::hex_bytes(&q.fraction().to_bytes())),
        (
            "unit",
            obj([
                ("id", row.id.to_value()),
                ("dimension", row.dimension.to_value()),
                ("si", row.si.to_value()),
                ("bases", row.bases.to_value()),
            ]),
        ),
        ("rules", Value::Array(rules)),
        ("merch", Value::Array(merch)),
    ]))
}

pub(crate) fn same_coordinate(
    a: &MeasuredQty,
    b: &MeasuredQty,
    registry: &UnitRegistry,
) -> Result<(), ProductError> {
    quantity_record(a, registry)?;
    quantity_record(b, registry)?;
    if a.measurand().kind != b.measurand().kind || a.measurand().bases != b.measurand().bases {
        return Err(ProductError::new(
            105,
            "products.quantity.basis",
            "quantity bases differ; supply an explicit conversion",
        ));
    }
    if a.measurand().method != b.measurand().method {
        return Err(ProductError::new(
            113,
            "products.quantity.method",
            "measurement methods differ; supply an explicit mapping",
        ));
    }
    if a.unit() != b.unit() {
        return Err(ProductError::new(
            109,
            "products.quantity.unit",
            "quantity units differ; supply an explicit conversion",
        ));
    }
    Ok(())
}

fn basis_record(b: MoistureBasis) -> Value {
    Value::str(match b {
        MoistureBasis::WetMass => "WetMass",
        MoistureBasis::DryMass => "DryMass",
    })
}
fn spec_record(spec: &ProductSpec, registry: &UnitRegistry) -> Result<Value, ProductError> {
    let material = spec.material.as_ref().map_or(Value::Null, |m| {
        obj([
            ("class", m.class.to_value()),
            ("species", m.species.to_value()),
            ("min_sed_mm", m.min_sed_mm.to_value()),
            ("min_len_mm", m.min_len_mm.to_value()),
            ("max_sed_mm", m.max_sed_mm.to_value()),
            ("max_butt_dib_mm", m.max_butt_dib_mm.to_value()),
            ("max_sweep_mm_m", m.max_sweep_mm_m.to_value()),
            ("defect_limit", m.defect_limit.to_value()),
            (
                "mc_band",
                m.mc_band.as_ref().map_or(Value::Null, |b| {
                    obj([
                        ("basis", basis_record(b.basis)),
                        ("lo", b.lo.to_value()),
                        ("hi", b.hi.to_value()),
                    ])
                }),
            ),
        ])
    });
    let sku = if let Some(s) = &spec.sku {
        let u = &s.use_spec;
        obj([
            ("sku", s.sku.to_value()),
            ("substitutions", s.substitutions.to_value()),
            (
                "use_spec",
                obj([
                    ("edition", u.edition.to_value()),
                    ("visual_grade", u.visual_grade.to_value()),
                    ("structural_grade", u.structural_grade.to_value()),
                    ("treatment_use_cat", u.treatment_use_cat.to_value()),
                    (
                        "retention",
                        u.retention
                            .as_ref()
                            .map(|q| quantity_record(q, registry))
                            .transpose()?
                            .unwrap_or(Value::Null),
                    ),
                    ("penetration", u.penetration.to_value()),
                    ("acceptance", u.acceptance.to_value()),
                    ("supersedes", u.supersedes.to_value()),
                    ("certification", u.certification.to_value()),
                    ("scale_rule", u.scale_rule.to_value()),
                ]),
            ),
        ])
    } else {
        Value::Null
    };
    Ok(obj([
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
    ]))
}

fn facts_record(
    f: &LogFacts,
    registry: &UnitRegistry,
    standards: &BTreeMap<RuleEditionId, StandardEdition>,
) -> Result<Value, ProductError> {
    bounded(f.species.as_str(), "products.facts.species")?;
    canonical::to_bytes(&f.species)?;
    if f.sed_mm == 0 || f.butt_dib_mm == 0 || f.len_mm == 0 {
        return Err(ProductError::new(
            218,
            "products.facts.geometry",
            "usable log dimensions must be positive",
        ));
    }
    if let Some(x) = f.sweep_mm_m {
        ratio_nonnegative(x, "products.facts.sweep")?;
    }
    if let Some(x) = f.defect_fraction {
        fraction(x, "products.facts.defect")?;
    }
    if let Some(m) = &f.moisture {
        ratio_nonnegative(m.fraction, "products.facts.moisture")?;
        if m.basis == MoistureBasis::WetMass {
            fraction(m.fraction, "products.facts.moisture")?;
        }
    }
    if let Some(g) = &f.visual_grade {
        bounded(g.as_str(), "products.facts.grade")?;
        canonical::to_bytes(g)?;
    }
    for value in [
        &f.structural_grade,
        &f.treatment_use_cat,
        &f.penetration,
        &f.acceptance,
    ] {
        optional_text(value, "products.facts.quality")?;
    }
    let interpreted = f.visual_grade.is_some()
        || f.structural_grade.is_some()
        || f.treatment_use_cat.is_some()
        || f.penetration.is_some()
        || f.acceptance.is_some();
    if interpreted && f.quality_edition.is_none() {
        return Err(ProductError::new(
            218,
            "products.facts.quality_edition",
            "interpreted quality labels require their assessment edition",
        ));
    }
    if let Some(id) = &f.quality_edition {
        standard(id, standards)?;
    }
    if f.certification.len() > MAX_ITEMS {
        return Err(ProductError::new(
            242,
            "products.facts.certification",
            "certification list exceeds its bound",
        ));
    }
    for id in &f.certification {
        bounded(&id.0, "products.facts.certification")?;
    }
    let mut certs = f.certification.clone();
    certs.sort();
    if certs.windows(2).any(|w| w[0] == w[1]) {
        return Err(ProductError::new(
            218,
            "products.facts.certification",
            "duplicate certification",
        ));
    }
    let mut definitions = BTreeMap::new();
    for id in &certs {
        standard(id, standards)?;
        definitions.insert(id, &standards[id]);
    }
    Ok(obj([
        ("species", f.species.to_value()),
        ("sed_mm", f.sed_mm.to_value()),
        ("butt_dib_mm", f.butt_dib_mm.to_value()),
        ("len_mm", f.len_mm.to_value()),
        ("sweep_mm_m", f.sweep_mm_m.to_value()),
        ("defect_fraction", f.defect_fraction.to_value()),
        (
            "quality_edition",
            f.quality_edition
                .as_ref()
                .map_or(Value::Null, |id| standard_record(&standards[id])),
        ),
        (
            "moisture",
            f.moisture.as_ref().map_or(Value::Null, |m| {
                obj([
                    ("basis", basis_record(m.basis)),
                    ("fraction", m.fraction.to_value()),
                ])
            }),
        ),
        ("visual_grade", f.visual_grade.to_value()),
        ("structural_grade", f.structural_grade.to_value()),
        ("treatment_use_cat", f.treatment_use_cat.to_value()),
        (
            "retention",
            f.retention
                .as_ref()
                .map(|q| quantity_record(q, registry))
                .transpose()?
                .unwrap_or(Value::Null),
        ),
        ("penetration", f.penetration.to_value()),
        ("acceptance", f.acceptance.to_value()),
        (
            "certification",
            Value::Array(
                definitions
                    .values()
                    .map(|row| standard_record(row))
                    .collect(),
            ),
        ),
        ("evidence", proof_record(&f.evidence)?),
    ]))
}
